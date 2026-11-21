//! The positions an alignment file is genotyped at: the ones the analyses of the program
//! look at (each section says which), with the alleles and the dbSNP number when the
//! database that asks for them knows them.

use dna_core::Chrom;
use std::collections::BTreeMap;

/// Bit of a base in an allele mask: A 1, C 2, G 4, T 8.
pub fn base_bit(b: u8) -> u8 {
    match b {
        b'A' | b'a' => 1,
        b'C' | b'c' => 2,
        b'G' | b'g' => 4,
        b'T' | b't' => 8,
        _ => 0,
    }
}

/// One position. `reference` is `0` when unknown; `alleles` has a bit for every allele the
/// databases know at the position (reference included), `0` when they say nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub pos: u32,
    pub reference: u8,
    pub alleles: u8,
    /// dbSNP number, `0` when unknown.
    pub rsid: u32,
}

/// Positions per chromosome, sorted, without repeats (see `finish`).
#[derive(Clone, Debug, Default)]
pub struct SiteSet {
    by_chrom: BTreeMap<Chrom, Vec<Site>>,
}

impl SiteSet {
    /// Adds a position; `reference` and `alt` are single bases or `None`.
    pub fn add(&mut self, chrom: Chrom, pos: u32, reference: Option<u8>, alt: Option<u8>, rsid: Option<u32>) {
        if pos == 0 {
            return;
        }
        let r = reference.filter(|&b| base_bit(b) != 0).map(|b| b.to_ascii_uppercase()).unwrap_or(0);
        let alleles = base_bit(r) | alt.map(base_bit).unwrap_or(0);
        self.by_chrom.entry(chrom).or_default().push(Site { pos, reference: r, alleles, rsid: rsid.unwrap_or(0) });
    }

    /// Positions only (chromosome 1-22 = autosomes, 23 X, 24 Y, 25 MT).
    pub fn extend_positions(&mut self, it: impl IntoIterator<Item = (u8, u32)>) {
        for (c, p) in it {
            if let Some(chrom) = chrom_from_index(c) {
                self.add(chrom, p, None, None, None);
            }
        }
    }

    /// Sorts and merges repeated positions: the alleles are joined; the reference and the
    /// dbSNP number are kept from whichever entry knows them.
    pub fn finish(&mut self) {
        for v in self.by_chrom.values_mut() {
            v.sort_unstable_by_key(|s| s.pos);
            let mut out: Vec<Site> = Vec::with_capacity(v.len());
            for s in v.drain(..) {
                match out.last_mut() {
                    Some(l) if l.pos == s.pos => {
                        l.alleles |= s.alleles;
                        if l.reference == 0 {
                            l.reference = s.reference;
                        }
                        if l.rsid == 0 {
                            l.rsid = s.rsid;
                        }
                    }
                    _ => out.push(s),
                }
            }
            *v = out;
        }
        self.by_chrom.retain(|_, v| !v.is_empty());
    }

    /// Forgets the positions of one chromosome.
    pub fn remove(&mut self, chrom: Chrom) {
        self.by_chrom.remove(&chrom);
    }

    pub fn on(&self, chrom: Chrom) -> &[Site] {
        self.by_chrom.get(&chrom).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn chromosomes(&self) -> impl Iterator<Item = Chrom> + '_ {
        self.by_chrom.keys().copied()
    }

    pub fn len(&self) -> usize {
        self.by_chrom.values().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The same positions moved to another build (`map` gives the new chromosome and
    /// position, or `None` when it has none); call `finish` afterwards.
    pub fn mapped(&self, map: impl Fn(Chrom, u32) -> Option<(Chrom, u32)>) -> SiteSet {
        let mut out = SiteSet::default();
        for (&c, v) in &self.by_chrom {
            for s in v {
                if let Some((c2, p2)) = map(c, s.pos) {
                    out.by_chrom.entry(c2).or_default().push(Site { pos: p2, ..*s });
                }
            }
        }
        out.finish();
        out
    }

    /// Joins another set (call `finish` afterwards).
    pub fn merge(&mut self, other: SiteSet) {
        for (c, v) in other.by_chrom {
            self.by_chrom.entry(c).or_default().extend(v);
        }
    }

    /// Every position of a chromosome from 1 to `len` (the mitochondria).
    pub fn add_all(&mut self, chrom: Chrom, len: u32, reference: impl Fn(u32) -> Option<u8>) {
        let v = self.by_chrom.entry(chrom).or_default();
        v.reserve(len as usize);
        for p in 1..=len {
            let r = reference(p).filter(|&b| base_bit(b) != 0).unwrap_or(0);
            v.push(Site { pos: p, reference: r, alleles: base_bit(r), rsid: 0 });
        }
    }
}

pub fn chrom_from_index(c: u8) -> Option<Chrom> {
    match c {
        1..=22 => Chrom::autosome(c),
        23 => Some(Chrom::X),
        24 => Some(Chrom::Y),
        25 => Some(Chrom::MT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_repeated_positions() {
        let mut s = SiteSet::default();
        let c1 = Chrom::autosome(1).unwrap();
        s.add(c1, 100, None, None, None);
        s.add(c1, 50, Some(b'A'), Some(b'G'), Some(7));
        s.add(c1, 100, Some(b'C'), Some(b'T'), Some(9));
        s.add(c1, 100, Some(b'C'), Some(b'A'), None);
        s.finish();
        let v = s.on(c1);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], Site { pos: 50, reference: b'A', alleles: 1 | 4, rsid: 7 });
        assert_eq!(v[1], Site { pos: 100, reference: b'C', alleles: 2 | 8 | 1, rsid: 9 });
    }
}
