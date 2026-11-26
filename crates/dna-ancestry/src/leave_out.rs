//! Developer tool: the whole analysis of a person of 1000 Genomes with that person left out
//! of every reference it is in (used by `dna-testbench accuracy`, see docs/aciertos-origen.md).
//!
//! - 1000 Genomes: taken out of the counts of its population and, if it is one of the mixed
//!   Latin Americans, out of the people the Native American component is deduced from.
//! - AADR Human Origins and Estonian Biocentre: out of the people, by its individual id
//!   (the AADR Human Origins set has some 2,500 people of 1000 Genomes; the Estonian
//!   Biocentre people that are also in it go out with them).
//! - HGDP and SGDP have no people of 1000 Genomes: analysed as they are.
//!
//! Everything else is the analysis of the program (`analyse_cancellable`), with nothing
//! deduced by imputation.

use crate::{analyse_ref, analyse_reference, ebc, ho, per_chromosome, refs, select, AncestryError, AncestryReport, BaseUse, Cancel, Gathered, KgPeople, PopMeta, RefReport, UserSites, MIN_MAF, SPACING};
use dna_db::aadr_ho::Ho;
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use std::collections::HashSet;
use std::path::Path;

/// The references by country, opened once.
pub struct Opened {
    pub ho: Option<(Ho, String)>,
    pub ebc: Option<(Ho, String)>,
}

impl Opened {
    pub fn open(store: &Store) -> std::io::Result<Opened> {
        let io = |e: dna_db::aadr_ho::HoError| std::io::Error::other(e.to_string());
        let version = |id: &str| store.installed(id).map(|i| i.version).unwrap_or_default();
        let ho = Ho::open(store, "aadr_ho").map_err(io)?.map(|h| (h, version("aadr_ho")));
        let ebc = Ho::open(store, ebc::ID).map_err(io)?.map(|h| (h, version(ebc::ID)));
        Ok(Opened { ho, ebc })
    }
}

/// One chromosome of 1000 Genomes as `kg_chromosome` gathers it, without the person `out`
/// (index in the panel order).
fn kg_chromosome_without(dir: &Path, chrom: u8, user: &[(u32, u8, u8, bool)], people: &KgPeople, n_pops: usize, out: usize) -> std::io::Result<Gathered> {
    let mut g = Gathered::default();
    if !Panel::path(dir, chrom).exists() {
        return Ok(g);
    }
    let mut panel = Panel::open(dir, chrom)?;
    if panel.n_haps != 2 * people.pop.len() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the imputation panel does not have the 2,504 people of 1000 Genomes"));
    }
    let sites = &panel.sites;
    let chosen = select(user, SPACING, |_| false, |pos| {
        let k = sites.partition_point(|s| s.pos < pos);
        let s = sites.get(k)?;
        if s.pos != pos || sites.get(k + 1).is_some_and(|x| x.pos == pos) || crate::complement(s.reference) == s.alt || !(MIN_MAF..=1.0 - MIN_MAF).contains(&s.af) {
            return None;
        }
        Some((k, s.reference, s.alt))
    });
    for (k, you, deduced) in chosen {
        let bits = panel.site_bits(k)?;
        let mut alt = vec![0u16; n_pops];
        let mut called = vec![0u16; n_pops];
        for (i, &p) in people.pop.iter().enumerate() {
            if i == out {
                continue;
            }
            let x = bit(bits, 2 * i) as u8 + bit(bits, 2 * i + 1) as u8;
            alt[p] += x as u16;
            called[p] += 2;
            if people.mixed[i] {
                g.mixed.push(x);
            }
        }
        g.chrom.push(chrom);
        g.you.push(you);
        g.deduced.push(deduced);
        g.alt.extend(alt);
        g.called.extend(called);
    }
    Ok(g)
}

/// 1000 Genomes without the person `out`, as `analyse_kg` analyses it.
fn kg_without(store: &Store, user: &UserSites, out: usize, threads: usize) -> Result<Option<RefReport>, AncestryError> {
    if !store.is_current("imputation_panel") {
        return Ok(None);
    }
    let dir = store.panel_dir("imputation_panel");
    let codes: Vec<&str> = refs::KG_PLACES.iter().map(|p| p.0).collect();
    let list = refs::kg_people();
    let people = KgPeople {
        pop: list.iter().map(|c| codes.iter().position(|x| x == c).expect("known 1000 Genomes population")).collect(),
        mixed: list.iter().map(|c| refs::KG_MIXED.contains(c)).collect(),
    };
    let empty = Vec::new();
    let cancel = Cancel::default();
    let data = per_chromosome(threads, &cancel, |chrom| kg_chromosome_without(&dir, chrom, user.get(&chrom).unwrap_or(&empty), &people, codes.len(), out))?;
    let pops: Vec<PopMeta> = refs::KG_PLACES
        .iter()
        .enumerate()
        .map(|(i, (code, lat, lon, continent))| PopMeta {
            code: code.to_string(),
            region: continent.to_string(),
            continent,
            lat: Some(*lat),
            lon: Some(*lon),
            samples: people.pop.iter().enumerate().filter(|&(j, &p)| p == i && j != out).count() as u32,
            mixed: refs::KG_MIXED.contains(code) || ["ASW", "ACB"].contains(code),
        })
        .collect();
    let version = store.installed("imputation_panel").map(|i| i.version).unwrap_or_default();
    Ok(Some(analyse_reference("imputation_panel", "kg", version, refs::KG, &pops, &data, Some((refs::KG_FREE, refs::KG_MIXED)), threads, &cancel)))
}

/// The analysis of the genotypes `user` (GRCh37, read, nothing deduced) of the 1000 Genomes
/// person `index` (panel order) whose individual id is `sample`, left out of every reference.
pub fn analyse_kg_person(store: &Store, opened: &Opened, user: &UserSites, index: usize, sample: &str, threads: usize) -> Result<AncestryReport, AncestryError> {
    let cancel = Cancel::default();
    let opts = ho::Options::default();
    let exclude: HashSet<String> = [sample.to_string()].into_iter().collect();
    let mut references = Vec::new();
    if let Some(r) = kg_without(store, user, index, threads)? {
        references.push(r);
    }
    for (id, defs) in [("hgdp", refs::HGDP), ("sgdp", refs::SGDP)] {
        if let Some(r) = analyse_ref(store, id, id, defs, user, None, None, threads, &cancel)? {
            references.push(r);
        }
    }
    if let Some((h, v)) = &opened.ho {
        references.push(ho::analyse_dataset(h, v.clone(), user, None, &exclude, threads, &opts)?);
    }
    if let Some((e, v)) = &opened.ebc {
        let aadr = opened.ho.as_ref().map(|(h, hv)| (h, hv.clone()));
        references.push(ebc::analyse_dataset(e, aadr, v.clone(), user, None, &exclude, threads, &opts)?);
    }
    let bases_used = references.iter().map(|r| BaseUse { id: r.id.into(), version: r.version.clone() }).collect();
    Ok(AncestryReport { bases_used, build: dna_core::Build::GRCh37, sex: dna_core::Sex::Unknown, chip: true, imputed_positions: 0, references })
}
