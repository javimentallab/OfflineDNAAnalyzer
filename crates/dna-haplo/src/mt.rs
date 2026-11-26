//! Mitochondrial haplogroup with PhyloTree Build 17.
//!
//! Every branch is scored by the positions it changes along its line from the root (RSRS):
//! a position your file reads counts in favour when you carry the allele the line expects
//! there and against when you do not. Positions that mutate in many branches weigh less, the
//! unstable ones (between brackets) do not count. The best-scoring branch wins; when several
//! tie, their common ancestor is as far as the file can tell. A simplified version of the
//! idea of HaploGrep (Kloss-Brandstätter et al. 2011, Hum Mutat 32:25), written from scratch.

use crate::tree::Tree;
use crate::{base_letter, judge_branch, judge_result, Alternative, Branch, Marker, Next, State, TreeResult};
use dna_db::haplo::{parse_mt_token, MtMutation};
use rusqlite::Connection;
use std::collections::HashMap;

pub struct MtTree {
    pub names: Vec<String>,
    pub written: Vec<String>,
    pub muts: Vec<Vec<MtMutation>>,
    pub tree: Tree,
    /// Allele at the root (RSRS) of every position the tree changes.
    pub root: HashMap<u32, u8>,
    /// Stable mutations at each position over the whole tree.
    pub count: HashMap<u32, u32>,
    /// Alleles the tree knows at each position (bit per base).
    pub known: HashMap<u32, u8>,
}

/// Old files (GRCh36 / hg18, and UCSC hg19 `chrM`) number the mitochondria on the Yoruba
/// sequence NC_001807 (16,571 bases) instead of the rCRS (16,569): two extra bases in the
/// C stretch near 310, none at 3107 (an `N` kept in the rCRS only for the numbering) and one
/// more in the C stretch near 16193. The two C stretches cannot be matched base to base.
pub fn yoruba_to_rcrs(y: u32) -> Option<u32> {
    match y {
        1..=302 => Some(y),
        319..=3108 => Some(y - 2),
        3109..=16183 => Some(y - 1),
        16196..=16571 => Some(y - 2),
        _ => None,
    }
}

/// A position mutated in more branches than this is "recurrent" and weighs half.
const RECURRENT: u32 = 6;
/// More than this: a hotspot that says almost nothing about the branch; it does not count.
const HOTSPOT: u32 = 20;

impl MtTree {
    pub fn load(conn: &Connection) -> rusqlite::Result<MtTree> {
        let mut st = conn.prepare("SELECT id, parent, name, muts FROM node ORDER BY id")?;
        let rows: Vec<(u32, Option<u32>, String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<Result<_, _>>()?;
        Ok(MtTree::from_rows(rows))
    }

    /// From (id, parent, name, mutations as written), ids in preorder from 0.
    pub fn from_rows(rows: Vec<(u32, Option<u32>, String, String)>) -> MtTree {
        let mut names = Vec::with_capacity(rows.len());
        let mut written = Vec::with_capacity(rows.len());
        let mut muts = Vec::with_capacity(rows.len());
        let mut parent = Vec::with_capacity(rows.len());
        for (_, p, n, m) in rows {
            muts.push(m.split_whitespace().filter_map(parse_mt_token).collect::<Vec<_>>());
            names.push(n);
            written.push(m);
            parent.push(p);
        }
        let mut root = HashMap::new();
        let mut count: HashMap<u32, u32> = HashMap::new();
        // In preorder, the first mutation at a position has no ancestor with another one
        // there: its ancestral allele is the root's.
        for ms in &muts {
            for m in ms {
                root.entry(m.pos).or_insert(m.anc);
                if !m.unstable {
                    *count.entry(m.pos).or_default() += 1;
                }
            }
        }
        let mut known: HashMap<u32, u8> = HashMap::new();
        for ms in &muts {
            for m in ms {
                *known.entry(m.pos).or_default() |= (1 << m.anc) | (1 << m.der);
            }
        }
        MtTree { names, written, muts, tree: Tree::new(parent), root, count, known }
    }

    fn weight(&self, pos: u32) -> i64 {
        match self.count.get(&pos).copied().unwrap_or(0) {
            0 => 0,
            n if n > HOTSPOT => 0,
            n if n > RECURRENT => 1,
            _ => 2,
        }
    }

    /// Expected allele at every position the tree changes, for the branch `n`.
    pub fn expected(&self, n: u32) -> HashMap<u32, u8> {
        let mut e = self.root.clone();
        for b in self.tree.path(n) {
            for m in &self.muts[b as usize] {
                if !m.unstable {
                    e.insert(m.pos, m.der);
                }
            }
        }
        e
    }

    /// The rCRS at the positions of the tree: PhyloTree says the rCRS is the sequence of
    /// branch H2a2a1.
    pub fn rcrs(&self) -> HashMap<u32, u8> {
        match self.names.iter().position(|n| n == "H2a2a1") {
            Some(i) => self.expected(i as u32),
            None => HashMap::new(),
        }
    }

    /// Chips report part of the mitochondrial positions on the other strand (23andMe: about
    /// four in ten). A call outside the alleles the tree knows at its position whose
    /// complement is one of them is turned over; positions whose alleles are complementary
    /// to each other (A/T, C/G) cannot be told apart and stay as read. Returns the calls turned.
    pub fn resolve_strand(&self, calls: &mut HashMap<u32, u8>) -> u32 {
        let mut turned = 0;
        for (p, b) in calls.iter_mut() {
            let Some(&set) = self.known.get(p) else { continue };
            let comp = 3 - *b;
            let paired = (set & 0b1001) == 0b1001 || (set & 0b0110) == 0b0110;
            if set & (1 << *b) == 0 && set & (1 << comp) != 0 && !paired {
                *b = comp;
                turned += 1;
            }
        }
        turned
    }

    /// Share of the calls at positions of the tree whose allele the tree knows there: near 1
    /// with the right numbering, about one half with the wrong one.
    pub fn agreement(&self, calls: &HashMap<u32, u8>) -> f64 {
        let (mut n, mut ok) = (0u32, 0u32);
        for (p, b) in calls {
            if let Some(&set) = self.known.get(p) {
                n += 1;
                ok += (set & (1 << *b) != 0) as u32;
            }
        }
        if n == 0 { 0.0 } else { ok as f64 / n as f64 }
    }

    /// The calls on the rCRS numbering, and whether they came on the Yoruba one (decided by
    /// which numbering agrees better with the tree, so mislabelled files are caught too).
    pub fn renumber(&self, calls: HashMap<u32, u8>) -> (HashMap<u32, u8>, bool) {
        let yoruba: HashMap<u32, u8> = calls.iter().filter_map(|(&p, &b)| yoruba_to_rcrs(p).map(|r| (r, b))).collect();
        if self.agreement(&yoruba) > self.agreement(&calls) + 0.1 {
            (yoruba, true)
        } else {
            (calls, false)
        }
    }

    /// Score of every branch (see the module notes), in points (2 per ordinary marker).
    pub fn scores(&self, calls: &HashMap<u32, u8>) -> Vec<i64> {
        let mut score = vec![0i64; self.tree.len()];
        // Expected allele on the current line, only for positions changed along it.
        let mut exp: HashMap<u32, u8> = HashMap::new();
        // Iterative depth-first walk with an undo list.
        enum Step {
            Enter(u32, i64),
            Leave(Vec<(u32, Option<u8>)>),
        }
        let mut todo = vec![Step::Enter(0, 0)];
        while let Some(step) = todo.pop() {
            match step {
                Step::Leave(undo) => {
                    for (p, old) in undo.into_iter().rev() {
                        match old {
                            Some(a) => exp.insert(p, a),
                            None => exp.remove(&p),
                        };
                    }
                }
                Step::Enter(n, parent_score) => {
                    let mut s = parent_score;
                    let mut undo = Vec::new();
                    for m in self.muts[n as usize].iter().filter(|m| !m.unstable) {
                        let old = exp.get(&m.pos).copied();
                        if let Some(&you) = calls.get(&m.pos) {
                            let w = self.weight(m.pos);
                            if let Some(o) = old {
                                s -= if you == o { w } else { -w };
                            }
                            s += if you == m.der { w } else { -w };
                        }
                        undo.push((m.pos, old));
                        exp.insert(m.pos, m.der);
                    }
                    score[n as usize] = s;
                    todo.push(Step::Leave(undo));
                    for &c in self.tree.children[n as usize].iter().rev() {
                        todo.push(Step::Enter(c, s));
                    }
                }
            }
        }
        score
    }

    /// The nearest branch with a name, from `n` up.
    pub fn named(&self, n: u32) -> u32 {
        let mut c = n;
        while self.names[c as usize].is_empty() {
            match self.tree.parent[c as usize] {
                Some(p) => c = p,
                None => break,
            }
        }
        c
    }

    /// Markers of the branch itself your file reads: read, derived, ancestral.
    fn own_counts(&self, n: u32, calls: &HashMap<u32, u8>) -> (u32, u32, u32) {
        let (mut read, mut der, mut anc) = (0, 0, 0);
        for m in self.muts[n as usize].iter().filter(|m| !m.unstable) {
            if let Some(&you) = calls.get(&m.pos) {
                read += 1;
                if you == m.der {
                    der += 1;
                } else {
                    anc += 1;
                }
            }
        }
        (read, der, anc)
    }
}

/// Fewer tree positions read than this: the file has no useful mitochondrial data.
const MIN_POSITIONS: u32 = 10;

pub fn analyse(t: &MtTree, calls: &HashMap<u32, u8>, origins: &crate::origins::Origins) -> TreeResult {
    let positions_total = t.count.len() as u32;
    let positions_read = t.count.keys().filter(|p| calls.contains_key(p)).count() as u32;
    if positions_read < MIN_POSITIONS {
        let mut r = TreeResult::empty("no_data");
        r.positions_total = positions_total;
        r.positions_read = positions_read;
        return r;
    }
    let score = t.scores(calls);
    let (best, max, tied_apart) = t.tree.best(&score);
    let path = t.tree.path(best);

    // Positions changed again further down the line: their earlier mutations do not count.
    let mut last_at: HashMap<u32, usize> = HashMap::new();
    for (i, &n) in path.iter().enumerate() {
        for m in t.muts[n as usize].iter().filter(|m| !m.unstable) {
            last_at.insert(m.pos, i);
        }
    }
    let (mut path_for, mut path_against) = (0u32, 0u32);
    let mut branches = Vec::new();
    for (i, &n) in path.iter().enumerate() {
        let mut markers = Vec::new();
        let (mut der, mut anc, mut total) = (0u32, 0u32, 0u32);
        for m in &t.muts[n as usize] {
            let reverted = !m.unstable && last_at.get(&m.pos).is_some_and(|&j| j > i);
            let you = calls.get(&m.pos).copied();
            let state = match you {
                None => State::Unread,
                Some(y) if y == m.der => State::Derived,
                Some(y) if y == m.anc => State::Ancestral,
                Some(_) => State::Other,
            };
            let recurrent = t.count.get(&m.pos).copied().unwrap_or(0) > RECURRENT;
            if !m.unstable {
                total += 1;
            }
            if !m.unstable && !reverted && you.is_some() && t.weight(m.pos) > 0 {
                if state == State::Derived {
                    der += 1;
                } else {
                    anc += 1;
                }
            }
            markers.push(Marker {
                name: format!("{}{}{}{}", base_letter(m.anc), m.pos, base_letter(m.der), "!".repeat(m.back as usize)),
                synonyms: Vec::new(),
                pos: m.pos,
                file_pos: None,
                rsid: None,
                ancestral: base_letter(m.anc),
                derived: base_letter(m.der),
                yours: you.map(base_letter),
                state,
                unstable: m.unstable,
                back: m.back,
                reverted_later: reverted,
                recurrent,
            });
        }
        path_for += der;
        path_against += anc;
        let (reliability, mut reasons) = judge_branch(der, anc, total);
        if markers.iter().any(|m| m.recurrent && m.state != State::Unread) {
            reasons.push("recurrent".into());
        }
        let name = t.names[n as usize].clone();
        branches.push(Branch {
            origin: origins.mt(&name),
            name,
            depth: i as u32,
            written: t.written[n as usize].clone(),
            markers_total: total,
            markers_read: der + anc,
            derived: der,
            ancestral: anc,
            markers,
            reliability,
            reasons,
            formed: None,
            tmrca: None,
            children: t.tree.children[n as usize].len() as u32,
        });
    }

    // Branches just below: what the file reads of their own markers.
    let mut next: Vec<Next> = t.tree.children[best as usize]
        .iter()
        .map(|&c| {
            let (read, derived, ancestral) = t.own_counts(c, calls);
            Next {
                name: if t.names[c as usize].is_empty() { format!("({})", t.written[c as usize]) } else { t.names[c as usize].clone() },
                markers_total: t.muts[c as usize].iter().filter(|m| !m.unstable).count() as u32,
                markers_read: read,
                derived,
                ancestral,
            }
        })
        .collect();
    let next_total = next.len() as u32;
    let stop = stop_reason(&next, tied_apart);
    next.sort_by_key(|x| (std::cmp::Reverse(x.derived), std::cmp::Reverse(x.markers_read)));
    next.truncate(12);

    // Differences from the sequence expected for your branch.
    let exp = t.expected(best);
    let mut diffs: Vec<Marker> = exp
        .iter()
        .filter_map(|(&p, &e)| {
            let &you = calls.get(&p)?;
            (you != e && t.weight(p) > 0).then(|| Marker {
                name: format!("{}{}{}", base_letter(e), p, base_letter(you)),
                synonyms: Vec::new(),
                pos: p,
                file_pos: None,
                rsid: None,
                ancestral: base_letter(e),
                derived: base_letter(you),
                yours: Some(base_letter(you)),
                state: State::Other,
                unstable: false,
                back: 0,
                reverted_later: false,
                recurrent: t.count.get(&p).copied().unwrap_or(0) > RECURRENT,
            })
        })
        .collect();
    diffs.sort_by_key(|m| m.pos);
    let unexplained_total = diffs.len() as u32;
    diffs.truncate(60);

    let alternatives = t
        .tree
        .alternatives(&score, best, 3)
        .into_iter()
        // A branch without a name is shown by the nearest named one above it, which may be on
        // your own line: then it is not an alternative.
        .filter(|&a| !t.tree.is_ancestor(t.named(a), best))
        .fold(Vec::new(), |mut v: Vec<u32>, a| {
            if !v.iter().any(|&x| t.named(x) == t.named(a)) {
                v.push(a);
            }
            v
        })
        .into_iter()
        .map(|a| {
            let named = t.named(a);
            let under: Vec<String> = t.tree.path(named).iter().rev().skip(1).take(3).map(|&x| t.names[x as usize].clone()).filter(|n| !n.is_empty()).collect();
            Alternative { name: t.names[named as usize].clone(), under: under.into_iter().rev().collect::<Vec<_>>().join(" › "), behind: (max - score[a as usize]) / 2 }
        })
        .collect();

    let own_for = branches.last().map(|b| b.derived).unwrap_or(0);
    let (reliability, mut reasons) = judge_result(path_for, path_against, own_for, tied_apart && stop == "conflict");
    if unexplained_total > 15.max(positions_read / 20) {
        reasons.push("many_unexplained".into());
    }
    let named = t.named(best);
    let major = branches.iter().rev().find(|b| b.origin.is_some()).map(|b| b.name.clone()).unwrap_or_default();
    TreeResult {
        status: "ok".into(),
        version: String::new(),
        haplogroup: t.names[named as usize].clone(),
        major,
        reliability,
        reasons,
        stop,
        path: branches,
        next,
        next_total,
        alternatives,
        unexplained: diffs,
        unexplained_total,
        positions_read,
        positions_total,
        path_for,
        path_against,
        missing: Vec::new(),
    }
}

/// Why the line stops at a branch, from what the file reads of the branches below.
pub(crate) fn stop_reason(next: &[Next], tied_apart: bool) -> String {
    if next.is_empty() {
        "leaf"
    } else if tied_apart && next.iter().filter(|n| n.derived > 0).count() >= 2 {
        "conflict"
    } else if next.iter().all(|n| n.markers_read == 0) {
        "next_unread"
    } else if next.iter().all(|n| n.derived == 0) {
        "next_ancestral"
    } else {
        "next_mixed"
    }
    .into()
}
