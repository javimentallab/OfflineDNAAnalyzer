use crate::mt::{self, MtTree};
use crate::origins::Origins;
use crate::tree::Tree;
use crate::y::{self, YCall, YTree};
use crate::{Reliability, State};
use std::collections::HashMap;

// A, C, G, T = 0, 1, 2, 3.
const A: u8 = 0;
const C: u8 = 1;
const G: u8 = 2;
const T: u8 = 3;

/// A small mitochondrial tree in PhyloTree notation:
/// mt-MRCA > L3 (A100G) > N (C200T G210A) > R (T250C) > H (G300A T400C) > H1 (G450A)
///                                        > U (A500G C510T) > U5 (T600C)
///                      > M (C700T)
fn mt_tree() -> MtTree {
    let rows = vec![
        (0, None, "mt-MRCA".to_string(), String::new()),
        (1, Some(0), "L3".into(), "A100G".into()),
        (2, Some(1), "N".into(), "C200T G210A".into()),
        (3, Some(2), "R".into(), "T250C (C64T)".into()),
        (4, Some(3), "H".into(), "G300A T400C".into()),
        (5, Some(4), "H1".into(), "G450A".into()),
        (6, Some(3), "U".into(), "A500G C510T".into()),
        (7, Some(6), "U5".into(), "T600C".into()),
        (8, Some(1), "M".into(), "C700T".into()),
    ];
    MtTree::from_rows(rows)
}

fn calls(list: &[(u32, u8)]) -> HashMap<u32, u8> {
    list.iter().copied().collect()
}

/// Positions of the small tree with the root (RSRS) allele, plus padding so the file
/// reads enough positions.
fn padded(mut c: HashMap<u32, u8>) -> HashMap<u32, u8> {
    let t = mt_tree();
    for (p, b) in &t.root {
        c.entry(*p).or_insert(*b);
    }
    c
}

#[test]
fn mt_reaches_the_deepest_branch_read() {
    let t = mt_tree();
    // H1 carrier: every marker of the line read and derived.
    let c = padded(calls(&[(100, G), (200, T), (210, A), (250, C), (300, A), (400, C), (450, A)]));
    let s = t.scores(&c);
    let (best, _, _) = t.tree.best(&s);
    assert_eq!(t.names[best as usize], "H1");
}

#[test]
fn mt_stops_where_the_file_stops() {
    let t = mt_tree();
    // H carrier whose file does not read 450: the line stops at H, the next branch unread.
    let mut c = padded(calls(&[(100, G), (200, T), (210, A), (250, C), (300, A), (400, C)]));
    c.remove(&450);
    let s = t.scores(&c);
    let (best, _, _) = t.tree.best(&s);
    assert_eq!(t.names[best as usize], "H");
}

#[test]
fn mt_a_contradiction_lowers_the_score() {
    let t = mt_tree();
    // U5 carrier with one ancestral read at U (510): still U5, with one marker against.
    let c = padded(calls(&[(100, G), (200, T), (210, A), (250, C), (500, G), (510, C), (600, C)]));
    let s = t.scores(&c);
    let (best, max, _) = t.tree.best(&s);
    assert_eq!(t.names[best as usize], "U5");
    // L3 + N + R + U (one for, one against) + U5, two points each.
    assert_eq!(max, 2 * (1 + 2 + 1 + 1 - 1 + 1));
}

#[test]
fn mt_unstable_mutations_do_not_count() {
    let t = mt_tree();
    let a = t.scores(&padded(calls(&[(100, G), (64, T)])));
    let b = t.scores(&padded(calls(&[(100, G), (64, C)])));
    assert_eq!(a, b);
}

#[test]
fn mt_rcrs_is_branch_h2a2a1() {
    let rows = vec![(0, None, "mt-MRCA".to_string(), String::new()), (1, Some(0), "H2a2a1".to_string(), "A100G".to_string())];
    let t = MtTree::from_rows(rows);
    assert_eq!(t.rcrs().get(&100), Some(&G));
}

#[test]
fn stop_reasons() {
    use crate::Next;
    let n = |read, derived| Next { name: "x".into(), markers_total: 3, markers_read: read, derived, ancestral: read - derived };
    assert_eq!(mt::stop_reason(&[], false), "leaf");
    assert_eq!(mt::stop_reason(&[n(0, 0), n(0, 0)], false), "next_unread");
    assert_eq!(mt::stop_reason(&[n(2, 0), n(0, 0)], false), "next_ancestral");
    assert_eq!(mt::stop_reason(&[n(2, 1), n(2, 1)], true), "conflict");
}

/// root > A00 / A0-T > BT > CT > R1b (M343) > M269 > P312 / U106
fn y_tree() -> YTree {
    let parent = vec![None, Some(0), Some(0), Some(2), Some(3), Some(4), Some(5), Some(6), Some(6)];
    let names = ["", "A00", "A0-T", "BT", "CT", "R1b", "R-M269", "R-P312", "R-U106"];
    YTree {
        names: names.iter().map(|s| s.to_string()).collect(),
        snps: vec![0, 10, 10, 10, 10, 10, 10, 10, 10],
        formed: vec![None; 9],
        tmrca: vec![None; 9],
        tree: Tree::new(parent),
    }
}

fn yc(pos: u32, node: u32, anc: u8, der: u8, you: u8) -> YCall {
    YCall { pos38: pos, file_pos: pos, rsid: None, anc, der, you, names: vec![format!("S{pos}")], nodes: vec![node] }
}

#[test]
fn y_line_and_markers() {
    let t = y_tree();
    let calls = vec![
        yc(1, 1, A, G, A),  // A00 ancestral
        yc(2, 2, C, T, T),  // A0-T derived
        yc(3, 3, C, T, T),  // BT
        yc(4, 4, G, A, A),  // CT
        yc(5, 5, A, C, C),  // R1b
        yc(6, 6, T, C, C),  // M269
        yc(7, 6, G, T, T),  // M269, second
        yc(8, 7, C, T, C),  // P312 ancestral
        yc(9, 8, C, T, C),  // U106 ancestral
    ];
    let r = y::judge(&t, &calls, false, &Origins::load("es"));
    assert_eq!(r.status, "ok");
    assert_eq!(r.haplogroup, "R-M269");
    assert_eq!(r.stop, "next_ancestral");
    assert_eq!(r.path.last().unwrap().derived, 2);
    assert_eq!(r.path.last().unwrap().reliability, Reliability::Good);
    assert_eq!(r.reliability, Reliability::Good);
    assert!(r.path.iter().any(|b| b.name.is_empty() && b.origin.is_some()));
    assert_eq!(r.path_against, 0);
    assert!(r.path.last().unwrap().markers.iter().all(|m| m.state == State::Derived));
}

#[test]
fn y_stops_when_the_next_branches_are_unread() {
    let t = y_tree();
    let calls = vec![yc(2, 2, C, T, T), yc(3, 3, C, T, T), yc(4, 4, G, A, A), yc(5, 5, A, C, C), yc(6, 6, T, C, C)];
    let r = y::judge(&t, &calls, false, &Origins::load("en"));
    assert_eq!(r.haplogroup, "R-M269");
    assert_eq!(r.stop, "next_unread");
    // One own marker only: the branch is "Con dudas".
    assert_eq!(r.path.last().unwrap().reliability, Reliability::Fair);
}

#[test]
fn y_a_lone_derived_marker_elsewhere_is_unexplained() {
    let t = y_tree();
    let calls = vec![yc(2, 2, C, T, T), yc(3, 3, C, T, T), yc(4, 4, G, A, A), yc(5, 5, A, C, C), yc(6, 6, T, C, C), yc(7, 6, G, T, T), yc(1, 1, A, G, G)];
    let r = y::judge(&t, &calls, false, &Origins::load("en"));
    assert_eq!(r.haplogroup, "R-M269");
    assert_eq!(r.unexplained_total, 1);
    assert_eq!(r.alternatives.first().map(|a| a.name.as_str()), Some("A00"));
}

/// A paragroup next to your branch (`R1b*`) is shown by its parent, which is on your own
/// line: not an alternative.
#[test]
fn y_alternatives_are_not_your_own_line() {
    let mut t = y_tree();
    t.names.push("R1b*".into());
    t.snps.push(10);
    t.formed.push(None);
    t.tmrca.push(None);
    let mut parent: Vec<Option<u32>> = (0..9).map(|i| t.tree.parent[i]).collect();
    parent.push(Some(5));
    t.tree = Tree::new(parent);
    let calls = vec![yc(2, 2, C, T, T), yc(3, 3, C, T, T), yc(4, 4, G, A, A), yc(5, 5, A, C, C), yc(6, 6, T, C, C), yc(7, 6, G, T, T), yc(10, 9, C, T, T)];
    let r = y::judge(&t, &calls, false, &Origins::load("en"));
    assert_eq!(r.haplogroup, "R-M269");
    assert!(r.alternatives.iter().all(|a| a.name != "R1b"), "{:?}", r.alternatives.iter().map(|a| &a.name).collect::<Vec<_>>());
}

#[test]
fn judging_branches() {
    assert_eq!(crate::judge_branch(2, 0, 5).0, Reliability::Good);
    assert_eq!(crate::judge_branch(1, 0, 5).0, Reliability::Fair);
    assert_eq!(crate::judge_branch(3, 1, 5).0, Reliability::Fair);
    assert_eq!(crate::judge_branch(1, 1, 5).0, Reliability::Poor);
    assert_eq!(crate::judge_branch(0, 0, 5), (Reliability::Poor, vec!["not_read".to_string()]));
    assert_eq!(crate::judge_result(10, 0, 2, false).0, Reliability::Good);
    assert_eq!(crate::judge_result(10, 0, 2, true).0, Reliability::Fair);
    assert_eq!(crate::judge_result(10, 5, 2, false).0, Reliability::Poor);
}

#[test]
fn yoruba_numbering_is_detected() {
    use crate::mt::yoruba_to_rcrs;
    assert_eq!(yoruba_to_rcrs(73), Some(73));
    assert_eq!(yoruba_to_rcrs(310), None);
    assert_eq!(yoruba_to_rcrs(2708), Some(2706));
    assert_eq!(yoruba_to_rcrs(7029), Some(7028));
    assert_eq!(yoruba_to_rcrs(16225), Some(16223));
    // A chip of build 37 that numbers the mitochondria on the Yoruba sequence (the rCRS one or
    // two places further on): the genome says so (`dna_core::mt::decide`), whatever its build,
    // and this section reads it from there.
    let mut text = String::from("# This data file generated by 23andMe\n# build 37\n");
    let mut plain = text.clone();
    for r in (400..16_000).step_by(97) {
        let (Some(y), Some(b)) = (dna_core::mt::rcrs_to_yoruba(r), dna_core::mt::rcrs_base(r)) else { continue };
        text.push_str(&format!("i{r}\tMT\t{y}\t{}\n", b as char));
        plain.push_str(&format!("i{r}\tMT\t{r}\t{}\n", b as char));
    }
    let open = |t: &str| dna_core::Genome::from_parsed(dna_core::reader::read_text(std::io::Cursor::new(t.as_bytes().to_vec())).unwrap());
    assert_eq!(open(&text).mt.numbering, Some(dna_core::mt::Numbering::Yoruba));
    assert_eq!(open(&plain).mt.numbering, Some(dna_core::mt::Numbering::Rcrs));
}

/// With the numbering of the mitochondria in doubt (`dna_core::mt::decide`), the branches read
/// past 302 and the haplogroup go down to Poco fiable, the markers' level in `source_level`;
/// the branches read only at 1-302 (the same position in both numberings) keep theirs. Sure of
/// the numbering, nothing changes.
#[test]
fn unsure_mt_numbering_lowers_the_haplogroup() {
    use dna_core::mt::{Evidence, MtNumbering, Numbering};
    let t = mt_tree();
    let c = padded(calls(&[(100, G), (200, T), (210, A), (250, C), (300, A), (400, C), (450, A)]));
    let origins = Origins::load("en");
    let sure = mt::analyse(&t, &c, &origins);
    assert_eq!((sure.haplogroup.as_str(), sure.reliability), ("H1", Reliability::Good));
    let mut same = sure.clone();
    crate::lower_for_mt_numbering(&mut same, &MtNumbering { numbering: Some(Numbering::Rcrs), evidence: Evidence::Header, doubtful: false });
    assert_eq!((same.reliability, same.source_level), (Reliability::Good, None));
    assert!(same.path.iter().all(|b| b.source_level.is_none()));
    let mut r = sure.clone();
    crate::lower_for_mt_numbering(&mut r, &MtNumbering { numbering: Some(Numbering::Rcrs), evidence: Evidence::Build, doubtful: true });
    assert_eq!((r.reliability, r.source_level), (Reliability::Poor, Some(Reliability::Good)));
    assert!(r.reasons.contains(&"mt_numbering".to_string()));
    let level = |n: &str| r.path.iter().find(|b| b.name == n).map(|b| (b.reliability, b.source_level)).unwrap();
    // N (200, 210) and R (250): 1-302, as before. H (300, 400) and H1 (450): lowered.
    let before = |n: &str| sure.path.iter().find(|b| b.name == n).map(|b| b.reliability).unwrap();
    assert_eq!(level("N"), (before("N"), None));
    assert_eq!(level("R"), (before("R"), None));
    assert_eq!(level("H"), (Reliability::Poor, Some(before("H"))));
    assert_eq!(level("H1"), (Reliability::Poor, Some(before("H1"))));
    assert!(r.path.iter().find(|b| b.name == "H1").unwrap().reasons.contains(&"mt_numbering".to_string()));
    // Not a result: nothing to lower.
    let mut none = crate::TreeResult::empty("no_data");
    crate::lower_for_mt_numbering(&mut none, &MtNumbering { numbering: Some(Numbering::Rcrs), evidence: Evidence::Build, doubtful: true });
    assert!(none.reasons.is_empty());
}

#[test]
fn strand_is_turned_only_when_unambiguous() {
    let t = mt_tree();
    // 100 is A/G: a T read is the other strand of A.
    let mut c = calls(&[(100, T), (200, C)]);
    assert_eq!(t.resolve_strand(&mut c), 1);
    assert_eq!(c[&100], A);
    assert_eq!(c[&200], C);
}
