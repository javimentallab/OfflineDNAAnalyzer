//! Full mitochondrial sequences (FASTA), such as the ones FamilyTreeDNA (mtFull Sequence)
//! or YFull give, compared with the rCRS.
//!
//! The sequence is aligned on the rCRS with a global alignment (Needleman-Wunsch with
//! affine gaps, Gotoh 1982) inside a band around the diagonal: two mitochondria differ in a
//! few dozen positions and a handful of short insertions or deletions, so the band is wide
//! enough and the alignment takes a fraction of a second. Insertions and deletions are then
//! moved as far right (3') as the sequence allows, the convention of PhyloTree and HaploGrep
//! (`309.1C`, `315.1C`, `16193.1C`).
//!
//! The result is one read position per rCRS position: the base, a mixture when the file
//! writes an IUPAC ambiguity code (heteroplasmy), nothing for `N` or a deleted position.

use crate::rcrs::{RCRS, RCRS_LEN};
use dna_core::{Allele, Chrom, Genotype, Variant};
use serde::Serialize;
use std::io::BufRead;

#[derive(Debug, thiserror::Error)]
pub enum MtFastaError {
    #[error("cannot read the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("the FASTA file has no sequence")]
    Empty,
    #[error("the FASTA file has {0} sequences; it should have one person's mitochondria")]
    Several(usize),
    #[error("the sequence has {0} bases: it is not a full mitochondrial sequence")]
    NotMitochondrial(usize),
    #[error("the sequence does not align on the rCRS (identity {0:.1} %)")]
    NoAlignment(f64),
}

/// What the alignment found, for "Your file" and the tests.
#[derive(Clone, Debug, Default, Serialize)]
pub struct MtSummary {
    /// Name on the `>` line (first word).
    pub name: String,
    pub length: usize,
    /// rCRS positions with a base read.
    pub read: u32,
    /// Positions written `N` or another letter that is not a base.
    pub unreadable: u32,
    /// Positions with an IUPAC ambiguity code (two bases: heteroplasmy).
    pub mixed: u32,
    /// Differences from the rCRS in the usual notation: `73G 263G 309.1C 315.1C 523d`.
    pub differences: Vec<String>,
    /// Share of aligned positions with the same base as the rCRS.
    pub identity: f64,
}

/// One person's sequence read from a FASTA text (`>` line and bases on one or more lines).
pub fn read_single(r: impl BufRead) -> Result<(String, Vec<u8>), MtFastaError> {
    let mut seqs: Vec<(String, Vec<u8>)> = Vec::new();
    for line in r.lines() {
        let line = line?;
        let t = line.trim();
        if let Some(name) = t.strip_prefix('>') {
            seqs.push((name.split_whitespace().next().unwrap_or("").to_string(), Vec::with_capacity(RCRS_LEN + 16)));
            if seqs.len() > 1 && seqs[seqs.len() - 2].1.len() > 100_000 {
                // A genome reference, not a mitochondria: no need to read further.
                break;
            }
        } else if t.starts_with(';') || t.is_empty() {
            continue;
        } else if let Some(last) = seqs.last_mut() {
            last.1.extend(t.bytes().filter(|b| !b.is_ascii_whitespace()).map(|b| b.to_ascii_uppercase()));
            if last.1.len() > 100_000 {
                return Err(MtFastaError::NotMitochondrial(last.1.len()));
            }
        }
    }
    match seqs.len() {
        0 => Err(MtFastaError::Empty),
        1 => {
            let (n, s) = seqs.pop().unwrap();
            if s.is_empty() {
                return Err(MtFastaError::Empty);
            }
            if !(15_000..=18_000).contains(&s.len()) {
                return Err(MtFastaError::NotMitochondrial(s.len()));
            }
            Ok((n, s))
        }
        n => Err(MtFastaError::Several(n)),
    }
}

/// The sequence aligned on the rCRS.
#[derive(Clone, Debug)]
pub struct Aligned {
    /// One letter per rCRS position: the base, `-` deleted, or the letter of the file
    /// (`N`, IUPAC codes).
    pub at: Vec<u8>,
    /// Bases inserted after an rCRS position (1-based), already moved 3'.
    pub insertions: Vec<(u32, Vec<u8>)>,
}

const MATCH: i32 = 2;
const MISMATCH: i32 = -3;
/// Letters that are not a definite base (N, ambiguity codes) neither win nor lose.
const UNKNOWN: i32 = 0;
const GAP_OPEN: i32 = -6;
const GAP_EXTEND: i32 = -1;
const NEG: i32 = i32::MIN / 4;

fn is_base(b: u8) -> bool {
    matches!(b, b'A' | b'C' | b'G' | b'T')
}

fn score(a: u8, b: u8) -> i32 {
    if !is_base(a) || !is_base(b) {
        UNKNOWN
    } else if a == b {
        MATCH
    } else {
        MISMATCH
    }
}

/// Global alignment of `q` (the person) on `r` (the rCRS) inside a band of the diagonal.
pub fn align(q: &[u8], r: &[u8]) -> Aligned {
    let n = r.len();
    let m = q.len();
    let diff = n.abs_diff(m);
    let w = 200 + diff;
    // Row i (reference position, 0..=n), columns j in [lo(i), hi(i)] of the query.
    let lo = |i: usize| (i * m / n.max(1)).saturating_sub(w);
    let hi = |i: usize| ((i * m / n.max(1)) + w).min(m);
    let width = 2 * w + 2;
    // Three states: M (aligned pair), X (gap in the query: reference base deleted),
    // Y (gap in the reference: query base inserted). Traceback: two bits per state.
    let mut mm = vec![NEG; (n + 1) * width];
    let mut xx = vec![NEG; (n + 1) * width];
    let mut yy = vec![NEG; (n + 1) * width];
    let mut tb = vec![0u8; (n + 1) * width];
    let idx = |i: usize, j: usize| -> Option<usize> {
        let l = lo(i);
        if j < l || j > hi(i) {
            None
        } else {
            Some(i * width + (j - l))
        }
    };
    mm[idx(0, 0).unwrap()] = 0;
    for j in 1..=hi(0) {
        let k = idx(0, j).unwrap();
        yy[k] = GAP_OPEN + GAP_EXTEND * j as i32;
        tb[k] = 2 << 4 | 2 << 2; // Y from Y
    }
    for i in 1..=n {
        for j in lo(i)..=hi(i) {
            let k = idx(i, j).unwrap();
            let mut t = 0u8;
            // X: reference base i deleted, from row i-1 same column.
            if let Some(p) = idx(i - 1, j) {
                let (o, e) = (mm[p].max(yy[p]) + GAP_OPEN + GAP_EXTEND, xx[p] + GAP_EXTEND);
                let from_m = mm[p] >= yy[p];
                if e >= o {
                    xx[k] = e;
                    t |= 1 << 2;
                } else {
                    xx[k] = o;
                    t |= if from_m { 0 } else { 2 } << 2;
                }
            }
            // Y: query base j inserted, from the same row, previous column.
            if j > 0
                && let Some(p) = idx(i, j - 1)
            {
                let (o, e) = (mm[p].max(xx[p]) + GAP_OPEN + GAP_EXTEND, yy[p] + GAP_EXTEND);
                let from_m = mm[p] >= xx[p];
                if e >= o {
                    yy[k] = e;
                    t |= 2 << 4;
                } else {
                    yy[k] = o;
                    t |= if from_m { 0 } else { 1 } << 4;
                }
            }
            // M: pair (i, j).
            if j > 0
                && let Some(p) = idx(i - 1, j - 1)
            {
                let best = mm[p].max(xx[p]).max(yy[p]);
                if best > NEG {
                    mm[k] = best + score(r[i - 1], q[j - 1]);
                    t |= if best == mm[p] { 0 } else if best == xx[p] { 1 } else { 2 };
                }
            }
            tb[k] = t;
        }
    }
    // Traceback from (n, m).
    let mut at = vec![b'-'; n];
    let mut ins: Vec<(u32, Vec<u8>)> = Vec::new();
    let (mut i, mut j) = (n, m);
    let k = idx(n, m).unwrap();
    let mut state = if mm[k] >= xx[k] && mm[k] >= yy[k] { 0u8 } else if xx[k] >= yy[k] { 1 } else { 2 };
    let mut pending_ins: Vec<u8> = Vec::new();
    while i > 0 || j > 0 {
        let k = idx(i, j).unwrap();
        let t = tb[k];
        match state {
            0 => {
                if !pending_ins.is_empty() {
                    pending_ins.reverse();
                    ins.push((i as u32, std::mem::take(&mut pending_ins)));
                }
                at[i - 1] = q[j - 1];
                state = t & 3;
                i -= 1;
                j -= 1;
            }
            1 => {
                if !pending_ins.is_empty() {
                    pending_ins.reverse();
                    ins.push((i as u32, std::mem::take(&mut pending_ins)));
                }
                at[i - 1] = b'-';
                state = (t >> 2) & 3;
                i -= 1;
            }
            _ => {
                pending_ins.push(q[j - 1]);
                state = (t >> 4) & 3;
                j -= 1;
            }
        }
        if i == 0 && j > 0 {
            state = 2;
        }
    }
    if !pending_ins.is_empty() {
        pending_ins.reverse();
        ins.push((0, pending_ins));
    }
    ins.reverse();
    let mut a = Aligned { at, insertions: ins };
    normalise(&mut a, r);
    a
}

/// Moves deletions and insertions as far right as the reference allows (3' rule).
fn normalise(a: &mut Aligned, r: &[u8]) {
    let n = r.len();
    // Deletions: runs of `-`; a run [s, e) moves right while r[s] == r[e] and the position
    // after it is read as the reference base there.
    let mut s = 0;
    while s < n {
        if a.at[s] != b'-' {
            s += 1;
            continue;
        }
        let mut e = s;
        while e < n && a.at[e] == b'-' {
            e += 1;
        }
        let (mut ds, mut de) = (s, e);
        while de < n && r[ds] == r[de] && a.at[de] == r[de] {
            a.at[ds] = r[ds];
            a.at[de] = b'-';
            ds += 1;
            de += 1;
        }
        s = de.max(e);
    }
    // Insertions after position p (1-based: after r[p-1]): while the next reference base
    // equals the first inserted base and is read as itself, rotate and move right.
    for (p, seq) in a.insertions.iter_mut() {
        while (*p as usize) < n {
            let next = *p as usize; // 0-based index of the base after the insertion
            if seq.first() == Some(&r[next]) && a.at[next] == r[next] {
                seq.rotate_left(1);
                *p += 1;
            } else {
                break;
            }
        }
    }
    a.insertions.sort_by_key(|(p, _)| *p);
}

/// Bases of an IUPAC code with two bases.
fn iupac_pair(b: u8) -> Option<(Allele, Allele)> {
    use Allele::*;
    Some(match b {
        b'R' => (A, G),
        b'Y' => (C, T),
        b'S' => (C, G),
        b'W' => (A, T),
        b'K' => (G, T),
        b'M' => (A, C),
        _ => return None,
    })
}

/// The person's mitochondrial positions as variants (rCRS numbering), and the summary.
pub fn to_variants(name: String, seq: &[u8]) -> Result<(Vec<Variant>, MtSummary), MtFastaError> {
    let r = RCRS.as_bytes();
    let a = align(seq, r);
    let (mut same, mut compared) = (0u32, 0u32);
    let mut sum = MtSummary { name, length: seq.len(), ..Default::default() };
    let mut variants = Vec::with_capacity(RCRS_LEN);
    let mut diffs: Vec<(u32, u32, String)> = Vec::new();
    for (i, &c) in a.at.iter().enumerate() {
        let pos = i as u32 + 1;
        let rb = r[i];
        let genotype = if is_base(c) {
            sum.read += 1;
            if is_base(rb) {
                compared += 1;
                if c == rb {
                    same += 1;
                } else {
                    diffs.push((pos, 0, format!("{pos}{}", c as char)));
                }
            }
            Genotype::Haploid(Allele::from_base(c).unwrap())
        } else if c == b'-' {
            if is_base(rb) {
                compared += 1;
                diffs.push((pos, 0, format!("{pos}d")));
            }
            Genotype::NoCall
        } else if let Some((x, y)) = iupac_pair(c) {
            sum.mixed += 1;
            Genotype::Diploid(x, y)
        } else {
            sum.unreadable += 1;
            Genotype::NoCall
        };
        variants.push(Variant {
            chrom: Chrom::MT,
            pos,
            rsid: None,
            reference: is_base(rb).then(|| (rb as char).to_string().into_boxed_str()),
            genotype,
            imputed: None,
        });
    }
    for (p, s) in &a.insertions {
        for (k, b) in s.iter().enumerate() {
            diffs.push((*p, k as u32 + 1, format!("{p}.{}{}", k + 1, *b as char)));
        }
    }
    diffs.sort_by_key(|d| (d.0, d.1));
    sum.differences = diffs.into_iter().map(|d| d.2).collect();
    sum.identity = if compared > 0 { same as f64 / compared as f64 } else { 0.0 };
    if sum.identity < 0.95 {
        return Err(MtFastaError::NoAlignment(sum.identity * 100.0));
    }
    Ok((variants, sum))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rcrs() -> Vec<u8> {
        RCRS.as_bytes().to_vec()
    }

    #[test]
    fn identical_sequence_has_no_differences() {
        let (v, s) = to_variants("x".into(), &rcrs()).unwrap();
        assert_eq!(v.len(), RCRS_LEN);
        assert!(s.differences.is_empty(), "{:?}", s.differences);
        // 3107 is an N in the rCRS: read as N, not a difference.
        assert_eq!(s.unreadable, 1);
    }

    #[test]
    fn substitutions_insertions_and_deletions() {
        let r = rcrs();
        let mut q = r.clone();
        // 73A>G, 263A>G (1-based).
        q[72] = b'G';
        q[262] = b'G';
        // 16519T>C
        q[16518] = b'C';
        // Delete 523-524 (AC) and insert one C in the C stretch 311-315.
        let mut s: Vec<u8> = Vec::new();
        s.extend_from_slice(&q[..312]);
        s.push(b'C');
        s.extend_from_slice(&q[312..522]);
        s.extend_from_slice(&q[524..]);
        let (v, sum) = to_variants("x".into(), &s).unwrap();
        let d = sum.differences.join(" ");
        assert!(d.contains("73G") && d.contains("263G") && d.contains("16519C"), "{d}");
        assert!(d.contains("315.1C"), "{d}");
        // The AC repeat 515-524: a deletion of two bases moved to the right end.
        assert!(d.contains("523d") && d.contains("524d"), "{d}");
        assert_eq!(v[72].genotype, Genotype::Haploid(Allele::G));
        assert_eq!(v[522].genotype, Genotype::NoCall);
    }

    #[test]
    fn rejects_several_or_long_sequences() {
        let two = ">a\nACGT\n>b\nACGT\n";
        assert!(matches!(read_single(two.as_bytes()), Err(MtFastaError::Several(2))));
        let short = ">a\nACGTACGT\n";
        assert!(matches!(read_single(short.as_bytes()), Err(MtFastaError::NotMitochondrial(8))));
    }

    #[test]
    fn ambiguity_codes_are_mixtures() {
        let mut q = rcrs();
        q[15] = b'Y'; // 16: rCRS T
        let (v, sum) = to_variants("x".into(), &q).unwrap();
        assert_eq!(sum.mixed, 1);
        assert_eq!(v[15].genotype, Genotype::Diploid(Allele::C, Allele::T));
    }
}
