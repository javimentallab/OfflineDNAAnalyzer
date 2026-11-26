//! The file's genotypes placed on GRCh37 (every archaic source is on GRCh37).

pub use dna_core::code::dosage;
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
    /// Positions the file does not list and says are the reference (`add_reference`).
    pub assumed: usize,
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

    /// For a file that lists only its differences (a whole genome in VCF, a gVCF): the
    /// reference genotype at each of `sites` (GRCh37 chromosome, position and reference base)
    /// it does not list and says is the reference (`dna_db::assumed`). Without that, such a
    /// file would be read only where it differs from the reference, at the archaic alleles
    /// mostly, and would seem to carry far more of them. Returns how many were added.
    pub fn add_reference(&mut self, assumed: &dna_db::assumed::AssumedReference, sites: impl Iterator<Item = (u8, u32, u8)>) -> usize {
        let mut added = 0;
        for (chrom, pos, base) in sites {
            if base > 3 || self.map.contains_key(&(chrom, pos)) || !assumed.is_reference(chrom, pos) {
                continue;
            }
            self.map.insert((chrom, pos), Call { a: base, b: base, imputed: false });
            added += 1;
        }
        self.assumed += added;
        added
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

/// Genotype text (`AG`) from codes.
pub fn genotype_text(a: u8, b: u8) -> String {
    format!("{}{}", dna_db::postable::code_base(a), dna_db::postable::code_base(b))
}

#[cfg(test)]
mod tests {
    #[test]
    fn reference_blocks_are_the_reference() {
        let text = "##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS\n\
1\t100\t.\tA\t<NON_REF>\t.\t.\tEND=500\tGT\t0/0\n\
1\t600\t.\tA\tG\t50\tPASS\t.\tGT\t0/1\n";
        let mut g = dna_core::Genome::from_parsed(dna_core::reader::read_text(std::io::Cursor::new(text.as_bytes().to_vec())).unwrap());
        g.build = dna_core::Build::GRCh37;
        let mut c = super::Calls::from_list(&[(1, 600, 0, 2, false)]);
        let a = dna_db::assumed::AssumedReference::grch37(&g).unwrap();
        // Inside the block: the reference; after it, not read; listed: kept as read.
        assert_eq!(c.add_reference(&a, [(1, 200, 0), (1, 700, 0), (1, 600, 0)].into_iter()), 1);
        let r = c.get(1, 200).unwrap();
        assert_eq!((r.a, r.b), (0, 0));
        assert!(c.get(1, 700).is_none());
        assert_eq!(c.get(1, 600).unwrap().b, 2);
    }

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
