//! Your haplogroup among the present-day people of 1000 Genomes (base `kg_haplogroups`): in
//! which populations of today it appears, and how often.
//!
//! - Mitochondria: the sequence of each person is classified with the same PhyloTree scoring
//!   as your file (`mt::MtTree::scores`), on every position of the tree.
//! - Y chromosome: each man is placed on the YFull tree by the most derived SNP Poznik et al.
//!   (2016) observed in him; when YFull does not know that name, by the YFull branch called
//!   `<letter>-<SNP>`, and as a last resort by his haplogroup letter alone ("coarse").
//!
//! Each person is then compared with your branch (provisional scale, to be reviewed):
//! - Fiable (`same`): in your branch or in a branch below it.
//! - Con dudas (`near`): they meet your line at most a few branches above yours (a sister
//!   branch, or a man the study placed only on a branch just above yours).
//! - Poco fiable (`major`): they only share the main branch of your line (the deepest one
//!   with a known origin), or one a few levels above.
//!
//! Classifying the 2,503 sequences takes about two seconds (shared among the cores): the
//! result is kept in memory for the next analyses while the bases do not change.

use crate::mt::MtTree;
use crate::tree::Tree;
use crate::y::YTree;
use crate::{Reliability, TreeResult};
use dna_db::kg_haplo::parse_diffs;
use dna_db::Store;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

pub const BASE: &str = "kg_haplogroups";

/// Where the ancestors of each 1000 Genomes population lived (the same places as the
/// Ancestry section, `dna-ancestry`): CEU were sampled in Utah, GIH in Houston, ITU and STU
/// in the United Kingdom.
const PLACES: &[(&str, f64, f64)] = &[
    ("ACB", 13.1, -59.6),
    ("ASW", 32.5, -96.0),
    ("BEB", 23.8, 90.4),
    ("CDX", 22.0, 100.8),
    ("CEU", 50.5, 4.5),
    ("CHB", 39.9, 116.4),
    ("CHS", 26.5, 115.0),
    ("CLM", 6.25, -75.6),
    ("ESN", 6.5, 6.2),
    ("FIN", 61.5, 25.0),
    ("GBR", 53.5, -2.0),
    ("GIH", 22.5, 72.0),
    ("GWD", 13.4, -16.0),
    ("IBS", 40.4, -3.7),
    ("ITU", 16.5, 79.5),
    ("JPT", 35.7, 139.7),
    ("KHV", 10.8, 106.7),
    ("LWK", 0.6, 34.8),
    ("MSL", 8.0, -11.5),
    ("MXL", 19.4, -99.1),
    ("PEL", -12.0, -77.0),
    ("PJL", 31.5, 74.3),
    ("PUR", 18.2, -66.5),
    ("STU", 9.0, 80.5),
    ("TSI", 43.4, 11.0),
    ("YRI", 7.4, 3.9),
];

/// Branches above yours that still count as "near": PhyloTree has fewer, wider levels.
const NEAR_UP_MT: u32 = 2;
const NEAR_UP_Y: u32 = 3;

#[derive(Clone, Debug, Serialize)]
pub struct KgCount {
    pub name: String,
    pub count: u32,
}

/// The people of one population who share your line at one level.
#[derive(Clone, Debug, Serialize)]
pub struct KgItem {
    /// `mt` or `y`.
    pub kind: String,
    pub pop: String,
    /// AFR, AMR, EAS, EUR or SAS.
    pub super_pop: String,
    pub lat: f64,
    pub lon: f64,
    /// `same`, `near` or `major`.
    pub level: String,
    pub reliability: Reliability,
    /// People of the population at this level.
    pub carriers: u32,
    /// At this level or a closer one.
    pub cumulative: u32,
    /// People of the population with this chromosome read (men only for the Y).
    pub total: u32,
    /// Their branches (the nearest named one), the most frequent first.
    pub branches: Vec<KgCount>,
    /// Y: the names the study gave them (ISOGG 2014).
    pub isogg: Vec<KgCount>,
}

/// One line (mitochondria or Y) compared with the 1000 Genomes people.
#[derive(Clone, Debug, Serialize)]
pub struct KgLine {
    /// `ok`, or `no_haplogroup` when your haplogroup of this line is not known (see `reason`),
    /// or `not_in_tree` when your branch is not in the tree the base was compared with.
    pub status: String,
    /// The status of your own result for this line (`female`, `no_data`, `missing_bases`…).
    pub reason: String,
    pub haplogroup: String,
    /// The branch a few levels above yours that bounds "near", and the main branch.
    pub near: String,
    pub major: String,
    /// People with this chromosome read, and how they were placed (Y).
    pub people: u32,
    pub coarse: u32,
    pub unplaced: u32,
    /// People of all populations at each level.
    pub same: u32,
    pub near_count: u32,
    pub major_count: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct KgReport {
    pub version: String,
    /// The base is installed but could not be read.
    pub error: Option<String>,
    pub mt: KgLine,
    pub y: KgLine,
    pub items: Vec<KgItem>,
}

/// A person placed on a tree.
#[derive(Clone, Debug)]
pub struct Placed {
    pub pop: String,
    pub super_pop: String,
    /// None: not placed (the Y SNP is in no YFull branch).
    pub node: Option<u32>,
    pub isogg: String,
    pub coarse: bool,
}

type Cache = Mutex<Option<(String, Arc<Vec<Placed>>)>>;
static MT_CACHE: Cache = Mutex::new(None);
static Y_CACHE: Cache = Mutex::new(None);

fn cached(cache: &Cache, key: String, make: impl FnOnce() -> rusqlite::Result<Vec<Placed>>) -> rusqlite::Result<Arc<Vec<Placed>>> {
    if let Some((k, v)) = cache.lock().unwrap().as_ref()
        && *k == key
    {
        return Ok(v.clone());
    }
    let v = Arc::new(make()?);
    *cache.lock().unwrap() = Some((key, v.clone()));
    Ok(v)
}

fn code(b: u8) -> Option<u8> {
    match b {
        b'A' => Some(0),
        b'C' => Some(1),
        b'G' => Some(2),
        b'T' => Some(3),
        _ => None,
    }
}

/// Classify every mitochondrial sequence of the base with PhyloTree.
pub fn place_mt(kg: &Connection, t: &MtTree) -> rusqlite::Result<Vec<Placed>> {
    let rcrs: String = kg.query_row("SELECT value FROM meta WHERE key = 'rcrs'", [], |r| r.get(0))?;
    let rc = rcrs.as_bytes();
    // The rCRS at every position of the tree; each person changes only a few of them.
    let base: HashMap<u32, u8> = t.known.keys().filter_map(|&p| Some((p, code(*rc.get((p as usize).checked_sub(1)?)?)?))).collect();
    let mut st = kg.prepare("SELECT m.diffs, p.pop, p.super_pop FROM mt_seq m JOIN person p ON p.sample = m.sample ORDER BY m.sample")?;
    let rows: Vec<(String, String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?;
    let classify = |(diffs, pop, super_pop): &(String, String, String)| {
        let mut calls = base.clone();
        for (p, l) in parse_diffs(diffs) {
            if !t.known.contains_key(&p) {
                continue;
            }
            match code(l) {
                Some(c) => calls.insert(p, c),
                None => calls.remove(&p),
            };
        }
        let score = t.scores(&calls);
        let (best, _, _) = t.tree.best(&score);
        Placed { pop: pop.clone(), super_pop: super_pop.clone(), node: Some(best), isogg: String::new(), coarse: false }
    };
    // A few milliseconds per person: shared among the processor's cores.
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8);
    let chunk = rows.len().div_ceil(threads).max(1);
    let out = std::thread::scope(|s| {
        let handles: Vec<_> = rows.chunks(chunk).map(|c| s.spawn(move || c.iter().map(classify).collect::<Vec<_>>())).collect();
        handles.into_iter().flat_map(|h| h.join().expect("classification thread")).collect()
    });
    Ok(out)
}

/// The YFull branch of a SNP called by the study, given the haplogroup letter it gave.
fn y_node(t: &YTree, by_name: &HashMap<&str, u32>, q: &mut rusqlite::CachedStatement, snp: &str, letter: char) -> rusqlite::Result<(Option<u32>, bool)> {
    let starts = |n: u32| t.names[n as usize].starts_with(letter);
    let mut nodes: Vec<u32> = q.query_map([snp], |r| r.get(0))?.collect::<Result<_, _>>()?;
    nodes.retain(|&n| starts(n));
    if let Some(&first) = nodes.first() {
        // The same name on several branches of the letter (recurrent): their common ancestor.
        return Ok((Some(nodes.iter().fold(first, |a, &b| t.tree.lca(a, b))), false));
    }
    if let Some(&n) = by_name.get(format!("{letter}-{}", snp.to_ascii_uppercase()).as_str()) {
        return Ok((Some(n), false));
    }
    Ok((by_name.get(letter.to_string().as_str()).copied(), true))
}

/// Place every man of the base on the YFull tree.
pub fn place_y(kg: &Connection, yf: &Connection, t: &YTree) -> rusqlite::Result<Vec<Placed>> {
    let by_name: HashMap<&str, u32> = t.names.iter().enumerate().map(|(i, n)| (n.as_str(), i as u32)).collect();
    let mut q = yf.prepare_cached("SELECT node FROM snp WHERE name = ?1")?;
    let mut st = kg.prepare("SELECT y.snp, y.major, y.isogg, p.pop, p.super_pop FROM y_call y JOIN person p ON p.sample = y.sample ORDER BY y.sample")?;
    let rows: Vec<(String, String, String, String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<Result<_, _>>()?;
    let mut seen: HashMap<(String, char), (Option<u32>, bool)> = HashMap::new();
    let mut out = Vec::with_capacity(rows.len());
    for (snp, major, isogg, pop, super_pop) in rows {
        let letter = major.chars().next().unwrap_or('?');
        let key = (snp.clone(), letter);
        let (node, coarse) = match seen.get(&key) {
            Some(&v) => v,
            None => {
                let v = y_node(t, &by_name, &mut q, &snp, letter)?;
                seen.insert(key, v);
                v
            }
        };
        out.push(Placed { pop, super_pop, node, isogg, coarse });
    }
    Ok(out)
}

/// Depths of the "near" and "main branch" bounds for your branch `u`.
fn bounds(tree: &Tree, u: u32, major: Option<u32>, near_up: u32) -> (u32, Option<u32>) {
    let du = tree.depth[u as usize];
    let near = du.saturating_sub(near_up).max(1).min(du);
    let major = match major {
        Some(m) if tree.is_ancestor(m, u) => Some(tree.depth[m as usize].max(1)),
        _ => Some(near.saturating_sub(near_up).max(1)),
    };
    (near, major.filter(|&m| m < near))
}

/// Compare the placed people with your branch `u`: the line summary and one item per
/// population and level.
#[allow(clippy::too_many_arguments)]
pub fn compare(kind: &str, tree: &Tree, label: &dyn Fn(u32) -> String, u: u32, major: Option<u32>, near_up: u32, people: &[Placed], line: &mut KgLine) -> Vec<KgItem> {
    let (near_d, major_d) = bounds(tree, u, major, near_up);
    let path = tree.path(u);
    line.near = label(path[near_d as usize]);
    line.major = major_d.map(|d| label(path[d as usize])).unwrap_or_default();
    line.people = people.len() as u32;
    line.coarse = people.iter().filter(|p| p.coarse && p.node.is_some()).count() as u32;
    line.unplaced = people.iter().filter(|p| p.node.is_none()).count() as u32;
    let mut totals: HashMap<&str, u32> = HashMap::new();
    // (population, level) -> people.
    let mut groups: BTreeMap<(&str, usize), Vec<&Placed>> = BTreeMap::new();
    for p in people {
        *totals.entry(p.pop.as_str()).or_default() += 1;
        let Some(n) = p.node else { continue };
        let level = if tree.is_ancestor(u, n) {
            0
        } else {
            let d = tree.depth[tree.lca(u, n) as usize];
            if d >= near_d {
                1
            } else if major_d.is_some_and(|m| d >= m) {
                2
            } else {
                continue;
            }
        };
        groups.entry((p.pop.as_str(), level)).or_default().push(p);
    }
    let counts = |v: &mut dyn Iterator<Item = String>| -> Vec<KgCount> {
        let mut m: HashMap<String, u32> = HashMap::new();
        for n in v {
            *m.entry(n).or_default() += 1;
        }
        let mut c: Vec<KgCount> = m.into_iter().filter(|(n, _)| !n.is_empty()).map(|(name, count)| KgCount { name, count }).collect();
        c.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
        c.truncate(6);
        c
    };
    let mut items = Vec::new();
    for (&(pop, level), list) in &groups {
        let carriers = list.len() as u32;
        let cumulative = (0..=level).map(|l| groups.get(&(pop, l)).map(|v| v.len() as u32).unwrap_or(0)).sum();
        match level {
            0 => line.same += carriers,
            1 => line.near_count += carriers,
            _ => line.major_count += carriers,
        }
        let place = PLACES.iter().find(|(p, _, _)| *p == pop);
        items.push(KgItem {
            kind: kind.into(),
            pop: pop.into(),
            super_pop: list[0].super_pop.clone(),
            lat: place.map(|p| p.1).unwrap_or(0.0),
            lon: place.map(|p| p.2).unwrap_or(0.0),
            level: ["same", "near", "major"][level].into(),
            reliability: [Reliability::Good, Reliability::Fair, Reliability::Poor][level],
            carriers,
            cumulative,
            total: totals.get(pop).copied().unwrap_or(0),
            branches: counts(&mut list.iter().map(|p| label(p.node.unwrap()))),
            isogg: counts(&mut list.iter().map(|p| p.isogg.clone())),
        });
    }
    items
}

fn empty_line(status: &str, reason: &str, haplogroup: &str) -> KgLine {
    KgLine {
        status: status.into(),
        reason: reason.into(),
        haplogroup: haplogroup.into(),
        near: String::new(),
        major: String::new(),
        people: 0,
        coarse: 0,
        unplaced: 0,
        same: 0,
        near_count: 0,
        major_count: 0,
    }
}

/// Your two lines among the 1000 Genomes people; None when the base is not installed.
pub fn analyse(store: &Store, mt_tree: &MtTree, mt: &TreeResult, y: &TreeResult) -> Option<KgReport> {
    let version = store.installed(BASE).map(|i| i.version).unwrap_or_default();
    let fail = |e: String| KgReport { version: version.clone(), error: Some(e), mt: empty_line("error", "", ""), y: empty_line("error", "", ""), items: Vec::new() };
    let kg = match store.open(BASE) {
        Ok(Some(c)) => c,
        Ok(None) => return None,
        Err(e) => return Some(fail(e.to_string())),
    };
    match run(store, &kg, &version, mt_tree, mt, y) {
        Ok(r) => Some(r),
        Err(e) => Some(fail(e.to_string())),
    }
}

fn run(store: &Store, kg: &Connection, version: &str, mt_tree: &MtTree, mt: &TreeResult, y: &TreeResult) -> rusqlite::Result<KgReport> {
    let mut items = Vec::new();
    let base_key = format!("{}|{version}", store.db_path(BASE).display());

    // Mitochondria.
    let mut mt_line = empty_line("ok", &mt.status, &mt.haplogroup);
    let mt_u = mt_tree.names.iter().position(|n| *n == mt.haplogroup && !n.is_empty()).map(|i| i as u32);
    match (mt.status.as_str(), mt_u) {
        ("ok", Some(u)) => {
            let key = format!("{base_key}|{}|{}", store.installed("phylotree").map(|i| i.version).unwrap_or_default(), mt_tree.names.len());
            let people = cached(&MT_CACHE, key, || place_mt(kg, mt_tree))?;
            let major = mt_tree.names.iter().position(|n| *n == mt.major && !n.is_empty()).map(|i| i as u32);
            let label = |n: u32| mt_tree.names[mt_tree.named(n) as usize].clone();
            items.extend(compare("mt", &mt_tree.tree, &label, u, major, NEAR_UP_MT, &people, &mut mt_line));
        }
        ("ok", None) => mt_line.status = "not_in_tree".into(),
        _ => mt_line.status = "no_haplogroup".into(),
    }

    // Y chromosome: the YFull tree is needed to place the men.
    let mut y_line = empty_line("ok", &y.status, &y.haplogroup);
    let yf = if y.status == "ok" { store.open("yfull_ytree")? } else { None };
    match yf {
        Some(yf) => {
            let t = YTree::load(&yf)?;
            match t.names.iter().position(|n| *n == y.haplogroup).map(|i| i as u32) {
                Some(u) => {
                    let key = format!("{base_key}|{}|{}", store.installed("yfull_ytree").map(|i| i.version).unwrap_or_default(), t.names.len());
                    let people = cached(&Y_CACHE, key, || place_y(kg, &yf, &t))?;
                    let major = t.names.iter().position(|n| *n == y.major && !n.is_empty()).map(|i| i as u32);
                    let label = |n: u32| t.names[n as usize].clone();
                    items.extend(compare("y", &t.tree, &label, u, major, NEAR_UP_Y, &people, &mut y_line));
                }
                None => y_line.status = "not_in_tree".into(),
            }
        }
        None => y_line.status = "no_haplogroup".into(),
    }
    items.sort_by(|a, b| {
        let share = |i: &KgItem| i.carriers as f64 / i.total.max(1) as f64;
        a.reliability.cmp(&b.reliability).then_with(|| share(b).total_cmp(&share(a))).then_with(|| a.kind.cmp(&b.kind)).then_with(|| a.pop.cmp(&b.pop))
    });
    Ok(KgReport { version: version.into(), error: None, mt: mt_line, y: y_line, items })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(pop: &str, node: Option<u32>) -> Placed {
        Placed { pop: pop.into(), super_pop: "EUR".into(), node, isogg: String::new(), coarse: false }
    }

    //  0 root
    //  1 A          (main branch)
    //  2 A1   5 A2
    //  3 A1a  6 A2a
    //  4 A1a1 (you)  7 A1a2 (under 3)
    fn tree() -> Tree {
        Tree::new(vec![None, Some(0), Some(1), Some(2), Some(3), Some(1), Some(5), Some(3)])
    }

    #[test]
    fn levels_by_where_people_meet_your_line() {
        let t = tree();
        let names = ["root", "A", "A1", "A1a", "A1a1", "A2", "A2a", "A1a2"];
        let label = |n: u32| names[n as usize].to_string();
        let people = vec![
            person("GBR", Some(4)), // your branch
            person("GBR", Some(7)), // sister branch under A1a: near
            person("GBR", Some(2)), // placed only on A1, two levels up: near
            person("IBS", Some(6)), // shares only A: main branch
            person("IBS", Some(0)), // the root: nothing in common
            person("IBS", None),    // not placed
        ];
        let mut line = empty_line("ok", "ok", "A1a1");
        let items = compare("y", &t, &label, 4, Some(1), 2, &people, &mut line);
        assert_eq!((line.same, line.near_count, line.major_count, line.unplaced), (1, 2, 1, 1));
        assert_eq!((line.near.as_str(), line.major.as_str()), ("A1", "A"));
        let gbr_near = items.iter().find(|i| i.pop == "GBR" && i.level == "near").unwrap();
        assert_eq!((gbr_near.carriers, gbr_near.cumulative, gbr_near.total), (2, 3, 3));
        assert_eq!(gbr_near.reliability, Reliability::Fair);
        let ibs = items.iter().find(|i| i.pop == "IBS").unwrap();
        assert_eq!((ibs.level.as_str(), ibs.total, ibs.branches[0].name.as_str()), ("major", 3, "A2a"));
    }

    #[test]
    fn main_branch_too_close_leaves_no_third_level() {
        let t = tree();
        // Main branch A1, inside the "near" range of A1a1: no "Poco fiable" level.
        assert_eq!(bounds(&t, 4, Some(2), 2), (2, None));
        // Without a main branch, a few levels above "near".
        assert_eq!(bounds(&t, 4, None, 1), (3, Some(2)));
    }

    #[test]
    fn mitochondrial_sequences_are_classified() {
        // mt-MRCA > L3 (A100G) > N (C200T G210A) > R > H (G300A T400C) > H1 (G450A).
        let rows = vec![
            (0, None, "mt-MRCA".to_string(), String::new()),
            (1, Some(0), "L3".into(), "A100G".into()),
            (2, Some(1), "N".into(), "C200T G210A".into()),
            (3, Some(2), "H".into(), "G300A T400C".into()),
            (4, Some(3), "H1".into(), "G450A".into()),
            (5, Some(1), "M".into(), "C700T".into()),
        ];
        let t = MtTree::from_rows(rows);
        let kg = Connection::open_in_memory().unwrap();
        // The "rCRS" here is the sequence of H: 100G 200T 210A 300A 400C, 450G, 700C.
        let mut rcrs = vec![b'A'; 800];
        for (p, b) in [(100, b'G'), (200, b'T'), (210, b'A'), (300, b'A'), (400, b'C'), (450, b'G'), (700, b'C')] {
            rcrs[p - 1] = b;
        }
        kg.execute_batch(
            "CREATE TABLE meta(key TEXT, value TEXT); CREATE TABLE person(sample TEXT, pop TEXT, super_pop TEXT, sex TEXT);
             CREATE TABLE mt_seq(sample TEXT, diffs TEXT);
             INSERT INTO person VALUES('a','GBR','EUR','male'),('b','YRI','AFR','female'),('c','JPT','EAS','female');
             INSERT INTO mt_seq VALUES('a','450A'),('b','100A 200C 210G 300G 400T 450A'),('c','200C 210G 300G 400T 450A 700T 999N');",
        )
        .unwrap();
        kg.execute("INSERT INTO meta VALUES('rcrs', ?1)", [String::from_utf8(rcrs).unwrap()]).unwrap();
        let placed = place_mt(&kg, &t).unwrap();
        let names: Vec<&str> = placed.iter().map(|p| t.names[p.node.unwrap() as usize].as_str()).collect();
        // a: the "rCRS" plus 450A = H1; b: every marker ancestral = the root; c: M.
        assert_eq!(names, vec!["H1", "mt-MRCA", "M"]);
    }
}
