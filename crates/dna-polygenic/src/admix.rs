//! Ancestry proportions: how much of the file resembles each of the five continental groups
//! of 1000 Genomes, as a mixture (supervised admixture, the model of ADMIXTURE with the
//! reference frequencies fixed; Alexander, Novembre & Lange, Genome Res 2009).
//!
//! The five components and the reference people behind each one:
//! - Europe, East Asia and South Asia: every person of those 1000 Genomes groups.
//! - Africa: the five populations sampled in Africa (YRI, LWK, GWD, MSL, ESN). The African
//!   Americans (ASW) and Afro-Caribbeans (ACB) are left out: a fifth of their genome, on
//!   average, is European (Martin et al., AJHG 2017), and as a reference they would make an
//!   African American look more African than they are.
//! - America: Native American ancestry. 1000 Genomes has no unmixed Native American group:
//!   its four Latin American populations (MXL, PUR, CLM, PEL) are mixtures of Native American,
//!   European and African ancestry. The Native American frequencies are deduced from them
//!   (semi-supervised admixture: the other four components fixed, the fifth one and the
//!   proportions of each of those 347 people estimated together by EM).
//!
//! Only positions read in the file (never deduced ones) count, at most one every
//! `SPACING` bases so that neighbours inherited together (linkage) are not counted twice,
//! with a common allele (`MIN_MAF`) and not A/T or C/G (the strand could be misread).
//! The uncertainty comes from a jackknife by chromosome: the proportions are worked out 22
//! more times, each time without one chromosome (weighted delete-one-block jackknife, Busing
//! et al. 1999). This accounts for linkage, which a likelihood summed site by site does not
//! (the old comparison of summed log-likelihoods made a 50/50 file look certain of one side).
//!
//! "Mixed" when no component reaches 90 %. Checked with every 1000 Genomes person analysed
//! at the positions of a 23andMe chip (example `validate_ancestry`): leave-one-out, only 4 of
//! the 1511 people of Europe, Africa and East Asia fall below 90 % (none below 85 %), while
//! 62 % of the African Americans and Afro-Caribbeans and 89 % of the Latin Americans do (39 %
//! and 84 % with 85 %). South Asians from Pakistan (PJL) and Bangladesh (BEB) often come out
//! mixed too: they carry real West Eurasian and East Asian ancestry respectively, more than
//! the South Asian average.
//!
//! Against the published proportions of the mixed populations (local ancestry with RFMix by
//! the 1000 Genomes admixture working group; Martin et al., AJHG 2017), person by person:
//! correlation 0.97-1.00 for the European shares of ASW, CLM, MXL, PEL and PUR, 0.88-1.00 for
//! the African ones and 0.94-1.00 for the Native American ones (ACB, with little variation:
//! 0.99 African, 0.84 European); mean differences of 1-5 points, except in the
//! most Native American population, PEL, where the European share comes out 7 points lower
//! (13 % against 21 %) and the Native American one 5 higher: the component is deduced from
//! mixed people, with no unmixed Native American reference.

//!
//! The computation itself (EM with SQUAREM, the semi-supervised fit, the jackknife) is the
//! one of `dna_ancestry::admix`, shared with the Ancestry section, which uses more and
//! finer components; this module keeps the five continental groups and their data.

use dna_ancestry::admix as common;
use std::ops::Range;

/// Components, in report order (as `POPS`).
pub const K: usize = 5;
pub const EUR: usize = 0;
pub const AFR: usize = 1;
pub const AMR: usize = 2;
pub const EAS: usize = 3;
pub const SAS: usize = 4;

/// Minimum distance between two positions used.
pub const SPACING: u32 = 50_000;
/// Minimum frequency of the less common allele in the whole panel.
pub const MIN_MAF: f32 = 0.05;
/// Below this share for every component, the file is a mixture.
pub const MIXED_BELOW: f64 = 0.90;

/// 1000 Genomes populations that are not a reference for any component (mixed Africans).
pub const LEFT_OUT: [&str; 2] = ["ASW", "ACB"];

/// Reference group of a 1000 Genomes person: the component, or None for the people left out.
pub fn group(pop: &str, super_pop: &str) -> Option<usize> {
    if LEFT_OUT.contains(&pop) {
        return None;
    }
    match super_pop {
        "EUR" => Some(EUR),
        "AFR" => Some(AFR),
        "AMR" => Some(AMR),
        "EAS" => Some(EAS),
        "SAS" => Some(SAS),
        _ => None,
    }
}

/// The positions used, with what each group has there.
#[derive(Default, Clone)]
pub struct Sites {
    /// Chromosome of each site (sites are sorted by chromosome).
    pub chrom: Vec<u8>,
    /// Your copies of the alternative allele.
    pub you: Vec<u8>,
    /// Copies of the alternative allele in each reference group.
    pub alt: Vec<[u32; K]>,
    /// Copies of each Latin American reference person (row-major, `n_amr` per site).
    pub amr: Vec<u8>,
}

impl Sites {
    pub fn len(&self) -> usize {
        self.you.len()
    }

    pub fn is_empty(&self) -> bool {
        self.you.is_empty()
    }

    pub fn append(&mut self, mut o: Sites) {
        self.chrom.append(&mut o.chrom);
        self.you.append(&mut o.you);
        self.alt.append(&mut o.alt);
        self.amr.append(&mut o.amr);
    }

    /// Range of sites of every chromosome present.
    pub fn blocks(&self) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut start = 0;
        for i in 1..=self.chrom.len() {
            if i == self.chrom.len() || self.chrom[i] != self.chrom[start] {
                out.push(start..i);
                start = i;
            }
        }
        out
    }
}

/// Frequencies of the five components at every site, and the proportions of the Latin
/// American reference people.
pub struct Reference {
    pub f: Vec<[f64; K]>,
    pub amr_q: Vec<[f64; K]>,
    pub iterations: usize,
}

/// Fixed frequencies of the four groups with unmixed reference people (half a copy added
/// on each side: no frequency of exactly 0 or 1).
fn fixed(alt: &[u32; K], sizes: &[u32; K]) -> [f64; K] {
    std::array::from_fn(|k| common::freq(alt[k] as f64, 2.0 * sizes[k] as f64))
}

fn flat(f: &[[f64; K]]) -> Vec<f64> {
    f.iter().flat_map(|x| x.iter().copied()).collect()
}

fn rows(v: &[f64]) -> Vec<[f64; K]> {
    v.as_chunks::<K>().0.iter().map(|c| std::array::from_fn(|k| c[k])).collect()
}

/// Frequencies of the five components: four from their reference people, the Native
/// American one estimated with the Latin American people (`n_amr` of them, copies in
/// `sites.amr`) by semi-supervised admixture (`dna_ancestry::admix::reference`).
pub fn reference(sites: &Sites, sizes: &[u32; K], n_amr: usize, threads: usize) -> Reference {
    let f: Vec<[f64; K]> = sites.alt.iter().map(|a| fixed(a, sizes)).collect();
    if sites.is_empty() || n_amr == 0 {
        return Reference { f, amr_q: vec![], iterations: 0 };
    }
    let r = common::reference(flat(&f), K, AMR, &sites.amr, n_amr, threads);
    Reference { f: rows(&r.f), amr_q: rows(&r.mixed_q), iterations: r.iterations }
}

/// Proportions of one person (copies `g` at each site) with fixed frequencies, on the
/// given ranges of sites; components without reference people (`present` false) stay at 0.
pub fn proportions(f: &[[f64; K]], present: &[bool; K], g: &[u8], ranges: &[Range<usize>]) -> [f64; K] {
    let q = common::proportions(&flat(f), K, present, g, ranges);
    std::array::from_fn(|k| q[k])
}

/// Proportions with their standard error (weighted block jackknife, one block per chromosome).
pub struct Estimate {
    pub q: [f64; K],
    pub se: [f64; K],
}

pub fn estimate(f: &[[f64; K]], present: &[bool; K], g: &[u8], blocks: &[Range<usize>], threads: usize) -> Estimate {
    let e = common::estimate(&flat(f), K, present, g, blocks, threads);
    Estimate { q: std::array::from_fn(|k| e.q[k]), se: std::array::from_fn(|k| e.se[k]) }
}
