//! Ancestry by country and region with the Estonian Biocentre people (base
//! `estonian_biocentre`, see `dna_db::ebc`): about 2,100 people of some 200 populations, many
//! of the peoples the AADR Human Origins set lacks or has few of (Portugal, Germany, Sweden,
//! Slovakia, Slovenia, Greece by region, the peoples of Russia, the Caucasus, Central and
//! South Asia, Southeast Asia, Greenland).
//!
//! On their own they are a lopsided reference (almost nobody from Western Europe, Africa or
//! the Americas), so when the AADR Human Origins set is installed this reference is both
//! together: the AADR people with the Estonian Biocentre people added, the same person in both
//! counted once (compared by their genotypes, `dna_db::ebc::same_person`), at the positions
//! both read. Without it, the Estonian Biocentre people alone. Components, minimum people and
//! method are those of the reference by country (`ho`); the table `data/ebc_components.tsv`
//! adds the countries, regions and peoples of the new people.
//!
//! A position is used only where every component has someone with data: the Estonian
//! Biocentre sets were read on different arrays, and a component made only of people of a set
//! that does not read a position would otherwise get an invented frequency there.
//!
//! How precise it is (`examples/ebc_check.rs`, November 2026: 139 people of 47 groups taken out
//! of both references and read only at the positions of a 23andMe v3 chip): the own country
//! came first for 33 of them with the AADR alone and 41 with both (24 % -> 29 %). For the
//! people of the Estonian Biocentre, 15 % -> 24 % and their own country's mean share 10 % ->
//! 15 %; it grows most where it adds many people (Greece by region 4 -> 19 %, Estonia 3 ->
//! 22 %, Ethiopia 18 -> 40 %, India 25 -> 59 %, Laos 1 -> 32 %, Georgia, Armenia, Bosnia,
//! Montenegro). The new countries with few people (Portugal 10, Germany 14, Slovakia and
//! Slovenia 15, Sweden 32) are now on the map but still get only 1 to 7 %: as in `ho`, a
//! well-sampled neighbour predicts a person better than a small reference of their own
//! country. For the AADR people it changes little (18 -> 17 of 40 first; Greece 9 -> 17 %,
//! but Spain, Italy and Russia lose a few points): with both, only the positions both read
//! are used (about 37,000 instead of 64,000 with that chip). Hence the notes of the interface.

use crate::{complement, ho, AncestryError, DeducedOk, Gathered, RefReport, UserSites};
use dna_db::aadr_ho::{genotype, Ho, Person};
use dna_db::ebc::{same_person, Fingerprint, FINGERPRINT_SITES};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

pub const ID: &str = "estonian_biocentre";
const TABLE: &str = include_str!("../data/ebc_components.tsv");

/// The components of `ho` with those of the Estonian Biocentre people, and their rules.
pub fn table() -> &'static ho::Table {
    static T: std::sync::OnceLock<ho::Table> = std::sync::OnceLock::new();
    T.get_or_init(|| ho::parse(TABLE, Some(ho::table())))
}

/// What this reference is made of (field `ebc` of its report).
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Joint {
    /// Version of the AADR Human Origins set it was joined with; None = the Estonian Biocentre
    /// people alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aadr_version: Option<String>,
    /// People used in the components: of the AADR, and of the Estonian Biocentre not already in
    /// the AADR (each person once: the total is their sum).
    pub aadr_people: u32,
    pub ebc_people: u32,
    /// Estonian Biocentre people who are also in the AADR set (counted there).
    pub duplicates: u32,
    /// People of the Estonian Biocentre in each country (ISO), the most first.
    pub by_country: Vec<CountryPeople>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CountryPeople {
    pub code: String,
    pub people: u32,
}

/// A position of the reference: its alleles (those of the AADR when joined) and where each
/// base has it.
#[derive(Clone, Copy, Debug)]
struct JSite {
    pos: u32,
    reference: u8,
    alt: u8,
    aadr: Option<usize>,
    ebc: usize,
    /// The Estonian Biocentre counts the other allele.
    flip: bool,
}

/// Positions of one chromosome: those of the Estonian Biocentre, or with `aadr` those both
/// read with the same two alleles.
fn sites_of(ebc: &Ho, aadr: Option<&Ho>, chrom: u8) -> Vec<JSite> {
    let er = ebc.chrom_range(chrom);
    let Some(a) = aadr else {
        return er.map(|j| JSite { pos: ebc.sites[j].pos, reference: ebc.sites[j].reference, alt: ebc.sites[j].alt, aadr: None, ebc: j, flip: false }).collect();
    };
    let ar = a.chrom_range(chrom);
    let mut out = Vec::new();
    let (mut i, mut j) = (ar.start, er.start);
    while i < ar.end && j < er.end {
        let (x, y) = (a.sites[i], ebc.sites[j]);
        if x.pos < y.pos {
            i += 1;
            continue;
        }
        if y.pos < x.pos {
            j += 1;
            continue;
        }
        let flip = if (y.reference, y.alt) == (x.reference, x.alt) || (complement(y.reference), complement(y.alt)) == (x.reference, x.alt) {
            Some(false)
        } else if (y.alt, y.reference) == (x.reference, x.alt) || (complement(y.alt), complement(y.reference)) == (x.reference, x.alt) {
            Some(true)
        } else {
            None
        };
        if let Some(flip) = flip {
            out.push(JSite { pos: x.pos, reference: x.reference, alt: x.alt, aadr: Some(i), ebc: j, flip });
        }
        i += 1;
        j += 1;
    }
    out
}

/// Genotypes of every person of `ho` at the positions `idx` (sorted), flipped where asked:
/// one vector per person.
fn genotypes_at(ho: &Ho, idx: &[(usize, bool)]) -> std::io::Result<Vec<Vec<u8>>> {
    let n = ho.people.len();
    let mut out = vec![Vec::with_capacity(idx.len()); n];
    let only: Vec<usize> = idx.iter().map(|x| x.0).collect();
    let mut at = 0;
    ho.rows(&only, |_, row| {
        let flip = idx[at].1;
        at += 1;
        for (i, v) in out.iter_mut().enumerate() {
            let g = genotype(row, i);
            v.push(if g < 3 && flip { 2 - g } else { g });
        }
    })?;
    Ok(out)
}

/// The Estonian Biocentre people who are also in the AADR set, by their genotypes at some
/// positions both read: their index, and that of their AADR record.
fn duplicates(ebc: &Ho, aadr: &Ho, sites: &[JSite], threads: usize) -> std::io::Result<HashMap<usize, usize>> {
    let step = (sites.len() / FINGERPRINT_SITES).max(1);
    let probe: Vec<&JSite> = sites.iter().step_by(step).collect();
    let a_idx: Vec<(usize, bool)> = probe.iter().map(|s| (s.aadr.unwrap(), false)).collect();
    let e_idx: Vec<(usize, bool)> = probe.iter().map(|s| (s.ebc, s.flip)).collect();
    // Pseudo-haploid AADR people (one read per position) cannot match anybody's genotypes.
    let a_prints: Vec<Option<Fingerprint>> = genotypes_at(aadr, &a_idx)?.into_iter().zip(&aadr.people).map(|(g, p)| p.diploid.then(|| Fingerprint::new(g))).collect();
    let e_prints: Vec<Fingerprint> = genotypes_at(ebc, &e_idx)?.into_iter().map(Fingerprint::new).collect();
    let per = e_prints.len().div_ceil(threads.max(1)).max(1);
    let found: Vec<(usize, usize)> = std::thread::scope(|s| {
        let hs: Vec<_> = e_prints
            .chunks(per)
            .enumerate()
            .map(|(t, part)| {
                let a_prints = &a_prints;
                s.spawn(move || {
                    part.iter()
                        .enumerate()
                        .filter_map(|(k, e)| a_prints.iter().position(|a| a.as_ref().is_some_and(|a| same_person(e, a))).map(|i| (t * per + k, i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("duplicate search thread")).collect()
    });
    Ok(found.into_iter().collect())
}

/// The Estonian Biocentre people also in the AADR set: index -> index of their AADR record
/// (developer tools take both copies out).
pub fn duplicate_pairs(ebc: &Ho, aadr: &Ho, threads: usize) -> std::io::Result<HashMap<usize, usize>> {
    let sites: Vec<JSite> = (1..=22u8).flat_map(|c| sites_of(ebc, Some(aadr), c)).collect();
    duplicates(ebc, aadr, &sites, threads)
}

/// Against the installed Estonian Biocentre people (with the AADR Human Origins set if it is
/// installed too).
pub(crate) fn analyse(store: &dna_db::Store, user: &UserSites, ok: DeducedOk, threads: usize, opts: &ho::Options) -> Result<Option<RefReport>, AncestryError> {
    let io = |e: dna_db::aadr_ho::HoError| AncestryError::Io(std::io::Error::other(e.to_string()));
    let Some(ebc) = Ho::open(store, ID).map_err(io)? else { return Ok(None) };
    let aadr = Ho::open(store, "aadr_ho").map_err(io)?;
    let version = store.installed(ID).map(|i| i.version).unwrap_or_default();
    let aadr_version = aadr.as_ref().map(|_| store.installed("aadr_ho").map(|i| i.version).unwrap_or_default());
    Ok(Some(analyse_dataset(&ebc, aadr.as_ref().map(|a| (a, aadr_version.unwrap_or_default())), version, user, ok, &HashSet::new(), threads, opts)?))
}

/// The analysis against open datasets (the AADR one optional, with its version), leaving out
/// the people `exclude` (individual ids): developer tools check it with people taken out.
#[allow(clippy::too_many_arguments)]
pub fn analyse_dataset(
    ebc: &Ho,
    aadr: Option<(&Ho, String)>,
    version: String,
    user: &UserSites,
    ok: DeducedOk,
    exclude: &HashSet<String>,
    threads: usize,
    opts: &ho::Options,
) -> std::io::Result<RefReport> {
    let a = aadr.as_ref().map(|x| x.0);
    let sites: Vec<Vec<JSite>> = (1..=22u8).map(|c| sites_of(ebc, a, c)).collect();
    let dups = match a {
        Some(a) => duplicates(ebc, a, &sites.concat(), threads)?,
        None => HashMap::new(),
    };
    // A person taken out is taken out of both bases.
    let mut exclude = exclude.clone();
    if let Some(a) = a {
        for (&j, &i) in &dups {
            if exclude.contains(&ebc.people[j].individual_id) {
                exclude.insert(a.people[i].individual_id.clone());
            }
        }
    }
    // Everybody: the AADR people, then the Estonian Biocentre people not in the AADR.
    let n_aadr = a.map(|a| a.people.len()).unwrap_or(0);
    let mut people: Vec<Person> = a.map(|a| a.people.clone()).unwrap_or_default();
    let mut ebc_index: Vec<Option<usize>> = vec![None; ebc.people.len()];
    for (j, p) in ebc.people.iter().enumerate() {
        if !dups.contains_key(&j) {
            ebc_index[j] = Some(people.len());
            people.push(p.clone());
        }
    }
    let t = table();
    let m = ho::model_with(&people, &exclude, t, |i, p| if i < n_aadr { ho::table().place_of(p) } else { t.place_of(p) });
    let diploid: Vec<bool> = people.iter().map(|p| p.diploid).collect();
    let empty = Vec::new();
    let data = crate::per_chromosome(threads, &opts.cancel, |chrom| chromosome(ebc, a, &sites[chrom as usize - 1], chrom, user.get(&chrom).unwrap_or(&empty), ok, &m, &diploid, &ebc_index, opts))?;
    let mut report = ho::finish(ID, "ebc", version, &m, t, &data, threads, opts);
    // What it is made of.
    let used = |range: std::ops::Range<usize>| range.filter(|&i| m.unit_of[i].is_some()).count() as u32;
    let mut by: HashMap<String, u32> = HashMap::new();
    for i in n_aadr..people.len() {
        if let Some(u) = m.unit_of[i] {
            *by.entry(m.comps[m.units[u].comp].country.to_string()).or_default() += 1;
        }
    }
    let mut by_country: Vec<CountryPeople> = by.into_iter().map(|(code, people)| CountryPeople { code, people }).collect();
    by_country.sort_by(|x, y| y.people.cmp(&x.people).then(x.code.cmp(&y.code)));
    report.ebc = Some(Joint { aadr_version: aadr.map(|x| x.1), aadr_people: used(0..n_aadr), ebc_people: used(n_aadr..people.len()), duplicates: dups.len() as u32, by_country });
    Ok(report)
}

/// What the reference has at the positions used on one chromosome.
#[allow(clippy::too_many_arguments)]
fn chromosome(
    ebc: &Ho,
    aadr: Option<&Ho>,
    sites: &[JSite],
    chrom: u8,
    user: &[(u32, u8, u8, bool)],
    ok: DeducedOk,
    m: &ho::Model,
    diploid: &[bool],
    ebc_index: &[Option<usize>],
    opts: &ho::Options,
) -> std::io::Result<Gathered> {
    let mut out = Gathered::default();
    if sites.is_empty() {
        return Ok(out);
    }
    let user = crate::with_reference(user, chrom, opts.reference, sites.iter().map(|s| (s.pos, s.reference)));
    let chosen = crate::select(&user, opts.spacing, |pos| ok.is_some_and(|s| s.contains(chrom, pos)), |pos| {
        let k = sites.partition_point(|s| s.pos < pos);
        let s = sites.get(k)?;
        (s.pos == pos).then_some((k, s.reference, s.alt))
    });
    let nu = m.units.len();
    let nk = chosen.len();
    let mut alt = vec![0u16; nk * nu];
    let mut called = vec![0u16; nk * nu];
    let mut add = |at: usize, person: usize, x: u8| {
        let Some(u) = m.unit_of[person] else { return };
        if x == 3 {
            return;
        }
        let (a, c) = if diploid[person] { (x as u16, 2) } else { ((x / 2) as u16, 1) };
        alt[at * nu + u] += a;
        called[at * nu + u] += c;
    };
    if let Some(a) = aadr {
        let idx: Vec<usize> = chosen.iter().map(|c| sites[c.0].aadr.unwrap()).collect();
        let mut at = 0;
        a.rows(&idx, |_, row| {
            for i in 0..a.people.len() {
                add(at, i, genotype(row, i));
            }
            at += 1;
        })?;
    }
    // The Estonian Biocentre rows, in their own order (the same as the AADR's: both sorted).
    let idx: Vec<usize> = chosen.iter().map(|c| sites[c.0].ebc).collect();
    let mut at = 0;
    ebc.rows(&idx, |_, row| {
        let flip = sites[chosen[at].0].flip;
        for (j, person) in ebc_index.iter().enumerate() {
            let Some(person) = *person else { continue };
            let g = genotype(row, j);
            add(at, person, if g < 3 && flip { 2 - g } else { g });
        }
        at += 1;
    })?;
    // Only where every component has someone with data.
    let n_comps = m.comps.len();
    for (at, &(_, g, deduced)) in chosen.iter().enumerate() {
        let mut comp_called = vec![0u32; n_comps];
        for u in 0..nu {
            comp_called[m.units[u].comp] += called[at * nu + u] as u32;
        }
        if comp_called.contains(&0) {
            continue;
        }
        out.chrom.push(chrom);
        out.you.push(g);
        out.deduced.push(deduced);
        out.alt.extend_from_slice(&alt[at * nu..(at + 1) * nu]);
        out.called.extend_from_slice(&called[at * nu..(at + 1) * nu]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_adds_to_the_reference_by_country() {
        let t = table();
        let base = ho::table();
        assert!(t.defs.len() > base.defs.len());
        // The new countries and regions, with the places of the base kept.
        for code in ["PT", "DE", "SE", "XK", "GL", "AF", "FR_corsica", "IN_munda", "MY_borneo"] {
            assert!(t.def(code).is_some(), "{code}");
            assert!(base.def(code).is_none(), "{code} was already in ho_components.tsv");
        }
        assert_eq!(t.iso.get("Spain"), Some(&"ES"));
        assert_eq!(t.iso.get("Portugal"), Some(&"PT"));
        let mut codes: Vec<&str> = t.defs.iter().map(|d| d.code).collect();
        let n = codes.len();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), n, "repeated component");
        // Every place of the Estonian Biocentre table has a country, and its groups a component.
        for p in &dna_db::ebc::table().pops {
            let person = Person { individual_id: "x".into(), group: p.group.into(), country: p.country.into(), locality: p.locality.into(), diploid: true, ..Default::default() };
            let (c, _) = t.place_of(&person).unwrap_or_else(|| panic!("no component for {} ({})", p.group, p.country));
            assert!(t.def(c).is_some(), "{} -> unknown {c}", p.group);
            assert!(dna_core::world::world_region_of(p.country, Some(p.lat), Some(p.lon)).is_some(), "no world region for {}", p.country);
        }
    }

    #[test]
    fn groups_of_the_estonian_biocentre_go_to_their_component() {
        let t = table();
        let place = |group: &str, country: &str| t.place_of(&Person { group: group.into(), country: country.into(), ..Default::default() }).map(|x| x.0);
        assert_eq!(place("Portuguese", "Portugal"), Some("PT"));
        assert_eq!(place("Corsican", "France"), Some("FR_corsica"));
        assert_eq!(place("Russian_Kursk", "Russia"), Some("RU_west"));
        assert_eq!(place("Khakas", "Russia"), Some("RU_siberia"));
        assert_eq!(place("Jew_Sephardic", "Turkey"), Some("TR_jews"));
        assert_eq!(place("Abkhazian", "Abkhazia"), Some("GE_abkhazia"));
        assert_eq!(place("Kosovar", "Kosovo"), Some("XK"));
    }
}
