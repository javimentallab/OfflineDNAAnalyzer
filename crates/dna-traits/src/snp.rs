//! One SNP of the embedded tables and how it is read from a file: by rsid first, then by
//! position on the file's build. Every allele below is on the plus strand of GRCh37, as
//! in 1000 Genomes; each was checked on 17-nov-2026 against the 1000 Genomes phase 3
//! sites (reference, alternative and European frequency) and dbSNP.

use dna_core::{Allele, Build, Chrom, Genome, Genotype};
use serde::Serialize;

#[derive(Clone, Copy, Debug)]
pub struct Snp {
    pub rsid: u32,
    pub gene: &'static str,
    pub chrom: u8,
    pub pos37: u32,
    pub pos38: u32,
    /// GRCh37 reference and alternative alleles.
    pub reference: char,
    pub alt: char,
    /// Frequency of `alt` in the Europeans of 1000 Genomes (to fill a missing genotype
    /// with its expected value in the models).
    pub eur_alt: f32,
}

impl Snp {
    /// Frequency in Europeans of `allele` (one of the two of the SNP).
    pub fn eur_freq(&self, allele: char) -> f32 {
        if allele == self.alt {
            self.eur_alt
        } else {
            1.0 - self.eur_alt
        }
    }
}

/// What was read for a SNP.
#[derive(Clone, Debug, Serialize)]
pub struct Called {
    /// Plus-strand alleles, as letters (`AG`, or one letter on a male X).
    pub genotype: String,
    /// Deduced by imputation instead of read.
    pub imputed: bool,
    /// Not in a VCF that lists only differences: taken as the reference.
    pub assumed_reference: bool,
}

impl Called {
    pub fn copies(&self, allele: char) -> u8 {
        self.genotype.chars().filter(|c| *c == allele).count() as u8
    }
}

fn base(a: &Allele) -> Option<char> {
    match a {
        Allele::A => Some('A'),
        Allele::C => Some('C'),
        Allele::G => Some('G'),
        Allele::T => Some('T'),
        _ => None,
    }
}

fn complement(c: char) -> char {
    match c {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        x => x,
    }
}

/// The genotype as plus-strand letters of this SNP, or None when it does not fit.
pub fn fit(gt: &Genotype, s: &Snp) -> Option<String> {
    let bases: Vec<char> = gt.alleles().iter().map(|a| base(a)).collect::<Option<Vec<char>>>()?;
    if bases.is_empty() {
        return None;
    }
    let ok = |c: &char| *c == s.reference || *c == s.alt;
    if bases.iter().all(ok) {
        return Some(bases.into_iter().collect());
    }
    // Other strand, only when the pair is not A/T or C/G.
    if complement(s.reference) != s.alt {
        let flipped: Vec<char> = bases.iter().map(|c| complement(*c)).collect();
        if flipped.iter().all(ok) {
            return Some(flipped.into_iter().collect());
        }
    }
    None
}

/// Read a SNP from the file. A gVCF or a VCF of the differences of a whole genome: a position
/// not listed is taken as the reference when the build is known
/// (`Genome::absent_is_reference`). Not in a VCF made from a chip, which lists the reference
/// positions too, nor in a VCF of differences that may not be a whole genome (an exome).
pub fn read(g: &Genome, s: &Snp) -> Option<Called> {
    let pos = match g.build {
        Build::GRCh37 => Some(s.pos37),
        Build::GRCh38 => Some(s.pos38),
        _ => None,
    };
    let chrom = Chrom::autosome(s.chrom).or(if s.chrom == 23 { Some(Chrom::X) } else { None })?;
    let mut candidates = Vec::new();
    if let Some(v) = g.by_rsid(s.rsid) {
        candidates.push(v);
    }
    if let Some(p) = pos {
        candidates.extend(g.at(chrom, p).iter());
    }
    for v in candidates {
        if !v.genotype.is_called() {
            continue;
        }
        if let Some(genotype) = fit(&v.genotype, s) {
            return Some(Called { genotype, imputed: v.imputed.is_some(), assumed_reference: false });
        }
    }
    if pos.is_some_and(|p| g.absent_is_reference(chrom, p)) {
        let r = s.reference.to_string();
        return Some(Called { genotype: format!("{r}{r}"), imputed: false, assumed_reference: true });
    }
    None
}
