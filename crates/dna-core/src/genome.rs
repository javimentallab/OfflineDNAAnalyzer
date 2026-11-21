//! A loaded DNA file with its indexes and summary.

use crate::model::*;
use crate::reader::{self, Parsed, ReadError, ReadReport};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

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
}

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
        let mut by_rsid = HashMap::with_capacity(variants.len());
        for (i, v) in variants.iter().enumerate() {
            if let Some(rs) = v.rsid {
                by_rsid.entry(rs).or_insert(i);
            }
        }
        Genome { format, build, sex, variants, by_rsid, report: ReadReport::default(), sparse: format == Format::Vcf }
    }

    /// The same genome without the genotypes deduced as the reference. The imputation keeps
    /// those only at the positions some analyses ask for; the other analyses use this, so
    /// their results do not depend on which positions were asked for.
    pub fn without_deduced_reference(&self) -> Genome {
        let variants = self.variants.iter().filter(|v| !v.is_deduced_reference()).cloned().collect();
        let mut g = Genome::from_variants(self.format, self.build, self.sex, variants);
        g.report = self.report.clone();
        g.sparse = self.sparse;
        g
    }

    /// Positions deduced by imputation with the alternative allele. The ones deduced as the
    /// reference genotype are left out: the imputation keeps those only where some analysis
    /// asks for them, so counting them would make the number depend on which analyses exist.
    pub fn imputed_count(&self) -> usize {
        self.variants.iter().filter(|v| v.imputed.is_some() && !v.is_deduced_reference()).count()
    }

    pub fn from_parsed(p: Parsed) -> Genome {
        let Parsed { format, variants, report, header: _ } = p;
        let mut by_rsid = HashMap::with_capacity(variants.len());
        for (i, v) in variants.iter().enumerate() {
            if let Some(rs) = v.rsid {
                by_rsid.entry(rs).or_insert(i);
            }
        }
        let sparse = format == Format::Vcf && (report.reference_blocks > 0 || !lists_reference_records(&variants));
        let mut g = Genome { format, build: Build::Unknown, sex: Sex::Unknown, variants, by_rsid, report, sparse };
        g.build = g.detect_build();
        g.sex = g.infer_sex();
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

    fn infer_sex(&self) -> Sex {
        let (mut y_total, mut y_called) = (0usize, 0usize);
        let (mut x_called, mut x_het) = (0usize, 0usize);
        for v in &self.variants {
            if v.chrom == Chrom::Y {
                y_total += 1;
                if v.genotype.is_called() {
                    y_called += 1;
                }
            } else if v.chrom == Chrom::X && v.genotype.is_called() {
                x_called += 1;
                if v.genotype.is_heterozygous() {
                    x_het += 1;
                }
            }
        }
        if x_called < 500 && y_total < 50 {
            return Sex::Unknown;
        }
        let x_het_rate = if x_called > 0 { x_het as f64 / x_called as f64 } else { 0.0 };
        let y_rate = if y_total > 0 { y_called as f64 / y_total as f64 } else { 0.0 };
        // Chips: males have almost no heterozygous X calls outside the pseudo-autosomal
        // regions and most Y SNPs called. Females have the Y SNPs as no-calls.
        if x_het_rate < 0.01 && (y_total == 0 || y_rate > 0.5) {
            Sex::Male
        } else if x_het_rate > 0.03 && (y_total == 0 || y_rate < 0.2) {
            Sex::Female
        } else {
            Sex::Unknown
        }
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
        }
    }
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
