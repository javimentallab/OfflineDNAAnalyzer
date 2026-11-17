//! Disease names that ClinVar gives only in English and that neither Orphanet nor the
//! Health table translate (mostly drug responses). One table per language, translated once
//! for the program and marked as automatic translation, like the Health table.

use dna_health::names::{ConditionName, NameOrigin};
use std::collections::HashMap;

fn table(lang: &str) -> &'static str {
    match lang {
        "es" => include_str!("../data/conditions/es.tsv"),
        _ => "",
    }
}

pub struct Extra {
    map: HashMap<String, &'static str>,
}

impl Extra {
    pub fn new(lang: &str) -> Extra {
        let map = table(lang).lines().filter_map(|l| l.split_once('\t')).map(|(en, tr)| (en.to_lowercase(), tr)).collect();
        Extra { map }
    }

    /// Fill the names still in English, and drop empty placeholders (ClinVar has a ".").
    pub fn complete(&self, names: &mut Vec<ConditionName>) {
        names.retain(|n| n.en.trim().len() > 1);
        for n in names.iter_mut() {
            if n.local.is_none() {
                if let Some(t) = self.map.get(&n.en.to_lowercase()) {
                    n.local = Some(t.to_string());
                    n.origin = Some(NameOrigin::Automatic);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn spanish_table_is_well_formed() {
        let t = super::table("es");
        for l in t.lines() {
            let (en, es) = l.split_once('\t').expect("two columns");
            assert!(!en.is_empty() && !es.is_empty() && !es.contains('\t'), "{l}");
        }
        let mut v = vec![dna_health::names::ConditionName { en: "Warfarin response - Dosage".into(), local: None, origin: None, orpha_code: None }];
        super::Extra::new("es").complete(&mut v);
        assert_eq!(v[0].local.as_deref(), Some("Respuesta a warfarina - dosis"));
    }
}
