//! Kinship with a relative's file: the stretches of DNA both inherited from a shared
//! ancestor (identical by descent, IBD) and the relationship that fits them. Both files
//! stay on this computer; only the positions read in both are compared.
//!
//! - Kinship coefficient, KING-robust (Manichaikul et al. 2010):
//!   (both heterozygous − 2 × opposite homozygotes) / (heterozygous in one + in the other).
//! - Half-identical segments: stretches with no opposite homozygote (one copy shared), the
//!   usual method of the genealogy tools. A single opposite homozygote between two long
//!   stretches is taken as a reading error. Fully identical segments: both copies shared
//!   (siblings).
//! - Distant relationships: the number and length of the segments of 7 cM or more,
//!   compared with what each number of meioses predicts (ERSA, Huff et al. 2011).

use crate::freq::Freqs;
use crate::place::{Marker, Placed};
use dna_db::genetic_map::GeneticMap;
use dna_health::classic::Reliability;
use serde::Serialize;

/// Segments shorter than this are not shown.
const MIN_CM: f64 = 5.0;
const MIN_MARKERS: usize = 200;
/// Segments of at least this length count for the relationship.
pub const COUNT_CM: f64 = 7.0;
/// A single mismatch is forgiven when both neighbouring stretches have this many markers.
const MERGE_SIDE: usize = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentKind {
    /// One copy shared.
    Half,
    /// Both copies shared.
    Full,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentReason {
    /// Under 7 cM: often shared by chance with people of the same origin.
    Short,
    /// Between 7 and 12 cM.
    Medium,
    FewMarkers,
    /// 1000 Genomes not installed: every marker counted as informative.
    NoFrequencies,
    ApproxMap,
}

#[derive(Clone, Debug, Serialize)]
pub struct Segment {
    pub chrom: String,
    pub chrom_index: u8,
    pub start: u32,
    pub end: u32,
    pub length_cm: f64,
    pub length_mb: f64,
    pub markers: u32,
    /// Markers where the two files could have disagreed (less common allele ≥ 5 %).
    pub informative: Option<u32>,
    pub kind: SegmentKind,
    pub reliability: Reliability,
    /// The level by its length (`crate::level`) when the markers or the map lowered it.
    pub source_level: Option<Reliability>,
    pub reasons: Vec<SegmentReason>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Relationship {
    /// The same person or an identical twin.
    SamePerson,
    ParentChild,
    FullSiblings,
    /// Grandparent, uncle or aunt, half-sibling, double first cousin.
    SecondDegree,
    /// First cousin, great-grandparent, great-uncle, half-uncle.
    ThirdDegree,
    /// Five meioses: first cousins once removed, half first cousins.
    Meioses5,
    /// Second cousins.
    Meioses6,
    Meioses7,
    /// Third cousins.
    Meioses8,
    Meioses9,
    /// Fourth cousins or more distant.
    Meioses10,
    /// Nothing beyond what unrelated people of the same origin share.
    NotDetected,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KinshipReason {
    /// Fewer than 20,000 positions read in both files (different chips).
    FewSharedMarkers,
    ApproxMap,
    /// Distant relationships overlap a lot: several fit.
    Overlapping,
    /// Close to the cut between two close relationships: the other one fits almost as well.
    Borderline,
    /// Nothing found, but distant relatives often share nothing measurable.
    DistantMayNotShow,
    /// A whole genome in VCF lists only its differences: where it lists nothing and the other
    /// file lists something, the reference was taken (`assumed_reference`).
    ReferenceAssumed,
}

#[derive(Clone, Debug, Serialize)]
pub struct KinshipReport {
    /// Positions read in both files and compared.
    pub markers: u64,
    /// Positions where the alleles did not fit (other strand, other variant).
    pub discordant: u64,
    /// Positions of the two files taken as the reference because a whole genome in VCF does
    /// not list them (`place::place_all`).
    pub assumed_reference: u64,
    pub kinship: f64,
    /// Share of the compared positions with opposite homozygotes (0 in parent and child).
    pub ibs0: f64,
    pub segments: Vec<Segment>,
    /// Half-identical segments of 7 cM or more (the usual total of the genealogy tools).
    pub total_cm: f64,
    pub count: u32,
    pub longest_cm: f64,
    /// Fully identical segments of 7 cM or more.
    pub full_cm: f64,
    pub relationship: Relationship,
    /// Other relationships that fit almost as well.
    pub alternatives: Vec<Relationship>,
    pub reliability: Reliability,
    /// The method's level (`crate::level`) when the reading lowered it.
    pub source_level: Option<Reliability>,
    pub reasons: Vec<KinshipReason>,
    pub map_real: bool,
    pub frequencies: bool,
    pub on_grch37: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum KinshipError {
    #[error("the two files are on different reference builds and the equivalences are not installed")]
    NoLiftover,
    #[error("the two files have too few positions in common")]
    NoOverlap,
}

/// Positions read in both files, alleles put on the same strand. Returns the pairs and
/// how many positions did not fit.
fn pair(a: &[Marker], b: &[Marker], same_format: bool) -> (Vec<(Marker, Marker)>, u64) {
    let mut out = Vec::new();
    let mut bad = 0u64;
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let (x, y) = (a[i], b[j]);
        match (x.chrom, x.pos).cmp(&(y.chrom, y.pos)) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                i += 1;
                j += 1;
                if !(1..=22).contains(&x.chrom) || x.haploid || y.haploid {
                    continue;
                }
                let fits = |p: &[u8]| {
                    let mut s: Vec<u8> = p.to_vec();
                    s.sort();
                    s.dedup();
                    s.len() <= 2
                };
                let palindromic = |m: &Marker| m.a != m.b && 3 - m.a == m.b;
                if fits(&[x.a, x.b, y.a, y.b]) {
                    // A/T or C/G from two different companies may be on opposite strands: also
                    // two opposite homozygotes (AA and TT), which may be the same genotype.
                    if !same_format && palindromic_pair(&x, &y) {
                        continue;
                    }
                    out.push((x, y));
                } else if fits(&[x.a, x.b, 3 - y.a, 3 - y.b]) && !palindromic(&x) {
                    out.push((x, Marker { a: 3 - y.a, b: 3 - y.b, ..y }));
                } else {
                    bad += 1;
                }
            }
        }
    }
    (out, bad)
}

/// The alleles of both markers are the two bases of an A/T or C/G pair (`AT` and `AA`, `AA`
/// and `TT`…): on the other strand of one file they read the same. Two equal homozygotes are
/// left aside: nothing tells an A/T position from an A/G one there.
pub fn palindromic_pair(x: &Marker, y: &Marker) -> bool {
    let v = [x.a, x.b, y.a, y.b];
    v.iter().all(|&c| c == v[0] || c == 3 - v[0]) && v.iter().any(|&c| c != v[0])
}

fn ibs(x: &Marker, y: &Marker) -> u8 {
    let (mut p, mut q) = ([x.a, x.b], [y.a, y.b]);
    p.sort();
    q.sort();
    if p == q {
        return 2;
    }
    if p.iter().any(|v| q.contains(v)) {
        return 1;
    }
    0
}

/// Stretches where `ok` holds, forgiving isolated misses between two long stretches.
fn runs(ok: &[bool]) -> Vec<(usize, usize)> {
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
        if let Some(last) = out.last_mut() {
            let gap = r.0 - last.1 - 1;
            if gap == 1 && last.1 + 1 - last.0 >= MERGE_SIDE && r.1 + 1 - r.0 >= MERGE_SIDE {
                last.1 = r.1;
                continue;
            }
        }
        out.push(r);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn segment(pairs: &[(Marker, Marker)], s: usize, e: usize, kind: SegmentKind, map: &GeneticMap, freqs: Option<&Freqs>) -> Option<Segment> {
    let (first, last) = (pairs[s].0, pairs[e].0);
    let markers = e + 1 - s;
    let length_cm = (map.cm(first.chrom, last.pos) - map.cm(first.chrom, first.pos)).max(0.0);
    if length_cm < MIN_CM || markers < MIN_MARKERS {
        return None;
    }
    let informative = freqs.filter(|f| !f.is_empty()).map(|f| {
        pairs[s..=e].iter().filter(|(x, _)| f.maf(x.chrom, x.pos).is_some_and(|m| m >= 0.05)).count() as u32
    });
    let support = informative.map(|i| i as usize).unwrap_or(markers * 6 / 10);
    let mut reasons = Vec::new();
    if length_cm < COUNT_CM {
        reasons.push(SegmentReason::Short);
    } else if length_cm < 12.0 {
        reasons.push(SegmentReason::Medium);
    }
    if support < 300 {
        reasons.push(SegmentReason::FewMarkers);
    }
    if informative.is_none() {
        reasons.push(SegmentReason::NoFrequencies);
    }
    if !map.real {
        reasons.push(SegmentReason::ApproxMap);
    }
    // The method (`crate::level`): by length, the usual cuts of the genealogy tools (under
    // 7 cM often shared by chance, from 12 cM almost always inherited: Durand et al. 2014,
    // ISOGG). The reading: informative markers and the genetic map.
    let method = if length_cm >= 12.0 {
        Reliability::Good
    } else if length_cm >= COUNT_CM {
        Reliability::Fair
    } else {
        Reliability::Poor
    };
    let mut reading = if support >= 500 {
        Reliability::Good
    } else if support >= 300 {
        Reliability::Fair
    } else {
        Reliability::Poor
    };
    if !map.real {
        reading = crate::level::worse(reading, Reliability::Fair);
    }
    let (reliability, source_level) = crate::level::with_reading(method, reading);
    Some(Segment {
        chrom: crate::chrom_label(first.chrom),
        chrom_index: first.chrom,
        start: first.pos,
        end: last.pos,
        length_cm,
        length_mb: (last.pos - first.pos) as f64 / 1e6,
        markers: markers as u32,
        informative,
        kind,
        reliability,
        source_level,
        reasons,
    })
}

pub fn compare(a: &Placed, b: &Placed, same_format: bool, map: &GeneticMap, store: Option<&dna_db::Store>) -> Result<KinshipReport, KinshipError> {
    let (pairs, discordant) = pair(&a.markers, &b.markers, same_format);
    if pairs.len() < 1000 {
        return Err(KinshipError::NoOverlap);
    }
    let freqs = store.and_then(|s| {
        if !a.on_grch37 {
            return None;
        }
        let wanted: Vec<(u8, u32)> = pairs.iter().map(|(x, _)| (x.chrom, x.pos)).collect();
        Freqs::load(s, &wanted)
    });
    let mut r = analyse_pairs(&pairs, discordant, map, freqs.as_ref(), a.on_grch37);
    r.assumed_reference = a.assumed + b.assumed;
    if r.assumed_reference > 0 {
        r.reasons.push(KinshipReason::ReferenceAssumed);
    }
    Ok(r)
}

fn analyse_pairs(pairs: &[(Marker, Marker)], discordant: u64, map: &GeneticMap, freqs: Option<&Freqs>, on_grch37: bool) -> KinshipReport {
    let (mut both_het, mut opp, mut het_a, mut het_b) = (0u64, 0u64, 0u64, 0u64);
    for (x, y) in pairs {
        het_a += x.het() as u64;
        het_b += y.het() as u64;
        if x.het() && y.het() {
            both_het += 1;
        }
        if ibs(x, y) == 0 {
            opp += 1;
        }
    }
    let kinship = (both_het as f64 - 2.0 * opp as f64) / (het_a + het_b).max(1) as f64;
    let ibs0 = opp as f64 / pairs.len() as f64;
    let mut segments = Vec::new();
    let mut i = 0;
    while i < pairs.len() {
        let c = pairs[i].0.chrom;
        let j = i + pairs[i..].partition_point(|p| p.0.chrom == c);
        let chunk = &pairs[i..j];
        let half: Vec<bool> = chunk.iter().map(|(x, y)| ibs(x, y) > 0).collect();
        for (s, e) in runs(&half) {
            segments.extend(segment(chunk, s, e, SegmentKind::Half, map, freqs));
        }
        let full: Vec<bool> = chunk.iter().map(|(x, y)| ibs(x, y) == 2).collect();
        for (s, e) in runs(&full) {
            segments.extend(segment(chunk, s, e, SegmentKind::Full, map, freqs));
        }
        i = j;
    }
    let counted = |k: SegmentKind| segments.iter().filter(move |s: &&Segment| s.kind == k && s.length_cm >= COUNT_CM);
    let total_cm: f64 = counted(SegmentKind::Half).map(|s| s.length_cm).fold(0.0, |a, b| a + b);
    let count = counted(SegmentKind::Half).count() as u32;
    let longest_cm = counted(SegmentKind::Half).map(|s| s.length_cm).fold(0.0, f64::max);
    let full_cm: f64 = counted(SegmentKind::Full).map(|s| s.length_cm).fold(0.0, |a, b| a + b);
    let lengths: Vec<f64> = counted(SegmentKind::Half).map(|s| s.length_cm).collect();
    let (relationship, alternatives, borderline) = relationship(kinship, ibs0, full_cm, &lengths);
    let mut reasons = Vec::new();
    // The method (`crate::level`): a KING degree clear of its cuts is reliable, one near a cut
    // doubtful; ERSA tells second cousins (6 meioses) well and more distant relationships
    // poorly (Huff et al. 2011), and finding nothing does not rule out a distant relative.
    let method = match relationship {
        Relationship::SamePerson | Relationship::ParentChild | Relationship::FullSiblings | Relationship::SecondDegree | Relationship::ThirdDegree => {
            if borderline { Reliability::Fair } else { Reliability::Good }
        }
        Relationship::Meioses5 | Relationship::Meioses6 | Relationship::NotDetected => Reliability::Fair,
        _ => Reliability::Poor,
    };
    let mut reliability = method;
    if borderline {
        reasons.push(KinshipReason::Borderline);
    } else if !alternatives.is_empty() {
        reasons.push(KinshipReason::Overlapping);
    }
    if relationship == Relationship::NotDetected {
        reasons.push(KinshipReason::DistantMayNotShow);
    }
    // The reading lowers it a level each: few positions in common, no genetic map.
    let down = crate::level::down;
    if pairs.len() < 20_000 {
        reasons.push(KinshipReason::FewSharedMarkers);
        reliability = down(reliability);
    }
    if !map.real {
        reasons.push(KinshipReason::ApproxMap);
        if !matches!(relationship, Relationship::SamePerson | Relationship::ParentChild | Relationship::FullSiblings) {
            reliability = down(reliability);
        }
    }
    segments.sort_by_key(|a| (a.chrom_index, a.start));
    KinshipReport {
        markers: pairs.len() as u64,
        discordant,
        assumed_reference: 0,
        kinship,
        ibs0,
        segments,
        total_cm,
        count,
        longest_cm,
        full_cm,
        relationship,
        alternatives,
        reliability,
        source_level: (reliability != method).then_some(method),
        reasons,
        map_real: map.real,
        frequencies: freqs.is_some_and(|f| !f.is_empty()),
        on_grch37,
    }
}

/// Opposite homozygotes of parent and child: reading errors only, well under this share.
const PARENT_IBS0: f64 = 0.002;
/// Full siblings share nothing in about a quarter of the genome, where opposite homozygotes
/// show up as between unrelated people: 0.011-0.020 of the positions of a chip (1000
/// Genomes, `docs/aciertos-extras.md`). From here, they cannot be parent and child.
const SIBLING_IBS0: f64 = 0.005;
/// A kinship coefficient this close to a cut (on a log2 scale, about 11 %) fits the
/// neighbouring degree almost as well.
const NEAR_CUT_LOG2: f64 = 0.15;

fn near(kinship: f64, cut: f64) -> bool {
    kinship > 0.0 && (kinship / cut).log2().abs() < NEAR_CUT_LOG2
}

/// KING degrees for close relatives (kinship 1/2, 1/4, 1/8, 1/16, cut halfway on a log
/// scale), ERSA for the rest. Also the other relationships that fit almost as well, and
/// whether that is because the figures sit close to a cut between two close relationships.
fn relationship(kinship: f64, ibs0: f64, full_cm: f64, lengths: &[f64]) -> (Relationship, Vec<Relationship>, bool) {
    use Relationship::*;
    // Close relationships and the cut below each one.
    const CUTS: [(f64, Relationship); 4] = [(0.354, SamePerson), (0.177, ParentChild), (0.0884, SecondDegree), (0.0442, ThirdDegree)];
    let first_degree = |ibs0: f64| -> (Relationship, Option<Relationship>) {
        // Parent and child share one copy everywhere: no opposite homozygotes. The stretches
        // with both copies shared do not decide: a child of related parents shares both copies
        // with a parent in places (HG03673 and HG03948 of 1000 Genomes, 552 cM).
        if ibs0 < PARENT_IBS0 {
            (ParentChild, None)
        } else if ibs0 >= SIBLING_IBS0 {
            (FullSiblings, None)
        } else if full_cm < 300.0 {
            (ParentChild, Some(FullSiblings))
        } else {
            (FullSiblings, Some(ParentChild))
        }
    };
    if let Some(k) = CUTS.iter().position(|(cut, _)| kinship >= *cut) {
        let main = if CUTS[k].1 == ParentChild { first_degree(ibs0) } else { (CUTS[k].1, None) };
        let mut alt: Vec<Relationship> = main.1.into_iter().collect();
        // Just above its cut: the degree below; just under the cut above: the degree above.
        let below = CUTS.get(k + 1).map(|c| c.1).unwrap_or(Meioses5);
        let below = if below == ParentChild { first_degree(ibs0).0 } else { below };
        if near(kinship, CUTS[k].0) {
            alt.push(below);
        }
        if k > 0 && near(kinship, CUTS[k - 1].0) {
            let above = if CUTS[k - 1].1 == ParentChild { first_degree(ibs0).0 } else { CUTS[k - 1].1 };
            alt.push(above);
        }
        alt.retain(|r| *r != main.0);
        alt.dedup();
        let borderline = !alt.is_empty();
        return (main.0, alt, borderline);
    }
    let ll = ersa(lengths);
    let best = ll.iter().cloned().fold((0usize, f64::NEG_INFINITY), |m, (d, l)| if l > m.1 { (d, l) } else { m });
    let unrelated = ersa_unrelated(lengths);
    // Just under the cut of the third degree.
    let third = near(kinship, CUTS[3].0);
    if best.1 < unrelated + 1.0 {
        return if third { (NotDetected, vec![ThirdDegree], true) } else { (NotDetected, vec![], false) };
    }
    let code = |d: usize| match d {
        0..=4 => ThirdDegree,
        5 => Meioses5,
        6 => Meioses6,
        7 => Meioses7,
        8 => Meioses8,
        9 => Meioses9,
        _ => Meioses10,
    };
    let main = code(best.0);
    let mut alt: Vec<Relationship> = ll.iter().filter(|(d, l)| *d != best.0 && *l >= best.1 - 2.0).map(|(d, _)| code(*d)).collect();
    if third {
        alt.insert(0, ThirdDegree);
    }
    alt.retain(|r| *r != main);
    alt.dedup();
    // ERSA's third degree with a kinship under KING's cut for it: the two methods disagree.
    if main == ThirdDegree && !alt.contains(&Meioses5) {
        alt.push(Meioses5);
    }
    let borderline = (third && main != ThirdDegree) || main == ThirdDegree;
    (main, alt, borderline)
}

const R: f64 = 35.28;
const C: f64 = 22.0;
/// Segments of 7 cM or more that unrelated people of the same origin share, and their mean
/// excess length over 7 cM.
const BG_RATE: f64 = 0.3;
const BG_MEAN: f64 = 2.0;

fn poisson_ll(n: usize, mu: f64) -> f64 {
    let n = n as f64;
    n * mu.ln() - mu - (1..=n as usize).map(|k| (k as f64).ln()).sum::<f64>()
}

/// Log-likelihood of the segments (≥ 7 cM) for 4 to 12 meioses with two shared ancestors.
fn ersa(lengths: &[f64]) -> Vec<(usize, f64)> {
    (4..=12usize)
        .map(|d| {
            let df = d as f64;
            let mu = 2.0 * (R * df + C) / 2f64.powi(d as i32 - 1) * (-df * COUNT_CM / 100.0).exp();
            let total = mu + BG_RATE;
            let mut l = poisson_ll(lengths.len(), total);
            for &x in lengths {
                let ex = x - COUNT_CM;
                let fr = df / 100.0 * (-df * ex / 100.0).exp();
                let fb = 1.0 / BG_MEAN * (-ex / BG_MEAN).exp();
                l += ((mu * fr + BG_RATE * fb) / total).ln();
            }
            (d, l)
        })
        .collect()
}

fn ersa_unrelated(lengths: &[f64]) -> f64 {
    let mut l = poisson_ll(lengths.len(), BG_RATE);
    for &x in lengths {
        l += (1.0 / BG_MEAN * (-(x - COUNT_CM) / BG_MEAN).exp()).ln();
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(seed: u64, n: usize) -> Vec<[u8; 2]> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                [(s % 2) as u8 * 2, ((s >> 8) % 2) as u8 * 2]
            })
            .collect()
    }

    fn markers(g: &[[u8; 2]]) -> Vec<Marker> {
        g.iter()
            .enumerate()
            .map(|(i, x)| Marker { chrom: 1 + (i / 5000) as u8, pos: 1_000_000 + (i % 5000) as u32 * 40_000, a: x[0], b: x[1], haploid: false })
            .collect()
    }

    #[test]
    fn same_person_and_unrelated() {
        let map = GeneticMap::approximate();
        let a = markers(&person(1, 50_000));
        let b = markers(&person(99, 50_000));
        let pa = Placed { markers: a.clone(), on_grch37: true, assumed: 0 };
        let same = compare(&pa, &Placed { markers: a.clone(), on_grch37: true, assumed: 0 }, true, &map, None).unwrap();
        assert_eq!(same.relationship, Relationship::SamePerson);
        let other = compare(&pa, &Placed { markers: b, on_grch37: true, assumed: 0 }, true, &map, None).unwrap();
        assert_eq!(other.relationship, Relationship::NotDetected, "{}", other.kinship);
        assert!(other.total_cm < 1.0);
    }

    #[test]
    fn child_shares_one_copy_everywhere() {
        let map = GeneticMap::approximate();
        let p = person(5, 50_000);
        let o = person(77, 50_000);
        let child: Vec<[u8; 2]> = p.iter().zip(&o).enumerate().map(|(i, (x, y))| [x[i % 2], y[0]]).collect();
        let r = compare(
            &Placed { markers: markers(&p), on_grch37: true, assumed: 0 },
            &Placed { markers: markers(&child), on_grch37: true, assumed: 0 },
            true,
            &map,
            None,
        )
        .unwrap();
        assert_eq!(r.relationship, Relationship::ParentChild, "kinship {} ibs0 {}", r.kinship, r.ibs0);
        assert!(r.total_cm > 500.0);
    }

    #[test]
    fn single_errors_are_forgiven() {
        let mut ok = vec![true; 400];
        ok[200] = false;
        assert_eq!(runs(&ok), vec![(0, 399)]);
        ok[10] = false;
        assert_eq!(runs(&ok), vec![(0, 9), (11, 399)]);
    }

    /// IBS0 tells parent and child from siblings, also when the child's parents are related
    /// (both copies shared with a parent in places); figures close to a cut offer the
    /// neighbouring degree.
    #[test]
    fn first_degree_and_cuts() {
        // HG03948 and HG03673 of 1000 Genomes: parent and child, 552 cM with both copies shared.
        let (r, alt, near) = relationship(0.25, 0.0001, 552.0, &[]);
        assert_eq!((r, alt.is_empty(), near), (Relationship::ParentChild, true, false));
        let (r, alt, _) = relationship(0.25, 0.015, 800.0, &[]);
        assert_eq!((r, alt.is_empty()), (Relationship::FullSiblings, true));
        // Between both: the other one as the alternative.
        let (r, alt, near) = relationship(0.25, 0.003, 0.0, &[]);
        assert_eq!((r, alt, near), (Relationship::ParentChild, vec![Relationship::FullSiblings], true));
        let (r, alt, _) = relationship(0.25, 0.003, 700.0, &[]);
        assert_eq!((r, alt), (Relationship::FullSiblings, vec![Relationship::ParentChild]));
        // HG01983 and HG01936: second degree, kinship 0.082 just under the cut of 0.0884.
        let (r, alt, near) = relationship(0.082, 0.02, 0.0, &[]);
        assert_eq!((r, alt, near), (Relationship::ThirdDegree, vec![Relationship::SecondDegree], true));
        let (r, alt, _) = relationship(0.13, 0.02, 0.0, &[]);
        assert_eq!((r, alt.is_empty()), (Relationship::SecondDegree, true));
        let (r, alt, _) = relationship(0.18, 0.001, 0.0, &[]);
        assert_eq!((r, alt), (Relationship::ParentChild, vec![Relationship::SecondDegree]));
    }

    #[test]
    fn ersa_prefers_close_for_many_long_segments() {
        // About 230 cM in 10 segments: what second cousins share on average.
        let some: Vec<f64> = vec![40.0, 35.0, 30.0, 25.0, 25.0, 20.0, 18.0, 15.0, 12.0, 10.0];
        let (r, _, _) = relationship(0.01, 0.03, 0.0, &some);
        assert!(matches!(r, Relationship::Meioses5 | Relationship::Meioses6 | Relationship::Meioses7), "{r:?}");
        // About 850 cM in 28 segments: first cousins.
        let many: Vec<f64> = vec![30.0; 28];
        let (r, _, _) = relationship(0.03, 0.03, 0.0, &many);
        assert!(matches!(r, Relationship::ThirdDegree | Relationship::Meioses5), "{r:?}");
        // ERSA's third degree under KING's cut: doubtful, with the next one as alternative.
        let (r, alt, near) = relationship(0.03, 0.03, 0.0, &many);
        if r == Relationship::ThirdDegree {
            assert!(near && alt.contains(&Relationship::Meioses5));
        }
        let x = |a, b| Marker { chrom: 1, pos: 1, a, b, haploid: false };
        // AA and TT, AT and AA: A/T; AA and AA, AG and AA: not.
        assert!(palindromic_pair(&x(0, 0), &x(3, 3)) && palindromic_pair(&x(0, 3), &x(0, 0)));
        assert!(!palindromic_pair(&x(0, 0), &x(0, 0)) && !palindromic_pair(&x(0, 2), &x(0, 0)));
        let few = vec![9.0];
        let (r, _, _) = relationship(0.0, 0.03, 0.0, &few);
        assert!(matches!(r, Relationship::Meioses8 | Relationship::Meioses9 | Relationship::Meioses10 | Relationship::NotDetected), "{r:?}");
    }
}
