//! Adding the bases of the reads to the positions they cover (a pileup limited to the
//! positions asked for).

use crate::call::{base_code, CallOptions, Evidence};
use crate::sites::Site;

/// CIGAR operation reduced to what the pileup needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Aligned bases (`M`, `=`, `X`).
    Match(u32),
    /// Bases of the read not in the reference (`I`, `S`).
    ReadOnly(u32),
    /// Reference bases without read bases (`D`, `N`).
    RefOnly(u32),
    /// `H`, `P`.
    Nothing,
}

/// One read, already converted from BAM or CRAM.
#[derive(Clone, Debug, Default)]
pub struct Read {
    /// 1-based position of the first aligned base.
    pub start: u32,
    pub ops: Vec<Op>,
    /// Bases as letters.
    pub seq: Vec<u8>,
    /// Phred qualities (no offset); empty when the file has none.
    pub qual: Vec<u8>,
    pub mapq: u8,
    /// The mate is on the same chromosome and starts at this 1-based position.
    pub mate_start: Option<u32>,
    pub first_segment: bool,
    /// Unmapped, secondary, supplementary, failing quality checks or a duplicate.
    pub skip: bool,
    /// Unmapped (and nothing else that would leave it out): `skip` is also set, but its bases
    /// are kept, for the analyses that look at the reads a region's pairs left unplaced
    /// (repeat expansions).
    pub unmapped: bool,
}

impl Read {
    pub fn clear(&mut self) {
        self.ops.clear();
        self.seq.clear();
        self.qual.clear();
        self.mate_start = None;
        self.skip = false;
        self.unmapped = false;
        self.first_segment = false;
        self.mapq = 0;
        self.start = 0;
    }

    /// Reference span (number of reference positions covered).
    pub fn span(&self) -> u32 {
        self.ops.iter().map(|o| match o {
            Op::Match(n) | Op::RefOnly(n) => *n,
            _ => 0,
        }).sum()
    }
}

/// Bases added at the positions of one region.
pub struct Pileup<'s> {
    pub sites: &'s [Site],
    pub evidence: Vec<Evidence>,
    /// Reads used.
    pub reads: u64,
}

impl<'s> Pileup<'s> {
    pub fn new(sites: &'s [Site]) -> Self {
        Pileup { sites, evidence: vec![Evidence::default(); sites.len()], reads: 0 }
    }

    /// Adds one read. Where the two reads of a pair overlap, the same piece of DNA was read
    /// twice: only one of them counts there (the one that starts first; with the same start,
    /// the first of the pair), so a position is not counted as two independent reads.
    pub fn add(&mut self, r: &Read, o: &CallOptions) {
        if r.skip || r.mapq < o.min_mapq || r.start == 0 || self.sites.is_empty() {
            return;
        }
        let end = r.start + r.span(); // exclusive
        let mut limit = end;
        if let Some(m) = r.mate_start {
            if m == r.start && !r.first_segment {
                return;
            }
            if m > r.start && m < end {
                limit = m;
            }
        }
        let mut i = self.sites.partition_point(|s| s.pos < r.start);
        if i >= self.sites.len() || self.sites[i].pos >= limit {
            return;
        }
        self.reads += 1;
        let mut rpos = r.start;
        let mut qpos = 0usize;
        for op in &r.ops {
            if i >= self.sites.len() || rpos >= limit {
                break;
            }
            match *op {
                Op::Match(n) => {
                    let block_end = (rpos + n).min(limit);
                    while i < self.sites.len() && self.sites[i].pos < block_end {
                        let off = (self.sites[i].pos - rpos) as usize;
                        if let Some(&b) = r.seq.get(qpos + off) {
                            // 255: the file has no qualities (as missing ones, 30, the same as
                            // CYP2D6 and HLA).
                            let q = r.qual.get(qpos + off).copied().filter(|q| *q != 255).unwrap_or(30);
                            if q >= o.min_base_quality
                                && let Some(code) = base_code(b)
                            {
                                self.evidence[i].add(code, q);
                            }
                        }
                        i += 1;
                    }
                    rpos += n;
                    qpos += n as usize;
                }
                Op::ReadOnly(n) => qpos += n as usize,
                Op::RefOnly(n) => {
                    rpos += n;
                    while i < self.sites.len() && self.sites[i].pos < rpos {
                        i += 1;
                    }
                }
                Op::Nothing => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::Site;

    fn site(pos: u32) -> Site {
        Site { pos, reference: 0, alleles: 0, rsid: 0 }
    }

    fn read(start: u32, ops: Vec<Op>, seq: &str) -> Read {
        Read { start, ops, seq: seq.as_bytes().to_vec(), qual: vec![30; seq.len()], mapq: 60, ..Default::default() }
    }

    #[test]
    fn walks_the_cigar() {
        let sites = [site(100), site(103), site(105), site(110)];
        let mut p = Pileup::new(&sites);
        let o = CallOptions::default();
        // 100-102 aligned (ACG), 2 inserted (TT), 103-104 aligned (CA), 105-106 deleted,
        // 107-110 aligned (GGGT), soft clip.
        let r = read(100, vec![Op::Match(3), Op::ReadOnly(2), Op::Match(2), Op::RefOnly(2), Op::Match(4), Op::ReadOnly(1)], "ACGTTCAGGGTN");
        p.add(&r, &o);
        assert_eq!(p.evidence[0].counts, [1, 0, 0, 0]); // 100 A
        assert_eq!(p.evidence[1].counts, [0, 1, 0, 0]); // 103 C
        assert_eq!(p.evidence[2].depth(), 0); // 105 deleted
        assert_eq!(p.evidence[3].counts, [0, 0, 0, 1]); // 110 T
    }

    #[test]
    fn overlapping_mates_count_once() {
        let sites = [site(100), site(150)];
        let o = CallOptions::default();
        let mut p = Pileup::new(&sites);
        let mut a = read(90, vec![Op::Match(100)], &"A".repeat(100));
        a.mate_start = Some(120);
        a.first_segment = true;
        let mut b = read(120, vec![Op::Match(100)], &"A".repeat(100));
        b.mate_start = Some(90);
        p.add(&a, &o);
        p.add(&b, &o);
        assert_eq!(p.evidence[0].depth(), 1);
        assert_eq!(p.evidence[1].depth(), 1);
        // Same start: only the first of the pair.
        let mut p = Pileup::new(&sites);
        let mut c = read(95, vec![Op::Match(100)], &"A".repeat(100));
        c.mate_start = Some(95);
        let mut d = c.clone();
        c.first_segment = true;
        d.first_segment = false;
        p.add(&c, &o);
        p.add(&d, &o);
        assert_eq!(p.evidence[0].depth(), 1);
    }

    #[test]
    fn missing_qualities_are_read() {
        let o = CallOptions::default();
        let sites = [site(105)];
        let mut p = Pileup::new(&sites);
        let mut r = read(100, vec![Op::Match(10)], "AAAAAAAAAA");
        r.qual = vec![255; 10];
        r.mapq = u8::MAX;
        p.add(&r, &o);
        assert_eq!(p.evidence[0].depth(), 1);
    }

    #[test]
    fn filters_mapping_and_base_quality() {
        let sites = [site(100)];
        let o = CallOptions::default();
        let mut p = Pileup::new(&sites);
        let mut r = read(100, vec![Op::Match(1)], "A");
        r.mapq = 5;
        p.add(&r, &o);
        let mut r2 = read(100, vec![Op::Match(1)], "A");
        r2.qual = vec![10];
        p.add(&r2, &o);
        assert_eq!(p.evidence[0].depth(), 0);
    }
}
