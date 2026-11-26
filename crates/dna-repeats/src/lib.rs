//! Repeat expansions (short tandem repeats, STR) in a whole-genome BAM or CRAM.
//!
//! For each locus of the catalogue (STRchive: loci with a Definitive or Strong link to a
//! disease, see `catalog`), the reads of the region are read again from the file and sorted
//! as ExpansionHunter does (`reads`), and the number of copies of each allele is estimated with
//! its interval (`genotype`). Each result gets a reliability from the depth and the kind of
//! evidence: never "good" for an allele longer than the reads.
//!
//! This is not a diagnosis. Clinical laboratories size these repeats with specific methods
//! (PCR, repeat-primed PCR, Southern blot, long reads); a result in an abnormal range has to be
//! checked by a clinical genetics service. Nothing here runs unless the person asks for it.
//!
//! Chips cannot be used: they do not read repeats.

pub mod catalog;
pub mod genotype;
pub mod reads;

use catalog::{catalog, CatalogSource, Locus, Range};
use dna_core::{Build, Chrom, Sex};
use dna_seq::{AlignmentFile, SeqError};
use genotype::{AlleleCall, LocusReads, Source};
use reads::{Evidence, LocusSeq};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum RepeatsError {
    #[error("{0}")]
    Seq(#[from] SeqError),
    #[error("the file needs its index (.bai, .csi or .crai) to read the repeat regions")]
    NoIndex,
    #[error("the build of the file is not GRCh37 or GRCh38")]
    Build,
    #[error("cancelled")]
    Cancelled,
}

impl RepeatsError {
    pub fn code(&self) -> &'static str {
        match self {
            RepeatsError::Seq(e) => e.code(),
            RepeatsError::NoIndex => "repeats_no_index",
            RepeatsError::Build => "seq_unknown_build",
            RepeatsError::Cancelled => "cancelled",
        }
    }
}

/// Reads around the repeat that are read: enough to find the pairs of the reads that are all
/// repeat, which the aligner places near their mate.
const WINDOW: u32 = 1000;
/// Bases on each side of the repeat whose depth is measured.
const DEPTH_WINDOW: u32 = 600;
/// Mapping quality for the reads that hold an anchor (lower: paralogous copies of the region).
const MIN_MAPQ_ANCHORED: u8 = 5;

#[derive(Clone, Debug, Serialize)]
pub struct Ranges {
    pub normal_max: u32,
    pub intermediate: Option<(u32, u32)>,
    pub premutation: Option<(u32, u32)>,
    pub premutation_source: Option<String>,
    pub disease_min: u32,
    pub disease_max: Option<u32>,
    /// Sources of the ranges, as STRchive cites them.
    pub refs: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Allele {
    pub copies: u32,
    pub low: u32,
    pub high: Option<u32>,
    pub source: Source,
    pub reads: u32,
    /// Range of the most likely size, and of the two ends of the interval.
    pub range: Range,
    pub range_low: Range,
    pub range_high: Option<Range>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RepeatResult {
    pub id: String,
    pub gene: String,
    pub disease: String,
    pub disease_id: String,
    pub inheritance: Vec<String>,
    pub evidence: String,
    pub location_in_gene: Option<String>,
    pub motif: String,
    pub motif_gene: String,
    pub chrom: String,
    /// 1-based, inclusive, in the build of the file.
    pub start: u32,
    pub end: u32,
    /// Copies in the reference genome.
    pub reference_copies: f64,
    pub ranges: Ranges,
    /// 1 (X of a man) or 2.
    pub ploidy: u8,
    pub alleles: Vec<Allele>,
    /// The worst range among the alleles (for ordering; shown only once the person asks).
    pub status: Range,
    pub depth: f64,
    pub read_length: u32,
    pub spanning: u32,
    pub flanking: u32,
    pub in_repeat: u32,
    /// Copies seen in the spanning reads and how many reads showed each.
    pub spanning_counts: Vec<(u32, u32)>,
    /// `good`, `fair`, `poor`: STRchive's strength of the gene-disease link (`source_level`),
    /// lowered by the reading of the reads (`reasons`).
    pub reliability: String,
    /// STRchive's level, only when the reading lowered it (the card warns).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<String>,
    pub reasons: Vec<String>,
}

/// STRchive's strength of the gene-disease link as a level, as the gene validity of ClinGen and
/// GenCC everywhere in the program: Definitive and Strong Fiable, Moderate Con dudas, the rest
/// Poco fiable (0, 1, 2).
fn evidence_level(evidence: &str) -> usize {
    match evidence.trim().to_ascii_lowercase().as_str() {
        "definitive" | "strong" => 0,
        "moderate" => 1,
        _ => 2,
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct NotRead {
    pub id: String,
    pub gene: String,
    /// `no_reads`, `no_chromosome`, `not_in_build`, `reads_too_short`, `no_informative_reads`.
    pub reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct RepeatsReport {
    pub source: CatalogSource,
    pub loci: usize,
    pub build: Build,
    pub sex: Sex,
    pub results: Vec<RepeatResult>,
    pub not_read: Vec<NotRead>,
}

/// Collects what the reads of one locus say.
pub fn read_locus(file: &AlignmentFile, rr: &mut dna_seq::source::RegionReader, contig: &str, start0: u32, end: u32, ls: &LocusSeq) -> Result<(LocusReads, usize), RepeatsError> {
    let mut out = LocusReads::default();
    let mut lens: Vec<u32> = Vec::new();
    let mut depth_bases = 0u64;
    let mut seen = 0usize;
    let (d0, d1) = (start0.saturating_sub(DEPTH_WINDOW), end + DEPTH_WINDOW);
    let rep = (start0 + 1, end);
    file.for_each_in(rr, contig, start0.saturating_sub(WINDOW).max(1), end + WINDOW, &mut |r| {
        if r.skip && !r.unmapped {
            return true;
        }
        seen += 1;
        if !r.unmapped {
            lens.push(r.seq.len() as u32);
            if r.mapq >= 20 && r.start > 0 {
                // Aligned bases in the depth windows, outside the repeat.
                let (s, e) = (r.start, r.start + r.span());
                for (a, b) in [(d0 + 1, rep.0), (rep.1 + 1, d1 + 1)] {
                    let (x, y) = (s.max(a), e.min(b));
                    if y > x {
                        depth_bases += (y - x) as u64;
                    }
                }
            }
        }
        match ls.classify(&r.seq, r.unmapped) {
            Evidence::Spanning(b) if r.unmapped || r.mapq >= MIN_MAPQ_ANCHORED => out.spanning.push(b),
            Evidence::Flanking(b) if r.unmapped || r.mapq >= MIN_MAPQ_ANCHORED => out.flanking.push(b),
            Evidence::InRepeat => out.in_repeat += 1,
            _ => {}
        }
        true
    })?;
    lens.sort_unstable();
    out.read_len = lens.get(lens.len() / 2).copied().unwrap_or(0);
    let width = (start0 - d0) + (d1 - end);
    out.depth = depth_bases as f64 / width.max(1) as f64;
    Ok((out, seen))
}

/// Reliability of a locus and its reasons.
fn reliability(locus: &Locus, r: &LocusReads, c: &genotype::Call, overhead: usize) -> (String, Vec<String>) {
    let mut reasons = Vec::new();
    let mut level = 0; // 0 good, 1 fair, 2 poor
    let mut at_least = |l: i32, why: &str, reasons: &mut Vec<String>| {
        reasons.push(why.to_string());
        level = level.max(l);
    };
    if r.depth < 8.0 {
        at_least(2, "very_low_depth", &mut reasons);
    } else if r.depth < 15.0 {
        at_least(1, "low_depth", &mut reasons);
    }
    if locus.paralogs {
        at_least(1, "paralogs", &mut reasons);
    }
    if c.alleles.is_empty() {
        at_least(2, "no_informative_reads", &mut reasons);
        return ("poor".into(), reasons);
    }
    let long = c.alleles.iter().any(|a| a.source != Source::Spanning);
    if long {
        // Never "good" for an allele longer than the reads.
        at_least(1, "longer_than_reads", &mut reasons);
        if c.alleles.iter().any(|a| a.source == Source::InRepeat) {
            reasons.push("in_repeat_estimate".into());
        }
        if c.long_flanking + c.in_repeat < 4 {
            at_least(2, "few_long_reads", &mut reasons);
        }
        if c.other_unseen {
            at_least(2, "other_allele_unseen", &mut reasons);
        }
    }
    let spanning: Vec<&AlleleCall> = c.alleles.iter().filter(|a| a.source == Source::Spanning).collect();
    let distinct = spanning.len() == 2 && spanning[0].copies != spanning[1].copies;
    for a in &spanning {
        if a.reads < 2 {
            at_least(2, "single_read", &mut reasons);
        } else if a.reads < 5 {
            at_least(1, "few_reads", &mut reasons);
        }
        if a.high.is_some_and(|h| h - a.low > 2) {
            at_least(1, "wide_interval", &mut reasons);
        }
    }
    // An allele just short of the longest a read can span is held whole by few reads: a longer
    // second allele could go unseen.
    let limit = (r.read_len as usize).saturating_sub(overhead);
    if spanning.iter().any(|a| a.copies as usize * locus.motif_len() + 15 > limit) {
        at_least(1, "near_read_limit", &mut reasons);
    }
    if !long && c.alleles.len() == 2 && !distinct && r.spanning.len() < 10 {
        // Both copies the same size with few reads: the other may simply not have been read.
        at_least(1, "second_allele_unsure", &mut reasons);
    }
    if !r.spanning.is_empty() && c.consistent < 0.8 {
        at_least(1, "inconsistent_reads", &mut reasons);
    }
    for a in &c.alleles {
        if a.source == Source::Spanning && locus.near_boundary(a.copies) {
            at_least(1, "near_boundary", &mut reasons);
            break;
        }
    }
    for a in &c.alleles {
        let lo = locus.range_of(a.low);
        let hi = a.high.map(|h| locus.range_of(h));
        if hi.is_none_or(|h| h != lo) {
            at_least(1, "interval_crosses_ranges", &mut reasons);
            break;
        }
    }
    reasons.dedup();
    (["good", "fair", "poor"][level as usize].to_string(), reasons)
}

/// Measures every locus of the catalogue in an indexed BAM or CRAM.
pub fn analyse(file: &AlignmentFile, sex: Sex, progress: &dyn Fn(usize, usize), cancel: &dyn Fn() -> bool) -> Result<RepeatsReport, RepeatsError> {
    if !file.is_indexed() {
        return Err(RepeatsError::NoIndex);
    }
    let build = file.build();
    let key = match build {
        Build::GRCh38 => "grch38",
        Build::GRCh37 => "grch37",
        _ => return Err(RepeatsError::Build),
    };
    let cat = catalog();
    let mut rr = file.reader()?;
    let mut results = Vec::new();
    let mut not_read = Vec::new();
    for (i, locus) in cat.loci.iter().enumerate() {
        if cancel() {
            return Err(RepeatsError::Cancelled);
        }
        progress(i, cat.loci.len());
        let nr = |reason: &str| NotRead { id: locus.id.clone(), gene: locus.gene.clone(), reason: reason.into() };
        let Some(b) = locus.builds.get(key) else {
            not_read.push(nr("not_in_build"));
            continue;
        };
        let Some(chrom) = Chrom::parse(&b.chrom) else {
            not_read.push(nr("no_chromosome"));
            continue;
        };
        let Some((_, contig)) = file.contig(chrom) else {
            not_read.push(nr("no_chromosome"));
            continue;
        };
        let ls = LocusSeq::new(&locus.motif, &b.left, &b.repeat, &b.right);
        let (lr, seen) = read_locus(file, &mut rr, &contig.name, b.start, b.end, &ls)?;
        if seen == 0 {
            not_read.push(nr("no_reads"));
            continue;
        }
        let ploidy = if (chrom == Chrom::X && sex == Sex::Male) || chrom == Chrom::Y { 1 } else { 2 };
        let c = genotype::call(&lr, locus.motif_len(), ploidy, ls.spanning_overhead(), ls.ref_len, locus.is_codon_repeat());
        if c.alleles.is_empty() {
            // Nothing to measure with: too few reads, or reads too short for this repeat.
            let too_short = ls.ref_len + ls.spanning_overhead() > lr.read_len as usize;
            not_read.push(nr(if too_short { "reads_too_short" } else { "no_informative_reads" }));
            continue;
        }
        results.push(result(locus, b, chrom, ploidy, &lr, &c, ls.spanning_overhead()));
    }
    progress(cat.loci.len(), cat.loci.len());
    Ok(RepeatsReport { source: cat.source.clone(), loci: cat.loci.len(), build, sex, results, not_read })
}

fn result(locus: &Locus, b: &catalog::LocusBuild, chrom: Chrom, ploidy: u8, lr: &LocusReads, c: &genotype::Call, overhead: usize) -> RepeatResult {
    let m = locus.motif_len();
    let mut counts: Vec<(u32, u32)> = Vec::new();
    for &bp in &lr.spanning {
        let u = ((bp as f64) / m as f64).round() as u32;
        match counts.iter_mut().find(|x| x.0 == u) {
            Some(x) => x.1 += 1,
            None => counts.push((u, 1)),
        }
    }
    counts.sort_unstable();
    let alleles: Vec<Allele> = c
        .alleles
        .iter()
        .map(|a| Allele {
            copies: a.copies,
            low: a.low,
            high: a.high,
            source: a.source,
            reads: a.reads,
            range: locus.range_of(a.copies),
            range_low: locus.range_of(a.low),
            range_high: a.high.map(|h| locus.range_of(h)),
        })
        .collect();
    let status = alleles.iter().map(|a| a.range).max().unwrap_or(Range::Normal);
    let (reading, reasons) = reliability(locus, lr, c, overhead);
    let levels = ["good", "fair", "poor"];
    let base = evidence_level(&locus.evidence);
    let level = base.max(levels.iter().position(|l| *l == reading).unwrap_or(2));
    let (reliability, source_level) = (levels[level].to_string(), (level != base).then(|| levels[base].to_string()));
    RepeatResult {
        id: locus.id.clone(),
        gene: locus.gene.clone(),
        disease: locus.disease.clone(),
        disease_id: locus.disease_id.clone(),
        inheritance: locus.inheritance.clone(),
        evidence: locus.evidence.clone(),
        location_in_gene: locus.location_in_gene.clone(),
        motif: locus.motif.clone(),
        motif_gene: locus.motif_gene.clone(),
        chrom: chrom.to_string(),
        start: b.start + 1,
        end: b.end,
        reference_copies: ((b.end - b.start) as f64 / m as f64 * 10.0).round() / 10.0,
        ranges: Ranges {
            normal_max: locus.benign_max,
            intermediate: locus.intermediate.map(|(a, b2)| (a.unwrap_or(locus.benign_max + 1), b2.unwrap_or(locus.pathogenic_min.saturating_sub(1)))),
            premutation: locus.premutation,
            premutation_source: locus.premutation_source.clone(),
            disease_min: locus.pathogenic_min,
            disease_max: locus.pathogenic_max,
            refs: locus.range_refs.clone(),
        },
        ploidy,
        alleles,
        status,
        depth: (lr.depth * 10.0).round() / 10.0,
        read_length: lr.read_len,
        spanning: lr.spanning.len() as u32,
        flanking: lr.flanking.len() as u32,
        in_repeat: lr.in_repeat,
        spanning_counts: counts,
        reliability,
        source_level,
        reasons,
    }
}

#[cfg(test)]
mod level_tests {
    #[test]
    fn strchive_evidence_levels() {
        assert_eq!((super::evidence_level("Definitive"), super::evidence_level("strong"), super::evidence_level("Moderate"), super::evidence_level("Limited")), (0, 0, 1, 2));
    }
}

#[cfg(test)]
mod tests;
