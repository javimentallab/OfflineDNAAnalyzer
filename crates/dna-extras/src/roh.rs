//! Runs of homozygosity (ROH): long stretches where both copies of a chromosome are the
//! same because the two parents passed on the same piece from a shared ancestor. Their
//! total length tells how related the parents may be (consanguinity).
//!
//! Detection follows PLINK's `--homozyg` defaults (Purcell et al. 2007): windows of 50
//! markers with at most one heterozygous call; a marker is in a run when at least 5 % of
//! the windows that contain it are homozygous; runs of at least 100 markers and 1,000 kb,
//! no gap over 1,000 kb, at most one marker per 50 kb on average. Each run gets its
//! length in centimorgans from the genetic map and, with 1000 Genomes installed, a LOD
//! score: how much likelier its genotypes are if the two copies are one and the same
//! (with a 1 % error rate) than if they were independent (Broman & Weber 1999).

use crate::freq::Freqs;
use crate::place::Marker;
use dna_db::genetic_map::{GeneticMap, CHROM_LEN_37};
use dna_health::classic::Reliability;
use serde::Serialize;

const WINDOW: usize = 50;
const WINDOW_HETS: usize = 1;
const WINDOW_THRESHOLD: f64 = 0.05;
const MIN_MARKERS: usize = 100;
const MIN_KB: u32 = 1000;
const MAX_GAP: u32 = 1_000_000;
const MAX_KB_PER_MARKER: f64 = 50.0;
const ERROR: f64 = 0.01;
/// Runs at least this long (cM) count for recent consanguinity.
pub const LONG_CM: f64 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RohReason {
    /// Shorter than 2 cM: common in everyone (very old shared ancestors).
    Short,
    /// Under 5 cM.
    Medium,
    FewMarkers,
    /// Under 50 markers per million bases.
    Sparse,
    /// More than one heterozygous call inside.
    Hets,
    /// 1000 Genomes says the genotypes are not much likelier under homozygosity.
    LowLod,
    /// Lengths in cM estimated without the genetic map.
    ApproxMap,
}

#[derive(Clone, Debug, Serialize)]
pub struct Tract {
    pub chrom: String,
    pub chrom_index: u8,
    pub start: u32,
    pub end: u32,
    pub length_mb: f64,
    pub length_cm: f64,
    pub markers: u32,
    pub hets: u32,
    /// Markers per million bases.
    pub density: f64,
    pub lod: Option<f64>,
    pub reliability: Reliability,
    /// The level by its length (`crate::level`) when the reading lowered it.
    pub source_level: Option<Reliability>,
    pub reasons: Vec<RohReason>,
}

/// What the total of long runs looks like, as the parents' relationship that would give it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParentsEstimate {
    /// No sign of recent consanguinity.
    None,
    /// Like second cousins or more distant (also usual in small or isolated populations).
    Distant,
    /// Like first cousins once removed.
    FirstCousinsOnceRemoved,
    /// Like first cousins.
    FirstCousins,
    /// Like uncle and niece, half-siblings or double first cousins.
    SecondDegree,
    /// Like first-degree relatives (siblings, parent and child).
    FirstDegree,
}

#[derive(Clone, Debug, Serialize)]
pub struct RohReport {
    pub tracts: Vec<Tract>,
    /// Autosomal markers read and used.
    pub markers: u64,
    pub total_mb: f64,
    pub total_cm: f64,
    /// Share of the autosomes in runs of 1.5 Mb or more (F_ROH, McQuillan et al. 2008).
    pub froh: f64,
    /// Share of the autosomes (in cM) in runs of 5 cM or more: recent consanguinity.
    pub f_long: f64,
    pub longest_cm: f64,
    pub estimate: ParentsEstimate,
    pub estimate_reliability: Reliability,
    /// The estimate's level by the method (`crate::level`) when the reading lowered it.
    pub estimate_source_level: Option<Reliability>,
    /// 1000 Genomes was used for the LOD score.
    pub lod_available: bool,
    pub map_real: bool,
    /// A whole genome in VCF: the runs were sought on a grid of common positions of 1000
    /// Genomes, like a chip's, with the reference where the file lists nothing.
    pub reference_grid: bool,
}

/// `markers` sorted, autosomal and diploid.
pub fn detect(markers: &[Marker], map: &GeneticMap, freqs: Option<&Freqs>) -> RohReport {
    let mut tracts = Vec::new();
    let mut i = 0;
    while i < markers.len() {
        let c = markers[i].chrom;
        let j = i + markers[i..].partition_point(|m| m.chrom == c);
        if (1..=22).contains(&c) {
            tracts.extend(on_chromosome(&markers[i..j], map, freqs));
        }
        i = j;
    }
    let genome_mb: f64 = CHROM_LEN_37[..22].iter().map(|&l| l as f64 / 1e6).sum();
    let genome_cm: f64 = (1..=22u8).map(|c| map.chrom_cm(c)).sum::<f64>().max(1.0);
    let total_mb = tracts.iter().map(|t: &Tract| t.length_mb).fold(0.0, |a, b| a + b);
    let total_cm = tracts.iter().map(|t| t.length_cm).fold(0.0, |a, b| a + b);
    let froh = tracts.iter().filter(|t| t.length_mb >= 1.5).map(|t| t.length_mb).fold(0.0, |a, b| a + b) / genome_mb;
    let f_long = tracts.iter().filter(|t| t.length_cm >= LONG_CM).map(|t| t.length_cm).fold(0.0, |a, b| a + b) / genome_cm;
    let longest_cm = tracts.iter().map(|t| t.length_cm).fold(0.0, f64::max);
    let (estimate, estimate_reliability, estimate_source_level) = estimate(f_long, longest_cm, markers.len(), map.real);
    tracts.sort_by(|a, b| b.length_cm.total_cmp(&a.length_cm));
    RohReport {
        tracts,
        markers: markers.len() as u64,
        total_mb,
        total_cm,
        froh,
        f_long,
        longest_cm,
        estimate,
        estimate_reliability,
        estimate_source_level,
        lod_available: freqs.is_some_and(|f| !f.is_empty()),
        map_real: map.real,
        reference_grid: false,
    }
}

/// Expected inbreeding of a child of: second cousins 1/64, first cousins once removed
/// 1/32, first cousins 1/16, uncle and niece 1/8, siblings 1/4. The bands sit halfway
/// between them (on a log scale).
fn estimate(f_long: f64, longest: f64, markers: usize, map_real: bool) -> (ParentsEstimate, Reliability, Option<Reliability>) {
    let e = if f_long < 0.005 {
        ParentsEstimate::None
    } else if f_long < 0.022 {
        ParentsEstimate::Distant
    } else if f_long < 0.044 {
        ParentsEstimate::FirstCousinsOnceRemoved
    } else if f_long < 0.088 {
        ParentsEstimate::FirstCousins
    } else if f_long < 0.177 {
        ParentsEstimate::SecondDegree
    } else {
        ParentsEstimate::FirstDegree
    };
    // The method (`crate::level`).
    let method = match e {
        ParentsEstimate::None => Reliability::Good,
        // Long runs in several places: hard to explain by anything else.
        ParentsEstimate::FirstCousins | ParentsEstimate::SecondDegree | ParentsEstimate::FirstDegree if longest >= 20.0 => Reliability::Good,
        // Distant relationships and small populations look alike.
        _ => Reliability::Fair,
    };
    // The reading: positions read and the genetic map.
    let reading = if markers < 100_000 {
        Reliability::Poor
    } else if !map_real {
        Reliability::Fair
    } else {
        Reliability::Good
    };
    let (r, source) = crate::level::with_reading(method, reading);
    (e, r, source)
}

fn on_chromosome(m: &[Marker], map: &GeneticMap, freqs: Option<&Freqs>) -> Vec<Tract> {
    let n = m.len();
    if n < WINDOW {
        return vec![];
    }
    // Prefix sums of heterozygous calls.
    let mut het = vec![0usize; n + 1];
    for (k, x) in m.iter().enumerate() {
        het[k + 1] = het[k] + x.het() as usize;
    }
    // How many homozygous windows contain each marker (difference array).
    let mut diff = vec![0i64; n + 1];
    for s in 0..=n - WINDOW {
        if het[s + WINDOW] - het[s] <= WINDOW_HETS {
            diff[s] += 1;
            diff[s + WINDOW] -= 1;
        }
    }
    let mut in_roh = vec![false; n];
    let mut cur = 0i64;
    for k in 0..n {
        cur += diff[k];
        let first = k.saturating_sub(WINDOW - 1);
        let last = k.min(n - WINDOW);
        let windows = (last - first + 1) as f64;
        in_roh[k] = cur as f64 / windows >= WINDOW_THRESHOLD;
    }
    let mut out = Vec::new();
    let mut k = 0;
    while k < n {
        if !in_roh[k] {
            k += 1;
            continue;
        }
        let mut e = k;
        while e + 1 < n && in_roh[e + 1] && m[e + 1].pos - m[e].pos <= MAX_GAP {
            e += 1;
        }
        // The ends are homozygous.
        let (mut s0, mut e0) = (k, e);
        while s0 < e0 && m[s0].het() {
            s0 += 1;
        }
        while e0 > s0 && m[e0].het() {
            e0 -= 1;
        }
        if let Some(t) = tract(&m[s0..=e0], map, freqs) {
            out.push(t);
        }
        k = e + 1;
    }
    out
}

fn tract(m: &[Marker], map: &GeneticMap, freqs: Option<&Freqs>) -> Option<Tract> {
    let (first, last) = (m.first()?, m.last()?);
    let kb = (last.pos - first.pos) / 1000;
    if m.len() < MIN_MARKERS || kb < MIN_KB || kb as f64 / m.len() as f64 > MAX_KB_PER_MARKER {
        return None;
    }
    let chrom = first.chrom;
    let length_cm = (map.cm(chrom, last.pos) - map.cm(chrom, first.pos)).max(0.0);
    let length_mb = (last.pos - first.pos) as f64 / 1e6;
    let hets = m.iter().filter(|x| x.het()).count() as u32;
    let lod = freqs.filter(|f| !f.is_empty()).map(|f| lod(m, f));
    let density = m.len() as f64 / length_mb.max(0.001);
    let mut reasons = Vec::new();
    if length_cm < 2.0 {
        reasons.push(RohReason::Short);
    } else if length_cm < LONG_CM {
        reasons.push(RohReason::Medium);
    }
    if m.len() < 300 {
        reasons.push(RohReason::FewMarkers);
    }
    if density < 50.0 {
        reasons.push(RohReason::Sparse);
    }
    if hets > 1 {
        reasons.push(RohReason::Hets);
    }
    if lod.is_some_and(|l| l < 10.0) {
        reasons.push(RohReason::LowLod);
    }
    if !map.real {
        reasons.push(RohReason::ApproxMap);
    }
    // The method (`crate::level`): by length, 5 cM or more for recent consanguinity, under
    // 2 cM what everyone has.
    let method = if length_cm >= LONG_CM {
        Reliability::Good
    } else if length_cm >= 2.0 {
        Reliability::Fair
    } else {
        Reliability::Poor
    };
    // The reading: markers, their density, the LOD of 1000 Genomes and the genetic map.
    let reading = if m.len() >= 300 && density >= 50.0 && lod.is_none_or(|l| l >= 10.0) && map.real {
        Reliability::Good
    } else if m.len() >= 150 {
        Reliability::Fair
    } else {
        Reliability::Poor
    };
    let (reliability, source_level) = crate::level::with_reading(method, reading);
    Some(Tract {
        chrom: crate::chrom_label(chrom),
        chrom_index: chrom,
        start: first.pos,
        end: last.pos,
        length_mb,
        length_cm,
        markers: m.len() as u32,
        hets,
        density,
        lod,
        reliability,
        source_level,
        reasons,
    })
}

/// log10 of P(genotypes | both copies identical, error 1 %) / P(genotypes | independent copies).
fn lod(m: &[Marker], f: &Freqs) -> f64 {
    let mut s = 0.0;
    for x in m {
        if x.het() {
            let (Some(p), Some(q)) = (f.allele(x.chrom, x.pos, x.a), f.allele(x.chrom, x.pos, x.b)) else { continue };
            let hwe = (2.0 * p as f64 * q as f64).max(1e-6);
            s += ((ERROR * hwe) / hwe).log10();
        } else if let Some(p) = f.allele(x.chrom, x.pos, x.a) {
            let p = (p as f64).clamp(1e-4, 1.0);
            let hwe = p * p;
            s += (((1.0 - ERROR) * p + ERROR * hwe) / hwe).log10();
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(chrom: u8, n: usize, step: u32, het_every: usize) -> Vec<Marker> {
        (0..n)
            .map(|i| {
                let het = het_every > 0 && i % het_every == 0;
                Marker { chrom, pos: 1_000_000 + i as u32 * step, a: 0, b: if het { 2 } else { 0 }, haploid: false }
            })
            .collect()
    }

    #[test]
    fn finds_a_long_homozygous_stretch_only() {
        // Heterozygous every 5 markers, except a 2,000-marker stretch (20 Mb) in the middle.
        let mut m = mk(1, 6000, 10_000, 5);
        for x in &mut m[2000..4000] {
            x.b = x.a;
        }
        let map = GeneticMap::approximate();
        let r = detect(&m, &map, None);
        assert_eq!(r.tracts.len(), 1);
        let t = &r.tracts[0];
        assert!(t.start >= m[1990].pos && t.start <= m[2001].pos, "{}", t.start);
        assert!(t.end >= m[3998].pos && t.end <= m[4010].pos, "{}", t.end);
        assert!(t.length_cm > 15.0);
        // Approximate map: never "good".
        assert_eq!(t.reliability, Reliability::Fair);
        assert!(r.f_long > 0.0);
    }

    #[test]
    fn short_runs_are_dropped_and_estimate_is_none() {
        let mut m = mk(2, 3000, 10_000, 4);
        for x in &mut m[100..180] {
            x.b = x.a;
        }
        let r = detect(&m, &GeneticMap::approximate(), None);
        assert!(r.tracts.is_empty());
        assert_eq!(r.estimate, ParentsEstimate::None);
    }

    #[test]
    fn lod_rewards_rare_homozygotes() {
        let m = vec![Marker { chrom: 1, pos: 10, a: 0, b: 0, haploid: false }; 10];
        let mut map = std::collections::HashMap::new();
        map.insert((1, 10), (2u8, 0u8, 0.1f32));
        let f = Freqs::from_map(map);
        let l = lod(&m, &f);
        assert!(l > 9.0, "{l}");
    }
}
