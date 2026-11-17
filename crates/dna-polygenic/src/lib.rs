//! Polygenic risk: PGS Catalog scores applied to the file, each one placed against the
//! people of 1000 Genomes.
//!
//! A polygenic score adds up many variants, each with a small weight. Its raw value means
//! nothing by itself: it is compared with the same score computed, on this computer, for
//! the 2504 people of 1000 Genomes (the imputation panel holds their phased genomes).
//!
//! Only the variants the file has (read, or deduced when analysing with imputation) count,
//! for the person and for the reference people alike, so the comparison is fair even when
//! the chip misses part of the score. How much is lost is measured too: in the reference
//! people, the correlation between that partial score and the complete one.
//!
//! Reliability of each score (worst of these):
//! - Agreement between the partial and the complete score (in the population closest to
//!   the file): r >= 0.9 reliable; 0.75-0.9 doubtful; below 0.75 unreliable.
//! - Variants of the score present in the reference panel: below 80 % doubtful, below
//!   50 % unreliable (the rest, mostly insertions, deletions and very rare variants, cannot
//!   be compared).
//! - Ancestry: the closest population makes up less than 10 % of the people the score was
//!   developed with (GWAS and training) -> doubtful if the score was at least evaluated in
//!   that population, unreliable if not.
//! - No published evaluation in the PGS Catalog -> doubtful.
//! - A score for one sex (breast, prostate cancer) and a file of the other sex -> unreliable.
//! - Nothing of the score read -> unreliable.

pub mod traits;

use dna_core::{Allele, Build, Chrom, Genome, Genotype, Sex};
use dna_db::panel::{bit, Panel};
use dna_db::pgs::{unpack, NOT_SNV, UNKNOWN};
use dna_db::Store;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
pub use traits::{Name, NameOrigin};

/// 1000 Genomes super-populations, in report order.
pub const POPS: [&str; 5] = ["EUR", "AFR", "AMR", "EAS", "SAS"];

#[derive(Debug, thiserror::Error)]
pub enum PolygenicError {
    #[error("the PGS Catalog is not installed")]
    MissingScores,
    #[error("the imputation panel is not installed")]
    NoPanel,
    #[error("the build equivalences for this file are not installed")]
    NoLiftover,
    #[error("this file's reference build is unknown")]
    UnknownBuild,
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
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

/// Why a score is not fully reliable; `value` is the figure behind it.
#[derive(Clone, Debug, Serialize)]
pub struct Reason {
    pub code: &'static str,
    pub value: Option<f64>,
}

/// Share of an ancestry group (lower-case code: eur, afr, amr, eas, sas, gme, asn, mae,
/// mao, nr, oth) in a set of samples, in %.
#[derive(Clone, Debug, Serialize)]
pub struct Share {
    pub code: &'static str,
    pub pct: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Metric {
    /// or, hr, beta, auc, cindex, r2, partial_r, pseudo_r2, correlation.
    pub kind: &'static str,
    pub value: f64,
    pub low: Option<f64>,
    pub high: Option<f64>,
}

/// One published evaluation of the score.
#[derive(Clone, Debug, Serialize)]
pub struct Evaluation {
    pub ancestry: &'static str,
    pub individuals: Option<i64>,
    pub cases: Option<i64>,
    /// Published by others than the authors of the score.
    pub independent: bool,
    pub metrics: Vec<Metric>,
}

/// The score against one population of 1000 Genomes.
#[derive(Clone, Debug, Serialize)]
pub struct PopScore {
    pub code: &'static str,
    pub samples: u32,
    /// Your score in standard deviations from the population's mean.
    pub z: f64,
    /// Share of the population with a lower score, 0-100.
    pub percentile: f64,
    /// Correlation between the score with your variants only and the complete one.
    pub agreement: f64,
    /// Distribution of the population's scores (density at z = -4, -3.9 … 4).
    pub density: Vec<f32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScoreResult {
    pub id: String,
    pub name: String,
    pub trait_key: &'static str,
    pub trait_name: Name,
    pub category: &'static str,
    pub measure: bool,
    pub sex: Option<&'static str>,
    pub method: &'static str,
    pub citation: String,
    pub pmid: String,
    pub doi: String,
    /// The usual PGS Catalog terms; otherwise `licence` says what the authors set.
    pub licence_default: bool,
    pub licence: String,
    /// Variants in the PGS Catalog, harmonised single-base ones, in the panel, and of
    /// those the ones read in your file or deduced.
    pub variants: u64,
    pub usable: u64,
    pub in_panel: u64,
    pub read: u64,
    pub deduced: u64,
    pub gwas_ancestry: Vec<Share>,
    pub dev_ancestry: Vec<Share>,
    pub eval_ancestry: Vec<Share>,
    pub evaluations: Vec<Evaluation>,
    /// Against the population closest to the file.
    pub z: f64,
    pub percentile: f64,
    pub agreement: f64,
    pub by_population: Vec<PopScore>,
    pub reliability: Reliability,
    pub reasons: Vec<Reason>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Population {
    pub code: &'static str,
    pub samples: u32,
    /// Log-likelihood of your genotypes with this population's frequencies, minus the best one.
    pub log_likelihood: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct PolygenicReport {
    pub pgs_version: String,
    pub panel_version: String,
    pub bases_used: Vec<BaseUse>,
    pub imputed_positions: u64,
    pub build: Build,
    pub sex: Sex,
    pub chip: bool,
    /// Population of 1000 Genomes closest to the file, and how it was decided.
    pub closest: &'static str,
    pub ancestry_sites: u64,
    pub populations: Vec<Population>,
    pub scores: Vec<ScoreResult>,
}

/// One variant of a score on a chromosome.
#[derive(Clone, Copy)]
struct Entry {
    pos: u32,
    score: u16,
    effect: u8,
    other: u8,
    w: f32,
}

/// What a chromosome adds to every score.
struct Partial {
    /// Per score: the reference people's score with the variants you have, and with the
    /// ones you do not have.
    has: Vec<Vec<f64>>,
    miss: Vec<Vec<f64>>,
    user: Vec<f64>,
    usable: Vec<u64>,
    in_panel: Vec<u64>,
    read: Vec<u64>,
    deduced: Vec<u64>,
    loglik: [f64; 5],
    sites: u64,
}

fn allele_code(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(0),
        Allele::C => Some(1),
        Allele::G => Some(2),
        Allele::T => Some(3),
        _ => None,
    }
}

fn complement(c: u8) -> u8 {
    3 - c
}

/// Copies of `alt` in a read genotype at a panel site, or None if it does not fit.
fn dosage(a: u8, b: u8, r: u8, alt: u8) -> Option<u8> {
    let fits = |x: u8| x == r || x == alt;
    if fits(a) && fits(b) {
        return Some((a == alt) as u8 + (b == alt) as u8);
    }
    // The other strand, only where that cannot be confused (A/T and C/G pairs).
    if complement(r) != alt {
        let (ca, cb) = (complement(a), complement(b));
        if fits(ca) && fits(cb) {
            return Some((ca == alt) as u8 + (cb == alt) as u8);
        }
    }
    None
}

/// +1 when the effect allele is the panel's alternative allele, -1 when it is the
/// reference one, None when the alleles do not fit.
fn orientation(effect: u8, other: u8, r: u8, alt: u8) -> Option<f64> {
    if effect > 3 || (other != UNKNOWN && other > 3) {
        return None;
    }
    let check = |e: u8, o: Option<u8>| -> Option<f64> {
        if e == alt && o.is_none_or(|o| o == r) {
            Some(1.0)
        } else if e == r && o.is_none_or(|o| o == alt) {
            Some(-1.0)
        } else {
            None
        }
    };
    let o = (other != UNKNOWN).then_some(other);
    check(effect, o).or_else(|| if complement(r) != alt { check(complement(effect), o.map(complement)) } else { None })
}

/// Lower-case ancestry code of a PGS Catalog broad ancestry category.
pub fn ancestry_code(s: &str) -> &'static str {
    let l = s.to_ascii_lowercase();
    if l.contains("multi-ancestry") {
        if l.contains("excluding") { "mao" } else { "mae" }
    } else if l.contains("european") {
        "eur"
    } else if l.contains("east asian") {
        "eas"
    } else if l.contains("south asian") {
        "sas"
    } else if l.contains("middle eastern") {
        // Before "African": "Greater Middle Eastern (Middle Eastern, North African or Persian)".
        "gme"
    } else if l.contains("african") {
        "afr"
    } else if l.contains("hispanic") || l.contains("latin") {
        "amr"
    } else if l.contains("asian") {
        "asn"
    } else if l.contains("not reported") || l.is_empty() {
        "nr"
    } else {
        "oth"
    }
}

/// `European:80.5|East Asian:17.1` -> shares, merged by code.
pub fn parse_shares(s: &str) -> Vec<Share> {
    let mut out: Vec<Share> = Vec::new();
    for part in s.split('|').filter(|p| !p.trim().is_empty()) {
        let (name, pct) = part.rsplit_once(':').unwrap_or((part, "100"));
        let code = ancestry_code(name);
        let pct = pct.trim().parse::<f64>().unwrap_or(0.0);
        match out.iter_mut().find(|x| x.code == code) {
            Some(x) => x.pct += pct,
            None => out.push(Share { code, pct }),
        }
    }
    // Shares published rounded can add up past 100 once merged.
    out.iter_mut().for_each(|x| x.pct = x.pct.clamp(0.0, 100.0));
    out.sort_by(|a, b| b.pct.total_cmp(&a.pct));
    out
}

/// `1.61 [1.57,1.65]` -> (1.61, 1.57, 1.65).
fn parse_value(s: &str) -> Option<(f64, Option<f64>, Option<f64>)> {
    let s = s.trim();
    let num_end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+')).unwrap_or(s.len());
    let v: f64 = s[..num_end].parse().ok()?;
    let (lo, hi) = match (s.find('['), s.find(']')) {
        (Some(a), Some(b)) if b > a => {
            let inner: Vec<f64> = s[a + 1..b].split([',', ';']).filter_map(|x| x.trim().parse().ok()).collect();
            (inner.first().copied(), inner.get(1).copied())
        }
        _ => (None, None),
    };
    Some((v, lo, hi))
}

/// Metrics written as `Name = value` in the "other metrics" column that the program knows.
fn other_metrics(s: &str) -> Vec<Metric> {
    let mut out = Vec::new();
    for part in s.split('|') {
        let Some((name, value)) = part.split_once(" = ") else { continue };
        let kind = match name.trim() {
            "R²" => "r2",
            "Partial Correlation (partial-r)" => "partial_r",
            "pseudo R²" => "pseudo_r2",
            "Correlation" => "correlation",
            _ => continue,
        };
        // A second metric after a comma is ignored: only the first value is read.
        if let Some((v, lo, hi)) = parse_value(value.split(", ").next().unwrap_or(value)) {
            out.push(Metric { kind, value: v, low: lo, high: hi });
        }
    }
    out
}

/// Positions of every score (GRCh37), for the imputation to keep the deduced "no copy".
pub fn score_positions(store: &Store) -> Result<dna_impute::Sites, PolygenicError> {
    let c = store.open("pgs_catalog")?.ok_or(PolygenicError::MissingScores)?;
    let mut out: Vec<(u8, u32)> = Vec::new();
    let mut st = c.prepare("SELECT chrom, data FROM weights")?;
    let mut rows = st.query([])?;
    while let Some(r) = rows.next()? {
        let chrom: u8 = r.get(0)?;
        let blob: Vec<u8> = r.get(1)?;
        out.extend(unpack(&blob)?.into_iter().filter(|w| w.effect <= 3).map(|w| (chrom, w.pos)));
    }
    Ok(out.into_iter().collect())
}

/// Your genotypes on GRCh37, per chromosome, sorted: position, alleles, deduced.
fn user_sites(g: &Genome, store: &Store) -> Result<HashMap<u8, Vec<(u32, u8, u8, bool)>>, PolygenicError> {
    let lift = match g.build {
        Build::GRCh37 => None,
        Build::GRCh36 | Build::GRCh38 => {
            let id = if g.build == Build::GRCh36 { "liftover_grch36" } else { "liftover_grch38" };
            let c = store.open(id).ok().flatten().ok_or(PolygenicError::NoLiftover)?;
            Some(dna_db::liftover::Liftover::load(&c).map_err(|_| PolygenicError::NoLiftover)?)
        }
        Build::Unknown => return Err(PolygenicError::UnknownBuild),
    };
    let mut out: HashMap<u8, Vec<(u32, u8, u8, bool)>> = HashMap::new();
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

struct ScoreMeta {
    id: String,
    name: String,
    method: String,
    variants: u64,
    gwas: String,
    dev: String,
    eval: String,
    pgp: String,
    pmid: String,
    doi: String,
    citation: String,
    licence: String,
}

fn load_meta(c: &Connection) -> Result<Vec<ScoreMeta>, PolygenicError> {
    let mut st = c.prepare("SELECT id, name, method, variants, gwas_ancestry, dev_ancestry, eval_ancestry, pgp, pmid, doi, citation, licence FROM score")?;
    let rows = st.query_map([], |r| {
        Ok(ScoreMeta {
            id: r.get(0)?,
            name: r.get(1)?,
            method: r.get(2)?,
            variants: r.get::<_, i64>(3)? as u64,
            gwas: r.get(4)?,
            dev: r.get(5)?,
            eval: r.get(6)?,
            pgp: r.get(7)?,
            pmid: r.get(8)?,
            doi: r.get(9)?,
            citation: r.get(10)?,
            licence: r.get(11)?,
        })
    })?;
    let mut out: Vec<ScoreMeta> = rows.collect::<Result<_, _>>()?;
    // The program's order (by kind of disease), only the scores it knows.
    out.retain(|m| traits::by_pgs(&m.id).is_some());
    out.sort_by_key(|m| traits::TRAITS.iter().position(|t| t.pgs == m.id));
    Ok(out)
}

fn load_evaluations(c: &Connection, id: &str, pgp: &str) -> Result<Vec<Evaluation>, PolygenicError> {
    let mut st = c.prepare("SELECT pgp, ancestry, individuals, cases, hr, odds_ratio, beta, auroc, cindex, other FROM performance WHERE id = ?1")?;
    let rows = st.query_map(params![id], |r| {
        let mut metrics = Vec::new();
        for (i, kind) in [(4, "hr"), (5, "or"), (6, "beta"), (7, "auc"), (8, "cindex")] {
            let s: String = r.get(i)?;
            if let Some((v, lo, hi)) = parse_value(&s) {
                metrics.push(Metric { kind, value: v, low: lo, high: hi });
            }
        }
        metrics.extend(other_metrics(&r.get::<_, String>(9)?));
        Ok(Evaluation {
            ancestry: ancestry_code(&r.get::<_, String>(1)?),
            individuals: r.get(2)?,
            cases: r.get(3)?,
            independent: r.get::<_, String>(0)? != pgp,
            metrics,
        })
    })?;
    let mut out: Vec<Evaluation> = rows.collect::<Result<Vec<_>, _>>()?.into_iter().filter(|e| !e.metrics.is_empty()).collect();
    out.sort_by_key(|e| std::cmp::Reverse(e.individuals.unwrap_or(0)));
    Ok(out)
}

/// Work out one chromosome: every score's contribution for you and for the reference people.
fn chromosome(
    store: &Store,
    panel_dir: &std::path::Path,
    chrom: u8,
    ids: &[String],
    user: &[(u32, u8, u8, bool)],
    pop_of: &[u8],
    pop_sizes: &[u32; 5],
) -> Result<Partial, PolygenicError> {
    let n_scores = ids.len();
    let n_people = pop_of.len();
    let mut p = Partial {
        has: vec![vec![0.0; n_people]; n_scores],
        miss: vec![vec![0.0; n_people]; n_scores],
        user: vec![0.0; n_scores],
        usable: vec![0; n_scores],
        in_panel: vec![0; n_scores],
        read: vec![0; n_scores],
        deduced: vec![0; n_scores],
        loglik: [0.0; 5],
        sites: 0,
    };
    let c = store.open("pgs_catalog")?.ok_or(PolygenicError::MissingScores)?;
    let mut entries: Vec<Entry> = Vec::new();
    {
        let mut st = c.prepare("SELECT data FROM weights WHERE id = ?1 AND chrom = ?2")?;
        for (s, id) in ids.iter().enumerate() {
            let blobs = st.query_map(params![id, chrom], |r| r.get::<_, Vec<u8>>(0))?;
            for b in blobs {
                for w in unpack(&b?)? {
                    if w.effect != NOT_SNV {
                        p.usable[s] += 1;
                        entries.push(Entry { pos: w.pos, score: s as u16, effect: w.effect, other: w.other, w: w.weight });
                    }
                }
            }
        }
    }
    if entries.is_empty() || !Panel::path(panel_dir, chrom).exists() {
        return Ok(p);
    }
    entries.sort_unstable_by_key(|e| e.pos);
    let mut panel = Panel::open(panel_dir, chrom)?;
    if panel.n_haps != 2 * n_people {
        return Err(PolygenicError::NoPanel);
    }
    let mut d = vec![0f64; n_people];
    let mut i = 0usize;
    while i < entries.len() {
        let pos = entries[i].pos;
        let mut j = i;
        while j < entries.len() && entries[j].pos == pos {
            j += 1;
        }
        let first = panel.sites.partition_point(|s| s.pos < pos);
        let mut k = first;
        while k < panel.sites.len() && panel.sites[k].pos == pos {
            let site = panel.sites[k];
            let matched: Vec<(usize, f64)> =
                (i..j).filter_map(|e| orientation(entries[e].effect, entries[e].other, site.reference, site.alt).map(|o| (e, o))).collect();
            if !matched.is_empty() {
                let bits = panel.site_bits(k)?;
                for (h, x) in d.iter_mut().enumerate() {
                    *x = (bit(bits, 2 * h) as u8 + bit(bits, 2 * h + 1) as u8) as f64;
                }
                let you = user
                    .binary_search_by_key(&pos, |u| u.0)
                    .ok()
                    .and_then(|u| dosage(user[u].1, user[u].2, site.reference, site.alt).map(|g| (g, user[u].3)));
                if let Some((g, deduced)) = you {
                    if !deduced {
                        // Which population your genotype fits best (read positions only).
                        let mut alt = [0f64; 5];
                        for (h, x) in d.iter().enumerate() {
                            alt[pop_of[h] as usize] += x;
                        }
                        for (q, a) in alt.iter().enumerate() {
                            // Frequency with half a copy added on each side, and 1 % of
                            // genotypes taken as reading errors, so a single odd reading
                            // cannot weigh more than the rest.
                            let f = (a + 0.5) / (2.0 * pop_sizes[q] as f64 + 1.0);
                            let hwe = match g {
                                0 => (1.0 - f) * (1.0 - f),
                                1 => 2.0 * f * (1.0 - f),
                                _ => f * f,
                            };
                            p.loglik[q] += (0.99 * hwe + 0.01 / 3.0).ln();
                        }
                        p.sites += 1;
                    }
                }
                for (e, o) in matched {
                    let s = entries[e].score as usize;
                    let coef = o * entries[e].w as f64;
                    p.in_panel[s] += 1;
                    let acc = if let Some((g, deduced)) = you {
                        p.user[s] += coef * g as f64;
                        if deduced {
                            p.deduced[s] += 1;
                        } else {
                            p.read[s] += 1;
                        }
                        &mut p.has[s]
                    } else {
                        &mut p.miss[s]
                    };
                    for (a, x) in acc.iter_mut().zip(&d) {
                        *a += coef * x;
                    }
                }
                break;
            }
            k += 1;
        }
        i = j;
    }
    Ok(p)
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0).max(1.0);
    (m, var.sqrt())
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let (ma, sa) = mean_sd(a);
    let (mb, sb) = mean_sd(b);
    if sa == 0.0 || sb == 0.0 {
        return 0.0;
    }
    let n = (a.len() as f64 - 1.0).max(1.0);
    // Rounding can take a perfect agreement a hair past 1.
    (a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>() / n / (sa * sb)).clamp(-1.0, 1.0)
}

/// Kernel density of standardised scores at z = -4, -3.9 … 4.
fn density(z: &[f64]) -> Vec<f32> {
    let n = z.len().max(1) as f64;
    let h = 1.06 * n.powf(-0.2);
    (0..=80)
        .map(|i| {
            let x = -4.0 + i as f64 * 0.1;
            let s: f64 = z.iter().map(|v| (-0.5 * ((x - v) / h).powi(2)).exp()).sum();
            (s / (n * h * (2.0 * std::f64::consts::PI).sqrt())) as f32
        })
        .collect()
}

fn pop_score(code: &'static str, members: &[usize], has: &[f64], full: &[f64], user: f64) -> PopScore {
    let part: Vec<f64> = members.iter().map(|&i| has[i]).collect();
    let whole: Vec<f64> = members.iter().map(|&i| full[i]).collect();
    let (m, sd) = mean_sd(&part);
    if sd == 0.0 {
        return PopScore { code, samples: members.len() as u32, z: 0.0, percentile: 50.0, agreement: 0.0, density: vec![] };
    }
    let below = part.iter().filter(|&&x| x < user - 1e-12).count() as f64;
    let equal = part.iter().filter(|&&x| (x - user).abs() <= 1e-12).count() as f64;
    let z: Vec<f64> = part.iter().map(|x| (x - m) / sd).collect();
    PopScore {
        code,
        samples: members.len() as u32,
        z: (user - m) / sd,
        percentile: 100.0 * (below + 0.5 * equal) / part.len() as f64,
        agreement: correlation(&part, &whole),
        density: density(&z),
    }
}

/// Analyse `g` (already imputed, if that was asked for) with every score.
pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<PolygenicReport, PolygenicError> {
    let c = store.open("pgs_catalog")?.ok_or(PolygenicError::MissingScores)?;
    if !store.is_current("imputation_panel") {
        return Err(PolygenicError::NoPanel);
    }
    let panel_dir = store.panel_dir("imputation_panel");
    let metas = load_meta(&c)?;
    let ids: Vec<String> = metas.iter().map(|m| m.id.clone()).collect();
    // Population of every reference person, in the panel's order.
    let mut pop_of: Vec<u8> = Vec::new();
    {
        let mut st = c.prepare("SELECT super_pop FROM sample ORDER BY idx")?;
        for p in st.query_map([], |r| r.get::<_, String>(0))? {
            let p = p?;
            pop_of.push(POPS.iter().position(|x| *x == p).unwrap_or(0) as u8);
        }
    }
    let mut pop_sizes = [0u32; 5];
    for &p in &pop_of {
        pop_sizes[p as usize] += 1;
    }
    let user = user_sites(g, store)?;
    let empty = Vec::new();
    // Chromosomes on every core, biggest first.
    let next = AtomicUsize::new(0);
    let order: Vec<u8> = (1..=22).collect();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let results: Vec<Result<Partial, PolygenicError>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::SeqCst);
                        let Some(&chrom) = order.get(i) else { break };
                        mine.push(chromosome(store, &panel_dir, chrom, &ids, user.get(&chrom).unwrap_or(&empty), &pop_of, &pop_sizes));
                    }
                    mine
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("polygenic thread")).collect()
    });
    let n_people = pop_of.len();
    let n = ids.len();
    let mut has = vec![vec![0f64; n_people]; n];
    let mut full = vec![vec![0f64; n_people]; n];
    let mut you = vec![0f64; n];
    let (mut usable, mut in_panel, mut read, mut deduced) = (vec![0u64; n], vec![0u64; n], vec![0u64; n], vec![0u64; n]);
    let mut loglik = [0f64; 5];
    let mut sites = 0u64;
    for r in results {
        let p = r?;
        for s in 0..n {
            for i in 0..n_people {
                has[s][i] += p.has[s][i];
                full[s][i] += p.has[s][i] + p.miss[s][i];
            }
            you[s] += p.user[s];
            usable[s] += p.usable[s];
            in_panel[s] += p.in_panel[s];
            read[s] += p.read[s];
            deduced[s] += p.deduced[s];
        }
        for q in 0..5 {
            loglik[q] += p.loglik[q];
        }
        sites += p.sites;
    }
    let best = (0..5).max_by(|&a, &b| loglik[a].total_cmp(&loglik[b])).unwrap_or(0);
    // Without read positions there is nothing to compare: Europeans, as most scores.
    let closest = if sites == 0 { 0 } else { best };
    let members: Vec<Vec<usize>> = (0..5).map(|q| (0..n_people).filter(|&i| pop_of[i] as usize == q).collect()).collect();
    let mut scores = Vec::new();
    for (s, m) in metas.iter().enumerate() {
        let t = traits::by_pgs(&m.id).expect("known score");
        let by_population: Vec<PopScore> = (0..5).map(|q| pop_score(POPS[q], &members[q], &has[s], &full[s], you[s])).collect();
        let mine = by_population[closest].clone();
        let gwas = parse_shares(&m.gwas);
        let dev = parse_shares(&m.dev);
        let eval = parse_shares(&m.eval);
        let evaluations = load_evaluations(&c, &m.id, &m.pgp)?;
        let usable_n = usable[s];
        let mut reasons = Vec::new();
        let mut level = Reliability::Good;
        let mut cap = |r: Reliability, reason: Reason, reasons: &mut Vec<Reason>| {
            level = level.max(r);
            reasons.push(reason);
        };
        if read[s] + deduced[s] == 0 {
            cap(Reliability::Poor, Reason { code: "nothing_read", value: None }, &mut reasons);
        } else if mine.agreement < 0.75 {
            cap(Reliability::Poor, Reason { code: "agreement_very_low", value: Some(mine.agreement) }, &mut reasons);
        } else if mine.agreement < 0.9 {
            cap(Reliability::Fair, Reason { code: "agreement_low", value: Some(mine.agreement) }, &mut reasons);
        }
        let panel_share = if m.variants > 0 { in_panel[s] as f64 / m.variants as f64 } else { 0.0 };
        if panel_share < 0.5 {
            cap(Reliability::Poor, Reason { code: "panel_low", value: Some(panel_share) }, &mut reasons);
        } else if panel_share < 0.8 {
            cap(Reliability::Fair, Reason { code: "panel_partial", value: Some(panel_share) }, &mut reasons);
        }
        // Share of your population among the people the score was developed with.
        let code = POPS[closest].to_ascii_lowercase();
        let share = |v: &[Share]| -> f64 {
            v.iter().filter(|x| x.code == code || (code == "eur" && x.code == "mae")).map(|x| x.pct).sum::<f64>().min(100.0)
        };
        let dev_share = share(&gwas).max(share(&dev));
        if dev_share < 10.0 {
            if share(&eval) > 0.0 || evaluations.iter().any(|e| e.ancestry == code) {
                cap(Reliability::Fair, Reason { code: "ancestry_dev", value: Some(dev_share) }, &mut reasons);
            } else {
                cap(Reliability::Poor, Reason { code: "ancestry_none", value: Some(dev_share) }, &mut reasons);
            }
        }
        if evaluations.is_empty() {
            cap(Reliability::Fair, Reason { code: "no_evaluation", value: None }, &mut reasons);
        }
        let other_sex = match (t.sex, g.sex) {
            (Some("female"), Sex::Male) | (Some("male"), Sex::Female) => true,
            _ => false,
        };
        if other_sex {
            cap(Reliability::Poor, Reason { code: "sex_mismatch", value: None }, &mut reasons);
        }
        let default_licence = m.licence.starts_with("PGS obtained from the Catalog should be cited");
        scores.push(ScoreResult {
            id: m.id.clone(),
            name: m.name.clone(),
            trait_key: t.key,
            trait_name: traits::name(t.name, lang),
            category: t.category,
            measure: t.measure,
            sex: t.sex,
            method: traits::method_family(&m.method),
            citation: m.citation.clone(),
            pmid: m.pmid.clone(),
            doi: m.doi.clone(),
            licence_default: default_licence,
            licence: if default_licence { String::new() } else { m.licence.clone() },
            variants: m.variants,
            usable: usable_n,
            in_panel: in_panel[s],
            read: read[s],
            deduced: deduced[s],
            gwas_ancestry: gwas,
            dev_ancestry: dev,
            eval_ancestry: eval,
            evaluations,
            z: mine.z,
            percentile: mine.percentile,
            agreement: mine.agreement,
            by_population,
            reliability: level,
            reasons,
        });
    }
    let top = loglik[best];
    let populations = (0..5).map(|q| Population { code: POPS[q], samples: pop_sizes[q], log_likelihood: loglik[q] - top }).collect();
    let version = |id: &str| store.installed(id).map(|i| i.version).unwrap_or_default();
    let mut bases_used = vec![BaseUse { id: "pgs_catalog".into(), version: version("pgs_catalog") }, BaseUse { id: "imputation_panel".into(), version: version("imputation_panel") }];
    if let Some(id) = match g.build {
        Build::GRCh36 => Some("liftover_grch36"),
        Build::GRCh38 => Some("liftover_grch38"),
        _ => None,
    } {
        bases_used.push(BaseUse { id: id.into(), version: version(id) });
    }
    Ok(PolygenicReport {
        pgs_version: version("pgs_catalog"),
        panel_version: version("imputation_panel"),
        bases_used,
        imputed_positions: g.imputed_count() as u64,
        build: g.build,
        sex: g.sex,
        chip: g.format != dna_core::Format::Vcf,
        closest: POPS[closest],
        ancestry_sites: sites,
        populations,
        scores,
    })
}

#[cfg(test)]
mod tests;
