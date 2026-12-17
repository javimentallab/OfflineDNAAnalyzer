//! Archaic variants with a studied effect: a small table curated for the program from the
//! scientific articles (`data/effects.tsv`), with its texts in each language
//! (`data/effects/<lang>.tsv`; English when a language has none yet). The ones about health
//! (column `section`) are shown in Health, tab «Archaic variants» (`dna-health`, module
//! `archaic`); this section shows only the others, and names those in a note.

use crate::geno::{dosage, genotype_text, Calls};
use crate::Reliability;
use dna_db::postable::base_code;
use serde::Serialize;

const TABLE: &str = include_str!("../data/effects.tsv");
const EN: &str = include_str!("../data/effects/en.tsv");
const ES: &str = include_str!("../data/effects/es.tsv");

/// Texts of the effects table in one language, and whether it is the English fallback.
fn texts(lang: &str) -> (&'static str, bool) {
    match lang.split('-').next().unwrap_or("en") {
        "en" => (EN, false),
        "es" => (ES, false),
        "pt" => (include_str!("../data/effects/pt.tsv"), false),
        "fr" => (include_str!("../data/effects/fr.tsv"), false),
        "de" => (include_str!("../data/effects/de.tsv"), false),
        "it" => (include_str!("../data/effects/it.tsv"), false),
        "nl" => (include_str!("../data/effects/nl.tsv"), false),
        "pl" => (include_str!("../data/effects/pl.tsv"), false),
        "ru" => (include_str!("../data/effects/ru.tsv"), false),
        "uk" => (include_str!("../data/effects/uk.tsv"), false),
        "ja" => (include_str!("../data/effects/ja.tsv"), false),
        "ko" => (include_str!("../data/effects/ko.tsv"), false),
        "th" => (include_str!("../data/effects/th.tsv"), false),
        "hi" => (include_str!("../data/effects/hi.tsv"), false),
        "nb" => (include_str!("../data/effects/nb.tsv"), false),
        "sv" => (include_str!("../data/effects/sv.tsv"), false),
        "da" => (include_str!("../data/effects/da.tsv"), false),
        "fi" => (include_str!("../data/effects/fi.tsv"), false),
        "cs" => (include_str!("../data/effects/cs.tsv"), false),
        "hu" => (include_str!("../data/effects/hu.tsv"), false),
        "tr" => (include_str!("../data/effects/tr.tsv"), false),
        "vi" => (include_str!("../data/effects/vi.tsv"), false),
        "id" => (include_str!("../data/effects/id.tsv"), false),
        "ar" => (include_str!("../data/effects/ar.tsv"), false),
        "he" => (include_str!("../data/effects/he.tsv"), false),
        "zh" | "zh-CN" => (include_str!("../data/effects/zh-CN.tsv"), false),
        _ => (EN, true),
    }
}

/// Title, effect, detail and note of an effect in a language, and whether they are the English
/// ones; `None` for an id the table does not have. To show a saved result in another language
/// without analysing it again.
pub fn text_of(lang: &str, id: &str) -> Option<([String; 4], bool)> {
    let (text, untranslated) = texts(lang);
    text.lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c.first() == Some(&id) && c.len() >= 5)
        .map(|c| ([c[1].into(), c[2].into(), c[3].into(), c[4].into()], untranslated))
}

#[derive(Clone, Debug)]
pub struct Snp {
    pub rsid: String,
    pub chrom: u8,
    pub pos: u32,
    pub reference: u8,
    pub alt: u8,
    pub archaic: u8,
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub id: String,
    pub genes: Vec<String>,
    pub archaic: String,
    pub categories: Vec<String>,
    pub evidence: Reliability,
    pub snps: Vec<Snp>,
    pub references: Vec<(String, String)>,
    /// Shown in Health, not in this section.
    pub health: bool,
}

pub fn table() -> Vec<Effect> {
    let mut out = Vec::new();
    for line in TABLE.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 7 {
            continue;
        }
        let evidence = match c[4] {
            "good" => Reliability::Good,
            "fair" => Reliability::Fair,
            _ => Reliability::Poor,
        };
        let snps = c[5]
            .split(';')
            .filter_map(|s| {
                let f: Vec<&str> = s.split(':').collect();
                (f.len() == 6).then(|| Snp {
                    rsid: f[0].into(),
                    chrom: f[1].parse().unwrap_or(0),
                    pos: f[2].parse().unwrap_or(0),
                    reference: base_code(f[3]).unwrap_or(9),
                    alt: base_code(f[4]).unwrap_or(9),
                    archaic: base_code(f[5]).unwrap_or(9),
                })
            })
            .collect();
        let references = c[6].split(';').filter_map(|r| r.split_once('|').map(|(a, b)| (a.to_string(), b.to_string()))).collect();
        out.push(Effect {
            id: c[0].into(),
            genes: c[1].split(';').map(String::from).collect(),
            archaic: c[2].into(),
            categories: c[3].split(';').map(String::from).collect(),
            evidence,
            snps,
            references,
            health: c.get(7) == Some(&"health"),
        });
    }
    out
}

/// An effect shown in another section, named in a note of this one.
#[derive(Clone, Debug, Serialize)]
pub struct Elsewhere {
    pub id: String,
    pub title: String,
}

/// The effects about health, shown in Health instead of here.
pub fn in_health(lang: &str) -> Vec<Elsewhere> {
    let (text, _) = texts(lang);
    table()
        .into_iter()
        .filter(|e| e.health)
        .map(|e| {
            let title = text.lines().map(|l| l.split('\t').collect::<Vec<_>>()).find(|c| c[0] == e.id).and_then(|c| c.get(1).map(|t| t.to_string())).unwrap_or_default();
            Elsewhere { id: e.id, title }
        })
        .collect()
}

#[derive(Clone, Debug, Serialize)]
pub struct SnpCall {
    pub rsid: String,
    pub chrom: u8,
    pub pos: u32,
    pub reference: String,
    pub alt: String,
    pub archaic_allele: String,
    /// Your genotype, if the file reads it.
    pub genotype: Option<String>,
    pub copies: Option<u8>,
    pub imputed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Reference {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct EffectResult {
    pub id: String,
    pub genes: Vec<String>,
    /// `neanderthal` or `denisovan`.
    pub archaic: String,
    pub categories: Vec<String>,
    /// How well the effect is established, before looking at your file.
    pub evidence: Reliability,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
    pub title: String,
    pub effect: String,
    pub detail: String,
    pub note: String,
    /// The texts are the English ones: this language has no table yet.
    pub untranslated: bool,
    pub snps: Vec<SnpCall>,
    /// Archaic copies you carry (from the first SNP read), if any is read.
    pub copies: Option<u8>,
    pub imputed: bool,
    pub references: Vec<Reference>,
}

/// The effects of one section: `health` true for Health, false for this one.
pub fn evaluate(calls: &Calls, lang: &str, health: bool) -> Vec<EffectResult> {
    let (text, untranslated) = texts(lang);
    let text_of = |id: &str| -> [String; 4] {
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.first() == Some(&id) && c.len() >= 5 {
                return [c[1].into(), c[2].into(), c[3].into(), c[4].into()];
            }
        }
        Default::default()
    };
    let code = dna_db::postable::code_base;
    table()
        .into_iter()
        .filter(|e| e.health == health)
        .map(|e| {
            let snps: Vec<SnpCall> = e
                .snps
                .iter()
                .map(|s| {
                    let call = calls.get(s.chrom, s.pos);
                    let d = call.and_then(|c| dosage(c.a, c.b, s.reference, s.alt));
                    let copies = d.map(|d| if s.archaic == s.alt { d } else { 2 - d });
                    SnpCall {
                        rsid: s.rsid.clone(),
                        chrom: s.chrom,
                        pos: s.pos,
                        reference: code(s.reference).into(),
                        alt: code(s.alt).into(),
                        archaic_allele: code(s.archaic).into(),
                        genotype: call.filter(|_| d.is_some()).map(|c| genotype_text(c.a, c.b)),
                        copies,
                        imputed: call.is_some_and(|c| c.imputed) && d.is_some(),
                    }
                })
                .collect();
            let first = snps.iter().find(|s| s.copies.is_some());
            let copies = first.and_then(|s| s.copies);
            let imputed = first.is_some_and(|s| s.imputed);
            let mut reasons = vec![format!("evidence_{}", e.evidence.key())];
            let mut reliability = e.evidence;
            let read: Vec<u8> = snps.iter().filter_map(|s| s.copies).collect();
            if read.iter().any(|c| *c != read[0]) {
                reasons.push("snps_disagree".into());
                reliability = reliability.lower();
            }
            if imputed {
                reasons.push("imputed".into());
                reliability = reliability.lower();
            }
            let [title, effect, detail, note] = text_of(&e.id);
            EffectResult {
                id: e.id,
                genes: e.genes,
                archaic: e.archaic,
                categories: e.categories,
                evidence: e.evidence,
                reliability,
                reasons,
                title,
                effect,
                detail,
                note,
                untranslated,
                snps,
                copies,
                imputed,
                references: e.references.into_iter().map(|(label, doi)| Reference { url: format!("https://doi.org/{doi}"), label }).collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_complete_in_every_language() {
        let t = table();
        assert!(t.len() >= 7);
        for e in &t {
            assert!(!e.snps.is_empty(), "{}", e.id);
            for s in &e.snps {
                assert!(s.reference < 4 && s.alt < 4 && (s.archaic == s.reference || s.archaic == s.alt), "{} {}", e.id, s.rsid);
                assert!((1..=22).contains(&s.chrom) && s.pos > 0);
            }
            assert!(!e.references.is_empty());
            for &lang in dna_core::LANGUAGES {
                let (text, untranslated) = texts(lang);
                assert!(!untranslated, "{lang}");
                let line = text.lines().find(|l| l.split('\t').next() == Some(e.id.as_str())).unwrap_or_else(|| panic!("{} has no text in {lang}", e.id));
                assert_eq!(line.split('\t').count(), 5, "{} {lang}", e.id);
                assert!(line.split('\t').take(4).all(|x| !x.is_empty()), "{} {lang}", e.id);
            }
        }
        // Every text line belongs to an effect.
        for &lang in dna_core::LANGUAGES {
            for line in texts(lang).0.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
                let id = line.split('\t').next().unwrap();
                assert!(t.iter().any(|e| e.id == id), "{id} {lang}");
            }
        }
        assert!(!texts("zh").1 && texts("ca").1);
    }

    #[test]
    fn reads_archaic_copies() {
        // rs35044562 A>G, archaic G: AG = 1 copy. rs1131476 G>A with the archaic allele on the reference: AA = 0.
        let calls = Calls::from_list(&[(3, 45909024, 0, 2, false), (12, 113357209, 0, 0, false)]);
        let r = evaluate(&calls, "es", true);
        let covid = r.iter().find(|e| e.id == "covid_chr3").unwrap();
        assert_eq!(covid.copies, Some(1));
        assert_eq!(covid.reliability, Reliability::Good);
        assert!(covid.title.contains("COVID-19"));
        assert!(!covid.untranslated);
        let oas = r.iter().find(|e| e.id == "oas1").unwrap();
        assert_eq!(oas.copies, Some(0));
        assert!(r.iter().find(|e| e.id == "pgr").unwrap().copies.is_none());
        assert!(!evaluate(&calls, "fr", true)[0].untranslated);
        assert!(evaluate(&calls, "ca", true)[0].untranslated);
    }

    #[test]
    fn health_effects_are_apart() {
        let calls = Calls::from_list(&[]);
        let here: Vec<String> = evaluate(&calls, "es", false).into_iter().map(|e| e.id).collect();
        assert_eq!(here, ["bnc2"]);
        let health: Vec<String> = evaluate(&calls, "es", true).into_iter().map(|e| e.id).collect();
        assert_eq!(health, ["covid_chr3", "oas1", "slc16a11", "scn9a", "pgr", "tlr"]);
        let named = in_health("es");
        assert_eq!(named.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), health);
        assert!(named.iter().all(|e| !e.title.is_empty()));
    }
}
