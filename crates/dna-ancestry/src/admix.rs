//! Ancestry proportions as a mixture of reference groups: the model of ADMIXTURE with the
//! reference frequencies fixed (supervised admixture; Alexander, Novembre & Lange, Genome Res
//! 2009), for any number of components. Shared by this section and by Polygenic risk (which
//! uses the five continental groups of 1000 Genomes, `dna_polygenic::admix`).
//!
//! - Frequencies are kept off 0 and 1 (half a copy added on each side, then clipped), so a
//!   single odd reading cannot weigh without limit.
//! - A component may have no unmixed reference people (Native American ancestry in 1000
//!   Genomes, whose four Latin American populations are mixtures): its frequencies are
//!   deduced from mixed people together with their proportions (semi-supervised admixture,
//!   `reference`), with the other components fixed.
//! - The proportions are found by EM accelerated with SQUAREM (Varadhan & Roland, Scand J Stat
//!   2008), and their uncertainty by a jackknife over chromosomes (weighted delete-one-block
//!   jackknife, Busing, Meijer & van der Leeden 1999, as in ADMIXTOOLS), which accounts for
//!   neighbouring positions inherited together.
//!
//! Frequencies are row-major: `f[j * k + c]` is the frequency of the counted allele in
//! component `c` at site `j`.

use std::ops::Range;

/// Frequencies are kept off 0 and 1.
const F_MIN: f64 = 1e-3;
/// Sites used to fit the mixed reference people's proportions.
const SUBSET: usize = 8000;
const MAX_CYCLES: usize = 300;
const MAX_ITER: usize = 2000;
const TOL_REFERENCE: f64 = 1e-4;
const TOL: f64 = 1e-7;
/// Log-likelihood change (natural log units) below which the EM of one person stops.
const LL_TOL: f64 = 1e-4;
/// An extrapolated step never takes a share below this: the EM multiplies shares, so one
/// pushed almost to zero would take thousands of steps to come back.
const Q_FLOOR: f64 = 1e-5;
/// Final shares below this (0.01 %) are reported as zero.
const Q_ZERO: f64 = 1e-4;

pub fn clip(x: f64) -> f64 {
    x.clamp(F_MIN, 1.0 - F_MIN)
}

/// Frequency from counted copies out of `called` copies, with half a copy on each side.
pub fn freq(alt: f64, called: f64) -> f64 {
    clip((alt + 0.5) / (called + 1.0))
}

/// Range of sites of every chromosome present (sites sorted by chromosome).
pub fn blocks(chrom: &[u8]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=chrom.len() {
        if i == chrom.len() || chrom[i] != chrom[start] {
            if i > start {
                out.push(start..i);
            }
            start = i;
        }
    }
    out
}

/// Frequencies of every component, with the free one deduced; and the proportions of the
/// mixed people it was deduced from.
pub struct Reference {
    pub f: Vec<f64>,
    /// Row-major, `k` per person.
    pub mixed_q: Vec<f64>,
    pub iterations: usize,
}

/// Unknowns of the semi-supervised fit: the proportions of the mixed people (row-major) and
/// the free component's frequency at every site.
#[derive(Clone)]
struct State {
    q: Vec<f64>,
    fa: Vec<f64>,
}

/// One EM step of the semi-supervised fit over a chunk of sites: sums for the people's new
/// proportions, the new free frequencies of the chunk and the log-likelihood of the state it
/// started from (with the half-copy prior on each frequency).
#[allow(clippy::too_many_arguments)]
fn em_chunk(f: &[f64], k: usize, free: usize, fa: &[f64], g: &[u8], n: usize, q: &[f64], sums: &mut [f64], new_fa: &mut [f64]) -> f64 {
    let mut ll = 0.0;
    let mut fj = vec![0.0; k];
    for j in 0..fa.len() {
        fj.copy_from_slice(&f[j * k..(j + 1) * k]);
        fj[free] = fa[j];
        let row = &g[j * n..(j + 1) * n];
        let (mut ca, mut cr) = (0.0, 0.0);
        for (i, &gi) in row.iter().enumerate() {
            let qi = &q[i * k..(i + 1) * k];
            let p: f64 = (0..k).map(|c| qi[c] * fj[c]).sum::<f64>().clamp(1e-9, 1.0 - 1e-9);
            let (x, y) = (gi as f64, (2 - gi) as f64);
            ll += x * p.ln() + y * (1.0 - p).ln();
            let a = x / p;
            let b = y / (1.0 - p);
            let s = &mut sums[i * k..(i + 1) * k];
            for c in 0..k {
                s[c] += qi[c] * (fj[c] * a + (1.0 - fj[c]) * b);
            }
            ca += qi[free] * fj[free] * a;
            cr += qi[free] * (1.0 - fj[free]) * b;
        }
        ll += 0.5 * (fj[free].ln() + (1.0 - fj[free]).ln());
        new_fa[j] = clip((ca + 0.5) / (ca + cr + 1.0));
    }
    ll
}

/// One EM step on every site (in parallel); returns the new state and the log-likelihood of
/// the old one.
fn em_step(f: &[f64], k: usize, free: usize, g: &[u8], s: &State, n: usize, threads: usize) -> (State, f64) {
    let m = s.fa.len();
    let chunk = m.div_ceil(threads).max(1);
    let parts: Vec<(Vec<f64>, Vec<f64>, f64)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                sc.spawn(move || {
                    let r = (t * chunk).min(m)..((t + 1) * chunk).min(m);
                    let mut sums = vec![0.0; n * k];
                    let mut fa = vec![0.0; r.len()];
                    let ll = em_chunk(&f[r.start * k..r.end * k], k, free, &s.fa[r.clone()], &g[r.start * n..r.end * n], n, &s.q, &mut sums, &mut fa);
                    (sums, fa, ll)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().expect("admixture thread")).collect()
    });
    let mut sums = vec![0.0; n * k];
    let mut fa = Vec::with_capacity(m);
    let mut ll = 0.0;
    for (s, part, l) in parts {
        for (a, b) in sums.iter_mut().zip(&s) {
            *a += b;
        }
        fa.extend(part);
        ll += l;
    }
    let q = sums.iter().map(|s| s / (2.0 * m as f64)).collect();
    (State { q, fa }, ll)
}

/// Back inside the allowed values after an extrapolation: frequencies within limits,
/// proportions not negative and adding up to 1.
fn project(s: &mut State, k: usize) {
    s.fa.iter_mut().for_each(|x| *x = clip(*x));
    for q in s.q.chunks_mut(k) {
        q.iter_mut().for_each(|x| *x = x.max(Q_FLOOR));
        let t: f64 = q.iter().sum();
        q.iter_mut().for_each(|x| *x /= t);
    }
}

/// Frequencies of every component: the fixed ones as given (`f`, with any value in the
/// free column), the free one (`free`) deduced with the mixed people (`n` of them, copies
/// in `g`, row-major per site), in two stages:
/// 1. Their proportions and the free frequencies together, by EM on at most `SUBSET` sites
///    spread over the genome, accelerated with SQUAREM: two EM steps give a direction, the
///    step is lengthened along it and a third EM step steadies it; if that lowers the
///    likelihood, the plain second step is kept.
/// 2. With those proportions fixed, the free frequency at every site, the one that makes
///    the mixed people's copies most likely (Newton's method; one unknown per site, concave).
pub fn reference(mut f: Vec<f64>, k: usize, free: usize, g: &[u8], n: usize, threads: usize) -> Reference {
    let m = if k == 0 { 0 } else { f.len() / k };
    if m == 0 || n == 0 {
        return Reference { f, mixed_q: vec![], iterations: 0 };
    }
    let threads = threads.clamp(1, 16);
    let take: Vec<usize> = if m > SUBSET { (0..SUBSET).map(|i| i * m / SUBSET).collect() } else { (0..m).collect() };
    let f_sub: Vec<f64> = take.iter().flat_map(|&j| f[j * k..(j + 1) * k].iter().copied()).collect();
    let g_sub: Vec<u8> = take.iter().flat_map(|&j| g[j * n..(j + 1) * n].iter().copied()).collect();
    let (q, iterations) = fit_people(&f_sub, k, free, &g_sub, n, threads);
    let fa = free_frequencies(&f, k, free, g, &q, n, threads);
    for (j, a) in fa.into_iter().enumerate() {
        f[j * k + free] = a;
    }
    Reference { f, mixed_q: q, iterations }
}

/// Free frequency at every site with the people's proportions `q` fixed.
fn free_frequencies(f: &[f64], k: usize, free: usize, g: &[u8], q: &[f64], n: usize, threads: usize) -> Vec<f64> {
    let m = f.len() / k;
    let chunk = m.div_ceil(threads).max(1);
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                sc.spawn(move || {
                    let r = (t * chunk).min(m)..((t + 1) * chunk).min(m);
                    r.map(|j| {
                        let fj = &f[j * k..(j + 1) * k];
                        let row = &g[j * n..(j + 1) * n];
                        // Copies expected from the fixed components, and the weight of the free one.
                        let c: Vec<f64> = (0..n).map(|i| (0..k).filter(|&c| c != free).map(|c| q[i * k + c] * fj[c]).sum()).collect();
                        let mut x = fj[free];
                        for _ in 0..30 {
                            // Log-likelihood with the half-copy prior: first and second derivatives.
                            let (mut d1, mut d2) = (0.5 / x - 0.5 / (1.0 - x), -0.5 / (x * x) - 0.5 / ((1.0 - x) * (1.0 - x)));
                            for (i, &gi) in row.iter().enumerate() {
                                let w = q[i * k + free];
                                let p = (c[i] + w * x).clamp(1e-9, 1.0 - 1e-9);
                                let (a, b) = (gi as f64, (2 - gi) as f64);
                                d1 += w * (a / p - b / (1.0 - p));
                                d2 -= w * w * (a / (p * p) + b / ((1.0 - p) * (1.0 - p)));
                            }
                            let next = clip(x - d1 / d2);
                            let done = (next - x).abs() < 1e-7;
                            x = next;
                            if done {
                                break;
                            }
                        }
                        x
                    })
                    .collect::<Vec<f64>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("admixture thread")).collect()
    })
}

/// Stage 1 of `reference`: the mixed people's proportions (and the free frequencies on
/// these sites, discarded), with the EM steps it took.
fn fit_people(f: &[f64], k: usize, free: usize, g: &[u8], n: usize, threads: usize) -> (Vec<f64>, usize) {
    let m = f.len() / k;
    // Start: the free column as given, and equal proportions.
    let mut s = State { q: vec![1.0 / k as f64; n * k], fa: (0..m).map(|j| f[j * k + free]).collect() };
    let mut steps = 0;
    let mut last_ll = f64::NEG_INFINITY;
    for _ in 0..MAX_CYCLES {
        let (s1, ll0) = em_step(f, k, free, g, &s, n, threads);
        let (s2, ll1) = em_step(f, k, free, g, &s1, n, threads);
        steps += 2;
        // r = s1 - s0, v = s2 - 2 s1 + s0, over every unknown.
        let (mut rr, mut vv) = (0.0, 0.0);
        let mut diff = |a: f64, b: f64, c: f64| {
            rr += (b - a) * (b - a);
            vv += (c - 2.0 * b + a) * (c - 2.0 * b + a);
        };
        for i in 0..s.q.len() {
            diff(s.q[i], s1.q[i], s2.q[i]);
        }
        for j in 0..m {
            diff(s.fa[j], s1.fa[j], s2.fa[j]);
        }
        let alpha = if vv > 0.0 { -(rr / vv).sqrt() } else { -1.0 };
        let alpha = alpha.min(-1.0);
        let ext = |a: f64, b: f64, c: f64| a - 2.0 * alpha * (b - a) + alpha * alpha * (c - 2.0 * b + a);
        let mut sx = State {
            q: (0..s.q.len()).map(|i| ext(s.q[i], s1.q[i], s2.q[i])).collect(),
            fa: (0..m).map(|j| ext(s.fa[j], s1.fa[j], s2.fa[j])).collect(),
        };
        project(&mut sx, k);
        let (s3, llx) = em_step(f, k, free, g, &sx, n, threads);
        steps += 1;
        let next = if llx >= ll1 { s3 } else { s2 };
        let change = next.q.iter().zip(&s.q).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        let ll = ll0.max(ll1).max(llx);
        s = next;
        if change < TOL_REFERENCE || (ll - last_ll).abs() < 1e-9 * ll.abs() {
            break;
        }
        last_ll = ll;
    }
    (s.q, steps)
}

/// Proportions of one person (copies `g` at each site) with fixed frequencies, on the
/// given ranges of sites; components without reference people (`present` false) stay at 0.
pub fn proportions(f: &[f64], k: usize, present: &[bool], g: &[u8], ranges: &[Range<usize>]) -> Vec<f64> {
    proportions_from(f, k, present, g, ranges, None)
}

/// As `proportions`, starting the EM at `start` (a nearby answer converges sooner).
fn proportions_from(f: &[f64], k: usize, present: &[bool], g: &[u8], ranges: &[Range<usize>], start: Option<&[f64]>) -> Vec<f64> {
    proportions_with(f, k, present, g, ranges, start, 1, TOL, LL_TOL)
}

/// The ranges of sites split into `parts` runs of about the same number of sites.
fn split(ranges: &[Range<usize>], parts: usize) -> Vec<Vec<Range<usize>>> {
    let m: usize = ranges.iter().map(|r| r.len()).sum();
    let per = m.div_ceil(parts.max(1)).max(1);
    let mut out: Vec<Vec<Range<usize>>> = vec![Vec::new()];
    let mut room = per;
    for r in ranges {
        let mut r = r.clone();
        while !r.is_empty() {
            if room == 0 {
                out.push(Vec::new());
                room = per;
            }
            let take = r.len().min(room);
            out.last_mut().unwrap().push(r.start..r.start + take);
            r.start += take;
            room -= take;
        }
    }
    out
}

/// One EM step from `q` over some ranges of sites: the sums for the new proportions (not yet
/// divided by the alleles) and the log-likelihood of `q`.
fn step_sums(f: &[f64], k: usize, g: &[u8], ranges: &[Range<usize>], q: &[f64]) -> (Vec<f64>, f64) {
    let mut s = vec![0.0; k];
    let mut ll = 0.0;
    for r in ranges {
        for j in r.clone() {
            let fj = &f[j * k..(j + 1) * k];
            let p: f64 = (0..k).map(|c| q[c] * fj[c]).sum::<f64>().clamp(1e-9, 1.0 - 1e-9);
            let (x, y) = (g[j] as f64, (2 - g[j]) as f64);
            ll += x * p.ln() + y * (1.0 - p).ln();
            let a = x / p;
            let b = y / (1.0 - p);
            for c in 0..k {
                s[c] += q[c] * (fj[c] * a + (1.0 - fj[c]) * b);
            }
        }
    }
    (s, ll)
}

/// The EM of `proportions` with its sites split among `threads`, and its own tolerances.
#[allow(clippy::too_many_arguments)]
fn proportions_with(f: &[f64], k: usize, present: &[bool], g: &[u8], ranges: &[Range<usize>], start: Option<&[f64]>, threads: usize, tol: f64, ll_tol: f64) -> Vec<f64> {
    let m: usize = ranges.iter().map(|r| r.len()).sum();
    let parts = if threads > 1 { split(ranges, threads) } else { Vec::new() };
    let np = present.iter().filter(|&&p| p).count().max(1) as f64;
    let mut q: Vec<f64> = (0..k)
        .map(|c| match (present[c], start) {
            (false, _) => 0.0,
            // Never exactly 0: the EM could not move it.
            (true, Some(s)) => s[c].max(Q_FLOOR),
            (true, None) => 1.0 / np,
        })
        .collect();
    let t: f64 = q.iter().sum();
    q.iter_mut().for_each(|x| *x /= t);
    if m == 0 {
        return q;
    }
    // One EM step from `q`: the new proportions and the log-likelihood of `q`.
    let step = |q: &[f64]| -> (Vec<f64>, f64) {
        let (s, ll) = if parts.len() > 1 {
            std::thread::scope(|sc| {
                let hs: Vec<_> = parts.iter().map(|p| sc.spawn(move || step_sums(f, k, g, p, q))).collect();
                let mut s = vec![0.0; k];
                let mut ll = 0.0;
                for h in hs {
                    let (ps, pl) = h.join().expect("admixture thread");
                    s.iter_mut().zip(&ps).for_each(|(a, b)| *a += b);
                    ll += pl;
                }
                (s, ll)
            })
        } else {
            step_sums(f, k, g, ranges, q)
        };
        (s.iter().map(|x| x / (2.0 * m as f64)).collect(), ll)
    };
    // Accelerated as `reference` (SQUAREM); absent components stay at exactly 0.
    let mut last_ll = f64::NEG_INFINITY;
    for _ in 0..MAX_ITER / 3 {
        let (q1, _) = step(&q);
        let (q2, ll1) = step(&q1);
        let rr: f64 = (0..k).map(|c| (q1[c] - q[c]).powi(2)).sum();
        let vv: f64 = (0..k).map(|c| (q2[c] - 2.0 * q1[c] + q[c]).powi(2)).sum();
        let alpha = if vv > 0.0 { -(rr / vv).sqrt() } else { -1.0 };
        let alpha = alpha.min(-1.0);
        let mut qx: Vec<f64> = (0..k)
            .map(|c| {
                if present[c] {
                    (q[c] - 2.0 * alpha * (q1[c] - q[c]) + alpha * alpha * (q2[c] - 2.0 * q1[c] + q[c])).max(Q_FLOOR)
                } else {
                    0.0
                }
            })
            .collect();
        let t: f64 = qx.iter().sum();
        qx.iter_mut().for_each(|x| *x /= t);
        let (q3, llx) = step(&qx);
        let next = if llx >= ll1 { q3 } else { q2 };
        // Shares that stay below what is reported as zero do not hold up the end.
        let change = (0..k).filter(|&c| next[c].max(q[c]) >= Q_ZERO).map(|c| (next[c] - q[c]).abs()).fold(0.0, f64::max);
        q = next;
        // Also done when the likelihood no longer moves: a share heading for zero creeps
        // there very slowly, and its last thousandths change nothing.
        let ll = ll1.max(llx);
        if change < tol || (ll - last_ll).abs() < ll_tol {
            break;
        }
        last_ll = ll;
    }
    // Shares too small to tell from zero are zero.
    q.iter_mut().for_each(|x| {
        if *x < Q_ZERO {
            *x = 0.0
        }
    });
    let t: f64 = q.iter().sum();
    q.iter_mut().for_each(|x| *x /= t);
    q
}

/// Proportions with their standard error (weighted block jackknife, one block per chromosome).
pub struct Estimate {
    pub q: Vec<f64>,
    pub se: Vec<f64>,
}

pub fn estimate(f: &[f64], k: usize, present: &[bool], g: &[u8], blocks: &[Range<usize>], threads: usize) -> Estimate {
    estimate_jackknife(f, k, present, g, blocks, threads, false).0
}

/// The estimates without each chromosome, to give the standard error of a sum of shares
/// (a country made of several components) as `estimate` gives that of each one.
pub struct Jackknife {
    /// Shares with all the chromosomes.
    pub q: Vec<f64>,
    /// Shares without each block.
    pub without: Vec<Vec<f64>>,
    /// Sites of each block.
    pub sizes: Vec<usize>,
}

impl Jackknife {
    /// Standard error of the sum of the shares of `members` (weighted delete-one-block
    /// jackknife, as `estimate`).
    pub fn se(&self, members: &[usize]) -> f64 {
        let nb = self.sizes.len();
        let n: f64 = self.sizes.iter().map(|&s| s as f64).sum();
        if nb < 2 || n == 0.0 {
            return 0.0;
        }
        let sum = |q: &[f64]| members.iter().map(|&c| q[c]).sum::<f64>();
        let theta = sum(&self.q);
        let w: Vec<f64> = self.without.iter().map(|q| sum(q)).collect();
        let tj: f64 = nb as f64 * theta - (0..nb).map(|b| (1.0 - self.sizes[b] as f64 / n) * w[b]).sum::<f64>();
        let var: f64 = (0..nb)
            .map(|b| {
                let h = n / self.sizes[b] as f64;
                let pseudo = h * theta - (h - 1.0) * w[b];
                (pseudo - tj).powi(2) / (h - 1.0)
            })
            .sum::<f64>()
            / nb as f64;
        var.max(0.0).sqrt()
    }
}

/// Share below which a first rough fit leaves a component out (`estimate_jackknife` with
/// `prune`).
const SCREEN: f64 = 1e-3;

/// As `estimate`, also giving the jackknife estimates. With `prune` (a hundred components, such as countries, of which a
/// person has a few): a first rough fit on all of them, with the sites split among threads,
/// keeps those of 0.1 % or more; the exact fit and the jackknife only use those (the others
/// are 0), with tighter tolerances (a jackknife magnifies small differences between fits).
#[allow(clippy::too_many_arguments)]
pub fn estimate_jackknife(f: &[f64], k: usize, present: &[bool], g: &[u8], blocks: &[Range<usize>], threads: usize, prune: bool) -> (Estimate, Jackknife) {
    if prune {
        let m = if k == 0 { 0 } else { f.len() / k };
        let rough = proportions_with(f, k, present, g, blocks, None, threads, 1e-4, 1e-2);
        let mut active: Vec<usize> = (0..k).filter(|&c| present[c] && rough[c] >= SCREEN).collect();
        if active.is_empty() {
            active = (0..k).filter(|&c| present[c]).collect();
        }
        let ka = active.len();
        let fa: Vec<f64> = (0..m).flat_map(|j| active.iter().map(move |&c| f[j * k + c])).collect();
        let (e, j) = fit_jackknife(&fa, ka, &vec![true; ka], g, blocks, threads, threads, TOL, LL_TOL / 10.0);
        let expand = |x: &[f64]| {
            let mut out = vec![0.0; k];
            for (i, &c) in active.iter().enumerate() {
                out[c] = x[i];
            }
            out
        };
        let jack = Jackknife { q: expand(&j.q), without: j.without.iter().map(|w| expand(w)).collect(), sizes: j.sizes };
        return (Estimate { q: expand(&e.q), se: expand(&e.se) }, jack);
    }
    fit_jackknife(f, k, present, g, blocks, threads, 1, TOL, LL_TOL)
}

/// The fit with all the chromosomes and without each one.
#[allow(clippy::too_many_arguments)]
fn fit_jackknife(f: &[f64], k: usize, present: &[bool], g: &[u8], blocks: &[Range<usize>], threads: usize, fit_threads: usize, tol: f64, ll_tol: f64) -> (Estimate, Jackknife) {
    let q = proportions_with(f, k, present, g, blocks, None, fit_threads, tol, ll_tol);
    let n: f64 = blocks.iter().map(|b| b.len() as f64).sum();
    let nb = blocks.len();
    let sizes: Vec<usize> = blocks.iter().map(|b| b.len()).collect();
    let mut se = vec![0.0; k];
    if nb < 2 || n == 0.0 {
        let jack = Jackknife { q: q.clone(), without: Vec::new(), sizes: Vec::new() };
        return (Estimate { q, se }, jack);
    }
    let present_jack = present;
    // Each estimate without one chromosome, in parallel, starting from the whole one.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut without = vec![vec![0.0; k]; nb];
    let found: Vec<(usize, Vec<f64>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads.clamp(1, nb))
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let b = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if b >= nb {
                            break;
                        }
                        let rest: Vec<Range<usize>> = blocks.iter().enumerate().filter(|(i, _)| *i != b).map(|(_, r)| r.clone()).collect();
                        out.push((b, proportions_with(f, k, present_jack, g, &rest, Some(&q), 1, tol, ll_tol)));
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("jackknife thread")).collect()
    });
    for (b, x) in found {
        without[b] = x;
    }
    let jack = Jackknife { q: q.clone(), without, sizes };
    for (c, s) in se.iter_mut().enumerate() {
        *s = jack.se(&[c]);
    }
    (Estimate { q, se }, jack)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic pseudo-random numbers in [0, 1).
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn recovers_a_known_mixture_with_its_interval() {
        let (k, m) = (3, 6000);
        let mut r = Lcg(7);
        let f: Vec<f64> = (0..m * k).map(|_| clip(0.05 + 0.9 * r.next())).collect();
        let truth = [0.6, 0.3, 0.1];
        let g: Vec<u8> = (0..m)
            .map(|j| {
                let p: f64 = (0..k).map(|c| truth[c] * f[j * k + c]).sum();
                (r.next() < p) as u8 + (r.next() < p) as u8
            })
            .collect();
        let chrom: Vec<u8> = (0..m).map(|j| (j * 22 / m) as u8 + 1).collect();
        let e = estimate(&f, k, &[true; 3], &g, &blocks(&chrom), 4);
        for c in 0..k {
            assert!((e.q[c] - truth[c]).abs() < 0.04, "{c}: {} vs {}", e.q[c], truth[c]);
            assert!(e.se[c] > 0.0 && e.se[c] < 0.05, "se {}", e.se[c]);
        }
        assert!((e.q.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn standard_error_of_a_sum_of_components() {
        let (k, m) = (4, 6000);
        let mut r = Lcg(5);
        let f: Vec<f64> = (0..m * k).map(|_| clip(0.05 + 0.9 * r.next())).collect();
        let truth = [0.4, 0.3, 0.2, 0.1];
        let g: Vec<u8> = (0..m)
            .map(|j| {
                let p: f64 = (0..k).map(|c| truth[c] * f[j * k + c]).sum();
                (r.next() < p) as u8 + (r.next() < p) as u8
            })
            .collect();
        let chrom: Vec<u8> = (0..m).map(|j| (j * 22 / m) as u8 + 1).collect();
        let (e, jack) = estimate_jackknife(&f, k, &[true; 4], &g, &blocks(&chrom), 4, true);
        let plain = estimate(&f, k, &[true; 4], &g, &blocks(&chrom), 4);
        for c in 0..k {
            // The pruned fit stops a little later (tighter tolerance).
            assert!((e.q[c] - plain.q[c]).abs() < 1e-3 && (e.se[c] - plain.se[c]).abs() < 1e-3, "as estimate");
            assert!((jack.se(&[c]) - e.se[c]).abs() < 1e-12);
        }
        // All of them add up to 1 in every estimate: no uncertainty.
        assert!(jack.se(&[0, 1, 2, 3]) < 1e-9);
        let pair = jack.se(&[0, 1]);
        assert!(pair > 0.0 && pair < e.se[0] + e.se[1] + 1e-12);
    }

    #[test]
    fn absent_components_stay_at_zero() {
        let f = vec![0.2, 0.8, 0.5, 0.3, 0.6, 0.5];
        let q = proportions(&f, 3, &[true, true, false], &[0, 2], &[0..2]);
        assert_eq!(q[2], 0.0);
    }

    #[test]
    fn deduces_a_component_from_mixed_people() {
        // Two fixed components and a free one; each mixed person part free (10-90 %), the
        // rest from the first one (as the Latin Americans of 1000 Genomes, who differ).
        let (k, m, n) = (3, 3000, 60);
        let mut r = Lcg(11);
        let truth: Vec<f64> = (0..m * k).map(|_| clip(0.05 + 0.9 * r.next())).collect();
        let w: Vec<f64> = (0..n).map(|i| 0.1 + 0.9 * i as f64 / (n - 1) as f64).collect();
        let mut g = vec![0u8; m * n];
        for j in 0..m {
            for i in 0..n {
                let p = (1.0 - w[i]) * truth[j * k] + w[i] * truth[j * k + 2];
                g[j * n + i] = (r.next() < p) as u8 + (r.next() < p) as u8;
            }
        }
        let mut start = truth.clone();
        for j in 0..m {
            start[j * k + 2] = 0.5;
        }
        let rf = reference(start, k, 2, &g, n, 4);
        // The scale of a component without unmixed people is pinned only by the most
        // unmixed of them, so ask for the order of the people and the shape of the
        // frequencies: correlations, as the check against RFMix in `dna_polygenic::admix`.
        let corr = |a: &[f64], b: &[f64]| {
            let (ma, mb) = (a.iter().sum::<f64>() / a.len() as f64, b.iter().sum::<f64>() / b.len() as f64);
            let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
            for (x, y) in a.iter().zip(b) {
                sab += (x - ma) * (y - mb);
                saa += (x - ma) * (x - ma);
                sbb += (y - mb) * (y - mb);
            }
            sab / (saa * sbb).sqrt()
        };
        let q_free: Vec<f64> = (0..n).map(|i| rf.mixed_q[i * k + 2]).collect();
        assert!(corr(&q_free, &w) > 0.98, "{}", corr(&q_free, &w));
        let mean_free = q_free.iter().sum::<f64>() / n as f64;
        assert!((mean_free - 0.55).abs() < 0.12, "{mean_free}");
        let fa: Vec<f64> = (0..m).map(|j| rf.f[j * k + 2]).collect();
        let ft: Vec<f64> = (0..m).map(|j| truth[j * k + 2]).collect();
        assert!(corr(&fa, &ft) > 0.9, "{}", corr(&fa, &ft));
    }
}
