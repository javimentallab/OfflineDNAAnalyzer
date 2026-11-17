//! Eye and hair colour from published multinomial logistic regression models.
//!
//! * Eye colour: the IrisPlex model (6 SNPs; Liu et al., Curr Biol 2009; Walsh et al.,
//!   Forensic Sci Int Genet 2011, PMID 20457092), with brown as the reference category.
//!   Parameters as published: α = 3.94 (blue), 0.65 (intermediate).
//! * Hair colour: the 13-predictor model of Branicki et al., Hum Genet 2011;129:443-454
//!   (PMID 21197618, open access, CC BY-NC), table 2, four categories with black as the
//!   reference. It is the model the HIrisPlex hair model was later built from.
//!
//! The HIrisPlex-S skin colour model (Walsh et al., Hum Genet 2017; Chaitanya et al.,
//! FSI Genet 2018) publishes its SNPs but not its parameters: they live only in the
//! Erasmus MC web tool, which needs the genotypes to be sent over the internet. It is
//! therefore not computed here; the 41 HIrisPlex-S SNPs are listed with what the file has.
//!
//! Accuracy (area under the ROC curve, AUC) of each category, used for the reliability:
//! eye colour validated on 1173 Slovenians (Kastelic et al., Croat Med J 2013, PMID
//! 23986280): blue 0.966, intermediate 0.796, brown 0.913; hair colour, average of 1000
//! cross-validations in Branicki et al. 2011: blond 0.75, brown 0.72, red 0.90, black 0.78.

use crate::snp::{read, Called, Snp};
use crate::Reliability;
use dna_core::Genome;
use serde::Serialize;

const fn s(rsid: u32, gene: &'static str, chrom: u8, pos37: u32, pos38: u32, reference: char, alt: char, eur_alt: f32) -> Snp {
    Snp { rsid, gene, chrom, pos37, pos38, reference, alt, eur_alt }
}

/// The 41 SNPs of HIrisPlex-S (Chaitanya et al. 2018), minus N29insA (rs312262906), an
/// insertion that chips report only as I/D. Positions from 1000 Genomes phase 3 (GRCh37)
/// and dbSNP (GRCh38).
pub const HIRISPLEX_S: &[Snp] = &[
    s(11547464, "MC1R", 16, 89986091, 89919683, 'G', 'A', 0.009),
    s(885479, "MC1R", 16, 89986154, 89919746, 'G', 'A', 0.070),
    s(1805008, "MC1R", 16, 89986144, 89919736, 'C', 'T', 0.062),
    s(1805005, "MC1R", 16, 89985844, 89919436, 'G', 'T', 0.112),
    s(1805006, "MC1R", 16, 89985918, 89919510, 'C', 'A', 0.010),
    s(1805007, "MC1R", 16, 89986117, 89919709, 'C', 'T', 0.072),
    s(1805009, "MC1R", 16, 89986546, 89920138, 'G', 'C', 0.008),
    s(201326893, "MC1R", 16, 89986122, 89919714, 'C', 'A', 0.0),
    s(2228479, "MC1R", 16, 89985940, 89919532, 'G', 'A', 0.069),
    s(1110400, "MC1R", 16, 89986130, 89919722, 'T', 'C', 0.008),
    s(28777, "SLC45A2", 5, 33958959, 33958854, 'C', 'A', 0.956),
    s(16891982, "SLC45A2", 5, 33951693, 33951588, 'C', 'G', 0.938),
    s(12821256, "KITLG", 12, 89328335, 88934558, 'T', 'C', 0.121),
    s(4959270, "EXOC2", 6, 457748, 457748, 'C', 'A', 0.476),
    s(12203592, "IRF4", 6, 396321, 396321, 'C', 'T', 0.116),
    s(1042602, "TYR", 11, 88911696, 89178528, 'C', 'A', 0.372),
    s(1800407, "OCA2", 15, 28230318, 27985172, 'C', 'T', 0.075),
    s(2402130, "SLC24A4", 14, 92801203, 92334859, 'G', 'A', 0.787),
    s(12913832, "HERC2", 15, 28365618, 28120472, 'A', 'G', 0.636),
    s(2378249, "PIGU", 20, 33218090, 34630286, 'G', 'A', 0.883),
    s(12896399, "SLC24A4", 14, 92773663, 92307319, 'G', 'T', 0.430),
    s(1393350, "TYR", 11, 89011046, 89277878, 'G', 'A', 0.243),
    s(683, "TYRP1", 9, 12709305, 12709305, 'C', 'A', 0.627),
    s(1426654, "SLC24A5", 15, 48426484, 48134287, 'A', 'G', 0.003),
    s(3114908, "ANKRD11", 16, 89383725, 89317317, 'T', 'C', 0.689),
    s(6119471, "ASIP", 20, 32785212, 34197406, 'C', 'G', 0.001),
    s(10756819, "BNC2", 9, 16858084, 16858086, 'G', 'A', 0.676),
    s(8051733, "DEF8", 16, 90024206, 89957798, 'A', 'G', 0.275),
    s(2238289, "HERC2", 15, 28453215, 28208069, 'A', 'G', 0.199),
    s(6497292, "HERC2", 15, 28496195, 28251049, 'A', 'G', 0.090),
    s(1129038, "HERC2", 15, 28356859, 28111713, 'C', 'T', 0.635),
    s(1667394, "HERC2", 15, 28530182, 28285036, 'C', 'T', 0.757),
    s(1800414, "OCA2", 15, 28197037, 27951891, 'T', 'C', 0.000),
    s(1470608, "OCA2", 15, 28288121, 28042975, 'G', 'T', 0.169),
    s(1545397, "OCA2", 15, 28187772, 27942626, 'A', 'T', 0.078),
    s(12441727, "OCA2", 15, 28271775, 28026629, 'G', 'A', 0.126),
    s(6059655, "RALY", 20, 32665748, 34077942, 'A', 'G', 0.958),
    s(17128291, "SLC24A4", 14, 92882826, 92416482, 'A', 'G', 0.158),
    s(3212355, "MC1R", 16, 89984378, 89917970, 'C', 'T', 0.000),
    s(1126809, "TYR", 11, 89017961, 89284793, 'G', 'A', 0.252),
];

pub fn snp(rsid: u32) -> &'static Snp {
    HIRISPLEX_S.iter().find(|s| s.rsid == rsid).expect("SNP of the table")
}

/// High-penetrance (R) and low-penetrance (r) MC1R variants with their changed allele,
/// as defined by Branicki et al. 2011.
const MC1R_R: &[(u32, char)] = &[(1805006, 'A'), (11547464, 'A'), (1805007, 'T'), (1805008, 'T'), (1805009, 'C'), (201326893, 'A')];
const MC1R_LOW: &[(u32, char)] = &[(1805005, 'T'), (2228479, 'A'), (1110400, 'C'), (885479, 'A')];

/// A predictor: one SNP and the allele counted, or the MC1R groups.
#[derive(Clone, Copy)]
enum Predictor {
    Snp(u32, char),
    Mc1rR,
    Mc1rLow,
}

struct Model {
    id: &'static str,
    /// Categories with their AUC; the last one is the reference of the regression.
    categories: &'static [(&'static str, f64)],
    /// Intercepts of every category but the reference.
    alpha: &'static [f64],
    betas: &'static [(Predictor, &'static [f64])],
    key: u32,
}

const EYE: Model = Model {
    id: "eye",
    categories: &[("blue", 0.966), ("intermediate", 0.796), ("brown", 0.913)],
    alpha: &[3.94, 0.65],
    betas: &[
        (Predictor::Snp(12913832, 'A'), &[-4.81, -1.79]),
        (Predictor::Snp(1800407, 'T'), &[1.40, 0.87]),
        (Predictor::Snp(12896399, 'G'), &[-0.58, -0.03]),
        (Predictor::Snp(16891982, 'C'), &[-1.30, -0.50]),
        (Predictor::Snp(1393350, 'A'), &[0.47, 0.27]),
        (Predictor::Snp(12203592, 'T'), &[0.70, 0.73]),
    ],
    key: 12913832,
};

const HAIR: Model = Model {
    id: "hair",
    categories: &[("blond", 0.75), ("brown", 0.72), ("red", 0.90), ("black", 0.78)],
    alpha: &[1.70, -1.26, -2.62],
    betas: &[
        (Predictor::Mc1rR, &[1.11, 0.55, 4.09]),
        (Predictor::Snp(12913832, 'A'), &[-1.75, 0.10, -2.49]),
        (Predictor::Snp(12203592, 'T'), &[-1.29, -1.15, -1.13]),
        (Predictor::Snp(1042602, 'A'), &[0.39, 0.30, 1.20]),
        (Predictor::Snp(4959270, 'A'), &[0.77, 0.85, 1.15]),
        (Predictor::Snp(28777, 'C'), &[-1.69, -13.89, 0.10]),
        (Predictor::Snp(683, 'C'), &[0.10, 0.58, -0.02]),
        (Predictor::Snp(1800407, 'T'), &[0.49, -1.14, 0.19]),
        (Predictor::Mc1rLow, &[0.46, 0.55, 0.61]),
        (Predictor::Snp(2402130, 'G'), &[-0.48, -0.09, -0.54]),
        (Predictor::Snp(12821256, 'C'), &[0.69, 0.01, 0.87]),
        (Predictor::Snp(16891982, 'C'), &[-0.82, -11.78, -3.48]),
        (Predictor::Snp(2378249, 'G'), &[-0.18, -0.16, 0.40]),
    ],
    key: 12913832,
};

/// One SNP as the model used it.
#[derive(Clone, Debug, Serialize)]
pub struct SnpUse {
    pub rsid: u32,
    pub gene: &'static str,
    /// The allele whose copies enter the model.
    pub counted: char,
    pub genotype: Option<String>,
    pub copies: Option<u8>,
    /// Not in the file: the average number of copies in Europeans was used instead.
    pub expected: Option<f32>,
    pub imputed: bool,
    pub assumed_reference: bool,
    /// `R` or `r` for the MC1R variants, grouped by the hair model.
    pub group: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Prediction {
    /// `eye` or `hair`.
    pub model: &'static str,
    /// Every category with its probability, in the model's order.
    pub probabilities: Vec<(&'static str, f64)>,
    pub predicted: &'static str,
    pub probability: f64,
    /// Published accuracy of the predicted category.
    pub auc: f64,
    pub reliability: Reliability,
    /// Why it is not more reliable: `low_probability`, `low_auc`, `missing`, `rare_missing`,
    /// `deduced`, `assumed_reference`.
    pub reasons: Vec<&'static str>,
    pub snps: Vec<SnpUse>,
    /// Common SNPs of the model (not the rare MC1R ones) and how many were read.
    pub common_total: usize,
    pub common_read: usize,
}

fn use_of(g: &Genome, rsid: u32, counted: char, group: Option<&'static str>) -> (SnpUse, Option<Called>) {
    let sp = snp(rsid);
    let c = read(g, sp);
    let u = SnpUse {
        rsid,
        gene: sp.gene,
        counted,
        genotype: c.as_ref().map(|c| c.genotype.clone()),
        copies: c.as_ref().map(|c| c.copies(counted)),
        expected: c.is_none().then(|| 2.0 * sp.eur_freq(counted)),
        imputed: c.as_ref().is_some_and(|c| c.imputed),
        assumed_reference: c.as_ref().is_some_and(|c| c.assumed_reference),
        group,
    };
    (u, c)
}

fn value(u: &SnpUse) -> f64 {
    u.copies.map(f64::from).or(u.expected.map(f64::from)).unwrap_or(0.0)
}

fn predict(g: &Genome, m: &Model) -> Option<Prediction> {
    let mut snps: Vec<SnpUse> = Vec::new();
    let mut x: Vec<f64> = Vec::new();
    for (p, _) in m.betas {
        match *p {
            Predictor::Snp(rs, a) => {
                let (u, _) = use_of(g, rs, a, None);
                x.push(value(&u));
                snps.push(u);
            }
            Predictor::Mc1rR | Predictor::Mc1rLow => {
                let (list, tag) = if matches!(p, Predictor::Mc1rR) { (MC1R_R, "R") } else { (MC1R_LOW, "r") };
                let mut sum = 0.0;
                for &(rs, a) in list {
                    let (u, _) = use_of(g, rs, a, Some(tag));
                    sum += value(&u);
                    snps.push(u);
                }
                // wt/wt, wt/R and R/R (homozygous or two different variants).
                x.push(sum.min(2.0));
            }
        }
    }
    let key = snps.iter().find(|u| u.rsid == m.key)?;
    if key.genotype.is_none() {
        return None;
    }
    let k = m.categories.len() - 1;
    let eta: Vec<f64> = (0..k).map(|c| m.alpha[c] + m.betas.iter().zip(&x).map(|((_, b), xv)| b[c] * xv).sum::<f64>()).collect();
    let denom = 1.0 + eta.iter().map(|e| e.exp()).sum::<f64>();
    let mut probs: Vec<(&'static str, f64)> = (0..k).map(|c| (m.categories[c].0, eta[c].exp() / denom)).collect();
    probs.push((m.categories[k].0, 1.0 / denom));
    let (best, &(predicted, probability)) = probs.iter().enumerate().max_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).unwrap();
    let auc = m.categories[best].1;
    // Reliability.
    let rare = |u: &SnpUse| snp(u.rsid).eur_alt.min(1.0 - snp(u.rsid).eur_alt) < 0.02;
    let common: Vec<&SnpUse> = snps.iter().filter(|u| !rare(u)).collect();
    let common_read = common.iter().filter(|u| u.genotype.is_some()).count();
    let common_total = common.len();
    let mut reasons = Vec::new();
    if probability < 0.7 {
        reasons.push("low_probability");
    }
    if auc < 0.85 {
        reasons.push("low_auc");
    }
    if common_read < common_total {
        reasons.push("missing");
    }
    if snps.iter().any(|u| rare(u) && u.genotype.is_none()) {
        reasons.push("rare_missing");
    }
    let deduced = snps.iter().any(|u| u.imputed);
    if deduced {
        reasons.push("deduced");
    }
    if snps.iter().any(|u| u.assumed_reference) {
        reasons.push("assumed_reference");
    }
    let poor = probability < 0.5 || auc < 0.7 || (common_total - common_read) * 3 > common_total;
    let good = probability >= 0.7 && auc >= 0.85 && common_read == common_total && !deduced;
    let reliability = if poor {
        Reliability::Poor
    } else if good {
        Reliability::Good
    } else {
        Reliability::Fair
    };
    Some(Prediction {
        model: m.id,
        probabilities: probs,
        predicted,
        probability,
        auc,
        reliability,
        reasons,
        snps,
        common_total,
        common_read,
    })
}

pub fn eye(g: &Genome) -> Option<Prediction> {
    predict(g, &EYE)
}

pub fn hair(g: &Genome) -> Option<Prediction> {
    predict(g, &HAIR)
}

/// Each HIrisPlex-S SNP: which models use it and what the file has.
#[derive(Clone, Debug, Serialize)]
pub struct CoverageSnp {
    pub rsid: u32,
    pub gene: &'static str,
    /// `eye`, `hair` (the models computed here; the others are used only by HIrisPlex-S).
    pub used_by: Vec<&'static str>,
    pub genotype: Option<String>,
    pub imputed: bool,
}

pub fn coverage(g: &Genome) -> Vec<CoverageSnp> {
    let in_model = |m: &Model, rs: u32| {
        m.betas.iter().any(|(p, _)| match *p {
            Predictor::Snp(r, _) => r == rs,
            Predictor::Mc1rR => MC1R_R.iter().any(|x| x.0 == rs),
            Predictor::Mc1rLow => MC1R_LOW.iter().any(|x| x.0 == rs),
        })
    };
    HIRISPLEX_S
        .iter()
        .map(|sp| {
            let c = read(g, sp);
            let mut used_by = Vec::new();
            if in_model(&EYE, sp.rsid) {
                used_by.push("eye");
            }
            if in_model(&HAIR, sp.rsid) {
                used_by.push("hair");
            }
            CoverageSnp { rsid: sp.rsid, gene: sp.gene, used_by, genotype: c.as_ref().map(|c| c.genotype.clone()), imputed: c.is_some_and(|c| c.imputed) }
        })
        .collect()
}
