//! A simple genotype caller for one position, from the bases the reads show there.
//!
//! Every base read with quality `q` (error probability `e = 10^(-q/10)`) gives, for each
//! possible genotype `xy`, the probability `½·P(b|x) + ½·P(b|y)`, where `P(b|x)` is `1 - e`
//! when the base is `x` and `e/3` otherwise (Li 2011, Bioinformatics 27:2987, without the
//! refinements). The genotypes compared are the ones the databases allow at the position
//! (the reference and the known alternative alleles), or the ten possible ones when they
//! say nothing; all start equally likely. The most likely one is the call only when it has
//! at least `min_posterior` of the probability and enough reads cover the position;
//! otherwise the position is left unread, which is honest: low depth reads as "not read",
//! never as "reference".

use dna_core::{Allele, Genotype};

/// The ten diploid genotypes, as base codes (0 A, 1 C, 2 G, 3 T).
pub const GENOTYPES: [(u8, u8); 10] = [(0, 0), (0, 1), (0, 2), (0, 3), (1, 1), (1, 2), (1, 3), (2, 2), (2, 3), (3, 3)];
const HOM: [usize; 4] = [0, 4, 7, 9];

#[derive(Clone, Copy, Debug)]
pub struct CallOptions {
    /// Reads below this mapping quality are left out.
    pub min_mapq: u8,
    /// Bases below this quality are left out.
    pub min_base_quality: u8,
    /// Bases needed at a position to call it.
    pub min_depth: u16,
    /// Probability the called genotype needs among the ones compared.
    pub min_posterior: f64,
    /// Mitochondria: share of the minority base from which the position is a mixture
    /// (heteroplasmy) and not a single base.
    pub mt_mixture: f64,
}

impl Default for CallOptions {
    fn default() -> Self {
        CallOptions { min_mapq: 20, min_base_quality: 20, min_depth: 8, min_posterior: 0.99, mt_mixture: 0.2 }
    }
}

/// What the reads say at one position: log-likelihood of each genotype and base counts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Evidence {
    pub ll: [f32; 10],
    pub counts: [u16; 4],
}

/// Log-probabilities of a base given a genotype, by quality: same base in a homozygote,
/// one of the two in a heterozygote, a base not in the genotype.
struct Table {
    hom_same: [f32; 64],
    het_one: [f32; 64],
    other: [f32; 64],
}

fn table() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t = Table { hom_same: [0.0; 64], het_one: [0.0; 64], other: [0.0; 64] };
        for q in 0..64 {
            // Qualities above 40 are not trusted further: mapping and library errors.
            let e = 10f64.powf(-(q.clamp(1, 40) as f64) / 10.0);
            t.hom_same[q] = (1.0 - e).ln() as f32;
            t.het_one[q] = (0.5 * (1.0 - e) + 0.5 * e / 3.0).ln() as f32;
            t.other[q] = (e / 3.0).ln() as f32;
        }
        t
    })
}

impl Evidence {
    pub fn depth(&self) -> u32 {
        self.counts.iter().map(|&c| c as u32).sum()
    }

    /// One base (code 0-3) with its quality.
    pub fn add(&mut self, base: u8, qual: u8) {
        let t = table();
        let q = (qual as usize).min(63);
        for (k, &(x, y)) in GENOTYPES.iter().enumerate() {
            self.ll[k] += if x == y {
                if base == x { t.hom_same[q] } else { t.other[q] }
            } else if base == x || base == y {
                t.het_one[q]
            } else {
                t.other[q]
            };
        }
        self.counts[base as usize] = self.counts[base as usize].saturating_add(1);
    }

    /// Diploid call among the genotypes made of the alleles in `mask` (bit per base; with
    /// fewer than two bits, the ten genotypes).
    pub fn call_diploid(&self, mask: u8, o: &CallOptions) -> Genotype {
        if self.depth() < o.min_depth as u32 {
            return Genotype::NoCall;
        }
        let all = |_: usize| true;
        let allowed = |k: usize| {
            let (x, y) = GENOTYPES[k];
            mask & (1 << x) != 0 && mask & (1 << y) != 0
        };
        let restricted = mask.count_ones() >= 2;
        let pick = if restricted {
            // An allele the databases do not know there, seen clearly: compare all ten.
            let (k_all, ll_all) = best(&self.ll, &all);
            let (_, ll_r) = best(&self.ll, &allowed);
            if !allowed(k_all) && ll_all - ll_r > 1000f32.ln() { posterior(&self.ll, &all) } else { posterior(&self.ll, &allowed) }
        } else {
            posterior(&self.ll, &all)
        };
        match pick {
            Some((k, p)) if p >= o.min_posterior && self.balanced(GENOTYPES[k]) => {
                let (x, y) = GENOTYPES[k];
                Genotype::Diploid(allele(x), allele(y))
            }
            _ => Genotype::NoCall,
        }
    }

    /// The base model alone trusts single reads too much (errors of mapping and of the
    /// library are not in the qualities): a heterozygote needs each base in at least two
    /// reads and 15 % of them; a homozygote, at most one read in ten of another base (one
    /// read always allowed). Otherwise the position is left unread.
    fn balanced(&self, (x, y): (u8, u8)) -> bool {
        let d = self.depth();
        let (cx, cy) = (self.counts[x as usize] as u32, self.counts[y as usize] as u32);
        if x != y {
            cx >= 2 && cy >= 2 && cx.min(cy) as f64 >= 0.15 * (cx + cy) as f64
        } else {
            d - cx <= (d / 10).max(1)
        }
    }

    /// Haploid call (X and Y of a man): only the four single bases are compared, and a
    /// position that looks clearly heterozygous is left unread (a duplicated region or a
    /// read from elsewhere).
    pub fn call_haploid(&self, o: &CallOptions) -> Genotype {
        if self.depth() < o.min_depth as u32 {
            return Genotype::NoCall;
        }
        let homs = |k: usize| HOM.contains(&k);
        let (_, ll_hom) = best(&self.ll, &homs);
        let (k_any, ll_any) = best(&self.ll, &|_| true);
        if !homs(k_any) && ll_any - ll_hom > 1000f32.ln() {
            return Genotype::NoCall;
        }
        match posterior(&self.ll, &homs) {
            Some((k, p)) if p >= o.min_posterior && self.balanced(GENOTYPES[k]) => Genotype::Haploid(allele(GENOTYPES[k].0)),
            _ => Genotype::NoCall,
        }
    }

    /// Mitochondria: one base, or two when the second reaches `mt_mixture` of the reads
    /// (heteroplasmy, shown as a mixture and not used to classify). A second base under
    /// `mt_mixture` (a low heteroplasmy, 10-20 % of the reads) leaves the main one, as the
    /// haplogroup tools read it: the haploid call of the X and Y would leave it unread.
    pub fn call_mt(&self, o: &CallOptions) -> Genotype {
        let d = self.depth();
        if d < o.min_depth as u32 {
            return Genotype::NoCall;
        }
        let mut order = [0u8, 1, 2, 3];
        order.sort_by_key(|&b| std::cmp::Reverse(self.counts[b as usize]));
        let (a, b) = (order[0], order[1]);
        let minor = self.counts[b as usize] as f64 / d as f64;
        if minor >= o.mt_mixture && self.counts[b as usize] >= 3 {
            let (x, y) = if a < b { (a, b) } else { (b, a) };
            return Genotype::Diploid(allele(x), allele(y));
        }
        match self.call_haploid(o) {
            Genotype::NoCall if minor < o.mt_mixture && self.counts[a as usize] as f64 >= (1.0 - o.mt_mixture) * d as f64 => Genotype::Haploid(allele(a)),
            g => g,
        }
    }
}

fn allele(code: u8) -> Allele {
    match code {
        0 => Allele::A,
        1 => Allele::C,
        2 => Allele::G,
        _ => Allele::T,
    }
}

fn best(ll: &[f32; 10], ok: &dyn Fn(usize) -> bool) -> (usize, f32) {
    let mut out = (usize::MAX, f32::NEG_INFINITY);
    for (k, &v) in ll.iter().enumerate() {
        if ok(k) && v > out.1 {
            out = (k, v);
        }
    }
    out
}

/// Best genotype and its probability among the allowed ones (equal priors).
fn posterior(ll: &[f32; 10], ok: &dyn Fn(usize) -> bool) -> Option<(usize, f64)> {
    let (k, top) = best(ll, ok);
    if k == usize::MAX {
        return None;
    }
    let sum: f64 = ll.iter().enumerate().filter(|(i, _)| ok(*i)).map(|(_, &v)| ((v - top) as f64).exp()).sum();
    Some((k, 1.0 / sum))
}

/// Base code of a letter, `None` for anything else.
pub fn base_code(b: u8) -> Option<u8> {
    match b {
        b'A' | b'a' => Some(0),
        b'C' | b'c' => Some(1),
        b'G' | b'g' => Some(2),
        b'T' | b't' => Some(3),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(bases: &[(u8, u8)]) -> Evidence {
        let mut e = Evidence::default();
        for &(b, q) in bases {
            e.add(base_code(b).unwrap(), q);
        }
        e
    }

    #[test]
    fn homozygous_and_heterozygous() {
        let o = CallOptions::default();
        let hom = ev(&[(b'A', 30); 12]);
        assert_eq!(hom.call_diploid(1 | 4, &o), Genotype::Diploid(Allele::A, Allele::A));
        let mut het = vec![(b'A', 30); 6];
        het.extend([(b'G', 30); 5]);
        // One read of another base among few: not a heterozygote, not read.
        let mut one = vec![(b'A', 30); 8];
        one.push((b'G', 30));
        assert_eq!(ev(&one).call_diploid(1 | 4, &o), Genotype::NoCall);
        assert_eq!(ev(&het).call_diploid(1 | 4, &o), Genotype::Diploid(Allele::A, Allele::G));
        // Without known alleles, the same.
        assert_eq!(ev(&het).call_diploid(0, &o), Genotype::Diploid(Allele::A, Allele::G));
    }

    #[test]
    fn low_depth_is_not_read() {
        let o = CallOptions::default();
        assert_eq!(ev(&[(b'A', 30); 7]).call_diploid(1 | 4, &o), Genotype::NoCall);
        assert_eq!(ev(&[(b'A', 30); 8]).call_diploid(1 | 4, &o), Genotype::Diploid(Allele::A, Allele::A));
    }

    #[test]
    fn one_odd_base_does_not_make_a_heterozygote() {
        let o = CallOptions::default();
        let mut b = vec![(b'C', 35); 20];
        b.push((b'T', 20));
        assert_eq!(ev(&b).call_diploid(2 | 8, &o), Genotype::Diploid(Allele::C, Allele::C));
    }

    #[test]
    fn haploid_and_mitochondria() {
        let o = CallOptions::default();
        assert_eq!(ev(&[(b'T', 30); 8]).call_haploid(&o), Genotype::Haploid(Allele::T));
        let mut het = vec![(b'A', 30); 8];
        het.extend([(b'G', 30); 8]);
        assert_eq!(ev(&het).call_haploid(&o), Genotype::NoCall);
        assert_eq!(ev(&het).call_mt(&o), Genotype::Diploid(Allele::A, Allele::G));
        let mut mostly = vec![(b'A', 30); 95];
        mostly.extend([(b'G', 30); 5]);
        assert_eq!(ev(&mostly).call_mt(&o), Genotype::Haploid(Allele::A));
        // A low heteroplasmy (15 %): the main base, not unread.
        let mut low = vec![(b'A', 30); 85];
        low.extend([(b'G', 30); 15]);
        assert_eq!(ev(&low).call_mt(&o), Genotype::Haploid(Allele::A));
    }
}
