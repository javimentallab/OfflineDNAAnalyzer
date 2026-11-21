//! Pharmacogenes that a chip cannot read and that need the reads of a whole genome:
//!
//! - `cyp2d6`: CYP2D6 from a BAM or CRAM. The gene sits next to a nearly identical copy
//!   (the pseudogene CYP2D7), so reads of one are placed on the other and structural
//!   changes are common: the whole gene deleted (*5), duplicated (several copies) or
//!   joined to CYP2D7 (hybrids such as *13, *36 and *68). The program (1) counts the copies
//!   of CYP2D6 and CYP2D7 together with the depth, compared with a stretch of the same
//!   chromosome that has two copies; (2) splits them with the positions where the two genes
//!   differ by one base, in four stretches along the gene (the stretch where the share of
//!   CYP2D6 changes gives the hybrid); (3) counts the reads of every position that defines a
//!   star allele (CPIC / PharmVar) and (4) finds the alleles whose variants add up to those
//!   counts. The idea follows published methods (Cyrius, Chen et al. 2021; Aldy, Numanagic
//!   et al. 2018; StellarPGx, Twesigomwe et al. 2020); the implementation is the program's.
//! - `hla`: HLA-A, -B, -C, -DRB1, -DQA1 and -DQB1 typed to two fields (`B*57:01`) from the reads
//!   of the HLA region, compared with the exons that tell the alleles apart in the IPD-IMGT/HLA
//!   database (exons 2 and 3 of class I, exon 2 of class II), in the way of OptiType (Szolek et
//!   al. 2014) and HLA-HD (Kawaguchi et al. 2017): every read is scored against every allele
//!   and the pair of alleles that explains the reads best is chosen.
//!
//! Both only work with enough depth (about 20x or more at the gene). Everything is read from
//! the file on this computer.

pub mod cpic_defs;
pub mod cyp2d6;
pub mod hla;

use dna_seq::pileup::{Op, Read};
use serde::Serialize;

/// How far to trust a reading: from the depth, the ambiguity and the quality.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Good,
    Fair,
    Poor,
}

impl Confidence {
    pub fn worse(self, other: Confidence) -> Confidence {
        let rank = |c: Confidence| match c {
            Confidence::Good => 0,
            Confidence::Fair => 1,
            Confidence::Poor => 2,
        };
        if rank(other) > rank(self) { other } else { self }
    }
}

#[derive(Debug)]
pub enum PgxError {
    Seq(dna_seq::SeqError),
    /// The file has no chromosome 22 (CYP2D6) or 6 (HLA).
    NoContig(&'static str),
    NoIndex,
    /// Too few reads where the gene is to say anything.
    TooFewReads(&'static str),
}

impl std::error::Error for PgxError {}

impl std::fmt::Display for PgxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PgxError::Seq(e) => write!(f, "{e}"),
            PgxError::NoContig(c) => write!(f, "the file has no {c}"),
            PgxError::NoIndex => f.write_str("the file has no index"),
            PgxError::TooFewReads(g) => write!(f, "the file has too few reads at {g}"),
        }
    }
}

impl From<dna_seq::SeqError> for PgxError {
    fn from(e: dna_seq::SeqError) -> Self {
        PgxError::Seq(e)
    }
}

/// A base of a read placed on the reference.
#[derive(Clone, Copy, Debug)]
pub struct Aligned {
    /// 1-based position on the contig.
    pub pos: u32,
    pub base: u8,
    pub qual: u8,
}

/// An insertion or deletion in a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Indel {
    /// 1-based position of the first deleted base, or of the base before an insertion.
    pub pos: u32,
    pub len: u32,
    pub insertion: bool,
}

/// The aligned bases of a read, its indels and the span it covers.
pub fn walk(r: &Read, bases: &mut Vec<Aligned>, indels: &mut Vec<Indel>) -> Option<(u32, u32)> {
    bases.clear();
    indels.clear();
    if r.skip || r.start == 0 {
        return None;
    }
    let mut rpos = r.start;
    let mut qpos = 0usize;
    for op in &r.ops {
        match *op {
            Op::Match(n) => {
                for k in 0..n {
                    if let Some(&b) = r.seq.get(qpos + k as usize) {
                        let q = r.qual.get(qpos + k as usize).copied().unwrap_or(30);
                        bases.push(Aligned { pos: rpos + k, base: b.to_ascii_uppercase(), qual: if q == 255 { 30 } else { q } });
                    }
                }
                rpos += n;
                qpos += n as usize;
            }
            Op::ReadOnly(n) => {
                // Soft clips are not insertions: they come first or last.
                if !bases.is_empty() && qpos + (n as usize) < r.seq.len() {
                    indels.push(Indel { pos: rpos.saturating_sub(1), len: n, insertion: true });
                }
                qpos += n as usize;
            }
            Op::RefOnly(n) => {
                indels.push(Indel { pos: rpos, len: n, insertion: false });
                rpos += n;
            }
            Op::Nothing => {}
        }
    }
    if bases.is_empty() { None } else { Some((r.start, rpos.saturating_sub(1))) }
}

pub fn comp(b: u8) -> u8 {
    match b {
        b'A' => b'T',
        b'T' => b'A',
        b'C' => b'G',
        b'G' => b'C',
        x => x,
    }
}

/// Median of a list (0 when empty).
pub fn median(v: &mut Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_a_read_with_indels() {
        // 100-102 aligned, 2 bases inserted, 103-104 aligned, 105-106 deleted, 107-109 aligned, a soft clip.
        let r = Read {
            start: 100,
            ops: vec![Op::Match(3), Op::ReadOnly(2), Op::Match(2), Op::RefOnly(2), Op::Match(3), Op::ReadOnly(1)],
            seq: b"ACGTTCAGGGT".to_vec(),
            qual: vec![30; 11],
            mapq: 60,
            ..Default::default()
        };
        let (mut b, mut i) = (vec![], vec![]);
        let span = walk(&r, &mut b, &mut i).unwrap();
        assert_eq!(span, (100, 109));
        assert_eq!(b.iter().map(|x| x.pos).collect::<Vec<_>>(), vec![100, 101, 102, 103, 104, 107, 108, 109]);
        assert_eq!(i, vec![Indel { pos: 102, len: 2, insertion: true }, Indel { pos: 105, len: 2, insertion: false }]);
        // The soft clip at the end is not an insertion; a skipped read has nothing.
        let mut skipped = r.clone();
        skipped.skip = true;
        assert!(walk(&skipped, &mut b, &mut i).is_none());
    }

    #[test]
    fn the_median_and_the_complement() {
        assert_eq!(median(&mut vec![3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&mut vec![4.0, 1.0, 2.0, 3.0]), 2.5);
        assert_eq!(median(&mut vec![]), 0.0);
        assert_eq!(comp(b'A'), b'T');
        assert_eq!(Confidence::Good.worse(Confidence::Poor), Confidence::Poor);
    }
}
