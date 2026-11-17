//! The same estimate for the 2,504 people of 1000 Genomes, and the correction for the
//! sites a file happens to read.
//!
//! * With the imputation panel: every 1000 Genomes person is measured at the sites your
//!   file reads, so you are compared like with like.
//! * `data/reference.tsv` (built with `examples/build_reference.rs`): the same measure over
//!   every Sprime site of the panel, shown when the panel is not installed, plus two means
//!   used for the correction.
//!
//! Correction: a chip reads mostly common variants, where archaic alleles are more frequent
//! than on average, so the raw value over the sites read is too high (about twice, for a
//! 23andMe chip). It is multiplied by (value over every site) / (value over the sites read)
//! of the non-African 1000 Genomes populations (Europe, East Asia, South Asia): from the
//! panel's people when it is installed, otherwise from the 1000 Genomes allele frequencies.

use crate::estimate::percent;
use crate::sprime::{Class, Sprime};
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use serde::Serialize;

/// Population of each 1000 Genomes sample, in the column order of the phase 3 VCF files
/// (from `integrated_call_samples_v3.20130502.ALL.panel`).
const SAMPLE_POPS: &str = include_str!("../data/kg_sample_populations.txt");
const BUILTIN: &str = include_str!("../data/reference.tsv");

pub fn superpop(pop: &str) -> &'static str {
    match pop {
        "CEU" | "GBR" | "FIN" | "IBS" | "TSI" => "EUR",
        "CHB" | "CHS" | "CDX" | "JPT" | "KHV" => "EAS",
        "BEB" | "GIH" | "ITU" | "PJL" | "STU" => "SAS",
        "MXL" | "PUR" | "CLM" | "PEL" => "AMR",
        _ => "AFR",
    }
}

/// The populations the correction is anchored on.
pub fn is_anchor(superpop: &str) -> bool {
    matches!(superpop, "EUR" | "EAS" | "SAS")
}

/// Population order of the chart: continents, then populations.
pub const POP_ORDER: [&str; 26] = [
    "IBS", "TSI", "CEU", "GBR", "FIN", "CHB", "CHS", "CDX", "JPT", "KHV", "BEB", "GIH", "ITU", "PJL", "STU", "MXL", "PUR", "CLM", "PEL", "YRI", "LWK", "GWD", "MSL", "ESN",
    "ACB", "ASW",
];

pub fn sample_pops() -> Vec<&'static str> {
    SAMPLE_POPS.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
}

/// A `#name<TAB>neanderthal<TAB>denisovan` line of the built-in table.
fn builtin_pair(name: &str) -> Option<[f64; 2]> {
    let prefix = format!("#{name}\t");
    let rest = BUILTIN.lines().find_map(|l| l.strip_prefix(prefix.as_str()))?;
    let v: Vec<f64> = rest.split('\t').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 2 && v.iter().all(|x| x.is_finite() && *x > 0.0)).then(|| [v[0], v[1]])
}

/// Mean percentage of the anchor populations over every site (Neanderthal, Denisovan).
pub fn full_mean() -> Option<[f64; 2]> {
    builtin_pair("full_mean")
}

/// Mean frequency of the archaic alleles in the anchor populations over every site.
pub fn freq_mean() -> Option<[f64; 2]> {
    builtin_pair("freq_mean")
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Dist {
    pub p10: f64,
    pub p25: f64,
    pub p50: f64,
    pub p75: f64,
    pub p90: f64,
    pub mean: f64,
}

impl Dist {
    pub fn of(mut v: Vec<f64>) -> Dist {
        if v.is_empty() {
            return Dist::default();
        }
        v.sort_by(|a, b| a.total_cmp(b));
        let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
        Dist { p10: q(0.1), p25: q(0.25), p50: q(0.5), p75: q(0.75), p90: q(0.9), mean: v.iter().sum::<f64>() / v.len() as f64 }
    }

    pub fn scaled(&self, k: f64) -> Dist {
        Dist { p10: self.p10 * k, p25: self.p25 * k, p50: self.p50 * k, p75: self.p75 * k, p90: self.p90 * k, mean: self.mean * k }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PopDist {
    pub pop: String,
    pub superpop: String,
    pub n: u32,
    pub neanderthal: Dist,
    pub denisovan: Dist,
}

#[derive(Clone, Debug, Serialize)]
pub struct Reference {
    /// `panel` = computed now at your sites; `builtin` = the table shipped with the program.
    pub source: String,
    /// Sites compared (Neanderthal, Denisovan).
    pub sites: [u32; 2],
    pub pops: Vec<PopDist>,
    /// Share of the non-African 1000 Genomes people with a lower Neanderthal value than yours.
    pub percentile_neanderthal: Option<f64>,
}

/// Archaic copies of every 1000 Genomes person at the given Sprime sites.
pub struct PanelScan {
    /// For each wanted site: whether the panel has it.
    pub found: Vec<bool>,
    /// Per person and class: archaic copies at the sites found.
    pub copies: Vec<[u64; 3]>,
    /// Sites found per class.
    pub sites: [u64; 3],
}

/// `wanted` are indexes into `sp.sites` in increasing order.
pub fn scan(store: &Store, sp: &Sprime, wanted: &[usize]) -> Option<PanelScan> {
    if !store.is_current("imputation_panel") {
        return None;
    }
    let dir = store.panel_dir("imputation_panel");
    let n_people = sample_pops().len();
    let mut out = PanelScan { found: vec![false; wanted.len()], copies: vec![[0; 3]; n_people], sites: [0; 3] };
    let mut i = 0;
    while i < wanted.len() {
        let chrom = sp.sites[wanted[i]].chrom;
        let end = i + wanted[i..].iter().take_while(|&&w| sp.sites[w].chrom == chrom).count();
        let Ok(mut panel) = Panel::open(&dir, chrom) else {
            i = end;
            continue;
        };
        if panel.n_haps != n_people * 2 {
            return None;
        }
        for (k, &w) in wanted.iter().enumerate().take(end).skip(i) {
            let s = &sp.sites[w];
            let from = panel.sites.partition_point(|p| p.pos < s.pos);
            let Some(j) = (from..panel.sites.len())
                .take_while(|&j| panel.sites[j].pos == s.pos)
                .find(|&j| panel.sites[j].reference == s.reference && panel.sites[j].alt == s.alt)
            else {
                continue;
            };
            let archaic_is_alt = s.allele == s.alt;
            let class = sp.class_of(s).index();
            let Ok(bits) = panel.site_bits(j) else { continue };
            let bits = bits.to_vec();
            for (p, c) in out.copies.iter_mut().enumerate() {
                let n = (bit(&bits, 2 * p) == archaic_is_alt) as u64 + (bit(&bits, 2 * p + 1) == archaic_is_alt) as u64;
                c[class] += n;
            }
            out.sites[class] += 1;
            out.found[k] = true;
        }
        i = end;
    }
    Some(out)
}

/// Raw percentages of every person (Neanderthal, Denisovan).
fn person_values(sp: &Sprime, scan: &PanelScan) -> Vec<[f64; 2]> {
    let cov_n = sp.covered_fraction(Class::Neanderthal);
    let cov_d = sp.covered_fraction(Class::Denisovan);
    scan.copies.iter().map(|c| [percent(c[0], scan.sites[0], cov_n), percent(c[1], scan.sites[1], cov_d)]).collect()
}

/// Mean raw percentage of the anchor populations at the scanned sites.
pub fn anchor_mean(sp: &Sprime, scan: &PanelScan) -> [f64; 2] {
    let pops = sample_pops();
    let v = person_values(sp, scan);
    let idx: Vec<usize> = (0..pops.len()).filter(|&i| is_anchor(superpop(pops[i]))).collect();
    let m = |k: usize| idx.iter().map(|&i| v[i][k]).sum::<f64>() / idx.len().max(1) as f64;
    [m(0), m(1)]
}

/// Percentages of every 1000 Genomes person, summarised by population and multiplied by
/// the correction of each class.
pub fn summarise(sp: &Sprime, scan: &PanelScan, k: [f64; 2]) -> Vec<PopDist> {
    let pops = sample_pops();
    let v = person_values(sp, scan);
    POP_ORDER
        .iter()
        .map(|&pop| {
            let people: Vec<usize> = pops.iter().enumerate().filter(|(_, p)| **p == pop).map(|(i, _)| i).collect();
            PopDist {
                pop: pop.into(),
                superpop: superpop(pop).into(),
                n: people.len() as u32,
                neanderthal: Dist::of(people.iter().map(|&i| v[i][0] * k[0]).collect()),
                denisovan: Dist::of(people.iter().map(|&i| v[i][1] * k[1]).collect()),
            }
        })
        .collect()
}

/// Share of the non-African people with a lower Neanderthal percentage than `value`
/// (both raw, at the same sites).
pub fn percentile(sp: &Sprime, scan: &PanelScan, raw_value: f64) -> f64 {
    let pops = sample_pops();
    let v = person_values(sp, scan);
    let others: Vec<f64> = (0..pops.len()).filter(|&i| superpop(pops[i]) != "AFR").map(|i| v[i][0]).collect();
    if others.is_empty() {
        return 0.0;
    }
    others.iter().filter(|x| **x < raw_value).count() as f64 / others.len() as f64
}

/// The table shipped with the program, if it has been built.
pub fn builtin() -> Option<Reference> {
    let mut pops = Vec::new();
    let mut sites = [0u32; 2];
    for line in BUILTIN.lines() {
        if let Some(rest) = line.strip_prefix("#sites\t") {
            let v: Vec<u32> = rest.split('\t').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() == 2 {
                sites = [v[0], v[1]];
            }
            continue;
        }
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 14 {
            continue;
        }
        let f: Vec<f64> = c[2..14].iter().map(|x| x.trim().parse().unwrap_or(0.0)).collect();
        let dist = |o: usize| Dist { p10: f[o], p25: f[o + 1], p50: f[o + 2], p75: f[o + 3], p90: f[o + 4], mean: f[o + 5] };
        pops.push(PopDist { pop: c[0].into(), superpop: superpop(c[0]).into(), n: c[1].parse().unwrap_or(0), neanderthal: dist(0), denisovan: dist(6) });
    }
    (!pops.is_empty()).then(|| Reference { source: "builtin".into(), sites, pops, percentile_neanderthal: None })
}

/// Mean frequency of the archaic allele in the anchor populations (1000 Genomes allele
/// frequencies) at the given sites, per class. A site missing from 1000 Genomes is rare: 0.
pub fn anchor_freq_mean(store: &Store, sp: &Sprime, sites: &[usize]) -> Option<[f64; 3]> {
    let table = store.table("thousand_genomes").ok().flatten()?;
    let mut wanted: Vec<(u8, u32)> = sites.iter().map(|&i| (sp.sites[i].chrom, sp.sites[i].pos)).collect();
    wanted.sort();
    wanted.dedup();
    let recs = table.lookup(&wanted).ok()?;
    // KG_POPS: AF, EAS, AMR, AFR, EUR, SAS.
    let anchor = [1usize, 4, 5];
    let mut by_pos: std::collections::HashMap<(u8, u32), Vec<&dna_db::postable::Record>> = std::collections::HashMap::new();
    for r in &recs {
        by_pos.entry((r.chrom, r.pos)).or_default().push(r);
    }
    let mut sum = [0f64; 3];
    let mut n = [0u64; 3];
    for &i in sites {
        let s = &sp.sites[i];
        let at: Vec<&&dna_db::postable::Record> = by_pos.get(&(s.chrom, s.pos)).map(|v| v.iter().filter(|r| r.reference == s.reference).collect()).unwrap_or_default();
        let f = |k: usize| -> f64 {
            let v = if s.allele == s.reference {
                if at.is_empty() { 1.0 } else { 1.0 - at.iter().map(|r| r.values[k] as f64).filter(|x| x.is_finite()).sum::<f64>() }
            } else {
                at.iter().find(|r| r.alt == s.allele).map(|r| r.values[k] as f64).filter(|x| x.is_finite()).unwrap_or(0.0)
            };
            v.clamp(0.0, 1.0)
        };
        let c = sp.class_of(s).index();
        sum[c] += anchor.iter().map(|&k| f(k)).sum::<f64>() / 3.0;
        n[c] += 1;
    }
    Some([0, 1, 2].map(|c| if n[c] > 0 { sum[c] / n[c] as f64 } else { 0.0 }))
}

/// The table for `data/reference.tsv` (raw values: no correction is needed over every site).
pub fn to_tsv(pops: &[PopDist], sites: [u64; 3], full_mean: [f64; 2], freq_mean: [f64; 3]) -> String {
    let mut s = String::from(
        "# Approximate archaic ancestry (%) of the 1000 Genomes populations, computed by OfflineDNAAnalyzer with its own\n\
         # method (see estimate.rs) over every Sprime site of the imputation panel. full_mean: mean of Europe, East Asia and\n\
         # South Asia; freq_mean: mean frequency of the archaic alleles there (1000 Genomes) over every Sprime site.\n\
         # Columns: population, people, Neanderthal p10 p25 p50 p75 p90 mean, Denisovan p10 p25 p50 p75 p90 mean.\n",
    );
    s.push_str(&format!("#full_mean\t{:.6}\t{:.6}\n", full_mean[0], full_mean[1]));
    s.push_str(&format!("#freq_mean\t{:.6}\t{:.6}\n", freq_mean[0], freq_mean[1]));
    s.push_str(&format!("#sites\t{}\t{}\n", sites[0], sites[1]));
    for p in pops {
        let d = |x: &Dist| format!("{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}", x.p10, x.p25, x.p50, x.p75, x.p90, x.mean);
        s.push_str(&format!("{}\t{}\t{}\t{}\n", p.pop, p.n, d(&p.neanderthal), d(&p.denisovan)));
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn samples_and_quantiles() {
        let pops = super::sample_pops();
        assert_eq!(pops.len(), 2504);
        assert_eq!(pops.iter().filter(|p| **p == "IBS").count(), 107);
        let d = super::Dist::of((1..=11).map(|x| x as f64).collect());
        assert_eq!((d.p10, d.p50, d.p90, d.mean), (2.0, 6.0, 10.0, 6.0));
    }

    #[test]
    fn builtin_table_is_built() {
        let r = super::builtin().expect("data/reference.tsv");
        assert_eq!(r.pops.len(), 26);
        assert!(super::full_mean().is_some() && super::freq_mean().is_some());
        let ibs = r.pops.iter().find(|p| p.pop == "IBS").unwrap();
        assert!((1.0..3.0).contains(&ibs.neanderthal.p50), "{}", ibs.neanderthal.p50);
    }
}
