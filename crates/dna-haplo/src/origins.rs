//! Where and when the main branches arose or spread: two small tables written for the
//! program from the studies they cite (`data/origins_mt.tsv`, `data/origins_y.tsv`).

use crate::Origin;
use std::collections::HashMap;

const MT: &str = include_str!("../data/origins_mt.tsv");
const Y: &str = include_str!("../data/origins_y.tsv");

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

impl Origins {
    /// The texts in Spanish or, for any other language, in English.
    pub fn load(lang: &str) -> Origins {
        let es = lang.split('-').next() == Some("es");
        Origins { mt: parse(MT, es), y: parse(Y, es) }
    }

    pub fn mt(&self, name: &str) -> Option<Origin> {
        self.mt.get(name).cloned()
    }

    /// YFull names its root with an empty id.
    pub fn y(&self, name: &str) -> Option<Origin> {
        self.y.get(if name.is_empty() { "ROOT" } else { name }).cloned()
    }

    pub fn mt_keys(&self) -> impl Iterator<Item = &String> {
        self.mt.keys()
    }

    pub fn y_keys(&self) -> impl Iterator<Item = &String> {
        self.y.keys()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_are_complete() {
        for lang in ["en", "es"] {
            let o = super::Origins::load(lang);
            assert!(o.mt.len() >= 25, "{}", o.mt.len());
            assert!(o.y.len() >= 50, "{}", o.y.len());
            for v in o.mt.values().chain(o.y.values()) {
                assert!((-90.0..=90.0).contains(&v.lat) && (-180.0..=180.0).contains(&v.lon));
                assert!(!v.place.is_empty() && !v.story.is_empty() && !v.source.is_empty());
            }
            // Every mitochondrial entry has its age written; the Y ones use YFull's.
            assert!(o.mt.values().all(|v| v.when.is_some()));
        }
        assert!(super::Origins::load("es").mt("H1").unwrap().place.starts_with("Refugio"));
        assert!(super::Origins::load("fr").mt("H1").unwrap().place.starts_with("Franco"));
        assert!(super::Origins::load("es").y("").is_some());
    }
}
