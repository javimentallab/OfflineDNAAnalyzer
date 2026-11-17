//! The three-component model of European prehistory: western hunter-gatherers, early farmers
//! from Anatolia and herders from the Pontic-Caspian steppe (Haak et al. 2015, Nature
//! 522:207; Lazaridis et al. 2014, Nature 513:409). The share of each is estimated by
//! maximum likelihood with the frequencies of the three source groups fixed ("supervised"
//! mixture, as ADMIXTURE does it, Alexander et al. 2009), and its standard error by a block
//! jackknife (delete one block of positions at a time).

/// One position: your copies of allele 1 out of `n` alleles (2 for you; 1 for a
/// pseudo-haploid ancient person in the checks), and allele-1 frequency in each source.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub copies: f32,
    pub n: f32,
    pub p: [f32; 3],
    pub block: u16,
}

pub const K: usize = 3;

/// Positions per jackknife block (consecutive in the AADR order, about 25 Mb).
pub const BLOCK: u32 = 12_500;

fn em(rows: &[Row], skip_block: Option<u16>, start: [f64; K], iters: usize) -> [f64; K] {
    let mut q = start;
    for _ in 0..iters {
        let mut acc = [0f64; K];
        let mut total = 0f64;
        for r in rows {
            if Some(r.block) == skip_block {
                continue;
            }
            let p = [r.p[0] as f64, r.p[1] as f64, r.p[2] as f64];
            let mix = (q[0] * p[0] + q[1] * p[1] + q[2] * p[2]).clamp(1e-9, 1.0 - 1e-9);
            let c = r.copies as f64;
            let other = r.n as f64 - c;
            for k in 0..K {
                acc[k] += c * q[k] * p[k] / mix + other * q[k] * (1.0 - p[k]) / (1.0 - mix);
            }
            total += r.n as f64;
        }
        if total == 0.0 {
            return q;
        }
        let new = [acc[0] / total, acc[1] / total, acc[2] / total];
        let change = (0..K).map(|k| (new[k] - q[k]).abs()).fold(0.0, f64::max);
        q = new;
        if change < 1e-7 {
            break;
        }
    }
    q
}

#[derive(Clone, Debug)]
pub struct Fit {
    pub share: [f64; K],
    pub se: [f64; K],
    pub blocks: usize,
}

/// Shares (adding up to 1) and their jackknife standard errors.
pub fn fit(rows: &[Row]) -> Fit {
    let full = em(rows, None, [1.0 / 3.0; K], 2000);
    let mut blocks: Vec<u16> = rows.iter().map(|r| r.block).collect();
    blocks.sort_unstable();
    blocks.dedup();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let chunk = blocks.len().div_ceil(threads).max(1);
    let partial: Vec<[f64; K]> = std::thread::scope(|s| {
        let hs: Vec<_> = blocks.chunks(chunk).map(|bs| s.spawn(move || bs.iter().map(|&b| em(rows, Some(b), full, 300)).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().expect("jackknife thread")).collect()
    });
    let nb = partial.len() as f64;
    let mut se = [f64::NAN; K];
    if partial.len() >= 2 {
        for k in 0..K {
            let mean = partial.iter().map(|q| q[k]).sum::<f64>() / nb;
            se[k] = ((nb - 1.0) / nb * partial.iter().map(|q| (q[k] - mean).powi(2)).sum::<f64>()).sqrt();
        }
    }
    Fit { share: full, se, blocks: partial.len() }
}

/// Allele-1 frequency of a source with a light prior (half an allele of each kind), so a
/// position seen in few people does not count as fixed.
pub fn freq(copies: f32, alleles: f32) -> f32 {
    (copies + 0.5) / (alleles + 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple deterministic pseudo-random numbers for the simulations.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn recovers_a_simulated_mixture() {
        let mut r = Lcg(42);
        let truth = [0.15, 0.55, 0.30];
        let mut rows = Vec::new();
        for i in 0..60_000 {
            // Three diverged sources around a shared frequency.
            let base = 0.1 + 0.8 * r.next();
            let p: [f32; 3] = std::array::from_fn(|_| (base + (r.next() - 0.5) * 0.6).clamp(0.01, 0.99) as f32);
            let mix: f64 = (0..3).map(|k| truth[k] * p[k] as f64).sum();
            let copies = (r.next() < mix) as u8 + (r.next() < mix) as u8;
            rows.push(Row { copies: copies as f32, n: 2.0, p, block: (i / 600) as u16 });
        }
        let f = fit(&rows);
        for k in 0..3 {
            assert!((f.share[k] - truth[k]).abs() < 0.03, "{k}: {:?}", f.share);
            assert!(f.se[k] > 0.0 && f.se[k] < 0.03, "{:?}", f.se);
        }
        assert!((f.share.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert_eq!(f.blocks, 100);
    }
}
