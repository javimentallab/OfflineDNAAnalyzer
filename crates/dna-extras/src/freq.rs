//! Allele frequencies from 1000 Genomes (all populations), at GRCh37 positions.

use dna_db::Store;
use std::collections::HashMap;

pub struct Freqs {
    /// (chrom, pos) -> (ref, alt, frequency of alt).
    map: HashMap<(u8, u32), (u8, u8, f32)>,
}

impl Freqs {
    /// One pass over the 1000 Genomes table; `wanted` must be sorted. None when it is not
    /// installed.
    pub fn load(store: &Store, wanted: &[(u8, u32)]) -> Option<Freqs> {
        let t = store.table("thousand_genomes").ok().flatten()?;
        let mut map = HashMap::new();
        for r in t.lookup(wanted).ok()? {
            let af = r.values.first().copied().unwrap_or(f32::NAN);
            if !af.is_finite() {
                continue;
            }
            // Several alternatives at one position: keep the most common one.
            let e = map.entry((r.chrom, r.pos)).or_insert((r.reference, r.alt, af));
            if af > e.2 {
                *e = (r.reference, r.alt, af);
            }
        }
        Some(Freqs { map })
    }

    /// Frequency of this allele (base code) at the position, on either strand when that
    /// cannot be confused (A/T and C/G pairs only on the same strand).
    pub fn allele(&self, chrom: u8, pos: u32, allele: u8) -> Option<f32> {
        let &(r, a, af) = self.map.get(&(chrom, pos))?;
        if allele == a {
            return Some(af);
        }
        if allele == r {
            return Some(1.0 - af);
        }
        if 3 - r != a {
            let c = 3 - allele;
            if c == a {
                return Some(af);
            }
            if c == r {
                return Some(1.0 - af);
            }
        }
        None
    }

    /// Frequency of the less common allele (absent = rare or not in 1000 Genomes).
    pub fn maf(&self, chrom: u8, pos: u32) -> Option<f32> {
        self.map.get(&(chrom, pos)).map(|x| x.2.min(1.0 - x.2))
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    #[cfg(test)]
    pub fn from_map(map: HashMap<(u8, u32), (u8, u8, f32)>) -> Freqs {
        Freqs { map }
    }
}
