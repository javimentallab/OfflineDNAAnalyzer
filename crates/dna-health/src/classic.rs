//! Classic markers, read straight from the genotype. Every allele below was checked on
//! 16-nov-2026 against ClinVar (GRCh37 VCF) or dbSNP, plus strand of GRCh37; the positions
//! on 21-nov-2026 against the ClinVar tables of the program (GRCh37 and GRCh38) and, for the
//! two HLA tags that ClinVar lacks, against the GWAS Catalog (GRCh38) and a 23andMe file
//! (GRCh37).
//! A marker is looked up by its rsid and, when the file does not name it so, at its position
//! with alleles that fit: 23andMe gives some clinical positions only with its own codes
//! (`i3002432` for F2 G20210A) and a VCF may have no ids. The line named by the rsid counts
//! only where it is the marker's position, with the rule of Health
//! (`findings::named_line_is_here`): a chip can give a gene's rsid to a probe somewhere else.
//! The texts that explain each result live in the interface translations, keyed by `id`
//! and `result`.

use crate::findings::{named_line_is_here, ToDbBuild};
use dna_core::{Allele, Build, Chrom, Genome, Genotype};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reliability {
    /// Common variant on a well-reviewed position: chips read it well.
    Good,
    /// Read with some doubt (tag SNP, chip indel, strand).
    Fair,
    /// Do not rely on it without a clinical test.
    Poor,
}

impl Reliability {
    /// 0 for the most reliable level, 2 for the least (to sort or compare levels).
    pub fn rank(self) -> u8 {
        match self {
            Reliability::Good => 0,
            Reliability::Fair => 1,
            Reliability::Poor => 2,
        }
    }

    /// The less reliable of the two.
    pub fn worse(self, other: Reliability) -> Reliability {
        if other.rank() > self.rank() { other } else { self }
    }

    /// The more reliable of the two.
    pub fn better(self, other: Reliability) -> Reliability {
        if other.rank() < self.rank() { other } else { self }
    }

    /// One level down (Poor stays Poor).
    pub fn lower(self) -> Reliability {
        match self {
            Reliability::Good => Reliability::Fair,
            _ => Reliability::Poor,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Observed {
    pub rsid: u32,
    pub genotype: String,
}

/// The ClinVar entry of a marker, to show it like any other finding.
#[derive(Clone, Debug, Serialize)]
pub struct ClinVarRef {
    pub rsid: u32,
    pub variation_id: Option<i64>,
    pub stars: u8,
    /// Frequency of the allele of interest (not of ClinVar's alternate allele).
    pub allele_frequency: Option<f64>,
    pub chrom: String,
    pub pos: u32,
    /// The allele the marker looks for (`T` for factor V Leiden, `D` for the O deletion).
    pub allele: String,
}

/// Allele of interest of each marker rsid, plus strand.
pub fn interest_allele(rsid: u32) -> Option<&'static str> {
    match rsid {
        429358 => Some("C"),
        7412 => Some("T"),
        _ => crate::abo::marker(rsid).map(|m| m.allele).or_else(|| SIMPLE.iter().find(|s| s.site.rsid == rsid).map(|s| s.site.alt)),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ClassicResult {
    /// `apoe`, `f5_leiden`, ...
    pub id: &'static str,
    pub gene: &'static str,
    /// Translation key of the result: `e3_e4`, `normal`, `heterozygous`...
    pub result: String,
    /// Copies of the variant of interest, when that makes sense.
    pub copies: Option<u8>,
    /// ClinVar's review stars of its variants as a level (the fewest stars), lowered by
    /// `reading` (decided by the author, 25-nov); `None` when ClinVar has none of them. Set by
    /// `crate::analyse` once the ClinVar entries are known.
    pub reliability: Option<Reliability>,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    /// What the reading of the file is worth (unreadable or ambiguous APOE, HLA tag SNPs, ABO).
    #[serde(skip)]
    pub reading: Reliability,
    /// What was read in the file, to show it.
    pub observed: Vec<Observed>,
    /// rsids of the markers that were not in the file.
    pub missing: Vec<u32>,
    /// Filled in by `analyse` when ClinVar has the marker.
    pub clinvar: Vec<ClinVarRef>,
}

/// Where a marker is: rsid, chromosome (23 = X), GRCh37 and GRCh38 positions and the plus
/// strand alleles; `alt` is the allele of interest.
#[derive(Clone, Copy)]
struct Site {
    rsid: u32,
    chrom: u8,
    pos37: u32,
    pos38: u32,
    reference: &'static str,
    alt: &'static str,
}

const fn site(rsid: u32, chrom: u8, pos37: u32, pos38: u32, reference: &'static str, alt: &'static str) -> Site {
    Site { rsid, chrom, pos37, pos38, reference, alt }
}

/// Simple one-SNP markers: id, gene and where it is; the result follows the copies of `alt`.
struct Simple {
    id: &'static str,
    gene: &'static str,
    site: Site,
}

const SIMPLE: &[Simple] = &[
    Simple { id: "f5_leiden", gene: "F5", site: site(6025, 1, 169519049, 169549811, "C", "T") },
    Simple { id: "f2_g20210a", gene: "F2", site: site(1799963, 11, 46761055, 46739505, "G", "A") },
    Simple { id: "hfe_c282y", gene: "HFE", site: site(1800562, 6, 26093141, 26092913, "G", "A") },
    Simple { id: "hfe_h63d", gene: "HFE", site: site(1799945, 6, 26091179, 26090951, "C", "G") },
    Simple { id: "serpina1_z", gene: "SERPINA1", site: site(28929474, 14, 94844947, 94378610, "C", "T") },
    Simple { id: "serpina1_s", gene: "SERPINA1", site: site(17580, 14, 94847262, 94380925, "T", "A") },
    Simple { id: "g6pd_a_minus", gene: "G6PD", site: site(1050828, 23, 153764217, 154536002, "C", "T") },
    Simple { id: "g6pd_mediterranean", gene: "G6PD", site: site(5030868, 23, 153762634, 154534419, "G", "A") },
    Simple { id: "bche_atypical", gene: "BCHE", site: site(1799807, 3, 165548529, 165830741, "T", "C") },
    Simple { id: "bche_k", gene: "BCHE", site: site(1803274, 3, 165491280, 165773492, "C", "T") },
    // Lactase persistence: A = keeps digesting lactose as an adult (European variant).
    Simple { id: "lactase", gene: "MCM6/LCT", site: site(4988235, 2, 136608646, 135851076, "G", "A") },
    // Coeliac disease tag SNPs (Monsuur et al. 2008): T tags HLA-DQ2.5, C tags HLA-DQ8.
    Simple { id: "hla_dq2_5", gene: "HLA-DQA1/DQB1", site: site(2187668, 6, 32605884, 32638107, "C", "T") },
    Simple { id: "hla_dq8", gene: "HLA-DQB1", site: site(7454108, 6, 32681483, 32713706, "T", "C") },
];

/// APOE: ε4 carries C at rs429358; ε2 carries T at rs7412.
const APOE_E4: Site = site(429358, 19, 45411941, 44908684, "T", "C");
const APOE_E2: Site = site(7412, 19, 45412079, 44908822, "C", "T");

/// Every rsid used here, so the generic ClinVar list does not repeat them.
pub fn classic_rsids() -> Vec<u32> {
    let mut v: Vec<u32> = SIMPLE.iter().map(|s| s.site.rsid).collect();
    v.extend([APOE_E4.rsid, APOE_E2.rsid]);
    v.extend(crate::abo::MARKERS.iter().map(|m| m.rsid));
    v
}

/// What the file says of a marker: its genotype, the copies of the allele of interest
/// (`None` when the alleles read are not the marker's on either strand: a chip's `DD`, other
/// bases) and whether they fit only on the other strand.
type Read = (Genotype, Option<u8>, bool);

/// The genotype of a marker and the copies of its allele of interest: by rsid (vendors
/// report on the plus strand, as the table above; the other strand is tried, except for an
/// A/T or C/G pair) when that line is at the marker's position (GRCh38 for a file on GRCh38,
/// GRCh37 otherwise; `to37` moves a file on GRCh36 to GRCh37) or, when the file does not name
/// the marker so, at its position on the file's build with alleles that fit and read, not
/// deduced.
fn observed(g: &Genome, s: &Site, to37: Option<&ToDbBuild>) -> Option<Read> {
    let chrom = Chrom::autosome(s.chrom).or((s.chrom == 23).then_some(Chrom::X))?;
    let (db_build, db_pos) = if g.build == Build::GRCh38 { (Build::GRCh38, s.pos38) } else { (Build::GRCh37, s.pos37) };
    if let Some(v) = g.by_rsid(s.rsid).filter(|v| v.genotype.is_called() && named_line_is_here(g, v, chrom, db_pos, db_build, to37)) {
        return Some(match crate::findings::dosage(v, s.reference, s.alt) {
            Some((n, flipped, false)) => (v.genotype.clone(), Some(n), flipped),
            _ => (v.genotype.clone(), None, false),
        });
    }
    let pos = match g.build {
        Build::GRCh37 => s.pos37,
        Build::GRCh38 => s.pos38,
        _ => return None,
    };
    // Only what the file read: these results have no mark for a genotype deduced by
    // imputation (the deduced lines have no rsid, so they never came in by rsid either).
    let found = g.at(chrom, pos).iter().filter(|v| v.genotype.is_called() && v.imputed.is_none()).find_map(|v| match crate::findings::dosage(v, s.reference, s.alt) {
        Some((n, flipped, false)) => Some((v.genotype.clone(), Some(n), flipped)),
        _ => None,
    });
    if found.is_some() || g.by_rsid(s.rsid).is_some() || !g.absent_is_reference(chrom, pos) {
        return found;
    }
    // Not listed in a gVCF block or a whole genome: the reference, one copy on the X of a
    // man (outside the pseudoautosomal regions, where these markers are), two otherwise.
    let r = Allele::from_seq(s.reference);
    match (chrom == Chrom::X, g.sex) {
        (false, _) | (true, dna_core::Sex::Female) => Some((Genotype::Diploid(r.clone(), r), Some(0), false)),
        (true, dna_core::Sex::Male) => Some((Genotype::Haploid(r), Some(0), false)),
        (true, _) => None,
    }
}

/// On the X of a man (one copy): a diploid call is that one allele written twice; two
/// different alleles cannot be read (`None`).
fn on_one_x(g: &Genome, s: &Site, gt: &Genotype, n: u8) -> Option<(Genotype, u8)> {
    let pos = if g.build == Build::GRCh38 { s.pos38 } else { s.pos37 };
    if s.chrom != 23 || !dna_core::sex::one_x_copy(g.sex, g.build, Chrom::X, pos) {
        return Some((gt.clone(), n));
    }
    match gt {
        Genotype::Diploid(a, b) if a == b => Some((Genotype::Haploid(a.clone()), n / 2)),
        Genotype::Diploid(..) => None,
        _ => Some((gt.clone(), n)),
    }
}

/// `to37`: the file's build to GRCh37, for a file on GRCh36 (`ToDbBuild::load`); without it
/// the line named by a marker's rsid is not checked there.
pub fn analyse(g: &Genome, to37: Option<&ToDbBuild>) -> Vec<ClassicResult> {
    let mut out = Vec::new();
    out.push(apoe(g, to37));
    for s in SIMPLE {
        let mut r = ClassicResult {
            id: s.id,
            gene: s.gene,
            result: "not_tested".into(),
            copies: None,
            reliability: None,
            source_level: None,
            reading: Reliability::Good,
            observed: vec![],
            missing: vec![],
            clinvar: vec![],
        };
        match observed(g, &s.site, to37) {
            None => r.missing.push(s.site.rsid),
            Some((gt, None, _)) => {
                // Alleles that are not the marker's: not read, never "normal".
                r.observed.push(Observed { rsid: s.site.rsid, genotype: gt.display() });
                r.result = "mismatch".into();
                r.reading = Reliability::Poor;
            }
            Some((gt, Some(n), flipped)) => {
                r.observed.push(Observed { rsid: s.site.rsid, genotype: gt.display() });
                let Some((gt, n)) = on_one_x(g, &s.site, &gt, n) else {
                    r.result = "male_x_heterozygous".into();
                    r.reading = Reliability::Poor;
                    out.push(r);
                    continue;
                };
                let gt = &gt;
                r.copies = Some(n);
                if flipped {
                    r.reading = Reliability::Fair;
                }
                r.result = match (gt, n) {
                    (Genotype::Haploid(_), 1) => "hemizygous",
                    (_, 0) => "none",
                    (_, 1) => "heterozygous",
                    _ => "homozygous",
                }
                .into();
                if s.id.starts_with("hla_") {
                    r.reading = Reliability::Fair;
                }
            }
        }
        out.push(r);
    }
    out.push(abo(g, to37));
    out
}

fn apoe(g: &Genome, to37: Option<&ToDbBuild>) -> ClassicResult {
    let mut r = ClassicResult {
        id: "apoe",
        gene: "APOE",
        result: "not_tested".into(),
        copies: None,
        reliability: None,
        source_level: None,
        reading: Reliability::Good,
        observed: vec![],
        missing: vec![],
        clinvar: vec![],
    };
    let a = observed(g, &APOE_E4, to37);
    let b = observed(g, &APOE_E2, to37);
    for (rs, gt) in [(APOE_E4.rsid, &a), (APOE_E2.rsid, &b)] {
        match gt {
            Some((gt, ..)) => r.observed.push(Observed { rsid: rs, genotype: gt.display() }),
            None => r.missing.push(rs),
        }
    }
    let (Some((_, n4, f4)), Some((_, n2, f2))) = (a, b) else { return r };
    if f4 || f2 {
        r.reading = Reliability::Fair;
    }
    // ε4 carries C at rs429358; ε2 carries T at rs7412; ε3 has neither.
    let (Some(n4), Some(n2)) = (n4, n2) else {
        r.result = "unreadable".into();
        r.reading = Reliability::Poor;
        return r;
    };
    if n4 + n2 > 2 {
        r.result = "unreadable".into();
        r.reading = Reliability::Poor;
        return r;
    }
    let mut alleles = vec![];
    alleles.extend(std::iter::repeat_n("e2", n2 as usize));
    alleles.extend(std::iter::repeat_n("e3", (2 - n2 - n4) as usize));
    alleles.extend(std::iter::repeat_n("e4", n4 as usize));
    r.result = alleles.join("_");
    r.copies = Some(n4);
    if n2 == 1 && n4 == 1 {
        // ε2/ε4 and the very rare ε1/ε3 look the same without phase.
        r.reading = Reliability::Fair;
    }
    r
}

/// ABO estimate: the same calculation as the blood groups of Traits (`crate::abo`).
fn abo(g: &Genome, to37: Option<&ToDbBuild>) -> ClassicResult {
    let c = crate::abo::call(g, to37);
    ClassicResult {
        id: "abo",
        gene: "ABO",
        result: c.result.into(),
        copies: None,
        reliability: None,
        source_level: None,
        reading: c.reliability,
        observed: c.observed(),
        missing: c.missing,
        clinvar: vec![],
    }
}
