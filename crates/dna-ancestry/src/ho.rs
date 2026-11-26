//! Ancestry by country and region, against the present-day people of the AADR Human Origins
//! set (base `aadr_ho`): about 6,800 people of some 100 countries.
//!
//! Its components are countries, and inside some countries regions (Catalonia, Sicily,
//! Orkney…) or peoples living among others (Druze, Moroccan Jews, the Kalash…), as the table
//! `data/ho_components.tsv` says from each person's AADR group and locality. The method is the
//! one of the other references (supervised mixture with fixed frequencies, jackknife over
//! chromosomes), with the shares of each country added up, and their uncertainty, by the same
//! jackknife.
//!
//! Minimum people: a component's allele frequencies come from its people, and with n people
//! each frequency has a standard error of about 0.5 / sqrt(2n); the true differences between
//! neighbouring European countries are a few hundredths. Under 5 people (0.16) a component
//! says more about those people than about their country: left out. A region of a country
//! needs 10 (0.11), and below that its people count for the whole country; a people living
//! among others is never mixed into the country (it would change its frequencies), so it is
//! kept from 5 people. Components under 10 people are at most "doubtful" (as elsewhere).
//!
//! With a hundred and fifty components the fit runs in two steps (`admix::estimate_jackknife`
//! with `prune`): a rough fit on all of them (EM), then the exact fit and the jackknife (Newton)
//! on those of 0.2 % or more (a few seconds).
//!
//! How precise it is (checked with people of the AADR taken out of the reference and read only
//! at the positions of a 23andMe chip, `examples/ho_check.rs`): the person's own country comes
//! first for Spaniards, Italians, Britons, Russians, Finns and people from outside Europe, but
//! with a third to a half of the genome for Europeans (the rest goes to neighbours); a French,
//! Greek or Turkish person is spread among their neighbours (a population between others fits as a
//! mixture of them), and a well-sampled neighbour (Tuscany, 116 people) predicts a person
//! better than a small reference of their own country (Greece, 21). Two remedies were tried
//! and dropped: taking into account how uncertain each frequency is (no change) and pulling
//! small components towards their area (somewhat better, but several times slower and with
//! unstable intervals). Hence the warnings in the interface and the totals by area.

use crate::{admix, AncestryError, Component, DeducedOk, Gathered, PopMeta, Reliability, RefReport, UserSites};
use dna_db::aadr_ho::{genotype, Ho, Person};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Fewer people than this: a country (or a people) is left out.
pub const MIN_COUNTRY: u32 = 5;
/// Fewer people than this: a region of a country counts for the whole country.
pub const MIN_AREA: u32 = 10;

const TABLE: &str = include_str!("../data/ho_components.tsv");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Country,
    Area,
    People,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Country => "country",
            Kind::Area => "area",
            Kind::People => "people",
        }
    }
}

/// A component of the table.
#[derive(Clone, Debug)]
pub struct Def {
    pub code: &'static str,
    /// ISO 3166-1 alpha-2 code of its country.
    pub country: &'static str,
    pub continent: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
struct Rule {
    country: &'static str,
    group: &'static str,
    locality: Option<&'static str>,
    /// Component code; None = left out.
    target: Option<&'static str>,
    place: Option<(f64, f64)>,
}

pub struct Table {
    /// AADR place name -> ISO code.
    pub(crate) iso: HashMap<&'static str, &'static str>,
    /// ISO code -> the name of its country: of the place names with the code (Abkhazia and
    /// Georgia are both GE), the last one of the table, not whichever a map gives first.
    pub(crate) country_name: HashMap<&'static str, &'static str>,
    pub defs: Vec<Def>,
    rules: Vec<Rule>,
}

/// `*` matches any run of characters; case-sensitive (AADR labels).
fn glob(pat: &str, s: &str) -> bool {
    let parts: Vec<&str> = pat.split('*').collect();
    if parts.len() == 1 {
        return pat == s;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !s.starts_with(first) || !s[first.len()..].ends_with(last) || s.len() < first.len() + last.len() {
        return false;
    }
    let mut rest = &s[first.len()..s.len() - last.len()];
    for p in &parts[1..parts.len() - 1] {
        match rest.find(p) {
            Some(i) => rest = &rest[i + p.len()..],
            None => return false,
        }
    }
    true
}

pub fn table() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(|| parse(TABLE, None))
}

/// A table in the format of `ho_components.tsv`. With `base`, it starts with the places and
/// components of `base` (not its rules), so that it can add countries, regions and the rules
/// of other people (the Estonian Biocentre, `ebc`).
pub(crate) fn parse(text: &'static str, base: Option<&Table>) -> Table {
    {
        let mut iso = base.map(|b| b.iso.clone()).unwrap_or_default();
        let mut country_name = base.map(|b| b.country_name.clone()).unwrap_or_default();
        let mut defs: Vec<Def> = base.map(|b| b.defs.clone()).unwrap_or_default();
        let mut rules = Vec::new();
        let num = |s: &str| -> f64 { s.trim().parse().unwrap_or_else(|_| panic!("ho_components.tsv: number {s}")) };
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let c: Vec<&'static str> = line.split('\t').collect();
            match c.as_slice() {
                ["iso", name, code] => {
                    iso.insert(*name, *code);
                    country_name.insert(*code, *name);
                }
                ["country", code, continent, lat, lon] => defs.push(Def { code, country: code, continent, lat: num(lat), lon: num(lon), kind: Kind::Country }),
                ["region", code, country, lat, lon, continent, kind] => {
                    let parent = defs.iter().find(|d| d.code == *country).unwrap_or_else(|| panic!("ho_components.tsv: region {code} before its country"));
                    defs.push(Def {
                        code,
                        country,
                        continent: if *continent == "-" { parent.continent } else { continent },
                        lat: num(lat),
                        lon: num(lon),
                        kind: if *kind == "people" { Kind::People } else { Kind::Area },
                    })
                }
                ["group", country, group, locality, target, rest @ ..] => rules.push(Rule {
                    country,
                    group,
                    locality: (*locality != "*").then_some(*locality),
                    target: (*target != "-").then_some(*target),
                    place: match rest {
                        [lat, lon] => Some((num(lat), num(lon))),
                        _ => None,
                    },
                }),
                _ => panic!("ho_components.tsv: bad line {line}"),
            }
        }
        Table { iso, country_name, defs, rules }
    }
}

/// ISO code of a place named as the AADR does ("Spain").
pub fn table_iso(name: &str) -> Option<&'static str> {
    table().iso.get(name).copied()
}

impl Table {
    /// ISO code of a place named as the AADR does.
    pub fn iso_of(&self, name: &str) -> Option<&'static str> {
        self.iso.get(name).copied()
    }

    pub fn def(&self, code: &str) -> Option<&Def> {
        self.defs.iter().find(|d| d.code == code)
    }

    /// Component (code) of a person and where its dot goes; None = not used.
    pub(crate) fn place_of(&self, p: &Person) -> Option<(&'static str, Option<(f64, f64)>)> {
        let loc = p.locality.to_ascii_lowercase();
        for r in &self.rules {
            if (r.country == "*" || r.country == p.country) && glob(r.group, &p.group) && r.locality.is_none_or(|l| loc.contains(&l.to_ascii_lowercase())) {
                return r.target.map(|t| (t, r.place));
            }
        }
        self.iso.get(p.country.as_str()).map(|c| (*c, None))
    }
}

/// A group of people of one component (the "populations" of this reference): an AADR group,
/// or the part of it in one region.
#[derive(Clone, Debug)]
pub struct Unit {
    /// `<group>@<component>`.
    pub code: String,
    pub group: String,
    pub comp: usize,
    pub country_name: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub samples: u32,
}

/// A country or people left out for having too few people.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FewPeople {
    pub code: String,
    pub country: String,
    pub people: u32,
}

/// Who goes where.
pub struct Model {
    pub comps: Vec<&'static Def>,
    pub units: Vec<Unit>,
    /// Unit of each person (in the dataset order); None = not used.
    pub unit_of: Vec<Option<usize>>,
    pub few: Vec<FewPeople>,
}

/// Group the people (leaving out `exclude`, individual ids) into components and units.
pub fn model(people: &[Person], exclude: &HashSet<String>) -> Model {
    let t = table();
    model_with(people, exclude, t, |_, p| t.place_of(p))
}

/// The same with the components of `t` and the place of each person (by its index) given by
/// `place` (the reference with the Estonian Biocentre places its people with its own rules).
pub fn model_with(people: &[Person], exclude: &HashSet<String>, t: &'static Table, place: impl Fn(usize, &Person) -> Option<(&'static str, Option<(f64, f64)>)>) -> Model {
    let mut target: Vec<Option<(&'static str, Option<(f64, f64)>)>> = people
        .iter()
        .enumerate()
        .map(|(i, p)| if exclude.contains(&p.individual_id) { None } else { place(i, p).filter(|(c, _)| t.def(c).is_some()) })
        .collect();
    let count = |target: &[Option<(&'static str, Option<(f64, f64)>)>]| {
        let mut n: HashMap<&'static str, u32> = HashMap::new();
        for (c, _) in target.iter().flatten() {
            *n.entry(c).or_default() += 1;
        }
        n
    };
    // Small regions back into their country.
    let n = count(&target);
    for x in target.iter_mut().flatten() {
        let d = t.def(x.0).unwrap();
        if d.kind == Kind::Area && n[x.0] < MIN_AREA {
            x.0 = d.country;
        }
    }
    // Countries and peoples with too few people, out.
    let n = count(&target);
    let mut few: Vec<FewPeople> = n.iter().filter(|x| *x.1 < MIN_COUNTRY).map(|(c, k)| FewPeople { code: c.to_string(), country: t.def(c).unwrap().country.to_string(), people: *k }).collect();
    few.sort_by(|a, b| a.code.cmp(&b.code));
    for x in target.iter_mut() {
        if x.is_some_and(|(c, _)| n[c] < MIN_COUNTRY) {
            *x = None;
        }
    }
    // Components in the order of the table; units in order of first appearance.
    let used: HashSet<&str> = target.iter().flatten().map(|x| x.0).collect();
    let comps: Vec<&'static Def> = t.defs.iter().filter(|d| used.contains(d.code)).collect();
    let mut units: Vec<Unit> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut coords: Vec<(Vec<f64>, Vec<f64>, Option<(f64, f64)>)> = Vec::new();
    let mut unit_of = vec![None; people.len()];
    for (i, (p, x)) in people.iter().zip(&target).enumerate() {
        let Some((c, place)) = x else { continue };
        let ci = comps.iter().position(|d| d.code == *c).unwrap();
        let code = format!("{}@{}", p.group, c);
        let u = *index.entry(code.clone()).or_insert_with(|| {
            units.push(Unit { code, group: p.group.clone(), comp: ci, country_name: p.country.clone(), lat: None, lon: None, samples: 0 });
            coords.push((Vec::new(), Vec::new(), *place));
            units.len() - 1
        });
        units[u].samples += 1;
        if let (Some(la), Some(lo)) = (p.lat, p.lon) {
            coords[u].0.push(la);
            coords[u].1.push(lo);
        }
        unit_of[i] = Some(u);
    }
    for (u, (la, lo, place)) in units.iter_mut().zip(coords) {
        let d = comps[u.comp];
        let (lat, lon) = place.unwrap_or_else(|| if la.is_empty() { (d.lat, d.lon) } else { (la.iter().sum::<f64>() / la.len() as f64, lo.iter().sum::<f64>() / lo.len() as f64) });
        u.lat = Some(lat);
        u.lon = Some(lon);
    }
    Model { comps, units, unit_of, few }
}

/// Your share of one country: its components added up.
#[derive(Clone, Debug, Serialize)]
pub struct CountryShare {
    /// ISO 3166-1 alpha-2.
    pub code: String,
    pub continent: &'static str,
    /// Its components (codes), the country's own first.
    pub components: Vec<String>,
    pub samples: u32,
    pub share: f64,
    pub se: f64,
    pub low: f64,
    pub high: f64,
    pub lat: f64,
    pub lon: f64,
    pub reliability: Reliability,
    pub reasons: Vec<&'static str>,
}

/// What the reference has at the positions used on one chromosome.
fn chromosome(ho: &Ho, chrom: u8, user: &[(u32, u8, u8, bool)], ok: DeducedOk, m: &Model, diploid: &[bool], opts: &Options) -> std::io::Result<Gathered> {
    let mut out = Gathered::default();
    let range = ho.chrom_range(chrom);
    if range.is_empty() {
        return Ok(out);
    }
    let sites = &ho.sites[range.clone()];
    let user = crate::with_reference(user, chrom, opts.reference, sites.iter().map(|s| (s.pos, s.reference)));
    let chosen = crate::select(&user, opts.spacing, |pos| ok.is_some_and(|s| s.contains(chrom, pos)), |pos| {
        let k = sites.partition_point(|s| s.pos < pos);
        let s = sites.get(k)?;
        (s.pos == pos).then_some((range.start + k, s.reference, s.alt))
    });
    let nu = m.units.len();
    let idx: Vec<usize> = chosen.iter().map(|c| c.0).collect();
    let mut at = 0;
    ho.rows(&idx, |_, row| {
        let (_, g, deduced) = chosen[at];
        at += 1;
        let mut alt = vec![0u16; nu];
        let mut called = vec![0u16; nu];
        for (i, u) in m.unit_of.iter().enumerate() {
            let Some(u) = *u else { continue };
            let x = genotype(row, i);
            if x == 3 {
                continue;
            }
            if diploid[i] {
                alt[u] += x as u16;
                called[u] += 2;
            } else {
                alt[u] += (x / 2) as u16;
                called[u] += 1;
            }
        }
        out.chrom.push(chrom);
        out.you.push(g);
        out.deduced.push(deduced);
        out.alt.extend(alt);
        out.called.extend(called);
    })?;
    Ok(out)
}

/// How the analysis is made (developer tools try others).
#[derive(Clone)]
pub struct Options<'a> {
    /// Minimum distance between two positions used.
    pub spacing: u32,
    /// Asked to stop (what comes out then means nothing: the caller gives up).
    pub cancel: crate::Cancel,
    /// For a file that lists only its differences, where a position it does not list is the
    /// reference (`crate::with_reference`).
    pub reference: crate::Fill<'a>,
}

impl std::fmt::Debug for Options<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Options").field("spacing", &self.spacing).field("cancel", &self.cancel).field("reference", &self.reference.is_some()).finish()
    }
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { spacing: crate::SPACING, cancel: crate::Cancel::default(), reference: None }
    }
}

/// Against the installed AADR Human Origins people.
pub(crate) fn analyse(store: &dna_db::Store, user: &UserSites, ok: DeducedOk, threads: usize, opts: &Options) -> Result<Option<RefReport>, AncestryError> {
    let Some(ho) = Ho::open(store, "aadr_ho").map_err(|e| AncestryError::Io(std::io::Error::other(e.to_string())))? else { return Ok(None) };
    let version = store.installed("aadr_ho").map(|i| i.version).unwrap_or_default();
    Ok(Some(analyse_dataset(&ho, version, user, ok, &HashSet::new(), threads, opts)?))
}

/// The analysis against an open dataset, leaving out the people `exclude` (individual ids):
/// developer tools check it with people taken out of the reference.
pub fn analyse_dataset(ho: &Ho, version: String, user: &UserSites, ok: DeducedOk, exclude: &HashSet<String>, threads: usize, opts: &Options) -> std::io::Result<RefReport> {
    let m = model(&ho.people, exclude);
    let diploid: Vec<bool> = ho.people.iter().map(|p| p.diploid).collect();
    let empty = Vec::new();
    let data = crate::per_chromosome(threads, &opts.cancel, |chrom| chromosome(ho, chrom, user.get(&chrom).unwrap_or(&empty), ok, &m, &diploid, opts))?;
    Ok(finish("aadr_ho", "ho", version, &m, table(), &data, threads, opts))
}

/// The report of a reference by country from what was gathered with the model `m` and the
/// components of `t`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish(id: &'static str, tab: &'static str, version: String, m: &Model, t: &'static Table, data: &crate::Gathered, threads: usize, opts: &Options) -> RefReport {
    let iso_name = &t.country_name;
    let specs: Vec<crate::CompSpec> = m
        .comps
        .iter()
        .map(|d| crate::CompSpec {
            code: d.code.to_string(),
            continent: d.continent,
            pops: m.units.iter().filter(|u| m.comps[u.comp].code == d.code).map(|u| u.code.clone()).collect(),
            country: Some(d.country.to_string()),
            kind: Some(d.kind.as_str()),
            world_region: iso_name.get(d.country).and_then(|n| dna_core::world::world_region_of(n, Some(d.lat), Some(d.lon))),
            place: Some((d.lat, d.lon)),
        })
        .collect();
    let comp_of: Vec<Option<usize>> = m.units.iter().map(|u| Some(u.comp)).collect();
    let pops: Vec<PopMeta> = m
        .units
        .iter()
        .map(|u| PopMeta { code: u.code.clone(), region: u.country_name.clone(), continent: m.comps[u.comp].continent, lat: u.lat, lon: u.lon, samples: u.samples, mixed: false })
        .collect();
    let (mut report, jack) = crate::analyse_with_specs(id, tab, version, &specs, &comp_of, &pops, data, None, threads, true, &opts.cancel);
    // Each population's group label and country.
    let by_code: HashMap<&str, &Unit> = m.units.iter().map(|u| (u.code.as_str(), u)).collect();
    for p in &mut report.populations {
        if let Some(u) = by_code.get(p.code.as_str()) {
            p.label = Some(u.group.clone());
            p.country = Some(m.comps[u.comp].country.to_string());
        }
    }
    report.spacing = opts.spacing;
    report.countries = Some(countries(&report.components, &jack, data.len(), t));
    report.few = Some(m.few.clone());
    report
}

/// The shares of each country (its components added up), with their standard error from the
/// same jackknife over chromosomes.
fn countries(comps: &[Component], jack: &Option<admix::Jackknife>, m: usize, t: &Table) -> Vec<CountryShare> {
    let mut order: Vec<String> = Vec::new();
    for c in comps {
        let iso = c.country.clone().unwrap_or_default();
        if !order.contains(&iso) {
            order.push(iso);
        }
    }
    order
        .into_iter()
        .map(|iso| {
            let members: Vec<usize> = (0..comps.len()).filter(|&i| comps[i].country.as_deref() == Some(iso.as_str())).collect();
            let share: f64 = members.iter().map(|&i| comps[i].share).sum();
            let se = match jack {
                Some(j) => j.se(&members),
                None => 0.0,
            };
            let low = (share - 1.96 * se).max(0.0);
            let high = (share + 1.96 * se).min(1.0);
            let samples: u32 = members.iter().map(|&i| comps[i].samples).sum();
            let (reliability, reasons) = crate::component_reliability(share, se, low, samples, m, false, true);
            let d = t.def(&iso);
            Country {
                code: iso.clone(),
                continent: d.map(|d| d.continent).unwrap_or(comps[members[0]].continent),
                components: members.iter().map(|&i| comps[i].code.clone()).collect(),
                samples,
                share,
                se,
                low,
                high,
                lat: d.map(|d| d.lat).unwrap_or(0.0),
                lon: d.map(|d| d.lon).unwrap_or(0.0),
                reliability,
                reasons,
            }
        })
        .collect()
}

type Country = CountryShare;

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: &str, group: &str, country: &str, locality: &str) -> Person {
        Person { individual_id: id.into(), genetic_id: format!("{id}.HO"), group: group.into(), country: country.into(), locality: locality.into(), diploid: true, ..Default::default() }
    }

    #[test]
    fn the_table_is_consistent() {
        let t = table();
        let mut codes: Vec<&str> = t.defs.iter().map(|d| d.code).collect();
        let n = codes.len();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), n, "repeated component");
        for d in &t.defs {
            assert!(["europe", "middle_east", "africa", "south_asia", "central_asia", "east_asia", "siberia", "america", "oceania"].contains(&d.continent), "{}", d.code);
            assert!(t.def(d.country).is_some_and(|c| c.kind == Kind::Country), "{}", d.code);
            if d.kind != Kind::Country {
                assert!(d.code.starts_with(&format!("{}_", d.country)), "{}", d.code);
            }
        }
        for r in &t.rules {
            if let Some(c) = r.target {
                assert!(t.def(c).is_some(), "rule to unknown {c}");
            }
        }
        for c in t.iso.values() {
            assert!(t.def(c).is_some(), "no country line for {c}");
        }
        // Two names with one code: always the country's.
        assert_eq!(t.country_name.get("GE"), Some(&"Georgia"));
    }

    #[test]
    fn globs() {
        assert!(glob("Russian*", "Russian_Archangelsk_Pinezhsky") && glob("Russian*", "Russian"));
        assert!(glob("*Bajun*", "Tchundwa_Bajun_highBantu") && glob("*Somali", "Kenya_Somali") && glob("*", "x"));
        assert!(!glob("Jomvu_*", "Jomvu") && !glob("Han", "Hani") && !glob("*Zapotec", "Zapotecs"));
    }

    #[test]
    fn people_go_to_their_country_region_or_people() {
        let mut people = Vec::new();
        for i in 0..12 {
            people.push(person(&format!("c{i}"), "Spanish", "Spain", "Girona (Catalonia)"));
        }
        // Too few for a region of their own: they count for Spain.
        for i in 0..3 {
            people.push(person(&format!("g{i}"), "Spanish", "Spain", "Galicia"));
        }
        for i in 0..6 {
            people.push(person(&format!("i{i}"), "IBS", "Spain", "Unknown, Spain"));
        }
        // A people kept apart from 5 people; a community of 2 left out.
        for i in 0..5 {
            people.push(person(&format!("d{i}"), "Druze", "Israel", "Carmel"));
        }
        for i in 0..2 {
            people.push(person(&format!("j{i}"), "Jew_Tunisian", "Tunisia", "Tunis"));
        }
        // A country of one person, a group left out, and a person excluded by id.
        people.push(person("m1", "North_Macedonian_Serb", "North Macedonia", "Skopje"));
        people.push(person("u1", "CEU", "USA", "Utah"));
        people.push(person("x1", "IBS", "Spain", ".."));
        let m = model(&people, &HashSet::from(["x1".to_string()]));
        let codes: Vec<&str> = m.comps.iter().map(|d| d.code).collect();
        assert_eq!(codes, vec!["ES", "ES_catalonia", "IL_druze"]);
        let comp = |id: &str| m.unit_of[people.iter().position(|p| p.individual_id == id).unwrap()].map(|u| m.comps[m.units[u].comp].code);
        assert_eq!(comp("c0"), Some("ES_catalonia"));
        assert_eq!(comp("g0"), Some("ES"));
        assert_eq!(comp("i0"), Some("ES"));
        assert_eq!(comp("d0"), Some("IL_druze"));
        assert_eq!(comp("j0"), None);
        assert_eq!(comp("m1"), None);
        assert_eq!(comp("u1"), None);
        assert_eq!(comp("x1"), None);
        assert_eq!(m.few, vec![FewPeople { code: "MK".into(), country: "MK".into(), people: 1 }, FewPeople { code: "TN_jews".into(), country: "TN".into(), people: 2 }]);
        let units: Vec<(&str, u32)> = m.units.iter().map(|u| (u.code.as_str(), u.samples)).collect();
        assert_eq!(units, vec![("Spanish@ES_catalonia", 12), ("Spanish@ES", 3), ("IBS@ES", 6), ("Druze@IL_druze", 5)]);
    }
}
