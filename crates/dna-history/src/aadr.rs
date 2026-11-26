//! [`AncientGenomes`] over the AADR as the "Ancient populations" section installs it
//! (`dna_db::aadr`): the same base `aadr` serves both sections.
//!
//! Kept: the people of the AADR whose quality assessment passes (`Pass`, also
//! `PROVISIONAL_PASS`; never `Questionable` or `CRITICAL`), once each (the record with most
//! positions of every person), but not the Neanderthals and Denisovans ([`archaic`]).
//! Present-day people stay in the list; [`crate::ancient`] leaves out everyone dated 1950 or
//! later.

use crate::ancient::{AncientGenomes, AncientSample, SiteCalls};
use dna_db::aadr::{Aadr, AadrError};
use std::collections::HashMap;

pub const AADR: &str = "aadr";

pub struct AadrGenomes {
    db: Aadr,
    /// Record (`idx`) of each kept person, in the order of `samples`.
    rows: Vec<u32>,
    samples: Vec<AncientSample>,
}

/// The AADR quality assessment lets the person in.
pub fn passes(assessment: &str) -> bool {
    let a = assessment.to_ascii_uppercase();
    a.contains("PASS") && !a.contains("CRITICAL") && !a.contains("QUESTIONABLE")
}

/// Neanderthals and Denisovans are in the AADR too, but this section follows alleles in
/// modern humans: groups named Neanderthal, and everyone older than 50,000 years (the oldest
/// modern human genomes are about 45,000 years old; the Denisovans of the AADR are older).
pub fn archaic(group: &str, date_bp: Option<u32>) -> bool {
    group.to_ascii_lowercase().contains("neanderthal") || date_bp.is_some_and(|d| d > 50_000)
}

fn base(code: u8) -> char {
    match code {
        0 => 'A',
        1 => 'C',
        2 => 'G',
        3 => 'T',
        _ => '?',
    }
}

impl AadrGenomes {
    /// The installed AADR, or None if it is not installed (or installed with an older importer).
    pub fn open(store: &dna_db::Store) -> Result<Option<AadrGenomes>, AadrError> {
        Ok(Aadr::open(store, AADR)?.map(Self::new))
    }

    pub fn new(db: Aadr) -> AadrGenomes {
        // One record per person: the one with most positions among those that pass.
        let mut best: HashMap<&str, usize> = HashMap::new();
        for (i, s) in db.samples.iter().enumerate() {
            if !passes(&s.assessment) || archaic(&s.group_id, s.date_bp) {
                continue;
            }
            let e = best.entry(s.individual_id.as_str()).or_insert(i);
            if db.samples[*e].snps < s.snps {
                *e = i;
            }
        }
        let mut keep: Vec<usize> = best.into_values().collect();
        keep.sort_unstable();
        let samples = keep
            .iter()
            .map(|&i| {
                let s = &db.samples[i];
                AncientSample { id: s.genetic_id.clone(), date_bp: s.date_bp.map(f64::from).unwrap_or(0.0), lat: s.lat, lon: s.lon, country: s.country.clone(), group: s.group_id.clone(), snps: s.snps, diploid: s.diploid }
            })
            .collect();
        let rows = keep.iter().map(|&i| db.samples[i].idx).collect();
        AadrGenomes { db, rows, samples }
    }
}

impl AncientGenomes for AadrGenomes {
    fn samples(&self) -> &[AncientSample] {
        &self.samples
    }

    fn calls(&self, sites: &[(u8, u32)]) -> Result<Vec<Option<SiteCalls>>, String> {
        // Autosomes only, as the interface says.
        let found: Vec<Option<usize>> = sites.iter().map(|&(c, p)| if (1..=22).contains(&c) { self.db.find(c, p) } else { None }).collect();
        let cols: Vec<usize> = found.iter().flatten().copied().collect();
        let values = self.db.columns(&self.rows, &cols, 4).map_err(|e| e.to_string())?;
        let mut k = 0;
        Ok(found
            .iter()
            .map(|f| {
                let j = (*f)?;
                let col = k;
                k += 1;
                let snp = self.db.snps[j];
                Some(SiteCalls { allele1: base(snp.a1), allele2: base(snp.a2), copies: values.iter().map(|row| Some(row[col]).filter(|v| *v < 3)).collect() })
            })
            .collect())
    }
}
