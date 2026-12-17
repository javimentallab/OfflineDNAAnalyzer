//! Where and when the main branches arose or spread: two small tables written for the
//! program from the studies they cite (`data/origins_mt.tsv`, `data/origins_y.tsv`, with the
//! English and Spanish texts), and the texts in each other language in `data/origins/<lang>.tsv`
//! (`mt|y`, branch, place, story, age written; English for a row or text a language lacks).

use crate::Origin;
use std::collections::HashMap;

const MT: &str = include_str!("../data/origins_mt.tsv");
const Y: &str = include_str!("../data/origins_y.tsv");

/// Place, story and age written of each branch in a language other than English and Spanish.
fn translation(lang: &str) -> Option<&'static str> {
    Some(match lang.split('-').next().unwrap_or(lang) {
        "pt" => include_str!("../data/origins/pt.tsv"),
        "fr" => include_str!("../data/origins/fr.tsv"),
        "de" => include_str!("../data/origins/de.tsv"),
        "it" => include_str!("../data/origins/it.tsv"),
        "nl" => include_str!("../data/origins/nl.tsv"),
        "pl" => include_str!("../data/origins/pl.tsv"),
        "ru" => include_str!("../data/origins/ru.tsv"),
        "uk" => include_str!("../data/origins/uk.tsv"),
        "ja" => include_str!("../data/origins/ja.tsv"),
        "ko" => include_str!("../data/origins/ko.tsv"),
        "th" => include_str!("../data/origins/th.tsv"),
        "hi" => include_str!("../data/origins/hi.tsv"),
        "nb" => include_str!("../data/origins/nb.tsv"),
        "sv" => include_str!("../data/origins/sv.tsv"),
        "da" => include_str!("../data/origins/da.tsv"),
        "fi" => include_str!("../data/origins/fi.tsv"),
        "cs" => include_str!("../data/origins/cs.tsv"),
        "hu" => include_str!("../data/origins/hu.tsv"),
        "tr" => include_str!("../data/origins/tr.tsv"),
        "vi" => include_str!("../data/origins/vi.tsv"),
        "id" => include_str!("../data/origins/id.tsv"),
        "ar" => include_str!("../data/origins/ar.tsv"),
        "he" => include_str!("../data/origins/he.tsv"),
        "zh" => include_str!("../data/origins/zh-CN.tsv"),
        _ => return None,
    })
}

pub struct Origins {
    mt: HashMap<String, Origin>,
    y: HashMap<String, Origin>,
}

fn parse(text: &str, es: bool) -> HashMap<String, Origin> {
    let mut out = HashMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 10 {
            continue;
        }
        let (Ok(lat), Ok(lon)) = (f[1].parse::<f64>(), f[2].parse::<f64>()) else { continue };
        let pick = |en: &str, sp: &str| if es && !sp.is_empty() { sp.to_string() } else { en.to_string() };
        let when = pick(f[7], f[8]);
        out.insert(
            f[0].to_string(),
            Origin { lat, lon, place: pick(f[3], f[4]), story: pick(f[5], f[6]), when: (!when.is_empty()).then_some(when), source: f[9].to_string() },
        );
    }
    out
}

/// Puts the texts of a translation over the English ones, text by text.
fn translate(mt: &mut HashMap<String, Origin>, y: &mut HashMap<String, Origin>, text: &str) {
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 4 {
            continue;
        }
        let table = match f[0] {
            "mt" => &mut *mt,
            "y" => &mut *y,
            _ => continue,
        };
        let Some(o) = table.get_mut(f[1]) else { continue };
        if !f[2].trim().is_empty() {
            o.place = f[2].to_string();
        }
        if !f[3].trim().is_empty() {
            o.story = f[3].to_string();
        }
        if let Some(when) = f.get(4).filter(|w| !w.trim().is_empty()) {
            o.when = Some(when.to_string());
        }
    }
}

impl Origins {
    /// The texts in the language, or in English where it has none.
    pub fn load(lang: &str) -> Origins {
        let es = lang.split('-').next() == Some("es");
        let (mut mt, mut y) = (parse(MT, es), parse(Y, es));
        if let Some(text) = translation(lang) {
            translate(&mut mt, &mut y, text);
        }
        Origins { mt, y }
    }

    pub fn mt(&self, name: &str) -> Option<Origin> {
        self.mt.get(name).cloned()
    }

    /// YFull names its root with an empty id.
    pub fn y(&self, name: &str) -> Option<Origin> {
        self.y.get(if name.is_empty() { "ROOT" } else { name }).cloned()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    #[test]
    fn tables_are_complete() {
        for &lang in dna_core::LANGUAGES {
            let o = super::Origins::load(lang);
            assert!(o.mt.len() >= 25, "{}", o.mt.len());
            assert!(o.y.len() >= 50, "{}", o.y.len());
            for v in o.mt.values().chain(o.y.values()) {
                assert!((-90.0..=90.0).contains(&v.lat) && (-180.0..=180.0).contains(&v.lon));
                assert!(!v.place.is_empty() && !v.story.is_empty() && !v.source.is_empty());
            }
            // Every mitochondrial entry has its age written; the Y ones use YFull's.
            assert!(o.mt.values().all(|v| v.when.is_some()), "{lang}");
        }
        assert!(super::Origins::load("es").mt("H1").unwrap().place.starts_with("Refugio"));
        assert!(super::Origins::load("en").mt("H1").unwrap().place.starts_with("Franco"));
        assert!(super::Origins::load("fr").mt("H1").unwrap().place.starts_with("Refuge"));
        assert!(super::Origins::load("ca").mt("H1").unwrap().place.starts_with("Franco"));
        assert!(super::Origins::load("es").y("").is_some());
        assert_eq!(super::Origins::load("zh-CN").mt("H1").unwrap().place, super::Origins::load("zh").mt("H1").unwrap().place);
    }

    /// Every translation has one line for each branch of the tables, and nothing else.
    #[test]
    fn translations_have_every_branch() {
        let branches = |text: &str| -> BTreeSet<String> {
            text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| l.split('\t').next()).map(String::from).collect()
        };
        let mut all: BTreeSet<(String, String)> = BTreeSet::new();
        all.extend(branches(super::MT).into_iter().map(|b| ("mt".to_string(), b)));
        all.extend(branches(super::Y).into_iter().map(|b| ("y".to_string(), b)));
        for &lang in dna_core::LANGUAGES.iter().filter(|l| !["en", "es"].contains(l)) {
            let text = super::translation(lang).unwrap_or_else(|| panic!("no table for {lang}"));
            let mut rows = BTreeSet::new();
            for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
                let f: Vec<&str> = line.split('\t').collect();
                assert!(f.len() == 5 && !f[2].trim().is_empty() && !f[3].trim().is_empty(), "{lang}: {line}");
                assert!(rows.insert((f[0].to_string(), f[1].to_string())), "{lang}: repeated {line}");
            }
            assert_eq!(rows, all, "{lang}");
        }
    }
}
