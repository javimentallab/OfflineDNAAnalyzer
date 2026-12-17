//! The variants of the section: a small table curated for the program (`data/variants.tsv`)
//! with its texts in each language (`data/texts/<lang>.tsv`; English when a language has
//! none yet), and who brought each allele to a region where an article says so
//! (`data/arrivals.tsv`).

use crate::Reliability;
use dna_traits::snp::Snp;

const TABLE: &str = include_str!("../data/variants.tsv");
const ARRIVALS: &str = include_str!("../data/arrivals.tsv");
const EN: &str = include_str!("../data/texts/en.tsv");
const ES: &str = include_str!("../data/texts/es.tsv");

/// Texts in one language, and whether they are the English fallback.
pub fn texts(lang: &str) -> (&'static str, bool) {
    match lang.split('-').next().unwrap_or("en") {
        "en" => (EN, false),
        "es" => (ES, false),
        "pt" => (include_str!("../data/texts/pt.tsv"), false),
        "fr" => (include_str!("../data/texts/fr.tsv"), false),
        "de" => (include_str!("../data/texts/de.tsv"), false),
        "it" => (include_str!("../data/texts/it.tsv"), false),
        "nl" => (include_str!("../data/texts/nl.tsv"), false),
        "pl" => (include_str!("../data/texts/pl.tsv"), false),
        "ru" => (include_str!("../data/texts/ru.tsv"), false),
        "uk" => (include_str!("../data/texts/uk.tsv"), false),
        "ja" => (include_str!("../data/texts/ja.tsv"), false),
        "ko" => (include_str!("../data/texts/ko.tsv"), false),
        "th" => (include_str!("../data/texts/th.tsv"), false),
        "hi" => (include_str!("../data/texts/hi.tsv"), false),
        "nb" => (include_str!("../data/texts/nb.tsv"), false),
        "sv" => (include_str!("../data/texts/sv.tsv"), false),
        "da" => (include_str!("../data/texts/da.tsv"), false),
        "fi" => (include_str!("../data/texts/fi.tsv"), false),
        "cs" => (include_str!("../data/texts/cs.tsv"), false),
        "hu" => (include_str!("../data/texts/hu.tsv"), false),
        "tr" => (include_str!("../data/texts/tr.tsv"), false),
        "vi" => (include_str!("../data/texts/vi.tsv"), false),
        "id" => (include_str!("../data/texts/id.tsv"), false),
        "ar" => (include_str!("../data/texts/ar.tsv"), false),
        "he" => (include_str!("../data/texts/he.tsv"), false),
        "zh" | "zh-CN" => (include_str!("../data/texts/zh-CN.tsv"), false),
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
    /// How well the articles establish where and when it appeared and how it spread.
    pub evidence: Reliability,
    pub references: Vec<(String, String)>,
    /// Regions where an article says who brought it and when.
    pub arrivals: Vec<ArrivalDef>,
}

#[derive(Clone, Debug)]
pub struct ArrivalDef {
    pub region: String,
    pub people: String,
    /// Calendar year (negative = BC), None when the articles do not date it.
    pub year: Option<i32>,
    pub references: Vec<(String, String)>,
}

fn refs(s: &str) -> Vec<(String, String)> {
    s.split(';').filter_map(|r| r.split_once('|').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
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
        if c.len() < 12 {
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
            references: refs(c[11]),
            arrivals: Vec::new(),
        });
    }
    for line in ARRIVALS.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 5 {
            continue;
        }
        if let Some(v) = out.iter_mut().find(|v| v.id == c[0]) {
            v.arrivals.push(ArrivalDef { region: c[1].into(), people: c[2].into(), year: c[3].parse().ok(), references: refs(c[4]) });
        }
    }
    out
}

/// The peoples of `data/arrivals.tsv` and where they came from (longitude, latitude), for the
/// arrows of the globe (none for the hunter-gatherers, who were already there). Each one has
/// its text in `history.people` of the interface.
pub const PEOPLES: &[(&str, [f64; 2])] = &[
    ("hunter_gatherers", [-4.5, 42.9]),
    ("farmers", [32.9, 39.0]),
    // Farmers with Early Neolithic ancestry from Iberia who reached Morocco (Fregel et al. 2018;
    // Simoes et al. 2023 find Iberian Early Neolithic the best source): southern Iberia.
    ("iberian_farmers", [-4.0, 37.5]),
    ("steppe", [45.0, 47.5]),
    // People from western Eurasia who reached East Africa (Crawford et al. 2017 only say
    // "western Eurasia"): a point in the Levant, to draw the arrow.
    ("west_eurasians", [36.0, 31.0]),
    // Herders of eastern Africa who reached southern Africa (Lin et al. 2018): Kenya, Tanzania.
    ("east_african_herders", [36.0, -2.0]),
    // North African people who mixed with the ancestors of the Fulani (Vicente et al. 2019).
    ("north_africans", [3.0, 30.0]),
];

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
            for a in &v.arrivals {
                assert!(PEOPLES.iter().any(|(id, _)| *id == a.people), "{} {}", v.id, a.people);
                assert!(dna_core::world::world_region(&a.region).is_some(), "{} {}", v.id, a.region);
                assert!(!a.references.is_empty(), "{} {}", v.id, a.region);
                for (label, doi) in &a.references {
                    assert!(doi.starts_with("10.") && label.is_ascii(), "{} {} {label} {doi}", v.id, a.region);
                    // The articles of an arrival are also among those of its variant.
                    assert!(v.references.iter().any(|(_, d)| d == doi), "{} {} {doi}", v.id, a.region);
                }
                // The hunter-gatherers were already there: no date of arrival.
                assert!(a.people != "hunter_gatherers" || a.year.is_none(), "{} {}", v.id, a.region);
            }
            // One line for each region and people.
            let mut keys: Vec<(&str, &str)> = v.arrivals.iter().map(|a| (a.region.as_str(), a.people.as_str())).collect();
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), v.arrivals.len(), "{}", v.id);
            for &lang in dna_core::LANGUAGES {
                let ([title, tr, history, note], untranslated) = text_of(lang, &v.id);
                assert!(!untranslated && !title.is_empty() && !tr.is_empty() && !history.is_empty() && !note.is_empty(), "{} {lang}", v.id);
            }
        }
        // Every text line belongs to a variant.
        for &lang in dna_core::LANGUAGES {
            for line in texts(lang).0.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
                let id = line.split('\t').next().unwrap();
                assert!(t.iter().any(|v| v.id == id), "{id} {lang}");
            }
        }
        assert!(!text_of("zh", "lct_lactase").1 && !text_of("fr", "lct_lactase").1);
        assert!(text_of("ca", "lct_lactase").1);
        // Every line of arrivals.tsv belongs to a variant.
        let lines = ARRIVALS.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).count();
        assert_eq!(lines, t.iter().map(|v| v.arrivals.len()).sum::<usize>());
        let lct = t.iter().find(|v| v.id == "lct_lactase").unwrap();
        assert!(lct.arrivals.iter().any(|a| a.region == "iberia" && a.people == "steppe" && a.year == Some(-2500)));
        // Not only Europe: every people of PEOPLES is used, and there are arrivals in Africa.
        let all: Vec<&ArrivalDef> = t.iter().flat_map(|v| &v.arrivals).collect();
        for (id, _) in PEOPLES {
            assert!(all.iter().any(|a| a.people == *id), "{id}");
        }
        let skin = t.iter().find(|v| v.id == "slc24a5_skin").unwrap();
        assert!(skin.arrivals.iter().any(|a| a.region == "southern_africa" && a.people == "east_african_herders" && a.year == Some(-50)));
        assert!(skin.arrivals.iter().any(|a| a.region == "north_europe" && a.people == "hunter_gatherers" && a.year.is_none()));
    }
}
