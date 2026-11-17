//! Your genotypes at the positions of the AADR (GRCh37; files on other builds are moved with
//! the UCSC chains).

use dna_core::{Allele, Build, Genome, Genotype};
use dna_db::aadr::Aadr;
use dna_db::Store;

/// One autosomal AADR position that your file reads (or that imputation deduced).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    /// Index of the position in the AADR genotype records.
    pub snp: u32,
    /// Copies of AADR allele 1 (0, 1 or 2).
    pub copies: u8,
    pub imputed: bool,
}

#[derive(Debug, Default)]
pub struct Calls {
    /// Sorted by `snp`.
    pub list: Vec<Call>,
    pub lifted: bool,
    /// Autosomal single-base calls of the file placed on GRCh37.
    pub placed: u32,
    /// Placed calls at an AADR position whose alleles do not match it.
    pub mismatched: u32,
    /// AADR positions left out because A/T or C/G cannot tell the strand apart.
    pub ambiguous: u32,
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

/// A/T and C/G positions: the other strand gives the same pair, so a file on the other
/// strand cannot be detected. Left out, as in most ancestry analyses.
pub fn ambiguous(a1: u8, a2: u8) -> bool {
    a1 < 4 && a2 < 4 && a1 + a2 == 3
}

/// Copies of `a1` in a genotype at a position with alleles `a1`/`a2`, trying the other
/// strand when the bases do not fit.
pub fn copies(x: u8, y: u8, a1: u8, a2: u8) -> Option<u8> {
    let fits = |b: u8| b == a1 || b == a2;
    if fits(x) && fits(y) {
        return Some((x == a1) as u8 + (y == a1) as u8);
    }
    let (cx, cy) = (3 - x, 3 - y);
    if fits(cx) && fits(cy) {
        return Some((cx == a1) as u8 + (cy == a1) as u8);
    }
    None
}

impl Calls {
    /// `None` when the file is on another build and its chain is not installed.
    pub fn new(g: &Genome, aadr: &Aadr, store: &Store) -> Option<Calls> {
        let lift = match g.build {
            Build::GRCh37 => None,
            Build::GRCh36 | Build::GRCh38 => {
                let id = if g.build == Build::GRCh36 { "liftover_grch36" } else { "liftover_grch38" };
                let c = store.open(id).ok().flatten()?;
                Some(dna_db::liftover::Liftover::load(&c).ok()?)
            }
            Build::Unknown => return None,
        };
        let mut out = Calls { lifted: lift.is_some(), ..Default::default() };
        for v in &g.variants {
            if !v.chrom.is_autosome() {
                continue;
            }
            let Genotype::Diploid(x, y) = &v.genotype else { continue };
            let (Some(x), Some(y)) = (code(x), code(y)) else { continue };
            let (chrom, pos) = match &lift {
                None => (v.chrom.index(), v.pos),
                Some(l) => match l.map(v.chrom.index(), v.pos) {
                    Some((c, p)) if (1..=22).contains(&c) => (c, p),
                    _ => continue,
                },
            };
            out.placed += 1;
            let Some(j) = aadr.find(chrom, pos) else { continue };
            let s = aadr.snps[j];
            if ambiguous(s.a1, s.a2) {
                out.ambiguous += 1;
                continue;
            }
            match copies(x, y, s.a1, s.a2) {
                Some(c) => out.list.push(Call { snp: j as u32, copies: c, imputed: v.imputed.is_some() }),
                None => out.mismatched += 1,
            }
        }
        out.list.sort_by_key(|c| c.snp);
        out.list.dedup_by_key(|c| c.snp);
        Some(out)
    }

    pub fn imputed(&self) -> u32 {
        self.list.iter().filter(|c| c.imputed).count() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_and_strand() {
        // A/G position (A = allele 1): AG = 1, GG = 0, TC (other strand of AG) = 1.
        assert_eq!(copies(0, 2, 0, 2), Some(1));
        assert_eq!(copies(2, 2, 0, 2), Some(0));
        assert_eq!(copies(3, 1, 0, 2), Some(1));
        assert_eq!(copies(0, 1, 0, 2), None);
        assert!(ambiguous(0, 3) && ambiguous(2, 1) && !ambiguous(0, 2));
    }
}
