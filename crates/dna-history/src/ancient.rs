//! Frequencies of an allele by world region and period in ancient genomes.
//!
//! The genomes come from the AADR through [`AncientGenomes`]: the smallest interface this
//! section needs from the database of the "Ancient populations" section (samples with date
//! and place, and the genotypes at a few GRCh37 positions). `aadr.rs` implements it over the
//! reader of that section (`dna_db::aadr`).
//!
//! Every region of `dna_core::world` with ancient genomes is kept, and the whole world too
//! (region [`WORLD`]), so the interface can show any reference region without analysing again.
//! The periods are the same for every region: bands of years before present ([`EPOCHS`]).

use crate::Reliability;
use dna_core::code::complement_letter as complement;
use dna_core::world::{world_region_of, world_regions};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

/// One ancient person, as the AADR annotation gives it.
#[derive(Clone, Debug)]
pub struct AncientSample {
    /// Genetic id (`I1234.AG`): the same person may appear with several data types.
    pub id: String,
    /// Mean date in years before 1950 (0 = present-day).
    pub date_bp: f64,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    /// "Political Entity" of the AADR (present-day country, in English).
    pub country: String,
    /// "Group ID" of the AADR (`Spain_BA`, `Portugal_Roman`…).
    pub group: String,
    /// Positions of the AADR set read in this person (0 = unknown).
    pub snps: u32,
    /// Both copies read (a diploid genotype); otherwise pseudo-haploid: one read per position,
    /// written as two equal copies.
    pub diploid: bool,
}

/// What the AADR says at one position: its two alleles (plus strand) and, for each sample of
/// [`AncientGenomes::samples`] in the same order, the copies of the first one (None = no data).
#[derive(Clone, Debug)]
pub struct SiteCalls {
    pub allele1: char,
    pub allele2: char,
    pub copies: Vec<Option<u8>>,
}

/// The ancient genomes this section reads.
pub trait AncientGenomes {
    /// Samples that passed the quality checks of the AADR.
    fn samples(&self) -> &[AncientSample];
    /// Genotypes at GRCh37 positions (autosomes); None where the data set has no SNP. An
    /// error when the data set cannot be read.
    fn calls(&self, sites: &[(u8, u32)]) -> Result<Vec<Option<SiteCalls>>, String>;
}

/// The id of the whole world, next to the region ids.
pub const WORLD: &str = "world";

/// Region ids in the order of `dna_core::world`.
pub fn region_ids() -> Vec<&'static str> {
    world_regions().iter().map(|r| r.id).collect()
}

/// Periods: bands of years before present, the same for the whole world. Id, first and last
/// calendar year (negative = BC; the first band is open) and the same limits in years before
/// present (about 2000 minus the calendar year): older (None = open) and younger (0 = today).
/// The limits fall on round calendar years so that each band reads well both ways
/// ("10,000-7,000 years ago", "8000-5000 BC").
pub const EPOCHS: &[(&str, i32, i32, Option<u32>, u32)] = &[
    ("ago_10000", i32::MIN, -8000, None, 10000),
    ("ago_7000", -8000, -5000, Some(10000), 7000),
    ("ago_5000", -5000, -3000, Some(7000), 5000),
    ("ago_4000", -3000, -2000, Some(5000), 4000),
    ("ago_3000", -2000, -1000, Some(4000), 3000),
    ("ago_2000", -1000, 1, Some(3000), 2000),
    ("ago_1000", 1, 1000, Some(2000), 1000),
    ("ago_500", 1000, 1500, Some(1000), 500),
    ("ago_0", 1500, 1950, Some(500), 0),
];

/// Band of a calendar year (fractional years are fine).
pub fn epoch_of(year: f64) -> Option<&'static str> {
    EPOCHS.iter().find(|(_, a, b, _, _)| year >= *a as f64 && year < *b as f64).map(|e| e.0)
}

#[derive(Clone, Debug, Serialize)]
pub struct Cell {
    /// Region id, or [`WORLD`].
    pub region: String,
    pub epoch: String,
    /// People with data.
    pub n: u32,
    /// Frequency of the allele (0-1) and its 95 % interval (Wilson).
    pub freq: f64,
    pub low: f64,
    pub high: f64,
}

/// A place with ancient genomes in one period, shared by every variant (see [`Layout`]).
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub lat: f64,
    pub lon: f64,
    pub region: String,
    pub epoch: String,
    /// AADR groups found there (at most three).
    pub groups: Vec<String>,
    /// ISO code of the present-day country of the first person there, for the place's name on
    /// the globe (the groups are the AADR's own labels, not names to show as a title).
    pub country_code: Option<String>,
}

/// A place of [`Layout::places`] for one variant: its index, the people with data and the
/// frequency of the allele among them. Sent as `[place, n, freq]` to keep the report small.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Point(pub u32, pub u32, pub f32);

/// An ancient person who carried the allele.
#[derive(Clone, Debug, Serialize)]
pub struct Carrier {
    pub id: String,
    pub group: String,
    pub country: String,
    /// Calendar year (negative = BC).
    pub year: i32,
    pub copies: u8,
    /// Positions of the AADR set read in this person (missing in older reports; 0 = unknown).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snps: Option<u32>,
}

/// "First genome with the allele" (provisional criterion): only people with at least this
/// many positions of the AADR set read count…
pub const FIRST_MIN_SNPS: u32 = 30_000;
/// …and the oldest of them counts only if another one of the same region, from another AADR
/// group (not a relative buried at the same site), carries the allele within this many years
/// after it: a single ancient genome may be a reading error.
pub const FIRST_WINDOW_YEARS: i32 = 1000;
/// AADR groups with the allele needed within the window (the first one's included).
pub const FIRST_MIN_GROUPS: usize = 2;

/// One region (or the whole world) for one variant: how many people it has, its oldest
/// carrier, from when the allele is common there and how far its curve can be trusted.
#[derive(Clone, Debug, Serialize)]
pub struct RegionSummary {
    pub region: String,
    /// People with data at this position.
    pub n: u32,
    /// Periods with at least 5 people with data.
    pub epochs: u32,
    /// Oldest person of the region with the allele.
    pub first: Option<Carrier>,
    /// Oldest person with the allele confirmed by another one ([`FIRST_MIN_SNPS`],
    /// [`FIRST_WINDOW_YEARS`], [`FIRST_MIN_GROUPS`]); for the whole world, the oldest of the
    /// regions' ones. Missing in older reports.
    pub first_confirmed: Option<Carrier>,
    /// People with the allele (and enough positions read) in the window that starts at
    /// `first_confirmed` (0 when there is none).
    pub first_carriers: u32,
    /// People of the region with the allele, whatever their data.
    pub carriers: u32,
    /// First period where at least 5 people have data and the allele reaches 10 %.
    pub common_from: Option<String>,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AncientResult {
    /// The AADR has this position.
    pub found: bool,
    /// The installed AADR could not be read (a damaged file): nothing is known, not "not in
    /// the AADR".
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub error: bool,
    /// Every region with data, and the whole world ([`WORLD`]), period by period.
    pub cells: Vec<Cell>,
    /// Places of the globe with data at this position.
    pub points: Vec<Point>,
    /// Every region of `dna_core::world` (in its order, also those without data) and then the
    /// whole world.
    pub regions: Vec<RegionSummary>,
    /// People with data in every region.
    pub total_n: u32,
}

impl AncientResult {
    pub fn region(&self, id: &str) -> Option<&RegionSummary> {
        self.regions.iter().find(|r| r.region == id)
    }
}

/// Where each ancient person goes (region, period, place of the globe): the same for every
/// variant, so it is worked out once.
pub struct Layout {
    /// Per sample: region index, period index and place index (None = left out: present-day,
    /// undated, or in a place of no region).
    slots: Vec<Option<(usize, usize, Option<u32>)>>,
    pub places: Vec<Place>,
}

impl Layout {
    pub fn new(samples: &[AncientSample]) -> Layout {
        let ids = region_ids();
        let mut slots = Vec::with_capacity(samples.len());
        let mut keys: HashMap<(i32, i32, usize), u32> = HashMap::new();
        // Sum of coordinates, people, region, period, groups, country.
        let mut acc: Vec<(f64, f64, u32, usize, usize, Vec<String>, Option<String>)> = Vec::new();
        for s in samples {
            let slot = (|| {
                if s.date_bp <= 0.0 {
                    return None;
                }
                let region = world_region_of(&s.country, s.lat, s.lon)?;
                let ri = ids.iter().position(|r| *r == region)?;
                let epoch = epoch_of(1950.0 - s.date_bp)?;
                let ei = EPOCHS.iter().position(|e| e.0 == epoch)?;
                let place = match (s.lat, s.lon) {
                    (Some(lat), Some(lon)) => {
                        // Places within about half a degree are drawn as one.
                        let key = ((lat * 2.0).round() as i32, (lon * 2.0).round() as i32, ei);
                        let k = *keys.entry(key).or_insert_with(|| {
                            acc.push((0.0, 0.0, 0, ri, ei, Vec::new(), dna_ancient::countries::code(&s.country).map(String::from)));
                            (acc.len() - 1) as u32
                        });
                        let p = &mut acc[k as usize];
                        p.0 += lat;
                        p.1 += lon;
                        p.2 += 1;
                        if p.5.len() < 3 && !p.5.contains(&s.group) {
                            p.5.push(s.group.clone());
                        }
                        Some(k)
                    }
                    _ => None,
                };
                Some((ri, ei, place))
            })();
            slots.push(slot);
        }
        let places = acc
            .into_iter()
            .map(|(lat, lon, n, ri, ei, groups, country_code)| Place {
                lat: lat / n as f64,
                lon: lon / n as f64,
                region: ids[ri].into(),
                epoch: EPOCHS[ei].0.into(),
                groups,
                country_code,
            })
            .collect();
        Layout { slots, places }
    }
}

/// Wilson interval (95 %) for a proportion of `n` draws.
pub fn wilson(p: f64, n: f64) -> (f64, f64) {
    if n <= 0.0 {
        return (0.0, 1.0);
    }
    let z = 1.959_964f64;
    let d = 1.0 + z * z / n;
    let centre = (p + z * z / (2.0 * n)) / d;
    let half = z * ((p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt()) / d;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

/// The person who carries the AADR id without its data-type suffix (`I1234.AG` → `I1234`).
fn person(id: &str) -> &str {
    id.split('.').next().unwrap_or(id)
}

/// How far the curve of one region (or of the world) can be trusted: people with data and
/// periods covered; a genotype deduced by imputation lowers it one level.
pub fn judge(found: bool, n: u32, epochs: u32, imputed: bool) -> (Reliability, Vec<String>) {
    let mut reasons = Vec::new();
    let mut r = if !found {
        reasons.push("not_in_aadr".into());
        Reliability::Poor
    } else if n == 0 {
        reasons.push("region_none".into());
        Reliability::Poor
    } else if n >= 100 && epochs >= 4 {
        reasons.push("region_large".into());
        Reliability::Good
    } else if n >= 30 {
        reasons.push("region_medium".into());
        Reliability::Fair
    } else {
        reasons.push("region_small".into());
        Reliability::Poor
    };
    if imputed {
        reasons.push("imputed".into());
        r = r.lower();
    }
    (r, reasons)
}

/// Frequency of `allele` by region and period. Ancient genomes are mostly "pseudo-haploid"
/// (one read drawn per position, so 0 or 2 copies): each person counts once, with the share of
/// the allele in their genotype (0, ½ or 1), which suits both kinds. Present-day people and
/// places of no region are left out; a person in the data set twice counts once.
pub fn frequencies(layout: &Layout, samples: &[AncientSample], calls: &SiteCalls, allele: char, imputed: bool) -> AncientResult {
    let flip = if allele == calls.allele1 || allele == calls.allele2 {
        false
    } else if complement(allele) == calls.allele1 || complement(allele) == calls.allele2 {
        true
    } else {
        return empty(true, imputed);
    };
    let target = if flip { complement(allele) } else { allele };
    let ids = region_ids();
    let world = ids.len();
    // (region or world, period) -> people, sum of shares.
    let mut cells: BTreeMap<(usize, usize), (u32, f64)> = BTreeMap::new();
    let mut points: BTreeMap<u32, (u32, f64)> = BTreeMap::new();
    let mut first: Vec<Option<Carrier>> = vec![None; world + 1];
    // Per region: people with the allele, and those of them with enough positions read.
    let mut carriers: Vec<u32> = vec![0; world + 1];
    let mut good: Vec<Vec<Carrier>> = vec![Vec::new(); world + 1];
    let mut seen: HashSet<&str> = HashSet::new();
    for ((s, c), slot) in samples.iter().zip(&calls.copies).zip(&layout.slots) {
        let (Some(c1), Some((ri, ei, place))) = (*c, *slot) else { continue };
        if !seen.insert(person(&s.id)) {
            continue;
        }
        let copies = if target == calls.allele1 { c1 } else { 2 - c1.min(2) };
        let share = copies as f64 / 2.0;
        for r in [ri, world] {
            let cell = cells.entry((r, ei)).or_default();
            cell.0 += 1;
            cell.1 += share;
        }
        if let Some(p) = place {
            let pt = points.entry(p).or_default();
            pt.0 += 1;
            pt.1 += share;
        }
        if copies > 0 {
            let year = (1950.0 - s.date_bp).round() as i32;
            // A pseudo-haploid person read one copy: "two" would be the same read written twice.
            let copies = if s.diploid { copies } else { 1 };
            let carrier = Carrier { id: s.id.clone(), group: s.group.clone(), country: s.country.clone(), year, copies, snps: (s.snps > 0).then_some(s.snps) };
            for r in [ri, world] {
                carriers[r] += 1;
                if s.snps >= FIRST_MIN_SNPS {
                    good[r].push(carrier.clone());
                }
                if first[r].as_ref().is_none_or(|f| year < f.year) {
                    first[r] = Some(carrier.clone());
                }
            }
        }
    }
    let mut confirmed: Vec<(Option<Carrier>, u32)> = good.iter_mut().take(world).map(|list| confirm(list)).collect();
    // The whole world: the oldest confirmed in a region (two carriers on different continents
    // do not confirm each other).
    let oldest = confirmed.iter().filter(|c| c.0.is_some()).min_by_key(|c| c.0.as_ref().map(|x| x.year)).cloned();
    confirmed.push(oldest.unwrap_or((None, 0)));
    let mut out = empty(true, imputed);
    // Per region: people, periods with 5 or more, first period where it is common.
    let mut sums: Vec<(u32, u32, Option<usize>)> = vec![(0, 0, None); world + 1];
    for ((ri, ei), (n, sum)) in &cells {
        let freq = sum / *n as f64;
        let (low, high) = wilson(freq, *n as f64);
        let region = if *ri == world { WORLD } else { ids[*ri] };
        out.cells.push(Cell { region: region.into(), epoch: EPOCHS[*ei].0.into(), n: *n, freq, low, high });
        let s = &mut sums[*ri];
        s.0 += n;
        if *n >= 5 {
            s.1 += 1;
            if s.2.is_none() && freq >= 0.1 {
                s.2 = Some(*ei);
            }
        }
    }
    out.total_n = sums[world].0;
    out.regions = sums
        .iter()
        .enumerate()
        .map(|(ri, (n, epochs, common))| {
            let (reliability, reasons) = judge(true, *n, *epochs, imputed);
            RegionSummary {
                region: if ri == world { WORLD.into() } else { ids[ri].into() },
                n: *n,
                epochs: *epochs,
                first: first[ri].clone(),
                first_confirmed: confirmed[ri].0.clone(),
                first_carriers: confirmed[ri].1,
                carriers: carriers[ri],
                common_from: common.map(|e| EPOCHS[e].0.into()),
                reliability,
                reasons,
            }
        })
        .collect();
    out.points = points.into_iter().map(|(p, (n, sum))| Point(p, n, (sum / n as f64) as f32)).collect();
    out
}

/// The oldest carrier confirmed by others: the first one (by date) with carriers of at least
/// [`FIRST_MIN_GROUPS`] AADR groups, its own included, within [`FIRST_WINDOW_YEARS`] after it.
/// `list` holds the carriers of one region with enough positions read; it is sorted here.
/// Returns that carrier and the people with the allele in its window.
pub fn confirm(list: &mut [Carrier]) -> (Option<Carrier>, u32) {
    list.sort_by(|a, b| a.year.cmp(&b.year).then_with(|| a.id.cmp(&b.id)));
    for (i, c) in list.iter().enumerate() {
        let window: Vec<&Carrier> = list[i..].iter().take_while(|x| x.year <= c.year + FIRST_WINDOW_YEARS).collect();
        let groups: HashSet<&str> = window.iter().map(|x| x.group.as_str()).collect();
        if groups.len() >= FIRST_MIN_GROUPS {
            return (Some(c.clone()), window.len() as u32);
        }
    }
    (None, 0)
}

/// No people with data: every region and the world say so.
fn empty(found: bool, imputed: bool) -> AncientResult {
    let (reliability, reasons) = judge(found, 0, 0, imputed);
    let regions = region_ids()
        .into_iter()
        .chain([WORLD])
        .map(|r| RegionSummary { region: r.into(), n: 0, epochs: 0, first: None, first_confirmed: None, first_carriers: 0, carriers: 0, common_from: None, reliability, reasons: reasons.clone() })
        .collect();
    AncientResult { found, error: false, cells: vec![], points: vec![], regions, total_n: 0 }
}

/// The AADR does not have the position.
pub fn not_found(imputed: bool) -> AncientResult {
    empty(false, imputed)
}

/// The AADR could not be read: unreliable, saying so instead of "not in the AADR".
pub fn read_failed(imputed: bool) -> AncientResult {
    let mut r = empty(false, imputed);
    r.error = true;
    for s in &mut r.regions {
        for x in &mut s.reasons {
            if x == "not_in_aadr" {
                *x = "aadr_read_error".into();
            }
        }
    }
    r
}
