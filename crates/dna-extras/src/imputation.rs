//! What the optional imputation adds: how many positions it deduced and how sure it is of
//! them, per chromosome. The deduction itself is `dna_impute`; this only counts.

use dna_core::Genome;
use serde::Serialize;

/// Probability of the deduced genotype for each band: Fiable from 99 %, Con dudas from
/// 95 %, Poco fiable below (the imputation keeps nothing under 90 %).
pub const GOOD: f32 = 0.99;
pub const FAIR: f32 = 0.95;

#[derive(Clone, Debug, Default, Serialize)]
pub struct ImputationChrom {
    pub chrom: String,
    pub chrom_index: u8,
    pub read: u64,
    pub good: u64,
    pub fair: u64,
    pub poor: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ImputationReport {
    /// The analysis was made with imputation.
    pub done: bool,
    pub read: u64,
    pub deduced: u64,
    pub good: u64,
    pub fair: u64,
    pub poor: u64,
    pub chroms: Vec<ImputationChrom>,
}

pub fn summarise(g: &Genome) -> ImputationReport {
    let mut chroms: Vec<ImputationChrom> = Vec::new();
    for v in &g.variants {
        // The deduced reference genotypes are kept only where some analysis asks for them:
        // counting them would make these figures depend on that (see `imputed_count`).
        if !v.chrom.is_autosome() || v.is_deduced_reference() {
            continue;
        }
        let c = v.chrom.index();
        if chroms.last().is_none_or(|x| x.chrom_index != c) {
            chroms.push(ImputationChrom { chrom: crate::chrom_label(c), chrom_index: c, ..Default::default() });
        }
        let x = chroms.last_mut().unwrap();
        match v.imputed {
            None => x.read += 1,
            Some(p) if p >= GOOD => x.good += 1,
            Some(p) if p >= FAIR => x.fair += 1,
            Some(_) => x.poor += 1,
        }
    }
    let sum = |f: fn(&ImputationChrom) -> u64| chroms.iter().map(f).sum::<u64>();
    let (good, fair, poor) = (sum(|c| c.good), sum(|c| c.fair), sum(|c| c.poor));
    ImputationReport { done: good + fair + poor > 0, read: sum(|c| c.read), deduced: good + fair + poor, good, fair, poor, chroms }
}
