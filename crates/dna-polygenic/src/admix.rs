//! Ancestry proportions: how much of the file resembles each of the five continental groups
//! of 1000 Genomes, as a mixture (supervised admixture, the model of ADMIXTURE with the
//! reference frequencies fixed; Alexander, Novembre & Lange, Genome Res 2009).
//!
//! The five components and the reference people behind each one:
//! - Europe, East Asia and South Asia: every person of those 1000 Genomes groups.
//! - Africa: the five populations sampled in Africa (YRI, LWK, GWD, MSL, ESN). The African
//!   Americans (ASW) and Afro-Caribbeans (ACB) are left out: a fifth of their genome, on
//!   average, is European (Martin et al., AJHG 2017), and as a reference they would make an
//!   African American look more African than they are.
//! - America: Native American ancestry. 1000 Genomes has no unmixed Native American group:
//!   its four Latin American populations (MXL, PUR, CLM, PEL) are mixtures of Native American,
//!   European and African ancestry. The Native American frequencies are deduced from them
//!   (semi-supervised admixture: the other four components fixed, the fifth one and the
//!   proportions of each of those 347 people estimated together by EM).
//!
//! Only positions read in the file (never deduced ones) count, at most one every
//! `SPACING` bases so that neighbours inherited together (linkage) are not counted twice,
//! with a common allele (`MIN_MAF`) and not A/T or C/G (the strand could be misread).
//! The uncertainty comes from a jackknife by chromosome: the proportions are worked out 22
//! more times, each time without one chromosome (weighted delete-one-block jackknife, Busing
//! et al. 1999). This accounts for linkage, which a likelihood summed site by site does not
//! (the old comparison of summed log-likelihoods made a 50/50 file look certain of one side).
//!
//! "Mixed" when no component reaches 90 %. Checked with every 1000 Genomes person analysed
//! at the positions of a 23andMe chip (example `validate_ancestry`): leave-one-out, only 4 of
//! the 1511 people of Europe, Africa and East Asia fall below 90 % (none below 85 %), while
//! 62 % of the African Americans and Afro-Caribbeans and 89 % of the Latin Americans do (39 %
//! and 84 % with 85 %). South Asians from Pakistan (PJL) and Bangladesh (BEB) often come out
//! mixed too: they carry real West Eurasian and East Asian ancestry respectively, more than
//! the South Asian average.
//!
//! Against the published proportions of the mixed populations (local ancestry with RFMix by
//! the 1000 Genomes admixture working group; Martin et al., AJHG 2017), person by person:
//! correlation 0.97-1.00 for the European shares of ASW, CLM, MXL, PEL and PUR, 0.88-1.00 for
//! the African ones and 0.94-1.00 for the Native American ones (ACB, with little variation:
//! 0.99 African, 0.84 European); mean differences of 1-5 points, except in the
//! most Native American population, PEL, where the European share comes out 7 points lower
//! (13 % against 21 %) and the Native American one 5 higher: the component is deduced from
//! mixed people, with no unmixed Native American reference.

use std::ops::Range;

/// Components, in report order (as `POPS`).
pub const K: usize = 5;
pub const EUR: usize = 0;
pub const AFR: usize = 1;
pub const AMR: usize = 2;
pub const EAS: usize = 3;
pub const SAS: usize = 4;

/// Minimum distance between two positions used.
pub const SPACING: u32 = 50_000;
/// Minimum frequency of the less common allele in the whole panel.
pub const MIN_MAF: f32 = 0.05;
/// Below this share for every component, the file is a mixture.
pub const MIXED_BELOW: f64 = 0.90;
/// Frequencies are kept off 0 and 1 (a single odd reading cannot weigh without limit).
const F_MIN: f64 = 1e-3;

/// 1000 Genomes populations that are not a reference for any component (mixed Africans).
pub const LEFT_OUT: [&str; 2] = ["ASW", "ACB"];

/// Reference group of a 1000 Genomes person: the component, or None for the people left out.
pub fn group(pop: &str, super_pop: &str) -> Option<usize> {
    if LEFT_OUT.contains(&pop) {
        return None;
    }
    match super_pop {
        "EUR" => Some(EUR),
        "AFR" => Some(AFR),
        "AMR" => Some(AMR),
        "EAS" => Some(EAS),
        "SAS" => Some(SAS),
        _ => None,
    }
}

/// The positions used, with what each group has there.
#[derive(Default, Clone)]
pub struct Sites {
    /// Chromosome of each site (sites are sorted by chromosome).
    pub chrom: Vec<u8>,
    /// Your copies of the alternative allele.
    pub you: Vec<u8>,
    /// Copies of the alternative allele in each reference group.
    pub alt: Vec<[u32; K]>,
    /// Copies of each Latin American reference person (row-major, `n_amr` per site).
    pub amr: Vec<u8>,
}

impl Sites {
    pub fn len(&self) -> usize {
        self.you.len()
    }

    pub fn is_empty(&self) -> bool {
        self.you.is_empty()
    }

    pub fn append(&mut self, mut o: Sites) {
        self.chrom.append(&mut o.chrom);
        self.you.append(&mut o.you);
        self.alt.append(&mut o.alt);
        self.amr.append(&mut o.amr);
    }

    /// Range of sites of every chromosome present.
    pub fn blocks(&self) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut start = 0;
        for i in 1..=self.chrom.len() {
            if i == self.chrom.len() || self.chrom[i] != self.chrom[start] {
                out.push(start..i);
                start = i;
            }
        }
        out
    }
}

/// Frequencies of the five components at every site, and the proportions of the Latin
/// American reference people.
pub struct Reference {
    pub f: Vec<[f64; K]>,
    pub amr_q: Vec<[f64; K]>,
    pub iterations: usize,
}

fn clip(x: f64) -> f64 {
    x.clamp(F_MIN, 1.0 - F_MIN)
}

/// Fixed frequencies of the four groups with unmixed reference people.
fn fixed(alt: &[u32; K], sizes: &[u32; K]) -> [f64; K] {
    let mut f = [0.0; K];
    for k in 0..K {
        // Half a copy added on each side: no frequency of exactly 0 or 1.
        f[k] = clip((alt[k] as f64 + 0.5) / (2.0 * sizes[k] as f64 + 1.0));
    }
    f
}

/// Unknowns of the semi-supervised fit: the proportions of the Latin American people and
/// the Native American frequency at every site.
#[derive(Clone)]
struct State {
    q: Vec<[f64; K]>,
    fa: Vec<f64>,
}

/// One EM step of the semi-supervised fit over a chunk of sites: sums for the people's new
/// proportions, the new Native American frequencies of the chunk and the log-likelihood of
/// the state it started from (with the half-copy prior on each frequency).
fn em_chunk(f: &[[f64; K]], fa: &[f64], g: &[u8], n: usize, q: &[[f64; K]], sums: &mut [[f64; K]], new_fa: &mut [f64]) -> f64 {
    let mut ll = 0.0;
    for (j, fj) in f.iter().enumerate() {
        let mut fj = *fj;
        fj[AMR] = fa[j];
        let row = &g[j * n..(j + 1) * n];
        let (mut ca, mut cr) = (0.0, 0.0);
        for (i, &gi) in row.iter().enumerate() {
            let qi = &q[i];
            let p: f64 = (0..K).map(|k| qi[k] * fj[k]).sum::<f64>().clamp(1e-9, 1.0 - 1e-9);
            let (x, y) = (gi as f64, (2 - gi) as f64);
            ll += x * p.ln() + y * (1.0 - p).ln();
            let a = x / p;
            let b = y / (1.0 - p);
            for k in 0..K {
                sums[i][k] += qi[k] * (fj[k] * a + (1.0 - fj[k]) * b);
            }
            ca += qi[AMR] * fj[AMR] * a;
            cr += qi[AMR] * (1.0 - fj[AMR]) * b;
        }
        ll += 0.5 * (fj[AMR].ln() + (1.0 - fj[AMR]).ln());
        new_fa[j] = clip((ca + 0.5) / (ca + cr + 1.0));
    }
    ll
}

/// One EM step on every site (in parallel); returns the new state and the log-likelihood of
/// the old one.
fn em_step(f: &[[f64; K]], g: &[u8], s: &State, threads: usize) -> (State, f64) {
    let (m, n) = (f.len(), s.q.len());
    let chunk = m.div_ceil(threads);
    let parts: Vec<(Vec<[f64; K]>, Vec<f64>, f64)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                sc.spawn(move || {
                    let r = (t * chunk).min(m)..((t + 1) * chunk).min(m);
                    let mut sums = vec![[0.0; K]; n];
                    let mut fa = vec![0.0; r.len()];
                    let ll = em_chunk(&f[r.clone()], &s.fa[r.clone()], &g[r.start * n..r.end * n], n, &s.q, &mut sums, &mut fa);
                    (sums, fa, ll)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().expect("admixture thread")).collect()
    });
    let mut sums = vec![[0.0; K]; n];
    let mut fa = Vec::with_capacity(m);
    let mut ll = 0.0;
    for (s, part, l) in parts {
        for (a, b) in sums.iter_mut().zip(&s) {
            for k in 0..K {
                a[k] += b[k];
            }
        }
        fa.extend(part);
        ll += l;
    }
    let q = sums.iter().map(|s| std::array::from_fn(|k| s[k] / (2.0 * m as f64))).collect();
    (State { q, fa }, ll)
}

/// Back inside the allowed values after an extrapolation: frequencies within limits,
/// proportions not negative and adding up to 1.
fn project(s: &mut State) {
    s.fa.iter_mut().for_each(|x| *x = clip(*x));
    for q in &mut s.q {
        q.iter_mut().for_each(|x| *x = x.max(Q_FLOOR));
        let t: f64 = q.iter().sum();
        q.iter_mut().for_each(|x| *x /= t);
    }
}

/// Frequencies of the five components: four from their reference people, the Native
/// American one estimated with the Latin American people (`n_amr` of them, copies in
/// `sites.amr`), in two stages:
/// 1. Their proportions and the Native American frequencies together, by EM on at most
///    `SUBSET` sites spread over the genome (enough for each person's proportions to within
///    about 1 %), accelerated with SQUAREM (Varadhan & Roland, Scand J Stat 2008): two EM
///    steps give a direction, the step is lengthened along it and a third EM step steadies
///    it; if that lowers the likelihood, the plain second step is kept.
/// 2. With those proportions fixed, the Native American frequency at every site, the one
///    that makes the Latin Americans' copies most likely (Newton's method; one unknown per
///    site, concave).
pub fn reference(sites: &Sites, sizes: &[u32; K], n_amr: usize, threads: usize) -> Reference {
    let m = sites.len();
    let mut f: Vec<[f64; K]> = sites.alt.iter().map(|a| fixed(a, sizes)).collect();
    if m == 0 || n_amr == 0 {
        return Reference { f, amr_q: vec![], iterations: 0 };
    }
    let threads = threads.clamp(1, 16);
    let take: Vec<usize> = if m > SUBSET { (0..SUBSET).map(|i| i * m / SUBSET).collect() } else { (0..m).collect() };
    let f_sub: Vec<[f64; K]> = take.iter().map(|&j| f[j]).collect();
    let g_sub: Vec<u8> = take.iter().flat_map(|&j| sites.amr[j * n_amr..(j + 1) * n_amr].iter().copied()).collect();
    let (q, iterations) = fit_people(&f_sub, &g_sub, n_amr, threads);
    let fa = native_frequencies(&f, &sites.amr, &q, threads);
    for (x, a) in f.iter_mut().zip(fa) {
        x[AMR] = a;
    }
    Reference { f, amr_q: q, iterations }
}

/// Native American frequency at every site with the people's proportions `q` fixed.
fn native_frequencies(f: &[[f64; K]], g: &[u8], q: &[[f64; K]], threads: usize) -> Vec<f64> {
    let (m, n) = (f.len(), q.len());
    let chunk = m.div_ceil(threads);
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                sc.spawn(move || {
                    let r = (t * chunk).min(m)..((t + 1) * chunk).min(m);
                    r.map(|j| {
                        let row = &g[j * n..(j + 1) * n];
                        // Copies expected from the fixed components, and the weight of the free one.
                        let c: Vec<f64> = q.iter().map(|qi| (0..K).filter(|&k| k != AMR).map(|k| qi[k] * f[j][k]).sum()).collect();
                        let mut x = f[j][AMR];
                        for _ in 0..30 {
                            // Log-likelihood with the half-copy prior: first and second derivatives.
                            let (mut d1, mut d2) = (0.5 / x - 0.5 / (1.0 - x), -0.5 / (x * x) - 0.5 / ((1.0 - x) * (1.0 - x)));
                            for (i, &gi) in row.iter().enumerate() {
                                let w = q[i][AMR];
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

/// Stage 1 of `reference`: the Latin American people's proportions (and the Native
/// American frequencies on these sites, discarded), with the EM steps it took.
fn fit_people(f: &[[f64; K]], g: &[u8], n_amr: usize, threads: usize) -> (Vec<[f64; K]>, usize) {
    let m = f.len();
    // Start: the Latin American frequency itself, and equal proportions.
    let mut s = State { q: vec![[1.0 / K as f64; K]; n_amr], fa: f.iter().map(|x| x[AMR]).collect() };
    let mut steps = 0;
    let mut last_ll = f64::NEG_INFINITY;
    for _ in 0..MAX_CYCLES {
        let (s1, ll0) = em_step(&f, g, &s, threads);
        let (s2, ll1) = em_step(&f, g, &s1, threads);
        steps += 2;
        // r = s1 - s0, v = s2 - 2 s1 + s0, over every unknown.
        let (mut rr, mut vv) = (0.0, 0.0);
        let diff = |a: f64, b: f64, c: f64, rr: &mut f64, vv: &mut f64| {
            *rr += (b - a) * (b - a);
            *vv += (c - 2.0 * b + a) * (c - 2.0 * b + a);
        };
        for i in 0..n_amr {
            for k in 0..K {
                diff(s.q[i][k], s1.q[i][k], s2.q[i][k], &mut rr, &mut vv);
            }
        }
        for j in 0..m {
            diff(s.fa[j], s1.fa[j], s2.fa[j], &mut rr, &mut vv);
        }
        let alpha = if vv > 0.0 { -(rr / vv).sqrt() } else { -1.0 };
        let alpha = alpha.min(-1.0);
        let ext = |a: f64, b: f64, c: f64| a - 2.0 * alpha * (b - a) + alpha * alpha * (c - 2.0 * b + a);
        let mut sx = State {
            q: (0..n_amr).map(|i| std::array::from_fn(|k| ext(s.q[i][k], s1.q[i][k], s2.q[i][k]))).collect(),
            fa: (0..m).map(|j| ext(s.fa[j], s1.fa[j], s2.fa[j])).collect(),
        };
        project(&mut sx);
        let (s3, llx) = em_step(&f, g, &sx, threads);
        steps += 1;
        let next = if llx >= ll1 { s3 } else { s2 };
        let change = next.q.iter().zip(&s.q).flat_map(|(a, b)| (0..K).map(move |k| (a[k] - b[k]).abs())).fold(0.0, f64::max);
        let ll = ll0.max(ll1).max(llx);
        s = next;
        if change < TOL_REFERENCE || (ll - last_ll).abs() < 1e-9 * ll.abs() {
            break;
        }
        last_ll = ll;
    }
    (s.q, steps)
}

/// Sites used to fit the Latin American people's proportions.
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

/// Proportions of one person (copies `g` at each site) with fixed frequencies, on the
/// given ranges of sites; components without reference people (`present` false) stay at 0.
pub fn proportions(f: &[[f64; K]], present: &[bool; K], g: &[u8], ranges: &[Range<usize>]) -> [f64; K] {
    proportions_from(f, present, g, ranges, None)
}

/// As `proportions`, starting the EM at `start` (a nearby answer converges sooner).
fn proportions_from(f: &[[f64; K]], present: &[bool; K], g: &[u8], ranges: &[Range<usize>], start: Option<&[f64; K]>) -> [f64; K] {
    let m: usize = ranges.iter().map(|r| r.len()).sum();
    let n = present.iter().filter(|&&p| p).count().max(1) as f64;
    let mut q: [f64; K] = std::array::from_fn(|k| match (present[k], start) {
        (false, _) => 0.0,
        // Never exactly 0: the EM could not move it.
        (true, Some(s)) => s[k].max(Q_FLOOR),
        (true, None) => 1.0 / n,
    });
    let t: f64 = q.iter().sum();
    q.iter_mut().for_each(|x| *x /= t);
    if m == 0 {
        return q;
    }
    // One EM step from `q`: the new proportions and the log-likelihood of `q`.
    let step = |q: &[f64; K]| -> ([f64; K], f64) {
        let mut s = [0.0; K];
        let mut ll = 0.0;
        for r in ranges {
            for j in r.clone() {
                let fj = &f[j];
                let p: f64 = (0..K).map(|k| q[k] * fj[k]).sum::<f64>().clamp(1e-9, 1.0 - 1e-9);
                let (x, y) = (g[j] as f64, (2 - g[j]) as f64);
                ll += x * p.ln() + y * (1.0 - p).ln();
                let a = x / p;
                let b = y / (1.0 - p);
                for k in 0..K {
                    s[k] += q[k] * (fj[k] * a + (1.0 - fj[k]) * b);
                }
            }
        }
        (std::array::from_fn(|k| s[k] / (2.0 * m as f64)), ll)
    };
    // Accelerated as `reference` (SQUAREM); absent components stay at exactly 0.
    let mut last_ll = f64::NEG_INFINITY;
    for _ in 0..MAX_ITER / 3 {
        let (q1, _) = step(&q);
        let (q2, ll1) = step(&q1);
        let rr: f64 = (0..K).map(|k| (q1[k] - q[k]).powi(2)).sum();
        let vv: f64 = (0..K).map(|k| (q2[k] - 2.0 * q1[k] + q[k]).powi(2)).sum();
        let alpha = if vv > 0.0 { -(rr / vv).sqrt() } else { -1.0 };
        let alpha = alpha.min(-1.0);
        let mut qx: [f64; K] = std::array::from_fn(|k| {
            if present[k] {
                (q[k] - 2.0 * alpha * (q1[k] - q[k]) + alpha * alpha * (q2[k] - 2.0 * q1[k] + q[k])).max(Q_FLOOR)
            } else {
                0.0
            }
        });
        let t: f64 = qx.iter().sum();
        qx.iter_mut().for_each(|x| *x /= t);
        let (q3, llx) = step(&qx);
        let next = if llx >= ll1 { q3 } else { q2 };
        // Shares that stay below what is reported as zero do not hold up the end.
        let change = (0..K).filter(|&k| next[k].max(q[k]) >= Q_ZERO).map(|k| (next[k] - q[k]).abs()).fold(0.0, f64::max);
        q = next;
        // Also done when the likelihood no longer moves: a share heading for zero creeps
        // there very slowly, and its last thousandths change nothing.
        let ll = ll1.max(llx);
        if change < TOL || (ll - last_ll).abs() < LL_TOL {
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
    pub q: [f64; K],
    pub se: [f64; K],
}

pub fn estimate(f: &[[f64; K]], present: &[bool; K], g: &[u8], blocks: &[Range<usize>], threads: usize) -> Estimate {
    let q = proportions(f, present, g, blocks);
    let n: f64 = blocks.iter().map(|b| b.len() as f64).sum();
    let nb = blocks.len();
    let mut se = [0.0; K];
    if nb < 2 || n == 0.0 {
        return Estimate { q, se };
    }
    // Each estimate without one chromosome, in parallel, starting from the whole one.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut without = vec![[0.0; K]; nb];
    let found: Vec<(usize, [f64; K])> = std::thread::scope(|s| {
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
                        out.push((b, proportions_from(f, present, g, &rest, Some(&q))));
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
    // Busing, Meijer & van der Leeden (1999), as in ADMIXTOOLS.
    for k in 0..K {
        let theta = q[k];
        let tj: f64 = nb as f64 * theta - (0..nb).map(|b| (1.0 - blocks[b].len() as f64 / n) * without[b][k]).sum::<f64>();
        let var: f64 = (0..nb)
            .map(|b| {
                let h = n / blocks[b].len() as f64;
                let pseudo = h * theta - (h - 1.0) * without[b][k];
                (pseudo - tj).powi(2) / (h - 1.0)
            })
            .sum::<f64>()
            / nb as f64;
        se[k] = var.max(0.0).sqrt();
    }
    Estimate { q, se }
}
