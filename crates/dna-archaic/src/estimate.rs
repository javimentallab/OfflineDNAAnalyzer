//! Approximate percentage of archaic ancestry.
//!
//! At every Sprime site the file reads, the share of archaic alleles (0, 1 or 2 copies of
//! 2) estimates how often the person carries the archaic segment at that point. Averaged
//! over the sites of one class, times the share of the genome that the class's Sprime
//! regions cover, it gives the share of the genome inherited from that archaic group:
//!
//!   percentage = (archaic copies / (2 × sites read)) × (bases in the regions / autosomes)
//!
//! The standard error comes from a jackknife that leaves out one chromosome at a time.
//! It is an approximation: Sprime only finds part of the archaic segments and the sites
//! of a chip are not spread evenly, so the same method is applied to the 1000 Genomes
//! people (with the imputation panel) to compare like with like.
//!
//! The value over the sites read is then corrected for the sites a chip happens to read
//! (see `reference`).

use crate::sprime::{Class, Read, Sprime};
use crate::Reliability;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Estimate {
    pub class: Class,
    /// Share of the genome, in percent.
    pub percent: f64,
    /// Standard error of `percent`, in percentage points.
    pub se: f64,
    pub sites_read: u32,
    pub sites_imputed: u32,
    /// Sites of this class in Sprime.
    pub sites_total: u32,
    pub archaic_copies: u32,
    /// Share of the genome covered by the class's Sprime regions, in percent.
    pub covered_percent: f64,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
    /// Compared only at the sites the imputation panel also has.
    pub panel_sites_only: bool,
    /// Value over the sites read, before the correction.
    pub raw_percent: f64,
    /// Factor for the sites read (`panel`, `thousand_genomes` or `none`).
    pub correction: f64,
    pub corrected_with: String,
}

impl Estimate {
    /// Apply the correction for the sites read.
    pub fn correct(&mut self, k: f64, with: &str) {
        self.raw_percent = self.percent;
        if k.is_finite() && k > 0.0 {
            self.percent *= k;
            self.se *= k;
            self.correction = k;
            self.corrected_with = with.into();
        } else {
            self.correction = 1.0;
            self.corrected_with = "none".into();
        }
        if self.corrected_with == "none" {
            self.reasons.push("uncorrected".into());
            self.reliability = self.reliability.lower();
        }
    }
}

/// Per chromosome: archaic copies and sites read.
pub fn sums(sp: &Sprime, reads: &[Read], class: Class, keep: &dyn Fn(usize) -> bool) -> [(u64, u64); 23] {
    let mut s = [(0u64, 0u64); 23];
    for (i, r) in reads.iter().enumerate() {
        let site = &sp.sites[r.site];
        if sp.class_of(site) != class || !keep(i) {
            continue;
        }
        let c = site.chrom as usize;
        s[c].0 += r.copies as u64;
        s[c].1 += 1;
    }
    s
}

/// Percentage from archaic copies and sites read (before the correction for the sites read).
pub fn percent(copies: u64, sites: u64, covered_fraction: f64) -> f64 {
    if sites == 0 {
        return 0.0;
    }
    copies as f64 / (2.0 * sites as f64) * covered_fraction * 100.0
}

pub fn estimate(sp: &Sprime, reads: &[Read], class: Class, keep: &dyn Fn(usize) -> bool, panel_sites_only: bool) -> Estimate {
    let per = sums(sp, reads, class, keep);
    let cov = sp.covered_fraction(class);
    let (copies, sites): (u64, u64) = per.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let pct = percent(copies, sites, cov);
    // Jackknife over the chromosomes with data.
    let used: Vec<usize> = (1..=22).filter(|&c| per[c].1 > 0).collect();
    let se = if used.len() >= 2 {
        let parts: Vec<f64> = used.iter().map(|&c| percent(copies - per[c].0, sites - per[c].1, cov)).collect();
        let m = parts.iter().sum::<f64>() / parts.len() as f64;
        let n = parts.len() as f64;
        ((n - 1.0) / n * parts.iter().map(|x| (x - m).powi(2)).sum::<f64>()).sqrt()
    } else {
        f64::NAN
    };
    let imputed = reads
        .iter()
        .enumerate()
        .filter(|(i, r)| r.imputed && keep(*i) && sp.class_of(&sp.sites[r.site]) == class)
        .count() as u32;
    let total = sp.sites.iter().filter(|s| sp.class_of(s) == class).count() as u32;
    let (reliability, reasons) = judge(pct, se, sites as u32, imputed);
    Estimate {
        class,
        percent: pct,
        se,
        sites_read: sites as u32,
        sites_imputed: imputed,
        sites_total: total,
        archaic_copies: copies as u32,
        covered_percent: cov * 100.0,
        reliability,
        reasons,
        panel_sites_only,
        raw_percent: pct,
        correction: 1.0,
        corrected_with: "none".into(),
    }
}

/// Fiable: at least 500 sites and an error under 15 % of the value; Con dudas: at least 100
/// sites and an error under 35 %; otherwise Poco fiable. More than half deduced by
/// imputation lowers it one level.
pub fn judge(pct: f64, se: f64, sites: u32, imputed: u32) -> (Reliability, Vec<String>) {
    let mut reasons = Vec::new();
    let rel_err = if pct > 0.0 && se.is_finite() { se / pct } else { f64::INFINITY };
    let mut r = if sites >= 500 && rel_err < 0.15 {
        reasons.push("many_sites".into());
        reasons.push("small_error".into());
        Reliability::Good
    } else if sites >= 100 && rel_err < 0.35 {
        reasons.push(if sites >= 500 { "many_sites".into() } else { "some_sites".into() });
        reasons.push("medium_error".into());
        Reliability::Fair
    } else {
        reasons.push(if sites < 100 { "few_sites".into() } else { "large_error".into() });
        Reliability::Poor
    };
    if sites > 0 && imputed * 2 > sites {
        reasons.push("mostly_imputed".into());
        r = r.lower();
    }
    (r, reasons)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_formula() {
        // 4 archaic copies in 100 sites (2 %) over regions covering half the genome = 1 %.
        assert!((percent(4, 100, 0.5) - 1.0).abs() < 1e-12);
        assert_eq!(percent(0, 0, 0.5), 0.0);
    }

    #[test]
    fn reliability_levels() {
        assert_eq!(judge(2.0, 0.1, 5000, 0).0, Reliability::Good);
        assert_eq!(judge(2.0, 0.5, 300, 0).0, Reliability::Fair);
        assert_eq!(judge(2.0, 0.1, 50, 0).0, Reliability::Poor);
        assert_eq!(judge(2.0, 0.1, 5000, 4000).0, Reliability::Fair, "mostly deduced");
    }
}
