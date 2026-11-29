//! Matching the file against ClinVar and grading how far each finding can be trusted.

use crate::classic::Reliability;
use crate::names::{ConditionName, Namer};
use dna_core::{Allele, Build, Chrom, Genome, Genotype, Variant};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Pathogenic,
    LikelyPathogenic,
    Conflicting,
    RiskFactor,
    DrugResponse,
    Protective,
    Other,
}

impl Category {
    pub fn from_clinvar(sig: &str) -> Category {
        let s = sig.to_ascii_lowercase();
        if s.starts_with("conflicting") {
            Category::Conflicting
        } else if s.starts_with("pathogenic") {
            Category::Pathogenic
        } else if s.starts_with("likely pathogenic") {
            Category::LikelyPathogenic
        } else if s.contains("risk") {
            Category::RiskFactor
        } else if s.contains("drug response") {
            Category::DrugResponse
        } else if s.contains("protective") {
            Category::Protective
        } else {
            Category::Other
        }
    }

    pub fn is_disease(self) -> bool {
        matches!(self, Category::Pathogenic | Category::LikelyPathogenic | Category::Conflicting)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Zygosity {
    Heterozygous,
    Homozygous,
    Hemizygous,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Interpretation {
    /// One copy in a gene where disease needs two: usually no symptoms.
    Carrier,
    /// Two copies in a recessive gene.
    BothCopies,
    /// Two different variants in the same recessive gene; whether they sit on the same
    /// copy cannot be known from this file.
    PossibleCompoundHeterozygous,
    /// One copy is enough to raise the risk (dominant, or X-linked in males).
    AtRisk,
    /// No curated inheritance for this gene.
    UnknownInheritance,
    /// Risk factors, drug response, protective: information, not a disease variant.
    Informational,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// Very rare variant read by a chip: most such "pathogenic" calls are false
    /// (Weedon et al., BMJ 2021).
    ChipRare,
    /// Chip insertion/deletion call without the sequence.
    ChipIndel,
    NoReviewCriteria,
    SingleSubmitter,
    ConflictingClassifications,
    /// The file reports the other strand.
    StrandFlipped,
    /// Frequent in the population: unlikely to cause serious disease on its own.
    CommonAllele,
    LowPenetrance,
    /// Deduced by imputation, not read.
    Imputed,
    /// Read by sequencing in a gene with a nearly identical pseudogene or copy
    /// (`PSEUDOGENE_GENES`): short reads of the other copy may be taken for this one.
    Pseudogene,
    /// Read by its position on the mitochondria, and nothing tells for sure whether the file
    /// numbers it on the rCRS or on the Yoruba sequence of UCSC hg19's `chrM`, two bases apart
    /// (`dna_core::mt::decide`).
    MtNumbering,
}

/// Genes with a pseudogene or a copy so alike that short sequencing reads cannot always tell
/// them apart, so that a variant of the other copy shows up as this gene's: gene and the
/// copy. Only genes where the whole gene, or the part with its usual variants, is affected,
/// and the problem is published:
/// * GBA1 (GBAP1, 96 % alike; p.L483P, alias L444P, comes from the pseudogene by gene
///   conversion): Toffoli M et al., Commun Biol 2022;5:670. In the PGP genomes of Complete
///   Genomics, 6 of 15 healthy people came out with two copies of L444P
///   (`docs/aciertos-salud.md`).
/// * SMN1 and SMN2, NCF1 (NCF1B, NCF1C): Wagner J et al., Nat Biotechnol 2022;40:672-680
///   (genes in large segmental duplications where short reads miss variants).
/// * CYP21A2 (CYP21A1P), PMS2 (PMS2CL), HBA1 and HBA2 (each other), STRC (STRCP1), CYP2D6
///   (CYP2D7): the best known cases in clinical sequencing (Mandelker D et al., Genet Med
///   2016;18:1282-1289, PMID 27228465: a catalogue of the highly homologous regions of the
///   exome that short reads cannot analyse; its gene list is behind a paywall, not read).
///   Checked in the abstracts: CYP21A2, HBA1/HBA2 and PMS2, Lee CY et al., Hum Genet
///   2021;140:477-492 (PMID 32915251); PMS2, Vaughn CP et al., Hum Mutat 2010;31:588-593
///   (PMID 20205264); STRC, 99.6 % alike its pseudogene, Mandelker D et al., J Mol Diagn
///   2014;16:639-647 (PMID 25157971); CYP2D6, Chen X et al., Pharmacogenomics J
///   2021;21:251-261 (PMID 33462347).
///
/// Genes where only a few exons are alike (PKD1, VWF, CHEK2…) are left out: the warning
/// would fall on many variants that are read well.
pub const PSEUDOGENE_GENES: &[(&str, &str)] = &[
    ("GBA1", "GBAP1"),
    ("GBA", "GBAP1"),
    ("SMN1", "SMN2"),
    ("SMN2", "SMN1"),
    ("NCF1", "NCF1B, NCF1C"),
    ("CYP21A2", "CYP21A1P"),
    ("PMS2", "PMS2CL"),
    ("HBA1", "HBA2"),
    ("HBA2", "HBA1"),
    ("STRC", "STRCP1"),
    ("CYP2D6", "CYP2D7"),
];

/// Whether any of these genes has a nearly identical pseudogene or copy.
pub fn has_pseudogene(genes: &[String]) -> bool {
    genes.iter().any(|g| PSEUDOGENE_GENES.iter().any(|(p, _)| p == g))
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub variation_id: Option<i64>,
    pub rsid: Option<i64>,
    pub chrom: String,
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub genes: Vec<String>,
    pub conditions: Vec<ConditionName>,
    /// What ClinGen says about these genes: which diseases, how strong the evidence is.
    pub gene_validity: Vec<GeneDisease>,
    pub significance: String,
    pub category: Category,
    pub stars: u8,
    pub review: String,
    pub consequence: Vec<String>,
    pub allele_frequency: Option<f64>,
    /// Where the frequency comes from: gnomAD, 1000 Genomes or ClinVar.
    pub frequency_source: Option<String>,
    /// AlphaMissense pathogenicity (0-1) and CADD PHRED, when those databases have it.
    pub alphamissense: Option<f32>,
    pub cadd: Option<f32>,
    pub genotype: String,
    /// Deduced by imputation (with the probability of the genotype), not read.
    pub imputed: Option<f32>,
    pub copies: u8,
    pub zygosity: Zygosity,
    pub acmg: bool,
    pub inheritance: Vec<String>,
    pub interpretation: Interpretation,
    pub reliability: Reliability,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub reasons: Vec<Reason>,
    /// Taken from the ClinVar file of the other build (`GRCh38` or `GRCh37`), moved to
    /// this one: ClinVar's file for this build does not have it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifted_from: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Coverage {
    /// Pathogenic / likely pathogenic positions in ClinVar.
    pub pathogenic_total: u64,
    /// Of those, how many the file has a call for.
    pub pathogenic_tested: u64,
    pub acmg_total: u64,
    pub acmg_tested: u64,
    /// Positions where the file has a call whose alleles do not fit ClinVar.
    pub allele_mismatches: u64,
    /// Skipped because the "variant" is the common allele (the reference carries the rare one).
    pub reference_is_minor: u64,
    /// Disease positions the chip reports only as insertion/deletion (`I`/`D`). Each
    /// vendor uses those letters its own way, so they are never interpreted.
    pub chip_indel_sites: u64,
    /// Genes with such positions, to say where the file says nothing.
    pub chip_indel_genes: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneDisease {
    pub gene: String,
    pub disease: ConditionName,
    pub moi: String,
    /// Definitive, Strong, Moderate, Limited, Disputed, Refuted...
    pub classification: String,
    /// Link to the ClinGen report.
    pub report: String,
}

/// One ClinGen gene-disease curation (English label and MONDO id).
#[derive(Clone)]
pub struct Curation {
    pub disease: String,
    pub mondo: String,
    pub moi: String,
    pub classification: String,
    pub report: String,
}

pub struct ClinVarRow {
    pub chrom: u8,
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub rsid: Option<i64>,
    pub vid: Option<i64>,
    pub sig: String,
    pub stars: u8,
    pub review: String,
    pub conditions: String,
    pub condition_ids: String,
    pub genes: String,
    pub consequence: String,
    pub af: Option<f64>,
    pub af_source: Option<&'static str>,
    /// See `Finding::lifted_from`.
    pub lifted_from: Option<String>,
}

pub struct Inheritance {
    /// gene -> modes of inheritance (AD, AR, XL, ...) with at least moderate evidence.
    pub by_gene: HashMap<String, Vec<String>>,
    /// gene -> every ClinGen curation.
    pub curations: HashMap<String, Vec<Curation>>,
}

pub struct MatchOptions<'a> {
    /// Medicines section: keep only drug responses; Health: everything else.
    pub drugs: bool,
    /// Build of the ClinVar file being used.
    pub db_build: Build,
    pub acmg: &'a HashSet<&'static str>,
    pub skip_rsids: &'a HashSet<u32>,
    /// The file's positions moved to `db_build`, when the file is on another build
    /// (`ToDbBuild::load`; see `file_lines`).
    pub to_db: Option<&'a ToDbBuild>,
}

/// Moves positions of the file's build to the build of ClinVar's file, with the UCSC chains
/// (one or two steps), to check where a line named by an rsid is.
pub struct ToDbBuild {
    steps: Vec<dna_db::liftover::Liftover>,
}

impl ToDbBuild {
    /// `None` on the same build, or when a chain it needs is not installed.
    pub fn load(store: &dna_db::Store, from: Build, to: Build) -> Option<ToDbBuild> {
        let ids: &[&str] = match (from, to) {
            (Build::GRCh36, Build::GRCh37) => &["liftover_grch36"],
            (Build::GRCh38, Build::GRCh37) => &["liftover_grch38"],
            (Build::GRCh37, Build::GRCh38) => &["chain_grch37_38"],
            (Build::GRCh36, Build::GRCh38) => &["liftover_grch36", "chain_grch37_38"],
            _ => return None,
        };
        let steps = ids
            .iter()
            .map(|id| store.open(id).ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()))
            .collect::<Option<Vec<_>>>()?;
        Some(ToDbBuild { steps })
    }

    pub fn map(&self, chrom: u8, pos: u32) -> Option<(u8, u32)> {
        self.steps.iter().try_fold((chrom, pos), |(c, p), l| l.map(c, p))
    }
}

/// On the mitochondria, files give positions on the rCRS (as ClinVar) or on the older
/// sequence of hg18 and hg19 (NC_001807); the two are at most 2 bases apart (UCSC chains
/// between hg19 and hg38).
const MT_SHIFT: u32 = 2;

/// The lines of the file for a ClinVar row (`chrom`, `pos` on `db_build`): on the same build,
/// and on the mitochondria on any build (`Genome::mt_from`), those at the row's position. When
/// the file has nothing there, or is on another build, the
/// line it names with the row's rsid, but only if that line is at the row's position (moved to
/// `db_build` with `to_db`; not checked without it): a chip can name with a gene's rsid a probe
/// somewhere else, and the genotype is that place's. 23andMe puts rs421016 (GBA1 L444P) some
/// 20 kb away, in the pseudogene GBAP1, whose reference base is the variant's: taken by its
/// rsid, everybody would carry L444P in two copies. The rsid is still enough on the
/// mitochondria (`MT_SHIFT`) and for a chip's insertion or deletion call (`I`/`D`), which is
/// never read as a variant, only counted.
///
/// No other line named by the rsid elsewhere is taken. In the 120 real 23andMe files of the
/// test bench (builds 36 and 37; `dna-testbench accuracy rsid-elsewhere`,
/// `docs/aciertos-salud.md`, fault 11) the single-base probes so named are 26: in 15 the other
/// position has the same reference base as ClinVar's (HBA1 at HBA2's place, MSH2, MLH1, OTC,
/// COL1A1, COL1A2, VWF, CYP21A2 at CYP21A1P's), so a reading cannot tell the two places
/// apart; in 3 the chip reads the other position's reference (VHL rs5030814, MLH1
/// rs63751664) or its complement (GLB1 rs72555393); the rest are on another chromosome.
/// None can be shown to be ClinVar's variant from the file and the installed databases.
pub fn file_lines<'a>(g: &'a Genome, chrom: Chrom, pos: u32, rsid: Option<i64>, db_build: Build, to_db: Option<&ToDbBuild>) -> Vec<&'a Variant> {
    // The mitochondria at the file's own numbering (`Genome::mt`): a file on GRCh37 can carry
    // hg19's `chrM` (the Yoruba sequence), two bases away from ClinVar's rCRS. It is the same
    // sequence on every build, so it is read by position on any build (a 23andMe of build 36
    // too, on the Yoruba numbering), not by the rsid alone.
    let here = if chrom == Chrom::MT { g.mt_from(db_build, pos) } else { Some(pos) };
    let by_position = g.build == db_build || chrom == Chrom::MT;
    if by_position && let Some(pos) = here {
        let at = g.at(chrom, pos);
        if !at.is_empty() {
            return at.iter().collect();
        }
    }
    match rsid.and_then(|r| u32::try_from(r).ok()).and_then(|r| g.by_rsid(r)) {
        Some(v) if named_line_is_here(g, v, chrom, pos, db_build, to_db) => vec![v],
        _ => Vec::new(),
    }
}

/// Whether `v`, the line a file names with a variant's rsid, is that variant, at `pos` on
/// `db_build` (see `file_lines`). On the same build, only at that position; on another, where
/// `to_db` (the file's build to `db_build`) moves it there, and anywhere when that chain is
/// not installed. Always on the mitochondria within `MT_SHIFT`, and always for a chip's
/// insertion or deletion call. The same rule for every reading that looks a variant up by its
/// rsid: Health, Medicines (ClinVar and CPIC), the classic tests and ABO.
pub fn named_line_is_here(g: &Genome, v: &Variant, chrom: Chrom, pos: u32, db_build: Build, to_db: Option<&ToDbBuild>) -> bool {
    let alleles = v.genotype.alleles();
    let chip_indel = !alleles.is_empty() && alleles.iter().all(|a| a.is_chip_indel());
    if v.chrom != chrom {
        false
    } else if chrom == Chrom::MT {
        v.pos.abs_diff(pos) <= MT_SHIFT
    } else if chip_indel {
        true
    } else if g.build == db_build {
        v.pos == pos
    } else {
        to_db.is_none_or(|t| t.map(v.chrom.index(), v.pos) == Some((chrom.index(), pos)))
    }
}

/// How many copies of `alt` the genotype carries, or `None` if the alleles do not fit.
/// Returns also whether the file was on the other strand.
pub fn dosage(v: &Variant, reference: &str, alt: &str) -> Option<(u8, bool, bool)> {
    let gt = &v.genotype;
    let alleles = gt.alleles();
    if alleles.is_empty() {
        return None;
    }
    let snv = reference.len() == 1 && alt.len() == 1;
    if snv {
        if !alleles.iter().all(|a| a.is_single_base()) {
            return None;
        }
        let r = Allele::from_seq(reference);
        let a = Allele::from_seq(alt);
        if alleles.iter().all(|x| **x == r || **x == a) {
            return Some((alleles.iter().filter(|x| ***x == a).count() as u8, false, false));
        }
        let palindromic = r.complement().as_ref() == Some(&a);
        if !palindromic {
            let comp: Vec<Allele> = alleles.iter().filter_map(|x| x.complement()).collect();
            if comp.len() == alleles.len() && comp.iter().all(|x| *x == r || *x == a) {
                return Some((comp.iter().filter(|x| **x == a).count() as u8, true, false));
            }
        }
        return None;
    }
    // Insertions, deletions and longer changes.
    if alleles.iter().all(|a| a.is_chip_indel()) {
        let deletion = reference.len() > alt.len();
        let insertion = alt.len() > reference.len();
        if !deletion && !insertion {
            return None;
        }
        let alt_call = if deletion { Allele::Del } else { Allele::Ins };
        return Some((alleles.iter().filter(|x| ***x == alt_call).count() as u8, false, true));
    }
    // VCF: exact sequences, same left-aligned reference.
    let vref = v.reference.as_deref()?;
    if !vref.eq_ignore_ascii_case(reference) {
        return None;
    }
    Some((alleles.iter().filter(|x| x.matches_seq(alt)).count() as u8, false, false))
}

fn split(s: &str) -> Vec<String> {
    s.split('|').filter(|x| !x.is_empty()).map(str::to_string).collect()
}

/// Match every ClinVar row against the file.
pub fn match_rows(
    g: &Genome,
    rows: impl Iterator<Item = ClinVarRow>,
    inh: &Inheritance,
    namer: &Namer,
    opt: &MatchOptions,
) -> (Vec<Finding>, Coverage) {
    let chip = g.format.is_chip();
    let mut cov = Coverage::default();
    let mut out = Vec::new();
    let mut indel_genes: HashSet<String> = HashSet::new();
    for row in rows {
        let disease = Category::from_clinvar(&row.sig).is_disease()
            && !row.sig.to_ascii_lowercase().starts_with("conflicting");
        let genes = split(&row.genes);
        let acmg = genes.iter().any(|x| opt.acmg.contains(x.as_str()));
        if disease {
            cov.pathogenic_total += 1;
            if acmg {
                cov.acmg_total += 1;
            }
        }
        if row.rsid.is_some_and(|r| u32::try_from(r).is_ok_and(|r| opt.skip_rsids.contains(&r))) {
            continue;
        }
        let Some(chrom) = (match row.chrom {
            1..=22 => Chrom::autosome(row.chrom),
            23 => Some(Chrom::X),
            24 => Some(Chrom::Y),
            25 => Some(Chrom::MT),
            _ => None,
        }) else {
            continue;
        };
        let candidates = file_lines(g, chrom, row.pos, row.rsid, opt.db_build, opt.to_db);
        let called: Vec<&Variant> = candidates.into_iter().filter(|v| v.genotype.is_called()).collect();
        if called.is_empty() {
            continue;
        }
        let mut result = None;
        for v in &called {
            if let Some(d) = dosage(v, &row.reference, &row.alternate) {
                result = Some((*v, d));
                if d.0 > 0 {
                    break;
                }
            }
        }
        let Some((v, (copies, flipped, chip_indel))) = result else {
            cov.allele_mismatches += 1;
            continue;
        };
        if chip_indel {
            if disease {
                cov.chip_indel_sites += 1;
                indel_genes.extend(genes.iter().cloned());
            }
            continue;
        }
        // A rare variant that only fits on the other strand is far more likely a
        // probe problem than a real finding.
        if flipped && row.af.is_none_or(|f| f < 0.01) {
            cov.allele_mismatches += 1;
            continue;
        }
        // The X of a man has one copy: two different alleles cannot be read, and two equal
        // ones are one copy.
        let one_copy = dna_core::sex::one_x_copy(g.sex, g.build, v.chrom, v.pos);
        if one_copy && v.genotype.is_heterozygous() {
            cov.allele_mismatches += 1;
            continue;
        }
        let copies = if one_copy && matches!(v.genotype, Genotype::Diploid(..)) { copies / 2 } else { copies };
        if disease {
            cov.pathogenic_tested += 1;
            if acmg {
                cov.acmg_tested += 1;
            }
        }
        if copies == 0 {
            continue;
        }
        if row.af.is_some_and(|f| f >= 0.5) {
            cov.reference_is_minor += 1;
            continue;
        }
        let category = Category::from_clinvar(&row.sig);
        // Drug responses belong to the Medicines section, the rest to Health.
        if (category == Category::DrugResponse) != opt.drugs {
            continue;
        }
        let zygosity = match (&v.genotype, copies) {
            (Genotype::Haploid(_), _) => Zygosity::Hemizygous,
            _ if one_copy => Zygosity::Hemizygous,
            (_, 1) => Zygosity::Heterozygous,
            _ => Zygosity::Homozygous,
        };
        let mut reasons = Vec::new();
        let rare = row.af.is_none_or(|f| f < 0.0001);
        if chip && category.is_disease() && rare {
            reasons.push(Reason::ChipRare);
        }
        match row.stars {
            0 => reasons.push(Reason::NoReviewCriteria),
            1 if category != Category::Conflicting => reasons.push(Reason::SingleSubmitter),
            _ => {}
        }
        if category == Category::Conflicting {
            reasons.push(Reason::ConflictingClassifications);
        }
        if flipped {
            reasons.push(Reason::StrandFlipped);
        }
        if category.is_disease() && row.af.is_some_and(|f| f >= 0.05) {
            reasons.push(Reason::CommonAllele);
        }
        if row.sig.to_ascii_lowercase().contains("low penetrance") {
            reasons.push(Reason::LowPenetrance);
        }
        if v.imputed.is_some() {
            reasons.push(Reason::Imputed);
        }
        // Read by its position on the mitochondria, on a numbering that is not sure (a line
        // named by the variant's rsid is not in doubt).
        if v.chrom == Chrom::MT && g.mt.unsure_at(v.pos) && (row.rsid.is_none() || v.rsid.map(i64::from) != row.rsid) {
            reasons.push(Reason::MtNumbering);
        }
        // Sequencing in a gene with a pseudogene: the variant may belong to the other copy.
        // A chip reads with probes, not short reads; its own problems are `ChipRare`.
        if !chip && has_pseudogene(&genes) {
            reasons.push(Reason::Pseudogene);
        }
        // ClinVar's own level (its review) and what the reading of your file is worth: the
        // result keeps the worse, and the card warns when the reading lowered it.
        let source = if reasons.iter().any(|r| matches!(r, Reason::NoReviewCriteria)) {
            Reliability::Poor
        } else if reasons.iter().any(|r| matches!(r, Reason::SingleSubmitter | Reason::ConflictingClassifications)) {
            Reliability::Fair
        } else {
            Reliability::Good
        };
        let read = if reasons.iter().any(|r| matches!(r, Reason::ChipRare | Reason::ChipIndel | Reason::Imputed | Reason::Pseudogene | Reason::MtNumbering)) {
            Reliability::Poor
        } else if reasons.iter().any(|r| matches!(r, Reason::StrandFlipped))
            || (chip && category.is_disease() && row.af.is_none_or(|f| f < 0.001))
        {
            Reliability::Fair
        } else {
            Reliability::Good
        };
        let reliability = source.worse(read);
        let source_level = (reliability != source).then_some(source);
        let inheritance: Vec<String> = {
            let mut m: Vec<String> = genes.iter().flat_map(|x| inh.by_gene.get(x).cloned().unwrap_or_default()).collect();
            m.sort();
            m.dedup();
            m
        };
        let interpretation = interpret(category, &inheritance, zygosity);
        let ids: Vec<&str> = row.condition_ids.split('|').collect();
        let conditions: Vec<ConditionName> = row
            .conditions
            .split('|')
            .enumerate()
            // ClinVar writes "." (or "-") where a submission names no condition.
            .filter(|(_, c)| c.trim().len() > 1)
            .map(|(i, c)| namer.name(c, ids.get(i).copied().unwrap_or("")))
            .collect();
        let gene_validity: Vec<GeneDisease> = genes
            .iter()
            .flat_map(|gname| {
                inh.curations.get(gname).into_iter().flatten().map(move |c| GeneDisease {
                    gene: gname.clone(),
                    disease: namer.name(&c.disease, &c.mondo),
                    moi: c.moi.clone(),
                    classification: c.classification.clone(),
                    report: c.report.clone(),
                })
            })
            .collect();
        out.push(Finding {
            variation_id: row.vid,
            rsid: row.rsid,
            chrom: chrom.to_string(),
            pos: row.pos,
            reference: row.reference,
            alternate: row.alternate,
            genes,
            conditions,
            gene_validity,
            significance: row.sig,
            category,
            stars: row.stars,
            review: row.review,
            consequence: split(&row.consequence),
            allele_frequency: row.af,
            frequency_source: row.af.map(|_| row.af_source.unwrap_or("ClinVar").to_string()),
            alphamissense: None,
            cadd: None,
            genotype: v.genotype.display(),
            imputed: v.imputed,
            copies,
            zygosity,
            acmg,
            inheritance,
            interpretation,
            reliability,
            source_level,
            reasons,
            lifted_from: row.lifted_from,
        });
    }
    cov.chip_indel_genes = indel_genes.into_iter().collect();
    cov.chip_indel_genes.sort();
    mark_compound_heterozygotes(&mut out);
    out.sort_by(|a, b| {
        (a.category, a.reliability.rank(), !a.acmg, &a.genes).cmp(&(b.category, b.reliability.rank(), !b.acmg, &b.genes))
    });
    (out, cov)
}

pub fn interpret(category: Category, moi: &[String], z: Zygosity) -> Interpretation {
    if !category.is_disease() {
        return Interpretation::Informational;
    }
    let has = |m: &str| moi.iter().any(|x| x == m);
    let dominant = has("AD") || has("SD");
    let recessive = has("AR");
    let x_linked = moi.iter().any(|x| x.starts_with("XL") || x == "XLR" || x == "XLD");
    match z {
        Zygosity::Hemizygous if x_linked || has("MT") => Interpretation::AtRisk,
        _ if dominant => Interpretation::AtRisk,
        Zygosity::Homozygous if recessive || x_linked => Interpretation::BothCopies,
        Zygosity::Heterozygous if recessive || x_linked => Interpretation::Carrier,
        _ => Interpretation::UnknownInheritance,
    }
}

/// Two or more different disease variants, one copy each, in the same recessive gene.
fn mark_compound_heterozygotes(f: &mut [Finding]) {
    let mut per_gene: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, x) in f.iter().enumerate() {
        if x.interpretation == Interpretation::Carrier && x.reliability != Reliability::Poor {
            for gname in &x.genes {
                per_gene.entry(gname.clone()).or_default().push(i);
            }
        }
    }
    for idx in per_gene.values().filter(|v| v.len() >= 2) {
        let distinct: HashSet<u32> = idx.iter().map(|&i| f[i].pos).collect();
        if distinct.len() >= 2 {
            for &i in idx {
                f[i].interpretation = Interpretation::PossibleCompoundHeterozygous;
            }
        }
    }
}
