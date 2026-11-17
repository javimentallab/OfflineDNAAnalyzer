//! The read single-base genotypes of a file, on GRCh37 when possible (the genetic map and
//! 1000 Genomes are on GRCh37), as compact markers.

use dna_core::{Allele, Build, Genome, Genotype};
use dna_db::Store;

/// One read genotype: chromosome (1-22, 23 X, 24 Y), position and the two alleles as
/// base codes (A 0, C 1, G 2, T 3). Haploid calls repeat the allele and are marked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub chrom: u8,
    pub pos: u32,
    pub a: u8,
    pub b: u8,
    pub haploid: bool,
}

impl Marker {
    pub fn het(&self) -> bool {
        self.a != self.b
    }
}

pub struct Placed {
    pub markers: Vec<Marker>,
    /// Positions are on GRCh37 (the file was there or was moved there).
    pub on_grch37: bool,
}

pub fn code(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(0),
        Allele::C => Some(1),
        Allele::G => Some(2),
        Allele::T => Some(3),
        _ => None,
    }
}

fn marker(chrom: u8, pos: u32, g: &Genotype) -> Option<Marker> {
    match g {
        Genotype::Diploid(x, y) => Some(Marker { chrom, pos, a: code(x)?, b: code(y)?, haploid: false }),
        Genotype::Haploid(x) => {
            let c = code(x)?;
            Some(Marker { chrom, pos, a: c, b: c, haploid: true })
        }
        Genotype::NoCall => None,
    }
}

/// Only what the file read: positions deduced by imputation are left out, because they
/// copy the reference haplotypes and would make stretches look more alike than they are.
pub fn place(g: &Genome, store: &Store) -> Placed {
    let read = |i: usize| g.variants[i].imputed.is_none();
    let lifted = if g.build == Build::GRCh37 { Vec::new() } else { dna_health::extra::sites_on(g, store, Build::GRCh37) };
    let (mut markers, on_grch37): (Vec<Marker>, bool) = if g.build == Build::GRCh37 || lifted.is_empty() {
        let m = g
            .variants
            .iter()
            .enumerate()
            .filter(|(i, v)| read(*i) && v.chrom.index() <= 24)
            .filter_map(|(_, v)| marker(v.chrom.index(), v.pos, &v.genotype))
            .collect();
        (m, g.build == Build::GRCh37)
    } else {
        let m = lifted
            .into_iter()
            .filter(|(c, _, i)| read(*i) && *c <= 24)
            .filter_map(|(c, p, i)| marker(c, p, &g.variants[i].genotype))
            .collect();
        (m, true)
    };
    markers.sort_by_key(|m| (m.chrom, m.pos));
    markers.dedup_by_key(|m| (m.chrom, m.pos));
    Placed { markers, on_grch37 }
}
