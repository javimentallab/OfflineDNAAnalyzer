//! A loaded DNA file with its indexes and summary.

use crate::model::*;
use crate::reader::{self, Parsed, ReadError, ReadReport};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// Well-known SNPs whose position differs between builds. Used when the header says
/// nothing about the build.
const BUILD_ANCHORS: &[(u32, u8, u32, u32)] = &[
    // rsid, chromosome, GRCh37 position, GRCh38 position
    (429358, 19, 45411941, 44908684),  // APOE
    (7412, 19, 45412079, 44908822),    // APOE
    (6025, 1, 169519049, 169549811),   // F5 Leiden
    (1800562, 6, 26093141, 26092913),  // HFE C282Y
    (4988235, 2, 136608646, 135851076), // MCM6 / lactase
    (1799963, 11, 46761055, 46739505), // F2 G20210A
];

pub struct Genome {
    pub format: Format,
    pub build: Build,
    pub sex: Sex,
    /// Sorted by chromosome and position.
    pub variants: Vec<Variant>,
    by_rsid: HashMap<u32, usize>,
    pub report: ReadReport,
    /// The file lists only the differences from the reference (a whole-genome or exome VCF,
    /// or a gVCF with reference blocks): a position it does not list is the reference.
    /// False for chips, sequencing reads and VCFs made from a chip, which list the positions
    /// read, reference ones too (`0/0`): there a position not listed is unknown.
    pub sparse: bool,
    /// Whether a position the file does not list can be taken as the reference
    /// (`absent_is_reference`).
    pub listing: Listing,
    /// gVCF reference blocks called `0/0`, sorted and joined.
    blocks: Arc<Vec<(Chrom, u32, u32)>>,
    /// Stretches covered by a structural variant of the file (`Parsed::spans`): never the
    /// reference.
    spans: Arc<Vec<(Chrom, u32, u32)>>,
    /// How the file numbers its mitochondria (rCRS or the Yoruba sequence of hg18 and UCSC
    /// hg19 `chrM`), told once from the header, the bases read and the build
    /// (`dna_core::mt::decide`). Every reading of the mitochondria by position goes through it
    /// (`mt_from`, `mt_to`).
    pub mt: crate::mt::MtNumbering,
}

/// What a position the file does not list means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Listing {
    /// The file lists every position it read, reference ones too (chips, VCFs made from a
    /// chip, positions genotyped from reads): one it does not list was not read.
    Read,
    /// A gVCF: its reference blocks say which positions were read as the reference; one
    /// outside them and not listed was not read.
    ReferenceBlocks,
    /// Only the differences of a whole genome (millions of variants on every autosome,
    /// `WHOLE_GENOME_*`): a position it does not list is the reference, when the file has
    /// variants near it on both sides (`NEIGHBOUR_WINDOW`).
    WholeGenome,
    /// Only the differences, and nothing says that it is a whole genome (an exome, a panel,
    /// part of a genome): a position it does not list was not tested.
    VariantsOnly,
}

/// A VCF of differences is a whole genome with at least this many called records on the
/// autosomes (a genome has 3.5-5 million variants; an exome, 20.000-100.000)…
const WHOLE_GENOME_RECORDS: usize = 2_000_000;
/// …and at least this many per million bases on each of the 22 autosomes (a genome has
/// about 1.000; an exome, under 50; a VCF cut to some chromosomes, none on the others).
const WHOLE_GENOME_PER_MB: f64 = 200.0;
/// A position not listed is the reference only with a listed record this close on each
/// side: a stretch of a whole genome without any variant is more likely not called (low
/// coverage, a region left out) than equal to the reference.
const NEIGHBOUR_WINDOW: u32 = 50_000;
/// Length of each autosome in GRCh38, in millions of bases (GRCh37 differs by under 1 %).
const AUTOSOME_MB: [f64; 22] = [
    248.96, 242.19, 198.30, 190.21, 181.54, 170.81, 159.35, 145.14, 138.39, 133.80, 135.09, 133.28, 114.36, 107.04, 101.99, 90.34, 83.26, 80.37,
    58.62, 64.44, 46.71, 50.82,
];

/// Above this share of called records equal to the reference (`0/0`), a VCF lists every
/// position read (a chip converted to VCF: usually 60-75 %), not only the differences
/// (a whole-genome VCF: almost none).
const DENSE_VCF_REFERENCE_SHARE: f64 = 0.10;

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub format: Format,
    pub build: Build,
    pub sex: Sex,
    /// Everything below counts only what the file read; deduced positions are in `imputed`.
    pub total: usize,
    pub called: usize,
    pub call_rate: f64,
    pub chip_indels: usize,
    pub autosomal_heterozygosity: f64,
    pub per_chromosome: Vec<(String, usize)>,
    /// Positions deduced by imputation (see `Genome::imputed_count`), 0 for a file as read.
    pub imputed: usize,
    pub skipped_lines: u64,
    pub multi_sample_vcf: bool,
    /// True for VCF: sites not listed are unknown, not "normal".
    pub sparse: bool,
    /// What a position the file does not list means (see `Listing`).
    pub listing: Listing,
}

impl Genome {
    pub fn open(path: &Path) -> Result<Genome, ReadError> {
        Ok(Genome::from_parsed(reader::read_path(path)?))
    }

    /// A genome built from variants already placed (imputation output), keeping the
    /// format and chromosomal sex of the original file. A VCF is taken as listing only the
    /// differences; whoever builds it from a file read must copy that file's `sparse`.
    pub fn from_variants(format: Format, build: Build, sex: Sex, mut variants: Vec<Variant>) -> Genome {
        variants.sort_by_key(|v| (v.chrom, v.pos));
        let by_rsid = index_rsids(&variants);
        let sparse = format == Format::Vcf;
        let listing = if !sparse {
            Listing::Read
        } else if whole_genome(&variants) {
            Listing::WholeGenome
        } else {
            Listing::VariantsOnly
        };
        let mt = crate::mt::decide(build, &crate::mt::Clues::default(), crate::mt::Vote::of(&variants));
        Genome { format, build, sex, variants, by_rsid, report: ReadReport::default(), sparse, listing, blocks: Arc::default(), spans: Arc::default(), mt }
    }

    /// Tell the numbering of the mitochondria again with what the header of the file says of
    /// its mitochondrial contig (a BAM or CRAM: its `@SQ` length and name).
    pub fn set_mt_contig(&mut self, clues: crate::mt::Clues) {
        self.mt = crate::mt::decide(self.build, &clues, crate::mt::Vote::of(&self.variants));
        self.report.mt_contig = clues;
    }

    /// A mitochondrial position of a database on `build` (GRCh37 and GRCh38: the rCRS), at
    /// the file's numbering (`mt`). `None` where the two sequences have no base-to-base pair,
    /// or when the file's numbering is not known.
    pub fn mt_from(&self, build: Build, pos: u32) -> Option<u32> {
        crate::mt::convert(crate::mt::Numbering::of_build(build)?, self.mt.numbering?, pos)
    }

    /// A mitochondrial position of the file, on the numbering of `build`.
    pub fn mt_to(&self, build: Build, pos: u32) -> Option<u32> {
        crate::mt::convert(self.mt.numbering?, crate::mt::Numbering::of_build(build)?, pos)
    }

    /// The same genome without the genotypes deduced as the reference. The imputation keeps
    /// those only at the positions some analyses ask for; the other analyses use this, so
    /// their results do not depend on which positions were asked for.
    pub fn without_deduced_reference(&self) -> Genome {
        let variants = self.variants.iter().filter(|v| !v.is_deduced_reference()).cloned().collect();
        let mut g = Genome::from_variants(self.format, self.build, self.sex, variants);
        g.report = self.report.clone();
        g.copy_listing(self);
        g.mt = self.mt;
        g
    }

    /// What `other` says about the positions it does not list (`sparse`, `listing` and the
    /// reference blocks), for a genome built from it.
    pub fn copy_listing(&mut self, other: &Genome) {
        self.sparse = other.sparse;
        self.listing = other.listing;
        self.blocks = other.blocks.clone();
        self.spans = other.spans.clone();
    }

    /// Whether some positions the file does not list can be taken as the reference (a gVCF, or
    /// a VCF of the differences of a whole genome): see `absent_is_reference`.
    pub fn assumes_reference(&self) -> bool {
        self.sparse && matches!(self.listing, Listing::WholeGenome | Listing::ReferenceBlocks)
    }

    /// The stretches where a position the file does not list is the reference
    /// (`absent_is_reference`), as reference blocks: a gVCF's own blocks; for the differences
    /// of a whole genome, between two records read, the part with both within
    /// `NEIGHBOUR_WINDOW` (and past the reference of the first). Empty for other files.
    pub fn reference_stretches(&self) -> Vec<(Chrom, u32, u32)> {
        if !self.assumes_reference() {
            return vec![];
        }
        if self.listing == Listing::ReferenceBlocks || !self.blocks.is_empty() {
            return self.blocks.to_vec();
        }
        let read: Vec<&Variant> = self.variants.iter().filter(|v| v.imputed.is_none()).collect();
        let mut out = vec![];
        for w in read.windows(2) {
            let (a, b) = (w[0], w[1]);
            if a.chrom != b.chrom {
                continue;
            }
            let past_a = a.pos as u64 + a.reference.as_deref().map_or(1, |r| r.len().max(1)) as u64;
            let lo = past_a.max(b.pos.saturating_sub(NEIGHBOUR_WINDOW) as u64);
            let hi = (b.pos as u64).saturating_sub(1).min(a.pos as u64 + NEIGHBOUR_WINDOW as u64);
            if lo <= hi {
                out.push((a.chrom, lo as u32, hi as u32));
            }
        }
        reader::join_blocks(out)
    }

    /// Where a position not listed is the reference, given as stretches (`reference_stretches`
    /// of the file this genome was made from, moved to its build): a genome built by the
    /// imputation, whose deduced records must not count as records read.
    pub fn use_reference_stretches(&mut self, stretches: Vec<(Chrom, u32, u32)>) {
        self.blocks = Arc::new(reader::join_blocks(stretches));
    }

    /// Whether a position the file does not list can be taken as the reference: only in a
    /// gVCF, inside a block read as the reference, or in a VCF of the differences of a whole
    /// genome with variants near it on both sides; never when a listed record (a deletion,
    /// say) covers it. Chips, exomes and other VCFs of differences: never.
    pub fn absent_is_reference(&self, chrom: Chrom, pos: u32) -> bool {
        if !self.sparse || !self.at(chrom, pos).is_empty() || self.covered(chrom, pos) || in_stretches(&self.spans, chrom, pos) {
            return false;
        }
        match self.listing {
            Listing::ReferenceBlocks => self.in_blocks(chrom, pos),
            Listing::WholeGenome if !self.blocks.is_empty() => self.in_blocks(chrom, pos),
            Listing::WholeGenome => {
                let start = self.variants.partition_point(|v| (v.chrom, v.pos) < (chrom, pos.saturating_sub(NEIGHBOUR_WINDOW)));
                let before = self.variants.get(start).is_some_and(|v| v.chrom == chrom && v.pos < pos);
                let next = self.variants.partition_point(|v| (v.chrom, v.pos) <= (chrom, pos));
                let after = self.variants.get(next).is_some_and(|v| v.chrom == chrom && v.pos <= pos.saturating_add(NEIGHBOUR_WINDOW));
                before && after
            }
            Listing::Read | Listing::VariantsOnly => false,
        }
    }

    fn in_blocks(&self, chrom: Chrom, pos: u32) -> bool {
        in_stretches(&self.blocks, chrom, pos)
    }

    /// A listed record that starts before `pos` and whose reference reaches it (a deletion,
    /// a longer change): the file says something there.
    fn covered(&self, chrom: Chrom, pos: u32) -> bool {
        let start = self.variants.partition_point(|v| (v.chrom, v.pos) < (chrom, pos.saturating_sub(1_000)));
        self.variants[start..]
            .iter()
            .take_while(|v| (v.chrom, v.pos) < (chrom, pos))
            .any(|v| v.chrom == chrom && v.reference.as_deref().is_some_and(|r| v.pos as u64 + r.len() as u64 > pos as u64))
    }

    /// Positions deduced by imputation with the alternative allele. The ones deduced as the
    /// reference genotype are left out: the imputation keeps those only where some analysis
    /// asks for them, so counting them would make the number depend on which analyses exist.
    pub fn imputed_count(&self) -> usize {
        self.variants.iter().filter(|v| v.imputed.is_some() && !v.is_deduced_reference()).count()
    }

    pub fn from_parsed(p: Parsed) -> Genome {
        let Parsed { format, variants, report, header: _, blocks, spans } = p;
        let by_rsid = index_rsids(&variants);
        let sparse = format == Format::Vcf && (report.reference_blocks > 0 || !lists_reference_records(&variants));
        let listing = if !sparse {
            Listing::Read
        } else if report.reference_blocks > 0 {
            Listing::ReferenceBlocks
        } else if whole_genome(&variants) {
            Listing::WholeGenome
        } else {
            Listing::VariantsOnly
        };
        let blocks = Arc::new(blocks);
        let spans = Arc::new(spans);
        let mt = crate::mt::MtNumbering::of_build(Build::Unknown);
        let mut g = Genome { format, build: Build::Unknown, sex: Sex::Unknown, variants, by_rsid, report, sparse, listing, blocks, spans, mt };
        g.build = g.detect_build();
        g.sex = g.infer_sex();
        g.mt = crate::mt::decide(g.build, &g.report.mt_contig, crate::mt::Vote::of(&g.variants));
        g
    }

    pub fn by_rsid(&self, rsid: u32) -> Option<&Variant> {
        self.by_rsid.get(&rsid).map(|&i| &self.variants[i])
    }

    /// Every entry at this position (VCF may list several).
    pub fn at(&self, chrom: Chrom, pos: u32) -> &[Variant] {
        let start = self.variants.partition_point(|v| (v.chrom, v.pos) < (chrom, pos));
        let end = self.variants.partition_point(|v| (v.chrom, v.pos) <= (chrom, pos));
        &self.variants[start..end]
    }

    fn detect_build(&self) -> Build {
        let mut v37 = 0;
        let mut v38 = 0;
        for &(rs, chr, p37, p38) in BUILD_ANCHORS {
            if let Some(v) = self.by_rsid(rs) {
                if v.chrom.index() == chr {
                    if v.pos == p37 {
                        v37 += 1;
                    } else if v.pos == p38 {
                        v38 += 1;
                    }
                }
            } else {
                // VCF without rsids: look the position up directly.
                let c = Chrom::autosome(chr).unwrap();
                if !self.at(c, p37).is_empty() {
                    v37 += 1;
                }
                if !self.at(c, p38).is_empty() {
                    v38 += 1;
                }
            }
        }
        if v37 > v38 {
            return Build::GRCh37;
        }
        if v38 > v37 {
            return Build::GRCh38;
        }
        self.report.header_build.unwrap_or(match self.format {
            // These vendors deliver GRCh37 unless they say otherwise.
            Format::TwentyThreeAndMe | Format::AncestryDna | Format::MyHeritage | Format::FamilyTreeDna | Format::LivingDna => {
                Build::GRCh37
            }
            _ => Build::Unknown,
        })
    }

    /// The program's one rule (`crate::sex`): the X decides, the Y confirms where it says
    /// something.
    fn infer_sex(&self) -> Sex {
        crate::sex::call(&crate::sex::SexCounts::of(&self.variants, self.build), self.listing).sex
    }

    pub fn summary(&self) -> Summary {
        // Only what was read: deduced positions would change every figure (the imputation
        // keeps mostly the positions with the alternative allele, so the heterozygosity
        // would rise from about 0.3 to 0.5).
        let read = || self.variants.iter().filter(|v| v.imputed.is_none());
        let total = read().count();
        let called = read().filter(|v| v.genotype.is_called()).count();
        let chip_indels = read().filter(|v| v.genotype.has_chip_indel()).count();
        let (mut auto_called, mut auto_het) = (0usize, 0usize);
        let mut per: Vec<(Chrom, usize)> = Vec::new();
        for v in read() {
            match per.last_mut() {
                Some((c, n)) if *c == v.chrom => *n += 1,
                _ => per.push((v.chrom, 1)),
            }
            if v.chrom.is_autosome() && v.genotype.is_called() {
                auto_called += 1;
                if v.genotype.is_heterozygous() {
                    auto_het += 1;
                }
            }
        }
        Summary {
            format: self.format,
            build: self.build,
            sex: self.sex,
            total,
            called,
            call_rate: if total > 0 { called as f64 / total as f64 } else { 0.0 },
            chip_indels,
            autosomal_heterozygosity: if auto_called > 0 { auto_het as f64 / auto_called as f64 } else { 0.0 },
            per_chromosome: per.into_iter().map(|(c, n)| (c.to_string(), n)).collect(),
            imputed: self.imputed_count(),
            skipped_lines: self.report.skipped,
            multi_sample_vcf: self.report.multi_sample_vcf,
            sparse: self.sparse,
            listing: self.listing,
        }
    }
}

/// Each rsid's record: the first one read with a call, or the first one when none has.
fn index_rsids(variants: &[Variant]) -> HashMap<u32, usize> {
    let mut by_rsid: HashMap<u32, usize> = HashMap::with_capacity(variants.len());
    for (i, v) in variants.iter().enumerate() {
        if let Some(rs) = v.rsid {
            let e = by_rsid.entry(rs).or_insert(i);
            if !variants[*e].genotype.is_called() && v.genotype.is_called() {
                *e = i;
            }
        }
    }
    by_rsid
}

/// Whether a position is inside one of these sorted, joined stretches.
fn in_stretches(s: &[(Chrom, u32, u32)], chrom: Chrom, pos: u32) -> bool {
    let i = s.partition_point(|b| (b.0, b.1) <= (chrom, pos));
    i > 0 && s[i - 1].0 == chrom && s[i - 1].2 >= pos
}

/// Whether a VCF of differences covers a whole genome: `WHOLE_GENOME_RECORDS` called records
/// on the autosomes, at least `WHOLE_GENOME_PER_MB` on each of them.
pub(crate) fn whole_genome(variants: &[Variant]) -> bool {
    let mut per = [0usize; 22];
    for v in variants {
        let c = v.chrom.index();
        if (1..=22).contains(&c) && v.genotype.is_called() {
            per[c as usize - 1] += 1;
        }
    }
    whole_genome_counts(&per)
}

pub(crate) fn whole_genome_counts(per: &[usize; 22]) -> bool {
    per.iter().sum::<usize>() >= WHOLE_GENOME_RECORDS && per.iter().zip(AUTOSOME_MB).all(|(n, mb)| *n as f64 >= WHOLE_GENOME_PER_MB * mb)
}

/// Whether a VCF lists the positions equal to the reference (`0/0`) as well: more than
/// `DENSE_VCF_REFERENCE_SHARE` of its called records are.
fn lists_reference_records(variants: &[Variant]) -> bool {
    let (mut called, mut reference) = (0usize, 0usize);
    for v in variants {
        let Some(r) = v.reference.as_deref() else { continue };
        let alleles = v.genotype.alleles();
        if alleles.is_empty() {
            continue;
        }
        called += 1;
        if alleles.iter().all(|a| a.matches_seq(r)) {
            reference += 1;
        }
    }
    called > 0 && reference as f64 > called as f64 * DENSE_VCF_REFERENCE_SHARE
}
