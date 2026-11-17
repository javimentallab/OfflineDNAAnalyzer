//! The variants of the section: a small table curated for the program (`data/variants.tsv`)
//! with its texts in each language (`data/texts/<lang>.tsv`; English when a language has
//! none yet).

use crate::Reliability;
use dna_traits::snp::Snp;

const TABLE: &str = include_str!("../data/variants.tsv");
const EN: &str = include_str!("../data/texts/en.tsv");
const ES: &str = include_str!("../data/texts/es.tsv");

/// Texts in one language, and whether they are the English fallback.
pub fn texts(lang: &str) -> (&'static str, bool) {
    match lang.split('-').next().unwrap_or("en") {
        "en" => (EN, false),
        "es" => (ES, false),
        _ => (EN, true),
    }
}

/// Title, trait, history and note of a variant.
pub fn text_of(lang: &str, id: &str) -> ([String; 4], bool) {
    let (text, untranslated) = texts(lang);
    for line in text.lines() {
        let c: Vec<&str> = line.split('\t').collect();
        if c.first() == Some(&id) && c.len() >= 5 {
            return ([c[1].into(), c[2].into(), c[3].into(), c[4].into()], untranslated);
        }
    }
    (Default::default(), untranslated)
}

#[derive(Clone, Debug)]
pub struct VariantDef {
    pub id: String,
    pub snp: Snp,
    /// The allele whose history is told (plus strand of GRCh37).
    pub allele: char,
    pub category: String,
    /// How well the articles establish when and with whom it arrived.
    pub evidence: Reliability,
    pub peoples: Vec<String>,
    pub year: Option<i32>,
    pub references: Vec<(String, String)>,
}

fn leak(s: &str) -> &'static str {
    // The table is parsed once (see `table`): the gene names live as long as the program.
    Box::leak(s.to_string().into_boxed_str())
}

/// The table, parsed once.
pub fn table() -> &'static [VariantDef] {
    static T: std::sync::OnceLock<Vec<VariantDef>> = std::sync::OnceLock::new();
    T.get_or_init(parse)
}

fn parse() -> Vec<VariantDef> {
    let mut out = Vec::new();
    for line in TABLE.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 14 {
            continue;
        }
        let ch = |s: &str| s.chars().next().unwrap_or('N');
        let evidence = match c[10] {
            "good" => Reliability::Good,
            "fair" => Reliability::Fair,
            _ => Reliability::Poor,
        };
        out.push(VariantDef {
            id: c[0].into(),
            snp: Snp {
                rsid: c[1].parse().unwrap_or(0),
                gene: leak(c[2]),
                chrom: c[3].parse().unwrap_or(0),
                pos37: c[4].parse().unwrap_or(0),
                pos38: c[5].parse().unwrap_or(0),
                reference: ch(c[6]),
                alt: ch(c[7]),
                eur_alt: 0.0,
            },
            allele: ch(c[8]),
            category: c[9].into(),
            evidence,
            peoples: c[11].split(';').filter(|s| !s.is_empty()).map(String::from).collect(),
            year: c[12].parse().ok(),
            references: c[13].split(';').filter_map(|r| r.split_once('|').map(|(a, b)| (a.to_string(), b.to_string()))).collect(),
        });
    }
    out
}

/// The peoples whose arrival the globe draws: where they came from (longitude, latitude).
pub const PEOPLES: &[(&str, [f64; 2])] = &[("hunter_gatherers", [-4.5, 42.9]), ("farmers", [32.9, 39.0]), ("steppe", [45.0, 47.5])];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_complete_in_every_language() {
        let t = table();
        assert!(t.len() >= 12);
        let mut ids: Vec<&str> = t.iter().map(|v| v.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), t.len());
        for v in t {
            assert!(v.snp.rsid > 0 && (1..=22).contains(&v.snp.chrom) && v.snp.pos37 > 0 && v.snp.pos38 > 0, "{}", v.id);
            assert!(v.allele == v.snp.reference || v.allele == v.snp.alt, "{}", v.id);
            assert!(!v.references.is_empty(), "{}", v.id);
            for (_, doi) in &v.references {
                assert!(doi.starts_with("10."), "{} {doi}", v.id);
            }
            for p in &v.peoples {
                assert!(PEOPLES.iter().any(|(id, _)| id == p), "{} {p}", v.id);
            }
            for lang in ["en", "es"] {
                let ([title, tr, history, note], untranslated) = text_of(lang, &v.id);
                assert!(!untranslated && !title.is_empty() && !tr.is_empty() && !history.is_empty() && !note.is_empty(), "{} {lang}", v.id);
            }
        }
        assert!(text_of("fr", "lct_lactase").1);
    }
}
