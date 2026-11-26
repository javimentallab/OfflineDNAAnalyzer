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

    /// A grid of common positions like a chip's, for a whole genome in VCF (which lists only
    /// its differences): on each autosome, the first position of 1000 Genomes with a single
    /// alternative and the less common allele at `min_maf` or more in every `bin` bases. The
    /// positions (with the reference base and whether it is the common allele, as
    /// `RefSite`) and their frequencies. None when 1000 Genomes is not installed.
    pub fn grid(store: &Store, bin: u32, min_maf: f32) -> Option<(Vec<crate::place::RefSite>, Freqs)> {
        let mut t = store.table("thousand_genomes").ok().flatten()?;
        let mut sites: Vec<crate::place::RefSite> = Vec::new();
        let mut map = HashMap::new();
        // The record waiting to be kept: a position with a second alternative is dropped.
        let mut pending: Option<(u8, u32, u8, u8, f32)> = None;
        let mut dropped: (u8, u32) = (0, 0);
        let mut last_bin: (u8, u32) = (0, u32::MAX);
        let mut done = false;
        while !done {
            let next = t.next_key().ok().flatten().filter(|k| k.0 <= 22);
            done = next.is_none();
            if let (Some(q), Some((c, p, _, _))) = (pending, next) {
                if (q.0, q.1) == (c, p) {
                    pending = None;
                    dropped = (c, p);
                    continue;
                }
            }
            if let Some(q) = pending.take() {
                last_bin = (q.0, q.1 / bin);
                sites.push(crate::place::RefSite { chrom: q.0, pos: q.1, base: q.2, other_builds: q.4 < 0.5 });
                map.insert((q.0, q.1), (q.2, q.3, q.4));
            }
            let Some((c, p, r, a)) = next else { break };
            if dropped == (c, p) || (c, p / bin) == last_bin || r > 3 || a > 3 {
                continue;
            }
            let af = t.values().first().copied().unwrap_or(f32::NAN);
            if af.is_finite() && af.min(1.0 - af) >= min_maf {
                pending = Some((c, p, r, a, af));
            }
        }
        Some((sites, Freqs { map }))
    }

    #[cfg(test)]
    pub fn from_map(map: HashMap<(u8, u32), (u8, u8, f32)>) -> Freqs {
        Freqs { map }
    }
}
