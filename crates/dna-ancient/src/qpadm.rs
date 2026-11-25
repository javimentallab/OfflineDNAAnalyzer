//! Shares of ancient source populations in your genome, the way the papers estimate them:
//! qpAdm (Haak et al. 2015, Nature 522:207, Supplementary Information 10; Harney et al. 2021,
//! Genetics 217:iyaa045).
//!
//! For every source `S_j` and every "right" population `R_i` (outgroups, `R_0` the base one)
//! we compute `f4(You, S_j; R_0, R_i)`: the average over positions of `(x - s_j)(r_0 - r_i)`,
//! where `x` is your allele frequency (copies / 2) and the others are allele frequencies of
//! the groups. If you are a mixture, with shares `w`, of populations related to the sources
//! (relative to the outgroups), then `Σ_j w_j f4(You, S_j; R_0, R_i) = 0` for every `i`. The
//! shares are the `w` (adding up to 1) that bring these statistics closest to zero, weighted
//! by their covariance (generalised least squares); the χ² of what is left says whether the
//! model fits (its p-value, with `m - k + 1` degrees of freedom for `m` statistics per source
//! and `k` sources). A weighted block jackknife (Busing et al. 1999) gives the covariance and
//! the standard errors of the shares.
//!
//! Unlike a supervised mixture fitted on allele frequencies, the statistics only add up
//! differences between groups, so a source can be a small group or even a single ancient
//! genome with one read per position, as in the papers.

/// Allele-1 copies and alleles seen in a group at each of your positions (same order as your
/// calls). Small integers: groups are capped at a few dozen people.
#[derive(Clone, Debug, Default)]
pub struct Pop {
    pub copies: Vec<u8>,
    pub alleles: Vec<u8>,
}

impl Pop {
    pub fn new(n: usize) -> Pop {
        Pop { copies: vec![0; n], alleles: vec![0; n] }
    }

    #[inline]
    fn freq(&self, k: usize) -> Option<f64> {
        let a = self.alleles[k];
        (a > 0).then(|| self.copies[k] as f64 / a as f64)
    }
}

#[derive(Clone, Debug)]
pub struct Fit {
    /// Shares of the sources, adding up to 1 (some may be negative: the model does not fit).
    pub weights: Vec<f64>,
    /// Jackknife standard errors (NaN when they cannot be computed).
    pub se: Vec<f64>,
    pub chisq: f64,
    pub dof: usize,
    /// Probability of a χ² this large if the model were right (above 0.05: it fits).
    pub p: f64,
    /// Positions used (read in you and in every group of the model) and jackknife blocks.
    pub snps: usize,
    pub blocks: usize,
}

/// Fit `target` (your allele-1 copies per position, 0..=2) as a mixture of `sources`, with
/// `right[0]` as the base outgroup. `block` is the jackknife block of each position (positions
/// in genome order, so the blocks come in runs). `None` when there are too few outgroups for
/// the sources (at least one more than the sources are needed) or too little data.
pub fn fit(target: &[u8], block: &[u32], sources: &[&Pop], right: &[&Pop]) -> Option<Fit> {
    let k = sources.len();
    let m = right.len().checked_sub(1)?;
    if k == 0 || m < k {
        return None;
    }
    let stats = F4::collect(target, block, sources, right)?;
    stats.solve()
}

/// The same fit from statistics already added up per jackknife block (positions in the block
/// and the `m × k` sums of `(x - s_j)(r_0 - r_i)`, row `i`, column `j`): for the rotation of
/// `peoples`, which computes them once for many models.
pub fn fit_blocks(m: usize, k: usize, blocks: Vec<(f64, Vec<f64>)>) -> Option<Fit> {
    if k == 0 || m < k || blocks.iter().any(|b| b.1.len() != m * k) {
        return None;
    }
    F4::from_blocks(m, k, blocks)?.solve()
}

/// Positions that every group of the model has read: how many a model would use.
pub fn usable(target: &[u8], groups: &[&Pop]) -> usize {
    (0..target.len()).filter(|&s| groups.iter().all(|p| p.alleles[s] > 0)).count()
}

/// The f4 statistics of a model, summed per jackknife block.
struct F4 {
    m: usize,
    k: usize,
    /// Per block: positions and the `m × k` sums (row `i`, column `j`).
    blocks: Vec<(f64, Vec<f64>)>,
}

impl F4 {
    fn collect(target: &[u8], block: &[u32], sources: &[&Pop], right: &[&Pop]) -> Option<F4> {
        let k = sources.len();
        let m = right.len() - 1;
        let mut blocks: Vec<(f64, Vec<f64>)> = Vec::new();
        let mut current = u32::MAX;
        let mut s_f = vec![0f64; k];
        let mut r_f = vec![0f64; m + 1];
        'site: for s in 0..target.len() {
            for (j, p) in sources.iter().enumerate() {
                match p.freq(s) {
                    Some(f) => s_f[j] = f,
                    None => continue 'site,
                }
            }
            for (i, p) in right.iter().enumerate() {
                match p.freq(s) {
                    Some(f) => r_f[i] = f,
                    None => continue 'site,
                }
            }
            if block[s] != current || blocks.is_empty() {
                current = block[s];
                blocks.push((0.0, vec![0.0; m * k]));
            }
            let x = target[s] as f64 / 2.0;
            let (n, sums) = blocks.last_mut().expect("a block");
            *n += 1.0;
            for i in 0..m {
                let d = r_f[0] - r_f[i + 1];
                for j in 0..k {
                    sums[i * k + j] += (x - s_f[j]) * d;
                }
            }
        }
        F4::from_blocks(m, k, blocks)
    }

    fn from_blocks(m: usize, k: usize, blocks: Vec<(f64, Vec<f64>)>) -> Option<F4> {
        // Blocks with very few positions add noise to the jackknife: merge them into the
        // previous one.
        let mut merged: Vec<(f64, Vec<f64>)> = Vec::with_capacity(blocks.len());
        for (n, v) in blocks {
            match merged.last_mut() {
                Some((pn, pv)) if n < 20.0 => {
                    *pn += n;
                    pv.iter_mut().zip(&v).for_each(|(a, b)| *a += b);
                }
                _ => merged.push((n, v)),
            }
        }
        let snps: f64 = merged.iter().map(|b| b.0).sum();
        // The covariance of the m statistics needs many more blocks than statistics.
        (merged.len() >= (2 * m).max(10) && snps >= 1000.0).then_some(F4 { m, k, blocks: merged })
    }

    fn snps(&self) -> f64 {
        self.blocks.iter().map(|b| b.0).sum()
    }

    /// The statistics on all positions and leaving out each block in turn.
    fn estimates(&self) -> (Vec<f64>, Vec<Vec<f64>>) {
        let d = self.m * self.k;
        let n = self.snps();
        let mut total = vec![0f64; d];
        for (_, v) in &self.blocks {
            total.iter_mut().zip(v).for_each(|(a, b)| *a += b);
        }
        let full: Vec<f64> = total.iter().map(|x| x / n).collect();
        let loo = self.blocks.iter().map(|(nb, v)| total.iter().zip(v).map(|(t, b)| (t - b) / (n - nb)).collect()).collect();
        (full, loo)
    }

    fn solve(&self) -> Option<Fit> {
        let (m, k) = (self.m, self.k);
        let (full, loo) = self.estimates();
        let sizes: Vec<f64> = self.blocks.iter().map(|b| b.0).collect();
        let cov = jackknife_cov(&full, &loo, &sizes);
        let (w, q_inv) = gls(&full, &cov, m, k)?;
        let r = residual(&full, &w, m, k);
        let chisq = quad(&r, &q_inv, m).max(0.0);
        let dof = m + 1 - k;
        // Standard errors: the same fit leaving out each block.
        let w_loo: Vec<Vec<f64>> = loo.iter().filter_map(|f| weights(f, &q_inv, m, k)).collect();
        let se = if w_loo.len() == loo.len() {
            let c = jackknife_cov(&w, &w_loo, &sizes);
            (0..k).map(|j| c[j * k + j].max(0.0).sqrt()).collect()
        } else {
            vec![f64::NAN; k]
        };
        Some(Fit { weights: w, se, chisq, dof, p: chi2_sf(chisq, dof), snps: self.snps() as usize, blocks: self.blocks.len() })
    }
}

/// Weighted block jackknife covariance of a vector statistic (Busing, Meijer and van der
/// Leeden 1999), as ADMIXTOOLS does: `full` on all positions, `loo[b]` leaving out block `b`,
/// `sizes[b]` its positions.
fn jackknife_cov(full: &[f64], loo: &[Vec<f64>], sizes: &[f64]) -> Vec<f64> {
    let d = full.len();
    let g = loo.len() as f64;
    let n: f64 = sizes.iter().sum();
    let mut theta = vec![0f64; d];
    for t in 0..d {
        theta[t] = g * full[t] - loo.iter().zip(sizes).map(|(l, &nb)| (1.0 - nb / n) * l[t]).sum::<f64>();
    }
    let mut cov = vec![0f64; d * d];
    for (l, &nb) in loo.iter().zip(sizes) {
        let h = n / nb;
        if h <= 1.0 {
            continue;
        }
        let tau: Vec<f64> = (0..d).map(|t| h * full[t] - (h - 1.0) * l[t] - theta[t]).collect();
        for a in 0..d {
            for b in 0..d {
                cov[a * d + b] += tau[a] * tau[b] / (h - 1.0);
            }
        }
    }
    cov.iter_mut().for_each(|x| *x /= g);
    cov
}

/// `r_i = Σ_j w_j F[i][j]`.
fn residual(f: &[f64], w: &[f64], m: usize, k: usize) -> Vec<f64> {
    (0..m).map(|i| (0..k).map(|j| w[j] * f[i * k + j]).sum()).collect()
}

/// Covariance of the residuals for shares `w`, from the covariance of the statistics.
fn residual_cov(cov: &[f64], w: &[f64], m: usize, k: usize) -> Vec<f64> {
    let d = m * k;
    let mut q = vec![0f64; m * m];
    for i in 0..m {
        for l in 0..m {
            let mut s = 0.0;
            for j in 0..k {
                for jj in 0..k {
                    s += w[j] * w[jj] * cov[(i * k + j) * d + l * k + jj];
                }
            }
            q[i * m + l] = s;
        }
    }
    q
}

fn quad(r: &[f64], a: &[f64], n: usize) -> f64 {
    let mut s = 0.0;
    for i in 0..n {
        for j in 0..n {
            s += r[i] * a[i * n + j] * r[j];
        }
    }
    s
}

/// Shares minimising `r' Q⁻¹ r` with `Σ w = 1`: `w ∝ (F' Q⁻¹ F)⁻¹ 1`.
fn weights(f: &[f64], q_inv: &[f64], m: usize, k: usize) -> Option<Vec<f64>> {
    let mut a = vec![0f64; k * k];
    for j in 0..k {
        for jj in 0..k {
            let mut s = 0.0;
            for i in 0..m {
                for l in 0..m {
                    s += f[i * k + j] * q_inv[i * m + l] * f[l * k + jj];
                }
            }
            a[j * k + jj] = s;
        }
    }
    let z = solve(a, vec![1.0; k], k)?;
    let total: f64 = z.iter().sum();
    (total.abs() > 1e-300 && z.iter().all(|x| x.is_finite())).then(|| z.iter().map(|x| x / total).collect())
}

/// Generalised least squares, iterated: start with equal weights on the statistics, then
/// weight them by the covariance of the residuals of the current shares.
fn gls(full: &[f64], cov: &[f64], m: usize, k: usize) -> Option<(Vec<f64>, Vec<f64>)> {
    let mut q_inv = identity(m);
    let mut w = weights(full, &q_inv, m, k)?;
    for _ in 0..50 {
        let q = residual_cov(cov, &w, m, k);
        q_inv = inverse(ridge(q, m), m)?;
        let next = weights(full, &q_inv, m, k)?;
        let change = next.iter().zip(&w).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        w = next;
        if change < 1e-10 {
            break;
        }
    }
    let q = residual_cov(cov, &w, m, k);
    q_inv = inverse(ridge(q, m), m)?;
    Some((w, q_inv))
}

/// A tiny ridge so a nearly singular covariance can still be inverted.
fn ridge(mut a: Vec<f64>, n: usize) -> Vec<f64> {
    let trace: f64 = (0..n).map(|i| a[i * n + i]).sum();
    let eps = (trace / n as f64).abs() * 1e-10 + 1e-300;
    (0..n).for_each(|i| a[i * n + i] += eps);
    a
}

fn identity(n: usize) -> Vec<f64> {
    let mut a = vec![0f64; n * n];
    (0..n).for_each(|i| a[i * n + i] = 1.0);
    a
}

/// Gaussian elimination with partial pivoting (small systems).
fn solve(mut a: Vec<f64>, mut b: Vec<f64>, n: usize) -> Option<Vec<f64>> {
    for c in 0..n {
        let p = (c..n).max_by(|&x, &y| a[x * n + c].abs().total_cmp(&a[y * n + c].abs()))?;
        if a[p * n + c].abs() < 1e-300 {
            return None;
        }
        if p != c {
            for j in 0..n {
                a.swap(p * n + j, c * n + j);
            }
            b.swap(p, c);
        }
        for r in c + 1..n {
            let f = a[r * n + c] / a[c * n + c];
            if f != 0.0 {
                for j in c..n {
                    a[r * n + j] -= f * a[c * n + j];
                }
                b[r] -= f * b[c];
            }
        }
    }
    let mut x = vec![0f64; n];
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|j| a[r * n + j] * x[j]).sum();
        x[r] = (b[r] - s) / a[r * n + r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

fn inverse(a: Vec<f64>, n: usize) -> Option<Vec<f64>> {
    let mut inv = vec![0f64; n * n];
    for c in 0..n {
        let mut e = vec![0f64; n];
        e[c] = 1.0;
        let col = solve(a.clone(), e, n)?;
        for r in 0..n {
            inv[r * n + c] = col[r];
        }
    }
    Some(inv)
}

/// Natural logarithm of the gamma function (Lanczos approximation, g = 7).
fn ln_gamma(x: f64) -> f64 {
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = C[0];
    let t = x + 7.5;
    for (i, c) in C.iter().enumerate().skip(1) {
        a += c / (x + i as f64);
    }
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

/// Regularised upper incomplete gamma function Q(a, x) (series below a + 1, continued
/// fraction above; Numerical Recipes, 6.2).
fn gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    let lead = -x + a * x.ln() - ln_gamma(a);
    if x < a + 1.0 {
        let (mut sum, mut term, mut ap) = (1.0 / a, 1.0 / a, a);
        for _ in 0..1000 {
            ap += 1.0;
            term *= x / ap;
            sum += term;
            if term.abs() < sum.abs() * 1e-15 {
                break;
            }
        }
        (1.0 - sum * lead.exp()).clamp(0.0, 1.0)
    } else {
        let tiny = 1e-300;
        let mut b = x + 1.0 - a;
        let mut c = 1.0 / tiny;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..1000 {
            let an = -(i as f64) * (i as f64 - a);
            b += 2.0;
            d = an * d + b;
            if d.abs() < tiny {
                d = tiny;
            }
            c = b + an / c;
            if c.abs() < tiny {
                c = tiny;
            }
            d = 1.0 / d;
            let del = d * c;
            h *= del;
            if (del - 1.0).abs() < 1e-15 {
                break;
            }
        }
        (lead.exp() * h).clamp(0.0, 1.0)
    }
}

/// Probability that a χ² with `dof` degrees of freedom is at least `x`.
pub fn chi2_sf(x: f64, dof: usize) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    gamma_q(dof as f64 / 2.0, x / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        /// Allele frequency drifted from `x` (roughly as the variance of genetic drift).
        fn drift(&mut self, x: f64, d: f64) -> f64 {
            let z = (self.next() + self.next() + self.next() - 1.5) * 2.0;
            (x + z * d * (x * (1.0 - x)).sqrt()).clamp(0.005, 0.995)
        }
    }

    #[test]
    fn chi_square_tail() {
        assert!((chi2_sf(3.841_458_8, 1) - 0.05).abs() < 1e-6);
        assert!((chi2_sf(18.307_038, 10) - 0.05).abs() < 1e-6);
        assert!((chi2_sf(2.0, 2) - (-1.0f64).exp()).abs() < 1e-12);
        // Even degrees of freedom: e^(-x/2) Σ_{i<15} (x/2)^i / i!.
        assert!((chi2_sf(100.0, 30) / 1.856_802_336_510_238e-9 - 1.0).abs() < 1e-9);
        assert_eq!(chi2_sf(0.0, 4), 1.0);
    }

    /// Sample a group: `n` people, pseudo-haploid (one allele each) or diploid.
    fn sample(r: &mut Lcg, p: f64, n: usize, diploid: bool) -> (u8, u8) {
        let per = if diploid { 2 } else { 1 };
        let mut c = 0;
        for _ in 0..n * per {
            c += (r.next() < p) as u8;
        }
        (c, (n * per) as u8)
    }

    /// Three source lineages split from a root; the proxies we use are drifted from the true
    /// sources (they are later relatives, not the sources themselves); the outgroups share
    /// drift with one lineage each, or with none. You descend from 20 / 50 / 30 % of the
    /// three true sources.
    pub(super) fn simulate_pub(seed: u64) -> (Vec<u8>, Vec<u32>, Vec<Pop>, Vec<Pop>) {
        simulate(seed)
    }

    fn simulate(seed: u64) -> (Vec<u8>, Vec<u32>, Vec<Pop>, Vec<Pop>) {
        let mut r = Lcg(seed);
        let n = 150_000;
        let truth = [0.2, 0.5, 0.3];
        let mut target = vec![0u8; n];
        let mut block = vec![0u32; n];
        let mut sources = vec![Pop::new(n), Pop::new(n), Pop::new(n)];
        let mut right = vec![Pop::new(n); 6];
        for s in 0..n {
            let root = 0.05 + 0.9 * r.next();
            let lineage: [f64; 3] = std::array::from_fn(|_| r.drift(root, 0.25));
            let true_src: [f64; 3] = std::array::from_fn(|j| r.drift(lineage[j], 0.12));
            let mix: f64 = (0..3).map(|j| truth[j] * true_src[j]).sum();
            target[s] = (r.next() < mix) as u8 + (r.next() < mix) as u8;
            block[s] = (s / 400) as u32;
            for j in 0..3 {
                let proxy = r.drift(true_src[j], 0.15);
                let (c, a) = sample(&mut r, proxy, 6 + 3 * j, false);
                sources[j].copies[s] = c;
                sources[j].alleles[s] = a;
            }
            let outs = [r.drift(root, 0.5), r.drift(lineage[0], 0.2), r.drift(lineage[1], 0.2), r.drift(lineage[2], 0.2), r.drift(lineage[0], 0.3), r.drift(root, 0.3)];
            for (i, &p) in outs.iter().enumerate() {
                let (c, a) = sample(&mut r, p, 10, true);
                right[i].copies[s] = c;
                right[i].alleles[s] = a;
            }
        }
        (target, block, sources, right)
    }

    #[test]
    fn recovers_a_simulated_mixture_and_rejects_a_wrong_model() {
        let (target, block, sources, right) = simulate(11);
        let rr: Vec<&Pop> = right.iter().collect();
        let f = fit(&target, &block, &sources.iter().collect::<Vec<_>>(), &rr).unwrap();
        for (j, t) in [0.2, 0.5, 0.3].iter().enumerate() {
            assert!((f.weights[j] - t).abs() < 0.05, "{:?} ± {:?}", f.weights, f.se);
            assert!(f.se[j] > 0.002 && f.se[j] < 0.05, "{:?}", f.se);
            assert!((f.weights[j] - t).abs() < 4.0 * f.se[j], "{:?} ± {:?}", f.weights, f.se);
        }
        assert!((f.weights.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert_eq!(f.dof, 3);
        assert!(f.p > 0.001, "a right model fits: p = {}", f.p);
        assert_eq!(f.blocks, 375);
        // Without the third source the model does not fit.
        let wrong = fit(&target, &block, &[&sources[0], &sources[1]], &rr).unwrap();
        assert!(wrong.p < 1e-6, "p = {}", wrong.p);
        // Too few outgroups for the sources.
        assert!(fit(&target, &block, &sources.iter().collect::<Vec<_>>(), &rr[..3]).is_none());
    }

    #[test]
    fn small_linear_algebra() {
        let a = vec![4.0, 1.0, 2.0, 1.0, 3.0, 0.5, 2.0, 0.5, 5.0];
        let inv = inverse(a.clone(), 3).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                let s: f64 = (0..3).map(|l| a[i * 3 + l] * inv[l * 3 + j]).sum();
                assert!((s - (i == j) as u8 as f64).abs() < 1e-12);
            }
        }
        assert!(solve(vec![1.0, 2.0, 2.0, 4.0], vec![1.0, 1.0], 2).is_none());
    }
}

#[cfg(test)]
mod calibration {
    #[test]
    #[ignore]
    fn p_values_of_right_models() {
        let mut ps = Vec::new();
        for seed in 1..=40u64 {
            let (target, block, sources, right) = super::tests::simulate_pub(seed * 7919);
            let rr: Vec<&super::Pop> = right.iter().collect();
            let f = super::fit(&target, &block, &sources.iter().collect::<Vec<_>>(), &rr).unwrap();
            ps.push(f.p);
        }
        ps.sort_by(|a, b| a.total_cmp(b));
        let below = |x: f64| ps.iter().filter(|p| **p < x).count();
        eprintln!("p < 0.05: {} / 40, p < 0.01: {} / 40; {:?}", below(0.05), below(0.01), ps.iter().map(|p| (p * 1000.0).round() / 1000.0).collect::<Vec<_>>());
    }
}
