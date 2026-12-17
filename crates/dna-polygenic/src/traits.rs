//! The diseases and traits of the section, one PGS Catalog score each, and their names.
//!
//! Choice (November 2026): for each disease or trait, among the PGS Catalog scores with a
//! file harmonised to GRCh37, no interaction terms and at most ~1.3 million variants, the
//! one with the most published evaluations, preferring large recent genome-wide methods
//! (LDpred2, PRS-CS, SBayesC) and, for cancers, the established scores used in clinical
//! research (breast PRS313, prostate PRS269, colorectal PRS140).
//!
//! Two more groups shown elsewhere (decided by the author, 1-dic): mind and behaviour (Traits)
//! and blood tests (Health). Choice (December 2026), one per trait, the best evaluated among the
//! scores harmonised to GRCh37 (see `TAB_TRAITS`); psychiatric diseases are not among them.

use serde::Serialize;

/// The tab that shows a score: Polygenic risk, Traits → Mind and behaviour, Health → Blood tests.
pub const TAB_POLYGENIC: &str = "polygenic";
pub const TAB_MIND: &str = "mind";
pub const TAB_BLOOD_TESTS: &str = "blood_tests";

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
    /// `TAB_POLYGENIC`, `TAB_MIND` or `TAB_BLOOD_TESTS`.
    pub tab: &'static str,
    /// Share (0-1) of the differences between people the score explains in its published
    /// evaluation (R², or the square of the correlation), for the cards of `TAB_MIND` and
    /// `TAB_BLOOD_TESTS`.
    pub r2: Option<f32>,
    /// That figure is of a model with other factors besides the score (age, sex…).
    pub r2_with_others: bool,
}

const fn t(pgs: &'static str, key: &'static str, name: &'static str, category: &'static str, measure: bool, sex: Option<&'static str>) -> Trait {
    Trait { pgs, key, name, category, measure, sex, tab: TAB_POLYGENIC, r2: None, r2_with_others: false }
}

/// A measured trait of another tab, with the R² of its evaluation.
const fn x(pgs: &'static str, key: &'static str, name: &'static str, category: &'static str, tab: &'static str, r2: f32, r2_with_others: bool) -> Trait {
    Trait { pgs, key, name, category, measure: true, sex: None, tab, r2: Some(r2), r2_with_others }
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
    // Mind and behaviour. No cognitive or personality score of the PGS Catalog has an evaluation
    // by others: these are Privé et al. (AJHG 2022), LDpred2 on the UK Biobank, evaluated in
    // people of the UK Biobank left out of training, in nine ancestry groups; R² = the square of
    // the partial correlation in the British test group (PPM011931, PPM012694, PPM012551). Their
    // penalised-regression versions are smaller but predict less (r 0.16-0.18 against 0.20).
    // No extraversion score; chronotype was left out because the direction of its UK Biobank
    // coding is not stated.
    x("PGS002135", "cognitive_ability", "Cognitive ability (fluid intelligence)", "cognition", TAB_MIND, 0.040, false),
    x("PGS002231", "education", "Years of education", "education", TAB_MIND, 0.040, false),
    x("PGS002213", "neuroticism", "Neuroticism", "personality", TAB_MIND, 0.042, false),
    // Blood tests. Mostly Sinnott-Armstrong et al. (Nat Genet 2021), sparse scores of 1,000-21,000
    // variants evaluated again by Tanigawa et al. (PLoS Genet 2022): R² of the score alone in
    // 51,000-64,000 Europeans (PPM007439, 7429, 7354, 7314, 7374, 7414, 7269, 7344, 7304, 7309,
    // 7319). Blood cells: Vuckovic et al. (Cell 2020), R² in 39,260 Europeans (PPM000524, 540,
    // 545). Ferritin: the only one, Toivonen et al. (Vox Sang 2024); its R² (PPM017081) is of a
    // model with age, sex and donations besides. No vitamin B12 score predicts anything
    // (R² < 0.003), no serum iron or transferrin saturation one; glucose was left for HbA1c
    // (R² 0.014 against 0.069); LDL, HDL and triglycerides are in Polygenic risk.
    x("PGS000702", "vitamin_d", "Vitamin D (25-hydroxyvitamin D)", "vitamins", TAB_BLOOD_TESTS, 0.048, false),
    x("PGS003426", "ferritin", "Ferritin", "iron", TAB_BLOOD_TESTS, 0.17, true),
    x("PGS000685", "hba1c", "Glycated haemoglobin (HbA1c)", "metabolic", TAB_BLOOD_TESTS, 0.069, false),
    x("PGS000700", "urate", "Uric acid", "metabolic", TAB_BLOOD_TESTS, 0.10, false),
    x("PGS000677", "total_cholesterol", "Total cholesterol", "lipids", TAB_BLOOD_TESTS, 0.099, false),
    x("PGS000689", "lpa", "Lipoprotein(a)", "lipids", TAB_BLOOD_TESTS, 0.53, false),
    x("PGS000697", "bilirubin", "Total bilirubin", "liver", TAB_BLOOD_TESTS, 0.31, false),
    x("PGS000668", "alt", "Alanine aminotransferase (ALT)", "liver", TAB_BLOOD_TESTS, 0.040, false),
    x("PGS000683", "ggt", "Gamma-glutamyl transferase (GGT)", "liver", TAB_BLOOD_TESTS, 0.050, false),
    x("PGS000675", "crp", "C-reactive protein", "inflammation", TAB_BLOOD_TESTS, 0.034, false),
    x("PGS000676", "calcium", "Calcium", "minerals", TAB_BLOOD_TESTS, 0.062, false),
    x("PGS000678", "creatinine", "Creatinine", "kidney", TAB_BLOOD_TESTS, 0.046, false),
    x("PGS000168", "haemoglobin", "Haemoglobin", "blood_cells", TAB_BLOOD_TESTS, 0.057, false),
    x("PGS000186", "platelets", "Platelet count", "blood_cells", TAB_BLOOD_TESTS, 0.19, false),
    x("PGS000191", "white_cells", "White blood cell count", "blood_cells", TAB_BLOOD_TESTS, 0.087, false),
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
        "pt" => include_str!("../data/traits/pt.tsv"),
        "fr" => include_str!("../data/traits/fr.tsv"),
        "de" => include_str!("../data/traits/de.tsv"),
        "it" => include_str!("../data/traits/it.tsv"),
        "nl" => include_str!("../data/traits/nl.tsv"),
        "pl" => include_str!("../data/traits/pl.tsv"),
        "ru" => include_str!("../data/traits/ru.tsv"),
        "uk" => include_str!("../data/traits/uk.tsv"),
        "ja" => include_str!("../data/traits/ja.tsv"),
        "ko" => include_str!("../data/traits/ko.tsv"),
        "th" => include_str!("../data/traits/th.tsv"),
        "hi" => include_str!("../data/traits/hi.tsv"),
        "nb" => include_str!("../data/traits/nb.tsv"),
        "sv" => include_str!("../data/traits/sv.tsv"),
        "da" => include_str!("../data/traits/da.tsv"),
        "fi" => include_str!("../data/traits/fi.tsv"),
        "cs" => include_str!("../data/traits/cs.tsv"),
        "hu" => include_str!("../data/traits/hu.tsv"),
        "tr" => include_str!("../data/traits/tr.tsv"),
        "vi" => include_str!("../data/traits/vi.tsv"),
        "id" => include_str!("../data/traits/id.tsv"),
        "ar" => include_str!("../data/traits/ar.tsv"),
        "he" => include_str!("../data/traits/he.tsv"),
        "zh" | "zh-CN" => include_str!("../data/traits/zh-CN.tsv"),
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

    /// Every language names the same traits as the Spanish table; `zh-CN` and `zh` reach it.
    #[test]
    fn every_language_has_the_spanish_keys() {
        let keys = |lang: &str| -> Vec<&'static str> {
            let mut k: Vec<&str> = table(lang)
                .lines()
                .map(|l| {
                    let f: Vec<&str> = l.split('\t').collect();
                    assert!(f.len() >= 3 && !f[1].trim().is_empty() && ["official", "automatic"].contains(&f[2]), "{lang}: {l}");
                    f[0]
                })
                .collect();
            k.sort();
            k
        };
        let es = keys("es");
        for &lang in dna_core::LANGUAGES.iter().filter(|l| **l != "en") {
            assert_eq!(keys(lang), es, "{lang}");
        }
        for t in TRAITS {
            assert!(name(t.name, "zh-CN").local.is_some() && name(t.name, "he").local.is_some(), "{}", t.name);
        }
    }

    #[test]
    fn every_score_has_one_tab_and_the_other_tabs_their_r2() {
        for t in TRAITS {
            assert!([TAB_POLYGENIC, TAB_MIND, TAB_BLOOD_TESTS].contains(&t.tab), "{}", t.pgs);
            assert_eq!(t.r2.is_some(), t.tab != TAB_POLYGENIC, "{}", t.pgs);
            assert!(t.r2.is_none_or(|r| r > 0.0 && r < 1.0), "{}", t.pgs);
        }
        let mut keys: Vec<&str> = TRAITS.iter().map(|t| t.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), TRAITS.len());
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
