//! The diseases and traits of the section, one PGS Catalog score each, and their names.
//!
//! Choice (November 2026): for each disease or trait, among the PGS Catalog scores with a
//! file harmonised to GRCh37, no interaction terms and at most ~1.3 million variants, the
//! one with the most published evaluations, preferring large recent genome-wide methods
//! (LDpred2, PRS-CS, SBayesC) and, for cancers, the established scores used in clinical
//! research (breast PRS313, prostate PRS269, colorectal PRS140).

use serde::Serialize;

#[derive(Clone, Copy, Debug)]
pub struct Trait {
    pub pgs: &'static str,
    pub key: &'static str,
    /// English name; other languages come from `data/traits/<lang>.tsv`.
    pub name: &'static str,
    pub category: &'static str,
    /// A disease (risk) or something measured (cholesterol, height…).
    pub measure: bool,
    /// Only meaningful for one sex.
    pub sex: Option<&'static str>,
}

const fn t(pgs: &'static str, key: &'static str, name: &'static str, category: &'static str, measure: bool, sex: Option<&'static str>) -> Trait {
    Trait { pgs, key, name, category, measure, sex }
}

pub const TRAITS: &[Trait] = &[
    t("PGS003725", "cad", "Coronary artery disease", "cardiovascular", false, None),
    t("PGS005168", "af", "Atrial fibrillation", "cardiovascular", false, None),
    t("PGS002724", "ischemic_stroke", "Ischemic stroke", "cardiovascular", false, None),
    t("PGS000043", "vte", "Venous thromboembolism", "cardiovascular", false, None),
    t("PGS002228", "sbp", "Systolic blood pressure", "cardiovascular", true, None),
    t("PGS000889", "ldl", "LDL cholesterol", "lipids", true, None),
    t("PGS002172", "hdl", "HDL cholesterol", "lipids", true, None),
    t("PGS002197", "tg", "Triglycerides", "lipids", true, None),
    t("PGS002026", "t2d", "Type 2 diabetes", "metabolic", false, None),
    t("PGS002030", "gout", "Gout", "metabolic", false, None),
    t("PGS002161", "bmi", "Body mass index", "body", true, None),
    t("PGS002802", "height", "Height", "body", true, None),
    t("PGS002237", "ckd", "Chronic kidney disease", "kidney", false, None),
    t("PGS000004", "breast_cancer", "Breast cancer", "cancer", false, Some("female")),
    t("PGS000662", "prostate_cancer", "Prostate cancer", "cancer", false, Some("male")),
    t("PGS002265", "colorectal_cancer", "Colorectal cancer", "cancer", false, None),
    t("PGS000430", "melanoma", "Melanoma", "cancer", false, None),
    t("PGS002061", "asthma", "Asthma", "respiratory", false, None),
    t("PGS002025", "t1d", "Type 1 diabetes", "immune", false, None),
    t("PGS000040", "celiac", "Coeliac disease", "immune", false, None),
    t("PGS002088", "ra", "Rheumatoid arthritis", "immune", false, None),
    t("PGS002083", "psoriasis", "Psoriasis", "immune", false, None),
    t("PGS000803", "lupus", "Systemic lupus erythematosus", "immune", false, None),
    t("PGS004023", "ibd", "Inflammatory bowel disease", "digestive", false, None),
    t("PGS002072", "gallstones", "Gallstones", "digestive", false, None),
    t("PGS002024", "hypothyroidism", "Hypothyroidism", "endocrine", false, None),
    t("PGS002038", "ms", "Multiple sclerosis", "neurological", false, None),
    t("PGS002280", "alzheimer", "Alzheimer disease", "neurological", false, None),
    t("PGS000902", "parkinson", "Parkinson disease", "neurological", false, None),
    t("PGS000137", "glaucoma", "Glaucoma", "eye", false, None),
    t("PGS002041", "amd", "Age-related macular degeneration", "eye", false, None),
    t("PGS002095", "osteoporosis", "Osteoporosis", "bone", false, None),
];

pub fn by_pgs(id: &str) -> Option<&'static Trait> {
    TRAITS.iter().find(|t| t.pgs == id)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NameOrigin {
    /// Official nomenclature (Orphanet).
    Official,
    /// Translated once for the program; may contain mistakes.
    Automatic,
}

/// A name in English and in the interface language, saying where the translation came from.
#[derive(Clone, Debug, Serialize)]
pub struct Name {
    pub en: String,
    pub local: Option<String>,
    pub origin: Option<NameOrigin>,
    pub orpha_code: Option<String>,
}

/// Translations shipped with the program, one table per language:
/// `english<TAB>translation<TAB>official|automatic[<TAB>Orphanet code]`.
fn table(lang: &str) -> &'static str {
    match lang {
        "es" => include_str!("../data/traits/es.tsv"),
        _ => "",
    }
}

pub fn name(en: &str, lang: &str) -> Name {
    let lang = lang.split('-').next().unwrap_or(lang);
    for line in table(lang).lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 3 && f[0] == en {
            return Name {
                en: en.to_string(),
                local: Some(f[1].to_string()),
                origin: Some(if f[2] == "official" { NameOrigin::Official } else { NameOrigin::Automatic }),
                orpha_code: f.get(3).map(|s| s.to_string()),
            };
        }
    }
    Name { en: en.to_string(), local: None, origin: None, orpha_code: None }
}

/// Short key for how the score was built, translated by the interface.
pub fn method_family(method: &str) -> &'static str {
    let m = method.to_ascii_lowercase();
    if m.contains("ldpred") {
        "ldpred2"
    } else if m.contains("prs-cs") {
        "prscs"
    } else if m.contains("sbayes") {
        "sbayes"
    } else if m.contains("integrative") || m.contains("metagrs") {
        "metagrs"
    } else if m.contains("sparsnp") {
        "sparsnp"
    } else if m.contains("stepwise") {
        "stepwise"
    } else if m.contains("fine-mapping") || m.contains("jam") {
        "finemap"
    } else if m.contains("pruning") || m.contains("clumping") || m.contains("c+t") || m.contains("p+t") {
        "pt"
    } else if m.contains("significant") {
        "gws"
    } else {
        "other"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_score_has_a_trait_and_a_spanish_name() {
        assert_eq!(TRAITS.len(), dna_db::catalog::PGS_SCORES.len());
        for id in dna_db::catalog::PGS_SCORES {
            let t = by_pgs(id).expect("trait for every score");
            let n = name(t.name, "es");
            assert!(n.local.is_some(), "no Spanish name for {}", t.name);
        }
        assert!(name("Coeliac disease", "es").origin == Some(NameOrigin::Official));
        assert!(name("Height", "en").local.is_none());
    }

    #[test]
    fn methods() {
        assert_eq!(method_family("LDpred2 (bigsnpr)"), "ldpred2");
        assert_eq!(method_family("Pruning and Thresholding (P+T)"), "pt");
        assert_eq!(method_family("Genome-wide significant variants"), "gws");
        assert_eq!(method_family("Independent genome-wide significant variants identified by fine-mapping using JAM (Joint Analysis of Marginal summary statistics)"), "finemap");
        assert_eq!(method_family("Variants significantly associated with systemic lupus erythematosus"), "gws");
    }
}
