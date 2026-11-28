//! Imputation: deducing the positions a chip did not read from the phased haplotypes of
//! 1000 Genomes, with a diploid Li-Stephens hidden Markov model.
//!
//! Per chromosome, the typed variants of the file are matched to the panel. The
//! chromosome is processed in overlapping windows of typed markers; in each window the
//! K reference haplotypes closest to the file are chosen, the model gives, at every typed
//! marker, the probability of each pair of haplotypes, and every untyped panel site in
//! the window takes its genotype probabilities from the nearest typed marker.
//! Everything runs on this computer; the result is a new genome on GRCh37 with the read
//! variants plus the deduced ones, marked as imputed.

use dna_core::code::{allele_code, dosage};
use dna_core::{Allele, Build, Chrom, Genome, Genotype, Variant};
use dna_db::panel::{bit, Panel};
use dna_db::postable::code_base;
use dna_db::Store;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, thiserror::Error)]
pub enum ImputeError {
    #[error("the imputation panel is not installed")]
    NoPanel,
    #[error("the build equivalences for this file are not installed")]
    NoLiftover,
    #[error("this file's reference build is unknown")]
    UnknownBuild,
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("cancelled")]
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct Options {
    /// Reference haplotypes used in each window.
    pub k: usize,
    /// Typed markers per window, and of them, how many on each side only give context.
    pub window: usize,
    pub flank: usize,
    /// Keep a deduced genotype only when its probability reaches this.
    pub min_prob: f32,
    /// Also keep deduced genotypes without the alternative allele (for validation).
    pub keep_reference: bool,
    /// Only these chromosomes (for tests); None = 1-22.
    pub chromosomes: Option<Vec<u8>>,
    /// Typed sites to hide from the model (validation).
    pub mask: HashSet<(u8, u32)>,
    /// GRCh37 positions where a deduced genotype is kept even without the alternative
    /// allele, so an analysis can tell "deduced as no copy" from "not deduced" (polygenic
    /// scores, traits). Elsewhere only the deduced genotypes with the alternative allele are
    /// kept: millions of "same as the reference" would only take memory.
    pub keep_reference_at: Arc<Sites>,
}

impl Default for Options {
    fn default() -> Self {
        Options { k: 48, window: 1200, flank: 150, min_prob: 0.9, keep_reference: false, chromosomes: None, mask: HashSet::new(), keep_reference_at: Arc::default() }
    }
}

/// GRCh37 positions, per chromosome and sorted.
#[derive(Clone, Debug, Default)]
pub struct Sites(HashMap<u8, Vec<u32>>);

impl Sites {
    pub fn on(&self, chrom: u8) -> &[u32] {
        self.0.get(&chrom).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn contains(&self, chrom: u8, pos: u32) -> bool {
        self.on(chrom).binary_search(&pos).is_ok()
    }

    pub fn len(&self) -> usize {
        self.0.values().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (u8, u32)> + '_ {
        self.0.iter().flat_map(|(&c, v)| v.iter().map(move |&p| (c, p)))
    }
}

impl Extend<(u8, u32)> for Sites {
    fn extend<I: IntoIterator<Item = (u8, u32)>>(&mut self, iter: I) {
        for (c, p) in iter {
            self.0.entry(c).or_default().push(p);
        }
        for v in self.0.values_mut() {
            v.sort_unstable();
            v.dedup();
        }
    }
}

impl FromIterator<(u8, u32)> for Sites {
    fn from_iter<I: IntoIterator<Item = (u8, u32)>>(iter: I) -> Sites {
        let mut s = Sites::default();
        s.extend(iter);
        s
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Stats {
    /// Variants of the file placed on the panel and used as anchors.
    pub typed_used: u64,
    /// Positions deduced with enough confidence.
    pub imputed: u64,
    /// Of those, the ones where the file carries the alternative allele (kept).
    pub imputed_carrying: u64,
    pub chromosomes: u32,
}

const EPS: f32 = 0.01;

/// Place the file on GRCh37. Returns the moved variants (all of them, also those that will
/// not be anchors) and the per-chromosome anchors: position, alleles.
fn to_grch37(g: &Genome, store: &Store) -> Result<Vec<Variant>, ImputeError> {
    let lift = match g.build {
        Build::GRCh37 => None,
        Build::GRCh36 | Build::GRCh38 => {
            let id = if g.build == Build::GRCh36 { "liftover_grch36" } else { "liftover_grch38" };
            let c = store.open(id).ok().flatten().ok_or(ImputeError::NoLiftover)?;
            Some(dna_db::liftover::Liftover::load(&c).map_err(|_| ImputeError::NoLiftover)?)
        }
        Build::Unknown => return Err(ImputeError::UnknownBuild),
    };
    let mut out = Vec::with_capacity(g.variants.len());
    for v in &g.variants {
        let mut v2 = v.clone();
        let Some((c, p)) = to37(lift.as_ref(), g.mt.numbering, v.chrom.index(), v.pos) else { continue };
        let Some(chrom) = (match c {
            1..=22 => Chrom::autosome(c),
            23 => Some(Chrom::X),
            24 => Some(Chrom::Y),
            25 => Some(Chrom::MT),
            _ => None,
        }) else {
            continue;
        };
        v2.chrom = chrom;
        v2.pos = p;
        out.push(v2);
    }
    Ok(out)
}

/// Deduce untyped positions. `progress(done, total)` counts chromosomes.
pub fn impute(
    g: &Genome,
    store: &Store,
    opt: &Options,
    progress: &(dyn Fn(u32, u32) + Sync),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<(Genome, Stats), ImputeError> {
    if !store.is_current("imputation_panel") {
        return Err(ImputeError::NoPanel);
    }
    let dir = store.panel_dir("imputation_panel");
    let placed = to_grch37(g, store)?;
    let chroms: Vec<u8> = opt.chromosomes.clone().unwrap_or_else(|| (1..=22).collect());
    let chroms: Vec<u8> = chroms.into_iter().filter(|c| Panel::path(&dir, *c).exists()).collect();
    // Anchors per chromosome: position -> allele codes.
    let mut anchors: HashMap<u8, HashMap<u32, (u8, u8)>> = HashMap::new();
    for v in &placed {
        if let Genotype::Diploid(a, b) = &v.genotype
            && let (Some(a), Some(b)) = (allele_code(a), allele_code(b))
                && !opt.mask.contains(&(v.chrom.index(), v.pos))
            {
                anchors.entry(v.chrom.index()).or_default().insert(v.pos, (a, b));
            }
    }
    // Every position the file reads: never deduced there (one without a call may be, and the
    // deduced genotype then takes its place).
    let mut listed: HashMap<u8, HashSet<u32>> = HashMap::new();
    for v in placed.iter().filter(|v| v.genotype.is_called()) {
        listed.entry(v.chrom.index()).or_default().insert(v.pos);
    }
    let total = chroms.len() as u32;
    let done = AtomicU32::new(0);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let next = AtomicU32::new(0);
    let results: Vec<Result<(Vec<Variant>, Stats), ImputeError>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine: Vec<Result<(Vec<Variant>, Stats), ImputeError>> = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::SeqCst) as usize;
                        let Some(&c) = chroms.get(i) else { break };
                        if cancelled() {
                            mine.push(Err(ImputeError::Cancelled));
                            break;
                        }
                        let empty = HashMap::new();
                        let none = HashSet::new();
                        let r = impute_chromosome(&dir, c, anchors.get(&c).unwrap_or(&empty), listed.get(&c).unwrap_or(&none), opt, cancelled);
                        mine.push(r);
                        progress(done.fetch_add(1, Ordering::SeqCst) + 1, total);
                    }
                    mine
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("imputation thread")).collect()
    });
    let mut stats = Stats::default();
    let mut variants = placed;
    // A whole genome in VCF, or a gVCF, says where it has the reference: nothing is deduced
    // there (it would take the place of what the file says).
    let assumed = dna_db::assumed::AssumedReference::new(g, store);
    for r in results {
        let (vars, st) = r?;
        stats.typed_used += st.typed_used;
        stats.imputed += st.imputed;
        stats.imputed_carrying += st.imputed_carrying;
        stats.chromosomes += 1;
        for v in vars {
            if assumed.as_ref().is_some_and(|a| a.is_reference(v.chrom.index(), v.pos)) {
                stats.imputed = stats.imputed.saturating_sub(1);
                stats.imputed_carrying = stats.imputed_carrying.saturating_sub(u64::from(!v.is_deduced_reference()));
                continue;
            }
            variants.push(v);
        }
    }
    // A position without a call that got a deduced genotype: only the deduced one.
    let deduced: HashSet<(u8, u32)> = variants.iter().filter(|v| v.imputed.is_some()).map(|v| (v.chrom.index(), v.pos)).collect();
    variants.retain(|v| v.imputed.is_some() || v.genotype.is_called() || !deduced.contains(&(v.chrom.index(), v.pos)));
    let mut out = Genome::from_variants(g.format, Build::GRCh37, g.sex, variants);
    // A VCF that listed only the differences still does for the positions it read; where it
    // has the reference, on GRCh37 now, without counting the deduced records as read.
    out.copy_listing(g);
    if g.assumes_reference() {
        let stretches = g.reference_stretches();
        let chain = match g.build {
            Build::GRCh37 => Some(None),
            _ => reference_chain(g, store).map(Some),
        };
        let stretches = match chain {
            Some(l) => {
                let mut out = Vec::new();
                for (c, s, e) in stretches {
                    lift_stretch(&|c, p| to37(l.as_ref(), g.mt.numbering, c, p), c, s, e, &mut out);
                }
                out
            }
            None => Vec::new(),
        };
        out.use_reference_stretches(stretches);
    }
    // The mitochondria is now on the rCRS (`to37`); a doubt about the file's numbering stays.
    out.mt = dna_core::mt::MtNumbering { numbering: Some(dna_core::mt::Numbering::Rcrs), ..g.mt };
    Ok((out, stats))
}

/// A position of a file on GRCh37 with the chain of its build (`l`; `None` for a file on
/// GRCh37, that stays), except on the mitochondria, which goes from the file's own numbering
/// (`mt`, `Genome::mt`) to the rCRS of GRCh37 with `dna_core::mt::convert`: the chains' GRCh37
/// side is hg19's `chrM` (the Yoruba sequence), and a file on GRCh37 can number it so too.
fn to37(l: Option<&dna_db::liftover::Liftover>, mt: Option<dna_core::mt::Numbering>, chrom: u8, pos: u32) -> Option<(u8, u32)> {
    if chrom == Chrom::MT.index() {
        return dna_core::mt::convert(mt?, dna_core::mt::Numbering::Rcrs, pos).map(|p| (chrom, p));
    }
    match l {
        Some(l) => l.map(chrom, pos),
        None => Some((chrom, pos)),
    }
}

/// The chain from the file's build to GRCh37.
fn reference_chain(g: &Genome, store: &Store) -> Option<dna_db::liftover::Liftover> {
    let id = match g.build {
        Build::GRCh36 => "liftover_grch36",
        Build::GRCh38 => "liftover_grch38",
        _ => return None,
    };
    dna_db::liftover::Liftover::load(&store.open(id).ok().flatten()?).ok()
}

/// A stretch moved with a chain (`map`): whole when both ends land on the same chromosome
/// at the same distance (one block of the chain), otherwise split in two; pieces under 64
/// bases that do not move whole are left out.
fn lift_stretch(map: &dyn Fn(u8, u32) -> Option<(u8, u32)>, c: Chrom, s: u32, e: u32, out: &mut Vec<(Chrom, u32, u32)>) {
    if let (Some((ca, pa)), Some((cb, pb))) = (map(c.index(), s), map(c.index(), e))
        && ca == c.index()
        && cb == ca
        && pb >= pa
        && pb - pa == e - s
    {
        out.push((c, pa, pb));
        return;
    }
    if e - s < 64 {
        return;
    }
    let m = s + (e - s) / 2;
    lift_stretch(map, c, s, m, out);
    lift_stretch(map, c, m + 1, e, out);
}

fn impute_chromosome(
    dir: &std::path::Path,
    chrom: u8,
    anchors: &HashMap<u32, (u8, u8)>,
    listed: &HashSet<u32>,
    opt: &Options,
    cancelled: &dyn Fn() -> bool,
) -> Result<(Vec<Variant>, Stats), ImputeError> {
    let mut panel = Panel::open(dir, chrom)?;
    let nh = panel.n_haps;
    let words = nh.div_ceil(64);
    // Typed markers: panel site index and alternative allele count.
    let mut typed: Vec<(usize, u8)> = Vec::new();
    for (i, s) in panel.sites.iter().enumerate() {
        if let Some(&(a, b)) = anchors.get(&s.pos)
            && let Some(g) = dosage(a, b, s.reference, s.alt)
        {
            typed.push((i, g));
        }
    }
    let mut st = Stats { typed_used: typed.len() as u64, ..Default::default() };
    if typed.len() < 50 {
        return Ok((vec![], st));
    }
    // Haplotype bits of the typed sites, as 64-bit words.
    let mut tbits: Vec<Vec<u64>> = Vec::with_capacity(typed.len());
    for &(i, _) in &typed {
        let b = panel.site_bits(i)?;
        let mut w = vec![0u64; words];
        for (k, byte) in b.iter().enumerate() {
            w[k / 8] |= (*byte as u64) << (8 * (k % 8));
        }
        tbits.push(w);
    }
    let typed_set: HashSet<usize> = typed.iter().map(|t| t.0).collect();
    let keep_here = opt.keep_reference_at.on(chrom);
    let chrom_v = Chrom::autosome(chrom).expect("autosome");
    let mut out: Vec<Variant> = Vec::new();
    let n = typed.len();
    let mut start = 0usize;
    loop {
        if cancelled() {
            return Err(ImputeError::Cancelled);
        }
        let end = (start + opt.window).min(n);
        let core_from = if start == 0 { 0 } else { start + opt.flank };
        let core_to = if end == n { n } else { end - opt.flank };
        let win = &typed[start..end];
        // 1. The K haplotypes closest to the file in this window.
        let mut mism = vec![0u32; nh];
        for (t, &(_, g)) in win.iter().enumerate() {
            if g == 1 {
                continue;
            }
            for (wi, &word) in tbits[start + t].iter().enumerate() {
                let mut x = if g == 0 { word } else { !word };
                if wi == words - 1 && nh % 64 != 0 {
                    x &= (1u64 << (nh % 64)) - 1;
                }
                while x != 0 {
                    let tz = x.trailing_zeros() as usize;
                    mism[wi * 64 + tz] += 1;
                    x &= x - 1;
                }
            }
        }
        let mut order: Vec<usize> = (0..nh).collect();
        order.sort_by_key(|&h| (mism[h], h));
        let k = opt.k.min(nh);
        let haps: Vec<usize> = order[..k].to_vec();
        // 2. Their alleles at the typed markers of the window.
        let hm: Vec<Vec<u8>> = (start..end)
            .map(|t| haps.iter().map(|&h| ((tbits[t][h / 64] >> (h % 64)) & 1) as u8).collect())
            .collect();
        let positions: Vec<u32> = win.iter().map(|&(i, _)| panel.sites[i].pos).collect();
        let post = forward_backward(&hm, win, &positions, k);
        // 3. Untyped sites in the core, each with the nearest typed marker of the core (or the
        // first one of the next core). The core reaches the first typed marker of the next one:
        // the sites between both cores are this window's (they were left out).
        let from_pos = if core_from == 0 { 0 } else { panel.sites[typed[core_from].0].pos };
        let to_pos = if core_to == n { u32::MAX } else { panel.sites[typed[core_to].0].pos.saturating_sub(1) };
        let last_marker = (core_to - start + 1).min(end - start);
        let first_site = panel.sites.partition_point(|s| s.pos < from_pos);
        let mut t_local = core_from - start;
        let mut site = first_site;
        while site < panel.sites.len() && panel.sites[site].pos <= to_pos {
            let pos = panel.sites[site].pos;
            while t_local + 1 < last_marker
                && (positions[t_local + 1] as i64 - pos as i64).abs() <= (positions[t_local] as i64 - pos as i64).abs()
            {
                t_local += 1;
            }
            // One genotype per position: not where the file has one, nor where the panel has
            // several alternative alleles (each would give its own).
            let several = panel.sites.get(site + 1).is_some_and(|s| s.pos == pos) || (site > 0 && panel.sites[site - 1].pos == pos);
            if !typed_set.contains(&site) && !several && !listed.contains(&pos) {
                let bits = panel.site_bits(site)?;
                let mut p = [0f32; 3];
                for &(i, j, w) in &post[t_local] {
                    let g = bit(bits, haps[i]) as usize + bit(bits, haps[j]) as usize;
                    p[g] += w;
                }
                let (g, &best) = p.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
                // The weights add up to 1 only up to rounding (1.0000001 happens).
                let best = best.clamp(0.0, 1.0);
                if best >= opt.min_prob {
                    st.imputed += 1;
                    if g > 0 || opt.keep_reference || keep_here.binary_search(&pos).is_ok() {
                        if g > 0 {
                            st.imputed_carrying += 1;
                        }
                        let s = panel.sites[site];
                        let (r, a) = (Allele::from_seq(code_base(s.reference)), Allele::from_seq(code_base(s.alt)));
                        let genotype = match g {
                            0 => Genotype::Diploid(r.clone(), r),
                            1 => Genotype::Diploid(r, a),
                            _ => Genotype::Diploid(a.clone(), a),
                        };
                        out.push(Variant {
                            chrom: chrom_v,
                            pos,
                            rsid: None,
                            reference: Some(code_base(s.reference).into()),
                            genotype,
                            imputed: Some(best),
                        });
                    }
                }
            }
            site += 1;
        }
        if end == n {
            break;
        }
        start = end - 2 * opt.flank;
    }
    Ok((out, st))
}

/// Posterior of each haplotype pair at every typed marker of the window, kept sparse:
/// (i, j, probability) with i <= j and probability >= 0.001, renormalised.
fn forward_backward(hm: &[Vec<u8>], win: &[(usize, u8)], positions: &[u32], k: usize) -> Vec<Vec<(usize, usize, f32)>> {
    let t_n = hm.len();
    let kk = k * k;
    let kf = k as f32;
    let emit = |t: usize, out: &mut [f32]| {
        let g = win[t].1;
        let h = &hm[t];
        for i in 0..k {
            for j in 0..k {
                out[i * k + j] = if h[i] + h[j] == g { 1.0 - EPS } else { EPS };
            }
        }
    };
    let rho = |t: usize| -> f32 {
        // Recombination between two markers: about 1 cM per Mb, effective size 10,000.
        let d = positions[t].saturating_sub(positions[t - 1]) as f32;
        (1.0 - (-4.0e-4 * d / kf).exp()).clamp(1e-6, 0.5)
    };
    // Transition applied to a vector x (in place into y).
    let step = |x: &[f32], r: f32, y: &mut [f32]| {
        let mut rows = vec![0f32; k];
        let mut total = 0f32;
        for i in 0..k {
            let s: f32 = x[i * k..(i + 1) * k].iter().sum();
            rows[i] = s;
            total += s;
        }
        let a = (1.0 - r) * (1.0 - r);
        let b = r * (1.0 - r) / kf;
        let c = r * r / (kf * kf) * total;
        for i in 0..k {
            for j in 0..k {
                y[i * k + j] = a * x[i * k + j] + b * (rows[i] + rows[j]) + c;
            }
        }
    };
    let normalise = |x: &mut [f32]| {
        let s: f32 = x.iter().sum();
        if s > 0.0 {
            x.iter_mut().for_each(|v| *v /= s);
        }
    };
    let mut fwd: Vec<Vec<f32>> = Vec::with_capacity(t_n);
    let mut e = vec![0f32; kk];
    let mut cur = vec![1.0 / kk as f32; kk];
    emit(0, &mut e);
    cur.iter_mut().zip(&e).for_each(|(c, e)| *c *= e);
    normalise(&mut cur);
    fwd.push(cur.clone());
    let mut tmp = vec![0f32; kk];
    for t in 1..t_n {
        step(&cur, rho(t), &mut tmp);
        emit(t, &mut e);
        tmp.iter_mut().zip(&e).for_each(|(c, e)| *c *= e);
        normalise(&mut tmp);
        std::mem::swap(&mut cur, &mut tmp);
        fwd.push(cur.clone());
    }
    let mut out: Vec<Vec<(usize, usize, f32)>> = vec![Vec::new(); t_n];
    let mut beta = vec![1f32; kk];
    let mut gamma = vec![0f32; kk];
    for t in (0..t_n).rev() {
        // Posterior.
        let mut p: Vec<f32> = fwd[t].iter().zip(&beta).map(|(a, b)| a * b).collect();
        normalise(&mut p);
        let mut pairs = Vec::new();
        let mut kept = 0f32;
        for i in 0..k {
            for j in i..k {
                let w = if i == j { p[i * k + j] } else { p[i * k + j] + p[j * k + i] };
                if w >= 1e-3 {
                    pairs.push((i, j, w));
                    kept += w;
                }
            }
        }
        if kept > 0.0 {
            pairs.iter_mut().for_each(|x| x.2 /= kept);
        }
        out[t] = pairs;
        if t == 0 {
            break;
        }
        // beta_{t-1} = T (e_t * beta_t); the transition is symmetric.
        emit(t, &mut e);
        gamma.iter_mut().zip(beta.iter().zip(&e)).for_each(|(g, (b, e))| *g = b * e);
        step(&gamma, rho(t), &mut beta);
        normalise(&mut beta);
    }
    out
}

#[cfg(test)]
mod lift_tests {
    use super::*;

    /// A stretch across two blocks of a chain (100 more from 10.000 on) moves in pieces; the
    /// short piece that falls in no block is left out.
    #[test]
    fn stretches_move_in_pieces() {
        let map = |c: u8, p: u32| -> Option<(u8, u32)> {
            match p {
                0..=9_999 => Some((c, p + 50)),
                10_000..=10_031 => None,
                _ => Some((c, p + 150)),
            }
        };
        let c = Chrom::autosome(1).unwrap();
        let mut out = vec![];
        lift_stretch(&map, c, 1_000, 5_000, &mut out);
        assert_eq!(out, vec![(c, 1_050, 5_050)]);
        out.clear();
        lift_stretch(&map, c, 9_000, 11_000, &mut out);
        let covered: u32 = out.iter().map(|x| x.2 - x.1 + 1).sum();
        assert!(out.iter().all(|x| map(1, x.1 - 50).is_some() || x.1 >= 10_182), "{out:?}");
        assert!(covered > 1_800 && covered < 2_001, "{out:?}");
    }

    /// The mitochondria is not moved with the chain: from GRCh38 it keeps its position (both
    /// on the rCRS; UCSC's chain would give hg19's Yoruba numbering), from GRCh36 it goes
    /// from the Yoruba numbering to the rCRS (the hg18 to hg19 chain would leave it as it is),
    /// and so does a file on GRCh37 with hg19's `chrM` (no chain: it is on GRCh37 already).
    #[test]
    fn mitochondria_to_grch37() {
        use dna_core::mt::Numbering::{Rcrs, Yoruba};
        let c = rusqlite::Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE block(from_chrom INTEGER, from_start INTEGER, size INTEGER, to_chrom INTEGER, to_start INTEGER);
             INSERT INTO block VALUES(25, 317, 2790, 25, 319), (1, 1, 1000, 1, 101);",
        )
        .unwrap();
        let l = dna_db::liftover::Liftover::load(&c).unwrap();
        assert_eq!(to37(Some(&l), Some(Rcrs), 25, 951), Some((25, 951)));
        assert_eq!(to37(Some(&l), Some(Yoruba), 25, 953), Some((25, 951)));
        assert_eq!(to37(Some(&l), Some(Yoruba), 25, 310), None);
        assert_eq!(to37(Some(&l), Some(Rcrs), 1, 500), Some((1, 600)));
        // GRCh37 with hg19's `chrM` (m.663 at 665, m.951 at 953), and with GRCh37's `MT`.
        assert_eq!(to37(None, Some(Yoruba), 25, 953), Some((25, 951)));
        assert_eq!(to37(None, Some(Yoruba), 25, 665), Some((25, 663)));
        assert_eq!(to37(None, Some(Rcrs), 25, 951), Some((25, 951)));
        assert_eq!(to37(None, Some(Yoruba), 1, 500), Some((1, 500)));
        // Numbering unknown: the mitochondria is left out.
        assert_eq!(to37(None, None, 25, 951), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_sorted_and_merged() {
        let mut s: Sites = [(1, 300), (1, 100), (2, 5), (1, 300)].into_iter().collect();
        assert_eq!(s.on(1), &[100, 300]);
        s.extend([(1, 200), (3, 7)]);
        assert_eq!(s.on(1), &[100, 200, 300]);
        assert!(s.contains(3, 7) && !s.contains(3, 8) && s.on(9).is_empty());
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn dosage_and_strand() {
        // ref A(0) alt G(2)
        assert_eq!(dosage(0, 2, 0, 2), Some(1));
        assert_eq!(dosage(2, 2, 0, 2), Some(2));
        // Other strand: T/C is A/G complemented.
        assert_eq!(dosage(3, 1, 0, 2), Some(1));
        // A/T pair: no strand guessing.
        assert_eq!(dosage(0, 0, 0, 3), Some(0));
        assert_eq!(dosage(1, 1, 0, 3), None);
    }

    #[test]
    fn hmm_follows_the_matching_pair() {
        // Four haplotypes, 6 markers. The genotype is hap0 + hap2 everywhere.
        let haps = [[0u8, 1, 0, 1, 1, 0], [1, 1, 1, 0, 0, 1], [1, 0, 0, 1, 0, 0], [0, 0, 1, 1, 1, 1]];
        let hm: Vec<Vec<u8>> = (0..6).map(|t| haps.iter().map(|h| h[t]).collect()).collect();
        let win: Vec<(usize, u8)> = (0..6).map(|t| (t, haps[0][t] + haps[2][t])).collect();
        let pos: Vec<u32> = (0..6).map(|t| 1000 + t as u32 * 100).collect();
        let post = forward_backward(&hm, &win, &pos, 4);
        for p in &post {
            let best = p.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
            assert_eq!((best.0, best.1), (0, 2));
            assert!(best.2 > 0.9);
        }
    }
}
