//! The file's genotypes placed on GRCh37 (every archaic source is on GRCh37).

use dna_core::{Allele, Build, Genome};
use dna_db::Store;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Call {
    pub a: u8,
    pub b: u8,
    pub imputed: bool,
}

#[derive(Default)]
pub struct Calls {
    map: HashMap<(u8, u32), Call>,
    /// Placed with a liftOver chain (the file is on another build).
    pub lifted: bool,
    /// Autosomal single-base calls placed.
    pub placed: usize,
}

fn code(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(0),
        Allele::C => Some(1),
        Allele::G => Some(2),
        Allele::T => Some(3),
        _ => None,
    }
}

impl Calls {
    pub fn get(&self, chrom: u8, pos: u32) -> Option<Call> {
        self.map.get(&(chrom, pos)).copied()
    }

    /// Autosomal diploid single-base calls of the file, moved to GRCh37 when needed.
    /// `None` when the file is on another build and its chain is not installed.
    pub fn new(g: &Genome, store: &Store) -> Option<Calls> {
        let lift = match g.build {
            Build::GRCh37 => None,
            Build::GRCh36 | Build::GRCh38 => {
                let id = if g.build == Build::GRCh36 { "liftover_grch36" } else { "liftover_grch38" };
                let c = store.open(id).ok().flatten()?;
                Some(dna_db::liftover::Liftover::load(&c).ok()?)
            }
            Build::Unknown => return None,
        };
        let mut calls = Calls { lifted: lift.is_some(), ..Default::default() };
        for v in &g.variants {
            if !v.chrom.is_autosome() {
                continue;
            }
            let dna_core::Genotype::Diploid(x, y) = &v.genotype else { continue };
            let (Some(a), Some(b)) = (code(x), code(y)) else { continue };
            let (chrom, pos) = match &lift {
                None => (v.chrom.index(), v.pos),
                Some(l) => match l.map(v.chrom.index(), v.pos) {
                    Some((c, p)) if (1..=22).contains(&c) => (c, p),
                    _ => continue,
                },
            };
            calls.map.insert((chrom, pos), Call { a, b, imputed: v.imputed.is_some() });
        }
        calls.placed = calls.map.len();
        Some(calls)
    }

    #[cfg(test)]
    pub fn from_list(list: &[(u8, u32, u8, u8, bool)]) -> Calls {
        let mut c = Calls::default();
        for &(chrom, pos, a, b, imputed) in list {
            c.map.insert((chrom, pos), Call { a, b, imputed });
        }
        c.placed = c.map.len();
        c
    }
}

fn complement(c: u8) -> u8 {
    3 - c
}

/// Copies of `alt` in a genotype read at a site with alleles `r`/`alt`, or None if it does
/// not fit. The other strand is tried only when it cannot be confused (A/T and C/G pairs).
pub fn dosage(a: u8, b: u8, r: u8, alt: u8) -> Option<u8> {
    let fits = |x: u8| x == r || x == alt;
    if fits(a) && fits(b) {
        return Some((a == alt) as u8 + (b == alt) as u8);
    }
    if complement(r) != alt {
        let (ca, cb) = (complement(a), complement(b));
        if fits(ca) && fits(cb) {
            return Some((ca == alt) as u8 + (cb == alt) as u8);
        }
    }
    None
}

/// Genotype text (`AG`) from codes.
pub fn genotype_text(a: u8, b: u8) -> String {
    format!("{}{}", dna_db::postable::code_base(a), dna_db::postable::code_base(b))
}

#[cfg(test)]
mod tests {
    #[test]
    fn dosage_and_strand() {
        use super::dosage;
        // A>G site: AG = 1, GG = 2, TC (other strand of AG) = 1.
        assert_eq!(dosage(0, 2, 0, 2), Some(1));
        assert_eq!(dosage(2, 2, 0, 2), Some(2));
        assert_eq!(dosage(3, 1, 0, 2), Some(1));
        // A>T site: the other strand is ambiguous and not used.
        assert_eq!(dosage(1, 1, 0, 3), None);
    }
}
