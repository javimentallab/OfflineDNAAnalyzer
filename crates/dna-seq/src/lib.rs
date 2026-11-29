//! Sequencing files: whole-genome alignments (BAM, CRAM) and full mitochondrial sequences
//! (FASTA), turned into the same genotype model as the chips and VCF files.
//!
//! - BAM and CRAM: the program does not call every variant of the genome. It genotypes
//!   only the positions its analyses look at (`SiteSet`, gathered by the program from each
//!   section), with a simple caller (`call`): reads with good mapping quality, bases with
//!   good quality, enough depth, and the most likely genotype only when it is clearly so.
//!   The mitochondria is read whole and haploid; X and Y are haploid in men (outside the
//!   pseudo-autosomal regions), with the sex deduced from their depth. With the index
//!   (`.bai`, `.csi`, `.crai`) the regions are read in parallel; without it, the file is read
//!   once from start to end. The depth at every region is kept (`Coverage`), so a later
//!   analysis knows where the file has reads.
//! - FASTA of the mitochondria: aligned on the rCRS (`mtfasta`); it only says something for
//!   the mitochondrial haplogroup and the mitochondrial variants.
//!
//! Everything runs on this computer; the file is only read.

pub mod call;
pub mod mtfasta;
pub mod pileup;
pub mod rcrs;
pub mod run;
pub mod sites;
pub mod source;

pub use call::CallOptions;
pub use run::{ChromDepth, Coverage, RegionDepth, RunOptions};
pub use sites::{Site, SiteSet};
pub use source::{sniff, AlignmentFile, SeqKind};

use dna_core::{Build, Format, Genome, Sex};
use serde::Serialize;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, thiserror::Error)]
pub enum SeqError {
    #[error("cannot read the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("the alignment is not sorted by position")]
    NotSorted,
    #[error("the reference build of the alignment is not GRCh37 or GRCh38 (chromosome 1 has {0} bases)")]
    UnknownBuild(u64),
    #[error("this CRAM needs the reference sequence (FASTA) it was made with")]
    NeedsReference,
    #[error("the reference FASTA does not match this CRAM: {0}")]
    ReferenceMismatch(String),
    #[error("a compressed reference FASTA needs its .fai and .gzi next to it (bgzip and samtools faidx); or use it uncompressed")]
    ReferenceCompressed,
    #[error("the program asked for no positions in this build")]
    NoSites,
    #[error("the file has none of the chromosomes the program reads (1-22, X, Y, MT)")]
    NoChromosomes,
    #[error("cancelled")]
    Cancelled,
    #[error("{0}")]
    MtFasta(#[from] mtfasta::MtFastaError),
}

impl SeqError {
    /// Short code for the interface.
    pub fn code(&self) -> &'static str {
        match self {
            SeqError::Io(_) => "read",
            SeqError::NotSorted => "seq_not_sorted",
            SeqError::UnknownBuild(_) => "seq_unknown_build",
            SeqError::NeedsReference => "seq_needs_reference",
            SeqError::ReferenceMismatch(_) => "seq_reference_mismatch",
            SeqError::ReferenceCompressed => "seq_reference_compressed",
            SeqError::NoSites => "seq_no_sites",
            SeqError::NoChromosomes => "seq_no_chromosomes",
            SeqError::Cancelled => "cancelled",
            SeqError::MtFasta(mtfasta::MtFastaError::Several(_)) => "mt_fasta_several",
            SeqError::MtFasta(mtfasta::MtFastaError::NotMitochondrial(_)) => "mt_fasta_not_mt",
            SeqError::MtFasta(mtfasta::MtFastaError::NoAlignment(_)) => "mt_fasta_no_alignment",
            SeqError::MtFasta(_) => "read",
        }
    }
}

/// What kind of sequencing file it was and what it covers, for "Your file".
#[derive(Clone, Debug, Serialize)]
pub struct SeqInfo {
    pub kind: SeqKind,
    /// Build of the file, from the lengths of its chromosomes.
    pub build: Build,
    pub indexed: bool,
    /// Name of the reference FASTA given for a CRAM.
    pub reference: Option<String>,
    /// Main chromosomes in the file (1-22, X, Y, MT).
    pub chromosomes: Vec<String>,
    /// `rcrs`, or `yoruba` for the hg19 `chrM`: the numbering every section reads
    /// (`Genome::mt`, `dna_core::mt::decide`); `None` without mitochondria or when nothing tells it.
    pub mt_numbering: Option<String>,
    pub sites_requested: u64,
    pub coverage: Option<Coverage>,
    pub mt: Option<mtfasta::MtSummary>,
    /// `low_depth`, `partial`, `no_index`, `mt_yoruba`, `mt_doubtful`, `no_autosomes`, `no_mt`.
    pub warnings: Vec<String>,
    pub seconds: f64,
    pub threads: usize,
}

impl SeqInfo {
    /// What sections can use: autosomes, X/Y, mitochondria.
    pub fn has_autosomes(&self) -> bool {
        match &self.coverage {
            Some(c) => c.by_chromosome.iter().any(|d| d.chrom.parse::<u8>().is_ok() && d.called > 0),
            None => false,
        }
    }
}

pub struct SeqGenome {
    pub genome: Genome,
    pub info: SeqInfo,
}

/// A full mitochondrial sequence in FASTA (plain or gzip).
pub fn read_mt_fasta(path: &Path) -> Result<SeqGenome, SeqError> {
    let t0 = Instant::now();
    let f = std::fs::File::open(path)?;
    let mut head = [0u8; 2];
    let n = std::io::Read::read(&mut std::fs::File::open(path)?, &mut head)?;
    let r: Box<dyn std::io::BufRead> = if n == 2 && head == [0x1f, 0x8b] {
        Box::new(std::io::BufReader::new(flate2::read::MultiGzDecoder::new(f)))
    } else {
        Box::new(std::io::BufReader::new(f))
    };
    let (name, seq) = mtfasta::read_single(r)?;
    let (variants, sum) = mtfasta::to_variants(name, &seq)?;
    // A mitochondria says nothing about the sex. The rCRS numbering is the mitochondria of
    // GRCh38 (`chrM`) and of GRCh37 (`MT`): the sections that look positions up by build
    // find the mitochondrial ones as GRCh38.
    let genome = Genome::from_variants(Format::MtFasta, Build::GRCh38, Sex::Unknown, variants);
    let info = SeqInfo {
        kind: SeqKind::Fasta,
        build: Build::GRCh38,
        indexed: false,
        reference: None,
        chromosomes: vec!["MT".into()],
        mt_numbering: Some("rcrs".into()),
        sites_requested: rcrs::RCRS_LEN as u64,
        coverage: None,
        mt: Some(sum),
        warnings: vec!["mt_only".into()],
        seconds: t0.elapsed().as_secs_f64(),
        threads: 1,
    };
    Ok(SeqGenome { genome, info })
}

/// A BAM or CRAM genotyped at the positions `sites_for` gives for its build (the
/// mitochondria is always read whole).
pub fn read_alignment(
    path: &Path,
    kind: SeqKind,
    reference: Option<&Path>,
    sites_for: &dyn Fn(Build) -> SiteSet,
    o: &RunOptions,
    progress: &(dyn Fn(u64, u64) + Sync),
    cancel: &(dyn Fn() -> bool + Sync),
) -> Result<SeqGenome, SeqError> {
    let t0 = Instant::now();
    let file = AlignmentFile::open(path, kind, reference)?;
    let build = file.build();
    if file.contigs.iter().all(|c| c.chrom.is_none()) {
        return Err(SeqError::NoChromosomes);
    }
    if !matches!(build, Build::GRCh37 | Build::GRCh38) {
        let chr1 = file.contig(dna_core::Chrom::autosome(1).unwrap()).map(|(_, c)| c.length).unwrap_or(0);
        return Err(SeqError::UnknownBuild(chr1));
    }
    let sites = sites_for(build);
    let g = run::genotype(&file, &sites, o, progress, cancel)?;
    let mt = file.contig(dna_core::Chrom::MT).map(|(_, c)| c.length);
    let mut warnings = Vec::new();
    let cov = &g.coverage;
    let has_auto = cov.by_chromosome.iter().any(|d| d.chrom.parse::<u8>().is_ok() && d.covered > 0);
    if !has_auto {
        warnings.push("no_autosomes".to_string());
    } else {
        if cov.mean_depth_autosomes < 10.0 {
            warnings.push("low_depth".to_string());
        }
        if !cov.whole_genome {
            warnings.push("partial".to_string());
        }
    }
    if !file.is_indexed() {
        warnings.push("no_index".to_string());
    }
    if mt.is_none() {
        warnings.push("no_mt".to_string());
    }
    let format = if kind == SeqKind::Cram { Format::Cram } else { Format::Bam };
    let mut genome = Genome::from_variants(format, build, g.sex, g.variants);
    // The numbering of the mitochondria from the `@SQ` of the header (hg19's `chrM`, 16,571
    // bases, on a BAM in GRCh37), the bases read and the build (`dna_core::mt::decide`): the
    // same decision every section reads, for "Your file" too. A contig of another length is
    // not the Yoruba sequence for that.
    let contig = file.contig(dna_core::Chrom::MT).map(|(_, c)| dna_core::mt::Clues { length: Some(c.length), name: Some(c.name.clone()) });
    genome.set_mt_contig(contig.unwrap_or_default());
    let mt_numbering = mt.and(genome.mt.numbering).map(|n| match n {
        dna_core::mt::Numbering::Rcrs => "rcrs".to_string(),
        dna_core::mt::Numbering::Yoruba => "yoruba".to_string(),
    });
    if mt.is_some() && genome.mt.doubtful {
        warnings.push("mt_doubtful".to_string());
    } else if mt.is_some() && genome.mt.numbering == Some(dna_core::mt::Numbering::Yoruba) {
        warnings.push("mt_yoruba".to_string());
    }
    let info = SeqInfo {
        kind,
        build,
        indexed: file.is_indexed(),
        reference: file.reference_path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()),
        chromosomes: file.contigs.iter().filter_map(|c| c.chrom).map(|c| c.to_string()).collect(),
        mt_numbering,
        sites_requested: sites.len() as u64,
        coverage: Some(g.coverage),
        mt: None,
        warnings,
        seconds: t0.elapsed().as_secs_f64(),
        threads: if file.is_indexed() { o.threads } else { 1 },
    };
    Ok(SeqGenome { genome, info })
}

#[cfg(test)]
mod tests;
