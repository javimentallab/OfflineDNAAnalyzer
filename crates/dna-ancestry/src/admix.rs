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
//! - Ancestry (`estimate_jackknife`) finds them instead by Newton's method on the components in
//!   use (`proportions_exact`): the same maximum, which the EM approaches very slowly when
//!   shares head for zero or two components can stand in for each other (with 15-25
//!   components and 100,000 positions it ran out of its 2,000 steps, a minute or more per
//!   reference); Newton's method reaches it in a few dozen steps. Polygenic risk (`estimate`,
//!   five well separated components) keeps the EM.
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
pub fn reference(f: Vec<f64>, k: usize, free: usize, g: &[u8], n: usize, threads: usize) -> Reference {
    reference_cancel(f, k, free, g, n, threads, &crate::Cancel::default())
}

/// As `reference`, stopping early (frequencies that mean nothing) if `cancel` is set.
pub(crate) fn reference_cancel(mut f: Vec<f64>, k: usize, free: usize, g: &[u8], n: usize, threads: usize, cancel: &crate::Cancel) -> Reference {
    let m = if k == 0 { 0 } else { f.len() / k };
    if m == 0 || n == 0 {
        return Reference { f, mixed_q: vec![], iterations: 0 };
    }
    let threads = threads.clamp(1, 16);
    let take: Vec<usize> = if m > SUBSET { (0..SUBSET).map(|i| i * m / SUBSET).collect() } else { (0..m).collect() };
    let f_sub: Vec<f64> = take.iter().flat_map(|&j| f[j * k..(j + 1) * k].iter().copied()).collect();
    let g_sub: Vec<u8> = take.iter().flat_map(|&j| g[j * n..(j + 1) * n].iter().copied()).collect();
    let (q, iterations) = fit_people(&f_sub, k, free, &g_sub, n, threads, cancel);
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
fn fit_people(f: &[f64], k: usize, free: usize, g: &[u8], n: usize, threads: usize, cancel: &crate::Cancel) -> (Vec<f64>, usize) {
    let m = f.len() / k;
    // Start: the free column as given, and equal proportions.
    let mut s = State { q: vec![1.0 / k as f64; n * k], fa: (0..m).map(|j| f[j * k + free]).collect() };
    let mut steps = 0;
    let mut last_ll = f64::NEG_INFINITY;
    for _ in 0..MAX_CYCLES {
        if cancel.is_set() {
            break;
        }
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
    proportions_cancel(f, k, present, g, ranges, start, threads, tol, ll_tol, &crate::Cancel::default())
}

/// As `proportions_with`, stopping early (shares that mean nothing) if `cancel` is set.
#[allow(clippy::too_many_arguments)]
fn proportions_cancel(f: &[f64], k: usize, present: &[bool], g: &[u8], ranges: &[Range<usize>], start: Option<&[f64]>, threads: usize, tol: f64, ll_tol: f64, cancel: &crate::Cancel) -> Vec<f64> {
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
        if cancel.is_set() {
            break;
        }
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

/// A Newton step that would raise the log-likelihood by less than this ends the fit
/// (`proportions_exact`); a component left out comes back only if it would raise it more.
const NEWTON_GAIN: f64 = 1e-8;
const NEWTON_ITER: usize = 200;

/// Run `job` on each part of the sites (on its own thread when there are several).
fn over_parts<T: Send>(parts: &[Vec<Range<usize>>], job: impl Fn(&[Range<usize>]) -> T + Sync) -> Vec<T> {
    if parts.len() <= 1 {
        return parts.iter().map(|p| job(p)).collect();
    }
    std::thread::scope(|sc| {
        let job = &job;
        let hs: Vec<_> = parts.iter().map(|p| sc.spawn(move || job(p))).collect();
        hs.into_iter().map(|h| h.join().expect("admixture thread")).collect()
    })
}

/// Log-likelihood of the shares `q` on some ranges of sites (as `step_sums`).
fn log_likelihood(f: &[f64], k: usize, g: &[u8], ranges: &[Range<usize>], q: &[f64]) -> f64 {
    let mut ll = 0.0;
    for r in ranges {
        for j in r.clone() {
            let fj = &f[j * k..(j + 1) * k];
            let p: f64 = (0..k).map(|c| q[c] * fj[c]).sum::<f64>().clamp(1e-9, 1.0 - 1e-9);
            let (x, y) = (g[j] as f64, (2 - g[j]) as f64);
            ll += x * p.ln() + y * (1.0 - p).ln();
        }
    }
    ll
}

/// What one Newton step needs at the shares `q`, over some ranges of sites.
struct Sums {
    ll: f64,
    /// Derivative of the log-likelihood by each share.
    grad: Vec<f64>,
    /// Minus the second derivative by each share.
    diag: Vec<f64>,
    /// Minus the second derivatives among the components in use, lower triangle, row-major.
    hess: Vec<f64>,
}

fn newton_sums(f: &[f64], k: usize, g: &[u8], ranges: &[Range<usize>], q: &[f64], free: &[usize]) -> Sums {
    let nf = free.len();
    let mut s = Sums { ll: 0.0, grad: vec![0.0; k], diag: vec![0.0; k], hess: vec![0.0; nf * nf] };
    let mut ff = vec![0.0; nf];
    for r in ranges {
        for j in r.clone() {
            let fj = &f[j * k..(j + 1) * k];
            let p: f64 = (0..k).map(|c| q[c] * fj[c]).sum::<f64>().clamp(1e-9, 1.0 - 1e-9);
            let (x, y) = (g[j] as f64, (2 - g[j]) as f64);
            s.ll += x * p.ln() + y * (1.0 - p).ln();
            let a = x / p - y / (1.0 - p);
            let b = x / (p * p) + y / ((1.0 - p) * (1.0 - p));
            for c in 0..k {
                s.grad[c] += a * fj[c];
                s.diag[c] += b * fj[c] * fj[c];
            }
            for (i, &c) in free.iter().enumerate() {
                ff[i] = fj[c];
            }
            for i in 0..nf {
                let bi = b * ff[i];
                for (h, &fl) in s.hess[i * nf..i * nf + i + 1].iter_mut().zip(&ff) {
                    *h += bi * fl;
                }
            }
        }
    }
    s
}

/// Cholesky factor (lower triangle, in place) of a symmetric positive definite matrix given by
/// its lower triangle; false if it is not positive definite.
fn cholesky(a: &mut [f64], n: usize) -> bool {
    for i in 0..n {
        for j in 0..=i {
            let mut s = a[i * n + j];
            for l in 0..j {
                s -= a[i * n + l] * a[j * n + l];
            }
            if i == j {
                if s <= 0.0 || !s.is_finite() {
                    return false;
                }
                a[i * n + i] = s.sqrt();
            } else {
                a[i * n + j] = s / a[j * n + j];
            }
        }
    }
    true
}

/// Solve L Lᵀ x = b in place.
fn cholesky_solve(l: &[f64], n: usize, b: &mut [f64]) {
    for i in 0..n {
        let mut s = b[i];
        for j in 0..i {
            s -= l[i * n + j] * b[j];
        }
        b[i] = s / l[i * n + i];
    }
    for i in (0..n).rev() {
        let mut s = b[i];
        for j in i + 1..n {
            s -= l[j * n + i] * b[j];
        }
        b[i] = s / l[i * n + i];
    }
}

/// The proportions of `proportions` by Newton's method on the components in use (an active
/// set) instead of the EM. The log-likelihood is concave in the shares, so both head for the
/// same maximum, but where the EM creeps (shares heading for zero, neighbouring populations
/// that can stand in for each other) it takes thousands of steps, and Newton's method a few
/// dozen. Each step solves the quadratic model of the log-likelihood with the shares in use
/// adding up to 1, and is shortened if it would take a share below zero (that component
/// leaves) or if it does not raise the likelihood enough. At the maximum on the components in
/// use, one left out comes back if the gradient says it would raise the likelihood. Shares
/// below `Q_ZERO` are zero, as in the EM.
#[allow(clippy::too_many_arguments)]
fn proportions_exact(f: &[f64], k: usize, present: &[bool], g: &[u8], ranges: &[Range<usize>], start: Option<&[f64]>, threads: usize, cancel: &crate::Cancel) -> Vec<f64> {
    let m: usize = ranges.iter().map(|r| r.len()).sum();
    let np = present.iter().filter(|&&p| p).count().max(1) as f64;
    let mut q: Vec<f64> = (0..k)
        .map(|c| match (present[c], start) {
            (false, _) => 0.0,
            (true, Some(s)) => s[c].max(0.0),
            (true, None) => 1.0 / np,
        })
        .collect();
    if q.iter().sum::<f64>() <= 0.0 {
        q = (0..k).map(|c| if present[c] { 1.0 / np } else { 0.0 }).collect();
    }
    let t: f64 = q.iter().sum();
    q.iter_mut().for_each(|x| *x /= t);
    if m == 0 {
        return q;
    }
    let parts = if threads > 1 { split(ranges, threads) } else { vec![ranges.to_vec()] };
    let mut free: Vec<usize> = (0..k).filter(|&c| present[c] && q[c] > 0.0).collect();
    // Components just brought back that the next step pushed out again: not tried again until
    // a step moves the shares.
    let mut refused = vec![false; k];
    for _ in 0..NEWTON_ITER {
        if cancel.is_set() {
            break;
        }
        let nf = free.len();
        if nf == 0 {
            break;
        }
        let parts_sums = over_parts(&parts, |p| newton_sums(f, k, g, p, &q, &free));
        let mut s = Sums { ll: 0.0, grad: vec![0.0; k], diag: vec![0.0; k], hess: vec![0.0; nf * nf] };
        for p in parts_sums {
            s.ll += p.ll;
            s.grad.iter_mut().zip(&p.grad).for_each(|(a, b)| *a += b);
            s.diag.iter_mut().zip(&p.diag).for_each(|(a, b)| *a += b);
            s.hess.iter_mut().zip(&p.hess).for_each(|(a, b)| *a += b);
        }
        // Newton step on the components in use, their shares still adding up to 1: with A minus
        // the second derivatives, A d = grad - mu, sum(d) = 0. A tiny ridge where two
        // components cannot be told apart.
        let max_diag = (0..nf).map(|i| s.hess[i * nf + i]).fold(0.0, f64::max).max(1e-300);
        let mut ridge = 1e-12 * max_diag;
        let l = loop {
            let mut a = s.hess.clone();
            for i in 0..nf {
                a[i * nf + i] += ridge;
            }
            if cholesky(&mut a, nf) {
                break Some(a);
            }
            ridge *= 100.0;
            if ridge > max_diag {
                break None;
            }
        };
        let Some(l) = l else { break };
        let gf: Vec<f64> = free.iter().map(|&c| s.grad[c]).collect();
        let mut u = gf.clone();
        cholesky_solve(&l, nf, &mut u);
        let mut v = vec![1.0; nf];
        cholesky_solve(&l, nf, &mut v);
        let mu = u.iter().sum::<f64>() / v.iter().sum::<f64>();
        let d: Vec<f64> = (0..nf).map(|i| u[i] - mu * v[i]).collect();
        // Rise the quadratic model expects from the whole step (half of dᵀ A d).
        let gain = 0.5 * (0..nf).map(|i| d[i] * (gf[i] - mu)).sum::<f64>();
        if !(gain >= NEWTON_GAIN) {
            // The maximum with these components: does one left out raise the likelihood?
            let back = (0..k)
                .filter(|&c| present[c] && !refused[c] && !free.contains(&c) && s.grad[c] > mu && s.diag[c] > 0.0)
                .map(|c| (c, (s.grad[c] - mu).powi(2) / (2.0 * s.diag[c])))
                .filter(|x| x.1 > NEWTON_GAIN)
                .max_by(|a, b| a.1.total_cmp(&b.1));
            match back {
                Some((c, _)) => {
                    free.push(c);
                    free.sort_unstable();
                    continue;
                }
                None => break,
            }
        }
        // Longest step keeping every share at 0 or more.
        let mut longest = 1.0;
        let mut blocking = None;
        for (i, &c) in free.iter().enumerate() {
            if d[i] < 0.0 {
                let a = q[c] / -d[i];
                if a < longest {
                    longest = a;
                    blocking = Some(i);
                }
            }
        }
        if longest <= 0.0 {
            // A component just brought back that the step would take below zero.
            let i = blocking.expect("a blocking component");
            refused[free[i]] = true;
            free.remove(i);
            continue;
        }
        // Shortened until the likelihood rises enough (Armijo; the slope is dᵀ A d).
        let slope = 2.0 * gain;
        let mut alpha = longest;
        let mut next = None;
        for _ in 0..40 {
            let mut trial = q.clone();
            for (i, &c) in free.iter().enumerate() {
                trial[c] = (q[c] + alpha * d[i]).max(0.0);
            }
            let ll: f64 = over_parts(&parts, |p| log_likelihood(f, k, g, p, &trial)).into_iter().sum();
            if ll >= s.ll + 1e-4 * alpha * slope {
                next = Some(trial);
                break;
            }
            alpha *= 0.5;
        }
        let Some(mut next) = next else { break };
        if alpha == longest
            && let Some(i) = blocking
        {
            next[free[i]] = 0.0;
        }
        let t: f64 = next.iter().sum();
        next.iter_mut().for_each(|x| *x /= t);
        q = next;
        free.retain(|&c| q[c] > 0.0);
        refused.iter_mut().for_each(|r| *r = false);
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

/// By the EM (the shares of Polygenic risk, `dna_polygenic::admix`).
pub fn estimate(f: &[f64], k: usize, present: &[bool], g: &[u8], blocks: &[Range<usize>], threads: usize) -> Estimate {
    let fit = |ranges: &[Range<usize>], start: Option<&[f64]>, _threads: usize| proportions_with(f, k, present, g, ranges, start, 1, TOL, LL_TOL);
    fit_jackknife(k, blocks, threads, 1, &fit, &crate::Cancel::default()).0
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
const SCREEN: f64 = 2e-3;

/// As `estimate`, also giving the jackknife estimates, with the fits by Newton's method
/// (`proportions_exact`). With `prune` (a hundred components, such as countries, of which a
/// person has a few): a first rough fit on all of them by the EM, with the sites split among
/// threads, keeps those of 0.2 % or more; the exact fit and the jackknife only use those (the
/// others are 0). With `cancel` set it stops early, with shares that mean nothing (the caller
/// gives up).
#[allow(clippy::too_many_arguments)]
pub fn estimate_jackknife(f: &[f64], k: usize, present: &[bool], g: &[u8], blocks: &[Range<usize>], threads: usize, prune: bool, cancel: &crate::Cancel) -> (Estimate, Jackknife) {
    if prune {
        let m = if k == 0 { 0 } else { f.len() / k };
        let rough = proportions_cancel(f, k, present, g, blocks, None, threads, 1e-5, 1e-3, cancel);
        let mut active: Vec<usize> = (0..k).filter(|&c| present[c] && rough[c] >= SCREEN).collect();
        if active.is_empty() {
            active = (0..k).filter(|&c| present[c]).collect();
        }
        let ka = active.len();
        let fa: Vec<f64> = (0..m).flat_map(|j| active.iter().map(move |&c| f[j * k + c])).collect();
        let pa = vec![true; ka];
        let fit = |ranges: &[Range<usize>], start: Option<&[f64]>, t: usize| proportions_exact(&fa, ka, &pa, g, ranges, start, t, cancel);
        let (e, j) = fit_jackknife(ka, blocks, threads, threads, &fit, cancel);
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
    let fit = |ranges: &[Range<usize>], start: Option<&[f64]>, t: usize| proportions_exact(f, k, present, g, ranges, start, t, cancel);
    fit_jackknife(k, blocks, threads, threads, &fit, cancel)
}

/// A fit of the shares on some ranges of sites, from a start or not, on so many threads.
type Fit<'a> = dyn Fn(&[Range<usize>], Option<&[f64]>, usize) -> Vec<f64> + Sync + 'a;

/// The fit with all the chromosomes (on `fit_threads`) and without each one (one per thread,
/// starting from the whole one).
fn fit_jackknife(k: usize, blocks: &[Range<usize>], threads: usize, fit_threads: usize, fit: &Fit, cancel: &crate::Cancel) -> (Estimate, Jackknife) {
    let q = fit(blocks, None, fit_threads);
    let n: f64 = blocks.iter().map(|b| b.len() as f64).sum();
    let nb = blocks.len();
    let sizes: Vec<usize> = blocks.iter().map(|b| b.len()).collect();
    let mut se = vec![0.0; k];
    if nb < 2 || n == 0.0 {
        let jack = Jackknife { q: q.clone(), without: Vec::new(), sizes: Vec::new() };
        return (Estimate { q, se }, jack);
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut without = vec![q.clone(); nb];
    let found: Vec<(usize, Vec<f64>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads.clamp(1, nb))
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let b = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if b >= nb || cancel.is_set() {
                            break;
                        }
                        let rest: Vec<Range<usize>> = blocks.iter().enumerate().filter(|(i, _)| *i != b).map(|(_, r)| r.clone()).collect();
                        out.push((b, fit(&rest, Some(&q), 1)));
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
        let (e, jack) = estimate_jackknife(&f, k, &[true; 4], &g, &blocks(&chrom), 4, true, &crate::Cancel::default());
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
    fn newton_reaches_the_maximum_of_the_em() {
        // Eight components, two of them near copies of others and three absent from the
        // person: where the EM creeps.
        let (k, m) = (8, 20_000);
        let mut r = Lcg(13);
        let mut f: Vec<f64> = (0..m * k).map(|_| clip(0.05 + 0.9 * r.next())).collect();
        for j in 0..m {
            f[j * k + 6] = clip(f[j * k] + 0.05 * (r.next() - 0.5));
            f[j * k + 7] = clip(f[j * k + 1] + 0.05 * (r.next() - 0.5));
        }
        let truth = [0.45, 0.25, 0.2, 0.1, 0.0, 0.0, 0.0, 0.0];
        let g: Vec<u8> = (0..m)
            .map(|j| {
                let p: f64 = (0..k).map(|c| truth[c] * f[j * k + c]).sum();
                (r.next() < p) as u8 + (r.next() < p) as u8
            })
            .collect();
        let chrom: Vec<u8> = (0..m).map(|j| (j * 22 / m) as u8 + 1).collect();
        let bl = blocks(&chrom);
        let mut present = [true; 8];
        present[5] = false;
        let em = proportions_with(&f, k, &present, &g, &bl, None, 1, 1e-12, 1e-12);
        let cancel = crate::Cancel::default();
        let exact = proportions_exact(&f, k, &present, &g, &bl, None, 4, &cancel);
        let ll = |q: &[f64]| log_likelihood(&f, k, &g, &bl, q);
        assert!(ll(&exact) >= ll(&em) - 1e-6, "{} < {}", ll(&exact), ll(&em));
        // Between near copies the likelihood hardly changes and the EM, even with this
        // tolerance, stops before the maximum: their sums agree, and the rest.
        for (a, b) in [(0, 6), (1, 7)] {
            assert!((exact[a] + exact[b] - em[a] - em[b]).abs() < 5e-3, "{a}+{b}: {} vs {}", exact[a] + exact[b], em[a] + em[b]);
        }
        for c in 2..6 {
            assert!((exact[c] - em[c]).abs() < 5e-3, "{c}: {} vs {}", exact[c], em[c]);
        }
        assert!((exact[0] + exact[6] - 0.45).abs() < 0.03 && (exact[2] - 0.2).abs() < 0.03, "{exact:?}");
        assert_eq!(exact[5], 0.0);
        assert!((exact.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        // From a start with a needed component at zero, it comes back.
        let start = [0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let again = proportions_exact(&f, k, &present, &g, &bl, Some(&start), 1, &cancel);
        for c in 0..k {
            assert!((again[c] - exact[c]).abs() < 1e-6, "{c}: {} vs {}", again[c], exact[c]);
        }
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
