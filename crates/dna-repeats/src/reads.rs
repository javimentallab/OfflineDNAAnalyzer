//! What one read says about a repeat, in the way ExpansionHunter sorts its reads
//! (Dolzhenko E et al., Genome Res 27:1895-1903 (2017), doi:10.1101/gr.225672.117; and
//! Bioinformatics 35:4754-4756 (2019), doi:10.1093/bioinformatics/btz431), written anew here
//! without its code:
//!
//! - **spanning**: the read holds the sequence on both sides of the repeat, so the whole
//!   repeat is inside it and can be measured;
//! - **flanking**: the read holds one side and then runs into the repeat until it ends, so the
//!   repeat is at least that long;
//! - **in the repeat**: the read is all repeat (and its pair was placed near the locus), so the
//!   repeat is longer than a read; how many of these there are says how much longer.
//!
//! The two sides are found by their sequence (a 14-base "anchor" taken from the reference next
//! to the repeat), not by where the aligner put the read: aligners often soft-clip or misplace
//! the reads of an expanded repeat.

/// Length of the anchors that recognise each side of the repeat: short, so that a read of 150
/// bases still spans repeats of up to about 120 bases.
pub const K: usize = 14;
/// Mismatches allowed in an anchor.
pub const MAX_MISMATCHES: u32 = 1;

fn complement(b: u8) -> u8 {
    match b {
        b'A' => b'T',
        b'C' => b'G',
        b'G' => b'C',
        b'T' => b'A',
        _ => b'N',
    }
}

pub fn revcomp(s: &[u8]) -> Vec<u8> {
    s.iter().rev().map(|&b| complement(b.to_ascii_uppercase())).collect()
}

/// A base of the read against a base of the motif (`N` in the motif is any base).
fn same(read: u8, motif: u8) -> bool {
    motif == b'N' || read.to_ascii_uppercase() == motif
}

/// Share of the bases that follow the motif. The read is cut in pieces of a few units and each
/// piece takes its best phase, so an inserted or missing base does not ruin the rest.
pub fn purity_one_strand(seq: &[u8], motif: &[u8]) -> f64 {
    if seq.is_empty() || motif.is_empty() {
        return 0.0;
    }
    let m = motif.len();
    let chunk = (4 * m).max(12);
    let mut hits = 0usize;
    for piece in seq.chunks(chunk) {
        let best = (0..m)
            .map(|r| piece.iter().enumerate().filter(|(i, b)| same(**b, motif[(i + r) % m])).count())
            .max()
            .unwrap_or(0);
        hits += best;
    }
    hits as f64 / seq.len() as f64
}

/// The same on whichever strand fits better (for reads whose strand is not known).
pub fn purity(seq: &[u8], motif: &[u8]) -> f64 {
    purity_one_strand(seq, motif).max(purity_one_strand(seq, &revcomp(motif)))
}

fn mismatches(a: &[u8], b: &[u8]) -> u32 {
    a.iter().zip(b).filter(|(x, y)| x.to_ascii_uppercase() != y.to_ascii_uppercase()).count() as u32
}

/// The only place where `anchor` is found with the fewest mismatches (at most
/// `MAX_MISMATCHES`); `None` when it is not there or is there twice equally well.
pub fn find_anchor(seq: &[u8], anchor: &[u8]) -> Option<usize> {
    if seq.len() < anchor.len() {
        return None;
    }
    let mut best: Option<(u32, usize)> = None;
    let mut tie = false;
    for i in 0..=seq.len() - anchor.len() {
        let mm = mismatches(&seq[i..i + anchor.len()], anchor);
        if mm > MAX_MISMATCHES {
            continue;
        }
        match best {
            Some((b, _)) if mm > b => {}
            Some((b, _)) if mm == b => tie = true,
            _ => {
                best = Some((mm, i));
                tie = false;
            }
        }
    }
    match best {
        Some((_, i)) if !tie => Some(i),
        _ => None,
    }
}

/// A sequence that looks like itself moved by one to six bases (a repeat): a poor anchor, as
/// it could be found one unit away. Moved copies that differ in two bases or more are only
/// confused when the read has an error just there, and then the read ties and is left out.
fn periodic(a: &[u8]) -> bool {
    (1..=6).any(|s| mismatches(&a[s..], &a[..a.len() - s]) < 2)
}

/// How many times `anchor` fits in `text` with at most `MAX_MISMATCHES`.
fn hits(text: &[u8], anchor: &[u8]) -> usize {
    if text.len() < anchor.len() {
        return 0;
    }
    (0..=text.len() - anchor.len()).filter(|&i| mismatches(&text[i..i + anchor.len()], anchor) <= MAX_MISMATCHES).count()
}

/// One locus ready to be looked for in the reads.
#[derive(Clone, Debug)]
pub struct LocusSeq {
    pub motif: Vec<u8>,
    pub left_anchor: Vec<u8>,
    /// Reference bases between the left anchor and the repeat.
    pub left_gap: usize,
    pub right_anchor: Vec<u8>,
    /// Reference bases between the repeat and the right anchor.
    pub right_gap: usize,
    /// Length of the repeat in the reference.
    pub ref_len: usize,
}

/// What one read says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// The whole repeat, this many bases.
    Spanning(u32),
    /// One side and then at least this many bases of repeat, to the end of the read.
    Flanking(u32),
    /// All repeat.
    InRepeat,
    Nothing,
}

impl LocusSeq {
    /// Chooses anchors next to the repeat that are not repetitive and appear only once
    /// around it.
    pub fn new(motif: &str, left: &str, repeat: &str, right: &str) -> LocusSeq {
        let (l, r) = (left.as_bytes(), right.as_bytes());
        let whole: Vec<u8> = [l, repeat.as_bytes(), r].concat();
        let good = |a: &[u8]| !periodic(a) && hits(&whole, a) == 1;
        let mut left_gap = 0;
        while left_gap + K < l.len() && !good(&l[l.len() - left_gap - K..l.len() - left_gap]) {
            left_gap += 1;
        }
        let mut right_gap = 0;
        while right_gap + K < r.len() && !good(&r[right_gap..right_gap + K]) {
            right_gap += 1;
        }
        LocusSeq {
            motif: motif.as_bytes().to_vec(),
            left_anchor: l[l.len() - left_gap - K..l.len() - left_gap].to_vec(),
            left_gap,
            right_anchor: r[right_gap..right_gap + K].to_vec(),
            right_gap,
            ref_len: repeat.len(),
        }
    }

    /// Bases a read needs besides the repeat to be spanning.
    pub fn spanning_overhead(&self) -> usize {
        2 * K + self.left_gap + self.right_gap
    }

    /// Does the piece run in the repeat up to its end? (A read that left the repeat before
    /// its end without showing the other anchor says nothing sure.)
    fn repeat_to_the_end(&self, piece: &[u8], at_end: bool) -> bool {
        let m = self.motif.len();
        if piece.len() < 2 * m {
            return false;
        }
        let last = (4 * m).max(12).min(piece.len());
        let edge = if at_end { &piece[piece.len() - last..] } else { &piece[..last] };
        purity_one_strand(piece, &self.motif) >= 0.85 && purity_one_strand(edge, &self.motif) >= 0.8
    }

    fn classify_strand(&self, s: &[u8]) -> Evidence {
        let l = find_anchor(s, &self.left_anchor);
        let r = find_anchor(s, &self.right_anchor);
        match (l, r) {
            (Some(a), Some(b)) if b >= a + K => {
                let seg = (b - a - K) as i64 - self.left_gap as i64 - self.right_gap as i64;
                Evidence::Spanning(seg.max(0) as u32)
            }
            (Some(_), Some(_)) => Evidence::Nothing,
            (Some(a), None) => {
                let from = a + K + self.left_gap;
                if from >= s.len() {
                    return Evidence::Nothing;
                }
                let tail = &s[from..];
                if self.repeat_to_the_end(tail, true) { Evidence::Flanking(tail.len() as u32) } else { Evidence::Nothing }
            }
            (None, Some(b)) => {
                if b < self.right_gap {
                    return Evidence::Nothing;
                }
                let head = &s[..b - self.right_gap];
                if self.repeat_to_the_end(head, false) { Evidence::Flanking(head.len() as u32) } else { Evidence::Nothing }
            }
            (None, None) => {
                if s.len() >= 50 && purity_one_strand(s, &self.motif) >= 0.9 {
                    Evidence::InRepeat
                } else {
                    Evidence::Nothing
                }
            }
        }
    }

    /// What a read says. Reads placed by the aligner are on the reference strand; for
    /// unplaced reads (`any_strand`) both strands are tried.
    pub fn classify(&self, seq: &[u8], any_strand: bool) -> Evidence {
        let e = self.classify_strand(seq);
        if e == Evidence::Nothing && any_strand {
            return self.classify_strand(&revcomp(seq));
        }
        e
    }
}
