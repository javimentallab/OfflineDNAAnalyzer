//! Frequencies of an allele by region and period in ancient genomes.
//!
//! The genomes come from the AADR through [`AncientGenomes`]: the smallest interface this
//! section needs from the database of the "Ancient populations" section (samples with date
//! and place, and the genotypes at a few GRCh37 positions). Any reader of that database can
//! implement it; `provisional.rs` does it for the provisional importer of this branch.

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
    /// Genotypes at GRCh37 positions (autosomes); None where the data set has no SNP.
    fn calls(&self, sites: &[(u8, u32)]) -> Vec<Option<SiteCalls>>;
}

const REGIONS_TSV: &str = include_str!("../data/regions.tsv");

struct Region {
    id: &'static str,
    max_lon: Option<f64>,
    countries: Vec<&'static str>,
}

fn regions() -> &'static [Region] {
    static R: std::sync::OnceLock<Vec<Region>> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        REGIONS_TSV
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| {
                let c: Vec<&str> = l.split('\t').collect();
                (c.len() >= 3).then(|| Region { id: c[0], max_lon: c[1].parse().ok(), countries: c[2].split(';').collect() })
            })
            .collect()
    })
}

/// Region ids in chart order (the peninsula first).
pub fn region_ids() -> Vec<&'static str> {
    regions().iter().map(|r| r.id).collect()
}

pub fn region_of(country: &str, lon: Option<f64>) -> Option<&'static str> {
    regions().iter().find(|r| r.countries.contains(&country) && r.max_lon.is_none_or(|m| lon.is_some_and(|x| x <= m))).map(|r| r.id)
}

/// Periods, with the chronology of the Iberian Peninsula (Olalde et al. 2019): id and first
/// and last calendar year (negative = BC).
pub const EPOCHS: &[(&str, i32, i32)] = &[
    ("hunter_gatherers", i32::MIN, -5500),
    ("neolithic", -5500, -3000),
    ("chalcolithic", -3000, -2200),
    ("bronze", -2200, -900),
    ("iron", -900, -200),
    ("roman", -200, 500),
    ("late_antiquity", 500, 711),
    ("medieval", 711, 1500),
    ("modern", 1500, 1950),
];

pub fn epoch_of(year: f64) -> Option<&'static str> {
    EPOCHS.iter().find(|(_, a, b)| year >= *a as f64 && year < *b as f64).map(|(e, _, _)| *e)
}

#[derive(Clone, Debug, Serialize)]
pub struct Cell {
    pub region: String,
    pub epoch: String,
    /// People with data.
    pub n: u32,
    /// Frequency of the allele (0-1) and its 95 % interval (Wilson).
    pub freq: f64,
    pub low: f64,
    pub high: f64,
}

/// People of one place and period, for the globe.
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub lat: f64,
    pub lon: f64,
    pub region: String,
    pub epoch: String,
    pub n: u32,
    pub freq: f64,
    /// AADR groups found there (at most three).
    pub groups: Vec<String>,
}

/// An ancient person who carried the allele.
#[derive(Clone, Debug, Serialize)]
pub struct Carrier {
    pub id: String,
    pub group: String,
    pub country: String,
    /// Calendar year (negative = BC).
    pub year: i32,
    pub copies: u8,
}

#[derive(Clone, Debug, Serialize)]
pub struct AncientResult {
    /// The AADR has this position.
    pub found: bool,
    pub cells: Vec<Cell>,
    pub places: Vec<Place>,
    /// People with data in the peninsula, and in every region.
    pub iberia_n: u32,
    pub total_n: u32,
    /// Periods of the peninsula with at least 5 people with data.
    pub iberia_epochs: u32,
    /// Oldest person of the peninsula with the allele, and anywhere in the regions.
    pub first_iberia: Option<Carrier>,
    pub first_any: Option<Carrier>,
    /// First period of the peninsula where at least 5 people have data and the allele reaches 10 %.
    pub common_from: Option<String>,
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

fn complement(c: char) -> char {
    match c {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        x => x,
    }
}

/// The person who carries the AADR id without its data-type suffix (`I1234.AG` → `I1234`).
fn person(id: &str) -> &str {
    id.split('.').next().unwrap_or(id)
}

/// Frequency of `allele` by region and period. Ancient genomes are mostly "pseudo-haploid"
/// (one read drawn per position, so 0 or 2 copies): each person counts once, with the share of
/// the allele in their genotype (0, ½ or 1), which suits both kinds. Present-day people and
/// the regions outside the table are left out; a person in the data set twice counts once.
pub fn frequencies(samples: &[AncientSample], calls: &SiteCalls, allele: char) -> AncientResult {
    let flip = if allele == calls.allele1 || allele == calls.allele2 {
        false
    } else if complement(allele) == calls.allele1 || complement(allele) == calls.allele2 {
        true
    } else {
        return empty(true);
    };
    let target = if flip { complement(allele) } else { allele };
    let mut cells: BTreeMap<(usize, usize), (u32, f64)> = BTreeMap::new();
    let mut places: HashMap<(i32, i32, usize), (f64, f64, usize, u32, f64, Vec<String>)> = HashMap::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut first_iberia: Option<Carrier> = None;
    let mut first_any: Option<Carrier> = None;
    let region_list = region_ids();
    for (s, c) in samples.iter().zip(&calls.copies) {
        let Some(c1) = *c else { continue };
        if s.date_bp <= 0.0 {
            continue;
        }
        let Some(region) = region_of(&s.country, s.lon) else { continue };
        let year = 1950.0 - s.date_bp;
        let Some(epoch) = epoch_of(year) else { continue };
        if !seen.insert(person(&s.id)) {
            continue;
        }
        let copies = if target == calls.allele1 { c1 } else { 2 - c1.min(2) };
        let share = copies as f64 / 2.0;
        let ri = region_list.iter().position(|r| *r == region).unwrap_or(0);
        let ei = EPOCHS.iter().position(|(e, _, _)| *e == epoch).unwrap_or(0);
        let cell = cells.entry((ri, ei)).or_default();
        cell.0 += 1;
        cell.1 += share;
        if let (Some(lat), Some(lon)) = (s.lat, s.lon) {
            // Places within about half a degree are drawn as one.
            let key = ((lat * 2.0).round() as i32, (lon * 2.0).round() as i32, ei);
            let p = places.entry(key).or_insert((0.0, 0.0, ri, 0, 0.0, Vec::new()));
            p.0 += lat;
            p.1 += lon;
            p.3 += 1;
            p.4 += share;
            if p.5.len() < 3 && !p.5.contains(&s.group) {
                p.5.push(s.group.clone());
            }
        }
        if copies > 0 {
            let carrier = Carrier { id: s.id.clone(), group: s.group.clone(), country: s.country.clone(), year: year.round() as i32, copies };
            if first_any.as_ref().is_none_or(|f| carrier.year < f.year) {
                first_any = Some(carrier.clone());
            }
            if region == "iberia" && first_iberia.as_ref().is_none_or(|f| carrier.year < f.year) {
                first_iberia = Some(carrier);
            }
        }
    }
    let mut out = empty(true);
    for ((ri, ei), (n, sum)) in &cells {
        let freq = sum / *n as f64;
        let (low, high) = wilson(freq, *n as f64);
        out.cells.push(Cell { region: region_list[*ri].into(), epoch: EPOCHS[*ei].0.into(), n: *n, freq, low, high });
        out.total_n += n;
        if *ri == 0 {
            out.iberia_n += n;
            if *n >= 5 {
                out.iberia_epochs += 1;
                if out.common_from.is_none() && freq >= 0.1 {
                    out.common_from = Some(EPOCHS[*ei].0.into());
                }
            }
        }
    }
    let mut pl: Vec<((usize, i32, i32), Place)> = places
        .into_iter()
        .map(|((la, lo, ei), (lat, lon, ri, n, sum, groups))| {
            ((ei, la, lo), Place { lat: lat / n as f64, lon: lon / n as f64, region: region_list[ri].into(), epoch: EPOCHS[ei].0.into(), n, freq: sum / n as f64, groups })
        })
        .collect();
    pl.sort_by_key(|(k, _)| *k);
    out.places = pl.into_iter().map(|(_, p)| p).collect();
    out.first_iberia = first_iberia;
    out.first_any = first_any;
    out
}

fn empty(found: bool) -> AncientResult {
    AncientResult { found, cells: vec![], places: vec![], iberia_n: 0, total_n: 0, iberia_epochs: 0, first_iberia: None, first_any: None, common_from: None }
}

/// The AADR does not have the position.
pub fn not_found() -> AncientResult {
    empty(false)
}
