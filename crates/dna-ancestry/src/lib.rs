//! Present-day ancestry: what part of the file resembles each group of reference
//! populations (a mixture), and which populations it resembles most, against four public
//! references analysed separately, each with its own populations:
//! - 1000 Genomes (2,504 people, 26 populations; the phased genotypes of the imputation panel),
//! - HGDP (929 genomes, 54 populations; Bergström et al. 2020),
//! - SGDP (279 public genomes, 130 populations; Mallick et al. 2016),
//! - the present-day people of the AADR Human Origins set (about 6,800 people of some 100
//!   countries), whose components are countries and regions (`ho`).
//!
//! Mixture: supervised admixture (`admix`) with the components of `refs` (groups of close
//! populations with enough people), its uncertainty by a jackknife over chromosomes.
//! Closest populations: the likelihood of your genotypes with each population's allele
//! frequencies (pulled `SHRINK` copies towards its component's frequency, since many have
//! only two to ten people), compared with the best one per thousand positions.
//!
//! Positions: read in the file, at least `SPACING` bases apart so that neighbours inherited
//! together count once, common in the reference (`MIN_MAF`) and not A/T or C/G. When
//! analysing with imputation, deduced positions only fill the gaps, and only those where
//! the imputation keeps every genotype, "same as the reference" included (elsewhere it keeps
//! only the deduced genotypes with the alternative allele, and using them would pull the
//! mixture towards whichever populations carry it).
//!
//! What it cannot say: resemblance is not origin, the references sample a few places per
//! country, and neighbouring countries (and the regions of one) differ very little: 1000
//! Genomes, HGDP and SGDP have a few dozen people per country, often from unstated regions, and
//! the AADR, where it gives the region, a few dozen per region at most. The page says how many
//! people the reference has of each country and region the file resembles.

pub mod admix;
pub mod calibrate;
pub mod ebc;
pub mod ho;
pub mod leave_out;
pub mod refs;

pub(crate) use dna_core::code::{allele_code, complement, dosage};
use dna_core::{Build, Chrom, Genome, Genotype, Sex};
use dna_db::ancref;
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use refs::CompDef;
pub use ho::{CountryShare, FewPeople};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// Minimum distance between two positions used.
pub const SPACING: u32 = 20_000;
/// Minimum frequency of the less common allele among all the reference people.
pub const MIN_MAF: f32 = 0.05;
/// Copies by which each population's frequency is pulled towards its component's.
const SHRINK: f64 = 4.0;

#[derive(Debug, thiserror::Error)]
pub enum AncestryError {
    #[error("no population reference is installed")]
    NoReference,
    #[error("the build equivalences for this file are not installed")]
    NoLiftover,
    #[error("this file's reference build is unknown")]
    UnknownBuild,
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("cancelled")]
    Cancelled,
}

/// Asked to stop from another thread (the interface's "Cancel"): the analysis looks at it
/// between references, between chromosomes and inside its long loops, and then ends with
/// `AncestryError::Cancelled`. The default one is never set.
#[derive(Clone, Debug, Default)]
pub struct Cancel(Option<Arc<AtomicBool>>);

impl Cancel {
    pub fn new(flag: Arc<AtomicBool>) -> Cancel {
        Cancel(Some(flag))
    }

    pub fn is_set(&self) -> bool {
        self.0.as_ref().is_some_and(|f| f.load(Ordering::Relaxed))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reliability {
    Good,
    Fair,
    Poor,
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

/// Your share of one group of reference populations.
#[derive(Clone, Debug, Serialize)]
pub struct Component {
    pub code: String,
    pub continent: &'static str,
    /// Its populations (codes of the reference).
    pub pops: Vec<String>,
    /// People behind it (for a component deduced from mixed people, those people).
    pub samples: u32,
    /// 0-1, with its standard error and a 95 % interval (± 1.96 standard errors, within 0-1).
    pub share: f64,
    pub se: f64,
    pub low: f64,
    pub high: f64,
    /// Deduced from mixed people (no unmixed reference population).
    pub from_mixed: bool,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub reliability: Reliability,
    pub reasons: Vec<&'static str>,
    /// AADR Human Origins: ISO 3166-1 alpha-2 code of its country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// AADR Human Origins: `country`, `area` (a region) or `people` (living among others).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<&'static str>,
    /// AADR Human Origins: region of the world (`dna_core::world`) it lies in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world_region: Option<&'static str>,
}

/// How much one reference population resembles the file.
#[derive(Clone, Debug, Serialize)]
pub struct Population {
    pub code: String,
    pub component: Option<String>,
    pub continent: &'static str,
    /// Region named by the reference.
    pub region: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub samples: u32,
    /// 1 = the most alike.
    pub rank: u32,
    /// Log-likelihood below the most alike population, per thousand positions (0 for it).
    pub distance: f64,
    /// The population is itself a recent mixture (1000 Genomes: ASW, ACB and Latin Americans).
    pub mixed: bool,
    pub reliability: Reliability,
    pub reasons: Vec<&'static str>,
    /// AADR Human Origins: the AADR group label (the code is `<label>@<component>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// AADR Human Origins: ISO code of its country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// The analysis against one reference.
#[derive(Clone, Debug, Serialize)]
pub struct RefReport {
    /// Database that holds it.
    pub id: &'static str,
    /// Tab: kg, hgdp, sgdp.
    pub tab: &'static str,
    pub version: String,
    /// Positions used (of them, deduced) and on how many chromosomes.
    pub sites: u64,
    pub deduced_sites: u64,
    pub chromosomes: u32,
    pub spacing: u32,
    pub people: u32,
    pub components: Vec<Component>,
    /// Every population, the most alike first.
    pub populations: Vec<Population>,
    /// AADR Human Origins: your share of each country (its components added up).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countries: Option<Vec<CountryShare>>,
    /// AADR Human Origins: countries and peoples left out for having too few people.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub few: Option<Vec<FewPeople>>,
    /// Estonian Biocentre: the people of each base it is made of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ebc: Option<ebc::Joint>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AncestryReport {
    pub bases_used: Vec<BaseUse>,
    pub build: Build,
    pub sex: Sex,
    pub chip: bool,
    pub imputed_positions: u64,
    pub references: Vec<RefReport>,
}

/// Your genotypes on GRCh37, per autosome, sorted: position, alleles (A=0 C=1 G=2 T=3),
/// deduced.
pub type UserSites = HashMap<u8, Vec<(u32, u8, u8, bool)>>;

/// The genotypes of a file as the analysis reads them (for developer tools).
pub fn genome_sites(g: &Genome, store: &Store) -> Result<UserSites, AncestryError> {
    user_sites(g, store)
}

fn user_sites(g: &Genome, store: &Store) -> Result<UserSites, AncestryError> {
    let lift = match g.build {
        Build::GRCh37 => None,
        Build::GRCh36 | Build::GRCh38 => {
            let id = if g.build == Build::GRCh36 { "liftover_grch36" } else { "liftover_grch38" };
            let c = store.open(id).ok().flatten().ok_or(AncestryError::NoLiftover)?;
            Some(dna_db::liftover::Liftover::load(&c).map_err(|_| AncestryError::NoLiftover)?)
        }
        Build::Unknown => return Err(AncestryError::UnknownBuild),
    };
    let mut out: UserSites = HashMap::new();
    for v in &g.variants {
        let Genotype::Diploid(a, b) = &v.genotype else { continue };
        let (Some(a), Some(b)) = (allele_code(a), allele_code(b)) else { continue };
        let (chrom, pos) = match &lift {
            None => (v.chrom.index(), v.pos),
            Some(l) => match l.map(v.chrom.index(), v.pos) {
                Some(x) => x,
                None => continue,
            },
        };
        if Chrom::autosome(chrom).is_none() {
            continue;
        }
        out.entry(chrom).or_default().push((pos, a, b, v.imputed.is_some()));
    }
    for v in out.values_mut() {
        v.sort_unstable_by_key(|x| x.0);
        v.dedup_by_key(|x| x.0);
    }
    Ok(out)
}

/// For a file that lists only its differences, where a position it does not list is the
/// reference (`dna_db::assumed`); None for every other file.
pub type Fill<'a> = Option<&'a dna_db::assumed::AssumedReference<'a>>;

/// `user` (one chromosome) with the reference genotype added at each position of `sites`
/// (position and reference base, sorted) that it does not list and that `fill` says is the
/// reference. Without that, a whole genome in VCF would be seen only where it differs from
/// the reference, and would resemble whichever populations carry the alternative alleles.
pub fn with_reference<'u>(user: &'u [(u32, u8, u8, bool)], chrom: u8, fill: Fill, sites: impl Iterator<Item = (u32, u8)>) -> std::borrow::Cow<'u, [(u32, u8, u8, bool)]> {
    let Some(fill) = fill else { return std::borrow::Cow::Borrowed(user) };
    let mut out = user.to_vec();
    for (pos, base) in sites {
        if base < 4 && user.binary_search_by_key(&pos, |u| u.0).is_err() && fill.is_reference(chrom, pos) {
            out.push((pos, base, base, false));
        }
    }
    out.sort_unstable_by_key(|x| x.0);
    out.dedup_by_key(|x| x.0);
    std::borrow::Cow::Owned(out)
}

/// Positions to use on one chromosome: reference index, your copies of its alt allele and
/// whether deduced. Read positions first, one every `SPACING` bases; deduced ones only
/// where no chosen position is that close. `find` gives the reference site at a position.
fn select(user: &[(u32, u8, u8, bool)], spacing: u32, deduced_ok: impl Fn(u32) -> bool, find: impl Fn(u32) -> Option<(usize, u8, u8)>) -> Vec<(usize, u8, bool)> {
    let mut chosen: Vec<(u32, usize, u8, bool)> = Vec::new();
    let mut last: Option<u32> = None;
    for &(pos, a, b, deduced) in user {
        if deduced || last.is_some_and(|l| pos < l + spacing) {
            continue;
        }
        if let Some((k, r, alt)) = find(pos)
            && let Some(g) = dosage(a, b, r, alt)
        {
            chosen.push((pos, k, g, false));
            last = Some(pos);
        }
    }
    let read_pos: Vec<u32> = chosen.iter().map(|c| c.0).collect();
    let mut extra: Vec<(u32, usize, u8, bool)> = Vec::new();
    let mut last: Option<u32> = None;
    for &(pos, a, b, deduced) in user {
        if !deduced || last.is_some_and(|l| pos < l + spacing) || !deduced_ok(pos) {
            continue;
        }
        let i = read_pos.partition_point(|&p| p < pos);
        let near = |j: usize| read_pos.get(j).is_some_and(|&p| p.abs_diff(pos) < spacing);
        if near(i) || (i > 0 && near(i - 1)) {
            continue;
        }
        if let Some((k, r, alt)) = find(pos)
            && let Some(g) = dosage(a, b, r, alt)
        {
            extra.push((pos, k, g, true));
            last = Some(pos);
        }
    }
    chosen.extend(extra);
    chosen.sort_unstable_by_key(|c| c.1);
    chosen.into_iter().map(|(_, k, g, d)| (k, g, d)).collect()
}

/// What a reference has at the positions used: per site your copies, and the copies of
/// each population (`n_pops` per site); for 1000 Genomes also the mixed people one by one.
#[derive(Default)]
struct Gathered {
    chrom: Vec<u8>,
    you: Vec<u8>,
    deduced: Vec<bool>,
    alt: Vec<u16>,
    called: Vec<u16>,
    mixed: Vec<u8>,
}

impl Gathered {
    fn len(&self) -> usize {
        self.you.len()
    }

    fn append(&mut self, mut o: Gathered) {
        self.chrom.append(&mut o.chrom);
        self.you.append(&mut o.you);
        self.deduced.append(&mut o.deduced);
        self.alt.append(&mut o.alt);
        self.called.append(&mut o.called);
        self.mixed.append(&mut o.mixed);
    }
}

/// 1000 Genomes people: population of each, in panel order; and which are the mixed people.
struct KgPeople {
    pop: Vec<usize>,
    mixed: Vec<bool>,
}

/// Where a deduced position may be used (see the module notes); None = nowhere.
pub type DeducedOk<'a> = Option<&'a dna_impute::Sites>;

fn kg_chromosome(dir: &Path, chrom: u8, user: &[(u32, u8, u8, bool)], ok: DeducedOk, fill: Fill, people: &KgPeople, n_pops: usize) -> std::io::Result<Gathered> {
    let mut out = Gathered::default();
    if !Panel::path(dir, chrom).exists() {
        return Ok(out);
    }
    let mut panel = Panel::open(dir, chrom)?;
    if panel.n_haps != 2 * people.pop.len() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the imputation panel does not have the 2,504 people of 1000 Genomes"));
    }
    let sites = &panel.sites;
    // A file on another build may have another reference base where GRCh37 has the rare
    // allele: there only where 1000 Genomes gives the alternative under 50 %.
    let other_build = fill.is_some_and(|f| !f.same_build());
    let usable = |s: &&dna_db::panel::Site| complement(s.reference) != s.alt && (MIN_MAF..=1.0 - MIN_MAF).contains(&s.af) && (!other_build || s.af < 0.5);
    let user = with_reference(user, chrom, fill, sites.iter().filter(usable).map(|s| (s.pos, s.reference)));
    let chosen = select(&user, SPACING, |pos| ok.is_some_and(|s| s.contains(chrom, pos)), |pos| {
        let k = sites.partition_point(|s| s.pos < pos);
        let s = sites.get(k)?;
        if s.pos != pos || sites.get(k + 1).is_some_and(|x| x.pos == pos) || complement(s.reference) == s.alt || !(MIN_MAF..=1.0 - MIN_MAF).contains(&s.af) {
            return None;
        }
        Some((k, s.reference, s.alt))
    });
    for (k, g, deduced) in chosen {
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
        out.chrom.push(chrom);
        out.you.push(g);
        out.deduced.push(deduced);
        out.alt.extend(alt);
        out.called.extend(called);
    }
    Ok(out)
}

fn ref_chromosome(dir: &Path, chrom: u8, user: &[(u32, u8, u8, bool)], ok: DeducedOk, fill: Fill, samples: &[u32]) -> std::io::Result<Gathered> {
    let mut out = Gathered::default();
    if !ancref::chrom_path(dir, chrom).exists() {
        return Ok(out);
    }
    let mut r = ancref::Reader::open(dir, chrom)?;
    if r.n_pops != samples.len() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "population list and genotypes do not match"));
    }
    let sites = &r.sites;
    let user = with_reference(user, chrom, fill, sites.iter().map(|s| (s.pos, s.reference)));
    let chosen = select(&user, SPACING, |pos| ok.is_some_and(|s| s.contains(chrom, pos)), |pos| {
        let k = sites.partition_point(|s| s.pos < pos);
        let s = sites.get(k)?;
        (s.pos == pos).then_some((k, s.reference, s.alt))
    });
    for (k, g, deduced) in chosen {
        let (alt, called) = r.counts(k)?;
        out.alt.extend(alt.iter().map(|&x| x as u16));
        match called {
            Some(c) => out.called.extend(c.iter().map(|&x| x as u16)),
            None => out.called.extend(samples.iter().map(|&n| (2 * n) as u16)),
        }
        out.chrom.push(chrom);
        out.you.push(g);
        out.deduced.push(deduced);
    }
    Ok(out)
}

/// Run `job` on every autosome on several threads; results in chromosome order.
fn per_chromosome(threads: usize, cancel: &Cancel, job: impl Fn(u8) -> std::io::Result<Gathered> + Sync) -> std::io::Result<Gathered> {
    let next = AtomicUsize::new(0);
    let mut parts: Vec<(u8, std::io::Result<Gathered>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::SeqCst);
                        if i >= 22 || cancel.is_set() {
                            break;
                        }
                        let chrom = i as u8 + 1;
                        mine.push((chrom, job(chrom)));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("ancestry thread")).collect()
    });
    parts.sort_by_key(|p| p.0);
    let mut all = Gathered::default();
    for (_, p) in parts {
        all.append(p?);
    }
    Ok(all)
}

/// A reference population as the analysis sees it.
struct PopMeta {
    code: String,
    region: String,
    continent: &'static str,
    lat: Option<f64>,
    lon: Option<f64>,
    samples: u32,
    mixed: bool,
}

fn mean(v: impl Iterator<Item = f64>) -> Option<f64> {
    let (mut s, mut n) = (0.0, 0);
    for x in v {
        s += x;
        n += 1;
    }
    (n > 0).then(|| s / n as f64)
}

/// A mixture component as the analysis sees it.
pub(crate) struct CompSpec {
    code: String,
    continent: &'static str,
    /// Its populations, as listed in the report.
    pops: Vec<String>,
    country: Option<String>,
    kind: Option<&'static str>,
    world_region: Option<&'static str>,
    /// Where its dot goes; otherwise the middle of its populations.
    place: Option<(f64, f64)>,
}

/// The mixture and the closest populations from what was gathered, with the components of
/// one of the fixed references (`refs`).
fn analyse_reference(
    id: &'static str,
    tab: &'static str,
    version: String,
    defs: &'static [CompDef],
    pops: &[PopMeta],
    data: &Gathered,
    free: Option<(&'static str, &[&str])>,
    threads: usize,
    cancel: &Cancel,
) -> RefReport {
    let specs: Vec<CompSpec> = defs
        .iter()
        .map(|d| CompSpec { code: d.code.to_string(), continent: d.continent, pops: d.pops.iter().map(|s| s.to_string()).collect(), country: None, kind: None, world_region: None, place: None })
        .collect();
    let comp_of: Vec<Option<usize>> = pops.iter().map(|p| defs.iter().position(|d| d.pops.contains(&p.code.as_str()))).collect();
    analyse_with_specs(id, tab, version, &specs, &comp_of, pops, data, free, threads, false, cancel).0
}

/// The mixture and the closest populations from what was gathered: `comp_of` gives the
/// component of each population. With `prune` (a reference of many components), the
/// jackknife only moves the components that are not zero, and its estimates are returned.
#[allow(clippy::too_many_arguments)]
pub(crate) fn analyse_with_specs(
    id: &'static str,
    tab: &'static str,
    version: String,
    defs: &[CompSpec],
    comp_of: &[Option<usize>],
    pops: &[PopMeta],
    data: &Gathered,
    free: Option<(&'static str, &[&str])>,
    threads: usize,
    prune: bool,
    cancel: &Cancel,
) -> (RefReport, Option<admix::Jackknife>) {
    let m = data.len();
    let np = pops.len();
    let k = defs.len();
    let comp_of = comp_of.to_vec();
    let free_c = free.and_then(|(code, _)| defs.iter().position(|d| d.code == code));
    let mixed_pops: Vec<usize> = free.map(|(_, list)| (0..np).filter(|&p| list.contains(&pops[p].code.as_str())).collect()).unwrap_or_default();
    let n_mixed: usize = mixed_pops.iter().map(|&p| pops[p].samples as usize).sum();
    // Component frequencies (the free one starts at the mixed people's own frequency).
    let mut f = vec![0.0; m * k];
    let mut global = vec![0.0; m];
    for j in 0..m {
        let (a, c) = (&data.alt[j * np..(j + 1) * np], &data.called[j * np..(j + 1) * np]);
        let mut sa = vec![0.0; k];
        let mut sc = vec![0.0; k];
        for p in 0..np {
            if let Some(ci) = comp_of[p] {
                sa[ci] += a[p] as f64;
                sc[ci] += c[p] as f64;
            }
        }
        if let Some(fc) = free_c {
            for &p in &mixed_pops {
                sa[fc] += a[p] as f64;
                sc[fc] += c[p] as f64;
            }
        }
        for ci in 0..k {
            f[j * k + ci] = admix::freq(sa[ci], sc[ci]);
        }
        global[j] = admix::freq(a.iter().map(|&x| x as f64).sum(), c.iter().map(|&x| x as f64).sum());
    }
    let mut samples: Vec<u32> = (0..k).map(|ci| (0..np).filter(|&p| comp_of[p] == Some(ci)).map(|p| pops[p].samples).sum()).collect();
    if let (Some(fc), true) = (free_c, n_mixed > 0 && data.mixed.len() == m * n_mixed) {
        f = admix::reference_cancel(f, k, fc, &data.mixed, n_mixed, threads, cancel).f;
        samples[fc] = n_mixed as u32;
    }
    let present: Vec<bool> = samples.iter().map(|&s| s > 0).collect();
    let blocks = admix::blocks(&data.chrom);
    let (est, jack) = if m > 0 {
        let (e, j) = admix::estimate_jackknife(&f, k, &present, &data.you, &blocks, threads, prune, cancel);
        (e, Some(j))
    } else {
        (admix::Estimate { q: vec![0.0; k], se: vec![0.0; k] }, None)
    };
    let components = (0..k)
        .map(|ci| {
            let d = &defs[ci];
            let (q, se) = (est.q[ci], est.se[ci]);
            let low = (q - 1.96 * se).max(0.0);
            let high = (q + 1.96 * se).min(1.0);
            let from_mixed = Some(ci) == free_c;
            let (reliability, reasons) = component_reliability(q, se, low, samples[ci], m, from_mixed, prune);
            let places: Vec<&PopMeta> = pops.iter().enumerate().filter(|(p, _)| comp_of[*p] == Some(ci) || (from_mixed && mixed_pops.contains(p))).map(|(_, x)| x).collect();
            Component {
                code: d.code.clone(),
                continent: d.continent,
                pops: if from_mixed { mixed_pops.iter().map(|&p| pops[p].code.clone()).collect() } else { d.pops.clone() },
                samples: samples[ci],
                share: q,
                se,
                low,
                high,
                from_mixed,
                lat: d.place.map(|p| p.0).or_else(|| mean(places.iter().filter_map(|p| p.lat))),
                lon: d.place.map(|p| p.1).or_else(|| dna_core::world::mean_longitude(places.iter().filter_map(|p| p.lon))),
                reliability,
                reasons,
                country: d.country.clone(),
                kind: d.kind,
                world_region: d.world_region,
            }
        })
        .collect();
    // Closest populations: each population's frequency pulled towards its component's.
    let mut ll = vec![0.0; np];
    for j in 0..m {
        let x = data.you[j] as f64;
        for p in 0..np {
            let prior = comp_of[p].map(|ci| f[j * k + ci]).unwrap_or(global[j]);
            let fp = admix::clip((data.alt[j * np + p] as f64 + SHRINK * prior) / (data.called[j * np + p] as f64 + SHRINK));
            ll[p] += x * fp.ln() + (2.0 - x) * (1.0 - fp).ln();
        }
    }
    let mut order: Vec<usize> = (0..np).filter(|&p| pops[p].samples > 0).collect();
    order.sort_by(|&a, &b| ll[b].total_cmp(&ll[a]));
    let best = order.first().map(|&p| ll[p]).unwrap_or(0.0);
    let populations = order
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let pm = &pops[p];
            let (reliability, reasons) = population_reliability(pm.samples, m, pm.mixed);
            Population {
                code: pm.code.clone(),
                component: comp_of[p].map(|ci| defs[ci].code.clone()),
                continent: pm.continent,
                region: pm.region.clone(),
                lat: pm.lat,
                lon: pm.lon,
                samples: pm.samples,
                rank: i as u32 + 1,
                distance: if m > 0 { (best - ll[p]) / m as f64 * 1000.0 } else { 0.0 },
                mixed: pm.mixed,
                reliability,
                reasons,
                label: None,
                country: None,
            }
        })
        .collect();
    let report = RefReport {
        id,
        tab,
        version,
        sites: m as u64,
        deduced_sites: data.deduced.iter().filter(|&&d| d).count() as u64,
        chromosomes: blocks.len() as u32,
        spacing: SPACING,
        people: pops.iter().map(|p| p.samples).sum(),
        components,
        populations,
        countries: None,
        few: None,
        ebc: None,
    };
    (report, jack)
}

/// Fewer positions than this: nothing is reliable (the calibration measured from about 3,000).
const FEW_SITES: usize = 3_000;
/// Population rows: fewer positions than this, at most doubtful.
const SOME_SITES: usize = 10_000;
/// Share from which a component is Reliable, and from which it is at least doubtful.
pub const GOOD_SHARE: f64 = 0.40;
/// The same for the references by country (a hundred or more components, `fine`): their close
/// neighbours share out the percentage more, and the Estonian Biocentre ones, which add many
/// small peoples, reach 76-79 % at 40 %.
pub const GOOD_SHARE_FINE: f64 = 0.50;
pub const FAIR_SHARE: f64 = 0.30;
/// Widest interval of a reliable component: half its width at most this fraction of the share.
pub const NARROW: f64 = 0.5;

/// Levels measured, not guessed (`docs/ancestry-calibration.md`, `examples/calibrate.rs`):
/// people of known origin taken out of each reference and read as a chip file, alone and
/// mixed two by two, found their components right ("it is in you and the share shown is not
/// more than double the truth") in 93 % of the cases from a share of 40 % (1000 Genomes, HGDP,
/// SGDP) or 50 % (by country: AADR Human Origins and Estonian Biocentre, `fine`) with an
/// interval whose half-width is at most half the share, in 56-66 % from 30 % and in 3-12 %
/// under 30 %: the width of the interval and the number of positions (3,000 or more) and of
/// people hardly change it, the share does.
/// Reliable: 40 % (50 %) or more with a narrow interval. Doubtful: 30 % up to that, or that or
/// more with a wide interval. Unreliable: under 30 %, or under 3,000 positions.
fn component_reliability(q: f64, se: f64, low: f64, samples: u32, m: usize, from_mixed: bool, fine: bool) -> (Reliability, Vec<&'static str>) {
    let good = if fine { GOOD_SHARE_FINE } else { GOOD_SHARE };
    let mut reasons = Vec::new();
    let mut level = Reliability::Good;
    let mut cap = |r: Reliability, why: &'static str, reasons: &mut Vec<&'static str>| {
        level = level.max(r);
        reasons.push(why);
    };
    if m < FEW_SITES {
        cap(Reliability::Poor, "very_few_sites", &mut reasons);
    }
    if q < FAIR_SHARE {
        cap(Reliability::Poor, "small_share", &mut reasons);
        if low <= 0.0 {
            reasons.push("touches_zero");
        }
    } else {
        if q < good {
            cap(Reliability::Fair, "minor_share", &mut reasons);
        }
        if 1.96 * se > NARROW * q {
            cap(Reliability::Fair, "wide_interval", &mut reasons);
        }
    }
    if samples < 5 {
        cap(Reliability::Fair, "few_people", &mut reasons);
    }
    if from_mixed {
        reasons.push("from_mixed");
    }
    (level, reasons)
}

/// Reliable with 15 or more people and enough positions; unreliable with fewer than four
/// people or very few positions.
fn population_reliability(samples: u32, m: usize, mixed: bool) -> (Reliability, Vec<&'static str>) {
    let mut reasons = Vec::new();
    let level = if samples < 4 || m < FEW_SITES {
        reasons.push(if samples < 4 { "very_few_people" } else { "very_few_sites" });
        Reliability::Poor
    } else if samples < 15 || m < SOME_SITES {
        reasons.push(if samples < 15 { "few_people" } else { "few_sites" });
        Reliability::Fair
    } else {
        Reliability::Good
    };
    if mixed {
        reasons.push("mixed_population");
    }
    (level, reasons)
}

/// Against 1000 Genomes, with the phased genotypes of the imputation panel.
fn analyse_kg(store: &Store, user: &UserSites, ok: DeducedOk, fill: Fill, threads: usize, cancel: &Cancel) -> Result<Option<RefReport>, AncestryError> {
    if !store.is_current("imputation_panel") {
        return Ok(None);
    }
    let dir = store.panel_dir("imputation_panel");
    let codes: Vec<&str> = refs::KG_PLACES.iter().map(|p| p.0).collect();
    let list = refs::kg_people();
    let people = KgPeople {
        pop: list.iter().map(|c| codes.iter().position(|x| x == c).expect("known 1000 Genomes population")).collect(),
        mixed: list.iter().map(|c| refs::KG_MIXED.contains(c)).collect(),
    };
    let empty = Vec::new();
    let data = per_chromosome(threads, cancel, |chrom| kg_chromosome(&dir, chrom, user.get(&chrom).unwrap_or(&empty), ok, fill, &people, codes.len()))?;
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
    let version = store.installed("imputation_panel").map(|i| i.version).unwrap_or_default();
    Ok(Some(analyse_reference("imputation_panel", "kg", version, refs::KG, &pops, &data, Some((refs::KG_FREE, refs::KG_MIXED)), threads, cancel)))
}

/// Against HGDP or SGDP.
#[allow(clippy::too_many_arguments)]
fn analyse_ref(store: &Store, id: &'static str, tab: &'static str, defs: &'static [CompDef], user: &UserSites, ok: DeducedOk, fill: Fill, threads: usize, cancel: &Cancel) -> Result<Option<RefReport>, AncestryError> {
    if !store.is_current(id) {
        return Ok(None);
    }
    let dir = store.panel_dir(id);
    let meta = ancref::read_meta(&dir)?;
    let samples: Vec<u32> = meta.pops.iter().map(|p| p.samples).collect();
    let empty = Vec::new();
    let data = per_chromosome(threads, cancel, |chrom| ref_chromosome(&dir, chrom, user.get(&chrom).unwrap_or(&empty), ok, fill, &samples))?;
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
    let version = store.installed(id).map(|i| i.version).unwrap_or_default();
    Ok(Some(analyse_reference(id, tab, version, defs, &pops, &data, None, threads, cancel)))
}

/// Analyse `g` (only what it read) against every installed reference.
pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<AncestryReport, AncestryError> {
    analyse_with(g, store, lang, None)
}

/// Analyse `g`, already imputed with `kept` as the positions where the imputation keeps
/// every deduced genotype (`dna_impute::Options::keep_reference_at`): deduced positions
/// are used only there.
pub fn analyse_with(g: &Genome, store: &Store, lang: &str, kept: DeducedOk) -> Result<AncestryReport, AncestryError> {
    analyse_cancellable(g, store, lang, kept, &Cancel::default())
}

/// As `analyse_with`, ending with `AncestryError::Cancelled` soon after `cancel` is set.
pub fn analyse_cancellable(g: &Genome, store: &Store, _lang: &str, kept: DeducedOk, cancel: &Cancel) -> Result<AncestryReport, AncestryError> {
    let any = ["imputation_panel", "hgdp", "sgdp", "aadr_ho", ebc::ID].iter().any(|id| store.is_current(id));
    if !any {
        return Err(AncestryError::NoReference);
    }
    let user = user_sites(g, store)?;
    let assumed = dna_db::assumed::AssumedReference::new(g, store);
    let fill = assumed.as_ref();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let opts = ho::Options { cancel: cancel.clone(), reference: fill, ..Default::default() };
    type Job<'a> = &'a (dyn Fn() -> Result<Option<RefReport>, AncestryError> + Sync);
    let jobs: [Job; 5] = [
        &|| analyse_kg(store, &user, kept, fill, threads, cancel),
        &|| analyse_ref(store, "hgdp", "hgdp", refs::HGDP, &user, kept, fill, threads, cancel),
        &|| analyse_ref(store, "sgdp", "sgdp", refs::SGDP, &user, kept, fill, threads, cancel),
        &|| ho::analyse(store, &user, kept, threads, &opts),
        &|| ebc::analyse(store, &user, kept, threads, &opts),
    ];
    // 1000 Genomes (the longest: its mixed people) on its own thread while the others go one
    // after the other: each reference is analysed alone and gives the same as before, but the
    // cores its few-threaded steps left idle are used. Results in the order of `jobs`.
    let results: Vec<Result<Option<RefReport>, AncestryError>> = std::thread::scope(|s| {
        let first = s.spawn(|| jobs[0]());
        let mut rest = Vec::new();
        for job in &jobs[1..] {
            if cancel.is_set() {
                break;
            }
            rest.push(job());
        }
        let mut all = vec![first.join().expect("1000 Genomes thread")];
        all.extend(rest);
        all
    });
    // What a reference gives once asked to stop (even an error) is the stop.
    if cancel.is_set() || results.len() < jobs.len() {
        return Err(AncestryError::Cancelled);
    }
    let mut references = Vec::new();
    for r in results {
        if let Some(r) = r? {
            references.push(r);
        }
    }
    let version = |id: &str| store.installed(id).map(|i| i.version).unwrap_or_default();
    let mut bases_used: Vec<BaseUse> = references.iter().map(|r| BaseUse { id: r.id.into(), version: r.version.clone() }).collect();
    if let Some(id) = match g.build {
        Build::GRCh36 => Some("liftover_grch36"),
        Build::GRCh38 => Some("liftover_grch38"),
        _ => None,
    } {
        bases_used.push(BaseUse { id: id.into(), version: version(id) });
    }
    Ok(AncestryReport {
        bases_used,
        build: g.build,
        sex: g.sex,
        chip: g.format.is_chip(),
        imputed_positions: g.imputed_count() as u64,
        references,
    })
}

#[cfg(test)]
mod tests;
