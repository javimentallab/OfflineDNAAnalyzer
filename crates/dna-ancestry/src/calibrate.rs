//! Developer tool: how often is a component of the ancestry analysis right?
//!
//! The reliability levels of the components (`component_reliability`) were set by reasoning;
//! this module measures them. It takes people out of a reference whose true origin is known,
//! reads them only at the positions of a chip (a 23andMe file), analyses them against the
//! rest, and writes one line per component found: its share, its interval, the positions
//! used, the people behind it, and the share it truly has. `tools/ancestry/calibrate_report.py`
//! turns the lines into tables and thresholds (see `docs/ancestry-calibration.md`).
//!
//! The true share is known in two kinds of case:
//! - `real`: a person of a population of the reference, taken out of it; the truth is 100 %
//!   of the component of that population (and 0 % of the others: a Spaniard with some North
//!   African ancestry counts as wrong for the African component, which makes the measure
//!   stricter than it could be).
//! - `mixed`: two such people mixed as a recent admixture would, tract by tract (20 Mb tracts
//!   of each haplotype from one parent, one allele of the parent drawn at each position), in a
//!   proportion of 50, 25, 10 or 5 %; the truth is the share of positions drawn from each
//!   parent.
//!
//! Positions are also thinned at random (`Options::keep`), to see how the number of positions
//! changes how often a component is right.
//!
//! How each reference gives its people:
//! - 1000 Genomes: real people (their genotypes in the phased panel), taken out of the counts.
//! - HGDP and SGDP keep only counts per population: a person is drawn from the counts of the
//!   population (two alleles without replacement at each position, independently) and taken
//!   out of them. It has no structure of its own, so these two are a little more favourable
//!   than a real person would be.
//! - AADR Human Origins and Estonian Biocentre: real people, through `analyse_dataset` with
//!   every test person left out.
use crate::{analyse_with_specs, complement, ebc, ho, refs, CompSpec, Gathered, KgPeople, PopMeta, RefReport, UserSites, MIN_MAF, SPACING};
use dna_db::aadr_ho::{genotype, Ho};
use dna_db::ancref;
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Bases of one tract of the simulated admixture.
const TRACT: u32 = 20_000_000;

/// One component (or country) found in one analysis, with the truth.
#[derive(Clone, Debug)]
pub struct Reading {
    pub base: &'static str,
    /// `real` or `mixed`.
    pub kind: &'static str,
    /// `component` or `country`.
    pub level: &'static str,
    pub case: String,
    pub code: String,
    pub share: f64,
    pub se: f64,
    pub low: f64,
    pub high: f64,
    pub samples: u32,
    pub sites: usize,
    /// The share it truly has in the case.
    pub truth: f64,
    /// Fraction of the positions kept of those the chip reads.
    pub keep: f64,
    /// Share of the smaller parent (0 for a real person).
    pub minor: f64,
    /// Broad area of the component, and the share it and its neighbours of that area have in
    /// the analysis and truly have.
    pub continent: &'static str,
    pub cont_share: f64,
    pub cont_truth: f64,
}

impl Reading {
    pub fn csv_header() -> &'static str {
        "base,kind,level,case,code,share,se,low,high,samples,sites,truth,keep,minor,continent,cont_share,cont_truth"
    }

    pub fn csv(&self) -> String {
        format!(
            "{},{},{},{},{},{:.5},{:.5},{:.5},{:.5},{},{},{:.5},{:.3},{:.2},{},{:.5},{:.5}",
            self.base, self.kind, self.level, self.case, self.code, self.share, self.se, self.low, self.high, self.samples, self.sites, self.truth, self.keep, self.minor, self.continent, self.cont_share, self.cont_truth
        )
    }
}

/// How many cases, and how.
#[derive(Clone, Debug)]
pub struct Options {
    /// Real people per component.
    pub per_group: usize,
    /// Mixed cases.
    pub mixed: usize,
    pub seed: u64,
    pub threads: usize,
    /// Fractions of the chip's positions kept, with their weights.
    pub keep: Vec<(f64, f64)>,
    /// Shares of the smaller parent, with their weights.
    pub minor: Vec<(f64, f64)>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            per_group: 4,
            mixed: 80,
            seed: 1,
            threads: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8),
            keep: vec![(1.0, 0.40), (0.5, 0.2), (0.2, 0.18), (0.08, 0.14), (0.03, 0.08)],
            minor: vec![(0.5, 1.0), (0.25, 2.0), (0.10, 2.0), (0.05, 1.0)],
        }
    }
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn pick<T: Copy>(&mut self, list: &[(T, f64)]) -> T {
        let total: f64 = list.iter().map(|x| x.1).sum();
        let mut r = self.f() * total;
        for (v, w) in list {
            if r < *w {
                return *v;
            }
            r -= w;
        }
        list.last().unwrap().0
    }
}

/// Positions of the chip per autosome (index chromosome - 1), sorted.
fn chip_positions(user: &UserSites) -> Vec<Vec<u32>> {
    (1..=22u8).map(|c| user.get(&c).map(|v| v.iter().map(|x| x.0).collect()).unwrap_or_default()).collect()
}

/// Chip positions that a reference has, one at least `SPACING` bases from the previous one.
fn choose(positions: &[u32], find: impl Fn(u32) -> Option<usize>) -> Vec<(u32, usize)> {
    let mut out = Vec::new();
    let mut last: Option<u32> = None;
    for &p in positions {
        if last.is_some_and(|l| p < l + SPACING) {
            continue;
        }
        if let Some(k) = find(p) {
            out.push((p, k));
            last = Some(p);
        }
    }
    out
}

/// A held-out person: its population, its component and its copies of the alternative allele
/// at every position.
struct Part {
    pop: usize,
    comp: usize,
    geno: Vec<u8>,
}

/// One analysis to make: a person or a mixture of two, and how many positions to keep.
struct Case {
    label: String,
    kind: &'static str,
    parts: Vec<Part>,
    weights: Vec<f64>,
    keep: f64,
}

/// A reference ready to analyse people against: its counts at the chip's positions.
struct Bank {
    id: &'static str,
    tab: &'static str,
    specs: Vec<CompSpec>,
    comp_of: Vec<Option<usize>>,
    pops: Vec<PopMeta>,
    data: Gathered,
    pos: Vec<u32>,
    free: Option<(&'static str, &'static [&'static str])>,
    n_mixed: usize,
}

fn pop_clone(p: &PopMeta, samples: u32) -> PopMeta {
    PopMeta { code: p.code.clone(), region: p.region.clone(), continent: p.continent, lat: p.lat, lon: p.lon, samples, mixed: p.mixed }
}

/// Mix the parts as a recent admixture would; returns the genotype and, per position, the
/// part each haplotype comes from.
fn mix(parts: &[Part], weights: &[f64], chrom: &[u8], pos: &[u32], rng: &mut Rng) -> (Vec<u8>, [Vec<u8>; 2]) {
    let m = chrom.len();
    if parts.len() == 1 {
        return (parts[0].geno.clone(), [vec![0; m], vec![0; m]]);
    }
    let pairs: Vec<(usize, f64)> = weights.iter().copied().enumerate().collect();
    let mut tract: HashMap<(usize, u8, u32), usize> = HashMap::new();
    let mut you = vec![0u8; m];
    let mut src = [vec![0u8; m], vec![0u8; m]];
    for j in 0..m {
        for h in 0..2 {
            let key = (h, chrom[j], pos[j] / TRACT);
            let s = *tract.entry(key).or_insert_with(|| rng.pick(&pairs));
            src[h][j] = s as u8;
            let d = parts[s].geno[j];
            if d == 2 || (d == 1 && rng.f() < 0.5) {
                you[j] += 1;
            }
        }
    }
    (you, src)
}

fn run_case(bank: &Bank, c: &Case, threads: usize, rng: &mut Rng, out: &mut dyn FnMut(&Reading)) -> io::Result<()> {
    let np = bank.pops.len();
    let m = bank.data.len();
    let (you_all, src) = mix(&c.parts, &c.weights, &bank.data.chrom, &bank.pos, rng);
    let keep: Vec<usize> = (0..m).filter(|_| c.keep >= 1.0 || rng.f() < c.keep).collect();
    if keep.len() < 200 {
        return Ok(());
    }
    // The reference without these people, at the positions kept.
    let n_mixed = bank.n_mixed;
    let mut g = Gathered::default();
    for &j in &keep {
        g.chrom.push(bank.data.chrom[j]);
        g.you.push(you_all[j]);
        g.deduced.push(false);
        let mut alt: Vec<u16> = bank.data.alt[j * np..(j + 1) * np].to_vec();
        let mut called: Vec<u16> = bank.data.called[j * np..(j + 1) * np].to_vec();
        for p in &c.parts {
            alt[p.pop] = alt[p.pop].saturating_sub(p.geno[j] as u16);
            called[p.pop] = called[p.pop].saturating_sub(2);
        }
        g.alt.extend(alt);
        g.called.extend(called);
        if n_mixed > 0 {
            g.mixed.extend_from_slice(&bank.data.mixed[j * n_mixed..(j + 1) * n_mixed]);
        }
    }
    let mut samples: Vec<u32> = bank.pops.iter().map(|p| p.samples).collect();
    for p in &c.parts {
        samples[p.pop] = samples[p.pop].saturating_sub(1);
    }
    let pops: Vec<PopMeta> = bank.pops.iter().zip(&samples).map(|(p, &s)| pop_clone(p, s)).collect();
    let (report, _) = analyse_with_specs(bank.id, bank.tab, String::new(), &bank.specs, &bank.comp_of, &pops, &g, bank.free, threads, false, &crate::Cancel::default());
    // The share each component truly has, over the positions kept.
    let mut truth = vec![0.0; bank.specs.len()];
    for &j in &keep {
        for h in 0..2 {
            truth[c.parts[src[h][j] as usize].comp] += 0.5 / keep.len() as f64;
        }
    }
    let minor = if c.parts.len() > 1 { c.weights.iter().copied().fold(1.0, f64::min) } else { 0.0 };
    emit(&report, bank.id, c, &|code: &str| bank.specs.iter().position(|s| s.code == code).map(|i| truth[i]).unwrap_or(0.0), None, g.len(), c.keep, minor, out);
    Ok(())
}

/// Write a reading for every component (and country) with 0.5 % or more.
#[allow(clippy::too_many_arguments)]
fn emit(r: &RefReport, base: &'static str, c: &Case, truth: &dyn Fn(&str) -> f64, country_truth: Option<&dyn Fn(&str) -> f64>, sites: usize, keep: f64, minor: f64, out: &mut dyn FnMut(&Reading)) {
    let cont = |list: &[(&str, &'static str, f64)], continent: &str, truth: &dyn Fn(&str) -> f64| -> (f64, f64) {
        let (s, t) = list.iter().filter(|x| x.1 == continent).fold((0.0, 0.0), |(s, t), x| (s + x.2, t + truth(x.0)));
        (s, t)
    };
    let comps: Vec<(&str, &'static str, f64)> = r.components.iter().map(|x| (x.code.as_str(), x.continent, x.share)).collect();
    for x in r.components.iter().filter(|x| x.share >= 0.005) {
        let (cs, ct) = cont(&comps, x.continent, truth);
        out(&Reading { base, kind: c.kind, level: "component", case: c.label.clone(), code: x.code.clone(), share: x.share, se: x.se, low: x.low, high: x.high, samples: x.samples, sites, truth: truth(&x.code), keep, minor, continent: x.continent, cont_share: cs, cont_truth: ct });
    }
    if let (Some(cs), Some(ct)) = (&r.countries, country_truth) {
        let list: Vec<(&str, &'static str, f64)> = cs.iter().map(|x| (x.code.as_str(), x.continent, x.share)).collect();
        for x in cs.iter().filter(|x| x.share >= 0.005) {
            let (s2, t2) = cont(&list, x.continent, ct);
            out(&Reading { base, kind: c.kind, level: "country", case: c.label.clone(), code: x.code.clone(), share: x.share, se: x.se, low: x.low, high: x.high, samples: x.samples, sites, truth: ct(&x.code), keep, minor, continent: x.continent, cont_share: s2, cont_truth: t2 });
        }
    }
}

/// Cases from a list of people: `per_group` real ones of each component and `mixed` mixtures
/// of two people of different components.
fn make_cases(people: &[Part], opts: &Options, comps_of: &[Vec<usize>], rng: &mut Rng, names: &[String]) -> Vec<Case> {
    let mut cases = Vec::new();
    let part = |i: usize| Part { pop: people[i].pop, comp: people[i].comp, geno: people[i].geno.clone() };
    for (k, list) in comps_of.iter().enumerate() {
        for _ in 0..opts.per_group.min(list.len()) {
            let i = list[rng.below(list.len())];
            cases.push(Case { label: format!("{}#{}", names[k], i), kind: "real", parts: vec![part(i)], weights: vec![1.0], keep: rng.pick(&opts.keep) });
        }
    }
    let usable: Vec<usize> = (0..comps_of.len()).filter(|&k| !comps_of[k].is_empty()).collect();
    for _ in 0..opts.mixed {
        if usable.len() < 2 {
            break;
        }
        let a = usable[rng.below(usable.len())];
        let b = loop {
            let b = usable[rng.below(usable.len())];
            if b != a {
                break b;
            }
        };
        let (ia, ib) = (comps_of[a][rng.below(comps_of[a].len())], comps_of[b][rng.below(comps_of[b].len())]);
        if people[ia].pop == people[ib].pop {
            continue;
        }
        let minor = rng.pick(&opts.minor);
        cases.push(Case { label: format!("{}+{}#{}+{}", names[a], names[b], ia, ib), kind: "mixed", parts: vec![part(ia), part(ib)], weights: vec![1.0 - minor, minor], keep: rng.pick(&opts.keep) });
    }
    cases
}

/// Run the cases over a bank, in an order that does not depend on the component.
fn run_all(bank: &Bank, cases: Vec<Case>, opts: &Options, rng: &mut Rng, out: &mut dyn FnMut(&Reading)) -> io::Result<()> {
    let n = cases.len();
    for (i, c) in cases.iter().enumerate() {
        let t = std::time::Instant::now();
        run_case(bank, c, opts.threads, rng, out)?;
        eprintln!("[{}] {}/{} {} {} keep {:.2} ({:.1}s)", bank.id, i + 1, n, c.kind, c.label, c.keep, t.elapsed().as_secs_f64());
    }
    Ok(())
}

/// Thread pool over the 22 autosomes: results in chromosome order.
fn per_autosome<T: Send>(threads: usize, job: impl Fn(u8) -> io::Result<T> + Sync) -> io::Result<Vec<T>> {
    let next = AtomicUsize::new(0);
    let mut parts: Vec<(u8, io::Result<T>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::SeqCst);
                        if i >= 22 {
                            break;
                        }
                        mine.push((i as u8 + 1, job(i as u8 + 1)));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("calibration thread")).collect()
    });
    parts.sort_by_key(|p| p.0);
    parts.into_iter().map(|p| p.1).collect()
}

fn chrom_vec(per: &[(Gathered, Vec<u32>)]) -> (Gathered, Vec<u32>) {
    let mut all = Gathered::default();
    let mut pos = Vec::new();
    for (g, p) in per {
        let g = Gathered { chrom: g.chrom.clone(), you: g.you.clone(), deduced: g.deduced.clone(), alt: g.alt.clone(), called: g.called.clone(), mixed: g.mixed.clone() };
        all.append(g);
        pos.extend_from_slice(p);
    }
    (all, pos)
}

/// 1000 Genomes: real people.
pub fn kg(store: &Store, chip: &UserSites, opts: &Options, out: &mut dyn FnMut(&Reading)) -> io::Result<()> {
    if !store.is_current("imputation_panel") {
        return Err(io::Error::other("the imputation panel is not installed"));
    }
    let dir = store.panel_dir("imputation_panel");
    let codes: Vec<&str> = refs::KG_PLACES.iter().map(|p| p.0).collect();
    let list = refs::kg_people();
    let people = KgPeople {
        pop: list.iter().map(|c| codes.iter().position(|x| x == c).expect("known population")).collect(),
        mixed: list.iter().map(|c| refs::KG_MIXED.contains(c)).collect(),
    };
    let mut rng = Rng::new(opts.seed);
    let comp_of_pop: Vec<Option<usize>> = codes.iter().map(|c| refs::KG.iter().position(|d| d.pops.contains(c))).collect();
    // People to test: of each component with unmixed populations.
    let mut testers: Vec<usize> = Vec::new();
    let mut by_comp: Vec<Vec<usize>> = vec![Vec::new(); refs::KG.len()];
    for (k, d) in refs::KG.iter().enumerate() {
        let pool: Vec<usize> = (0..list.len()).filter(|&i| d.pops.contains(&list[i])).collect();
        if pool.is_empty() {
            continue;
        }
        let want = (opts.per_group + 3).min(pool.len());
        let mut chosen: HashSet<usize> = HashSet::new();
        while chosen.len() < want {
            chosen.insert(pool[rng.below(pool.len())]);
        }
        let mut chosen: Vec<usize> = chosen.into_iter().collect();
        chosen.sort_unstable();
        for i in chosen {
            by_comp[k].push(testers.len());
            testers.push(i);
        }
    }
    let positions = chip_positions(chip);
    let n_pops = codes.len();
    let per = per_autosome(opts.threads, |chrom| {
        let mut out = Gathered::default();
        let mut pos_out = Vec::new();
        let mut tg: Vec<Vec<u8>> = vec![Vec::new(); testers.len()];
        if !Panel::path(&dir, chrom).exists() {
            return Ok((out, pos_out, tg));
        }
        let mut panel = Panel::open(&dir, chrom)?;
        if panel.n_haps != 2 * people.pop.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "the imputation panel does not have the 2,504 people of 1000 Genomes"));
        }
        let chosen = {
            let sites = &panel.sites;
            choose(&positions[chrom as usize - 1], |pos| {
                let k = sites.partition_point(|s| s.pos < pos);
                let s = sites.get(k)?;
                if s.pos != pos || sites.get(k + 1).is_some_and(|x| x.pos == pos) || complement(s.reference) == s.alt || !(MIN_MAF..=1.0 - MIN_MAF).contains(&s.af) {
                    return None;
                }
                Some(k)
            })
        };
        for (pos, k) in chosen {
            let bits = panel.site_bits(k)?;
            let mut alt = vec![0u16; n_pops];
            let mut called = vec![0u16; n_pops];
            for (i, &p) in people.pop.iter().enumerate() {
                let x = bit(bits, 2 * i) as u8 + bit(bits, 2 * i + 1) as u8;
                alt[p] += x as u16;
                called[p] += 2;
                if people.mixed[i] {
                    out.mixed.push(x);
                }
            }
            for (t, &i) in testers.iter().enumerate() {
                tg[t].push(bit(bits, 2 * i) as u8 + bit(bits, 2 * i + 1) as u8);
            }
            out.chrom.push(chrom);
            out.you.push(0);
            out.deduced.push(false);
            out.alt.extend(alt);
            out.called.extend(called);
            pos_out.push(pos);
        }
        Ok((out, pos_out, tg))
    })?;
    let n_testers = testers.len();
    let mut tgeno: Vec<Vec<u8>> = vec![Vec::new(); n_testers];
    let mut chunks = Vec::new();
    for (g, p, tg) in per {
        for (t, v) in tg.into_iter().enumerate() {
            tgeno[t].extend(v);
        }
        chunks.push((g, p));
    }
    let (data, pos) = chrom_vec(&chunks);
    let pops: Vec<PopMeta> = refs::KG_PLACES
        .iter()
        .enumerate()
        .map(|(i, (code, lat, lon, continent))| PopMeta {
            code: code.to_string(),
            region: continent.to_string(),
            continent,
            lat: Some(*lat),
            lon: Some(*lon),
            samples: people.pop.iter().filter(|&&p| p == i).count() as u32,
            mixed: refs::KG_MIXED.contains(code) || ["ASW", "ACB"].contains(code),
        })
        .collect();
    let specs: Vec<CompSpec> = refs::KG.iter().map(|d| CompSpec { code: d.code.to_string(), continent: d.continent, pops: d.pops.iter().map(|s| s.to_string()).collect(), country: None, kind: None, world_region: None, place: None }).collect();
    let n_mixed = pops.iter().filter(|p| refs::KG_MIXED.contains(&p.code.as_str())).map(|p| p.samples as usize).sum();
    let bank = Bank { id: "imputation_panel", tab: "kg", specs, comp_of: comp_of_pop, pops, data, pos, free: Some((refs::KG_FREE, refs::KG_MIXED)), n_mixed };
    eprintln!("1000 Genomes: {} positions, {} test people", bank.data.len(), n_testers);
    let parts: Vec<Part> = testers
        .iter()
        .enumerate()
        .map(|(t, &i)| Part { pop: people.pop[i], comp: comp_of_pop_of(&bank, people.pop[i]), geno: tgeno[t].clone() })
        .collect();
    let names: Vec<String> = refs::KG.iter().map(|d| d.code.to_string()).collect();
    let cases = make_cases(&parts, opts, &by_comp, &mut rng, &names);
    run_all(&bank, cases, opts, &mut rng, out)
}

fn comp_of_pop_of(bank: &Bank, pop: usize) -> usize {
    bank.comp_of[pop].expect("a test person belongs to a component")
}

/// HGDP or SGDP: people drawn from the counts of the populations.
pub fn counts(store: &Store, id: &'static str, chip: &UserSites, opts: &Options, out: &mut dyn FnMut(&Reading)) -> io::Result<()> {
    let (tab, defs): (&'static str, &'static [refs::CompDef]) = match id {
        "hgdp" => ("hgdp", refs::HGDP),
        "sgdp" => ("sgdp", refs::SGDP),
        _ => return Err(io::Error::other("hgdp or sgdp")),
    };
    if !store.is_current(id) {
        return Err(io::Error::other("not installed"));
    }
    let dir = store.panel_dir(id);
    let meta = ancref::read_meta(&dir)?;
    let samples: Vec<u32> = meta.pops.iter().map(|p| p.samples).collect();
    let positions = chip_positions(chip);
    let per = per_autosome(opts.threads, |chrom| {
        let mut out = Gathered::default();
        let mut pos_out = Vec::new();
        if !ancref::chrom_path(&dir, chrom).exists() {
            return Ok((out, pos_out));
        }
        let mut r = ancref::Reader::open(&dir, chrom)?;
        if r.n_pops != samples.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "population list and genotypes do not match"));
        }
        let chosen = {
            let sites = &r.sites;
            choose(&positions[chrom as usize - 1], |pos| {
                let k = sites.partition_point(|s| s.pos < pos);
                sites.get(k).filter(|s| s.pos == pos).map(|_| k)
            })
        };
        for (pos, k) in chosen {
            let (alt, called) = r.counts(k)?;
            out.alt.extend(alt.iter().map(|&x| x as u16));
            match called {
                Some(c) => out.called.extend(c.iter().map(|&x| x as u16)),
                None => out.called.extend(samples.iter().map(|&n| (2 * n) as u16)),
            }
            out.chrom.push(chrom);
            out.you.push(0);
            out.deduced.push(false);
            pos_out.push(pos);
        }
        Ok((out, pos_out))
    })?;
    let (data, pos) = chrom_vec(&per);
    let pops: Vec<PopMeta> = meta
        .pops
        .iter()
        .map(|p| PopMeta {
            code: p.code.clone(),
            region: p.region.clone(),
            continent: defs.iter().find(|d| d.pops.contains(&p.code.as_str())).map(|d| d.continent).unwrap_or_else(|| refs::continent_of_region(&p.region)),
            lat: p.lat,
            lon: p.lon,
            samples: p.samples,
            mixed: false,
        })
        .collect();
    let comp_of: Vec<Option<usize>> = pops.iter().map(|p| defs.iter().position(|d| d.pops.contains(&p.code.as_str()))).collect();
    let specs: Vec<CompSpec> = defs.iter().map(|d| CompSpec { code: d.code.to_string(), continent: d.continent, pops: d.pops.iter().map(|s| s.to_string()).collect(), country: None, kind: None, world_region: None, place: None }).collect();
    let bank = Bank { id, tab, specs, comp_of, pops, data, pos, free: None, n_mixed: 0 };
    eprintln!("{}: {} positions", id, bank.data.len());
    let mut rng = Rng::new(opts.seed);
    // People to test: drawn from the counts, of populations with two people or more.
    let np = bank.pops.len();
    let m = bank.data.len();
    let mut parts: Vec<Part> = Vec::new();
    let mut by_comp: Vec<Vec<usize>> = vec![Vec::new(); defs.len()];
    for (k, _) in defs.iter().enumerate() {
        let pool: Vec<usize> = (0..np).filter(|&p| bank.comp_of[p] == Some(k) && bank.pops[p].samples >= 2).collect();
        let people: u32 = pool.iter().map(|&p| bank.pops[p].samples).sum();
        if people < 4 {
            continue;
        }
        for _ in 0..opts.per_group + 3 {
            // A population in proportion to its people.
            let mut r = rng.below(people as usize) as i64;
            let mut q = pool[0];
            for &p in &pool {
                r -= bank.pops[p].samples as i64;
                if r < 0 {
                    q = p;
                    break;
                }
            }
            let geno: Vec<u8> = (0..m)
                .map(|j| {
                    let (a, n) = (bank.data.alt[j * np + q] as f64, bank.data.called[j * np + q] as f64);
                    if n < 2.0 {
                        return 0;
                    }
                    let a1 = (rng.f() < a / n) as u8;
                    let a2 = (rng.f() < (a - a1 as f64) / (n - 1.0)) as u8;
                    a1 + a2
                })
                .collect();
            by_comp[k].push(parts.len());
            parts.push(Part { pop: q, comp: k, geno });
        }
    }
    let names: Vec<String> = defs.iter().map(|d| d.code.to_string()).collect();
    let cases = make_cases(&parts, opts, &by_comp, &mut rng, &names);
    run_all(&bank, cases, opts, &mut rng, out)
}

/// What a test person of the datasets of people (AADR Human Origins, Estonian Biocentre) is.
struct Subject {
    set: usize,
    idx: usize,
    /// Component code and the country it belongs to.
    comp: String,
    country: &'static str,
}

/// AADR Human Origins (`ebc_too` false) or Estonian Biocentre with the AADR Human Origins
/// people (`ebc_too` true): real people, each analysed with every test person left out.
pub fn people(store: &Store, ebc_too: bool, chip: &UserSites, opts: &Options, out: &mut dyn FnMut(&Reading)) -> io::Result<()> {
    let io_err = |e: dna_db::aadr_ho::HoError| io::Error::other(e.to_string());
    let aadr = Ho::open(store, "aadr_ho").map_err(io_err)?.ok_or_else(|| io::Error::other("aadr_ho is not installed"))?;
    let ebc_data = if ebc_too { Some(Ho::open(store, ebc::ID).map_err(io_err)?.ok_or_else(|| io::Error::other("estonian_biocentre is not installed"))?) } else { None };
    let sets: Vec<&Ho> = match &ebc_data {
        Some(e) => vec![&aadr, e],
        None => vec![&aadr],
    };
    let (base, table): (&'static str, &'static ho::Table) = if ebc_too { (ebc::ID, ebc::table()) } else { ("aadr_ho", ho::table()) };
    let version = store.installed(base).map(|i| i.version).unwrap_or_default();
    let threads = opts.threads;
    let dups = match &ebc_data {
        Some(e) => ebc::duplicate_pairs(e, &aadr, threads)?,
        None => HashMap::new(),
    };
    let mut rng = Rng::new(opts.seed);
    // Test people: of the components with 14 people or more, diploid.
    let mut by: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
    for (s, d) in sets.iter().enumerate() {
        for (i, p) in d.people.iter().enumerate() {
            if !p.diploid || (s == 1 && dups.contains_key(&i)) {
                continue;
            }
            if let Some((code, _)) = table.place_of(p) {
                by.entry(code.to_string()).or_default().push((s, i));
            }
        }
    }
    let mut codes: Vec<String> = by.iter().filter(|(c, v)| v.len() >= 14 && table.def(c).is_some()).map(|(c, _)| c.clone()).collect();
    codes.sort();
    let mut subjects: Vec<Subject> = Vec::new();
    let mut by_comp: Vec<Vec<usize>> = Vec::new();
    for code in &codes {
        let pool = &by[code];
        let mut mine = Vec::new();
        let want = (opts.per_group + 2).min(pool.len());
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        while seen.len() < want {
            seen.insert(pool[rng.below(pool.len())]);
        }
        let mut chosen: Vec<(usize, usize)> = seen.into_iter().collect();
        chosen.sort_unstable();
        for (s, i) in chosen {
            mine.push(subjects.len());
            subjects.push(Subject { set: s, idx: i, comp: code.clone(), country: table.def(code).unwrap().country });
        }
        by_comp.push(mine);
    }
    eprintln!("{base}: {} components with test people, {} test people", codes.len(), subjects.len());
    // Their genotypes at the positions the chip reads.
    let positions = chip_positions(chip);
    let mut site_idx: Vec<Vec<usize>> = Vec::new();
    for d in &sets {
        let mut idx = Vec::new();
        for c in 1..=22u8 {
            let range = d.chrom_range(c);
            for &p in &positions[c as usize - 1] {
                let k = d.sites[range.clone()].partition_point(|s| s.pos < p);
                if range.start + k < range.end && d.sites[range.start + k].pos == p {
                    idx.push(range.start + k);
                }
            }
        }
        idx.sort_unstable();
        idx.dedup();
        site_idx.push(idx);
    }
    let mut geno: Vec<Vec<u8>> = vec![Vec::new(); subjects.len()];
    for (s, d) in sets.iter().enumerate() {
        let who: Vec<usize> = (0..subjects.len()).filter(|&t| subjects[t].set == s).collect();
        d.rows(&site_idx[s], |_, row| {
            for &t in &who {
                geno[t].push(genotype(row, subjects[t].idx));
            }
        })?;
    }
    // Everybody tested is left out of the reference, and so is their twin in the other base.
    let mut exclude: HashSet<String> = HashSet::new();
    for s in &subjects {
        exclude.insert(sets[s.set].people[s.idx].individual_id.clone());
        if let Some(e) = &ebc_data {
            if s.set == 1 {
                if let Some(&a) = dups.get(&s.idx) {
                    exclude.insert(aadr.people[a].individual_id.clone());
                }
            } else if let Some((&j, _)) = dups.iter().find(|(_, a)| **a == s.idx) {
                exclude.insert(e.people[j].individual_id.clone());
            }
        }
    }
    let opts_ho = ho::Options::default();
    // Cases: real people and mixtures of two of the same set.
    let mut cases: Vec<(String, &'static str, Vec<usize>, Vec<f64>, f64)> = Vec::new();
    for (k, list) in by_comp.iter().enumerate() {
        for _ in 0..opts.per_group.min(list.len()) {
            let t = list[rng.below(list.len())];
            cases.push((format!("{}#{}", codes[k], t), "real", vec![t], vec![1.0], rng.pick(&opts.keep)));
        }
    }
    for _ in 0..opts.mixed {
        let a = rng.below(subjects.len());
        let b = rng.below(subjects.len());
        if subjects[a].set != subjects[b].set || subjects[a].country == subjects[b].country {
            continue;
        }
        let minor = rng.pick(&opts.minor);
        cases.push((format!("{}+{}#{}+{}", subjects[a].comp, subjects[b].comp, a, b), "mixed", vec![a, b], vec![1.0 - minor, minor], rng.pick(&opts.keep)));
    }
    let n = cases.len();
    for (n_done, (label, kind, who, weights, keep)) in cases.into_iter().enumerate() {
        let t0 = std::time::Instant::now();
        let s = subjects[who[0]].set;
        let d = sets[s];
        let idx = &site_idx[s];
        let chrom: Vec<u8> = idx.iter().map(|&j| d.sites[j].chrom).collect();
        let pos: Vec<u32> = idx.iter().map(|&j| d.sites[j].pos).collect();
        let parts: Vec<Part> = who.iter().map(|&t| Part { pop: 0, comp: 0, geno: geno[t].iter().map(|&x| if x == 3 { 0 } else { x }).collect() }).collect();
        // Positions where a parent has no data are not read.
        let missing: Vec<bool> = (0..idx.len()).map(|j| who.iter().any(|&t| geno[t][j] == 3)).collect();
        let parts: Vec<Part> = parts.into_iter().enumerate().map(|(i, p)| Part { pop: 0, comp: i, geno: p.geno }).collect();
        let (you, src) = mix(&parts, &weights, &chrom, &pos, &mut rng);
        let kept: Vec<usize> = (0..idx.len()).filter(|&j| !missing[j] && (keep >= 1.0 || rng.f() < keep)).collect();
        if kept.len() < 200 {
            continue;
        }
        let mut user: UserSites = HashMap::new();
        for &j in &kept {
            let site = d.sites[idx[j]];
            let (r, x) = (site.reference, site.alt);
            let (a, b) = match you[j] {
                0 => (r, r),
                1 => (r, x),
                _ => (x, x),
            };
            user.entry(site.chrom).or_default().push((site.pos, a, b, false));
        }
        // The share each part truly has, over the positions kept.
        let mut truth_part = vec![0.0; who.len()];
        for &j in &kept {
            for h in 0..2 {
                truth_part[src[h][j] as usize] += 0.5 / kept.len() as f64;
            }
        }
        let report = if ebc_too { ebc::analyse_dataset(ebc_data.as_ref().unwrap(), Some((&aadr, version.clone())), version.clone(), &user, None, &exclude, threads, &opts_ho)? } else { ho::analyse_dataset(&aadr, version.clone(), &user, None, &exclude, threads, &opts_ho)? };
        // The component of each part among those of the report (a region that was too small
        // counts for its country).
        let comp_for = |code: &str| -> String {
            if report.components.iter().any(|c| c.code == code) {
                return code.to_string();
            }
            let country = table.def(code).map(|d| d.country).unwrap_or("");
            report.components.iter().find(|c| c.country.as_deref() == Some(country) && c.kind == Some("country")).map(|c| c.code.clone()).unwrap_or_default()
        };
        let part_comp: Vec<String> = who.iter().map(|&t| comp_for(&subjects[t].comp)).collect();
        let part_country: Vec<&str> = who.iter().map(|&t| subjects[t].country).collect();
        let truth_c = |code: &str| -> f64 { (0..who.len()).filter(|&i| part_comp[i] == code).map(|i| truth_part[i]).sum() };
        let truth_k = |code: &str| -> f64 { (0..who.len()).filter(|&i| part_country[i] == code).map(|i| truth_part[i]).sum() };
        let minor = if who.len() > 1 { weights.iter().copied().fold(1.0, f64::min) } else { 0.0 };
        let case = Case { label: label.clone(), kind, parts: Vec::new(), weights: weights.clone(), keep };
        emit(&report, base, &case, &truth_c, Some(&truth_k), kept.len(), keep, minor, out);
        eprintln!("[{base}] {}/{} {} {} keep {:.2} ({:.1}s)", n_done + 1, n, kind, label, keep, t0.elapsed().as_secs_f64());
    }
    Ok(())
}

/// Chip positions of a file, as the analysis reads them (to pass to the functions above).
pub fn chip_of(g: &dna_core::Genome, store: &Store) -> Result<UserSites, crate::AncestryError> {
    crate::user_sites(g, store)
}

/// Open the chip file.
pub fn open_chip(path: &Path) -> io::Result<dna_core::Genome> {
    dna_core::Genome::open(path).map_err(|e| io::Error::other(e.to_string()))
}

/// Write people of 1000 Genomes as 23andMe-style files (GRCh37) reading only the positions
/// of the chip, to try other analyses (the ancient populations models) on them:
/// `<dir>/<population>_<n>.txt` for the first `n` people of each population.
pub fn kg_export(store: &Store, chip: &UserSites, dir: &Path, picks: &[(&str, usize)]) -> io::Result<()> {
    let pdir = store.panel_dir("imputation_panel");
    let list = refs::kg_people();
    std::fs::create_dir_all(dir)?;
    let mut who: Vec<(usize, String)> = Vec::new();
    for (pop, n) in picks {
        let idx: Vec<usize> = (0..list.len()).filter(|&i| list[i] == *pop).take(*n).collect();
        for (k, i) in idx.into_iter().enumerate() {
            who.push((i, format!("{pop}_{}", k + 1)));
        }
    }
    let positions = chip_positions(chip);
    let letters = ['A', 'C', 'G', 'T'];
    let mut files: Vec<std::io::BufWriter<std::fs::File>> = Vec::new();
    for (_, name) in &who {
        let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join(format!("{name}.txt")))?);
        use std::io::Write;
        writeln!(f, "# 1000 Genomes person {name} read at the positions of a chip; reference human assembly build 37")?;
        writeln!(f, "# rsid\tchromosome\tposition\tgenotype")?;
        files.push(f);
    }
    for chrom in 1..=22u8 {
        if !Panel::path(&pdir, chrom).exists() {
            continue;
        }
        let mut panel = Panel::open(&pdir, chrom)?;
        for &pos in &positions[chrom as usize - 1] {
            let k = panel.sites.partition_point(|s| s.pos < pos);
            let Some(s) = panel.sites.get(k).copied() else { continue };
            if s.pos != pos || panel.sites.get(k + 1).is_some_and(|x| x.pos == pos) {
                continue;
            }
            let bits = panel.site_bits(k)?;
            for (f, (i, _)) in files.iter_mut().zip(&who) {
                use std::io::Write;
                let a = if bit(bits, 2 * i) { s.alt } else { s.reference };
                let b = if bit(bits, 2 * i + 1) { s.alt } else { s.reference };
                writeln!(f, "i{chrom}_{pos}\t{chrom}\t{pos}\t{}{}", letters[a as usize], letters[b as usize])?;
            }
        }
    }
    Ok(())
}
