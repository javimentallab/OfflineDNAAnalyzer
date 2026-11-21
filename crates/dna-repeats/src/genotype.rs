//! From the reads of a locus to the number of copies of each allele, with its uncertainty.
//!
//! - Alleles shorter than a read: the spanning reads give their size; the most likely pair of
//!   sizes (one for a haploid X) is chosen with a simple error model in which a read may
//!   show one or more units more or fewer than the real allele (PCR and sequencing slippage).
//!   The interval is every size whose likelihood is within 1.92 log units of the best
//!   (an approximate 95 % interval).
//! - Alleles longer than the reads ("long"): seen as flanking reads that run into the repeat
//!   beyond the short allele and reads that are all repeat. Their number, against the depth
//!   of the region, estimates the length as ExpansionHunter does: with `L` the read length and
//!   `λ` the reads that start per base on one copy of the chromosome, a repeat of `R` bases
//!   holds about `λ·(R − L + 1)` reads that are all repeat. The interval comes from the
//!   Poisson interval of that count. Reads of a long repeat are often placed elsewhere in the
//!   genome or left unplaced, so the size can be larger: the estimate is a lower bound more
//!   than a measure.

use serde::Serialize;

/// What the reads of one locus showed.
#[derive(Clone, Debug, Default)]
pub struct LocusReads {
    /// Bases of repeat in each spanning read.
    pub spanning: Vec<u32>,
    /// Bases of repeat (at least) in each flanking read.
    pub flanking: Vec<u32>,
    pub in_repeat: u32,
    /// Mean depth around the repeat.
    pub depth: f64,
    /// Typical read length.
    pub read_len: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Measured in reads that hold it whole.
    Spanning,
    /// Longer than the reads: from flanking reads only (the repeat ends inside a read length).
    Flanking,
    /// Longer than the reads: from the reads that are all repeat.
    InRepeat,
}

#[derive(Clone, Debug, Serialize)]
pub struct AlleleCall {
    /// Most likely number of copies.
    pub copies: u32,
    /// Interval (approximate 95 %).
    pub low: u32,
    /// `None`: no upper limit can be given.
    pub high: Option<u32>,
    pub source: Source,
    /// Reads that support it (spanning reads near it, or flanking and in-repeat reads).
    pub reads: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Call {
    pub alleles: Vec<AlleleCall>,
    /// Share of the spanning reads within one unit of a called allele.
    pub consistent: f64,
    /// No spanning read at all although there is a long allele: the other allele was not
    /// seen (it may be long too).
    pub other_unseen: bool,
    /// Flanking reads beyond the short allele and reads all in repeat.
    pub long_flanking: u32,
    pub in_repeat: u32,
}

/// Chance that a read shows `k` units for an allele of `a` (slippage of one or more units).
fn p_read(k: u32, a: u32) -> f64 {
    let d = k.abs_diff(a);
    let p = if d == 0 { 0.85 } else { 0.15 * 0.5 * 0.6 * 0.4f64.powi(d as i32 - 1) };
    p.max(1e-9)
}

fn ll_one(v: &[u32], a: u32) -> f64 {
    v.iter().map(|&k| p_read(k, a).ln()).sum()
}

fn ll_two(v: &[u32], a: u32, b: u32) -> f64 {
    v.iter().map(|&k| (0.5 * p_read(k, a) + 0.5 * p_read(k, b)).ln()).sum()
}

/// Every size whose likelihood is within 1.92 of the best, the other allele fixed.
fn interval(best: f64, lo_hi: (u32, u32), ll: &dyn Fn(u32) -> f64) -> (u32, u32) {
    let ok: Vec<u32> = (lo_hi.0..=lo_hi.1).filter(|&x| ll(x) >= best - 1.92).collect();
    (*ok.first().unwrap_or(&lo_hi.0), *ok.last().unwrap_or(&lo_hi.1))
}

/// The short alleles from the spanning reads (in units).
fn call_short(v: &[u32], ploidy: u8) -> Vec<AlleleCall> {
    if v.is_empty() {
        return Vec::new();
    }
    let lo = *v.iter().min().unwrap();
    let hi = *v.iter().max().unwrap();
    let span = (lo.saturating_sub(3), hi + 3);
    let mut cands: Vec<u32> = v.to_vec();
    cands.sort_unstable();
    cands.dedup();
    let assigned = |a: u32, b: Option<u32>| -> (u32, u32) {
        let mut na = 0;
        let mut nb = 0;
        for &k in v {
            match b {
                Some(b) if p_read(k, b) > p_read(k, a) => nb += 1,
                _ => na += 1,
            }
        }
        (na, nb)
    };
    let one = |a: u32, n: u32, ll: &dyn Fn(u32) -> f64, best: f64| {
        let (l, h) = interval(best, span, ll);
        AlleleCall { copies: a, low: l.min(a), high: Some(h.max(a)), source: Source::Spanning, reads: n }
    };
    let (best_a, best_one) = cands.iter().map(|&a| (a, ll_one(v, a))).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap();
    if ploidy == 1 {
        return vec![one(best_a, v.len() as u32, &|x| ll_one(v, x), best_one)];
    }
    let mut best = (best_a, best_a, ll_two(v, best_a, best_a));
    for (i, &a) in cands.iter().enumerate() {
        for &b in &cands[i..] {
            let l = ll_two(v, a, b);
            if l > best.2 + 1e-9 {
                best = (a, b, l);
            }
        }
    }
    let (a, b, l) = best;
    if a == b {
        let x = one(a, v.len() as u32, &|x| ll_two(v, x, x), l);
        return vec![x.clone(), x];
    }
    let (na, nb) = assigned(a, Some(b));
    vec![one(a, na, &|x| ll_two(v, x, b), l), one(b, nb, &|x| ll_two(v, a, x), l)]
}

/// Quantile of the chi-square distribution (Wilson-Hilferty approximation).
fn chi2_quantile(p: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return 0.0;
    }
    // Normal quantile (Acklam's rational approximation is overkill: two values are needed).
    let z = if p < 0.5 { -1.959_963_985 } else { 1.959_963_985 };
    let a = 2.0 / (9.0 * k);
    (k * (1.0 - a + z * a.sqrt()).powi(3)).max(0.0)
}

/// 95 % interval of a Poisson mean from one count (Garwood).
pub fn poisson_interval(n: u32) -> (f64, f64) {
    let lo = if n == 0 { 0.0 } else { 0.5 * chi2_quantile(0.025, 2.0 * n as f64) };
    let hi = 0.5 * chi2_quantile(0.975, 2.0 * n as f64 + 2.0);
    (lo, hi)
}

/// Sizes in bases to copies (rounded).
fn units(bp: u32, m: usize) -> u32 {
    ((bp as f64) / m as f64).round() as u32
}

/// The call of one locus. `overhead`: bases a read needs besides the repeat to span it;
/// `ref_len`: bases of the repeat in the reference; `short_only`: alanine codon repeats,
/// whose expansions are always short.
pub fn call(r: &LocusReads, m: usize, ploidy: u8, overhead: usize, ref_len: usize, short_only: bool) -> Call {
    let span: Vec<u32> = r.spanning.iter().map(|&b| units(b, m)).collect();
    let short = call_short(&span, ploidy);
    let consistent = if span.is_empty() {
        0.0
    } else {
        span.iter().filter(|&&k| short.iter().any(|a| k.abs_diff(a.copies) <= 1)).count() as f64 / span.len() as f64
    };
    let max_short = short.iter().map(|a| a.copies).max().unwrap_or(0);
    // The longest repeat a read can span. A flanking read with more repeat than that, and more
    // than the longest short allele (plus slippage), comes from an allele that no read can span.
    let spannable = (r.read_len as usize).saturating_sub(overhead) as u32;
    let long_flanks: Vec<u32> = r
        .flanking
        .iter()
        .copied()
        .filter(|&b| b > spannable && (b as f64 / m as f64) > max_short as f64 + 2.0)
        .collect();
    let n_long = long_flanks.len() as u32;
    // Repeat almost to the end of a whole read: at least as long as a read.
    let full = (r.read_len as usize).saturating_sub(overhead / 2 + 2 * m) as u32;
    let n_full = long_flanks.iter().filter(|&&b| b >= full).count() as u32;
    // Where even the reference repeat cannot be spanned (a long normal range), flanking reads
    // alone say nothing: it takes reads that are all repeat as well.
    let ref_spannable = ref_len + overhead <= r.read_len as usize;
    let long = !short_only
        && ((n_long >= 2 && (ref_spannable || r.in_repeat >= 1)) || (n_long >= 1 && r.in_repeat >= 2) || (n_full >= 1 && r.in_repeat >= 2));
    let mut c = Call { consistent, long_flanking: n_long, in_repeat: r.in_repeat, ..Default::default() };
    if !long {
        c.alleles = short;
        return c;
    }
    let l = r.read_len.max(1) as f64;
    let max_flank_bp = long_flanks.iter().copied().max().unwrap_or(0);
    let floor = ((max_flank_bp as f64 / m as f64).floor() as u32).max(max_short + 1);
    let maxed = n_full > 0;
    let haps = if ploidy == 2 { 2.0 } else { 1.0 };
    let lambda = r.depth / haps / l;
    let allele = if !maxed && r.in_repeat == 0 {
        // Ends within a read length of the anchor.
        let top = ((r.read_len as usize).saturating_sub(overhead / 2) as f64 / m as f64).ceil() as u32;
        // The end of a flanking read may hold a few bases of the other side (too few to be
        // recognised): the lower end of the interval allows for them, but never below what a
        // read could have spanned.
        let slack = (crate::reads::K as f64 / m as f64).ceil() as u32;
        let low = floor.saturating_sub(slack).max(spannable / m as u32 + 1).min(floor);
        AlleleCall { copies: floor, low, high: Some(top.max(floor)), source: Source::Flanking, reads: n_long }
    } else if lambda <= 0.0 {
        AlleleCall { copies: floor, low: floor, high: None, source: Source::InRepeat, reads: n_long + r.in_repeat }
    } else {
        let n = r.in_repeat;
        let (lo, hi) = poisson_interval(n);
        let to_units = |x: f64| (((l + x / lambda) / m as f64).round() as u32).max(floor);
        AlleleCall { copies: to_units(n as f64), low: to_units(lo), high: Some(to_units(hi)), source: Source::InRepeat, reads: n_long + n }
    };
    if ploidy == 1 {
        c.alleles = vec![allele];
    } else if short.is_empty() {
        c.other_unseen = true;
        c.alleles = vec![allele.clone(), allele];
    } else {
        // The short allele is the best single size of the spanning reads.
        let a = call_short(&span, 1).remove(0);
        c.alleles = vec![a, allele];
    }
    c
}
