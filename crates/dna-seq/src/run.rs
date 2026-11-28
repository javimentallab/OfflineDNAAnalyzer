//! Genotyping an alignment at a set of positions: regions read in parallel with the index
//! (or the whole file in order without it), the bases piled up at the positions, the sex
//! deduced from the depth of X and Y, and the calls.

use crate::call::{CallOptions, Evidence};
use crate::pileup::Pileup;
use crate::rcrs;
use crate::sites::{Site, SiteSet};
use crate::source::{AlignmentFile, map_io};
use crate::SeqError;
use dna_core::{Build, Chrom, Genotype, Sex, Variant};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub struct RunOptions {
    pub call: CallOptions,
    /// Reading threads (each with its own file handle).
    pub threads: usize,
    /// A region holds at most this many positions…
    pub region_sites: usize,
    /// …spans at most this many bases…
    pub region_span: u32,
    /// …and is cut where two positions are farther apart than this, so the index skips
    /// the reads in between.
    pub region_gap: u32,
}

impl Default for RunOptions {
    fn default() -> Self {
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
        RunOptions { call: CallOptions::default(), threads, region_sites: 50_000, region_span: 5_000_000, region_gap: 200_000 }
    }
}

/// Depth over a stretch of a chromosome, at the positions genotyped there.
#[derive(Clone, Debug, Serialize)]
pub struct RegionDepth {
    pub chrom: String,
    pub start: u32,
    pub end: u32,
    pub sites: u32,
    /// Positions with at least one usable base.
    pub covered: u32,
    pub called: u32,
    pub mean_depth: f64,
}

/// The same, per chromosome.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ChromDepth {
    pub chrom: String,
    pub sites: u64,
    pub covered: u64,
    pub called: u64,
    pub mean_depth: f64,
}

/// What the reading found: kept with the file so a later analysis (a gene that a chip
/// cannot read) knows where the file has reads and how many.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Coverage {
    pub sites: u64,
    pub covered: u64,
    pub called: u64,
    pub reads_used: u64,
    /// Mean depth at the autosomal positions (0 when the file has none).
    pub mean_depth_autosomes: f64,
    /// Every autosome has reads at most of its positions: a whole genome, not a region.
    pub whole_genome: bool,
    pub by_chromosome: Vec<ChromDepth>,
    pub regions: Vec<RegionDepth>,
    /// Depth of X and Y relative to the autosomes, used for the sex.
    pub x_ratio: Option<f64>,
    pub y_ratio: Option<f64>,
}

pub struct Genotyped {
    pub variants: Vec<Variant>,
    pub sex: Sex,
    pub coverage: Coverage,
}

struct Region {
    chrom: Chrom,
    contig: usize,
    lo: usize,
    hi: usize,
}

enum Done {
    Called(Vec<Variant>),
    /// X and Y wait for the sex.
    Waiting(Vec<Evidence>),
}

struct RegionOut {
    done: Done,
    depth: RegionDepth,
    reads: u64,
    depth_sum: u64,
}

/// PAR1 and PAR2 of X (diploid in men too), per build.
fn in_x_par(build: Build, pos: u32) -> bool {
    match build {
        Build::GRCh38 => (10_001..=2_781_479).contains(&pos) || (155_701_383..=156_030_895).contains(&pos),
        _ => (60_001..=2_699_520).contains(&pos) || (154_931_044..=155_260_560).contains(&pos),
    }
}

/// The same regions on Y: their reads cannot be told apart from X.
fn in_y_par(build: Build, pos: u32) -> bool {
    match build {
        Build::GRCh38 => (10_001..=2_781_479).contains(&pos) || (56_887_903..=57_217_415).contains(&pos),
        _ => (10_001..=2_649_520).contains(&pos) || (59_034_050..=59_363_566).contains(&pos),
    }
}

fn plan(file: &AlignmentFile, sites: &SiteSet, o: &RunOptions) -> Vec<Region> {
    let mut out = Vec::new();
    // Autosomes and the mitochondria first, X and Y last (they wait for the sex).
    let mut chroms: Vec<Chrom> = sites.chromosomes().collect();
    chroms.sort_by_key(|c| (matches!(*c, Chrom::X | Chrom::Y), c.index()));
    for c in chroms {
        let Some((ci, _)) = file.contig(c) else { continue };
        let s = sites.on(c);
        let mut lo = 0;
        while lo < s.len() {
            let mut hi = lo + 1;
            while hi < s.len()
                && hi - lo < o.region_sites
                && s[hi].pos - s[lo].pos < o.region_span
                && s[hi].pos - s[hi - 1].pos < o.region_gap
            {
                hi += 1;
            }
            out.push(Region { chrom: c, contig: ci, lo, hi });
            lo = hi;
        }
    }
    out
}

fn to_variant(chrom: Chrom, s: &Site, genotype: Genotype, ref_base: Option<u8>) -> Variant {
    let r = if s.reference != 0 { Some(s.reference) } else { ref_base.filter(|b| matches!(b, b'A' | b'C' | b'G' | b'T')) };
    Variant {
        chrom,
        pos: s.pos,
        rsid: (s.rsid != 0).then_some(s.rsid),
        reference: r.map(|b| (b as char).to_string().into_boxed_str()),
        genotype,
        imputed: None,
    }
}

/// Calls of the positions of an autosome or the mitochondria.
fn call_now(chrom: Chrom, sites: &[Site], ev: &[Evidence], o: &CallOptions, refseq: &dyn Fn(u32) -> Option<u8>) -> (Vec<Variant>, u32) {
    let mut out = Vec::new();
    let mut called = 0;
    for (s, e) in sites.iter().zip(ev) {
        if e.depth() == 0 {
            continue;
        }
        let gt = if chrom == Chrom::MT { e.call_mt(o) } else { e.call_diploid(mask(s, refseq), o) };
        if gt.is_called() {
            called += 1;
        }
        out.push(to_variant(chrom, s, gt, refseq(s.pos)));
    }
    (out, called)
}

/// Alleles allowed at a position: the databases', with the reference base of the file's
/// FASTA when it is known.
fn mask(s: &Site, refseq: &dyn Fn(u32) -> Option<u8>) -> u8 {
    let mut m = s.alleles;
    if m.count_ones() >= 2 {
        return m;
    }
    if let Some(r) = refseq(s.pos) {
        m |= crate::sites::base_bit(r);
    }
    // One known allele only: say nothing (all ten genotypes are compared).
    if m.count_ones() >= 2 { m } else { 0 }
}

/// Genotype the file at `sites` (the mitochondria is always read whole).
pub fn genotype(
    file: &AlignmentFile,
    sites: &SiteSet,
    o: &RunOptions,
    progress: &(dyn Fn(u64, u64) + Sync),
    cancel: &(dyn Fn() -> bool + Sync),
) -> Result<Genotyped, SeqError> {
    let build = file.build();
    let mut sites = sites.clone();
    // The whole mitochondria, numbered as in the file (rCRS, or the old Yoruba sequence of
    // hg19 `chrM`, which `Genome::mt` tells from the header and the bases read, for every
    // section).
    if let Some((_, mt)) = file.contig(Chrom::MT) {
        let rcrs_numbering = mt.length as usize == rcrs::RCRS_LEN;
        if !rcrs_numbering {
            sites.remove(Chrom::MT);
        }
        sites.add_all(Chrom::MT, mt.length as u32, |p| if rcrs_numbering { rcrs::base(p) } else { None });
        sites.finish();
    }
    if sites.is_empty() {
        return Err(SeqError::NoSites);
    }
    let regions = if file.is_indexed() {
        plan(file, &sites, o)
    } else {
        plan(file, &sites, &RunOptions { region_sites: usize::MAX, region_span: u32::MAX, region_gap: u32::MAX, ..o.clone() })
    };
    let total: u64 = regions.iter().map(|r| (r.hi - r.lo) as u64).sum();
    let done_sites = AtomicU64::new(0);
    let results: Mutex<Vec<Option<RegionOut>>> = Mutex::new((0..regions.len()).map(|_| None).collect());
    let failed: Mutex<Option<SeqError>> = Mutex::new(None);
    let stop = AtomicBool::new(false);
    let reads_used = AtomicU64::new(0);

    if file.is_indexed() {
        let next = AtomicUsize::new(0);
        // CRAM: one chromosome of reference is kept in memory at a time; when every region
        // of a chromosome is done, it is let go.
        let left: Vec<AtomicUsize> = (0..file.contigs.len()).map(|ci| AtomicUsize::new(regions.iter().filter(|r| r.contig == ci).count())).collect();
        let threads = o.threads.max(1).min(regions.len().max(1));
        std::thread::scope(|sc| {
            for _ in 0..threads {
                sc.spawn(|| {
                    let mut rr = match file.reader() {
                        Ok(r) => r,
                        Err(e) => {
                            failed.lock().unwrap().get_or_insert(e);
                            stop.store(true, Ordering::Relaxed);
                            return;
                        }
                    };
                    loop {
                        if stop.load(Ordering::Relaxed) {
                            return;
                        }
                        if cancel() {
                            failed.lock().unwrap().get_or_insert(SeqError::Cancelled);
                            stop.store(true, Ordering::Relaxed);
                            return;
                        }
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some(reg) = regions.get(k) else { return };
                        let s = &sites.on(reg.chrom)[reg.lo..reg.hi];
                        let contig = &file.contigs[reg.contig];
                        let mut p = Pileup::new(s);
                        let mut n = 0u64;
                        let r = file.for_each_in(&mut rr, &contig.name, s[0].pos, s[s.len() - 1].pos, &mut |read| {
                            p.add(read, &o.call);
                            n += 1;
                            !(n.is_multiple_of(20_000) && (cancel() || stop.load(Ordering::Relaxed)))
                        });
                        if let Err(e) = r {
                            failed.lock().unwrap().get_or_insert(map_io(e));
                            stop.store(true, Ordering::Relaxed);
                            return;
                        }
                        let refseq = file.reference_sequence(&contig.name);
                        let out = finish_region(file, reg.chrom, s, p, &o.call, refseq.as_deref());
                        reads_used.fetch_add(out.reads, Ordering::Relaxed);
                        results.lock().unwrap()[k] = Some(out);
                        if left[reg.contig].fetch_sub(1, Ordering::AcqRel) == 1 {
                            file.forget_reference();
                        }
                        let d = done_sites.fetch_add(s.len() as u64, Ordering::Relaxed) + s.len() as u64;
                        progress(d, total);
                    }
                });
            }
        });
    } else {
        // Without an index: the whole file once, in order (one region per chromosome).
        if !file.sorted {
            return Err(SeqError::NotSorted);
        }
        let mut region_of: Vec<Option<usize>> = vec![None; file.contigs.len()];
        for (k, r) in regions.iter().enumerate() {
            region_of[r.contig] = Some(k);
        }
        let mut cur: Option<(usize, Pileup)> = None;
        // The chromosome of the last read, also when no position is asked on it (chrUn_*,
        // hs37d5): its next read must not look like a chromosome seen before.
        let mut cur_contig: Option<usize> = None;
        let mut seen = vec![false; file.contigs.len()];
        let mut last: Option<(usize, u32)> = None;
        let mut unsorted = false;
        let finish = |cur: &mut Option<(usize, Pileup)>| {
            if let Some((k, p)) = cur.take() {
                let reg = &regions[k];
                let refseq = file.reference_sequence(&file.contigs[reg.contig].name);
                let s = p.sites;
                let out = finish_region(file, reg.chrom, s, p, &o.call, refseq.as_deref());
                reads_used.fetch_add(out.reads, Ordering::Relaxed);
                let d = done_sites.fetch_add(s.len() as u64, Ordering::Relaxed) + s.len() as u64;
                results.lock().unwrap()[k] = Some(out);
                progress(d, total);
            }
        };
        let mut n = 0u64;
        let r = file.for_each_all(
            &mut |ci, read| {
                n += 1;
                if n.is_multiple_of(20_000) && cancel() {
                    return false;
                }
                if read.skip || read.start == 0 {
                    return true;
                }
                if let Some((lc, lp)) = last
                    && (ci < lc || (ci == lc && read.start < lp))
                {
                    unsorted = true;
                    return false;
                }
                last = Some((ci, read.start));
                if cur_contig != Some(ci) {
                    cur_contig = Some(ci);
                    finish(&mut cur);
                    if seen.get(ci).copied().unwrap_or(true) {
                        // A chromosome seen before: the file is not in order.
                        unsorted = true;
                        return false;
                    }
                    seen[ci] = true;
                    if let Some(k) = region_of[ci] {
                        let reg = &regions[k];
                        cur = Some((k, Pileup::new(&sites.on(reg.chrom)[reg.lo..reg.hi])));
                    }
                }
                if let Some((_, p)) = cur.as_mut() {
                    p.add(read, &o.call);
                }
                true
            },
            &mut |_| {},
        );
        finish(&mut cur);
        if let Err(e) = r {
            return Err(map_io(e));
        }
        if unsorted {
            return Err(SeqError::NotSorted);
        }
        if cancel() {
            return Err(SeqError::Cancelled);
        }
    }
    if let Some(e) = failed.into_inner().unwrap() {
        return Err(e);
    }

    // The sex, from the depth of X and Y relative to the autosomes.
    let results: Vec<Option<RegionOut>> = results.into_inner().unwrap();
    let (mut auto_sum, mut auto_sites) = (0u64, 0u64);
    let (mut x_sum, mut x_sites) = (0u64, 0u64);
    let (mut y_sum, mut y_sites) = (0u64, 0u64);
    for (reg, out) in regions.iter().zip(&results) {
        let Some(out) = out else { continue };
        let s = &sites.on(reg.chrom)[reg.lo..reg.hi];
        match reg.chrom {
            c if c.is_autosome() => {
                auto_sum += out.depth_sum;
                auto_sites += s.len() as u64;
            }
            Chrom::X | Chrom::Y => {
                if let Done::Waiting(ev) = &out.done {
                    for (st, e) in s.iter().zip(ev) {
                        let par = if reg.chrom == Chrom::X { in_x_par(build, st.pos) } else { in_y_par(build, st.pos) };
                        if par {
                            continue;
                        }
                        if reg.chrom == Chrom::X {
                            x_sum += e.depth() as u64;
                            x_sites += 1;
                        } else {
                            y_sum += e.depth() as u64;
                            y_sites += 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let auto_mean = if auto_sites > 0 { auto_sum as f64 / auto_sites as f64 } else { 0.0 };
    let x_ratio = (auto_mean > 0.5 && x_sites >= 100).then(|| x_sum as f64 / x_sites as f64 / auto_mean);
    let y_ratio = (auto_mean > 0.5 && y_sites >= 20).then(|| y_sum as f64 / y_sites as f64 / auto_mean);
    let sex = match (x_ratio, y_ratio) {
        (Some(x), Some(y)) if x < 0.75 && y > 0.15 => Sex::Male,
        (Some(x), y) if x > 0.8 && y.is_none_or(|y| y < 0.08) => Sex::Female,
        (None, Some(y)) if y > 0.25 => Sex::Male,
        _ => Sex::Unknown,
    };

    // Calls of X and Y now that the sex is known, and the depth report.
    let mut variants: Vec<Variant> = Vec::new();
    let mut cov = Coverage { reads_used: reads_used.load(Ordering::Relaxed), x_ratio, y_ratio, mean_depth_autosomes: auto_mean, ..Default::default() };
    let mut per: Vec<ChromDepth> = Vec::new();
    for (reg, out) in regions.iter().zip(results) {
        let Some(mut out) = out else { continue };
        let s = &sites.on(reg.chrom)[reg.lo..reg.hi];
        match out.done {
            Done::Called(v) => variants.extend(v),
            Done::Waiting(ev) => {
                let mut called = 0;
                let refseq = file.reference_sequence(&file.contigs[reg.contig].name);
                let rb = |p: u32| refseq.as_deref().and_then(|q| file.reference_base(q, p));
                for (st, e) in s.iter().zip(&ev) {
                    if e.depth() == 0 {
                        continue;
                    }
                    let gt = match reg.chrom {
                        Chrom::Y if sex == Sex::Female || in_y_par(build, st.pos) => continue,
                        Chrom::Y => e.call_haploid(&o.call),
                        _ if sex == Sex::Male && !in_x_par(build, st.pos) => e.call_haploid(&o.call),
                        _ => e.call_diploid(mask(st, &rb), &o.call),
                    };
                    if gt.is_called() {
                        called += 1;
                    }
                    variants.push(to_variant(reg.chrom, st, gt, rb(st.pos)));
                }
                out.depth.called = called;
            }
        }
        let name = reg.chrom.to_string();
        match per.last_mut() {
            Some(c) if c.chrom == name => {
                c.sites += out.depth.sites as u64;
                c.covered += out.depth.covered as u64;
                c.called += out.depth.called as u64;
                c.mean_depth += out.depth_sum as f64;
            }
            _ => per.push(ChromDepth {
                chrom: name,
                sites: out.depth.sites as u64,
                covered: out.depth.covered as u64,
                called: out.depth.called as u64,
                mean_depth: out.depth_sum as f64,
            }),
        }
        cov.regions.push(out.depth);
    }
    for c in &mut per {
        c.mean_depth = if c.sites > 0 { c.mean_depth / c.sites as f64 } else { 0.0 };
        cov.sites += c.sites;
        cov.covered += c.covered;
        cov.called += c.called;
    }
    cov.whole_genome = (1..=22u8).all(|n| per.iter().any(|c| c.chrom == n.to_string() && c.sites > 0 && c.covered as f64 / c.sites as f64 > 0.8));
    cov.by_chromosome = per;
    variants.sort_by_key(|v| (v.chrom, v.pos));
    Ok(Genotyped { variants, sex, coverage: cov })
}

fn finish_region(file: &AlignmentFile, chrom: Chrom, s: &[Site], p: Pileup, o: &CallOptions, refseq: Option<&noodles_fasta::record::Sequence>) -> RegionOut {
    let reads = p.reads;
    let ev = p.evidence;
    let covered = ev.iter().filter(|e| e.depth() > 0).count() as u32;
    let depth_sum: u64 = ev.iter().map(|e| e.depth() as u64).sum();
    let rb = |pos: u32| refseq.and_then(|q| file.reference_base(q, pos));
    let mut depth = RegionDepth {
        chrom: chrom.to_string(),
        start: s[0].pos,
        end: s[s.len() - 1].pos,
        sites: s.len() as u32,
        covered,
        called: 0,
        mean_depth: depth_sum as f64 / s.len() as f64,
    };
    let done = if matches!(chrom, Chrom::X | Chrom::Y) {
        Done::Waiting(ev)
    } else {
        let (v, called) = call_now(chrom, s, &ev, o, &rb);
        depth.called = called;
        Done::Called(v)
    };
    RegionOut { done, depth, reads, depth_sum }
}
