//! Single-gene traits: a small table made for the program, one well-studied variant per
//! trait, each with the articles that support it. The texts that explain every result
//! live in the interface translations, keyed by `id` and the number of copies.
//!
//! Evidence level of each trait (before looking at the file):
//! * good (Fiable): the variant changes the protein or its amount and the association was
//!   replicated in independent studies, with a large effect (the genotype largely decides
//!   the trait: dry earwax, alcohol flush, lactase…).
//! * fair (Con dudas): the association is replicated (p < 5×10⁻⁸) but the effect is small
//!   or moderate: the trait also depends on many other genes or on habits.
//! * poor (Poco fiable): a single study, or an effect too small to say anything of one
//!   person.
//!
//! A genotype deduced by imputation lowers the level by one step.

use crate::snp::{read, Snp};
use crate::Reliability;
use dna_core::Genome;
use serde::Serialize;

#[derive(Clone, Copy, Debug)]
pub struct Ref {
    pub pmid: Option<u32>,
    /// Short citation: first author, journal and year.
    pub cite: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TraitDef {
    pub id: &'static str,
    /// `pigmentation`, `food`, `senses`, `body`, `sleep`, `hair`.
    pub category: &'static str,
    pub snp: Snp,
    /// Allele whose copies change the trait (plus strand).
    pub effect: char,
    pub level: Reliability,
    /// Effect size as published, shown as is (`OR 2.9`, `6% of the variation`): a key of
    /// the translations plus a number.
    pub size: (&'static str, f64),
    /// Where the variant is common enough to matter (`eas`, `eur`…); empty = everywhere.
    pub where_common: &'static str,
    /// Only meaningful for men.
    pub male_only: bool,
    pub refs: &'static [Ref],
}

const fn snp(rsid: u32, gene: &'static str, chrom: u8, pos37: u32, pos38: u32, reference: char, alt: char, eur_alt: f32) -> Snp {
    Snp { rsid, gene, chrom, pos37, pos38, reference, alt, eur_alt }
}

const fn r(pmid: u32, cite: &'static str) -> Ref {
    Ref { pmid: Some(pmid), cite }
}

pub const TRAITS: &[TraitDef] = &[
    TraitDef {
        id: "caffeine_cyp1a2",
        category: "food",
        snp: snp(762551, "CYP1A2", 15, 75041917, 74749576, 'C', 'A', 0.680),
        effect: 'A',
        level: Reliability::Fair,
        size: ("none", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(10233211, "Sachse C. et al., Br J Clin Pharmacol 1999"), r(16522833, "Cornelis M. C. et al., JAMA 2006")],
    },
    TraitDef {
        id: "coffee_ahr",
        category: "food",
        snp: snp(4410790, "AHR", 7, 17284577, 17244953, 'T', 'C', 0.615),
        effect: 'C',
        level: Reliability::Fair,
        size: ("none", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(21490707, "Cornelis M. C. et al., PLoS Genet 2011"), r(25288136, "Coffee and Caffeine Genetics Consortium, Mol Psychiatry 2015")],
    },
    TraitDef {
        id: "coffee_cyp1a1",
        category: "food",
        snp: snp(2472297, "CYP1A1", 15, 75027880, 74735539, 'C', 'T', 0.215),
        effect: 'T',
        level: Reliability::Fair,
        size: ("none", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(21357676, "Sulem P. et al., Hum Mol Genet 2011"), r(21490707, "Cornelis M. C. et al., PLoS Genet 2011")],
    },
    TraitDef {
        id: "alcohol_aldh2",
        category: "food",
        snp: snp(671, "ALDH2", 12, 112241766, 111803962, 'G', 'A', 0.0),
        effect: 'A',
        level: Reliability::Good,
        size: ("none", 0.0),
        where_common: "eas",
        male_only: false,
        refs: &[r(19320537, "Brooks P. J. et al., PLoS Med 2009"), r(37875790, "Cho Y. et al., BMC Genomics 2023")],
    },
    TraitDef {
        id: "alcohol_adh1b",
        category: "food",
        snp: snp(1229984, "ADH1B", 4, 100239319, 99318162, 'T', 'C', 0.971),
        effect: 'T',
        level: Reliability::Good,
        size: ("none", 0.0),
        where_common: "eas",
        male_only: false,
        refs: &[r(21968928, "Bierut L. J. et al., Mol Psychiatry 2012"), r(30643251, "Liu M. et al., Nat Genet 2019")],
    },
    TraitDef {
        id: "bitter_tas2r38",
        category: "senses",
        snp: snp(713598, "TAS2R38", 7, 141673345, 141973545, 'C', 'G', 0.423),
        effect: 'G',
        level: Reliability::Good,
        size: ("variance", 55.0),
        where_common: "",
        male_only: false,
        refs: &[r(12595690, "Kim U. K. et al., Science 2003"), r(20675712, "Reed D. R. et al., Hum Mol Genet 2010")],
    },
    TraitDef {
        id: "cilantro_or6a2",
        category: "senses",
        snp: snp(72921001, "OR6A2", 11, 6889648, 6868417, 'C', 'A', 0.357),
        effect: 'C',
        level: Reliability::Poor,
        size: ("or", 1.23),
        where_common: "",
        male_only: false,
        refs: &[Ref { pmid: None, cite: "Eriksson N. et al., Flavour 2012;1:22" }],
    },
    TraitDef {
        id: "earwax_abcc11",
        category: "body",
        snp: snp(17822931, "ABCC11", 16, 48258198, 48224287, 'C', 'T', 0.136),
        effect: 'T',
        level: Reliability::Good,
        size: ("recessive", 0.0),
        where_common: "eas",
        male_only: false,
        refs: &[r(16444273, "Yoshiura K. et al., Nat Genet 2006"), r(19710689, "Martin A. et al., J Invest Dermatol 2010")],
    },
    TraitDef {
        id: "muscle_actn3",
        category: "body",
        snp: snp(1815739, "ACTN3", 11, 66328095, 66560624, 'T', 'C', 0.566),
        effect: 'T',
        level: Reliability::Fair,
        size: ("recessive", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(12879365, "Yang N. et al., Am J Hum Genet 2003"), r(23358679, "Ma F. et al., PLoS One 2013")],
    },
    TraitDef {
        id: "chronotype_rgs16",
        category: "sleep",
        snp: snp(12736689, "RGS16", 1, 182549729, 182580594, 'T', 'C', 0.024),
        effect: 'C',
        level: Reliability::Fair,
        size: ("or", 1.35),
        where_common: "",
        male_only: false,
        refs: &[r(26835600, "Hu Y. et al., Nat Commun 2016"), r(27494321, "Jones S. E. et al., PLoS Genet 2016")],
    },
    TraitDef {
        id: "lactase_lct",
        category: "food",
        snp: snp(4988235, "MCM6", 2, 136608646, 135851076, 'G', 'A', 0.508),
        effect: 'A',
        level: Reliability::Good,
        size: ("dominant", 0.0),
        where_common: "eur",
        male_only: false,
        refs: &[r(11788828, "Enattah N. S. et al., Nat Genet 2002")],
    },
    TraitDef {
        id: "hair_shape_tchh",
        category: "hair",
        snp: snp(11803731, "TCHH", 1, 152083325, 152110849, 'A', 'T', 0.229),
        effect: 'T',
        level: Reliability::Fair,
        size: ("variance", 6.0),
        where_common: "eur",
        male_only: false,
        refs: &[r(19896111, "Medland S. E. et al., Am J Hum Genet 2009"), r(29220522, "Liu F. et al., Hum Mol Genet 2018")],
    },
    TraitDef {
        id: "hair_edar",
        category: "hair",
        snp: snp(3827760, "EDAR", 2, 109513601, 108897145, 'A', 'G', 0.011),
        effect: 'G',
        level: Reliability::Good,
        size: ("none", 0.0),
        where_common: "eas",
        male_only: false,
        refs: &[r(18065779, "Fujimoto A. et al., Hum Mol Genet 2008"), r(26926045, "Adhikari K. et al., Nat Commun 2016")],
    },
    TraitDef {
        id: "freckles_irf4",
        category: "pigmentation",
        snp: snp(12203592, "IRF4", 6, 396321, 396321, 'C', 'T', 0.116),
        effect: 'T',
        level: Reliability::Good,
        size: ("none", 0.0),
        where_common: "eur",
        male_only: false,
        refs: &[r(18483556, "Han J. et al., PLoS Genet 2008"), r(29739929, "Visconti A. et al., Nat Commun 2018")],
    },
    TraitDef {
        id: "skin_slc24a5",
        category: "pigmentation",
        snp: snp(1426654, "SLC24A5", 15, 48426484, 48134287, 'A', 'G', 0.003),
        effect: 'A',
        level: Reliability::Good,
        size: ("none", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(16357253, "Lamason R. L. et al., Science 2005")],
    },
    TraitDef {
        id: "skin_slc45a2",
        category: "pigmentation",
        snp: snp(16891982, "SLC45A2", 5, 33951693, 33951588, 'C', 'G', 0.938),
        effect: 'G',
        level: Reliability::Good,
        size: ("none", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(15714523, "Graf J. et al., Hum Mutat 2005"), r(18483556, "Han J. et al., PLoS Genet 2008")],
    },
    // Two variants with a small effect on eye colour, each read on its own (one card each,
    // never combined into an eye colour: that prediction with HERC2 markers is patented,
    // EP2195448, until 20-Aug-2027).
    TraitDef {
        id: "eyes_oca2",
        category: "pigmentation",
        snp: snp(1800407, "OCA2", 15, 28230318, 27985172, 'C', 'T', 0.076),
        effect: 'T',
        level: Reliability::Fair,
        size: ("none", 0.0),
        where_common: "eur",
        male_only: false,
        refs: &[r(17236130, "Duffy D. L. et al., Am J Hum Genet 2007"), r(17952075, "Sulem P. et al., Nat Genet 2007")],
    },
    TraitDef {
        id: "eyes_slc24a4",
        category: "pigmentation",
        snp: snp(12896399, "SLC24A4", 14, 92773663, 92307319, 'G', 'T', 0.430),
        effect: 'T',
        level: Reliability::Fair,
        size: ("none", 0.0),
        where_common: "",
        male_only: false,
        refs: &[r(17952075, "Sulem P. et al., Nat Genet 2007")],
    },
    TraitDef {
        id: "baldness_20p11",
        category: "hair",
        snp: snp(2180439, "PAX1", 20, 21853100, 21872462, 'C', 'T', 0.582),
        effect: 'T',
        level: Reliability::Fair,
        size: ("none", 0.0),
        where_common: "",
        male_only: true,
        refs: &[r(18849991, "Richards J. B. et al., Nat Genet 2008"), r(18849994, "Hillmer A. M. et al., Nat Genet 2008"), r(28196072, "Hagenaars S. P. et al., PLoS Genet 2017")],
    },
];

#[derive(Clone, Debug, Serialize)]
pub struct RefView {
    pub pmid: Option<u32>,
    pub cite: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct TraitResult {
    pub id: &'static str,
    pub category: &'static str,
    pub gene: &'static str,
    pub rsid: u32,
    pub chrom: u8,
    pub pos37: u32,
    pub reference: char,
    pub alt: char,
    pub effect: char,
    pub genotype: String,
    pub copies: u8,
    pub reliability: Reliability,
    /// The evidence level of the table, before the file.
    pub level: Reliability,
    pub imputed: bool,
    pub assumed_reference: bool,
    pub size_kind: &'static str,
    pub size: f64,
    pub where_common: &'static str,
    pub male_only: bool,
    pub refs: Vec<RefView>,
}

pub fn analyse(g: &Genome) -> (Vec<TraitResult>, Vec<&'static str>) {
    let mut out = Vec::new();
    let mut missing = Vec::new();
    for t in TRAITS {
        let Some(c) = read(g, &t.snp) else {
            missing.push(t.id);
            continue;
        };
        let reliability = if c.imputed { t.level.lower() } else { t.level };
        out.push(TraitResult {
            id: t.id,
            category: t.category,
            gene: t.snp.gene,
            rsid: t.snp.rsid,
            chrom: t.snp.chrom,
            pos37: t.snp.pos37,
            reference: t.snp.reference,
            alt: t.snp.alt,
            effect: t.effect,
            copies: c.copies(t.effect),
            genotype: c.genotype.clone(),
            reliability,
            level: t.level,
            imputed: c.imputed,
            assumed_reference: c.assumed_reference,
            size_kind: t.size.0,
            size: t.size.1,
            where_common: t.where_common,
            male_only: t.male_only,
            refs: t.refs.iter().map(|r| RefView { pmid: r.pmid, cite: r.cite }).collect(),
        });
    }
    (out, missing)
}
