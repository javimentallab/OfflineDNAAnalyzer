//! Y-chromosome haplogroup with the YFull YTree, placing its SNP names on GRCh38 with the
//! YBrowse list. Each branch counts its SNPs your file reads: derived in favour, ancestral
//! against; a branch scores the sum along its line from the root. The best-scoring branch
//! wins; when several tie, their common ancestor is as far as the file can tell.

use crate::tree::Tree;
use crate::{judge_branch, judge_result, Age, Alternative, Branch, Coverage, HaploError, Marker, Next, Reliability, State, TreeResult, YMarkerItem};
use dna_core::{Build, Chrom, Genome, Sex};
use dna_db::Store;
use rusqlite::Connection;
use std::collections::{BTreeMap, HashMap, HashSet};

pub struct YTree {
    pub names: Vec<String>,
    pub snps: Vec<u32>,
    pub formed: Vec<Option<Age>>,
    pub tmrca: Vec<Option<Age>>,
    pub tree: Tree,
}

impl YTree {
    pub fn load(conn: &Connection) -> rusqlite::Result<YTree> {
        let mut st = conn.prepare("SELECT id, parent, name, snps, formed, formed_lo, formed_hi, tmrca, tmrca_lo, tmrca_hi FROM node ORDER BY id")?;
        let mut names = Vec::new();
        let mut snps = Vec::new();
        let mut formed = Vec::new();
        let mut tmrca = Vec::new();
        let mut parent = Vec::new();
        let mut rows = st.query([])?;
        while let Some(r) = rows.next()? {
            parent.push(r.get::<_, Option<u32>>(1)?);
            names.push(r.get::<_, String>(2)?);
            snps.push(r.get::<_, u32>(3)?);
            let age = |y: Option<i64>, lo: Option<i64>, hi: Option<i64>| y.map(|years| Age { years, low: lo, high: hi });
            formed.push(age(r.get(4)?, r.get(5)?, r.get(6)?));
            tmrca.push(age(r.get(7)?, r.get(8)?, r.get(9)?));
        }
        Ok(YTree { names, snps, formed, tmrca, tree: Tree::new(parent) })
    }
}

/// A Y position of the file found in YBrowse.
#[derive(Clone, Debug)]
pub struct YCall {
    pub pos38: u32,
    pub file_pos: u32,
    pub rsid: Option<u32>,
    pub anc: u8,
    pub der: u8,
    pub you: u8,
    /// YBrowse names, the ones in YFull first.
    pub names: Vec<String>,
    /// YFull branches the SNP defines (more than one only for recurrent SNPs).
    pub nodes: Vec<u32>,
}

impl YCall {
    fn state(&self) -> State {
        if self.you == self.der {
            State::Derived
        } else if self.you == self.anc {
            State::Ancestral
        } else {
            State::Other
        }
    }

    fn marker(&self, lifted: bool) -> Marker {
        Marker {
            name: self.names.first().cloned().unwrap_or_default(),
            synonyms: self.names.iter().skip(1).take(6).cloned().collect(),
            pos: self.pos38,
            file_pos: lifted.then_some(self.file_pos),
            rsid: self.rsid,
            ancestral: crate::base_letter(self.anc),
            derived: crate::base_letter(self.der),
            yours: Some(crate::base_letter(self.you)),
            state: self.state(),
            unstable: false,
            back: 0,
            reverted_later: false,
            recurrent: self.nodes.len() > 1,
        }
    }
}

/// A Y call placed on GRCh38: GRCh38 position, position in the file, rsID, base.
type Placed = (u32, u32, Option<u32>, u8);

/// Fewer YFull SNPs read than this: the file has no useful Y data.
const MIN_MARKERS: usize = 5;

/// The Y calls of the file on GRCh38, or the bases that are missing to place them.
fn place(g: &Genome, store: &Store, coverage: &mut Coverage) -> Result<(Vec<Placed>, bool), Vec<String>> {
    let mut lifts = Vec::new();
    match g.build {
        Build::GRCh38 => {}
        Build::GRCh37 => lifts.push("chain_grch37_38"),
        Build::GRCh36 => lifts.extend(["liftover_grch36", "chain_grch37_38"]),
        Build::Unknown => return Err(vec!["unknown_build".into()]),
    }
    let missing: Vec<String> = lifts.iter().filter(|id| !store.is_current(id)).map(|s| s.to_string()).collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    let chains: Vec<dna_db::liftover::Liftover> = lifts
        .iter()
        .filter_map(|id| store.open(id).ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()))
        .collect();
    if chains.len() != lifts.len() {
        return Err(lifts.iter().map(|s| s.to_string()).collect());
    }
    let mut out = Vec::new();
    for v in g.variants.iter().filter(|v| v.chrom == Chrom::Y && v.imputed.is_none()) {
        let b = match crate::single_base(&v.genotype) {
            Some(Ok(b)) => b,
            Some(Err(())) => {
                coverage.y_mixed += 1;
                continue;
            }
            None => continue,
        };
        coverage.y_calls += 1;
        let mut p = Some((Chrom::Y.index(), v.pos));
        for c in &chains {
            p = p.and_then(|(ch, pos)| c.map(ch, pos)).filter(|(ch, _)| *ch == Chrom::Y.index());
        }
        if let Some((_, p38)) = p {
            out.push((p38, v.pos, v.rsid, b));
        }
    }
    coverage.y_placed = out.len() as u32;
    Ok((out, !lifts.is_empty()))
}

/// Look the placed calls up in YBrowse and YFull. Only a chip (`chip`) can give a base on
/// the other strand: a VCF and sequencing reads are on the forward one.
fn lookup(placed: &[Placed], yb: &Connection, yf: &Connection, turned: &mut u32, chip: bool) -> rusqlite::Result<Vec<YCall>> {
    let mut q = yb.prepare_cached("SELECT anc, der, names FROM ysnp WHERE pos = ?1")?;
    let mut n = yf.prepare_cached("SELECT node FROM snp WHERE name = ?1")?;
    let mut out = Vec::new();
    for &(pos38, file_pos, rsid, you) in placed {
        let rows: Vec<(u8, u8, String)> = q.query_map([pos38], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?;
        // Same alleles listed several times: one SNP with all its names.
        let mut by_alleles: BTreeMap<(u8, u8), Vec<String>> = BTreeMap::new();
        for (a, d, names) in rows {
            let e = by_alleles.entry((a, d)).or_default();
            for nm in names.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()) {
                if !e.iter().any(|x| x == nm) {
                    e.push(nm.to_string());
                }
            }
        }
        for ((anc, der), names) in by_alleles {
            let mut nodes: Vec<u32> = Vec::new();
            let mut in_tree: Vec<String> = Vec::new();
            let mut other: Vec<String> = Vec::new();
            for nm in names {
                let found: Vec<u32> = n.query_map([&nm], |r| r.get(0))?.collect::<Result<_, _>>()?;
                if found.is_empty() {
                    other.push(nm);
                } else {
                    for f in found {
                        if !nodes.contains(&f) {
                            nodes.push(f);
                        }
                    }
                    in_tree.push(nm);
                }
            }
            in_tree.extend(other);
            // Read on the other strand: turned over when it cannot be confused.
            let mut you = you;
            let paired = anc == 3 - der;
            if chip && !paired && you != anc && you != der && (3 - you == anc || 3 - you == der) {
                you = 3 - you;
                *turned += 1;
            }
            out.push(YCall { pos38, file_pos, rsid, anc, der, you, names: in_tree, nodes });
        }
    }
    Ok(out)
}

pub fn analyse(g: &Genome, store: &Store, origins: &crate::origins::Origins, coverage: &mut Coverage) -> Result<(TreeResult, Vec<YMarkerItem>, bool), HaploError> {
    if g.sex == Sex::Female {
        return Ok((TreeResult::empty("female"), Vec::new(), false));
    }
    let mut missing: Vec<String> = ["yfull_ytree", "ybrowse_snps"].iter().filter(|id| !store.is_current(id)).map(|s| s.to_string()).collect();
    let placed = match place(g, store, coverage) {
        Ok(p) => Some(p),
        Err(m) if m == ["unknown_build"] => return Ok((TreeResult::empty("unknown_build"), Vec::new(), false)),
        Err(m) => {
            missing.extend(m);
            None
        }
    };
    if !missing.is_empty() || placed.is_none() {
        let mut r = TreeResult::empty("missing_bases");
        r.missing = missing;
        return Ok((r, Vec::new(), false));
    }
    let (placed, lifted) = placed.unwrap();
    let (Some(yb), Some(yf)) = (store.open("ybrowse_snps")?, store.open("yfull_ytree")?) else {
        let mut r = TreeResult::empty("missing_bases");
        r.missing = vec!["yfull_ytree".into(), "ybrowse_snps".into()];
        return Ok((r, Vec::new(), false));
    };
    let calls = lookup(&placed, &yb, &yf, &mut coverage.y_turned, g.format.is_chip())?;
    let t = YTree::load(&yf)?;
    coverage.y_in_ybrowse = calls.iter().map(|c| c.pos38).collect::<HashSet<_>>().len() as u32;
    coverage.y_in_yfull = calls.iter().filter(|c| !c.nodes.is_empty()).map(|c| c.pos38).collect::<HashSet<_>>().len() as u32;
    let version = store.installed("yfull_ytree").map(|i| i.version).unwrap_or_default();
    let mut result = judge(&t, &calls, lifted, origins);
    result.version = version;
    let items = marker_items(&t, &calls, &result, lifted);
    Ok((result, items, lifted))
}

/// Derived and ancestral SNPs read for each branch (one per position).
fn per_node(calls: &[YCall]) -> HashMap<u32, Vec<&YCall>> {
    let mut m: HashMap<u32, Vec<&YCall>> = HashMap::new();
    for c in calls.iter().filter(|c| c.state() != State::Other) {
        for &n in &c.nodes {
            let v = m.entry(n).or_default();
            if !v.iter().any(|x| x.pos38 == c.pos38) {
                v.push(c);
            }
        }
    }
    m
}

fn counts(v: Option<&Vec<&YCall>>) -> (u32, u32) {
    v.map(|v| (v.iter().filter(|c| c.state() == State::Derived).count() as u32, v.iter().filter(|c| c.state() == State::Ancestral).count() as u32))
        .unwrap_or((0, 0))
}

pub fn judge(t: &YTree, calls: &[YCall], lifted: bool, origins: &crate::origins::Origins) -> TreeResult {
    let by_node = per_node(calls);
    let read: usize = calls.iter().filter(|c| !c.nodes.is_empty()).map(|c| c.pos38).collect::<HashSet<_>>().len();
    if read < MIN_MARKERS {
        let mut r = TreeResult::empty("no_data");
        r.positions_read = read as u32;
        return r;
    }
    let mut score = vec![0i64; t.tree.len()];
    for i in 0..t.tree.len() {
        let (d, a) = counts(by_node.get(&(i as u32)));
        let base = t.tree.parent[i].map(|p| score[p as usize]).unwrap_or(0);
        score[i] = base + d as i64 - a as i64;
    }
    let (best, max, tied_apart) = t.tree.best(&score);
    let path = t.tree.path(best);
    let (mut path_for, mut path_against) = (0u32, 0u32);
    let branches: Vec<Branch> = path
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let v = by_node.get(&n);
            let (d, a) = counts(v);
            path_for += d;
            path_against += a;
            let mut markers: Vec<Marker> = v.map(|v| v.iter().map(|c| c.marker(lifted)).collect()).unwrap_or_default();
            markers.sort_by_key(|m| (m.state != State::Derived, m.pos));
            let (reliability, reasons) = judge_branch(d, a, t.snps[n as usize]);
            let name = t.names[n as usize].clone();
            Branch {
                origin: origins.y(&name),
                name,
                depth: i as u32,
                written: String::new(),
                markers_total: t.snps[n as usize],
                markers_read: d + a,
                derived: d,
                ancestral: a,
                markers,
                reliability,
                source_level: None,
                reasons,
                formed: t.formed[n as usize].clone(),
                tmrca: t.tmrca[n as usize].clone(),
                children: t.tree.children[n as usize].len() as u32,
            }
        })
        .collect();
    // YFull lists the men not placed in any sub-branch as `X*`: not a branch to reach.
    let mut next: Vec<Next> = t.tree.children[best as usize]
        .iter()
        .filter(|&&c| !t.names[c as usize].ends_with('*'))
        .map(|&c| {
            let (d, a) = counts(by_node.get(&c));
            Next { name: t.names[c as usize].clone(), markers_total: t.snps[c as usize], markers_read: d + a, derived: d, ancestral: a }
        })
        .collect();
    let next_total = next.len() as u32;
    let stop = crate::mt::stop_reason(&next, tied_apart);
    next.sort_by_key(|x| (std::cmp::Reverse(x.derived), std::cmp::Reverse(x.markers_read), std::cmp::Reverse(x.markers_total)));
    next.truncate(12);

    // Derived markers outside your line: chip errors, recurrent SNPs or a mixed signal.
    let on_path: HashSet<u32> = path.iter().copied().collect();
    let mut unexplained: Vec<Marker> = calls
        .iter()
        .filter(|c| c.state() == State::Derived && !c.nodes.is_empty() && !c.nodes.iter().any(|n| on_path.contains(n) || t.tree.is_ancestor(best, *n)))
        .map(|c| c.marker(lifted))
        .collect();
    unexplained.sort_by_key(|m| m.pos);
    unexplained.dedup_by_key(|m| m.pos);
    let unexplained_total = unexplained.len() as u32;
    unexplained.truncate(60);

    let alternatives = t
        .tree
        .alternatives(&score, best, 3)
        .into_iter()
        .map(|a| if t.names[a as usize].ends_with('*') { t.tree.parent[a as usize].unwrap_or(a) } else { a })
        // A paragroup (`R1b*`) named by its parent may be a branch of your own line.
        .filter(|&a| !t.tree.is_ancestor(a, best))
        .collect::<Vec<u32>>()
        .into_iter()
        .fold(Vec::new(), |mut v: Vec<u32>, a| {
            if !v.contains(&a) {
                v.push(a);
            }
            v
        })
        .into_iter()
        .map(|a| {
            let under: Vec<String> = t.tree.path(a).iter().rev().skip(1).take(3).map(|&x| t.names[x as usize].clone()).collect();
            Alternative { name: t.names[a as usize].clone(), under: under.into_iter().rev().collect::<Vec<_>>().join(" › "), behind: max - score[a as usize] }
        })
        .collect();
    let own_for = branches.last().map(|b| b.derived).unwrap_or(0);
    let (reliability, mut reasons) = judge_result(path_for, path_against, own_for, stop == "conflict");
    if unexplained_total > 3 && unexplained_total * 10 > path_for {
        reasons.push("many_unexplained".into());
    }
    let major = branches.iter().rev().find(|b| b.origin.is_some()).map(|b| b.name.clone()).unwrap_or_default();
    TreeResult {
        status: "ok".into(),
        version: String::new(),
        haplogroup: t.names[best as usize].clone(),
        major,
        reliability,
        source_level: None,
        reasons,
        stop,
        path: branches,
        next,
        next_total,
        alternatives,
        unexplained,
        unexplained_total,
        positions_read: read as u32,
        positions_total: t.snps.iter().sum(),
        path_for,
        path_against,
        missing: Vec::new(),
    }
}

/// Every Y marker of the file found in YBrowse, with how it fits your line.
fn marker_items(t: &YTree, calls: &[YCall], r: &TreeResult, lifted: bool) -> Vec<YMarkerItem> {
    let on_path: HashSet<&str> = r.path.iter().map(|b| b.name.as_str()).collect();
    let best = t.names.iter().position(|n| *n == r.haplogroup).map(|x| x as u32);
    let mut items: Vec<YMarkerItem> = calls
        .iter()
        .map(|c| {
            let state = c.state();
            let node = c.nodes.first().copied();
            let branch = node.map(|n| t.names[n as usize].clone()).unwrap_or_default();
            let inside = c.nodes.iter().any(|&n| on_path.contains(t.names[n as usize].as_str()));
            let below = best.is_some_and(|b| c.nodes.iter().any(|&n| t.tree.is_ancestor(b, n) && n != b));
            let (fit, reliability) = if node.is_none() {
                ("no_branch", Reliability::Fair)
            } else if state == State::Other {
                ("other_allele", Reliability::Fair)
            } else if state == State::Derived && inside {
                ("on_path", Reliability::Good)
            } else if state == State::Ancestral && !inside {
                ("off_path", Reliability::Good)
            } else if state == State::Ancestral {
                ("against", Reliability::Poor)
            } else if below {
                ("below", Reliability::Fair)
            } else {
                ("outside", Reliability::Poor)
            };
            YMarkerItem { marker: c.marker(lifted), branch, fit: fit.into(), reliability }
        })
        .collect();
    // YBrowse has a few SNPs twice (M167, M182, M6, M72…): one row each (9-dic). The judgement
    // above already counts each position once (`per_node`).
    let mut seen = HashSet::new();
    items.retain(|i| seen.insert((i.marker.pos, i.marker.name.clone(), i.marker.derived.clone(), i.branch.clone())));
    items.sort_by_key(|i| (i.reliability, i.fit != "on_path", i.marker.pos));
    items
}
