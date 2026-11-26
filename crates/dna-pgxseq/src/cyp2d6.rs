//! CYP2D6 from the reads of a whole genome (see the crate documentation for the method).
//!
//! Coordinates inside this file are those of GRCh38 (the ones CPIC and PharmVar use); a file on
//! GRCh37 is moved with a constant shift per locus, checked against the sequence of both
//! builds (`tools/pgx/d6d7_table.py` builds the table of the two genes).

use crate::{walk, Aligned, Confidence, Indel, PgxError};
use dna_core::{Build, Chrom};
use dna_seq::AlignmentFile;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// How much deeper than the stretches around it the two genes read (the aligners pile more reads
/// on a region that has a third, half-similar copy, CYP2D8P): measured on genomes with known copies.
const DEPTH_FACTOR: f64 = 1.15;

const TABLE: &str = include_str!("../data/d6d7.tsv");

/// Where the two genes differ by one base (GRCh38, plus strand).
struct SSite {
    p6: u32,
    b6: u8,
    b7: u8,
}

struct Seg {
    a6: u32,
    e6: u32,
    a7: u32,
}

/// From GRCh38 to the file's build at one locus: the stretches (`#piece`, GRCh38 first and
/// last position and the shift there; GRCh37 has small indels against GRCh38, so CYP2D7 goes
/// in three) and, outside them, one shift (`#shift`).
#[derive(Clone, Debug, Default)]
struct Shift {
    pieces: Vec<(u32, u32, i64)>,
    default: i64,
}

impl Shift {
    fn of(&self, p38: u32) -> i64 {
        self.pieces.iter().find(|(lo, hi, _)| (*lo..=*hi).contains(&p38)).map_or(self.default, |x| x.2)
    }

    /// A GRCh38 position on the file's build.
    fn to_build(&self, p38: u32) -> u32 {
        (p38 as i64 + self.of(p38)).max(1) as u32
    }

    /// A position of the file's build on GRCh38.
    fn to_38(&self, p: u32) -> u32 {
        let p = p as i64;
        let s = self.pieces.iter().find(|(lo, hi, s)| (*lo as i64 + s..=*hi as i64 + s).contains(&p)).map_or(self.default, |x| x.2);
        (p - s).max(0) as u32
    }
}

struct Axis {
    sites: Vec<SSite>,
    shift6: Shift,
    shift7: Shift,
    d6: (u32, u32),
    d7: (u32, u32),
    /// Position of CYP2D7 (GRCh38) -> position of CYP2D6 it pairs with (0 = none), from `d7.0`.
    map7: Vec<u32>,
    /// Is this position of CYP2D6 inside a homologous stretch, from `d6.0`.
    in_seg6: Vec<bool>,
    cols: u32,
    s_index: HashMap<u32, usize>,
}

fn axis() -> &'static Axis {
    static A: OnceLock<Axis> = OnceLock::new();
    A.get_or_init(|| {
        let (mut sites, mut segs) = (vec![], vec![]);
        let (mut shift6, mut shift7, mut d6, mut d7) = (Shift::default(), Shift::default(), (0u32, 0u32), (0u32, 0u32));
        for l in TABLE.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            match f[0] {
                "#shift" => {
                    shift6.default = f[2].parse().unwrap();
                    shift7.default = f[3].parse().unwrap();
                }
                "#piece" if f.len() >= 6 && f[1] == "GRCh37" => {
                    let piece = (f[3].parse().unwrap(), f[4].parse().unwrap(), f[5].parse().unwrap());
                    if f[2] == "d6" { &mut shift6 } else { &mut shift7 }.pieces.push(piece);
                }
                "#d6" => d6 = (f[1].parse().unwrap(), f[2].parse().unwrap()),
                "#d7" => d7 = (f[1].parse().unwrap(), f[2].parse().unwrap()),
                "S" => sites.push(SSite { p6: f[1].parse().unwrap(), b6: f[2].as_bytes()[0], b7: f[4].as_bytes()[0] }),
                "A" => segs.push(Seg { a6: f[1].parse().unwrap(), e6: f[2].parse().unwrap(), a7: f[3].parse().unwrap() }),
                _ => {}
            }
        }
        let mut map7 = vec![0u32; (d7.1 - d7.0 + 1) as usize];
        let mut in_seg6 = vec![false; (d6.1 - d6.0 + 1) as usize];
        let mut cols = 0;
        for s in &segs {
            for p in s.a6..=s.e6 {
                in_seg6[(p - d6.0) as usize] = true;
                let q = s.a7 + (p - s.a6);
                if q >= d7.0 && q <= d7.1 {
                    map7[(q - d7.0) as usize] = p;
                }
                cols += 1;
            }
        }
        let s_index = sites.iter().enumerate().map(|(i, s)| (s.p6, i)).collect();
        Axis { sites, shift6, shift7, d6, d7, map7, in_seg6, cols, s_index }
    })
}

/// The three stretches of the gene whose share of CYP2D6 is followed, 5' to 3': exon 1 with
/// intron 1 (where the break of *68 lies), the body (exons 2 to 8 and the introns between)
/// and the cluster of exon 9 (the part CYP2D7 gives to *36).
const GROUPS: [(&str, u32, u32); 3] = [("five", 42_129_950, 42_130_810), ("body", 42_126_700, 42_129_949), ("exon9", 42_126_499, 42_126_699)];

fn group_of(p: u32) -> Option<usize> {
    GROUPS.iter().position(|g| p >= g.1 && p <= g.2)
}

/// One change that defines a star allele.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Single base, GRCh38 position, reference base and the base of the allele.
    Snv { pos: u32, reference: u8, alt: u8 },
    Deletion { pos: u32, len: u32 },
    /// Insertion or duplication of `len` bases after `pos`.
    Insertion { pos: u32, len: u32 },
}

/// A star allele as CPIC / PharmVar define it.
#[derive(Clone, Debug)]
pub struct StarDef {
    pub name: String,
    pub changes: Vec<Change>,
    /// Changes the allele may carry (CPIC gives an ambiguity code there).
    pub optional: Vec<Change>,
    /// Some change of the definition cannot be read from the reads (a repeat).
    pub unread: bool,
    /// Mean of the frequencies CPIC gives for the allele in its populations (0 when none).
    pub max_frequency: f64,
    /// Activity value CPIC gives to the allele (`None` when unknown).
    pub activity: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cyp2d6Note {
    /// Under 20x in the gene: counts are noisy.
    LowDepth,
    /// A copy number far from a whole number: the count of copies may be wrong.
    FuzzyCopyNumber,
    /// Variants found that no allele explains.
    UnexplainedVariants,
    /// Several sets of alleles explain the same variants (the phase cannot be told).
    AmbiguousAlleles,
    /// Two copies of the gene could be two normal copies or one deletion with a duplication.
    DeletionHidden,
    /// Positions that define alleles were read by too few reads.
    FewReadsAtVariants,
}

#[derive(Clone, Debug, Serialize)]
pub struct Cyp2d6Result {
    /// Star alleles of the gene copies (a deletion is `*5`), one entry per copy.
    pub copies: Vec<String>,
    /// `*1/*36+*10`, `*2x2/*71`…
    pub diplotype: String,
    /// Copies of CYP2D6 and CYP2D7 together (4 for a normal genome).
    pub total_copies: f64,
    /// Copies of CYP2D6 along the gene (5' to 3'), as measured.
    pub profile: Vec<f64>,
    pub baseline_depth: f64,
    pub gene_depth: f64,
    pub confidence: Confidence,
    pub notes: Vec<Cyp2d6Note>,
    /// Variants the reads show, as `pos:alt:copies`, for the detailed view.
    pub variants: Vec<String>,
    pub unexplained: Vec<String>,
    pub alternatives: u32,
    /// How the alleles were chosen, for the detailed view.
    pub detail: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum VKey {
    Snv(usize, u8),
    Ind(usize),
}

fn base_idx(b: u8) -> Option<usize> {
    match b {
        b'A' => Some(0),
        b'C' => Some(1),
        b'G' => Some(2),
        b'T' => Some(3),
        _ => None,
    }
}

const BASES: [u8; 4] = *b"ACGT";

#[derive(Default)]
struct Acc {
    seg_bases: u64,
    n6: Vec<u32>,
    n7: Vec<u32>,
    counts: Vec<[u32; 4]>,
    /// The same, reads placed on CYP2D7 only.
    counts7: Vec<[u32; 4]>,
    /// The same, reads that the other differing sites of the read say come from CYP2D6.
    counts_d6: Vec<[u32; 4]>,
    ind_cover: Vec<u32>,
    ind_support: Vec<u32>,
    ind_cover_d6: Vec<u32>,
    ind_support_d6: Vec<u32>,
    reads: u64,
}

struct Plan {
    snv_pos: Vec<u32>,
    snv_ref: Vec<u8>,
    snv_at: HashMap<u32, usize>,
    inds: Vec<(u32, u32, bool)>,
}

fn plan(defs: &[StarDef]) -> Plan {
    let mut p = Plan { snv_pos: vec![], snv_ref: vec![], snv_at: HashMap::new(), inds: vec![] };
    for d in defs {
        for c in d.changes.iter().chain(&d.optional) {
            match *c {
                Change::Snv { pos, reference, .. } => {
                    if !p.snv_at.contains_key(&pos) {
                        p.snv_at.insert(pos, p.snv_pos.len());
                        p.snv_pos.push(pos);
                        p.snv_ref.push(reference);
                    }
                }
                Change::Deletion { pos, len } => {
                    if !p.inds.contains(&(pos, len, false)) {
                        p.inds.push((pos, len, false));
                    }
                }
                Change::Insertion { pos, len } => {
                    if !p.inds.contains(&(pos, len, true)) {
                        p.inds.push((pos, len, true));
                    }
                }
            }
        }
    }
    p
}

/// Reads one window and adds what it shows to `acc`. `second` = the CYP2D7 locus.
fn read_window(file: &AlignmentFile, contig: &str, second: bool, shift: &Shift, lo38: u32, hi38: u32, plan: &Plan, acc: &mut Acc) -> Result<(), PgxError> {
    let ax = axis();
    let mut rr = file.reader()?;
    let to_build = |p: u32| shift.to_build(p);
    let mut bases: Vec<Aligned> = vec![];
    let mut inds: Vec<Indel> = vec![];
    let mut mapped: Vec<(u32, u8, u8)> = vec![];
    file.for_each_in(&mut rr, contig, to_build(lo38), to_build(hi38), &mut |r| {
        let Some((start, end)) = walk(r, &mut bases, &mut inds) else { return true };
        acc.reads += 1;
        // To the CYP2D6 axis (GRCh38).
        mapped.clear();
        for b in &bases {
            let p38 = shift.to_38(b.pos);
            if !second {
                if p38 >= ax.d6.0 && p38 <= ax.d6.1 {
                    mapped.push((p38, b.base, b.qual));
                    if ax.in_seg6[(p38 - ax.d6.0) as usize] {
                        acc.seg_bases += 1;
                    }
                }
            } else if p38 >= ax.d7.0 && p38 <= ax.d7.1 {
                let q = ax.map7[(p38 - ax.d7.0) as usize];
                if q != 0 {
                    mapped.push((q, b.base, b.qual));
                    acc.seg_bases += 1;
                }
            }
        }
        // Votes of the sites where the genes differ: which gene does the read come from?
        let (mut v6, mut v7) = (0u32, 0u32);
        for &(p, b, q) in &mapped {
            if q < 15 {
                continue;
            }
            if let Some(&i) = ax.s_index.get(&p) {
                let s = &ax.sites[i];
                if b == s.b6 {
                    acc.n6[i] += 1;
                    v6 += 1;
                } else if b == s.b7 {
                    acc.n7[i] += 1;
                    v7 += 1;
                }
            }
        }
        for &(p, b, q) in &mapped {
            if q < 20 {
                continue;
            }
            if let (Some(&i), Some(k)) = (plan.snv_at.get(&p), base_idx(b)) {
                acc.counts[i][k] += 1;
                if second {
                    acc.counts7[i][k] += 1;
                }
                // Which gene is the read from, judging by the other differing sites?
                let (mut o6, mut o7) = (v6, v7);
                if let Some(&si) = ax.s_index.get(&p) {
                    if b == ax.sites[si].b6 {
                        o6 -= 1;
                    } else if b == ax.sites[si].b7 {
                        o7 -= 1;
                    }
                }
                if o6 > 0 && o7 == 0 {
                    acc.counts_d6[i][k] += 1;
                }
            }
        }
        // Indels, only from reads placed on CYP2D6.
        if !second && !plan.inds.is_empty() {
            let s38 = shift.to_38(start);
            let e38 = shift.to_38(end);
            for (k, &(pos, len, ins)) in plan.inds.iter().enumerate() {
                if s38 + 2 <= pos && e38 > pos + len {
                    acc.ind_cover[k] += 1;
                    // An aligner may place an indel of a repeat anywhere in it.
                    let hit = inds.iter().any(|d| {
                        let dp = shift.to_38(d.pos);
                        d.insertion == ins && d.len == len && dp + 8 >= pos && dp <= pos + 8
                    });
                    if hit {
                        acc.ind_support[k] += 1;
                    }
                    if v6 > 0 && v7 == 0 {
                        acc.ind_cover_d6[k] += 1;
                        if hit {
                            acc.ind_support_d6[k] += 1;
                        }
                    }
                }
            }
        }
        true
    })?;
    Ok(())
}

/// Mean depth per position of a stretch of the same chromosome (median of 5 kb pieces).
fn flank_depth(file: &AlignmentFile, contig: &str, shift: &Shift, lo38: u32, hi38: u32) -> Result<f64, PgxError> {
    let mut rr = file.reader()?;
    let to_build = |p: u32| shift.to_build(p);
    let piece = 5_000u32;
    let n = ((hi38 - lo38) / piece) as usize;
    let mut sums = vec![0u64; n];
    let (mut bases, mut inds) = (vec![], vec![]);
    file.for_each_in(&mut rr, contig, to_build(lo38), to_build(hi38), &mut |r| {
        let Some(_) = walk(r, &mut bases, &mut inds) else { return true };
        for b in bases.iter() {
            let p38 = shift.to_38(b.pos);
            if p38 >= lo38 {
                let k = ((p38 - lo38) / piece) as usize;
                if k < n {
                    sums[k] += 1;
                }
            }
        }
        true
    })?;
    let mut v: Vec<f64> = sums.iter().map(|&s| s as f64 / piece as f64).collect();
    Ok(crate::median(&mut v))
}

#[derive(Clone)]
struct Cand {
    idx: usize,
    /// What choosing the allele costs.
    cost: f64,
    vars: Vec<usize>,
    /// Variants the allele takes if they are there.
    opt: Vec<usize>,
}

/// Steps of the search for the set of alleles before it stops (`Search::truncated`).
const SOLVER_STEPS: u32 = 400_000;

struct Solver<'a> {
    cands: &'a [Cand],
    /// What leaving one copy of a variant unexplained costs.
    weight: &'a [f64],
    nodes: u32,
    best: Vec<(f64, Vec<usize>)>,
    best_cost: f64,
}

impl Solver<'_> {
    fn go(&mut self, rem: &mut Vec<i32>, k: usize, chosen: &mut Vec<usize>, cost: f64) {
        self.nodes += 1;
        if self.nodes > SOLVER_STEPS || cost > self.best_cost + 1e-9 {
            return;
        }
        let Some(v) = rem.iter().position(|&x| x > 0) else {
            if cost < self.best_cost - 1e-9 {
                self.best_cost = cost;
                self.best.clear();
            }
            let mut c = chosen.clone();
            c.sort();
            if !self.best.iter().any(|(_, x)| *x == c) {
                self.best.push((cost, c));
            }
            return;
        };
        if k > 0 {
            for cand in self.cands {
                if !(cand.vars.contains(&v) || cand.opt.contains(&v)) || !cand.vars.iter().all(|&x| rem[x] > 0) {
                    continue;
                }
                for &x in &cand.vars {
                    rem[x] -= 1;
                }
                let taken: Vec<usize> = cand.opt.iter().copied().filter(|&x| rem[x] > 0).collect();
                for &x in &taken {
                    rem[x] -= 1;
                }
                chosen.push(cand.idx);
                self.go(rem, k - 1, chosen, cost + cand.cost);
                chosen.pop();
                for &x in &taken {
                    rem[x] += 1;
                }
                for &x in &cand.vars {
                    rem[x] += 1;
                }
            }
        }
        // Leave this copy of the variant unexplained.
        rem[v] -= 1;
        self.go(rem, k, chosen, cost + self.weight[v]);
        rem[v] += 1;
    }
}

fn rank(name: &str) -> f64 {
    name.trim_start_matches('*').chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<f64>().unwrap_or(9999.0)
}

fn is_core(name: &str) -> bool {
    name.starts_with('*') && name[1..].chars().all(|c| c.is_ascii_digit())
}

/// Calls CYP2D6 in a BAM or CRAM that has its index. `defs` are the star alleles of CPIC.
pub fn call(file: &AlignmentFile, defs: &[StarDef]) -> Result<Cyp2d6Result, PgxError> {
    if !file.is_indexed() {
        return Err(PgxError::NoIndex);
    }
    let ax = axis();
    let (shift6, shift7) = match file.build() {
        Build::GRCh38 => (Shift::default(), Shift::default()),
        Build::GRCh37 => (ax.shift6.clone(), ax.shift7.clone()),
        _ => return Err(PgxError::NoContig("GRCh37 or GRCh38 reference")),
    };
    let (_, contig) = file.contig(Chrom::autosome(22).unwrap()).ok_or(PgxError::NoContig("chromosome 22"))?;
    let name = contig.name.clone();
    let plan = plan(defs);
    let mut acc = Acc {
        n6: vec![0; ax.sites.len()],
        n7: vec![0; ax.sites.len()],
        counts: vec![[0; 4]; plan.snv_pos.len()],
        counts7: vec![[0; 4]; plan.snv_pos.len()],
        counts_d6: vec![[0; 4]; plan.snv_pos.len()],
        ind_cover: vec![0; plan.inds.len()],
        ind_support: vec![0; plan.inds.len()],
        ind_cover_d6: vec![0; plan.inds.len()],
        ind_support_d6: vec![0; plan.inds.len()],
        ..Default::default()
    };
    // Baseline: two stretches upstream of the genes, two copies each.
    let mut flanks = vec![
        flank_depth(file, &name, &shift6, ax.d6.0 - 90_000, ax.d6.0 - 5_000)?,
        flank_depth(file, &name, &shift6, ax.d6.0 - 180_000, ax.d6.0 - 95_000)?,
        flank_depth(file, &name, &shift7, ax.d7.1 + 20_000, ax.d7.1 + 105_000)?,
    ];
    flanks.retain(|x| *x > 0.0);
    let baseline = crate::median(&mut flanks);
    read_window(file, &name, false, &shift6, ax.d6.0 - 300, ax.d6.1 + 300, &plan, &mut acc)?;
    read_window(file, &name, true, &shift7, ax.d7.0 - 300, ax.d7.1 + 300, &plan, &mut acc)?;
    let gene_depth = acc.seg_bases as f64 / ax.cols as f64;
    // A file cut to some regions (or reads that do not reach here) says nothing: not "no gene".
    if baseline < 5.0 || acc.reads < 20 {
        return Err(PgxError::TooFewReads("CYP2D6"));
    }
    let total = gene_depth / (baseline / 2.0) / DEPTH_FACTOR;
    interpret(defs, &plan, &acc, total, baseline, gene_depth)
}

fn interpret(defs: &[StarDef], plan: &Plan, acc: &Acc, total: f64, baseline: f64, gene_depth: f64) -> Result<Cyp2d6Result, PgxError> {
    let ax = axis();
    let mut notes = vec![];
    let mut confidence = Confidence::Good;
    if baseline < 20.0 {
        notes.push(Cyp2d6Note::LowDepth);
        confidence = confidence.worse(if baseline < 12.0 { Confidence::Poor } else { Confidence::Fair });
    }
    // Share of CYP2D6 in each stretch, from the sites where the two genes differ.
    let mut n6 = [0u32; 3];
    let mut n7 = [0u32; 3];
    for (i, s) in ax.sites.iter().enumerate() {
        // Positions where CYP2D6 itself varies (and defines alleles) say nothing of the gene a
        // read comes from; the exon 9 cluster is the exception: its change is the hybrid.
        if s.p6 > 42_126_699 && plan.snv_at.contains_key(&s.p6) {
            continue;
        }
        if let Some(g) = group_of(s.p6) {
            n6[g] += acc.n6[i];
            n7[g] += acc.n7[i];
        }
    }
    let total_int = total.round().max(0.0) as i32;
    let mut profile = vec![];
    for g in 0..3 {
        let n = n6[g] + n7[g];
        profile.push(if n >= 20 { total * n6[g] as f64 / n as f64 } else { f64::NAN });
    }
    let slots = (total_int - 2).max(0);
    let mut variants = vec![];
    let mut unexplained = vec![];
    let fuzzy = profile.iter().filter(|x| !x.is_nan()).map(|x| (x - x.round()).abs()).fold(0.0, f64::max);
    if (total - total.round()).abs() > 0.35 || fuzzy > 0.4 {
        notes.push(Cyp2d6Note::FuzzyCopyNumber);
        confidence = confidence.worse(if fuzzy > 0.5 || (total - total.round()).abs() > 0.45 { Confidence::Poor } else { Confidence::Fair });
    }
    if slots == 0 {
        let copies: Vec<String> = vec!["*5".into(), "*5".into()];
        return Ok(Cyp2d6Result { copies, diplotype: "*5/*5".into(), total_copies: total, profile, baseline_depth: baseline, gene_depth, confidence, notes, variants, unexplained, alternatives: 1, detail: String::new() });
    }
    let (n_full, n36, n68, n13) = fit_structure(&profile, slots);
    let n5 = (2 - slots).max(0);
    if slots == 2 && n36 == 0 && n68 == 0 && n13 == 0 {
        notes.push(Cyp2d6Note::DeletionHidden);
    }
    // Copies of the gene at a position, from the stretch it lies in.
    let copies_at = |pos: u32| -> i32 {
        match group_of(pos) {
            Some(0) => n_full + n36 + n68,
            Some(2) => n_full + n13,
            _ => n_full + n36 + n13,
        }
        .max(0)
    };
    // What the reads say at every position that defines an allele: copies carrying it.
    let mut obs: HashMap<VKey, i32> = HashMap::new();
    let mut weight: HashMap<VKey, f64> = HashMap::new();
    let mut thin = false;
    for (i, &pos) in plan.snv_pos.iter().enumerate() {
        let all = acc.counts[i];
        let n_all: u32 = all.iter().sum();
        if n_all < 8 {
            thin = true;
            continue;
        }
        let cluster = pos <= 42_126_699;
        let d6 = acc.counts_d6[i];
        let n_d6: u32 = d6.iter().sum();
        for k in 0..4 {
            if BASES[k] == plan.snv_ref[i] || all[k] < 3 {
                continue;
            }
            let (copies_alt, reads_alt) = if !cluster && n_d6 >= 8 {
                // Reads that the other differing sites of the read give to CYP2D6.
                ((d6[k] as f64 / n_d6 as f64 * copies_at(pos) as f64).round() as i32, d6[k])
            } else {
                let f = all[k] as f64 / n_all as f64;
                let mut c = (f * total_int as f64).round() as i32;
                if let Some(&si) = ax.s_index.get(&pos)
                    && BASES[k] == ax.sites[si].b7
                {
                    c -= (2 - if cluster { n13 } else { 0 }).max(0);
                }
                (c, all[k])
            };
            if copies_alt > 0 && reads_alt >= 3 {
                let key = VKey::Snv(i, BASES[k]);
                obs.insert(key, copies_alt.min(if cluster { total_int } else { copies_at(pos).max(1) }));
                // Where the other gene has this very base, the share of reads from CYP2D6 is less sure.
                let b7_alt = ax.s_index.get(&pos).is_some_and(|&si| BASES[k] == ax.sites[si].b7);
                let cap = if b7_alt && !cluster { 1.5 } else { 6.0 };
                weight.insert(key, (reads_alt as f64 / 2.5).clamp(0.3, cap));
                variants.push(format!("{pos}:{}:{copies_alt}[{:?}|{:?}|{:?}]", BASES[k] as char, all, acc.counts7[i], d6));
            }
        }
    }
    for (k, &(pos, len, ins)) in plan.inds.iter().enumerate() {
        let (cover, support, scale) = if acc.ind_cover_d6[k] >= 6 { (acc.ind_cover_d6[k], acc.ind_support_d6[k], copies_at(pos)) } else { (acc.ind_cover[k], acc.ind_support[k], total_int) };
        if cover < 8 || support < 3 {
            continue;
        }
        let c = (support as f64 / cover as f64 * scale as f64).round() as i32;
        if c > 0 {
            let key = VKey::Ind(k);
            obs.insert(key, c.min(scale.max(1)));
            weight.insert(key, (support as f64 / 2.5).clamp(0.3, 6.0));
            variants.push(format!("{pos}:{}{len}:{c}[{support}/{cover}]", if ins { "ins" } else { "del" }));
        }
    }
    if thin {
        notes.push(Cyp2d6Note::FewReadsAtVariants);
    }
    // Hybrid genes carry what the stretch they are made of carries.
    let var_of = |c: &Change| -> Option<VKey> {
        match *c {
            Change::Snv { pos, alt, .. } => plan.snv_at.get(&pos).map(|&i| VKey::Snv(i, alt)),
            Change::Deletion { pos, len } => plan.inds.iter().position(|x| *x == (pos, len, false)).map(VKey::Ind),
            Change::Insertion { pos, len } => plan.inds.iter().position(|x| *x == (pos, len, true)).map(VKey::Ind),
        }
    };
    let def_vars = |name: &str| -> Vec<VKey> { defs.iter().find(|d| d.name == name).map(|d| d.changes.iter().filter_map(var_of).collect()).unwrap_or_default() };
    // Hybrid genes carry variants of their own; a *36 is nearly always on the backbone of a *10
    // (the consensus calls the tandem *36+*10), but not always: both are tried.
    let mut hybrid_names: Vec<String> = vec![];
    hybrid_names.extend(std::iter::repeat_n("*36".to_string(), n36 as usize));
    hybrid_names.extend(std::iter::repeat_n("*68".to_string(), n68 as usize));
    hybrid_names.extend(std::iter::repeat_n("*13".to_string(), n13 as usize));
    let mut base_obs = obs.clone();
    if n36 > 0 {
        // The conversion of a *36 may reach into the stretch before exon 9: sites of the body that
        // show the base of CYP2D7 next to it belong to the hybrid, not to an allele.
        for (&v, c) in base_obs.iter_mut() {
            if let VKey::Snv(i, b) = v {
                let pos = plan.snv_pos[i];
                if pos > 42_126_699 && pos <= 42_127_800 && ax.s_index.get(&pos).is_some_and(|&si| ax.sites[si].b7 == b) && *c > 0 {
                    *c = (*c - n36).max(0);
                }
            }
        }
    }
    let options = hybrid_options(&base_obs, &def_vars("*36"), &def_vars("*68"), &def_vars("*10"), n36, n68);
    let k_slots = (n_full + n13) as usize;
    let mut best: Option<Search> = None;
    for o in options {
        let r = search(defs, plan, &o, &weight, k_slots, &var_of);
        if best.as_ref().is_none_or(|b| r.cost < b.cost - 1e-9) {
            best = Some(r);
        }
    }
    let r = best.unwrap();
    let chosen = r.chosen.clone();
    let alternatives = r.alternatives;
    let detail = format!("slots {k_slots} full {n_full} n36 {n36} n68 {n68} n13 {n13} cost {:.2} left {:?}", r.cost, r.left);
    // A search that stopped at its limit cannot say there is no other set: as several.
    if alternatives > 1 || r.truncated {
        notes.push(Cyp2d6Note::AmbiguousAlleles);
        confidence = confidence.worse(Confidence::Fair);
    }
    unexplained = r.unexplained.clone();
    if !unexplained.is_empty() {
        notes.push(Cyp2d6Note::UnexplainedVariants);
        confidence = confidence.worse(Confidence::Fair);
    }
    // The copies: alleles found, then *1 for the rest of the full copies.
    let mut full: Vec<String> = chosen.iter().map(|&i| defs[i].name.clone()).collect();
    full.sort_by(|a, b| rank(a).total_cmp(&rank(b)));
    while full.len() < (n_full + n13) as usize {
        full.push("*1".into());
    }
    // The hybrid *13 carries the allele of the stretch beyond its breakpoint: it uses one of
    // the extra slots, which are not copies of their own (the least informative goes).
    while full.len() > n_full as usize {
        // The hybrid is next to the allele it came from: the one repeated goes first.
        let dup = (0..full.len()).find(|&i| full.iter().filter(|x| **x == full[i]).count() > 1);
        match dup.or_else(|| full.iter().position(|x| x == "*1")) {
            Some(i) => {
                full.remove(i);
            }
            None => {
                full.pop();
            }
        }
    }
    let mut copies: Vec<String> = std::iter::repeat_n("*5".to_string(), n5 as usize).collect();
    copies.extend(hybrid_names);
    copies.extend(full);
    let diplotype = format_diplotype(&copies);
    Ok(Cyp2d6Result { copies, diplotype, total_copies: total, profile, baseline_depth: baseline, gene_depth, confidence, notes, variants, unexplained, alternatives, detail })
}

/// The copies of each kind of gene that fit the share of CYP2D6 in the three stretches best:
/// What the alleles of the full copies have to explain, once the hybrids take their own
/// variants: a *36 those of *36 (and, as a second try, also those of the *10 it nearly always
/// sits on), a *68 those of *68. The options to try, the *36 on a *10 first.
fn hybrid_options(obs: &HashMap<VKey, i32>, v36: &[VKey], v68: &[VKey], v10: &[VKey], n36: i32, n68: i32) -> Vec<HashMap<VKey, i32>> {
    let subtract = |obs: &mut HashMap<VKey, i32>, vars: &[VKey], times: i32| {
        for v in vars {
            if let Some(x) = obs.get_mut(v) {
                *x = (*x - times).max(0);
            }
        }
    };
    if n36 + n68 == 0 {
        return vec![obs.clone()];
    }
    let mut without = obs.clone();
    subtract(&mut without, v36, n36);
    subtract(&mut without, v68, n68);
    if n36 == 0 {
        return vec![without];
    }
    let mut with = without.clone();
    let extra: Vec<VKey> = v10.iter().filter(|v| !v36.contains(v)).copied().collect();
    subtract(&mut with, &extra, n36);
    vec![with, without]
}

/// `(full genes, *36-like, *68-like, *13-like)`. A full gene is CYP2D6 from end to end; a *36
/// has CYP2D7 at exon 9; a *68 has CYP2D7 after intron 1; a *13 has CYP2D7 before its
/// breakpoint and sits in the place of a CYP2D7. Copies of CYP2D6 with a 5' end are `slots`.
fn fit_structure(profile: &[f64], slots: i32) -> (i32, i32, i32, i32) {
    let top = slots + 2;
    let mut best = (f64::MAX, (slots, 0, 0, 0));
    for full in 0..=top {
        for n36 in 0..=top {
            for n68 in 0..=top {
                for n13 in 0..=2 {
                    let pred = [full + n36 + n68, full + n36 + n13, full + n13];
                    let mut err = ((full + n36 + n68 - slots) as f64).powi(2) * 1.5;
                    for g in 0..3 {
                        if !profile[g].is_nan() {
                            err += (pred[g] as f64 - profile[g]).powi(2);
                        }
                    }
                    // Plain copies are far more likely than hybrids.
                    err += 0.05 * (n36 + n68 + n13) as f64;
                    if err < best.0 - 1e-9 {
                        best = (err, (full, n36, n68, n13));
                    }
                }
            }
        }
    }
    best.1
}

struct Search {
    chosen: Vec<usize>,
    alternatives: u32,
    /// The search stopped at its limit of steps: another set might explain the reads better.
    truncated: bool,
    cost: f64,
    left: Vec<String>,
    unexplained: Vec<String>,
}

/// The set of alleles whose variants add up to the copies of each variant the reads show.
fn search(defs: &[StarDef], plan: &Plan, obs: &HashMap<VKey, i32>, weight: &HashMap<VKey, f64>, k_slots: usize, var_of: &dyn Fn(&Change) -> Option<VKey>) -> Search {
    let vlist: Vec<VKey> = {
        let mut v: Vec<VKey> = obs.iter().filter(|(_, c)| **c > 0).map(|(k, _)| *k).collect();
        v.sort_by_key(|k| match k {
            VKey::Snv(i, b) => (0, *i, *b as usize),
            VKey::Ind(i) => (1, *i, 0),
        });
        v
    };
    let vid: HashMap<VKey, usize> = vlist.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let mut rem: Vec<i32> = vlist.iter().map(|k| obs[k]).collect();
    let rem0 = rem.clone();
    let w: Vec<f64> = vlist.iter().map(|k| weight.get(k).copied().unwrap_or(1.0)).collect();
    let mut cands = vec![];
    for (idx, d) in defs.iter().enumerate() {
        if !is_core(&d.name) || matches!(d.name.as_str(), "*1" | "*5" | "*13" | "*36" | "*68") || d.unread {
            continue;
        }
        let ks: Vec<VKey> = d.changes.iter().filter_map(var_of).collect();
        if ks.is_empty() || ks.iter().any(|k| !vid.contains_key(k)) {
            continue;
        }
        let opt: Vec<usize> = d.optional.iter().filter_map(var_of).filter_map(|k| vid.get(&k).copied()).collect();
        // A set of alleles is the more likely the more common its alleles are.
        let prior = (-(d.max_frequency + 0.0005).ln()).clamp(0.0, 8.0);
        cands.push(Cand { idx, cost: 1.0 + 0.15 * ks.len() as f64 + 0.4 * prior + rank(&d.name) / 100_000.0, vars: ks.iter().map(|k| vid[k]).collect(), opt });
    }
    let mut solver = Solver { cands: &cands, weight: &w, nodes: 0, best: vec![], best_cost: f64::MAX };
    solver.go(&mut rem, k_slots, &mut vec![], 0.0);
    let truncated = solver.nodes > SOLVER_STEPS;
    let chosen: Vec<usize> = solver.best.first().map(|b| b.1.clone()).unwrap_or_default();
    // What is still unexplained with the alleles chosen.
    let mut left = obs.clone();
    for &i in &chosen {
        for ch in &defs[i].changes {
            if let Some(v) = var_of(ch)
                && let Some(x) = left.get_mut(&v)
            {
                *x -= 1;
            }
        }
        for ch in &defs[i].optional {
            if let Some(v) = var_of(ch)
                && let Some(x) = left.get_mut(&v).filter(|x| **x > 0)
            {
                *x -= 1;
            }
        }
    }
    let mut unexplained = vec![];
    for (v, c) in &left {
        if *c > 0 && weight.get(v).copied().unwrap_or(1.0) >= 0.9 {
            unexplained.push(match v {
                VKey::Snv(i, b) => format!("{}:{}", plan.snv_pos[*i], *b as char),
                VKey::Ind(i) => format!("{}:indel", plan.inds[*i].0),
            });
        }
    }
    unexplained.sort();
    let shown = vlist.iter().zip(&rem0).map(|(k, r)| match k {
        VKey::Snv(i, b) => format!("{}{}={r}", plan.snv_pos[*i], *b as char),
        VKey::Ind(i) => format!("ind{}={r}", plan.inds[*i].0),
    });
    Search { chosen, alternatives: solver.best.len().max(1) as u32, truncated, cost: solver.best_cost, left: shown.collect(), unexplained }
}

fn counted(names: &[String]) -> String {
    let mut out: Vec<(String, u32)> = vec![];
    for n in names {
        match out.iter_mut().find(|(x, _)| x == n) {
            Some(e) => e.1 += 1,
            None => out.push((n.clone(), 1)),
        }
    }
    out.iter().map(|(n, c)| if *c > 1 { format!("{n}x{c}") } else { n.clone() }).collect::<Vec<_>>().join("+")
}

/// Splits the copies in two chromosomes: deletions alone, hybrids next to a full copy,
/// duplicates together.
pub fn format_diplotype(copies: &[String]) -> String {
    let mut sorted: Vec<String> = copies.to_vec();
    sorted.sort_by(|a, b| rank(a).total_cmp(&rank(b)).then(a.cmp(b)));
    let del: Vec<String> = sorted.iter().filter(|c| *c == "*5").cloned().collect();
    let hyb: Vec<String> = sorted.iter().filter(|c| matches!(c.as_str(), "*13" | "*36" | "*68")).cloned().collect();
    let full: Vec<String> = sorted.iter().filter(|c| !matches!(c.as_str(), "*5" | "*13" | "*36" | "*68")).cloned().collect();
    if del.len() == 2 {
        return "*5/*5".into();
    }
    if copies.len() <= 2 && hyb.is_empty() {
        return sorted.join("/");
    }
    // The chromosome that carries extra genes is the one with the hybrids or the repeated allele.
    let mut a: Vec<String> = vec![];
    let mut b: Vec<String> = vec![];
    if del.len() == 1 {
        a.push("*5".into());
        b.extend(hyb.iter().cloned());
        b.extend(full.iter().cloned());
    } else {
        let mut rest = full.clone();
        // One full copy alone on the first chromosome; with hybrids or repeats, the other one holds the rest.
        let dup = rest.iter().position(|x| rest.iter().filter(|y| *y == x).count() > 1);
        if let Some(di) = dup.filter(|_| hyb.is_empty()) {
            let d = rest[di].clone();
            let (same, other): (Vec<String>, Vec<String>) = rest.into_iter().partition(|x| *x == d);
            b = same;
            a = other;
        } else {
            if !rest.is_empty() {
                a.push(rest.remove(0));
            }
            b.extend(hyb.iter().cloned());
            b.extend(rest);
        }
    }
    let left = if a.is_empty() { "?".to_string() } else { counted(&a) };
    format!("{left}/{}", counted(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GRCh37: the CYP2D7 sites paired with exon 9 of CYP2D6 (the stretch of *36) are in the
    /// first piece of CYP2D7 (+396.011), not at the single shift (+396.001); every position
    /// goes and comes back the same.
    #[test]
    fn grch37_pieces_place_exon_9() {
        let ax = axis();
        assert_eq!(ax.shift7.pieces.len(), 3);
        let exon9: Vec<(u32, u32)> = TABLE
            .lines()
            .filter(|l| l.starts_with("S\t"))
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .map(|f| (f[1].parse::<u32>().unwrap(), f[3].parse::<u32>().unwrap()))
            .filter(|(p6, _)| (42_126_499..=42_126_699).contains(p6))
            .collect();
        assert_eq!(exon9.len(), 15);
        for (p6, p7) in exon9 {
            assert_eq!(ax.shift6.to_build(p6), p6 + 396_002);
            assert_eq!(ax.shift7.to_build(p7), p7 + 396_011, "{p7}");
            assert_eq!(ax.shift7.to_38(p7 + 396_011), p7);
            assert_eq!(ax.shift6.to_38(p6 + 396_002), p6);
        }
        // The other pieces, and outside them the single shift.
        assert_eq!(ax.shift7.to_build(42_142_000), 42_142_000 + 396_010);
        assert_eq!(ax.shift7.to_build(42_143_000), 42_143_000 + 396_001);
        assert_eq!(ax.shift7.to_build(42_200_000), 42_200_000 + 396_001);
        assert_eq!(Shift::default().to_build(42_140_302), 42_140_302);
    }

    /// A *68 takes its own variants, not those of *36.
    #[test]
    fn each_hybrid_takes_its_own_variants() {
        let (a, b, c) = (VKey::Snv(0, b'T'), VKey::Snv(1, b'A'), VKey::Snv(2, b'G'));
        let obs = HashMap::from([(a, 1), (b, 1), (c, 1)]);
        // *36: a; *68: b; *10: a and c.
        let only68 = hybrid_options(&obs, &[a], &[b], &[a, c], 0, 1);
        assert_eq!(only68, vec![HashMap::from([(a, 1), (b, 0), (c, 1)])]);
        let only36 = hybrid_options(&obs, &[a], &[b], &[a, c], 1, 0);
        assert_eq!(only36, vec![HashMap::from([(a, 0), (b, 1), (c, 0)]), HashMap::from([(a, 0), (b, 1), (c, 1)])]);
        assert_eq!(hybrid_options(&obs, &[a], &[b], &[a, c], 0, 0), vec![obs.clone()]);
    }

    #[test]
    fn the_table_is_read() {
        let a = axis();
        assert!(a.sites.len() > 30);
        assert_eq!(a.d6, (42_126_499, 42_130_810));
        assert!(a.cols > 3000);
        // The cluster at exon 9 and the first stretch of exon 1.
        assert!(group_of(42_126_619).is_some());
        assert_eq!(group_of(42_130_761), Some(0));
    }

    #[test]
    fn diplotypes_are_written() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(format_diplotype(&v(&["*4", "*1"])), "*1/*4");
        assert_eq!(format_diplotype(&v(&["*5", "*5"])), "*5/*5");
        assert_eq!(format_diplotype(&v(&["*1", "*36", "*10"])), "*1/*36+*10");
        assert_eq!(format_diplotype(&v(&["*2", "*2", "*71"])), "*71/*2x2");
        assert_eq!(format_diplotype(&v(&["*5", "*1"])), "*1/*5");
    }

    #[test]
    fn structure_from_the_profile() {
        // Copies of CYP2D6 in exon 1 + intron 1, the body and exon 9, and the copies with a 5' end.
        assert_eq!(fit_structure(&[2.0, 2.0, 2.0], 2), (2, 0, 0, 0));
        assert_eq!(fit_structure(&[1.1, 0.9, 1.0], 1), (1, 0, 0, 0));
        assert_eq!(fit_structure(&[3.0, 3.0, 3.0], 3), (3, 0, 0, 0));
        // A *36 (exon 9 of CYP2D7), a *68 (CYP2D7 after intron 1), a *13 (CYP2D7 before its breakpoint).
        assert_eq!(fit_structure(&[3.0, 3.0, 2.0], 3), (2, 1, 0, 0));
        assert_eq!(fit_structure(&[3.0, 2.0, 2.0], 3), (2, 0, 1, 0));
        assert_eq!(fit_structure(&[2.0, 3.0, 3.0], 2), (2, 0, 0, 1));
        // A stretch without data does not decide.
        assert_eq!(fit_structure(&[f64::NAN, 2.1, 1.9], 2), (2, 0, 0, 0));
    }

    fn snv(pos: u32, alt: u8) -> Change {
        Change::Snv { pos, reference: b'C', alt }
    }

    fn def(name: &str, changes: Vec<Change>, optional: Vec<Change>) -> StarDef {
        StarDef { name: name.into(), changes, optional, unread: false, max_frequency: 0.1, activity: Some(1.0) }
    }

    /// An allele that CPIC defines with one change and ambiguity codes takes the variants it
    /// may carry instead of leaving them to another allele.
    #[test]
    fn alleles_take_their_optional_variants() {
        let ins = Change::Insertion { pos: 500, len: 1 };
        let defs = vec![
            def("*1", vec![], vec![]),
            def("*2", vec![snv(100, b'G'), snv(200, b'A')], vec![]),
            def("*21", vec![ins.clone()], vec![snv(100, b'G'), snv(200, b'A')]),
        ];
        let p = plan(&defs);
        let var_of = |c: &Change| -> Option<VKey> {
            match *c {
                Change::Snv { pos, alt, .. } => p.snv_at.get(&pos).map(|&i| VKey::Snv(i, alt)),
                Change::Deletion { pos, len } => p.inds.iter().position(|x| *x == (pos, len, false)).map(VKey::Ind),
                Change::Insertion { pos, len } => p.inds.iter().position(|x| *x == (pos, len, true)).map(VKey::Ind),
            }
        };
        let mut obs = HashMap::new();
        let mut w = HashMap::new();
        for c in [snv(100, b'G'), snv(200, b'A'), ins.clone()] {
            let k = var_of(&c).unwrap();
            obs.insert(k, 1);
            w.insert(k, 3.0);
        }
        let r = search(&defs, &p, &obs, &w, 2, &var_of);
        let names: Vec<&str> = r.chosen.iter().map(|&i| defs[i].name.as_str()).collect();
        assert_eq!(names, vec!["*21"]);
        assert!(r.unexplained.is_empty());
        // Without the insertion it is a *2.
        obs.remove(&var_of(&ins).unwrap());
        let r = search(&defs, &p, &obs, &w, 2, &var_of);
        let names: Vec<&str> = r.chosen.iter().map(|&i| defs[i].name.as_str()).collect();
        assert_eq!(names, vec!["*2"]);
    }

    #[test]
    fn solves_the_alleles() {
        // *2 needs two variants; *4 one of its own; both present once.
        let cands = vec![Cand { idx: 0, cost: 1.5, vars: vec![0, 1], opt: vec![] }, Cand { idx: 1, cost: 1.3, vars: vec![2], opt: vec![] }];
        let mut s = Solver { cands: &cands, weight: &[2.0, 2.0, 2.0, 2.0], nodes: 0, best: vec![], best_cost: f64::MAX };
        s.go(&mut vec![1, 1, 1], 2, &mut vec![], 0.0);
        assert_eq!(s.best[0].1, vec![0, 1]);
        // A variant no allele explains is left over, at a price.
        let mut s = Solver { cands: &cands, weight: &[2.0, 2.0, 2.0, 2.0], nodes: 0, best: vec![], best_cost: f64::MAX };
        s.go(&mut vec![1, 0, 0, 1], 2, &mut vec![], 0.0);
        assert!(s.best_cost >= 2.0);
    }
}
