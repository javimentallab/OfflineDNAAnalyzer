//! Eye, hair and skin colour with HIrisPlex-S (Erasmus MC, Rotterdam; Indiana University):
//! four multinomial logistic regression models on 41 variants, the same that the web tool
//! hirisplex.erasmusmc.nl computes, with its parameters embedded (`data/hirisplex_s.tsv`).
//!
//! * Eye colour: 6 SNPs, blue / intermediate / brown (the IrisPlex SNPs, retrained on 9466
//!   people). Walsh S et al., Forensic Sci Int Genet 2014; Chaitanya L et al. 2018.
//! * Hair colour: 22 variants, blond / brown / red / black; hair shade: 20 SNPs, light / dark
//!   (1878 and 854 people). Walsh S et al. 2014.
//! * Skin colour: 36 SNPs, very pale / pale / intermediate / dark / dark to black (1423
//!   people from 31 populations). Walsh S et al., Hum Genet 2017; Chaitanya L et al. 2018.
//!
//! The numbers of people of the eye and hair models (9466, 1878 and 854) are those of the
//! database of the web tool (hirisplex.erasmusmc.nl, "Number of Individuals in the
//! Database"; the whole database trains the model used for new data); the papers give
//! smaller ones (Walsh 2014: 9188 for the eye, 1601 for the hair). The 1423 of the skin model
//! are Walsh 2017's: those with all 36 genotypes of the 2025 genotyped.
//!
//! The parameters were reconstructed exactly from outputs of the web tool published with
//! their inputs (Maróti Z et al., Sci Rep 2026, CC BY 4.0); see the data file. One value is
//! provisional: the hair colour coefficients of rs201326893 (MC1R Y152OCH), taken from the
//! spreadsheet published with Walsh 2014. A carrier of that allele gets a hair colour
//! prediction marked as poor, saying why.
//!
//! **Missing variants.** The web tool accepts `NA` and then gives a result "with an AUC loss";
//! it needs at least rs12913832 for the eye and one MC1R variant for the hair. How it computes
//! with `NA` is not published (its training data are not public either), so it cannot be
//! reproduced, and filling a gap with an average would make up a genotype. The choice here:
//! * a model is computed only when the file has every one of its common variants, read or
//!   deduced by imputation (the analysis with imputation fills them, and also keeps the
//!   positions deduced as "no copy" thanks to `keep_reference_at`); Maróti et al. 2026 showed that the
//!   models keep their accuracy with imputed genotypes, even from very little DNA;
//! * the six very rare MC1R variants (allele frequency ≤ 1 % in every 1000 Genomes
//!   population: N29insA, Y152OCH, R142H, D84E, D294H, I155T) are not on most chips; when
//!   missing they are taken as absent (0 copies), which is what almost everybody has, and
//!   the card says so.
//!
//! **Reliability** of each prediction (the subtabs Fiable / Con dudas / Poco fiable):
//! * good: the predicted category has a probability ≥ 0.7, the model tells that category
//!   apart well (published AUC ≥ 0.85) and every variant was read from the file, none deduced;
//! * poor: the probability is below 0.5, more than a third of the variants were deduced by
//!   imputation, or (hair colour) the file carries the Y152OCH allele whose coefficient is
//!   provisional;
//! * fair: everything else.
//!
//! AUC of each category: eye (IrisPlex, Walsh et al. 2011, Forensic Sci Int Genet 5:170-180,
//! and Liu et al. 2009, Curr Biol 19:R192-R193): blue 0.94, intermediate 0.74, brown 0.95;
//! hair (HIrisPlex, Walsh et al. 2014, Forensic Sci Int Genet 9:150-161): blond 0.80, brown
//! 0.72, red 0.92, black 0.83 (both as cited in Navarro-López B et al., "Exploring eye, hair,
//! and skin pigmentation in a Spanish population: insights from HIrisPlex-S predictions",
//! Genes 2024;15:1330, PMC11507238; not checked in the original papers, paywalled, and their
//! abstracts give no AUC by category); skin (average of 1000
//! cross-validations, Walsh et al. 2017): very pale 0.74, pale 0.72, intermediate 0.73,
//! dark 0.87, dark to black 0.97.
//!
//! **Prediction guide.** Besides the most likely category, each card gives the reading of the
//! prediction guides of the authors: hair colour together with hair shade (Walsh et al. 2013,
//! 2014) and skin colour with the second most likely category (Chaitanya et al. 2018, table 2),
//! as written in the manual of the web tool and applied by Maróti et al. 2026.

use crate::snp::{read, Snp};
use crate::Reliability;
use dna_core::code::complement_letter as complement;
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype};
use serde::Serialize;
use std::sync::OnceLock;

/// One variant of HIrisPlex-S.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub rsid: u32,
    pub gene: &'static str,
    pub chrom: u8,
    pub pos37: u32,
    pub pos38: u32,
    /// GRCh37 plus-strand alleles (as in 1000 Genomes). For the insertion N29insA, `C` and `I`.
    pub reference: char,
    pub alt: char,
    /// Frequency of `alt` in the Europeans of 1000 Genomes.
    pub eur_alt: f32,
    /// The allele counted by the web tool, as it names it (`rs12913832_T`).
    pub web: char,
    /// The web tool names it on the minus strand: the plus-strand allele is its complement.
    pub minus: bool,
    /// Allele frequency ≤ 1 % in every 1000 Genomes population: taken as absent when missing.
    pub rare: bool,
}

impl Site {
    /// The counted allele on the plus strand (`I` for the insertion).
    pub fn counted(&self) -> char {
        if self.is_insertion() {
            'I'
        } else if self.minus {
            complement(self.web)
        } else {
            self.web
        }
    }
    pub fn is_insertion(&self) -> bool {
        self.rsid == 312262906
    }
    pub fn snp(&self) -> Snp {
        Snp { rsid: self.rsid, gene: self.gene, chrom: self.chrom, pos37: self.pos37, pos38: self.pos38, reference: self.reference, alt: self.alt, eur_alt: self.eur_alt }
    }
}

#[allow(clippy::too_many_arguments)]
const fn s(rsid: u32, gene: &'static str, chrom: u8, pos37: u32, pos38: u32, reference: char, alt: char, eur_alt: f32, web: char, minus: bool, rare: bool) -> Site {
    Site { rsid, gene, chrom, pos37, pos38, reference, alt, eur_alt, web, minus, rare }
}

/// The 41 variants, in the order of the web tool's input. Positions and alleles from
/// 1000 Genomes phase 3 (GRCh37) and dbSNP (GRCh38), checked on 17-nov-2026. The strand of the
/// counted allele was checked twice: against the frequencies of the 93 test genotypes in each
/// population (`testdata/public/hirisplex-s`) and against the translation tables published by
/// Maróti et al. 2026.
pub const SITES: &[Site] = &[
    s(312262906, "MC1R", 16, 89985750, 89919342, 'C', 'I', 0.0, 'A', false, true),
    s(11547464, "MC1R", 16, 89986091, 89919683, 'G', 'A', 0.009, 'A', false, true),
    s(885479, "MC1R", 16, 89986154, 89919746, 'G', 'A', 0.070, 'T', true, false),
    s(1805008, "MC1R", 16, 89986144, 89919736, 'C', 'T', 0.062, 'T', false, false),
    s(1805005, "MC1R", 16, 89985844, 89919436, 'G', 'T', 0.112, 'T', false, false),
    s(1805006, "MC1R", 16, 89985918, 89919510, 'C', 'A', 0.010, 'A', false, true),
    s(1805007, "MC1R", 16, 89986117, 89919709, 'C', 'T', 0.072, 'T', false, false),
    s(1805009, "MC1R", 16, 89986546, 89920138, 'G', 'C', 0.008, 'C', false, true),
    s(201326893, "MC1R", 16, 89986122, 89919714, 'C', 'A', 0.0, 'A', false, true),
    s(2228479, "MC1R", 16, 89985940, 89919532, 'G', 'A', 0.069, 'A', false, false),
    s(1110400, "MC1R", 16, 89986130, 89919722, 'T', 'C', 0.008, 'C', false, true),
    s(28777, "SLC45A2", 5, 33958959, 33958854, 'C', 'A', 0.956, 'C', false, false),
    s(16891982, "SLC45A2", 5, 33951693, 33951588, 'C', 'G', 0.938, 'C', false, false),
    s(12821256, "KITLG", 12, 89328335, 88934558, 'T', 'C', 0.121, 'G', true, false),
    s(4959270, "EXOC2", 6, 457748, 457748, 'C', 'A', 0.476, 'A', false, false),
    s(12203592, "IRF4", 6, 396321, 396321, 'C', 'T', 0.116, 'T', false, false),
    s(1042602, "TYR", 11, 88911696, 89178528, 'C', 'A', 0.372, 'T', true, false),
    s(1800407, "OCA2", 15, 28230318, 27985172, 'C', 'T', 0.075, 'A', true, false),
    s(2402130, "SLC24A4", 14, 92801203, 92334859, 'G', 'A', 0.787, 'G', false, false),
    s(12913832, "HERC2", 15, 28365618, 28120472, 'A', 'G', 0.636, 'T', true, false),
    s(2378249, "PIGU", 20, 33218090, 34630286, 'G', 'A', 0.883, 'C', true, false),
    s(12896399, "SLC24A4", 14, 92773663, 92307319, 'G', 'T', 0.430, 'T', false, false),
    s(1393350, "TYR", 11, 89011046, 89277878, 'G', 'A', 0.243, 'T', true, false),
    s(683, "TYRP1", 9, 12709305, 12709305, 'C', 'A', 0.627, 'G', true, false),
    s(3114908, "ANKRD11", 16, 89383725, 89317317, 'T', 'C', 0.689, 'T', false, false),
    s(1800414, "OCA2", 15, 28197037, 27951891, 'T', 'C', 0.000, 'C', false, false),
    s(10756819, "BNC2", 9, 16858084, 16858086, 'G', 'A', 0.676, 'G', false, false),
    s(2238289, "HERC2", 15, 28453215, 28208069, 'A', 'G', 0.199, 'C', true, false),
    s(17128291, "SLC24A4", 14, 92882826, 92416482, 'A', 'G', 0.158, 'C', true, false),
    s(6497292, "HERC2", 15, 28496195, 28251049, 'A', 'G', 0.090, 'C', true, false),
    s(1129038, "HERC2", 15, 28356859, 28111713, 'C', 'T', 0.635, 'G', true, false),
    s(1667394, "HERC2", 15, 28530182, 28285036, 'C', 'T', 0.757, 'C', false, false),
    s(1126809, "TYR", 11, 89017961, 89284793, 'G', 'A', 0.252, 'A', false, false),
    s(1470608, "OCA2", 15, 28288121, 28042975, 'G', 'T', 0.169, 'A', true, false),
    s(1426654, "SLC24A5", 15, 48426484, 48134287, 'A', 'G', 0.003, 'G', false, false),
    s(6119471, "ASIP", 20, 32785212, 34197406, 'C', 'G', 0.001, 'C', true, false),
    s(1545397, "OCA2", 15, 28187772, 27942626, 'A', 'T', 0.078, 'T', false, false),
    s(6059655, "RALY", 20, 32665748, 34077942, 'A', 'G', 0.958, 'T', true, false),
    s(12441727, "OCA2", 15, 28271775, 28026629, 'G', 'A', 0.126, 'A', false, false),
    s(3212355, "MC1R", 16, 89984378, 89917970, 'C', 'T', 0.000, 'A', true, false),
    s(8051733, "DEF8", 16, 90024206, 89957798, 'A', 'G', 0.275, 'C', true, false),
];

pub fn site(rsid: u32) -> &'static Site {
    SITES.iter().find(|s| s.rsid == rsid).expect("SNP of HIrisPlex-S")
}

/// The variant whose coefficients in the hair colour model are provisional.
pub const PROVISIONAL: u32 = 201326893;

/// One of the four models, read from the embedded data file.
#[derive(Debug)]
pub struct Model {
    pub id: &'static str,
    /// Categories in display order, with the published AUC of each (0 = not published).
    pub categories: Vec<(&'static str, f64)>,
    pub reference: &'static str,
    /// Predictors (rsids, in the web tool's order).
    pub predictors: Vec<u32>,
    /// For each category but the reference: constant and one coefficient per predictor.
    pub coef: Vec<(&'static str, f64, Vec<f64>)>,
}

const DATA: &str = include_str!("../data/hirisplex_s.tsv");

const CATEGORIES: &[(&str, &[(&str, f64)])] = &[
    ("eye", &[("blue", 0.94), ("intermediate", 0.74), ("brown", 0.95)]),
    ("hair", &[("blond", 0.80), ("brown", 0.72), ("red", 0.92), ("black", 0.83)]),
    ("shade", &[("light", 0.0), ("dark", 0.0)]),
    ("skin", &[("very_pale", 0.74), ("pale", 0.72), ("intermediate", 0.73), ("dark", 0.87), ("dark_black", 0.97)]),
];

fn parse() -> Vec<Model> {
    let mut models: Vec<Model> = CATEGORIES
        .iter()
        .map(|(id, cats)| Model { id, categories: cats.to_vec(), reference: "", predictors: vec![], coef: vec![] })
        .collect();
    let intern = |m: &Model, c: &str| -> &'static str { m.categories.iter().find(|x| x.0 == c).map(|x| x.0).expect("category of the data file") };
    for line in DATA.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let m = models.iter_mut().find(|m| m.id == f[0]).expect("model of the data file");
        let cat = intern(m, f[1]);
        m.reference = intern(m, f[2]);
        let value: f64 = f[4].parse().expect("number");
        if !m.coef.iter().any(|c| c.0 == cat) {
            m.coef.push((cat, 0.0, Vec::new()));
        }
        if f[3] == "const" {
            m.coef.iter_mut().find(|c| c.0 == cat).unwrap().1 = value;
            continue;
        }
        let rsid: u32 = f[3].trim_start_matches("rs").split('_').next().unwrap().parse().expect("rsid");
        let web = f[3].chars().last().unwrap();
        assert_eq!(site(rsid).web, web, "allele of rs{rsid}");
        if !m.predictors.contains(&rsid) {
            m.predictors.push(rsid);
        }
        let i = m.predictors.iter().position(|r| *r == rsid).unwrap();
        let c = &mut m.coef.iter_mut().find(|c| c.0 == cat).unwrap().2;
        if c.len() <= i {
            c.resize(i + 1, 0.0);
        }
        c[i] = value;
    }
    for m in &mut models {
        let n = m.predictors.len();
        for c in &mut m.coef {
            c.2.resize(n, 0.0);
        }
    }
    models
}

pub fn models() -> &'static [Model] {
    static M: OnceLock<Vec<Model>> = OnceLock::new();
    M.get_or_init(parse)
}

pub fn model(id: &str) -> &'static Model {
    models().iter().find(|m| m.id == id).expect("model id")
}

impl Model {
    /// Probability of each category (display order) for these copies of the counted alleles,
    /// one per predictor.
    pub fn probabilities(&self, x: &[f64]) -> Vec<(&'static str, f64)> {
        let z: Vec<(&'static str, f64)> = self.coef.iter().map(|(c, k, b)| (*c, k + b.iter().zip(x).map(|(b, x)| b * x).sum::<f64>())).collect();
        let max = z.iter().map(|x| x.1).fold(0.0f64, f64::max);
        let denom = (-max).exp() + z.iter().map(|x| (x.1 - max).exp()).sum::<f64>();
        self.categories
            .iter()
            .map(|(c, _)| {
                let zc = if *c == self.reference { 0.0 } else { z.iter().find(|x| x.0 == *c).unwrap().1 };
                (*c, (zc - max).exp() / denom)
            })
            .collect()
    }
}

/// One variant as a model used it.
#[derive(Clone, Debug, Serialize)]
pub struct SnpUse {
    pub rsid: u32,
    pub gene: &'static str,
    /// The counted allele on the plus strand (`I` = the insertion of N29insA).
    pub counted: char,
    /// How the web tool names it (`rs12913832_T`).
    pub web: String,
    pub genotype: Option<String>,
    pub copies: Option<u8>,
    pub imputed: bool,
    pub assumed_reference: bool,
    /// Very rare variant missing from the file, taken as absent.
    pub rare_assumed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Prediction {
    /// `eye`, `hair` or `skin`.
    pub model: &'static str,
    /// Every category with its probability, in display order.
    pub probabilities: Vec<(&'static str, f64)>,
    pub predicted: &'static str,
    pub probability: f64,
    /// Published accuracy of the predicted category.
    pub auc: f64,
    /// Hair only: the hair shade model (light, dark).
    pub shade: Option<Vec<(&'static str, f64)>>,
    /// The reading of the prediction guide (`blond_dark_blond`, `pale_darker`…).
    pub conclusion: &'static str,
    pub reliability: Reliability,
    /// Why it is not more reliable: `very_low_probability`, `low_probability`, `low_auc`, `deduced`, `many_deduced`,
    /// `rare_assumed`, `assumed_reference`, `provisional`.
    pub reasons: Vec<&'static str>,
    pub snps: Vec<SnpUse>,
    pub total: usize,
    pub read: usize,
    pub deduced: usize,
}

/// A model that could not be computed, and the common variants the file lacks.
#[derive(Clone, Debug, Serialize)]
pub struct Blocked {
    pub model: &'static str,
    pub missing: Vec<u32>,
}

/// Each HIrisPlex-S variant: which models use it and what the file has.
#[derive(Clone, Debug, Serialize)]
pub struct CoverageSnp {
    pub rsid: u32,
    pub gene: &'static str,
    /// `eye`, `hair`, `shade`, `skin`.
    pub used_by: Vec<&'static str>,
    pub genotype: Option<String>,
    pub imputed: bool,
    pub rare: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Pigmentation {
    pub eye: Option<Prediction>,
    pub hair: Option<Prediction>,
    pub skin: Option<Prediction>,
    pub blocked: Vec<Blocked>,
    pub coverage: Vec<CoverageSnp>,
}

/// What the file has of a variant.
#[derive(Clone, Debug)]
struct Read {
    genotype: String,
    copies: u8,
    imputed: bool,
    assumed_reference: bool,
}

fn read_site(g: &Genome, s: &Site) -> Option<Read> {
    if s.is_insertion() {
        return read_insertion(g, s);
    }
    let c = read(g, &s.snp())?;
    Some(Read { copies: c.copies(s.counted()), genotype: c.genotype, imputed: c.imputed, assumed_reference: c.assumed_reference })
}

/// N29insA (c.86dupA): only a VCF can say it, as `C` > `CA`. Chips report insertions as `I`/`D`,
/// which are never interpreted in this program.
fn read_insertion(g: &Genome, s: &Site) -> Option<Read> {
    if g.format != Format::Vcf {
        return None;
    }
    let pos = match g.build {
        Build::GRCh37 => s.pos37,
        Build::GRCh38 => s.pos38,
        _ => return None,
    };
    let chrom = Chrom::autosome(s.chrom)?;
    let vs = g.at(chrom, pos);
    if vs.is_empty() {
        // Only a gVCF or the differences of a whole genome say "not listed = reference".
        if !g.absent_is_reference(chrom, pos) {
            return None;
        }
        return Some(Read { genotype: "C/C".into(), copies: 0, imputed: false, assumed_reference: true });
    }
    for v in vs {
        let alleles: Vec<&Allele> = match &v.genotype {
            Genotype::Diploid(a, b) => vec![a, b],
            _ => continue,
        };
        let is_ins = |a: &Allele| matches!(a, Allele::Seq(x) if &**x == "CA");
        if alleles.iter().all(|a| is_ins(a) || matches!(a, Allele::C)) {
            let copies = alleles.iter().filter(|a| is_ins(a)).count() as u8;
            let name = |a: &Allele| if is_ins(a) { "CA" } else { "C" };
            return Some(Read { genotype: format!("{}/{}", name(alleles[0]), name(alleles[1])), copies, imputed: v.imputed.is_some(), assumed_reference: false });
        }
    }
    None
}

fn use_of(s: &Site, r: Option<&Read>) -> SnpUse {
    SnpUse {
        rsid: s.rsid,
        gene: s.gene,
        counted: s.counted(),
        web: format!("rs{}_{}", s.rsid, s.web),
        genotype: r.map(|r| r.genotype.clone()),
        copies: r.map(|r| r.copies),
        imputed: r.is_some_and(|r| r.imputed),
        assumed_reference: r.is_some_and(|r| r.assumed_reference),
        rare_assumed: r.is_none() && s.rare,
    }
}

/// The copies of each predictor of a model, or the common variants that are missing.
fn inputs(m: &Model, reads: &dyn Fn(u32) -> Option<Read>) -> std::result::Result<(Vec<f64>, Vec<SnpUse>), Vec<u32>> {
    let mut x = Vec::new();
    let mut uses = Vec::new();
    let mut missing = Vec::new();
    for &rs in &m.predictors {
        let s = site(rs);
        let r = reads(rs);
        if r.is_none() && !s.rare {
            missing.push(rs);
        }
        x.push(r.as_ref().map(|r| f64::from(r.copies)).unwrap_or(0.0));
        uses.push(use_of(s, r.as_ref()));
    }
    if missing.is_empty() {
        Ok((x, uses))
    } else {
        Err(missing)
    }
}

fn best(p: &[(&'static str, f64)]) -> (usize, &'static str, f64) {
    let (i, (c, v)) = p.iter().enumerate().max_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).unwrap();
    (i, *c, *v)
}

/// Reading of the eye colour: the most likely category.
pub fn eye_conclusion(p: &[(&'static str, f64)]) -> &'static str {
    best(p).1
}

/// Reading of hair colour with hair shade (the guide of Walsh et al. 2013/2014, as in the
/// manual of the web tool). `p` = blond, brown, red, black; `light` = probability of light.
pub fn hair_conclusion(p: &[(&'static str, f64)], light: f64) -> &'static str {
    let v = |c: &str| p.iter().find(|x| x.0 == c).unwrap().1;
    let (blond, brown, red, black) = (v("blond"), v("brown"), v("red"), v("black"));
    if black > blond && black >= brown && black > red {
        return if black > 0.7 || 1.0 - light > 0.5 { "black" } else { "dark_brown_black" };
    }
    if blond >= brown && blond > red && blond > black {
        return if blond > 0.7 {
            if light > 0.95 {
                "blond"
            } else {
                "blond_dark_blond"
            }
        } else if light > 0.9 {
            "blond_dark_blond"
        } else {
            "dark_blond_brown"
        };
    }
    if brown >= blond && brown > red && brown > black {
        return if brown > 0.7 {
            if light > 0.8 {
                "brown"
            } else {
                "brown_dark_brown"
            }
        } else if light > 0.8 {
            "brown_dark_brown"
        } else {
            "dark_brown_black"
        };
    }
    "red"
}

/// Reading of skin colour with the second most likely category (Chaitanya et al. 2018,
/// table 2, as in the manual of the web tool). `p` in display order (very pale … dark to black).
pub fn skin_conclusion(p: &[(&'static str, f64)]) -> &'static str {
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|a, b| p[*b].1.total_cmp(&p[*a].1));
    let (first, second) = (order[0], order[1]);
    let (p1, p2) = (p[first].1, p[second].1);
    if p1 > 0.9 {
        return match first {
            0 => "very_pale",
            1 => "pale",
            2 if second == 4 => "dark",
            2 => "intermediate",
            3 => "dark",
            _ => "dark_black",
        };
    }
    if p1 > 0.7 {
        return match first {
            0 if p2 < 0.15 => "very_pale",
            0 => "very_pale_darker",
            1 if p2 < 0.15 => "pale",
            1 if second == 0 => "pale_lighter",
            1 => "pale_darker",
            2 if p2 < 0.15 => "intermediate",
            2 if second < 2 => "intermediate_lighter",
            2 => "intermediate_darker",
            3 if second == 4 => "dark_black",
            3 => "dark",
            _ => "dark_black",
        };
    }
    match first {
        0 if second == 1 => "pale_lighter",
        0 if second == 2 => "intermediate_lighter",
        0 => "dark_lighter",
        1 if second == 0 => "pale",
        1 if second == 2 => "intermediate_lighter",
        1 => "dark_lighter",
        2 if second > 2 => "intermediate_darker",
        2 => "intermediate",
        3 if second == 4 => "dark_black_dark",
        3 => "dark",
        _ if second == 3 => "dark_black_dark",
        _ => "dark_black",
    }
}

fn reliability(probability: f64, auc: f64, snps: &[SnpUse], provisional: bool) -> (Reliability, Vec<&'static str>, usize) {
    let deduced = snps.iter().filter(|u| u.imputed).count();
    let many = deduced * 3 > snps.len();
    let mut reasons = Vec::new();
    if provisional {
        reasons.push("provisional");
    }
    if probability < 0.5 {
        reasons.push("very_low_probability");
    } else if probability < 0.7 {
        reasons.push("low_probability");
    }
    if auc < 0.85 {
        reasons.push("low_auc");
    }
    if many {
        reasons.push("many_deduced");
    } else if deduced > 0 {
        reasons.push("deduced");
    }
    if snps.iter().any(|u| u.rare_assumed) {
        reasons.push("rare_assumed");
    }
    if snps.iter().any(|u| u.assumed_reference) {
        reasons.push("assumed_reference");
    }
    // The level is the model's own likelihood, the probability of the colour (decided by the
    // author, 25-nov): the rest (AUC, deduced, provisional coefficient) stays as reasons only.
    let r = if probability >= 0.7 {
        Reliability::Good
    } else if probability >= 0.5 {
        Reliability::Fair
    } else {
        Reliability::Poor
    };
    (r, reasons, deduced)
}

/// The four models from already-known copies of the counted alleles (the web tool's input),
/// one per predictor of each model. For the tests.
pub fn probabilities_from_copies(model_id: &str, copies: &dyn Fn(u32) -> f64) -> Vec<(&'static str, f64)> {
    let m = model(model_id);
    let x: Vec<f64> = m.predictors.iter().map(|rs| copies(*rs)).collect();
    m.probabilities(&x)
}

fn prediction(model_id: &'static str, p: Vec<(&'static str, f64)>, snps: Vec<SnpUse>, shade: Option<Vec<(&'static str, f64)>>) -> Prediction {
    let m = model(model_id);
    let (i, predicted, probability) = best(&p);
    let auc = m.categories[i].1;
    let conclusion = match model_id {
        "eye" => eye_conclusion(&p),
        "hair" => hair_conclusion(&p, shade.as_ref().map(|s| s[0].1).unwrap_or(0.5)),
        _ => skin_conclusion(&p),
    };
    let provisional = model_id == "hair" && snps.iter().any(|u| u.rsid == PROVISIONAL && u.copies.unwrap_or(0) > 0);
    let (reliability, reasons, deduced) = reliability(probability, auc, &snps, provisional);
    let total = snps.len();
    let read = snps.iter().filter(|u| u.genotype.is_some()).count();
    Prediction { model: model_id, probabilities: p, predicted, probability, auc, shade, conclusion, reliability, reasons, snps, total, read, deduced }
}

pub fn analyse(g: &Genome) -> Pigmentation {
    let reads: Vec<(u32, Option<Read>)> = SITES.iter().map(|s| (s.rsid, read_site(g, s))).collect();
    let get = |rs: u32| reads.iter().find(|r| r.0 == rs).and_then(|r| r.1.clone());
    let mut blocked = Vec::new();
    let run = |id: &str| inputs(model(id), &get).map(|(x, snps)| (model(id).probabilities(&x), snps));
    let eye = match run("eye") {
        Ok((p, snps)) => Some(prediction("eye", p, snps, None)),
        Err(missing) => {
            blocked.push(Blocked { model: "eye", missing });
            None
        }
    };
    // Hair colour goes with its shade (the guide reads both): one card, which needs both.
    let hair = match (run("hair"), run("shade")) {
        (Ok((p, snps)), Ok((sp, _))) => Some(prediction("hair", p, snps, Some(sp))),
        (a, b) => {
            let mut missing: Vec<u32> = a.err().into_iter().chain(b.err()).flatten().collect();
            missing.sort_by_key(|rs| SITES.iter().position(|s| s.rsid == *rs));
            missing.dedup();
            blocked.push(Blocked { model: "hair", missing });
            None
        }
    };
    let skin = match run("skin") {
        Ok((p, snps)) => Some(prediction("skin", p, snps, None)),
        Err(missing) => {
            blocked.push(Blocked { model: "skin", missing });
            None
        }
    };
    let coverage = SITES
        .iter()
        .map(|s| {
            let r = get(s.rsid);
            let used_by = models().iter().filter(|m| m.predictors.contains(&s.rsid)).map(|m| m.id).collect();
            CoverageSnp { rsid: s.rsid, gene: s.gene, used_by, genotype: r.as_ref().map(|r| r.genotype.clone()), imputed: r.is_some_and(|r| r.imputed), rare: s.rare }
        })
        .collect();
    Pigmentation { eye, hair, skin, blocked, coverage }
}
