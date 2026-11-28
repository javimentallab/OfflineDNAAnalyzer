//! Carrier compatibility of a couple: genes of recessive diseases where both carry a disease
//! variant (pathogenic or likely pathogenic in ClinVar), and the chance for each child.
//!
//! - Autosomal recessive (ClinGen or GenCC "AR"): a child is affected when it receives a
//!   disease copy from each parent. One copy each: 1 in 4 affected, 1 in 2 carriers.
//! - X-linked: a mother with one copy passes it to half her children: half her sons are
//!   affected, half her daughters carriers. A father with it passes it to all his daughters
//!   (carriers) and none of his sons.
//!
//! With a chip most very rare "pathogenic" calls are false (Weedon et al., BMJ 2021): each
//! reading keeps Health's reliability and the worst of the two decides.

use crate::phase::Origin;
use dna_core::Sex;
use dna_health::classic::Reliability;
use dna_health::disease_variants::DiseaseVariants;
use dna_health::findings::{Category, Finding, Reason, Zygosity};
use dna_health::names::ConditionName;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    AutosomalRecessive,
    XLinked,
}

/// How many disease copies a person has in the gene.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Dose {
    None,
    /// One copy of one variant.
    One,
    /// Two different variants, one copy each: on the same copy or on different ones, the
    /// file cannot tell.
    TwoUnknownPhase,
    /// Two copies of the same variant, or a man's only X.
    Two,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum GeneReason {
    /// Both carry exactly the same variant.
    SameVariant,
    /// Someone has two different variants in the gene: the chance can be higher.
    PhaseUnknown,
    /// The gene also has dominant inheritance curated for some disease.
    AlsoDominant,
    /// X-linked: women with one copy sometimes have symptoms.
    CarrierWomen,
    /// The sex of a file is not known: X-linked chances cannot be given.
    SexUnknown,
    /// Not one man and one woman: the X-linked chances do not apply as such.
    SameSex,
    /// A reading was very rare on a chip, without review, deduced… (see Health).
    WeakReading,
    Imputed,
    /// A man with an X-linked disease variant (only one X): he would be affected.
    HemizygousMan,
}

#[derive(Clone, Debug, Serialize)]
pub struct CarrierVariant {
    pub variation_id: Option<i64>,
    pub rsid: Option<i64>,
    pub chrom: String,
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub genotype: String,
    pub copies: u8,
    pub zygosity: Zygosity,
    pub significance: String,
    pub category: Category,
    pub stars: u8,
    pub allele_frequency: Option<f64>,
    pub frequency_source: Option<String>,
    pub imputed: Option<f32>,
    pub reliability: Reliability,
    /// ClinVar's own level, only when the reading lowered it (Health's, or here: neither
    /// parent carries it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub reasons: Vec<Reason>,
    /// Optional: which of your parents passed it to you, when their files are loaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
}

/// Chance for each child, from 0 to 1.
#[derive(Clone, Debug, Serialize)]
pub struct ChildRisk {
    /// Autosomal: any child. X-linked: not used (see sons and daughters).
    pub affected: Option<f64>,
    /// Upper bound when someone has two variants of unknown phase.
    pub affected_max: Option<f64>,
    pub carrier: Option<f64>,
    pub sons_affected: Option<f64>,
    pub daughters_affected: Option<f64>,
    pub daughters_carriers: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CarrierGene {
    pub gene: String,
    pub mode: Mode,
    /// Modes of inheritance curated for the gene (AR, XL, AD…).
    pub inheritance: Vec<String>,
    pub conditions: Vec<ConditionName>,
    pub you: Vec<CarrierVariant>,
    pub partner: Vec<CarrierVariant>,
    pub you_dose: Dose,
    pub partner_dose: Dose,
    pub risk: ChildRisk,
    /// Of each reading, the most trustworthy variant; the worse of the two decides.
    pub you_reliability: Option<Reliability>,
    pub partner_reliability: Option<Reliability>,
    pub reliability: Reliability,
    /// The same from ClinVar's levels alone, only when the reading lowered it (the card warns).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub reasons: Vec<GeneReason>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CoupleReport {
    pub partner: u32,
    pub you_sex: Sex,
    pub partner_sex: Sex,
    pub genes: Vec<CarrierGene>,
    /// Recessive genes where only one of the two carries something (no risk for the children
    /// from what the files read).
    pub only_you: Vec<String>,
    pub only_partner: Vec<String>,
    pub clinvar_source: String,
    pub clinvar_version: String,
    /// Disease positions of ClinVar read in each file (what could be looked at).
    pub pathogenic_total: u64,
    pub tested_you: u64,
    pub tested_partner: u64,
}

fn best(list: &[CarrierVariant]) -> Option<Reliability> {
    list.iter().map(|v| v.reliability).min_by_key(|r| r.rank())
}

/// The gene's levels: of each reading the most trustworthy variant, the worse of the two;
/// and the same with ClinVar's own levels (before the reading lowered them), when different.
fn gene_levels(you: &[CarrierVariant], partner: &[CarrierVariant]) -> (Option<Reliability>, Option<Reliability>, Reliability, Option<Reliability>) {
    let both = |x: Option<Reliability>, y: Option<Reliability>| match (x, y) {
        (Some(x), Some(y)) => x.worse(y),
        (Some(x), None) | (None, Some(x)) => x,
        (None, None) => Reliability::Poor,
    };
    let base = |l: &[CarrierVariant]| l.iter().map(|v| v.source_level.unwrap_or(v.reliability)).min_by_key(|r| r.rank());
    let (y, p) = (best(you), best(partner));
    let reliability = both(y, p);
    let source = both(base(you), base(partner));
    (y, p, reliability, (source != reliability).then_some(source))
}

fn variant(f: &Finding) -> CarrierVariant {
    CarrierVariant {
        variation_id: f.variation_id,
        rsid: f.rsid,
        chrom: f.chrom.clone(),
        pos: f.pos,
        reference: f.reference.clone(),
        alternate: f.alternate.clone(),
        genotype: f.genotype.clone(),
        copies: f.copies,
        zygosity: f.zygosity,
        significance: f.significance.clone(),
        category: f.category,
        stars: f.stars,
        allele_frequency: f.allele_frequency,
        frequency_source: f.frequency_source.clone(),
        imputed: f.imputed,
        reliability: f.reliability,
        source_level: f.source_level,
        reasons: f.reasons.clone(),
        origin: None,
    }
}

fn dose(list: &[CarrierVariant]) -> Dose {
    if list.iter().any(|v| v.copies >= 2 || v.zygosity == Zygosity::Hemizygous) {
        Dose::Two
    } else if list.iter().map(|v| (v.pos, &v.alternate)).collect::<std::collections::HashSet<_>>().len() >= 2 {
        Dose::TwoUnknownPhase
    } else if list.is_empty() {
        Dose::None
    } else {
        Dose::One
    }
}

/// Chance of passing a disease copy: (lowest, highest).
fn passes(d: Dose) -> (f64, f64) {
    match d {
        Dose::None => (0.0, 0.0),
        Dose::One => (0.5, 0.5),
        Dose::TwoUnknownPhase => (0.5, 1.0),
        Dose::Two => (1.0, 1.0),
    }
}

/// Disease variants of a reading, by gene: only pathogenic and likely pathogenic.
fn by_gene(d: &DiseaseVariants) -> BTreeMap<String, Vec<&Finding>> {
    let mut out: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();
    for f in &d.findings {
        if !matches!(f.category, Category::Pathogenic | Category::LikelyPathogenic) {
            continue;
        }
        // A variant ClinVar lists under several genes (overlapping ones) goes to those with a
        // recessive disease curated by ClinGen, when there are any.
        let curated: Vec<&String> = f
            .genes
            .iter()
            .filter(|g| f.gene_validity.iter().any(|v| &v.gene == *g && (v.moi == "AR" || v.moi.starts_with("XL"))))
            .collect();
        let genes: Vec<&String> = if curated.is_empty() { f.genes.iter().collect() } else { curated };
        for g in genes {
            out.entry(g.clone()).or_default().push(f);
        }
    }
    out
}

fn mode_of(moi: &[String]) -> Option<Mode> {
    if moi.iter().any(|m| m.starts_with("XL")) {
        Some(Mode::XLinked)
    } else if moi.iter().any(|m| m == "AR") {
        Some(Mode::AutosomalRecessive)
    } else {
        None
    }
}

pub fn compare(partner: u32, you_sex: Sex, partner_sex: Sex, you: &DiseaseVariants, other: &DiseaseVariants) -> CoupleReport {
    let a = by_gene(you);
    let b = by_gene(other);
    let mut genes = Vec::new();
    let (mut only_you, mut only_partner) = (Vec::new(), Vec::new());
    let mut names: Vec<&String> = a.keys().chain(b.keys()).collect();
    names.sort();
    names.dedup();
    let sexes_known = you_sex != Sex::Unknown && partner_sex != Sex::Unknown;
    let couple = sexes_known && you_sex != partner_sex;
    for gene in names {
        let ya: Vec<&Finding> = a.get(gene).cloned().unwrap_or_default();
        let pb: Vec<&Finding> = b.get(gene).cloned().unwrap_or_default();
        let mut moi: Vec<String> = ya.iter().chain(&pb).flat_map(|f| f.inheritance.clone()).collect();
        moi.sort();
        moi.dedup();
        let Some(mode) = mode_of(&moi) else { continue };
        let chrom_x = ya.iter().chain(&pb).any(|f| f.chrom == "X");
        let mode = if chrom_x { Mode::XLinked } else { mode };
        let you_v: Vec<CarrierVariant> = ya.iter().map(|f| variant(f)).collect();
        let partner_v: Vec<CarrierVariant> = pb.iter().map(|f| variant(f)).collect();
        if mode == Mode::AutosomalRecessive && (you_v.is_empty() || partner_v.is_empty()) {
            if partner_v.is_empty() {
                only_you.push(gene.clone());
            } else {
                only_partner.push(gene.clone());
            }
            continue;
        }
        let you_dose = dose(&you_v);
        let partner_dose = dose(&partner_v);
        let mut reasons = Vec::new();
        let mut risk = ChildRisk { affected: None, affected_max: None, carrier: None, sons_affected: None, daughters_affected: None, daughters_carriers: None };
        match mode {
            Mode::AutosomalRecessive => {
                let (y0, y1) = passes(you_dose);
                let (p0, p1) = passes(partner_dose);
                risk.affected = Some(y0 * p0);
                if y1 * p1 > y0 * p0 {
                    risk.affected_max = Some(y1 * p1);
                    reasons.push(GeneReason::PhaseUnknown);
                }
                risk.carrier = Some(y0 * (1.0 - p0) + (1.0 - y0) * p0);
            }
            Mode::XLinked => {
                reasons.push(GeneReason::CarrierWomen);
                if !sexes_known {
                    reasons.push(GeneReason::SexUnknown);
                } else if !couple {
                    reasons.push(GeneReason::SameSex);
                } else {
                    let (mother, father) = if you_sex == Sex::Female { (you_dose, partner_dose) } else { (partner_dose, you_dose) };
                    let (m0, m1) = passes(mother);
                    // A man has one X: any disease variant there goes to every daughter.
                    let f = if father == Dose::None { 0.0 } else { 1.0 };
                    risk.sons_affected = Some(m0);
                    risk.daughters_affected = Some(m0 * f);
                    risk.daughters_carriers = Some(m0 * (1.0 - f) + (1.0 - m0) * f);
                    if m1 > m0 {
                        risk.affected_max = Some(m1);
                        reasons.push(GeneReason::PhaseUnknown);
                    }
                    if father != Dose::None {
                        reasons.push(GeneReason::HemizygousMan);
                    }
                }
            }
        }
        if you_v.iter().any(|v| partner_v.iter().any(|w| w.pos == v.pos && w.alternate == v.alternate)) {
            reasons.push(GeneReason::SameVariant);
        }
        if moi.iter().any(|m| m == "AD" || m == "SD" || m == "XLD") {
            reasons.push(GeneReason::AlsoDominant);
        }
        if you_v.iter().chain(&partner_v).any(|v| v.imputed.is_some()) {
            reasons.push(GeneReason::Imputed);
        }
        let (you_rel, partner_rel, reliability, source_level) = gene_levels(&you_v, &partner_v);
        if reliability != Reliability::Good {
            reasons.push(GeneReason::WeakReading);
        }
        let mut conditions: Vec<ConditionName> = Vec::new();
        for f in ya.iter().chain(&pb) {
            for c in &f.conditions {
                if !conditions.iter().any(|x| x.en == c.en) {
                    conditions.push(c.clone());
                }
            }
        }
        reasons.sort();
        reasons.dedup();
        genes.push(CarrierGene {
            gene: gene.clone(),
            mode,
            inheritance: moi,
            conditions,
            you: you_v,
            partner: partner_v,
            you_dose,
            partner_dose,
            risk,
            you_reliability: you_rel,
            partner_reliability: partner_rel,
            reliability,
            source_level,
            reasons,
        });
    }
    // Highest chance first, then the most trustworthy.
    genes.sort_by(|x, y| {
        let p = |g: &CarrierGene| g.risk.affected.or(g.risk.sons_affected).unwrap_or(0.0);
        p(y).total_cmp(&p(x)).then(x.reliability.rank().cmp(&y.reliability.rank())).then(x.gene.cmp(&y.gene))
    });
    CoupleReport {
        partner,
        you_sex,
        partner_sex,
        genes,
        only_you,
        only_partner,
        clinvar_source: you.clinvar_source.to_string(),
        clinvar_version: you.clinvar_version.clone(),
        pathogenic_total: you.coverage.pathogenic_total,
        tested_you: you.coverage.pathogenic_tested,
        tested_partner: other.coverage.pathogenic_tested,
    }
}

/// With your parents' files: the parent each of your variants came from. One that neither
/// parent carries is most likely a reading error: the reading lowers it to "Poor", keeping
/// ClinVar's level in `source_level` (the card warns).
pub fn apply_origins(r: &mut CoupleReport, origins: &[crate::phase::VariantOrigin]) {
    for g in &mut r.genes {
        for v in &mut g.you {
            if let Some(o) = origins.iter().find(|o| o.chrom == v.chrom && o.pos == v.pos && o.alternate == v.alternate) {
                v.origin = Some(o.origin);
                if o.origin == Origin::Neither {
                    let base = v.source_level.unwrap_or(v.reliability);
                    v.reliability = Reliability::Poor;
                    v.source_level = (base != Reliability::Poor).then_some(base);
                }
            }
        }
        (g.you_reliability, g.partner_reliability, g.reliability, g.source_level) = gene_levels(&g.you, &g.partner);
        if g.reliability != Reliability::Good && !g.reasons.contains(&GeneReason::WeakReading) {
            g.reasons.push(GeneReason::WeakReading);
        }
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dna_core::Build;
    use dna_health::findings::{Coverage, Interpretation};

    pub(crate) fn finding(gene: &str, pos: u32, copies: u8, moi: &str, chrom: &str, rel: Reliability) -> Finding {
        Finding {
            variation_id: Some(pos as i64),
            rsid: None,
            chrom: chrom.into(),
            pos,
            reference: "A".into(),
            alternate: "G".into(),
            genes: vec![gene.into()],
            conditions: vec![],
            gene_validity: vec![],
            significance: "Pathogenic".into(),
            category: Category::Pathogenic,
            stars: 2,
            review: String::new(),
            consequence: vec![],
            allele_frequency: Some(0.01),
            frequency_source: None,
            alphamissense: None,
            cadd: None,
            genotype: if copies == 2 { "GG".into() } else { "AG".into() },
            imputed: None,
            copies,
            zygosity: if chrom == "X" && copies == 1 && moi == "male" { Zygosity::Hemizygous } else if copies == 2 { Zygosity::Homozygous } else { Zygosity::Heterozygous },
            acmg: false,
            inheritance: vec![if moi == "male" { "XL".into() } else { moi.into() }],
            interpretation: Interpretation::Carrier,
            reliability: rel,
            source_level: None,
            reasons: vec![],
            lifted_from: None,
        }
    }

    fn dv(f: Vec<Finding>) -> DiseaseVariants {
        DiseaseVariants { findings: f, coverage: Coverage::default(), clinvar_source: "clinvar_grch37", clinvar_version: "x".into(), db_build: Build::GRCh37 }
    }

    #[test]
    fn both_carriers_one_in_four() {
        let you = dv(vec![finding("CFTR", 10, 1, "AR", "7", Reliability::Good), finding("HFE", 5, 1, "AR", "6", Reliability::Good)]);
        let partner = dv(vec![finding("CFTR", 10, 1, "AR", "7", Reliability::Poor)]);
        let r = compare(1, Sex::Female, Sex::Male, &you, &partner);
        assert_eq!(r.genes.len(), 1);
        let g = &r.genes[0];
        assert_eq!(g.risk.affected, Some(0.25));
        assert_eq!(g.risk.carrier, Some(0.5));
        assert_eq!(g.reliability, Reliability::Poor, "the worse reading decides");
        assert!(g.reasons.contains(&GeneReason::SameVariant));
        assert_eq!(r.only_you, vec!["HFE".to_string()]);
    }

    /// A variant neither parent carries: the reading lowers it to Poco fiable and the gene
    /// says ClinVar's level, for the card's warning.
    #[test]
    fn origins_lower_with_the_level_of_the_base() {
        let you = dv(vec![finding("CFTR", 10, 1, "AR", "7", Reliability::Good)]);
        let partner = dv(vec![finding("CFTR", 10, 1, "AR", "7", Reliability::Good)]);
        let mut r = compare(1, Sex::Female, Sex::Male, &you, &partner);
        assert_eq!((r.genes[0].reliability, r.genes[0].source_level), (Reliability::Good, None));
        let o = crate::phase::VariantOrigin {
            genes: vec!["CFTR".into()],
            conditions: vec![],
            category: Category::Pathogenic,
            variation_id: Some(10),
            rsid: None,
            chrom: "7".into(),
            pos: 10,
            reference: "A".into(),
            alternate: "G".into(),
            genotype: "AG".into(),
            copies: 1,
            zygosity: Zygosity::Heterozygous,
            stars: 2,
            father_genotype: Some("AA".into()),
            mother_genotype: Some("AA".into()),
            father_copies: Some(0),
            mother_copies: Some(0),
            origin: Origin::Neither,
            health_reliability: Reliability::Good,
            reliability: Reliability::Poor,
            source_level: None,
            reasons: vec![],
        };
        apply_origins(&mut r, &[o]);
        let g = &r.genes[0];
        assert_eq!((g.you[0].reliability, g.you[0].source_level), (Reliability::Poor, Some(Reliability::Good)));
        assert_eq!((g.reliability, g.source_level), (Reliability::Poor, Some(Reliability::Good)));
    }

    #[test]
    fn two_variants_of_unknown_phase() {
        let you = dv(vec![finding("CFTR", 10, 1, "AR", "7", Reliability::Good), finding("CFTR", 20, 1, "AR", "7", Reliability::Good)]);
        let partner = dv(vec![finding("CFTR", 10, 2, "AR", "7", Reliability::Good)]);
        let g = &compare(1, Sex::Male, Sex::Female, &you, &partner).genes[0];
        assert_eq!(g.risk.affected, Some(0.5));
        assert_eq!(g.risk.affected_max, Some(1.0));
    }

    #[test]
    fn x_linked_from_the_mother() {
        let you = dv(vec![]);
        let partner = dv(vec![finding("DMD", 30, 1, "XL", "X", Reliability::Good)]);
        let r = compare(1, Sex::Male, Sex::Female, &you, &partner);
        let g = &r.genes[0];
        assert_eq!(g.mode, Mode::XLinked);
        assert_eq!(g.risk.sons_affected, Some(0.5));
        assert_eq!(g.risk.daughters_affected, Some(0.0));
        assert_eq!(g.risk.daughters_carriers, Some(0.5));
        // From a man: all his daughters carriers, no son affected.
        let man = dv(vec![finding("DMD", 30, 1, "male", "X", Reliability::Good)]);
        let g = &compare(1, Sex::Male, Sex::Female, &man, &dv(vec![])).genes[0];
        assert_eq!(g.risk.sons_affected, Some(0.0));
        assert_eq!(g.risk.daughters_carriers, Some(1.0));
        // Unknown sex: no chances.
        let g = &compare(1, Sex::Unknown, Sex::Female, &you, &partner).genes[0];
        assert!(g.risk.sons_affected.is_none());
        assert!(g.reasons.contains(&GeneReason::SexUnknown));
    }
}
