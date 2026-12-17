//! Disease names in the interface language. ClinVar and ClinGen publish them only in
//! English: the official Orphanet name is used when there is one, then the program's
//! own table of automatic translations, and otherwise the English name.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NameOrigin {
    /// Orphanet nomenclature.
    Official,
    /// Translated once for the program; may contain mistakes.
    Automatic,
}

#[derive(Clone, Debug, Serialize)]
pub struct ConditionName {
    pub en: String,
    pub local: Option<String>,
    pub origin: Option<NameOrigin>,
    /// Orphanet code, when the disease is in Orphanet.
    pub orpha_code: Option<String>,
    /// Its codes in other databases (`OMIM:219700`, `Orphanet:586`, `MONDO:0009061`), to find
    /// it in MedlinePlus and HPO.
    pub ids: Vec<String>,
}

/// The OMIM, Orphanet and MONDO codes of a ClinVar or ClinGen list.
fn codes(ids: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids.split(',').map(str::trim) {
        if ["OMIM:", "Orphanet:", "MONDO:"].iter().any(|p| id.starts_with(p)) && !out.iter().any(|x| x == id) {
            out.push(id.to_string());
        }
    }
    out
}

/// Orphanet marks some entries with an upper-case note such as `NON RARE IN EUROPE: `.
pub fn strip_orphanet_prefix(name: &str) -> &str {
    if let Some((head, rest)) = name.split_once(": ") {
        let letters: Vec<char> = head.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.len() > 3 && letters.iter().all(|c| c.is_uppercase()) {
            return rest;
        }
    }
    name
}

/// Automatic translations shipped with the program: `english<TAB>translation` lines.
fn table(lang: &str) -> &'static str {
    match lang {
        "es" => include_str!("../data/conditions/es.tsv"),
        "pt" => include_str!("../data/conditions/pt.tsv"),
        "fr" => include_str!("../data/conditions/fr.tsv"),
        "de" => include_str!("../data/conditions/de.tsv"),
        "it" => include_str!("../data/conditions/it.tsv"),
        "nl" => include_str!("../data/conditions/nl.tsv"),
        "pl" => include_str!("../data/conditions/pl.tsv"),
        "ru" => include_str!("../data/conditions/ru.tsv"),
        "uk" => include_str!("../data/conditions/uk.tsv"),
        "ja" => include_str!("../data/conditions/ja.tsv"),
        "ko" => include_str!("../data/conditions/ko.tsv"),
        "th" => include_str!("../data/conditions/th.tsv"),
        "hi" => include_str!("../data/conditions/hi.tsv"),
        "nb" => include_str!("../data/conditions/nb.tsv"),
        "sv" => include_str!("../data/conditions/sv.tsv"),
        "da" => include_str!("../data/conditions/da.tsv"),
        "fi" => include_str!("../data/conditions/fi.tsv"),
        "cs" => include_str!("../data/conditions/cs.tsv"),
        "hu" => include_str!("../data/conditions/hu.tsv"),
        "tr" => include_str!("../data/conditions/tr.tsv"),
        "vi" => include_str!("../data/conditions/vi.tsv"),
        "id" => include_str!("../data/conditions/id.tsv"),
        "ar" => include_str!("../data/conditions/ar.tsv"),
        "he" => include_str!("../data/conditions/he.tsv"),
        "zh" | "zh-CN" => include_str!("../data/conditions/zh-CN.tsv"),
        _ => "",
    }
}

pub struct Namer {
    lang: String,
    orpha: Option<Connection>,
    auto: HashMap<String, &'static str>,
    cache: RefCell<HashMap<(String, String), ConditionName>>,
}

impl Namer {
    pub fn new(lang: &str, orpha: Option<Connection>) -> Namer {
        let auto = table(lang)
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(en, tr)| (en.to_lowercase(), tr))
            .collect();
        Namer { lang: lang.to_string(), orpha, auto, cache: RefCell::new(HashMap::new()) }
    }

    pub fn has_official(&self) -> bool {
        self.orpha.is_some()
    }

    /// `ids` is the ClinVar list (`Orphanet:791,OMIM:268000,MONDO:0019200`) or a MONDO id.
    pub fn name(&self, en: &str, ids: &str) -> ConditionName {
        let key = (en.to_string(), ids.to_string());
        if let Some(n) = self.cache.borrow().get(&key) {
            return n.clone();
        }
        let mut n = self.lookup(en, ids);
        n.ids = codes(ids);
        self.cache.borrow_mut().insert(key, n.clone());
        n
    }

    fn lookup(&self, en: &str, ids: &str) -> ConditionName {
        let plain = ConditionName { en: en.to_string(), local: None, origin: None, orpha_code: None, ids: Vec::new() };
        if let Some(c) = &self.orpha {
            for id in ids.split(',').map(str::trim).filter(|x| !x.is_empty()) {
                let found: Option<(String, String)> = if let Some(code) = id.strip_prefix("Orphanet:") {
                    c.query_row("SELECT code, name FROM orpha WHERE code=?1", params![code], |r| Ok((r.get(0)?, r.get(1)?)))
                        .optional()
                        .ok()
                        .flatten()
                } else if id.starts_with("OMIM:") || id.starts_with("MONDO:") {
                    c.query_row(
                        "SELECT o.code, o.name FROM xref x JOIN orpha o USING(code) WHERE x.ref=?1 LIMIT 1",
                        params![id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                    .ok()
                    .flatten()
                } else {
                    None
                };
                if let Some((code, local)) = found {
                    let local = strip_orphanet_prefix(&local).to_string();
                    // In English the ClinVar/ClinGen name stays; the Orphanet code is still useful.
                    let local = (self.lang != "en").then_some(local);
                    let origin = local.as_ref().map(|_| NameOrigin::Official);
                    return ConditionName { en: en.to_string(), local, origin, orpha_code: Some(code), ids: Vec::new() };
                }
            }
        }
        if self.lang == "en" {
            return plain;
        }
        if let Some(t) = self.auto.get(&en.to_lowercase()) {
            return ConditionName { en: en.to_string(), local: Some(t.to_string()), origin: Some(NameOrigin::Automatic), orpha_code: None, ids: Vec::new() };
        }
        plain
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn spanish_table_is_well_formed() {
        let mut seen = std::collections::HashSet::new();
        for l in super::table("es").lines() {
            let (en, es) = l.split_once('\t').expect("two columns");
            assert!(!en.is_empty() && !es.is_empty() && !es.contains('\t'), "{l}");
            assert!(seen.insert(en.to_lowercase()), "repeated: {en}");
        }
        // A drug response, from the names Extras used to translate on its own.
        let n = super::Namer::new("es", None).name("Warfarin response - Dosage", "");
        assert_eq!(n.local.as_deref(), Some("Respuesta a warfarina - dosis"));
        assert_eq!(n.origin, Some(super::NameOrigin::Automatic));
    }

    /// Every language has the same diseases as the Spanish table, and `zh` reaches `zh-CN`.
    #[test]
    fn every_language_has_the_spanish_keys() {
        let keys = |lang: &str| -> std::collections::BTreeSet<String> {
            super::table(lang)
                .lines()
                .map(|l| {
                    let (en, tr) = l.split_once('\t').unwrap_or_else(|| panic!("{lang}: {l}"));
                    assert!(!tr.trim().is_empty() && !tr.contains('\t'), "{lang}: {l}");
                    en.to_lowercase()
                })
                .collect()
        };
        let es = keys("es");
        for &lang in dna_core::LANGUAGES.iter().filter(|l| **l != "en") {
            assert_eq!(keys(lang), es, "{lang}");
            assert_eq!(super::table(lang).lines().count(), es.len(), "repeated in {lang}");
        }
        assert_eq!(super::table("zh"), super::table("zh-CN"));
        assert!(super::table("en").is_empty() && super::table("ca").is_empty());
    }
}
