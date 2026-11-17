//! PROVISIONAL: [`AncientGenomes`] over the provisional AADR importer of this branch
//! (`dna_db::aadr`). When the branches are joined, implement the trait for the reader of the
//! "Ancient populations" section instead and delete this file.

use crate::ancient::{AncientGenomes, AncientSample, SiteCalls};

pub struct ProvisionalAadr {
    db: dna_db::aadr::Aadr,
    /// Rows of the genotype file kept (passed the AADR assessment), in sample order.
    rows: Vec<usize>,
    samples: Vec<AncientSample>,
}

impl ProvisionalAadr {
    pub fn open(store: &dna_db::Store) -> Option<ProvisionalAadr> {
        Some(Self::new(dna_db::aadr::Aadr::open(store)?))
    }

    pub fn new(db: dna_db::aadr::Aadr) -> ProvisionalAadr {
        let mut rows = Vec::new();
        let mut samples = Vec::new();
        for s in db.samples.iter().filter(|s| s.pass) {
            rows.push(s.idx as usize);
            samples.push(AncientSample { id: s.id.clone(), date_bp: s.date_bp.unwrap_or(0.0), lat: s.lat, lon: s.lon, country: s.country.clone(), group: s.group.clone() });
        }
        ProvisionalAadr { db, rows, samples }
    }
}

impl AncientGenomes for ProvisionalAadr {
    fn samples(&self) -> &[AncientSample] {
        &self.samples
    }

    fn calls(&self, sites: &[(u8, u32)]) -> Vec<Option<SiteCalls>> {
        let Ok(all) = self.db.calls(sites) else { return vec![None; sites.len()] };
        all.into_iter()
            .map(|c| {
                c.map(|c| SiteCalls { allele1: c.a1, allele2: c.a2, copies: self.rows.iter().map(|&r| c.copies.get(r).copied().flatten()).collect() })
            })
            .collect()
    }
}
