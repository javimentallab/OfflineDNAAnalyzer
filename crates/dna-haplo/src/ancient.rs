//! Ancient people who share your lineage, from the haplogroups of the Allen Ancient DNA
//! Resource (base `aadr_haplogroups`, the annotation file of the AADR alone).
//!
//! Every ancient person's haplogroup is placed on the tree the section already uses: the
//! Y one (YFull "terminal mutation" notation, `R-Z195`) by its branch name, or else by the
//! SNP after the dash; the mitochondrial one (PhyloTree, `K1a+195`) by its name without the
//! private mutations after `+`, or, as a last resort, by the nearest shorter name
//! (`C1b41a1` → `C1b4`, marked as approximate). Then their branch is compared with yours.
//!
//! Reliability (PROVISIONAL, a criterion of the program, not of the AADR):
//! - Fiable: their branch is yours or lies below it (they carry your whole line as far as
//!   your file reads it).
//! - Con dudas: the branch you share is at most a few levels above yours (3 on YFull, 2 on
//!   PhyloTree): a close relative branch, or their call stops a little above yours.
//! - Poco fiable: you only share a branch further up, down to your "thick branch" (the
//!   deepest one of your line with a known origin). Above it, nobody is listed.
//!
//! One level lower when AADR flags the sample as critical, when the name could only be
//! placed approximately, or when your own haplogroup is "Poco fiable". One record per person
//! (the best one when there are several). The list of each level keeps the closest people
//! (`MAX_PER_LEVEL`); `counts` gives the full numbers.

use crate::mt::MtTree;
use crate::tree::Tree;
use crate::y::YTree;
use crate::{Reliability, TreeResult};
use dna_db::aadr_haplo::Record;
use dna_db::Store;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;

pub const BASE: &str = "aadr_haplogroups";
/// People listed per reliability level and line.
pub const MAX_PER_LEVEL: usize = 150;
/// Levels up from your branch that still count as a close branch.
const NEAR_Y: u32 = 3;
const NEAR_MT: u32 = 2;

#[derive(Clone, Debug, Serialize)]
pub struct AadrPerson {
    pub genetic_id: String,
    pub individual_id: String,
    pub sex: String,
    pub date_bp: u32,
    pub date_sd: Option<u32>,
    pub date_text: String,
    pub group_id: String,
    pub period: String,
    pub cultures: Vec<String>,
    pub locality: String,
    pub country: String,
    pub country_code: Option<String>,
    pub region: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub assessment: String,
    pub snps: u32,
    /// As the AADR writes it.
    pub haplogroup: String,
    /// Y: the call made by hand when it differs (often ISOGG notation).
    pub manual: String,
    /// Where it lands on the installed tree.
    pub branch: String,
    /// The deepest branch of your line they share.
    pub shared: String,
    /// `same` (your branch), `below` (under yours), `above` (their call stops on your line,
    /// above your branch) or `sister` (another branch from a shared one).
    pub relation: String,
    /// Levels from your branch up to the shared one.
    pub steps: u32,
    /// Placed by a shorter name or a recurrent SNP.
    pub approximate: bool,
    pub mt_coverage: Option<f64>,
    pub publication: String,
    pub doi: String,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AadrLine {
    /// `ok`; otherwise the status of your own tree (`female`, `no_data`, `missing_bases`…)
    /// or `not_placed` (your branch is not in the tree loaded).
    pub status: String,
    /// Your haplogroup on this line.
    pub haplogroup: String,
    /// The deepest branch of your line with a known origin: the limit of "Poco fiable".
    pub major: String,
    /// Ancient people (one record each) with a haplogroup on this line.
    pub people_with: u32,
    /// Of them, haplogroups the tree does not have.
    pub unplaced: u32,
    /// People per level (Fiable, Con dudas, Poco fiable), before the cut.
    pub counts: [u32; 3],
    pub people: Vec<AadrPerson>,
}

impl AadrLine {
    fn empty(status: &str) -> AadrLine {
        AadrLine { status: status.into(), haplogroup: String::new(), major: String::new(), people_with: 0, unplaced: 0, counts: [0; 3], people: Vec::new() }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct AadrHaplo {
    pub version: String,
    pub mt: AadrLine,
    pub y: AadrLine,
}

/// `R-Z195*`, `R1b~`, `CT-M5675,CT-M168` → the first name, without the marks of an
/// uncertain or paragroup call.
fn clean_y(raw: &str) -> &str {
    raw.split(',').next().unwrap_or("").trim().trim_end_matches(['*', '~', '?', ' ', '.'])
}

/// A Y haplogroup on the YFull tree: by branch name, or by its SNP (`R-Z195` → `Z195`). A
/// SNP in several branches (recurrent) takes the one of the same letter, approximately.
pub fn place_y(index: &HashMap<&str, u32>, names: &[String], snp: &mut dyn FnMut(&str) -> Vec<u32>, raw: &str) -> Option<(u32, bool)> {
    let v = clean_y(raw);
    if v.is_empty() {
        return None;
    }
    if let Some(&n) = index.get(v) {
        return Some((n, false));
    }
    let (letter, name) = v.split_once('-')?;
    let nodes = snp(name);
    match nodes.as_slice() {
        [] => None,
        [n] => Some((*n, false)),
        many => {
            let same = many.iter().find(|&&n| names[n as usize].starts_with(letter)).copied();
            Some((same.unwrap_or(many[0]), true))
        }
    }
}

/// A mitochondrial haplogroup on PhyloTree: the name; without what follows `+`, a space, a
/// bracket, `?` or a dash (private mutations, doubts); or, approximately, the nearest name
/// up to three characters shorter.
pub fn place_mt(index: &HashMap<&str, u32>, raw: &str) -> Option<(u32, bool)> {
    let v = raw.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("na") {
        return None;
    }
    if let Some(&n) = index.get(v) {
        return Some((n, false));
    }
    let base = v.split(['+', ' ', '(', '?', '-', '_', '*', '~']).next().unwrap_or("").trim_end_matches(['\'', '’', '.']);
    if let Some(&n) = index.get(base) {
        return Some((n, false));
    }
    let plain = base.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && base.chars().all(|c| c.is_ascii_alphanumeric() || c == '\'');
    if !plain || base.eq_ignore_ascii_case("na") {
        return None;
    }
    let chars: Vec<char> = base.chars().collect();
    for cut in 1..=3usize {
        if chars.len() <= cut {
            break;
        }
        let s: String = chars[..chars.len() - cut].iter().collect();
        if let Some(&n) = index.get(s.as_str()) {
            return Some((n, true));
        }
    }
    None
}

/// An ancient person to compare: their record, their haplogroup on this line and where it
/// lands.
pub struct Candidate<'a> {
    pub record: &'a Record,
    pub haplogroup: &'a str,
    pub placed: Option<(u32, bool)>,
}

/// One record per person on this line: the one with the best AADR quality, then the most
/// positions read.
fn best_records<'a>(records: &'a [Record], hg: impl Fn(&'a Record) -> &'a str) -> Vec<(&'a Record, &'a str)> {
    let mut by: HashMap<&str, (&Record, &str)> = HashMap::new();
    for r in records {
        let h = hg(r);
        if h.is_empty() || dna_ancient::periods::is_archaic(&r.group_id) {
            continue;
        }
        let key = (dna_ancient::assessment_rank(&r.assessment), std::cmp::Reverse(r.snps));
        match by.get(r.individual_id.as_str()) {
            Some((o, _)) if (dna_ancient::assessment_rank(&o.assessment), std::cmp::Reverse(o.snps)) <= key => {}
            _ => {
                by.insert(&r.individual_id, (r, h));
            }
        }
    }
    let mut v: Vec<(&Record, &str)> = by.into_values().collect();
    v.sort_by(|a, b| a.0.genetic_id.cmp(&b.0.genetic_id));
    v
}

fn lower(r: Reliability) -> Reliability {
    match r {
        Reliability::Good => Reliability::Fair,
        _ => Reliability::Poor,
    }
}

/// Compare the ancient people with your branch `you` on one tree.
#[allow(clippy::too_many_arguments)]
pub fn compare(tree: &Tree, you: u32, major: Option<u32>, near: u32, your_poor: bool, candidates: &[Candidate], label: impl Fn(u32) -> String) -> AadrLine {
    let mut line = AadrLine::empty("ok");
    line.haplogroup = label(you);
    line.major = major.map(&label).unwrap_or_default();
    line.people_with = candidates.len() as u32;
    // Without a thick branch, the line is followed this many levels up at most.
    let floor = major.map(|m| tree.depth[m as usize]).unwrap_or_else(|| tree.depth[you as usize].saturating_sub(near + 4));
    let mut out: Vec<AadrPerson> = Vec::new();
    for c in candidates {
        let Some((node, approximate)) = c.placed else {
            line.unplaced += 1;
            continue;
        };
        let shared = tree.lca(you, node);
        let steps = tree.depth[you as usize] - tree.depth[shared as usize];
        let relation = if node == you {
            "same"
        } else if shared == you {
            "below"
        } else if shared == node {
            "above"
        } else {
            "sister"
        };
        let mut reasons: Vec<String> = vec![relation.to_string()];
        let mut rel = if steps == 0 {
            Reliability::Good
        } else if steps <= near {
            Reliability::Fair
        } else if tree.depth[shared as usize] >= floor {
            reasons.push("shared_major".into());
            Reliability::Poor
        } else {
            continue;
        };
        let r = c.record;
        if dna_ancient::assessment_rank(&r.assessment) == 2 {
            rel = lower(rel);
            reasons.push("quality_critical".into());
        } else if dna_ancient::assessment_rank(&r.assessment) == 1 {
            reasons.push("quality_questionable".into());
        }
        if approximate {
            rel = lower(rel);
            reasons.push("approximate".into());
        }
        if your_poor {
            rel = lower(rel);
            reasons.push("your_line_poor".into());
        }
        if !r.y_manual.is_empty() && c.haplogroup == r.y_terminal {
            reasons.push("manual_differs".into());
        }
        let region = dna_core::world::world_region_of(&r.country, r.lat, r.lon);
        out.push(AadrPerson {
            genetic_id: r.genetic_id.clone(),
            individual_id: r.individual_id.clone(),
            sex: r.sex.clone(),
            date_bp: r.date_bp,
            date_sd: r.date_sd,
            date_text: r.date_text.clone(),
            group_id: r.group_id.clone(),
            period: dna_ancient::periods::period(&r.group_id, Some(r.date_bp), region).into(),
            cultures: dna_ancient::periods::cultures(&r.group_id),
            locality: r.locality.clone(),
            country: r.country.clone(),
            country_code: dna_ancient::countries::code(&r.country).map(String::from),
            region: region.map(String::from),
            lat: r.lat,
            lon: r.lon,
            assessment: r.assessment.clone(),
            snps: r.snps,
            haplogroup: c.haplogroup.to_string(),
            manual: if c.haplogroup == r.y_terminal { r.y_manual.clone() } else { String::new() },
            branch: label(node),
            shared: label(shared),
            relation: relation.into(),
            steps,
            approximate,
            mt_coverage: if c.haplogroup == r.mt { r.mt_coverage } else { None },
            publication: r.publication.clone(),
            doi: r.doi.clone(),
            reliability: rel,
            reasons,
        });
    }
    // Closest first; then the best AADR quality and the most positions read.
    out.sort_by(|a, b| {
        (a.reliability, a.steps, dna_ancient::assessment_rank(&a.assessment), std::cmp::Reverse(a.snps), &a.genetic_id).cmp(&(
            b.reliability,
            b.steps,
            dna_ancient::assessment_rank(&b.assessment),
            std::cmp::Reverse(b.snps),
            &b.genetic_id,
        ))
    });
    let mut kept = [0usize; 3];
    for p in out {
        let i = p.reliability as usize;
        line.counts[i] += 1;
        if kept[i] < MAX_PER_LEVEL {
            kept[i] += 1;
            line.people.push(p);
        }
    }
    line
}

/// Y names by branch, and the SNPs of the YFull base.
fn y_line(yf: &Connection, t: &YTree, you: &TreeResult, records: &[Record]) -> rusqlite::Result<AadrLine> {
    let index: HashMap<&str, u32> = t.names.iter().enumerate().filter(|(_, n)| !n.is_empty()).map(|(i, n)| (n.as_str(), i as u32)).collect();
    let Some(&me) = index.get(you.haplogroup.as_str()) else { return Ok(AadrLine::empty("not_placed")) };
    let mut st = yf.prepare_cached("SELECT node FROM snp WHERE name = ?1")?;
    let mut cache: HashMap<String, Vec<u32>> = HashMap::new();
    let mut snp = |name: &str| -> Vec<u32> {
        cache.entry(name.to_string()).or_insert_with(|| st.query_map([name], |r| r.get(0)).and_then(|x| x.collect()).unwrap_or_default()).clone()
    };
    let list = best_records(records, |r| if r.y_terminal.is_empty() { r.y_manual.as_str() } else { r.y_terminal.as_str() });
    let candidates: Vec<Candidate> = list.iter().map(|&(record, hg)| Candidate { record, haplogroup: hg, placed: place_y(&index, &t.names, &mut snp, hg) }).collect();
    let major = index.get(you.major.as_str()).copied();
    Ok(compare(&t.tree, me, major, NEAR_Y, you.reliability == Reliability::Poor, &candidates, |n| t.names[n as usize].clone()))
}

fn mt_line(t: &MtTree, you: &TreeResult, records: &[Record]) -> AadrLine {
    let index: HashMap<&str, u32> = t.names.iter().enumerate().filter(|(_, n)| !n.is_empty()).map(|(i, n)| (n.as_str(), i as u32)).collect();
    let Some(&me) = index.get(you.haplogroup.as_str()) else { return AadrLine::empty("not_placed") };
    let list = best_records(records, |r| r.mt.as_str());
    let candidates: Vec<Candidate> = list.iter().map(|&(record, hg)| Candidate { record, haplogroup: hg, placed: place_mt(&index, hg) }).collect();
    let major = index.get(you.major.as_str()).copied();
    // Unnamed PhyloTree branches are shown by their nearest named branch up.
    compare(&t.tree, me, major, NEAR_MT, you.reliability == Reliability::Poor, &candidates, |n| t.names[t.named(n) as usize].clone())
}

/// The ancient people of the AADR who share your lines; `None` when the base is not
/// installed (or must be processed again).
pub fn analyse(store: &Store, mt_tree: &MtTree, mt: &TreeResult, y: &TreeResult) -> rusqlite::Result<Option<AadrHaplo>> {
    if !store.is_current(BASE) {
        return Ok(None);
    }
    let Some(conn) = store.open(BASE)? else { return Ok(None) };
    let records = dna_db::aadr_haplo::load(&conn)?;
    let version = store.installed(BASE).map(|i| i.version).unwrap_or_default();
    let mt_out = if mt.status == "ok" { mt_line(mt_tree, mt, &records) } else { AadrLine::empty(&mt.status) };
    let y_out = if y.status != "ok" {
        AadrLine::empty(&y.status)
    } else {
        match store.open("yfull_ytree")? {
            Some(yf) => {
                let t = YTree::load(&yf)?;
                y_line(&yf, &t, y, &records)?
            }
            None => AadrLine::empty("missing_bases"),
        }
    };
    Ok(Some(AadrHaplo { version, mt: mt_out, y: y_out }))
}

#[cfg(test)]
mod tests {
    use super::*;

    //  0 root
    //  ├─ 1 R ── 2 R1b ── 3 R-L151 ── 4 R-Z195 ── 5 R-Z198
    //  │                           └─ 6 R-U106
    //  └─ 7 I
    fn tree() -> (Tree, Vec<String>) {
        let names: Vec<String> = ["", "R", "R1b", "R-L151", "R-Z195", "R-Z198", "R-U106", "I"].iter().map(|s| s.to_string()).collect();
        (Tree::new(vec![None, Some(0), Some(1), Some(2), Some(3), Some(4), Some(3), Some(0)]), names)
    }

    fn rec(id: &str, y: &str, assessment: &str, snps: u32) -> Record {
        Record {
            genetic_id: format!("{id}.AG"),
            individual_id: id.into(),
            sex: "M".into(),
            date_bp: 3500,
            group_id: "Spain_BA".into(),
            country: "Spain".into(),
            lat: Some(40.0),
            lon: Some(-3.0),
            assessment: assessment.into(),
            snps,
            y_terminal: y.into(),
            ..Default::default()
        }
    }

    fn index(names: &[String]) -> HashMap<&str, u32> {
        names.iter().enumerate().filter(|(_, n)| !n.is_empty()).map(|(i, n)| (n.as_str(), i as u32)).collect()
    }

    #[test]
    fn places_y_by_name_or_snp() {
        let (_, names) = tree();
        let ix = index(&names);
        let mut snp = |n: &str| match n {
            "S116" => vec![3],
            "M999" => vec![6, 7],
            _ => vec![],
        };
        assert_eq!(place_y(&ix, &names, &mut snp, "R-Z195"), Some((4, false)));
        assert_eq!(place_y(&ix, &names, &mut snp, "R-Z195*"), Some((4, false)));
        assert_eq!(place_y(&ix, &names, &mut snp, "R-S116"), Some((3, false)), "by its SNP");
        assert_eq!(place_y(&ix, &names, &mut snp, "I-M999"), Some((7, true)), "recurrent: the branch of the same letter");
        assert_eq!(place_y(&ix, &names, &mut snp, "R1b1a1b"), None);
        assert_eq!(place_y(&ix, &names, &mut snp, "R1b~"), Some((2, false)));
    }

    #[test]
    fn places_mt_names() {
        let names: Vec<String> = ["mt-MRCA", "K1a", "C1b4", "A2", "U2'3'4'7'8'9", "N"].iter().map(|s| s.to_string()).collect();
        let ix = index(&names);
        assert_eq!(place_mt(&ix, "K1a"), Some((1, false)));
        assert_eq!(place_mt(&ix, "K1a+195"), Some((1, false)), "private mutations left out");
        assert_eq!(place_mt(&ix, "A2-A2m"), Some((3, false)));
        assert_eq!(place_mt(&ix, "C1b41a1"), Some((2, true)), "nearest shorter name, approximate");
        assert_eq!(place_mt(&ix, "U2'3'4'7'8'9"), Some((4, false)));
        assert_eq!(place_mt(&ix, "NA"), None);
        assert_eq!(place_mt(&ix, "Neanderthal"), None, "never cut down to a different letter far up");
        assert_eq!(place_mt(&ix, ""), None);
    }

    #[test]
    fn levels_by_the_branch_shared() {
        let (t, names) = tree();
        let ix = index(&names);
        let rs = [
            rec("same", "R-Z195", "PASS", 500_000),
            rec("below", "R-Z198", "PASS", 400_000),
            rec("above", "R-L151", "PASS", 300_000),
            rec("sister", "R-U106", "PASS", 200_000),
            rec("thick", "R", "PASS", 100_000),
            rec("far", "I", "PASS", 100_000),
            rec("bad", "R-Z195", "CRITICAL", 900_000),
            rec("unknown", "R1b1a1b", "PASS", 100_000),
        ];
        let mut none = |_: &str| Vec::new();
        let cands: Vec<Candidate> = rs.iter().map(|r| Candidate { record: r, haplogroup: &r.y_terminal, placed: place_y(&ix, &names, &mut none, &r.y_terminal) }).collect();
        // You: R-Z195; thick branch R1b; close = 1 level up.
        let line = compare(&t, 4, Some(2), 1, false, &cands, |n| names[n as usize].clone());
        let level = |id: &str| line.people.iter().find(|p| p.individual_id == id).map(|p| (p.reliability, p.relation.as_str(), p.shared.as_str(), p.steps));
        assert_eq!(level("same"), Some((Reliability::Good, "same", "R-Z195", 0)));
        assert_eq!(level("below"), Some((Reliability::Good, "below", "R-Z195", 0)));
        assert_eq!(level("above"), Some((Reliability::Fair, "above", "R-L151", 1)));
        assert_eq!(level("sister"), Some((Reliability::Fair, "sister", "R-L151", 1)));
        assert_eq!(level("bad"), Some((Reliability::Fair, "same", "R-Z195", 0)), "critical quality: one level lower");
        // R (above the thick branch R1b) and I are not listed.
        assert_eq!(level("thick"), None);
        assert_eq!(level("far"), None);
        assert_eq!(line.unplaced, 1);
        assert_eq!(line.counts, [2, 3, 0]);
        assert_eq!(line.people_with, 8);
        // Closest first.
        assert_eq!(line.people[0].individual_id, "same");
        // With the thick branch at R, R-carriers are Poco fiable.
        let line = compare(&t, 4, Some(1), 1, false, &cands, |n| names[n as usize].clone());
        assert_eq!(line.people.iter().find(|p| p.individual_id == "thick").map(|p| p.reliability), Some(Reliability::Poor));
        // Your own line Poco fiable: everything one level lower.
        let line = compare(&t, 4, Some(2), 1, true, &cands, |n| names[n as usize].clone());
        assert_eq!(line.counts, [0, 2, 3]);
    }

    #[test]
    fn one_record_per_person() {
        let mut a = rec("A", "R-Z195", "PASS", 10);
        let b = rec("A", "R-L151", "PASS", 50);
        a.genetic_id = "A.SG".into();
        let c = rec("A", "R-Z198", "QUESTIONABLE", 900);
        let rs = [a, b, c];
        let v = best_records(&rs, |r| r.y_terminal.as_str());
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].1, "R-L151", "best quality, then most positions");
    }
}
