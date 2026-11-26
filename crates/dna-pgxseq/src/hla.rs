//! HLA typing to two fields from the reads of a whole genome.
//!
//! The reads of the six loci (and of the HLA contigs of the GRCh38 analysis set, if the file has
//! them) are compared with the exons that tell the alleles apart in the IPD-IMGT/HLA database:
//! exons 2 and 3 of the class I genes (A, B, C), exon 2 of the class II genes (DRB1, DQA1, DQB1).
//! The comparison does not use the position the aligner gave: HLA alleles differ so much from the
//! reference that the reads of many people are placed badly, so each read is looked for in the
//! sequences themselves (seeds of 12 bases, then the whole overlap is compared) and given to the
//! gene it fits best. Then, for each gene, every read is scored against every allele (a mismatch
//! costs by its base quality) and the pair of alleles that explains the reads best is the typing,
//! with a likelihood in which each read comes from one of the two alleles. This is the idea of
//! OptiType (Szolek et al. 2014, which chooses the pair that explains most reads) and of HLA-HD
//! (Kawaguchi et al. 2017, which scores the reads against all alleles); the code is the program's.
//!
//! Alleles that have the same sequence in the typed exons cannot be told apart (`B*15:01:01` and
//! `B*15:01:02` are one allele to two fields; sometimes different two-field alleles share the
//! typed exons too): they are listed as "also compatible" and the reading is marked as doubtful.

use crate::{Confidence, PgxError};
use dna_core::{Build, Chrom};
use dna_seq::AlignmentFile;
use serde::Serialize;
use std::collections::HashMap;

/// The genes typed, with the number of exons read.
pub const GENES: [(&str, usize); 6] = [("HLA-A", 2), ("HLA-B", 2), ("HLA-C", 2), ("HLA-DRB1", 1), ("HLA-DQA1", 1), ("HLA-DQB1", 1)];

/// Gene locus (start, end) on GRCh38 and GRCh37, same order as `GENES`.
const LOCI: [((u32, u32), (u32, u32)); 6] = [
    ((29_942_469, 29_945_884), (29_910_246, 29_913_661)),
    ((31_353_874, 31_357_179), (31_321_651, 31_324_956)),
    ((31_268_748, 31_272_136), (31_236_525, 31_239_913)),
    ((32_578_769, 32_589_836), (32_546_545, 32_557_613)),
    ((32_637_405, 32_643_682), (32_605_182, 32_611_459)),
    ((32_659_467, 32_666_657), (32_627_244, 32_634_434)),
];

/// Places where reads of the class II genes also end up: the neighbours that an aligner prefers
/// for reads of alleles far from the reference (the DR genes of other haplotypes, DQ's paralogs).
/// The class I pseudogenes are not read: their reads look so much like HLA-A that they do harm.
/// GRCh38 and GRCh37, (start, end).
const NEIGHBOURS: [((u32, u32), (u32, u32)); 4] = [
    ((32_517_352, 32_530_287), (32_485_129, 32_498_064)), // HLA-DRB5
    ((32_552_712, 32_560_002), (32_520_489, 32_527_779)), // HLA-DRB6
    ((32_741_390, 32_747_185), (32_709_167, 32_714_962)), // HLA-DQA2
    ((32_756_097, 32_763_532), (32_723_874, 32_731_309)), // HLA-DQB2
];

/// The typed exons of one distinct sequence and the alleles that have it.
#[derive(Clone, Debug)]
pub struct SeqRow {
    pub exon2: Vec<u8>,
    /// Empty for class II.
    pub exon3: Vec<u8>,
    /// Full names (`HLA-A*01:01:01:01`).
    pub names: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct HlaDb {
    /// One entry per gene of `GENES`, in the same order (empty when the gene is missing).
    pub genes: Vec<Vec<SeqRow>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HlaNote {
    /// Fewer reads than needed to tell two alleles from one.
    LowDepth,
    /// Other pairs explain the reads almost as well.
    CloseSecond,
    /// An allele shares its typed exons with others of a different two-field name.
    SameExons,
    /// Reads that fit no allele well: a new allele, or a different gene.
    OddReads,
    /// Parts of the typed exons have few reads.
    PartlyCovered,
}

#[derive(Clone, Debug, Serialize)]
pub struct HlaAllele {
    /// Two fields: `HLA-B*57:01`.
    pub name: String,
    /// Other two-field alleles with the same typed exons.
    pub also: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HlaGeneCall {
    pub gene: String,
    /// Two alleles (the same twice for a homozygote); empty when the gene was not typed.
    pub alleles: Vec<HlaAllele>,
    /// Reads given to the gene.
    pub reads: u32,
    /// Mean depth over the typed exons.
    pub depth: f64,
    /// Share of the typed exon bases with at least 4 reads.
    pub covered: f64,
    /// Log-likelihood advantage of the typing over the next different one.
    pub margin: f64,
    /// Mismatches per 100 bases of the reads against the typed alleles.
    pub mismatch_rate: f64,
    pub confidence: Confidence,
    pub notes: Vec<HlaNote>,
}

fn code(b: u8) -> u8 {
    match b {
        b'A' => 0,
        b'C' => 1,
        b'G' => 2,
        b'T' => 3,
        _ => 4,
    }
}

fn rc(seq: &[u8]) -> Vec<u8> {
    seq.iter().rev().map(|&b| crate::comp(b)).collect()
}

/// Two-field name: `HLA-A*01:01:01:02N` -> `HLA-A*01:01` (an expression suffix is kept).
pub fn two_fields(name: &str) -> String {
    let (gene, rest) = name.split_once('*').unwrap_or((name, ""));
    let mut parts = rest.split(':');
    let f1 = parts.next().unwrap_or("");
    let f2: String = parts.next().unwrap_or("").chars().take_while(|c| c.is_ascii_digit()).collect();
    let suffix: String = rest.chars().last().filter(|c| c.is_ascii_alphabetic()).map(String::from).unwrap_or_default();
    format!("{gene}*{f1}:{f2}{suffix}")
}

fn field_key(name: &str) -> (u32, u32, u32) {
    let rest = name.split_once('*').map(|x| x.1).unwrap_or("");
    let mut it = rest.split(':').map(|x| x.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().unwrap_or(9999));
    (it.next().unwrap_or(9999), it.next().unwrap_or(9999), it.next().unwrap_or(9999))
}

/// A gene ready for scoring.
struct GenePrep {
    gene: usize,
    /// Length of each typed exon.
    exon_len: Vec<usize>,
    /// Distinct sequences kept (the ones with the usual lengths).
    rows: Vec<usize>,
    /// Consensus of each exon.
    consensus: Vec<Vec<u8>>,
    /// Polymorphic columns as (exon, position).
    poly: Vec<(usize, usize)>,
    /// `poly_code[row][k]` base code at the k-th polymorphic column.
    poly_code: Vec<Vec<u8>>,
    poly_at: HashMap<(usize, usize), usize>,
}

fn prep(gene: usize, rows: &[SeqRow]) -> Option<GenePrep> {
    let nexon = GENES[gene].1;
    // The usual lengths.
    let mut counts: HashMap<(usize, usize), usize> = HashMap::new();
    for r in rows {
        *counts.entry((r.exon2.len(), if nexon > 1 { r.exon3.len() } else { 0 })).or_default() += r.names.len();
    }
    // On a tie, the shorter lengths: the same choice whatever the order of the map.
    let (&(l2, l3), _) = counts.iter().max_by_key(|(k, c)| (**c, std::cmp::Reverse(**k)))?;
    let exon_len: Vec<usize> = if nexon > 1 { vec![l2, l3] } else { vec![l2] };
    let keep: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].exon2.len() == l2 && (nexon == 1 || rows[i].exon3.len() == l3)).collect();
    if keep.len() < 20 {
        return None;
    }
    let seq_of = |i: usize, e: usize| -> &[u8] { if e == 0 { &rows[i].exon2 } else { &rows[i].exon3 } };
    let mut consensus = vec![];
    let mut poly = vec![];
    let mut poly_at = HashMap::new();
    for e in 0..nexon {
        let mut cons = vec![0u8; exon_len[e]];
        for p in 0..exon_len[e] {
            let mut w = [0usize; 5];
            for &i in &keep {
                w[code(seq_of(i, e)[p]) as usize] += rows[i].names.len();
            }
            let best = (0..4).max_by_key(|&k| w[k]).unwrap();
            cons[p] = b"ACGT"[best];
            let distinct = (0..4).filter(|&k| w[k] > 0).count();
            if distinct > 1 {
                poly_at.insert((e, p), poly.len());
                poly.push((e, p));
            }
        }
        consensus.push(cons);
    }
    let poly_code: Vec<Vec<u8>> = keep.iter().map(|&i| poly.iter().map(|&(e, p)| code(seq_of(i, e)[p])).collect()).collect();
    Some(GenePrep { gene, exon_len, rows: keep, consensus, poly, poly_code, poly_at })
}

/// A read given to a gene: what it shows at the polymorphic columns and what it costs at the rest.
struct Obs {
    /// (index of the polymorphic column, base code, cost of a mismatch)
    poly: Vec<(usize, u8, f32)>,
    /// Cost of mismatches with the consensus at columns where no allele differs.
    fixed: f32,
    /// Bases of the read inside the exons.
    overlap: u32,
}

fn cost_of(q: u8) -> f32 {
    match q {
        0..=9 => 1.0,
        10..=19 => 3.0,
        _ => 6.0,
    }
}

const K: usize = 12;

struct Seeds {
    /// k-mer -> (gene index in `preps`, exon, position)
    map: HashMap<u32, Vec<(u8, u8, u16)>>,
}

fn kmer(seq: &[u8]) -> Option<u32> {
    let mut v = 0u32;
    for &b in seq {
        let c = code(b);
        if c > 3 {
            return None;
        }
        v = (v << 2) | c as u32;
    }
    Some(v)
}

fn seeds(preps: &[GenePrep]) -> Seeds {
    let mut map: HashMap<u32, Vec<(u8, u8, u16)>> = HashMap::new();
    for (g, p) in preps.iter().enumerate() {
        for (e, c) in p.consensus.iter().enumerate() {
            for i in 0..c.len().saturating_sub(K) {
                if let Some(k) = kmer(&c[i..i + K]) {
                    map.entry(k).or_default().push((g as u8, e as u8, i as u16));
                }
            }
        }
    }
    Seeds { map }
}

/// The best diagonal of a read against each (gene, exon): `(gene, exon) -> (diagonal, votes)`.
fn diagonals(seeds: &Seeds, read: &[u8]) -> HashMap<(u8, u8, i32), u32> {
    let mut votes: HashMap<(u8, u8, i32), u32> = HashMap::new();
    for i in 0..read.len().saturating_sub(K) {
        if let Some(k) = kmer(&read[i..i + K])
            && let Some(hits) = seeds.map.get(&k)
        {
            for &(g, e, p) in hits {
                *votes.entry((g, e, p as i32 - i as i32)).or_default() += 1;
            }
        }
    }
    votes
}

/// Compares a read with a gene on the diagonals found; `None` when it hardly overlaps.
fn observe(p: &GenePrep, read: &[u8], qual: &[u8], diags: &[(u8, i32)]) -> Option<Obs> {
    let mut poly = vec![];
    let mut fixed = 0f32;
    let mut overlap = 0u32;
    for &(e, d) in diags {
        let e = e as usize;
        let len = p.exon_len[e] as i32;
        for (i, &b) in read.iter().enumerate() {
            let t = i as i32 + d;
            if t < 0 || t >= len {
                continue;
            }
            let c = code(b);
            if c > 3 {
                continue;
            }
            overlap += 1;
            let q = qual.get(i).copied().unwrap_or(30);
            let cost = cost_of(if q == 255 { 30 } else { q });
            match p.poly_at.get(&(e, t as usize)) {
                Some(&k) => poly.push((k, c, cost)),
                None => {
                    if b != p.consensus[e][t as usize] {
                        fixed += cost;
                    }
                }
            }
        }
    }
    (overlap >= 30).then_some(Obs { poly, fixed, overlap })
}

/// Cost of an observation against every row of the gene.
fn costs(p: &GenePrep, o: &Obs, out: &mut Vec<f32>) {
    out.clear();
    for row in &p.poly_code {
        let mut c = 0f32;
        for &(k, b, cost) in &o.poly {
            let a = row[k];
            if a != b && a < 4 {
                c += cost;
            }
        }
        out.push(c);
    }
}

/// Reads of every locus (and HLA contigs) with their sequences.
struct RawRead {
    seq: Vec<u8>,
    qual: Vec<u8>,
}

fn collect(file: &AlignmentFile) -> Result<Vec<RawRead>, PgxError> {
    let chr6 = file.contig(Chrom::autosome(6).unwrap()).ok_or(PgxError::NoContig("chromosome 6"))?.1.name.clone();
    let which = match file.build() {
        Build::GRCh38 => 0,
        Build::GRCh37 => 1,
        _ => return Err(PgxError::NoContig("GRCh37 or GRCh38 reference")),
    };
    let mut rr = file.reader()?;
    let mut out = vec![];
    let mut take = |r: &dna_seq::pileup::Read| {
        if !r.skip && r.seq.len() >= 40 {
            out.push(RawRead { seq: r.seq.iter().map(|b| b.to_ascii_uppercase()).collect(), qual: r.qual.clone() });
        }
        true
    };
    let loci = LOCI.iter().chain(NEIGHBOURS.iter());
    for l in loci {
        let (s, e) = if which == 0 { l.0 } else { l.1 };
        file.for_each_in_with(&mut rr, &chr6, s.saturating_sub(1500), e + 1500, true, &mut take)?;
    }
    // The HLA contigs of the GRCh38 analysis set hold the reads of alleles far from the reference.
    for c in file.contigs.iter().filter(|c| c.name.starts_with("HLA-") && c.length < 40_000) {
        file.for_each_in_with(&mut rr, &c.name, 1, c.length as u32, true, &mut take)?;
    }
    Ok(out)
}

fn ln_add(d: f32) -> f32 {
    // ln(0.5 * (1 + e^-d))
    (0.5 * (1.0 + (-d).exp())).ln()
}

/// Types the six genes of `GENES` that `db` has.
pub fn type_all(file: &AlignmentFile, db: &HlaDb) -> Result<Vec<HlaGeneCall>, PgxError> {
    if !file.is_indexed() {
        return Err(PgxError::NoIndex);
    }
    let preps: Vec<GenePrep> = (0..GENES.len()).filter_map(|g| db.genes.get(g).and_then(|rows| prep(g, rows))).collect();
    if preps.is_empty() {
        return Ok(vec![]);
    }
    let reads = collect(file)?;
    Ok(type_reads(&preps, db, &reads))
}

fn type_reads(preps: &[GenePrep], db: &HlaDb, reads: &[RawRead]) -> Vec<HlaGeneCall> {
    let sd = seeds(preps);
    // Reads given to each gene.
    let mut per_gene: Vec<Vec<Obs>> = (0..preps.len()).map(|_| vec![]).collect();
    let mut tmp = vec![];
    for r in reads {
        // (gene, cost, observation) of each gene the read could belong to, on its best strand.
        let mut found: Vec<(usize, f32, Obs)> = vec![];
        for strand in 0..2 {
            let (seq, qual): (Vec<u8>, Vec<u8>) = if strand == 0 { (r.seq.clone(), r.qual.clone()) } else { (rc(&r.seq), r.qual.iter().rev().copied().collect()) };
            let votes = diagonals(&sd, &seq);
            if votes.is_empty() {
                continue;
            }
            // Best diagonal of each (gene, exon) with at least two seeds.
            let mut by_exon: HashMap<(u8, u8), (i32, u32)> = HashMap::new();
            // On a tie, the smaller diagonal; genes and exons in order: the same reading
            // whatever the order of the maps.
            for (&(g, e, d), &v) in &votes {
                if v >= 2 && by_exon.get(&(g, e)).is_none_or(|x| x.1 < v || (x.1 == v && d < x.0)) {
                    by_exon.insert((g, e), (d, v));
                }
            }
            let mut by_gene: std::collections::BTreeMap<u8, Vec<(u8, i32)>> = std::collections::BTreeMap::new();
            for (&(g, e), &(d, _)) in &by_exon {
                by_gene.entry(g).or_default().push((e, d));
            }
            for (g, mut diags) in by_gene {
                diags.sort_unstable();
                let p = &preps[g as usize];
                let Some(o) = observe(p, &seq, &qual, &diags) else { continue };
                costs(p, &o, &mut tmp);
                let m = tmp.iter().cloned().fold(f32::MAX, f32::min) + o.fixed;
                found.push((g as usize, m, o));
            }
        }
        found.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        if let Some(first) = found.first() {
            let second = found.iter().find(|x| x.0 != first.0).map(|x| x.1).unwrap_or(f32::MAX);
            // A read that fits no allele (paralog, another gene) or fits two genes the same.
            let limit = 6.0 * (2.0 + 0.03 * first.2.overlap as f32);
            if first.1 <= limit && second - first.1 >= 8.0 {
                let (g, _, o) = found.swap_remove(0);
                per_gene[g].push(o);
            }
        }
    }
    let mut out = vec![];
    for (gi, p) in preps.iter().enumerate() {
        out.push(type_gene(p, &db.genes[p.gene], &per_gene[gi]));
    }
    out
}

fn type_gene(p: &GenePrep, rows: &[SeqRow], obs: &[Obs]) -> HlaGeneCall {
    let gene = GENES[p.gene].0.to_string();
    let total_len: usize = p.exon_len.iter().sum();
    let overlap: u64 = obs.iter().map(|o| o.overlap as u64).sum();
    let depth = overlap as f64 / total_len as f64;
    let empty = |notes: Vec<HlaNote>| HlaGeneCall { gene: gene.clone(), alleles: vec![], reads: obs.len() as u32, depth, covered: 0.0, margin: 0.0, mismatch_rate: 0.0, confidence: Confidence::Poor, notes };
    if obs.len() < 6 {
        return empty(vec![HlaNote::LowDepth]);
    }
    let n = p.rows.len();
    // Cost of every read against every sequence, capped (a read can come from an allele that is
    // not in the database).
    const CAP: f32 = 12.0;
    let mut cost: Vec<Vec<f32>> = Vec::with_capacity(obs.len());
    let mut tmp = vec![];
    for o in obs {
        costs(p, o, &mut tmp);
        cost.push(tmp.iter().map(|c| c.min(CAP)).collect());
    }
    // Alleles are numbered in the order they were found, and the first ones found are the common
    // ones: with few reads, a rare allele that fits by chance should not beat a common one. A
    // small penalty by the second field of the lowest name of the group says it.
    let prior: Vec<f32> = (0..n)
        .map(|a| {
            let n2 = rows[p.rows[a]].names.iter().map(|x| field_key(&two_fields(x)).1).min().unwrap_or(9999).max(1);
            1.0 * (n2 as f32).ln()
        })
        .collect();
    // Candidates: the sequences that explain most reads.
    let mut score: Vec<(f32, usize)> = (0..n).map(|a| (cost.iter().map(|c| c[a]).sum::<f32>() + prior[a], a)).collect();
    score.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let kmax = 400.min(n);
    let cands: Vec<usize> = score.iter().take(kmax).map(|x| x.1).collect();
    // Pairs.
    let mut best: Vec<(f32, usize, usize)> = vec![];
    for (i, &a) in cands.iter().enumerate() {
        for &b in &cands[i..] {
            let mut ll = -(prior[a] + prior[b]);
            for c in &cost {
                let (x, y) = (-c[a], -c[b]);
                let m = x.max(y);
                ll += m + ln_add((x - y).abs());
            }
            best.push((ll, a, b));
        }
    }
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let (ll0, a0, b0) = best[0];
    // The next typing that differs in the two-field names.
    let names2 = |a: usize| -> Vec<String> {
        let mut v: Vec<String> = rows[p.rows[a]].names.iter().map(|n| two_fields(n)).collect();
        v.sort();
        v.dedup();
        v
    };
    // Alleles, lowest name first among those that share the typed exons.
    let mk = |a: usize| -> HlaAllele {
        let mut names = names2(a);
        names.sort_by_key(|n| field_key(n));
        HlaAllele { name: names[0].clone(), also: names[1..].to_vec() }
    };
    // The typing is what is reported (the lowest name of each group): the next one that
    // reports something else is the alternative.
    let key = |a: usize, b: usize| {
        let mut k = vec![mk(a).name, mk(b).name];
        k.sort();
        k
    };
    let key0 = key(a0, b0);
    let mut margin = 99.0f32;
    for &(ll, a, b) in best.iter().skip(1) {
        if key(a, b) != key0 {
            margin = ll0 - ll;
            break;
        }
    }
    let mut alleles = vec![mk(a0), mk(b0)];
    alleles.sort_by_key(|x| field_key(&x.name));
    // Quality of the reading.
    let mut notes = vec![];
    let mism: f32 = cost.iter().map(|c| c[a0].min(c[b0])).sum::<f32>() / 6.0;
    let mismatch_rate = if overlap > 0 { mism as f64 * 100.0 / overlap as f64 } else { 0.0 };
    // Columns covered by at least 4 reads: use the polymorphic observations.
    let mut cov = vec![0u16; total_len];
    let starts: Vec<usize> = std::iter::once(0).chain(p.exon_len.iter().scan(0, |s, l| { *s += l; Some(*s) })).collect();
    for o in obs {
        for &(k, _, _) in &o.poly {
            let (e, pos) = p.poly[k];
            cov[starts[e] + pos] = cov[starts[e] + pos].saturating_add(1);
        }
    }
    let poly_pos: Vec<usize> = p.poly.iter().map(|&(e, pos)| starts[e] + pos).collect();
    let covered = if poly_pos.is_empty() { 1.0 } else { poly_pos.iter().filter(|&&x| cov[x] >= 4).count() as f64 / poly_pos.len() as f64 };
    let mut conf = Confidence::Good;
    if depth < 20.0 || covered < 0.85 {
        conf = conf.worse(if depth < 8.0 || covered < 0.6 { Confidence::Poor } else { Confidence::Fair });
        notes.push(if covered < 0.85 { HlaNote::PartlyCovered } else { HlaNote::LowDepth });
    }
    if margin < 6.0 {
        conf = conf.worse(if margin < 2.0 { Confidence::Poor } else { Confidence::Fair });
        notes.push(HlaNote::CloseSecond);
    }
    if alleles.iter().any(|a| !a.also.is_empty()) {
        conf = conf.worse(Confidence::Fair);
        notes.push(HlaNote::SameExons);
    }
    if mismatch_rate > 1.5 {
        conf = conf.worse(Confidence::Fair);
        notes.push(HlaNote::OddReads);
    }
    HlaGeneCall { gene, alleles, reads: obs.len() as u32, depth, covered, margin: margin as f64, mismatch_rate, confidence: conf, notes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_field_names() {
        assert_eq!(two_fields("HLA-A*01:01:01:01"), "HLA-A*01:01");
        assert_eq!(two_fields("HLA-B*57:01:01"), "HLA-B*57:01");
        assert_eq!(two_fields("HLA-B*15:02"), "HLA-B*15:02");
        assert_eq!(two_fields("HLA-A*01:01:01:02N"), "HLA-A*01:01N");
        assert_eq!(two_fields("HLA-A*24:09N"), "HLA-A*24:09N");
        assert!(field_key("HLA-B*07:02") < field_key("HLA-B*15:01"));
    }

    fn random_seq(seed: u64, n: usize) -> Vec<u8> {
        let mut x = seed;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                b"ACGT"[((x >> 33) % 4) as usize]
            })
            .collect()
    }

    /// Alleles made from one base sequence with a few changes each; reads cut from two of them.
    #[test]
    fn types_two_alleles() {
        let base = random_seq(7, 270);
        let mut rows = vec![];
        for k in 0..60usize {
            let mut s = base.clone();
            for j in 0..5 {
                let pos = (k * 37 + j * 53) % 270;
                s[pos] = b"ACGT"[(k + j + 1) % 4];
            }
            rows.push(SeqRow { exon2: s, exon3: vec![], names: vec![format!("HLA-DRB1*{:02}:01:01", k + 1)] });
        }
        let db = HlaDb { genes: vec![vec![], vec![], vec![], rows.clone(), vec![], vec![]] };
        let preps: Vec<GenePrep> = (0..6).filter_map(|g| db.genes.get(g).and_then(|r| prep(g, r))).collect();
        assert_eq!(preps.len(), 1);
        let (a, b) = (&rows[10].exon2, &rows[33].exon2);
        let mut reads = vec![];
        for i in 0..40usize {
            let src = if i % 2 == 0 { a } else { b };
            let start = (i * 13) % 120;
            let seq: Vec<u8> = src[start..start + 100].to_vec();
            let seq = if i % 3 == 0 { rc(&seq) } else { seq };
            reads.push(RawRead { qual: vec![35; seq.len()], seq });
        }
        let calls = type_reads(&preps, &db, &reads);
        assert_eq!(calls.len(), 1);
        let c = &calls[0];
        assert_eq!(c.alleles.len(), 2);
        let names: Vec<&str> = c.alleles.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, vec!["HLA-DRB1*11:01", "HLA-DRB1*34:01"]);
    }
}
