//! Ancient populations section, with the Allen Ancient DNA Resource (AADR):
//!
//! * your shares of the ancient populations of the published models of each part of the
//!   world (Europe: hunter-gatherers, Anatolian farmers and steppe herders; South Asia,
//!   East Asia…; see `models`), all of them fitted at once with qpAdm (see `qpadm`), so the
//!   interface can show the one of your region and the others without analysing again;
//! * the ancient groups and people of the whole world whose DNA is most like yours, with their
//!   date, place and world region: the nearest to you among the principal components of the
//!   AADR (computed when it is imported, see `dna_db::aadr_pca`). Being alike is not
//!   descending from them;
//! * the peoples of history (Iron Age to Middle Ages and their equivalents elsewhere) of your
//!   part of the world as a mixture, with qpAdm by rotation (see `peoples`).
//!
//! Everything on GRCh37; files on other builds are moved with the UCSC chains.

pub mod calls;
pub mod countries;
pub mod eras;
pub mod leave_out;
pub mod models;
pub mod peoples;
pub mod periods;
pub mod qpadm;
pub mod world_model;

use calls::Calls;
use dna_core::Genome;
use dna_db::aadr::{Aadr, Sample};
use dna_db::aadr_pca::{Coords, K};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

pub const AADR: &str = "aadr";

#[derive(Debug, thiserror::Error)]
pub enum AncientError {
    #[error("the AADR is not installed")]
    MissingAadr,
    #[error("the build equivalences for this file are not installed")]
    NoLiftover,
    #[error("{0}")]
    Aadr(#[from] dna_db::aadr::AadrError),
    #[error("cancelled")]
    Cancelled,
}

/// How far a result can be trusted (the tabs of every section).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Reliability {
    Good,
    Fair,
    Poor,
}

impl Reliability {
    pub fn lower(self) -> Reliability {
        match self {
            Reliability::Good => Reliability::Fair,
            _ => Reliability::Poor,
        }
    }
}

/// Positions per jackknife block of the models (consecutive in the AADR order, about 6 Mb,
/// some 460 blocks over the genome: about the 5 cM blocks of ADMIXTOOLS).
pub const QP_BLOCK: u32 = 2_500;

#[derive(Clone, Debug, Serialize)]
pub struct Component {
    /// Key of the source (`whg`, `anatolia_n`, `steppe`, `aasi`…; see `models`).
    pub key: String,
    pub share: f64,
    pub se: Option<f64>,
    /// Left out of the fit: with it, its share came out below zero (you have none of it that
    /// the model can tell apart, or the model does not suit you).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub dropped: bool,
}

/// A source group of a model, for the map.
#[derive(Clone, Debug, Serialize)]
pub struct SourceGroup {
    pub key: String,
    pub groups: Vec<String>,
    pub people: u32,
    pub lat: f64,
    pub lon: f64,
    pub date_bp: u32,
}

/// One published model fitted to your genome.
#[derive(Clone, Debug, Serialize)]
pub struct ModelFit {
    /// `europe`, `south_asia`… (see `models::MODELS`).
    pub id: String,
    /// World regions it is meant for.
    pub regions: Vec<String>,
    pub paper: String,
    pub doi: String,
    /// Shares of the sources, in the order of the model; empty when it could not be fitted.
    pub parts: Vec<Component>,
    pub sources: Vec<SourceGroup>,
    /// The outgroups, one per group: its AADR labels joined with " + ".
    pub right: Vec<String>,
    /// Positions used: read or deduced in your file and seen in every group of the model.
    pub snps: u32,
    pub snps_imputed: u32,
    pub blocks: u32,
    /// Fit: χ² of what the model leaves unexplained, its degrees of freedom and p-value
    /// (above 0.05 the model fits); `None` when it could not be fitted.
    pub chisq: Option<f64>,
    pub dof: u32,
    pub p_value: Option<f64>,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
    /// Sources of the model that are approximate ("Fuente aproximada", see `models::DOUBTFUL`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub doubtful: Vec<String>,
    /// `Some(false)` when the model is not meant for you (see `models::NEEDS`): it is not
    /// proposed as the one that fits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposable: Option<bool>,
}

/// An ancient group (AADR label) and how near it is.
#[derive(Clone, Debug, Serialize)]
pub struct GroupMatch {
    pub group_id: String,
    pub period: String,
    pub cultures: Vec<String>,
    pub country: String,
    pub country_code: Option<String>,
    /// World region of the place (`dna_core::world`), if known.
    pub region: Option<String>,
    /// The most frequent place of its people.
    pub locality: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub date_bp: u32,
    /// Oldest and newest of its people.
    pub date_from: u32,
    pub date_to: u32,
    pub people: u32,
    /// Positions read in its people's genomes, added up.
    pub snps: u32,
    /// Genetic distance from you to the centre of the group (see `distance`): the lower, the
    /// more alike.
    pub distance: f64,
    /// First two principal components of the centre of the group.
    pub pc: [f32; 2],
    /// Place among all the groups compared (1 = most alike).
    pub rank: u32,
    pub outlier: bool,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct IndividualMatch {
    pub genetic_id: String,
    pub individual_id: String,
    pub group_id: String,
    pub period: String,
    pub cultures: Vec<String>,
    pub country: String,
    pub country_code: Option<String>,
    pub region: Option<String>,
    pub locality: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub date_bp: u32,
    pub date_sd: Option<u32>,
    pub date_text: String,
    pub sex: String,
    pub data_type: String,
    /// Positions read in their genome (the more, the more precise their place).
    pub snps: u32,
    pub distance: f64,
    pub pc: [f32; 2],
    pub rank: u32,
    pub assessment: String,
    pub publication: String,
    pub doi: String,
    pub y_haplogroup: String,
    pub mt_haplogroup: String,
    pub outlier: bool,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Coverage {
    /// Autosomal AADR positions.
    pub aadr_snps: u32,
    /// Of them, read in your file (or deduced) and usable.
    pub snps_used: u32,
    pub snps_imputed: u32,
    /// Of them, with weights in the principal components (where you are placed).
    pub snps_compared: u32,
    pub ambiguous: u32,
    pub mismatched: u32,
    /// Calls of the file placed on GRCh37.
    pub placed: u32,
    /// Ancient people and groups compared.
    pub people: u32,
    pub groups: u32,
    /// Ancient people left out for having too few positions read.
    pub people_too_few: u32,
    pub present_day_skipped: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AncientReport {
    pub aadr_version: String,
    pub chip: bool,
    pub lifted: bool,
    pub imputed_positions: u64,
    /// Every published model, fitted (or not available) for you. Saved reports of the first
    /// version have a `components` field (the European model only) instead.
    pub models: Vec<ModelFit>,
    /// Your first two principal components.
    pub you_pc: [f32; 2],
    pub groups: Vec<GroupMatch>,
    pub individuals: Vec<IndividualMatch>,
    pub coverage: Coverage,
    pub bases_used: Vec<BaseUse>,
    /// The peoples of history (see `peoples`); absent in reports saved before them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peoples: Option<peoples::PeoplesReport>,
    /// The program's world model of ancient sources: the sources of all the published models
    /// rotated at once (see `world_model`); absent in reports saved before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world: Option<world_model::WorldModel>,
}

/// Positions read in an ancient genome needed for each level.
const GOOD_SNPS: u32 = 100_000;
const FAIR_SNPS: u32 = 20_000;
/// People with fewer positions are not listed at all: their place is mostly noise.
const MIN_SNPS: u32 = 2_000;
/// Positions of your file placed among the components needed for each level.
const YOU_GOOD: u32 = 100_000;
const YOU_FAIR: u32 = 20_000;
/// Listed per reliability level: the most alike overall, and the most alike of each period
/// and of each world region.
const TOP: usize = 60;
const TOP_PER_PERIOD: usize = 8;
const TOP_PER_REGION: usize = 10;
const TOP_GROUPS: usize = 40;
const TOP_GROUPS_PER_PERIOD: usize = 5;
const TOP_GROUPS_PER_REGION: usize = 5;

/// AADR quality in three steps: 0 = pass, 1 = provisional or questionable, 2 = critical or
/// failed (also used by the Haplogroups section).
pub fn assessment_rank(a: &str) -> u8 {
    let a = a.to_ascii_lowercase();
    if a.contains("critical") || a.contains("fail") {
        2
    } else if a.contains("questionable") || a.contains("provisional") {
        1
    } else {
        0
    }
}

/// The AADR's quality assessment of the ancient genome: "Pass" Fiable, provisional or
/// questionable Con dudas, critical or failed Poco fiable. Positions read (the genome's and
/// yours) are only shown as reasons.
pub fn judge_person(snps: u32, assessment: &str, you: u32) -> (Reliability, Vec<String>) {
    // The level is the AADR's own quality assessment (decided by the author, 25-nov: the
    // level comes from what the database says). Positions read stay as reasons only.
    let mut reasons = vec![if snps >= GOOD_SNPS { "many_snps" } else if snps >= FAIR_SNPS { "some_snps" } else { "few_snps" }.to_string()];
    let r = match assessment_rank(assessment) {
        0 => {
            reasons.push("quality_pass".into());
            Reliability::Good
        }
        1 => {
            reasons.push("quality_questionable".into());
            Reliability::Fair
        }
        _ => {
            reasons.push("quality_critical".into());
            Reliability::Poor
        }
    };
    if you < YOU_GOOD {
        reasons.push(if you < YOU_FAIR { "you_few_snps" } else { "you_some_snps" }.into());
    }
    (r, reasons)
}

/// A group: the AADR assesses people, not groups, so the group takes the assessment most of
/// its people have (decided by the author, 25-nov); a tie takes the lower one. Positions and
/// number of people stay as reasons.
pub fn judge_group(snps: u32, people: u32, you: u32, assessments: &[&str]) -> (Reliability, Vec<String>) {
    let mut reasons = vec![if people >= 2 { "several_people" } else { "one_person" }.to_string()];
    reasons.push(if snps >= GOOD_SNPS { "many_snps" } else if snps >= FAIR_SNPS { "some_snps" } else { "few_snps" }.into());
    let mut counts = [0usize; 3];
    for a in assessments {
        counts[assessment_rank(a).min(2) as usize] += 1;
    }
    // The most common rank; on a tie, the higher rank (the worse quality).
    let rank = (0..3).max_by_key(|&k| (counts[k], k)).unwrap_or(0);
    let r = match rank {
        0 => {
            reasons.push("quality_pass".into());
            Reliability::Good
        }
        1 => {
            reasons.push("quality_questionable".into());
            Reliability::Fair
        }
        _ => {
            reasons.push("quality_critical".into());
            Reliability::Poor
        }
    };
    if you < YOU_GOOD {
        reasons.push(if you < YOU_FAIR { "you_few_snps" } else { "you_some_snps" }.into());
    }
    (r, reasons)
}

/// p-value of the fit from which a model fits (as in the papers) and below which it clearly
/// does not.
const FITS: f64 = 0.05;
const FITS_BARELY: f64 = 0.01;

/// A model: Fiable when it fits (p ≥ 0.05), every share is known to within 5 points and many
/// positions were used. Con dudas: it fits only barely (p ≥ 0.01) or the shares are known to
/// within 10 points. Poco fiable: it does not fit (what it leaves unexplained is too much to be
/// chance), the shares are imprecise or few positions. Mostly deduced by imputation: one level
/// lower.
pub fn judge_model(snps: u32, imputed: u32, se: &[f64], p: f64, dropped: bool) -> (Reliability, Vec<String>) {
    // The level is only the fit of the model, as the papers read it (decided by the author,
    // 25-nov); precision, positions and imputation stay as reasons.
    let worst = se.iter().copied().filter(|x| x.is_finite()).fold(0.0, f64::max);
    let mut reasons = Vec::new();
    let r = if p >= FITS {
        reasons.push("fits".to_string());
        Reliability::Good
    } else if p >= FITS_BARELY {
        reasons.push("fits_barely".to_string());
        Reliability::Fair
    } else {
        reasons.push("does_not_fit".to_string());
        Reliability::Poor
    };
    if se.iter().any(|x| !x.is_finite()) || worst > 0.10 {
        reasons.push("very_imprecise".into());
    } else if worst > 0.05 {
        reasons.push("imprecise".into());
    } else {
        reasons.push("precise".into());
    }
    if snps < 10_000 {
        reasons.push("model_few_snps".into());
    } else if snps < 50_000 {
        reasons.push("model_some_snps".into());
    } else {
        reasons.push("model_many_snps".into());
    }
    if imputed * 2 > snps {
        reasons.push("mostly_imputed".into());
    }
    if dropped {
        reasons.push("dropped_source".into());
    }
    reasons.push("model_simplification".into());
    (r, reasons)
}

/// The rules of `models::DOUBTFUL` and `models::NEEDS` on a fitted model. A source of
/// `models::DOUBTFUL` that has a share (above 1 %) is said ("Fuente aproximada", and its
/// reason) but does not change the level: that comes only from the fit (decided by the
/// author). A model that needs some sources (the Indigenous ones in the Americas) when they
/// sum to less than the minimum is not meant for you: Poco fiable, not proposable, with its
/// reason.
fn apply_rules(fit: &mut ModelFit) {
    let share = |key: &str| fit.parts.iter().find(|p| p.key == key && !p.dropped).map(|p| p.share).unwrap_or(0.0);
    let doubtful: Vec<String> = models::DOUBTFUL.iter().filter(|(m, k)| *m == fit.id && share(k) > 0.01).map(|(_, k)| k.to_string()).collect();
    let unmet = models::NEEDS.iter().any(|(m, keys, min)| *m == fit.id && keys.iter().map(|k| share(k)).sum::<f64>() < *min);
    if unmet {
        fit.proposable = Some(false);
        fit.reliability = Reliability::Poor;
        fit.reasons.insert(0, "no_indigenous".into());
    } else if !doubtful.is_empty() {
        fit.reasons.insert(0, "doubtful_source".into());
    }
    fit.doubtful = doubtful;
}

/// Positions where an imputation should keep the deduced genotype even without the
/// alternative allele (autosomal, unambiguous AADR positions), so this section sees both.
pub fn imputation_sites(store: &Store) -> Vec<(u8, u32)> {
    match Aadr::open(store, AADR) {
        Ok(Some(a)) => a.snps.iter().filter(|s| (1..=22).contains(&s.chrom) && !calls::ambiguous(s.a1, s.a2)).map(|s| (s.chrom, s.pos)).collect(),
        _ => Vec::new(),
    }
}

fn usable(s: &Sample) -> bool {
    s.best && assessment_rank(&s.assessment) < 2
}

/// People of a group in the models: at most this many, those with most positions read (so
/// the counts fit in a byte and a big present-day group does not slow everything down).
pub const MAX_PER_GROUP: usize = 40;

/// The usable people of some AADR groups, those with most positions first, at most
/// `MAX_PER_GROUP`; `exclude` leaves out one person (to test the models on AADR people).
pub fn group_members(aadr: &Aadr, labels: &[&str], exclude: Option<&str>) -> Vec<u32> {
    let mut who: Vec<&Sample> = aadr
        .samples
        .iter()
        .filter(|s| usable(s) && models::belongs(labels, &s.group_id, &s.individual_id) && exclude != Some(s.individual_id.as_str()))
        .collect();
    who.sort_by(|a, b| b.snps.cmp(&a.snps).then(a.idx.cmp(&b.idx)));
    who.truncate(MAX_PER_GROUP);
    who.iter().map(|s| s.idx).collect()
}

/// Allele-1 copies and alleles of each group (lists of AADR records) at the positions `snps`
/// (indices of the AADR positions), reading every record once.
pub fn group_counts(aadr: &Aadr, snps: &[u32], groups: &[Vec<u32>], cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Vec<qpadm::Pop>, AncientError> {
    let n = snps.len();
    let mut of: HashMap<u32, Vec<usize>> = HashMap::new();
    for (g, who) in groups.iter().enumerate() {
        for &i in who {
            of.entry(i).or_default().push(g);
        }
    }
    let pops: Vec<std::sync::Mutex<qpadm::Pop>> = groups.iter().map(|_| std::sync::Mutex::new(qpadm::Pop::new(n))).collect();
    let idx: Vec<u32> = of.keys().copied().collect();
    // Eight readers: the peoples of each era add about a hundred groups to count.
    aadr.scan(
        &idx,
        8,
        &|i, rec| {
            let two = aadr.samples[i as usize].diploid;
            let mut c = vec![0u8; n];
            let mut a = vec![0u8; n];
            for (k, &j) in snps.iter().enumerate() {
                match dna_db::aadr::genotype(rec, j as usize) {
                    3 => {}
                    v if two => {
                        c[k] = v;
                        a[k] = 2;
                    }
                    // One read per position: 0 or 2 copies (a 1 would be an error).
                    1 => {}
                    v => {
                        c[k] = v / 2;
                        a[k] = 1;
                    }
                }
            }
            for &g in &of[&i] {
                let mut p = pops[g].lock().unwrap();
                for k in 0..n {
                    p.copies[k] += c[k];
                    p.alleles[k] += a[k];
                }
            }
        },
        cancelled,
    )?;
    if cancelled() {
        return Err(AncientError::Cancelled);
    }
    Ok(pops.into_iter().map(|p| p.into_inner().unwrap()).collect())
}

fn mean(v: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = v.fold((0.0, 0usize), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / n as f64)
}

/// Whether the file has a place among the components: `Pca::place` needs more than four
/// positions per component.
fn placed(you: &Coords) -> bool {
    you.positions as usize > K * 4
}

/// Euclidean distance between two places among the components.
fn distance(a: &[f32; K], b: &[f32; K]) -> f64 {
    a.iter().zip(b).map(|(x, y)| ((x - y) as f64).powi(2)).sum::<f64>().sqrt()
}

/// A group of a model as found in the AADR: the labels it has people of (a single person as
/// "I8726 (Iran_ShahriSokhta_BA2-2)"), how many and where.
fn source_group(aadr: &Aadr, key: &str, labels: &[&str], who: &[u32]) -> SourceGroup {
    let ss: Vec<&Sample> = who.iter().map(|&i| &aadr.samples[i as usize]).collect();
    SourceGroup {
        key: key.to_string(),
        groups: labels
            .iter()
            .filter_map(|l| match l.strip_prefix('@') {
                Some(id) => ss.iter().find(|s| s.individual_id == id).map(|s| format!("{id} ({})", s.group_id)),
                None => ss.iter().any(|s| s.group_id == *l).then(|| l.to_string()),
            })
            .collect(),
        people: ss.len() as u32,
        lat: mean(ss.iter().filter_map(|s| s.lat)).unwrap_or(0.0),
        lon: dna_core::world::mean_longitude(ss.iter().filter_map(|s| s.lon)).unwrap_or(0.0),
        date_bp: mean(ss.iter().filter_map(|s| s.date_bp.map(f64::from))).unwrap_or(0.0).round() as u32,
    }
}

/// The groups of every model and every people of history, counted at your positions reading
/// each AADR record once.
struct Counted {
    /// Every distinct group of the models (its labels), its people and counts.
    groups: Vec<&'static [&'static str]>,
    members: Vec<Vec<u32>>,
    pops: Vec<qpadm::Pop>,
    /// The peoples, and the counts of those with enough people (in their order).
    peoples: Vec<peoples::Found>,
    people_pops: Vec<qpadm::Pop>,
    /// The peoples of each era (`eras::ERAS`), and the counts of those of them whose people are
    /// not those of `peoples`.
    eras: Vec<EraCounted>,
    era_pops: Vec<qpadm::Pop>,
}

/// Where the counts of a people of one era are.
#[derive(Clone, Copy)]
enum PopAt {
    /// The same people as in the mixtures of all eras: `people_pops[i]`.
    All(usize),
    /// `era_pops[i]`.
    Era(usize),
}

/// The peoples of one era and where their counts are (`None` for those with too few people).
struct EraCounted {
    era: &'static str,
    found: Vec<peoples::Found>,
    at: Vec<Option<PopAt>>,
}

impl Counted {
    fn era_pops_of(&self, e: &EraCounted) -> Vec<Option<&qpadm::Pop>> {
        e.at.iter()
            .map(|a| {
                a.map(|a| match a {
                    PopAt::All(i) => &self.people_pops[i],
                    PopAt::Era(i) => &self.era_pops[i],
                })
            })
            .collect()
    }
}

fn count(aadr: &Aadr, calls: &Calls, exclude: Option<&str>, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Counted, AncientError> {
    let mut groups: Vec<&'static [&'static str]> = Vec::new();
    for m in models::MODELS {
        for gr in m.sources.iter().chain(m.right) {
            if !groups.contains(&gr.labels) {
                groups.push(gr.labels);
            }
        }
    }
    for g in world_model::extra_groups() {
        if !groups.contains(&g.labels) {
            groups.push(g.labels);
        }
    }
    let members: Vec<Vec<u32>> = groups.iter().map(|labels| group_members(aadr, labels, exclude)).collect();
    let found = peoples::find(aadr, exclude);
    let with: Vec<&peoples::Found> = found.iter().filter(|f| !f.members.is_empty()).collect();
    // The peoples of each era: a people whose people are those of all eras reuses its counts,
    // and the same people of an era are counted once (in the same reading of the AADR).
    let mut extra: Vec<Vec<u32>> = Vec::new();
    let mut eras = Vec::new();
    for &era in eras::ERAS {
        let found = eras::find(aadr, exclude, era);
        let at = found
            .iter()
            .map(|f| {
                if f.members.is_empty() {
                    return None;
                }
                if let Some(i) = with.iter().position(|w| w.def.key == f.def.key && w.members == f.members) {
                    return Some(PopAt::All(i));
                }
                Some(PopAt::Era(extra.iter().position(|m| *m == f.members).unwrap_or_else(|| {
                    extra.push(f.members.clone());
                    extra.len() - 1
                })))
            })
            .collect();
        eras.push(EraCounted { era, found, at });
    }
    let all: Vec<Vec<u32>> = members.iter().cloned().chain(with.iter().map(|f| f.members.clone())).chain(extra.iter().cloned()).collect();
    let snps: Vec<u32> = calls.list.iter().map(|c| c.snp).collect();
    let mut pops = group_counts(aadr, &snps, &all, cancelled)?;
    let era_pops = pops.split_off(groups.len() + with.len());
    let people_pops = pops.split_off(groups.len());
    Ok(Counted { groups, members, pops, peoples: found, people_pops, eras, era_pops })
}

/// Fit every published model to your calls. A model whose sources are missing from the
/// installed AADR, or that has too few positions in common with your file, is listed without
/// shares.
fn fit_models(aadr: &Aadr, calls: &Calls, counted: &Counted) -> Vec<ModelFit> {
    let (groups, members, pops) = (&counted.groups, &counted.members, &counted.pops);
    let target: Vec<u8> = calls.list.iter().map(|c| c.copies).collect();
    let block: Vec<u32> = calls.list.iter().map(|c| c.snp / QP_BLOCK).collect();
    let at = |labels: &[&str]| groups.iter().position(|g| *g == labels).expect("group of a model");

    let mut out = Vec::new();
    for m in models::MODELS {
        let src: Vec<usize> = m.sources.iter().map(|s| at(s.labels)).collect();
        let right: Vec<usize> = m.right.iter().map(|r| at(r.labels)).collect();
        let mut fit = ModelFit {
            id: m.id.into(),
            regions: m.regions.iter().map(|r| r.to_string()).collect(),
            paper: m.paper.into(),
            doi: m.doi.into(),
            parts: Vec::new(),
            sources: m.sources.iter().zip(&src).map(|(s, &i)| source_group(aadr, s.key, s.labels, &members[i])).collect(),
            right: m
                .right
                .iter()
                .zip(&right)
                .map(|(r, &i)| source_group(aadr, r.key, r.labels, &members[i]).groups.join(" + "))
                .filter(|s| !s.is_empty())
                .collect(),
            snps: 0,
            snps_imputed: 0,
            blocks: 0,
            chisq: None,
            dof: 0,
            p_value: None,
            reliability: Reliability::Poor,
            reasons: Vec::new(),
            doubtful: Vec::new(),
            proposable: None,
        };
        if src.iter().any(|&i| members[i].is_empty()) {
            fit.reasons.push("missing_sources".into());
            out.push(fit);
            continue;
        }
        // Outgroups the installed AADR does not have are left out (the model may still have
        // enough of them).
        let right: Vec<usize> = right.into_iter().filter(|&i| !members[i].is_empty()).collect();
        // A source whose share comes out below zero is dropped and the rest fitted again, as
        // the papers do: you have none of it that the model can tell apart.
        let mut active: Vec<usize> = (0..src.len()).collect();
        let result = loop {
            let s: Vec<&qpadm::Pop> = active.iter().map(|&j| &pops[src[j]]).collect();
            let r: Vec<&qpadm::Pop> = right.iter().map(|&i| &pops[i]).collect();
            let Some(f) = qpadm::fit(&target, &block, &s, &r) else { break None };
            match f.weights.iter().enumerate().filter(|(_, w)| **w < 0.0).min_by(|a, b| a.1.total_cmp(b.1)) {
                Some((j, _)) if active.len() > 1 => {
                    active.remove(j);
                }
                _ => break Some(f),
            }
        };
        let Some(f) = result else {
            fit.reasons.push("too_few_snps".into());
            out.push(fit);
            continue;
        };
        let used: Vec<&qpadm::Pop> = active.iter().map(|&j| &pops[src[j]]).chain(right.iter().map(|&i| &pops[i])).collect();
        let imputed = (0..target.len()).filter(|&k| calls.list[k].imputed && used.iter().all(|p| p.alleles[k] > 0)).count() as u32;
        fit.parts = m
            .sources
            .iter()
            .enumerate()
            .map(|(j, s)| match active.iter().position(|&a| a == j) {
                Some(a) => Component { key: s.key.into(), share: f.weights[a], se: f.se[a].is_finite().then_some(f.se[a]), dropped: false },
                None => Component { key: s.key.into(), share: 0.0, se: None, dropped: true },
            })
            .collect();
        let dropped = active.len() < src.len();
        let (reliability, reasons) = judge_model(f.snps as u32, imputed, &f.se, f.p, dropped);
        fit.snps = f.snps as u32;
        fit.snps_imputed = imputed;
        fit.blocks = f.blocks as u32;
        fit.chisq = Some(f.chisq);
        fit.dof = f.dof as u32;
        fit.p_value = Some(f.p);
        fit.reliability = reliability;
        fit.reasons = reasons;
        apply_rules(&mut fit);
        out.push(fit);
    }
    out
}

/// The peoples of history of every part of the world fitted to you.
fn fit_peoples(aadr: &Aadr, calls: &Calls, counted: &Counted, cancelled: &(dyn Fn() -> bool + Sync)) -> peoples::PeoplesReport {
    let model_group = |labels: &[&str]| counted.groups.iter().position(|g| *g == labels).map(|i| (&counted.pops[i], counted.members[i].as_slice()));
    let of = peoples::pops_of(&counted.peoples, &counted.people_pops);
    peoples::fit_all(aadr, calls, &counted.peoples, &of, &model_group, false, world_model::threads(), cancelled)
}

/// The world models (ancient sources and peoples of history): `None` when cancelled.
fn fit_world(aadr: &Aadr, calls: &Calls, counted: &Counted, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<(world_model::WorldModel, peoples::PeopleFit)> {
    let model_group = |labels: &[&str]| counted.groups.iter().position(|g| *g == labels).map(|i| (&counted.pops[i], counted.members[i].as_slice()));
    let sources = world_model::fit_sources(aadr, calls, &model_group, cancelled)?;
    let of = peoples::pops_of(&counted.peoples, &counted.people_pops);
    let peoples = world_model::fit_peoples(aadr, calls, &counted.peoples, &of, &model_group, false, world_model::threads(), cancelled)?;
    Some((sources, peoples))
}

/// The peoples of history era by era (`eras`): the same fits (areas and world) with only the
/// peoples of each era, the eras at once on their own threads. Empty when cancelled.
fn fit_by_era(aadr: &Aadr, calls: &Calls, counted: &Counted, cancelled: &(dyn Fn() -> bool + Sync)) -> Vec<peoples::PeriodPeoples> {
    let model_group = |labels: &[&str]| counted.groups.iter().position(|g| *g == labels).map(|i| (&counted.pops[i], counted.members[i].as_slice()));
    let threads = world_model::threads();
    let out: Vec<Option<peoples::PeriodPeoples>> = std::thread::scope(|s| {
        let runs: Vec<_> = counted
            .eras
            .iter()
            .map(|e| {
                let model_group = &model_group;
                s.spawn(move || {
                    let of = counted.era_pops_of(e);
                    let areas = peoples::fit_all(aadr, calls, &e.found, &of, model_group, true, threads, cancelled);
                    let world = world_model::fit_peoples(aadr, calls, &e.found, &of, model_group, true, threads, cancelled)?;
                    Some(peoples::PeriodPeoples {
                        period: e.era.into(),
                        peoples: e.found.iter().filter(|f| !f.members.is_empty()).map(|f| f.def.key.to_string()).collect(),
                        infos: e.found.iter().filter(|f| f.info.people > 0).map(|f| f.info.clone()).collect(),
                        fits: areas.fits,
                        world: Some(world),
                    })
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().expect("fit of an era")).collect()
    });
    if cancelled() || out.iter().any(Option::is_none) {
        return Vec::new();
    }
    out.into_iter().flatten().collect()
}

pub fn analyse(g: &Genome, store: &Store, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<AncientReport, AncientError> {
    analyse_excluding(g, store, None, cancelled)
}

/// The analysis leaving one AADR person (`individual_id`) out of every group: to test the
/// models on the AADR people themselves.
pub fn analyse_excluding(g: &Genome, store: &Store, exclude: Option<&str>, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<AncientReport, AncientError> {
    let aadr = Aadr::open(store, AADR)?.ok_or(AncientError::MissingAadr)?;
    let calls = Calls::new(g, &aadr, store).ok_or(AncientError::NoLiftover)?;
    let counted = count(&aadr, &calls, exclude, cancelled)?;
    let models = fit_models(&aadr, &calls, &counted);
    // The peoples, the world model and the eras only read what was counted: at once, each on
    // its own threads (each one on few threads: one after the other they left most cores idle).
    // Every fit is the same as one after the other.
    let (mut peoples, world, by_period) = std::thread::scope(|s| {
        let world = s.spawn(|| fit_world(&aadr, &calls, &counted, cancelled));
        let eras = s.spawn(|| fit_by_era(&aadr, &calls, &counted, cancelled));
        let peoples = fit_peoples(&aadr, &calls, &counted, cancelled);
        (peoples, world.join().expect("world model"), eras.join().expect("peoples by era"))
    });
    peoples.by_period = by_period;
    drop(counted);
    if cancelled() {
        return Err(AncientError::Cancelled);
    }
    let (world, world_peoples) = match world {
        Some((w, p)) => (Some(w), Some(p)),
        None => (None, None),
    };
    peoples.world = world_peoples;
    if cancelled() {
        return Err(AncientError::Cancelled);
    }

    // Where you fall among the components, and every ancient person's distance to you.
    let (pca, coords) = aadr.pca()?;
    let you: Coords = pca.place(calls.list.iter().map(|c| (c.snp as usize, c.copies)));
    drop(pca);
    let present_day = aadr.samples.iter().filter(|s| s.best && s.present_day()).count() as u32;
    // Too few positions to place you among the components (`Pca::place` leaves you at the
    // centre): no list of the closest, not one that looks like any other.
    let (people, groups, too_few) = if placed(&you) { nearest(&aadr, &coords, &you, exclude) } else { (Vec::new(), Vec::new(), 0) };
    if cancelled() {
        return Err(AncientError::Cancelled);
    }
    let coverage = Coverage {
        aadr_snps: aadr.snps.iter().filter(|s| (1..=22).contains(&s.chrom)).count() as u32,
        snps_used: calls.list.len() as u32,
        snps_imputed: calls.imputed(),
        snps_compared: you.positions,
        ambiguous: calls.ambiguous,
        mismatched: calls.mismatched,
        placed: calls.placed,
        people: people.len() as u32,
        groups: groups.len() as u32,
        people_too_few: too_few,
        present_day_skipped: present_day,
    };
    let individuals = shortlist(people, |p| (p.reliability, p.period.as_str(), p.region.as_deref()), TOP, TOP_PER_PERIOD, TOP_PER_REGION);
    let groups = shortlist(groups, |g| (g.reliability, g.period.as_str(), g.region.as_deref()), TOP_GROUPS, TOP_GROUPS_PER_PERIOD, TOP_GROUPS_PER_REGION);

    let mut bases_used = Vec::new();
    let mut used = |id: &str| {
        if store.is_current(id) {
            bases_used.push(BaseUse { id: id.into(), version: store.installed(id).map(|i| i.version).unwrap_or_default() });
        }
    };
    used(AADR);
    if g.imputed_count() > 0 {
        used("imputation_panel");
    }
    match g.build {
        dna_core::Build::GRCh36 => used("liftover_grch36"),
        dna_core::Build::GRCh38 => used("liftover_grch38"),
        _ => {}
    }
    Ok(AncientReport {
        aadr_version: store.installed(AADR).map(|i| i.version).unwrap_or_default(),
        chip: g.format.is_chip(),
        lifted: calls.lifted,
        imputed_positions: g.imputed_count() as u64,
        models,
        you_pc: [you.pc[0], you.pc[1]],
        groups,
        individuals,
        coverage,
        bases_used,
        peoples: Some(peoples),
        world,
    })
}

/// Cada persona y cada grupo antiguos por su distancia a ti (`you`, tu sitio entre los
/// componentes), de más a menos cercanos, y cuántas personas se quedan fuera por tener muy
/// pocas posiciones. `exclude` (un id de persona) la saca de la lista y del centro de su grupo,
/// para las herramientas de desarrollo que prueban el apartado con personas de la AADR (si no,
/// la persona sale la primera, a distancia cero de sí misma).
pub(crate) fn nearest(aadr: &Aadr, coords: &[Coords], you: &Coords, exclude: Option<&str>) -> (Vec<IndividualMatch>, Vec<GroupMatch>, u32) {
    let mut people: Vec<IndividualMatch> = Vec::new();
    let mut too_few = 0u32;
    let mut by_group: BTreeMap<&str, Vec<&Sample>> = BTreeMap::new();
    let listed = |s: &&Sample| s.best && !s.present_day() && s.date_bp.is_some() && !periods::is_archaic(&s.group_id) && exclude != Some(s.individual_id.as_str());
    for s in aadr.samples.iter().filter(listed) {
        let c = &coords[s.idx as usize];
        let region = dna_core::world::world_region_of(&s.country, s.lat, s.lon);
        if c.positions < MIN_SNPS {
            too_few += 1;
            continue;
        }
        if assessment_rank(&s.assessment) < 2 {
            by_group.entry(s.group_id.as_str()).or_default().push(s);
        }
        let (reliability, mut reasons) = judge_person(c.positions, &s.assessment, you.positions);
        let outlier = periods::is_outlier(&s.group_id);
        if outlier {
            reasons.push("outlier".into());
        }
        people.push(IndividualMatch {
            genetic_id: s.genetic_id.clone(),
            individual_id: s.individual_id.clone(),
            group_id: s.group_id.clone(),
            period: periods::period(&s.group_id, s.date_bp, region).into(),
            cultures: periods::cultures(&s.group_id),
            country: s.country.clone(),
            country_code: countries::code(&s.country).map(String::from),
            region: region.map(String::from),
            locality: s.locality.clone(),
            lat: s.lat,
            lon: s.lon,
            date_bp: s.date_bp.unwrap_or(0),
            date_sd: s.date_sd,
            date_text: s.date_text.clone(),
            sex: s.sex.clone(),
            data_type: s.data_type.clone(),
            snps: c.positions,
            distance: distance(&you.pc, &c.pc),
            pc: [c.pc[0], c.pc[1]],
            rank: 0,
            assessment: s.assessment.clone(),
            publication: s.publication.clone(),
            doi: s.doi.clone(),
            y_haplogroup: s.y_haplogroup.clone(),
            mt_haplogroup: s.mt_haplogroup.clone(),
            outlier,
            reliability,
            reasons,
        });
    }
    people.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    for (i, p) in people.iter_mut().enumerate() {
        p.rank = i as u32 + 1;
    }

    let mut groups: Vec<GroupMatch> = Vec::new();
    for (gid, ss) in &by_group {
        // The centre of the group, each person weighted by the positions read.
        let mut centre = [0f64; K];
        let mut weight = 0f64;
        for s in ss {
            let c = &coords[s.idx as usize];
            let w = (c.positions as f64).sqrt();
            for k in 0..K {
                centre[k] += w * c.pc[k] as f64;
            }
            weight += w;
        }
        let centre: [f32; K] = std::array::from_fn(|k| (centre[k] / weight) as f32);
        let snps: u32 = ss.iter().map(|s| coords[s.idx as usize].positions).sum();
        let assessments: Vec<&str> = ss.iter().map(|s| s.assessment.as_str()).collect();
        let (reliability, mut reasons) = judge_group(snps, ss.len() as u32, you.positions, &assessments);
        let outlier = periods::is_outlier(gid);
        if outlier {
            reasons.push("outlier".into());
        }
        let dates: Vec<u32> = ss.iter().filter_map(|s| s.date_bp).collect();
        let mut places: HashMap<&str, usize> = HashMap::new();
        for s in ss {
            *places.entry(s.locality.as_str()).or_default() += 1;
        }
        let locality = places.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0))).map(|(l, _)| l.to_string()).unwrap_or_default();
        let date_bp = mean(dates.iter().map(|&d| d as f64)).unwrap_or(0.0).round() as u32;
        let country = ss[0].country.clone();
        let (lat, lon) = (mean(ss.iter().filter_map(|s| s.lat)), dna_core::world::mean_longitude(ss.iter().filter_map(|s| s.lon)));
        let region = dna_core::world::world_region_of(&country, lat, lon);
        groups.push(GroupMatch {
            group_id: gid.to_string(),
            period: periods::period(gid, Some(date_bp), region).into(),
            cultures: periods::cultures(gid),
            country_code: countries::code(&country).map(String::from),
            region: region.map(String::from),
            country,
            locality,
            lat,
            lon,
            date_bp,
            date_from: dates.iter().copied().max().unwrap_or(0),
            date_to: dates.iter().copied().min().unwrap_or(0),
            people: ss.len() as u32,
            snps,
            distance: distance(&you.pc, &centre),
            pc: [centre[0], centre[1]],
            rank: 0,
            outlier,
            reliability,
            reasons,
        });
    }
    groups.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    for (i, g) in groups.iter_mut().enumerate() {
        g.rank = i as u32 + 1;
    }
    (people, groups, too_few)
}

/// Of a list sorted from most to least alike, keep per reliability level the first `top`,
/// the first `per_period` of each period and the first `per_region` of each world region (in
/// the same order), so every period and region can be looked at on its own.
fn shortlist<T>(list: Vec<T>, key: impl Fn(&T) -> (Reliability, &str, Option<&str>), top: usize, per_period: usize, per_region: usize) -> Vec<T> {
    let mut seen: HashMap<Reliability, usize> = HashMap::new();
    let mut seen_period: HashMap<(Reliability, String), usize> = HashMap::new();
    let mut seen_region: HashMap<(Reliability, String), usize> = HashMap::new();
    list.into_iter()
        .filter(|x| {
            let (r, p, region) = key(x);
            let a = seen.entry(r).or_default();
            let b = seen_period.entry((r, p.to_string())).or_default();
            let c = seen_region.entry((r, region.unwrap_or("").to_string())).or_default();
            *a += 1;
            *b += 1;
            *c += 1;
            *a <= top || *b <= per_period || *c <= per_region
        })
        .collect()
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_world;
