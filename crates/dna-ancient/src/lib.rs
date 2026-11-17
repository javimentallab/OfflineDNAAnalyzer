//! Ancient populations section, with the Allen Ancient DNA Resource (AADR):
//!
//! * your shares of the three-component model of European prehistory (western
//!   hunter-gatherers, Anatolian farmers, steppe herders; see `model`);
//! * the ancient groups and people whose DNA is most like yours, with their date and place:
//!   the nearest to you among the principal components of the AADR (computed when it is
//!   imported, see `dna_db::aadr_pca`). Being alike is not descending from them.
//!
//! Everything on GRCh37; files on other builds are moved with the UCSC chains.

pub mod calls;
pub mod countries;
pub mod model;
pub mod periods;

use calls::Calls;
use dna_core::{Format, Genome};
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

/// The source groups of the three-component model, as the AADR labels them. Western
/// hunter-gatherers: Mesolithic and late Upper Palaeolithic people of western and central
/// Europe (Loschbour, La Braña, Bichon, Villabruna…); Anatolian farmers: Neolithic
/// north-western Anatolia (Barcın, Menteşe; Mathieson et al. 2015); steppe: Yamnaya of
/// Samara (Haak et al. 2015).
pub const SOURCES: &[(&str, &[&str])] = &[
    (
        "whg",
        &[
            "Luxembourg_Loschbour_Mesolithic",
            "Spain_Mesolithic",
            "France_Mesolithic",
            "Belgium_Mesolithic",
            "England_Mesolithic",
            "Switzerland_Epipaleolithic",
            "Italy_Veneto_Epigravettian",
            "Germany_FalkensteinHohle_Mesolithic",
            "Germany_BadDurrenberg_Mesolithic",
            "Germany_Ofnet_Mesolithic",
            "Germany_Bottendorf_Mesolithic",
        ],
    ),
    ("anatolia_n", &["Turkey_N"]),
    ("steppe", &["Russia_Samara_EBA_Yamnaya"]),
];

/// Minimum alleles seen in a source for a position to count.
const MIN_ALLELES: f32 = 4.0;

#[derive(Clone, Debug, Serialize)]
pub struct Component {
    /// `whg`, `anatolia_n` or `steppe`.
    pub key: String,
    pub share: f64,
    pub se: Option<f64>,
}

/// A source group of the model, for the map.
#[derive(Clone, Debug, Serialize)]
pub struct SourceGroup {
    pub key: String,
    pub groups: Vec<String>,
    pub people: u32,
    pub lat: f64,
    pub lon: f64,
    pub date_bp: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct Components {
    pub parts: Vec<Component>,
    /// Positions used: read or deduced in your file and seen in the three sources.
    pub snps: u32,
    pub snps_imputed: u32,
    pub blocks: u32,
    pub sources: Vec<SourceGroup>,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
}

/// An ancient group (AADR label) and how near it is.
#[derive(Clone, Debug, Serialize)]
pub struct GroupMatch {
    pub group_id: String,
    pub period: String,
    pub cultures: Vec<String>,
    pub country: String,
    pub country_code: Option<String>,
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
    pub components: Option<Components>,
    /// Your first two principal components.
    pub you_pc: [f32; 2],
    pub groups: Vec<GroupMatch>,
    pub individuals: Vec<IndividualMatch>,
    pub coverage: Coverage,
    pub bases_used: Vec<BaseUse>,
}

/// Positions read in an ancient genome needed for each level.
const GOOD_SNPS: u32 = 100_000;
const FAIR_SNPS: u32 = 20_000;
/// People with fewer positions are not listed at all: their place is mostly noise.
const MIN_SNPS: u32 = 2_000;
/// Positions of your file placed among the components needed for each level.
const YOU_GOOD: u32 = 100_000;
const YOU_FAIR: u32 = 20_000;
/// Listed per reliability level: the most alike overall, and the most alike of each period.
const TOP: usize = 60;
const TOP_PER_PERIOD: usize = 8;
const TOP_GROUPS: usize = 40;
const TOP_GROUPS_PER_PERIOD: usize = 5;

fn assessment_rank(a: &str) -> u8 {
    let a = a.to_ascii_lowercase();
    if a.contains("critical") || a.contains("fail") {
        2
    } else if a.contains("questionable") || a.contains("provisional") {
        1
    } else {
        0
    }
}

/// Fiable: many positions read in the ancient genome and AADR's quality "Pass". Con dudas:
/// fewer positions, or a provisional or questionable quality. Poco fiable: few positions or
/// a critical quality warning. Your file placed on few positions: one level lower.
pub fn judge_person(snps: u32, assessment: &str, you: u32) -> (Reliability, Vec<String>) {
    let mut reasons = Vec::new();
    let mut r = if snps >= GOOD_SNPS {
        reasons.push("many_snps".to_string());
        Reliability::Good
    } else if snps >= FAIR_SNPS {
        reasons.push("some_snps".to_string());
        Reliability::Fair
    } else {
        reasons.push("few_snps".to_string());
        Reliability::Poor
    };
    match assessment_rank(assessment) {
        0 => reasons.push("quality_pass".into()),
        1 => {
            reasons.push("quality_questionable".into());
            r = r.max(Reliability::Fair);
        }
        _ => {
            reasons.push("quality_critical".into());
            r = Reliability::Poor;
        }
    }
    if you < YOU_GOOD {
        reasons.push(if you < YOU_FAIR { "you_few_snps" } else { "you_some_snps" }.into());
        r = r.max(if you < YOU_FAIR { Reliability::Poor } else { Reliability::Fair });
    }
    (r, reasons)
}

pub fn judge_group(snps: u32, people: u32, you: u32) -> (Reliability, Vec<String>) {
    let mut reasons = vec![if people >= 2 { "several_people" } else { "one_person" }.to_string()];
    let mut r = if snps >= GOOD_SNPS && people >= 2 {
        reasons.push("many_snps".into());
        Reliability::Good
    } else if snps >= FAIR_SNPS {
        reasons.push(if snps >= GOOD_SNPS { "many_snps" } else { "some_snps" }.into());
        Reliability::Fair
    } else {
        reasons.push("few_snps".into());
        Reliability::Poor
    };
    if you < YOU_GOOD {
        reasons.push(if you < YOU_FAIR { "you_few_snps" } else { "you_some_snps" }.into());
        r = r.max(if you < YOU_FAIR { Reliability::Poor } else { Reliability::Fair });
    }
    (r, reasons)
}

/// Fiable: 50,000 positions or more and every share known to within 3 points. Con dudas:
/// 10,000 or more and within 7 points. Mostly deduced by imputation: one level lower.
pub fn judge_components(snps: u32, imputed: u32, se: &[f64]) -> (Reliability, Vec<String>) {
    let worst = se.iter().copied().fold(0.0, f64::max);
    let mut reasons = Vec::new();
    let mut r = if snps >= 50_000 && worst <= 0.03 {
        reasons.extend(["many_snps".to_string(), "precise".to_string()]);
        Reliability::Good
    } else if snps >= 10_000 && worst <= 0.07 {
        reasons.push(if snps >= 50_000 { "many_snps" } else { "some_snps" }.into());
        reasons.push(if worst <= 0.03 { "precise" } else { "imprecise" }.into());
        Reliability::Fair
    } else {
        reasons.push(if snps < 10_000 { "few_snps" } else { "imprecise" }.into());
        Reliability::Poor
    };
    if imputed * 2 > snps {
        reasons.push("mostly_imputed".into());
        r = r.lower();
    }
    reasons.push("three_way_simplification".into());
    (r, reasons)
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

/// Allele-1 copies and alleles seen at every one of your positions, added over `who`.
fn counts(aadr: &Aadr, calls: &Calls, who: &[u32], cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(Vec<f32>, Vec<f32>), AncientError> {
    let n = calls.list.len();
    let total = std::sync::Mutex::new((vec![0f32; n], vec![0f32; n]));
    let diploid: HashMap<u32, bool> = who.iter().map(|&i| (i, aadr.samples[i as usize].diploid)).collect();
    aadr.scan(
        who,
        4,
        &|idx, rec| {
            let two = diploid[&idx];
            let mut c = vec![0f32; n];
            let mut a = vec![0f32; n];
            for (k, call) in calls.list.iter().enumerate() {
                let v = dna_db::aadr::genotype(rec, call.snp as usize);
                if v == 3 {
                    continue;
                }
                if two {
                    c[k] = v as f32;
                    a[k] = 2.0;
                } else {
                    c[k] = v as f32 / 2.0;
                    a[k] = 1.0;
                }
            }
            let mut t = total.lock().unwrap();
            for k in 0..n {
                t.0[k] += c[k];
                t.1[k] += a[k];
            }
        },
        cancelled,
    )?;
    if cancelled() {
        return Err(AncientError::Cancelled);
    }
    Ok(total.into_inner().unwrap())
}

fn members(aadr: &Aadr, groups: &[&str]) -> Vec<u32> {
    aadr.samples.iter().filter(|s| usable(s) && groups.contains(&s.group_id.as_str())).map(|s| s.idx).collect()
}

fn mean(v: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = v.fold((0.0, 0usize), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / n as f64)
}

/// Euclidean distance between two places among the components.
fn distance(a: &[f32; K], b: &[f32; K]) -> f64 {
    a.iter().zip(b).map(|(x, y)| ((x - y) as f64).powi(2)).sum::<f64>().sqrt()
}

fn three_components(aadr: &Aadr, calls: &Calls, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Option<Components>, AncientError> {
    let source_people: Vec<Vec<u32>> = SOURCES.iter().map(|(_, gs)| members(aadr, gs)).collect();
    if source_people.iter().any(|p| p.is_empty()) {
        return Ok(None);
    }
    let mut source_counts = Vec::new();
    for who in &source_people {
        source_counts.push(counts(aadr, calls, who, cancelled)?);
    }
    let mut rows = Vec::new();
    let mut rows_imputed = 0u32;
    for (k, c) in calls.list.iter().enumerate() {
        if source_counts.iter().any(|(_, a)| a[k] < MIN_ALLELES) {
            continue;
        }
        let p: [f32; 3] = std::array::from_fn(|s| model::freq(source_counts[s].0[k], source_counts[s].1[k]));
        rows.push(model::Row { copies: c.copies as f32, n: 2.0, p, block: (c.snp / model::BLOCK) as u16 });
        rows_imputed += c.imputed as u32;
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let f = model::fit(&rows);
    let (reliability, reasons) = judge_components(rows.len() as u32, rows_imputed, &f.se);
    let sources = SOURCES
        .iter()
        .zip(&source_people)
        .map(|((key, groups), who)| {
            let ss: Vec<&Sample> = who.iter().map(|&i| &aadr.samples[i as usize]).collect();
            SourceGroup {
                key: key.to_string(),
                groups: groups.iter().filter(|g| ss.iter().any(|s| s.group_id == **g)).map(|g| g.to_string()).collect(),
                people: ss.len() as u32,
                lat: mean(ss.iter().filter_map(|s| s.lat)).unwrap_or(0.0),
                lon: mean(ss.iter().filter_map(|s| s.lon)).unwrap_or(0.0),
                date_bp: mean(ss.iter().filter_map(|s| s.date_bp.map(f64::from))).unwrap_or(0.0).round() as u32,
            }
        })
        .collect();
    Ok(Some(Components {
        parts: SOURCES
            .iter()
            .enumerate()
            .map(|(k, (key, _))| Component { key: key.to_string(), share: f.share[k], se: f.se[k].is_finite().then_some(f.se[k]) })
            .collect(),
        snps: rows.len() as u32,
        snps_imputed: rows_imputed,
        blocks: f.blocks as u32,
        sources,
        reliability,
        reasons,
    }))
}

pub fn analyse(g: &Genome, store: &Store, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<AncientReport, AncientError> {
    let aadr = Aadr::open(store, AADR)?.ok_or(AncientError::MissingAadr)?;
    let calls = Calls::new(g, &aadr, store).ok_or(AncientError::NoLiftover)?;
    let components = three_components(&aadr, &calls, cancelled)?;

    // Where you fall among the components, and every ancient person's distance to you.
    let (pca, coords) = aadr.pca()?;
    let you: Coords = pca.place(calls.list.iter().map(|c| (c.snp as usize, c.copies)));
    drop(pca);
    let present_day = aadr.samples.iter().filter(|s| s.best && s.present_day()).count() as u32;
    let mut people: Vec<IndividualMatch> = Vec::new();
    let mut too_few = 0u32;
    let mut by_group: BTreeMap<&str, Vec<&Sample>> = BTreeMap::new();
    for s in aadr.samples.iter().filter(|s| s.best && !s.present_day() && s.date_bp.is_some() && !periods::is_archaic(&s.group_id)) {
        let c = &coords[s.idx as usize];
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
            period: periods::period(&s.group_id, s.date_bp).into(),
            cultures: periods::cultures(&s.group_id),
            country: s.country.clone(),
            country_code: countries::code(&s.country).map(String::from),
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
    if cancelled() {
        return Err(AncientError::Cancelled);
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
        let (reliability, mut reasons) = judge_group(snps, ss.len() as u32, you.positions);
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
        groups.push(GroupMatch {
            group_id: gid.to_string(),
            period: periods::period(gid, Some(date_bp)).into(),
            cultures: periods::cultures(gid),
            country_code: countries::code(&country).map(String::from),
            country,
            locality,
            lat: mean(ss.iter().filter_map(|s| s.lat)),
            lon: mean(ss.iter().filter_map(|s| s.lon)),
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
    let individuals = shortlist(people, |p| (p.reliability, p.period.as_str()), TOP, TOP_PER_PERIOD);
    let groups = shortlist(groups, |g| (g.reliability, g.period.as_str()), TOP_GROUPS, TOP_GROUPS_PER_PERIOD);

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
        chip: g.format != Format::Vcf,
        lifted: calls.lifted,
        imputed_positions: g.imputed_count() as u64,
        components,
        you_pc: [you.pc[0], you.pc[1]],
        groups,
        individuals,
        coverage,
        bases_used,
    })
}

/// Of a list sorted from most to least alike, keep per reliability level the first `top`
/// and the first `per_period` of each period (in the same order).
fn shortlist<T>(list: Vec<T>, key: impl Fn(&T) -> (Reliability, &str), top: usize, per_period: usize) -> Vec<T> {
    let mut seen: HashMap<Reliability, usize> = HashMap::new();
    let mut seen_period: HashMap<(Reliability, String), usize> = HashMap::new();
    list.into_iter()
        .filter(|x| {
            let (r, p) = key(x);
            let a = seen.entry(r).or_default();
            let b = seen_period.entry((r, p.to_string())).or_default();
            *a += 1;
            *b += 1;
            *a <= top || *b <= per_period
        })
        .collect()
}

#[cfg(test)]
mod tests;
