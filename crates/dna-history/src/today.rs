//! How common each allele is today, by world region: from the populations of 1000 Genomes
//! (its phased genotypes, the imputation panel), of HGDP and of SGDP, each placed in a region
//! of `dna_core::world` by `data/today_populations.tsv`, and from the continents of the
//! 1000 Genomes sites table when the phased genotypes are not installed.
//!
//! A region takes its value from ONE source, the one with most people there (HGDP and SGDP
//! share people, so they are never added up); every population stays in the report with its
//! own frequency.

use crate::variants::VariantDef;
use dna_db::Store;
use serde::Serialize;
use std::collections::BTreeMap;

const POPULATIONS: &str = include_str!("../data/today_populations.tsv");

/// The sources, in the order they are tried and shown.
pub const SOURCES: [&str; 3] = ["imputation_panel", "hgdp", "sgdp"];
/// The 1000 Genomes sites table (continents only).
pub const SITES: &str = "thousand_genomes";

/// Region of a population of a source, or None (admixed populations, unknown codes).
pub fn region_of(source: &str, code: &str) -> Option<&'static str> {
    POPULATIONS.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let c: Vec<&'static str> = l.split('\t').collect();
        (c.len() == 3 && c[0] == source && c[1] == code).then_some(c[2])
    })
}

/// One present-day population at one variant.
#[derive(Clone, Debug, Serialize)]
pub struct TodayPop {
    /// Base it comes from: imputation_panel (1000 Genomes), hgdp or sgdp.
    pub source: String,
    pub code: String,
    pub region: Option<String>,
    /// Frequency of the allele whose history is told (0-1).
    pub freq: f64,
    /// People with data.
    pub people: u32,
}

/// The value of a region (or of the world, `crate::ancient::WORLD`) today.
#[derive(Clone, Debug, Serialize)]
pub struct TodayRegion {
    pub region: String,
    /// imputation_panel, hgdp, sgdp, or thousand_genomes (a continent of the sites table).
    pub source: String,
    pub freq: f64,
    /// People and populations behind it (None for a continent of the sites table).
    pub people: Option<u32>,
    pub pops: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Today {
    /// 1000 Genomes sites: all, East Asia, Americas, Africa, Europe, South Asia.
    pub continents: Option<Vec<(String, f64)>>,
    /// Every population of every installed source.
    pub pops: Vec<TodayPop>,
    /// Every region with a value, then the world.
    pub by_region: Vec<TodayRegion>,
}

/// Allele copies and alleles with data of one population.
#[derive(Clone, Debug)]
struct Count {
    source: &'static str,
    code: String,
    copies: u32,
    alleles: u32,
}

/// Continent of the 1000 Genomes sites table used for a region when nothing better exists.
fn continent_of(region: &str) -> Option<&'static str> {
    Some(match region {
        "iberia" | "british_isles" | "west_central_europe" | "north_europe" | "italy" | "balkans" | "east_europe" => "EUR",
        "south_asia" => "SAS",
        "east_asia" | "southeast_asia" => "EAS",
        "west_central_africa" | "east_africa" | "southern_africa" => "AFR",
        "central_south_america" => "AMR",
        _ => return None,
    })
}

/// Counts in the phased 1000 Genomes genotypes, per variant id and population.
fn panel_counts(store: &Store, list: &[&VariantDef]) -> BTreeMap<String, Vec<Count>> {
    let mut out = BTreeMap::new();
    if !store.is_current("imputation_panel") {
        return out;
    }
    let people = dna_archaic::reference::sample_pops();
    let mut codes: Vec<&str> = people.clone();
    codes.sort_unstable();
    codes.dedup();
    let dir = store.panel_dir("imputation_panel");
    let mut by_chrom: BTreeMap<u8, Vec<&VariantDef>> = BTreeMap::new();
    for v in list {
        by_chrom.entry(v.snp.chrom).or_default().push(v);
    }
    for (chrom, vs) in by_chrom {
        let Ok(mut panel) = dna_db::panel::Panel::open(&dir, chrom) else { continue };
        if panel.n_haps != people.len() * 2 {
            return BTreeMap::new();
        }
        for v in vs {
            let (Some(r), Some(a)) = (dna_db::postable::base_code(&v.snp.reference.to_string()), dna_db::postable::base_code(&v.snp.alt.to_string())) else { continue };
            let from = panel.sites.partition_point(|s| s.pos < v.snp.pos37);
            let Some(j) = (from..panel.sites.len()).take_while(|&j| panel.sites[j].pos == v.snp.pos37).find(|&j| panel.sites[j].reference == r && panel.sites[j].alt == a) else { continue };
            let Ok(bits) = panel.site_bits(j) else { continue };
            let mut alt: BTreeMap<&str, (u32, u32)> = codes.iter().map(|c| (*c, (0, 0))).collect();
            for (s, pop) in people.iter().enumerate() {
                let e = alt.get_mut(pop).expect("population listed above");
                for h in [2 * s, 2 * s + 1] {
                    e.1 += 1;
                    e.0 += dna_db::panel::bit(bits, h) as u32;
                }
            }
            let row = alt
                .into_iter()
                .map(|(code, (alt, haps))| Count { source: "imputation_panel", code: code.to_string(), copies: if v.allele == v.snp.alt { alt } else { haps - alt }, alleles: haps })
                .collect();
            out.insert(v.id.clone(), row);
        }
    }
    out
}

/// Counts in a population reference of the Ancestry section (HGDP, SGDP). It keeps only common
/// sites that are not A/T or C/G, so some variants are missing.
fn reference_counts(store: &Store, id: &'static str, list: &[&VariantDef]) -> BTreeMap<String, Vec<Count>> {
    let mut out = BTreeMap::new();
    if !store.is_current(id) {
        return out;
    }
    let dir = store.panel_dir(id);
    let Ok(meta) = dna_db::ancref::read_meta(&dir) else { return out };
    let mut by_chrom: BTreeMap<u8, Vec<&VariantDef>> = BTreeMap::new();
    for v in list {
        by_chrom.entry(v.snp.chrom).or_default().push(v);
    }
    for (chrom, vs) in by_chrom {
        if !dna_db::ancref::chrom_path(&dir, chrom).exists() {
            continue;
        }
        let Ok(mut r) = dna_db::ancref::Reader::open(&dir, chrom) else { continue };
        if r.n_pops != meta.pops.len() {
            return BTreeMap::new();
        }
        for v in vs {
            let (Some(rc), Some(ac)) = (dna_db::postable::base_code(&v.snp.reference.to_string()), dna_db::postable::base_code(&v.snp.alt.to_string())) else { continue };
            let k = r.sites.partition_point(|s| s.pos < v.snp.pos37);
            let Some(s) = r.sites.get(k).copied() else { continue };
            if s.pos != v.snp.pos37 || s.reference != rc || s.alt != ac {
                continue;
            }
            let Ok((alt, called)) = r.counts(k) else { continue };
            let row = meta
                .pops
                .iter()
                .enumerate()
                .map(|(p, info)| {
                    let alleles = called.map(|c| c[p] as u32).unwrap_or(2 * info.samples);
                    let a = alt[p] as u32;
                    Count { source: id, code: info.code.clone(), copies: if v.allele == v.snp.alt { a } else { alleles.saturating_sub(a) }, alleles }
                })
                .filter(|c| c.alleles > 0)
                .collect();
            out.insert(v.id.clone(), row);
        }
    }
    out
}

/// Every source at every variant: per variant id, its populations.
pub struct Sources {
    counts: BTreeMap<String, Vec<Count>>,
}

impl Sources {
    pub fn read(store: &Store, list: &[&VariantDef]) -> Sources {
        let mut counts: BTreeMap<String, Vec<Count>> = BTreeMap::new();
        for part in [panel_counts(store, list), reference_counts(store, "hgdp", list), reference_counts(store, "sgdp", list)] {
            for (v, row) in part {
                counts.entry(v).or_default().extend(row);
            }
        }
        Sources { counts }
    }

    /// Some source has this variant.
    pub fn has(&self, variant: &str) -> bool {
        self.counts.contains_key(variant)
    }

    /// The report of one variant; `continents` from the 1000 Genomes sites table.
    pub fn today(&self, variant: &str, continents: Option<Vec<(String, f64)>>) -> Option<Today> {
        let counts = self.counts.get(variant).map(Vec::as_slice).unwrap_or(&[]);
        if counts.is_empty() && continents.is_none() {
            return None;
        }
        let regions: Vec<Option<&'static str>> = counts.iter().map(|c| region_of(c.source, &c.code)).collect();
        let pops: Vec<TodayPop> = counts
            .iter()
            .zip(&regions)
            .map(|(c, r)| TodayPop { source: c.source.into(), code: c.code.clone(), region: r.map(String::from), freq: c.copies as f64 / c.alleles as f64, people: c.alleles.div_ceil(2) })
            .collect();
        let mut by_region = Vec::new();
        for region in crate::ancient::region_ids() {
            // The source with most people in the region.
            let best = SOURCES
                .iter()
                .map(|src| {
                    let here: Vec<&Count> = counts.iter().zip(&regions).filter(|(c, r)| c.source == *src && **r == Some(region)).map(|(c, _)| c).collect();
                    (*src, here)
                })
                .filter(|(_, here)| !here.is_empty())
                .max_by_key(|(_, here)| here.iter().map(|c| c.alleles).sum::<u32>());
            if let Some((src, here)) = best {
                let (copies, alleles) = here.iter().fold((0, 0), |(a, b), c| (a + c.copies, b + c.alleles));
                by_region.push(TodayRegion { region: region.into(), source: src.into(), freq: copies as f64 / alleles as f64, people: Some(alleles.div_ceil(2)), pops: here.iter().map(|c| c.code.clone()).collect() });
            } else if let Some((cont, (_, f))) = continent_of(region).zip(continents.as_ref()).and_then(|(cont, list)| Some((cont, list.iter().find(|(c, _)| c == cont)?))) {
                by_region.push(TodayRegion { region: region.into(), source: SITES.into(), freq: *f, people: None, pops: vec![cont.into()] });
            }
        }
        // The world: every person of 1000 Genomes (the source that samples all continents).
        let kg: Vec<&Count> = counts.iter().filter(|c| c.source == "imputation_panel").collect();
        if !kg.is_empty() {
            let (copies, alleles) = kg.iter().fold((0, 0), |(a, b), c| (a + c.copies, b + c.alleles));
            by_region.push(TodayRegion { region: crate::ancient::WORLD.into(), source: "imputation_panel".into(), freq: copies as f64 / alleles as f64, people: Some(alleles.div_ceil(2)), pops: vec![] });
        } else if let Some((_, f)) = continents.as_ref().and_then(|l| l.iter().find(|(c, _)| c == "ALL")) {
            by_region.push(TodayRegion { region: crate::ancient::WORLD.into(), source: SITES.into(), freq: *f, people: None, pops: vec!["ALL".into()] });
        }
        Some(Today { continents, pops, by_region })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_population_has_a_known_region() {
        let mut seen = std::collections::HashSet::new();
        for l in POPULATIONS.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let c: Vec<&str> = l.split('\t').collect();
            assert_eq!(c.len(), 3, "{l}");
            assert!(SOURCES.contains(&c[0]), "{l}");
            assert!(dna_core::world::world_region(c[2]).is_some(), "{l}");
            assert!(seen.insert((c[0], c[1])), "twice: {l}");
        }
        // Every 1000 Genomes population but the two admixed ones.
        for p in dna_archaic::reference::sample_pops() {
            assert_eq!(region_of("imputation_panel", p).is_none(), ["ASW", "ACB"].contains(&p), "{p}");
        }
        assert_eq!(region_of("hgdp", "Basque"), Some("iberia"));
        assert_eq!(region_of("sgdp", "Druze"), Some("near_east"));
    }

    #[test]
    fn one_source_per_region() {
        let c = |source: &'static str, code: &str, copies: u32, alleles: u32| Count { source, code: code.into(), copies, alleles };
        let mut counts = BTreeMap::new();
        counts.insert(
            "x".to_string(),
            vec![c("imputation_panel", "IBS", 50, 200), c("hgdp", "Basque", 40, 40), c("hgdp", "Druze", 10, 80), c("sgdp", "Druze", 4, 4), c("imputation_panel", "ASW", 0, 100)],
        );
        let s = Sources { counts };
        let t = s.today("x", Some(vec![("ALL".into(), 0.3), ("EUR".into(), 0.6), ("EAS".into(), 0.1)])).unwrap();
        let reg = |r: &str| t.by_region.iter().find(|x| x.region == r).unwrap();
        // 1000 Genomes has more people in Iberia than HGDP: it alone gives the value.
        assert_eq!((reg("iberia").source.as_str(), reg("iberia").freq, reg("iberia").people), ("imputation_panel", 0.25, Some(100)));
        assert_eq!((reg("near_east").source.as_str(), reg("near_east").freq), ("hgdp", 0.125));
        // No population there: the continent of the sites table.
        assert_eq!((reg("italy").source.as_str(), reg("italy").freq, reg("italy").people), (SITES, 0.6, None));
        assert!(t.by_region.iter().all(|x| x.region != "caucasus"));
        // The world: all of 1000 Genomes, also the admixed populations.
        assert_eq!(reg("world").freq, 50.0 / 300.0);
        assert_eq!(t.pops.len(), 5);
        assert!(t.pops.iter().find(|p| p.code == "ASW").unwrap().region.is_none());
    }
}
