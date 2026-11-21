//! DNA shared among several people: every pair compared as Extras does (segments identical
//! by descent and the relationship that fits them), triangulation, and the side of the family
//! of each segment you share, when your two copies have been separated.

use crate::align::Aligned;
use dna_core::Genome;
use dna_db::genetic_map::GeneticMap;
use dna_db::Store;
use dna_extras::kinship::{self, KinshipError, KinshipReport, Relationship, SegmentKind, COUNT_CM};
use dna_extras::place::Placed;
use dna_health::classic::Reliability;
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PairError {
    /// Different builds and the equivalences are not installed.
    NoLiftover,
    /// Too few positions read in both files.
    NoOverlap,
}

#[derive(Clone, Debug, Serialize)]
pub struct Pair {
    pub a: u32,
    pub b: u32,
    pub kinship: Option<KinshipReport>,
    pub error: Option<PairError>,
}

pub fn pairs(all: &[(u32, &Genome, &Placed)], map: &GeneticMap, store: &Store) -> Vec<Pair> {
    let mut out = Vec::new();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let (ia, ga, pa) = all[i];
            let (ib, gb, pb) = all[j];
            let r = if !crate::same_build(ga, pa, gb, pb) {
                Err(PairError::NoLiftover)
            } else {
                // Lengths in cM come from a GRCh37 map: elsewhere the even approximation.
                let approx = GeneticMap::approximate();
                let m = if pa.on_grch37 { map } else { &approx };
                kinship::compare(pa, pb, ga.format == gb.format, m, Some(store)).map_err(|e| match e {
                    KinshipError::NoLiftover => PairError::NoLiftover,
                    KinshipError::NoOverlap => PairError::NoOverlap,
                })
            };
            let (kinship, error) = match r {
                Ok(k) => (Some(k), None),
                Err(e) => (None, Some(e)),
            };
            out.push(Pair { a: ia, b: ib, kinship, error });
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TriangleReason {
    /// Under 12 cM: a short shared stretch can be shared by chance.
    Short,
    /// One of the three is the parent of another: it only tells the side of the family.
    ParentInvolved,
    ApproxMap,
}

/// A stretch shared at once by three people (each pair shares it): most likely inherited by
/// the three from the same ancestor.
#[derive(Clone, Debug, Serialize)]
pub struct Triangle {
    pub people: [u32; 3],
    pub chrom: String,
    pub chrom_index: u8,
    pub start: u32,
    pub end: u32,
    pub length_cm: f64,
    pub reliability: Reliability,
    pub reasons: Vec<TriangleReason>,
}

fn rank(r: Reliability) -> u8 {
    match r {
        Reliability::Good => 0,
        Reliability::Fair => 1,
        Reliability::Poor => 2,
    }
}

/// Segments of one copy shared, long enough to count.
fn counted(k: &KinshipReport) -> impl Iterator<Item = &kinship::Segment> {
    k.segments.iter().filter(|s| s.kind == SegmentKind::Half && s.length_cm >= COUNT_CM)
}

pub fn triangulate(pairs: &[Pair], map: &GeneticMap) -> Vec<Triangle> {
    let get = |a: u32, b: u32| pairs.iter().find(|p| (p.a == a && p.b == b) || (p.a == b && p.b == a)).and_then(|p| p.kinship.as_ref());
    let mut ids: Vec<u32> = pairs.iter().flat_map(|p| [p.a, p.b]).collect();
    ids.sort();
    ids.dedup();
    let mut out = Vec::new();
    for x in 0..ids.len() {
        for y in x + 1..ids.len() {
            for z in y + 1..ids.len() {
                let (a, b, c) = (ids[x], ids[y], ids[z]);
                let (Some(ab), Some(ac), Some(bc)) = (get(a, b), get(a, c), get(b, c)) else { continue };
                let parent = [ab, ac, bc].iter().any(|k| matches!(k.relationship, Relationship::ParentChild | Relationship::SamePerson));
                let approx = !ab.map_real;
                for s1 in counted(ab) {
                    for s2 in counted(ac).filter(|s| s.chrom_index == s1.chrom_index) {
                        let (lo, hi) = (s1.start.max(s2.start), s1.end.min(s2.end));
                        if lo >= hi {
                            continue;
                        }
                        for s3 in counted(bc).filter(|s| s.chrom_index == s1.chrom_index) {
                            let (lo, hi) = (lo.max(s3.start), hi.min(s3.end));
                            if lo >= hi {
                                continue;
                            }
                            let c_ix = s1.chrom_index;
                            let length_cm = (map.cm(c_ix, hi) - map.cm(c_ix, lo)).max(0.0);
                            if length_cm < COUNT_CM {
                                continue;
                            }
                            let mut reasons = Vec::new();
                            let weakest = [s1.reliability, s2.reliability, s3.reliability].into_iter().max_by_key(|r| rank(*r)).unwrap();
                            let mut reliability = if length_cm >= 12.0 { weakest } else { Reliability::Fair.max_rank(weakest) };
                            if length_cm < 12.0 {
                                reasons.push(TriangleReason::Short);
                            }
                            if parent {
                                reasons.push(TriangleReason::ParentInvolved);
                            }
                            if approx {
                                reasons.push(TriangleReason::ApproxMap);
                                reliability = Reliability::Fair.max_rank(reliability);
                            }
                            out.push(Triangle {
                                people: [a, b, c],
                                chrom: s1.chrom.clone(),
                                chrom_index: c_ix,
                                start: lo,
                                end: hi,
                                length_cm,
                                reliability,
                                reasons,
                            });
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|p, q| (p.people, p.chrom_index, p.start).cmp(&(q.people, q.chrom_index, q.start)));
    out
}

trait MaxRank {
    fn max_rank(self, other: Reliability) -> Reliability;
}

impl MaxRank for Reliability {
    /// The less trustworthy of the two.
    fn max_rank(self, other: Reliability) -> Reliability {
        if rank(self) >= rank(other) { self } else { other }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Your father's side.
    Paternal,
    Maternal,
    /// Both copies shared (siblings, double cousins).
    Both,
    Unknown,
}

/// The side of the family of a segment you share with a relative: which of your two copies
/// the relative carries along it.
#[derive(Clone, Debug, Serialize)]
pub struct SegmentSide {
    pub with: u32,
    pub chrom: String,
    pub chrom_index: u8,
    pub start: u32,
    pub end: u32,
    pub length_cm: f64,
    pub side: Side,
    /// Your separated positions inside the segment that tell the two copies apart.
    pub informative: u32,
    /// Of those, where the relative lacks your father's allele, and your mother's.
    pub off_paternal: u32,
    pub off_maternal: u32,
    pub reliability: Reliability,
}

/// Stretches of `ok` (indices), forgiving a single miss between two stretches of at least
/// `min` each, and keeping those of at least `min`.
fn runs(ok: &[bool], min: usize) -> Vec<(usize, usize)> {
    let mut raw: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < ok.len() {
        if !ok[k] {
            k += 1;
            continue;
        }
        let s = k;
        while k < ok.len() && ok[k] {
            k += 1;
        }
        raw.push((s, k - 1));
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    for r in raw {
        if let Some(last) = out.last_mut()
            && r.0 == last.1 + 2
            && last.1 + 1 - last.0 >= min
            && r.1 + 1 - r.0 >= min
        {
            last.1 = r.1;
            continue;
        }
        out.push(r);
    }
    out.retain(|r| r.1 + 1 - r.0 >= min);
    out
}

/// Informative positions a stretch of one side needs.
const SIDE_MIN: usize = 20;

/// Inside each segment you share with a relative, the stretches where the relative carries
/// all your father's alleles (paternal side), all your mother's (maternal), or both. Only
/// your separated heterozygous positions tell the two copies apart.
pub fn sides(with: u32, k: &KinshipReport, you: &Placed, other: &Aligned, alleles: &[Option<(u8, u8)>], map: &GeneticMap) -> Vec<SegmentSide> {
    let mut out = Vec::new();
    for s in k.segments.iter().filter(|s| s.kind == SegmentKind::Half) {
        let lo = you.markers.partition_point(|m| (m.chrom, m.pos) < (s.chrom_index, s.start));
        let hi = you.markers.partition_point(|m| (m.chrom, m.pos) <= (s.chrom_index, s.end));
        // (position, relative has your father's allele, has your mother's)
        let mut info: Vec<(u32, bool, bool)> = Vec::new();
        for i in lo..hi {
            let (Some((p, q)), Some(r)) = (alleles[i], other.at[i]) else { continue };
            if p != q {
                info.push((you.markers[i].pos, r.a == p || r.b == p, r.a == q || r.b == q));
            }
        }
        let p_runs = runs(&info.iter().map(|x| x.1).collect::<Vec<_>>(), SIDE_MIN);
        let m_runs = runs(&info.iter().map(|x| x.2).collect::<Vec<_>>(), SIDE_MIN);
        let inside = |rs: &[(usize, usize)], i: usize| rs.iter().any(|r| r.0 <= i && i <= r.1);
        let side_at = |i: usize| match (inside(&p_runs, i), inside(&m_runs, i)) {
            (true, true) => Side::Both,
            (true, false) => Side::Paternal,
            (false, true) => Side::Maternal,
            _ => Side::Unknown,
        };
        let mut i = 0;
        while i < info.len() {
            let side = side_at(i);
            let mut j = i;
            while j + 1 < info.len() && side_at(j + 1) == side {
                j += 1;
            }
            let (start, end) = (info[i].0, info[j].0);
            let length_cm = (map.cm(s.chrom_index, end) - map.cm(s.chrom_index, start)).max(0.0);
            let n = (j + 1 - i) as u32;
            let off_paternal = info[i..=j].iter().filter(|x| !x.1).count() as u32;
            let off_maternal = info[i..=j].iter().filter(|x| !x.2).count() as u32;
            let keep = if side == Side::Unknown { length_cm >= 5.0 } else { length_cm >= 3.0 };
            if keep {
                let reliability = match side {
                    Side::Unknown => Reliability::Poor,
                    _ if s.reliability == Reliability::Poor => Reliability::Poor,
                    _ if n >= 100 && length_cm >= 7.0 && s.reliability == Reliability::Good => Reliability::Good,
                    _ => Reliability::Fair,
                };
                out.push(SegmentSide {
                    with,
                    chrom: s.chrom.clone(),
                    chrom_index: s.chrom_index,
                    start,
                    end,
                    length_cm,
                    side,
                    informative: n,
                    off_paternal,
                    off_maternal,
                    reliability,
                });
            }
            i = j + 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_runs_forgive_single_misses() {
        let mut ok = vec![true; 60];
        ok[30] = false;
        assert_eq!(runs(&ok, 20), vec![(0, 59)]);
        ok[5] = false;
        assert_eq!(runs(&ok, 20), vec![(6, 59)]);
        assert!(runs(&[true; 10], 20).is_empty());
    }
}