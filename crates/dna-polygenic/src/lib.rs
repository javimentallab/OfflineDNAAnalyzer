//! Polygenic risk: PGS Catalog scores applied to the file, each one placed against the
//! people of 1000 Genomes. The same analysis gives the scores of Traits → Mind and behaviour and
//! Health → Blood tests, each one marked with its tab (`traits::Trait::tab`).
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
//! People are often a mixture of the five continental groups of 1000 Genomes, so the file
//! is not assigned to one of them: its ancestry proportions are estimated (`admix`) and each
//! score is placed against a reference blended with those proportions (`blend`). With one
//! component at 100 %, that is the old comparison against that population.
//!
//! Reliability of each score: the level of the score by what the PGS Catalog says of it
//! (ancestry of development and evaluation, sex), lowered by what can be read of it (agreement,
//! panel, nothing read, the HLA region; then `source_level` keeps the first). The worst of these:
//! - What the missing variants do to the percentile: among the reference people (in each
//!   population, weighted by your proportions), the percentile points that 9 in 10 of them
//!   stay within between the score with your variants and the complete one. Below 23
//!   reliable; 23-36 doubtful; from 36 unreliable. For a score shaped like a bell these are
//!   the old limits on the correlation between the two (0.9 and 0.75), which it replaced
//!   (2-dic): a score carried by one gene (bilirubin, UGT1A1) splits people into clusters,
//!   and the correlation said nothing about how far the percentile moves inside them.
//! - Variants of the score present in the reference panel: below 80 % doubtful, below
//!   50 % unreliable (the rest, mostly insertions, deletions and very rare variants, cannot
//!   be compared).
//! - Ancestry: the part of you in groups that made up less than 10 % of the people the score
//!   was developed with (GWAS and training). From 20 % -> doubtful; from 80 % -> doubtful if
//!   the score was at least evaluated in those groups, unreliable if not. Accuracy falls
//!   with the share of the genome from ancestries absent from training, roughly in
//!   proportion to it (Bitarello & Mathieson, G3 2020; Ding et al., Nature 2023), so a person
//!   half European is not treated like one with no European ancestry.
//! - No published evaluation in the PGS Catalog -> doubtful.
//! - A score for one sex (breast, prostate cancer) and a file of the other sex -> unreliable.
//! - Nothing of the score read -> unreliable.
//! - Half or more of the spread of the score from the HLA region (`hla_share`) -> one level
//!   down. It is the hardest part of the genome to read, for chips and for whole genomes
//!   alike; when it carries most of a score (coeliac disease, type 1 diabetes), a few
//!   positions read differently move the percentile a lot (up to 10 points between the chip
//!   and the genome of the same person in the PGP).
//!
//! Agreement, panel, nothing read and the HLA region are the reading (they lower); ancestry,
//! evaluation and sex, what the PGS Catalog says of the score.

pub mod admix;
pub mod traits;

use dna_core::code::{complement, dosage};
use dna_core::{Build, Genome, Sex};
use dna_db::panel::{bit, Panel};
use dna_db::pgs::{unpack, NOT_SNV, UNKNOWN};
use dna_db::Store;
use rusqlite::{params, Connection};
use serde::Serialize;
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
    /// The tab that shows it (`traits::TAB_*`), and for the tabs other than Polygenic risk how
    /// much it explains (see `traits::Trait`).
    pub tab: &'static str,
    pub r2: Option<f32>,
    pub r2_with_others: bool,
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
    /// Against a reference blended with your ancestry proportions (see `blend`).
    pub z: f64,
    pub percentile: f64,
    /// Agreement in each population, weighted by your proportions.
    pub agreement: f64,
    /// Percentile points that 9 in 10 reference people stay within, between the score with
    /// your variants and the complete one (`percentile_shift`), weighted the same way. What
    /// sets the level of the reading.
    pub percentile_shift: f64,
    /// Distribution of the blended reference (density at z = -4, -3.9 … 4).
    pub density: Vec<f32>,
    /// Share of the people the score was developed with that matches your ancestry
    /// (sum over components of your proportion times that group's share), in %.
    pub dev_share: f64,
    /// Part of your ancestry (0-1) in groups that were less than 10 % of those people.
    pub unrepresented: f64,
    pub by_population: Vec<PopScore>,
    /// Share (0-1) of the spread of the score among the reference people, with the variants
    /// you have, that comes from the HLA region (`HLA_37`).
    pub hla_share: f64,
    pub reliability: Reliability,
    /// The level by what the PGS Catalog says of the score, when the reading lowered it.
    pub source_level: Option<Reliability>,
    pub reasons: Vec<Reason>,
}

/// Your share of one ancestry component.
#[derive(Clone, Debug, Serialize)]
pub struct Component {
    pub code: &'static str,
    /// Reference people behind it (for America, the Latin Americans it is deduced from).
    pub samples: u32,
    /// 0-1, with its standard error and a 95 % interval (± 1.96 standard errors, within 0-1).
    pub share: f64,
    pub se: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Ancestry {
    /// False when the file had no usable position: Europe is then taken as the reference.
    pub estimated: bool,
    pub components: Vec<Component>,
    /// No component reaches `threshold`.
    pub mixed: bool,
    pub threshold: f64,
    /// Positions used and their minimum spacing in bases.
    pub sites: u64,
    pub spacing: u32,
    pub chromosomes: u32,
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
    /// Largest ancestry component.
    pub closest: &'static str,
    pub ancestry_sites: u64,
    pub ancestry: Ancestry,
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
    /// The part of `has` from the HLA region.
    hla: Vec<Vec<f64>>,
    user: Vec<f64>,
    usable: Vec<u64>,
    in_panel: Vec<u64>,
    read: Vec<u64>,
    deduced: Vec<u64>,
    /// Positions for the ancestry proportions.
    anc: admix::Sites,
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
pub fn user_sites(g: &Genome, store: &Store) -> Result<dna_ancestry::UserSites, PolygenicError> {
    // The same reading as Ancestry: only the error type differs.
    dna_ancestry::genome_sites(g, store).map_err(|e| match e {
        dna_ancestry::AncestryError::UnknownBuild => PolygenicError::UnknownBuild,
        _ => PolygenicError::NoLiftover,
    })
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
    // Every evaluation, also those whose metrics the program does not read: they still say
    // the score was evaluated, and in whom.
    let mut out: Vec<Evaluation> = rows.collect::<Result<Vec<_>, _>>()?;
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
    fill: dna_ancestry::Fill,
    group_of: &[Option<usize>],
) -> Result<Partial, PolygenicError> {
    let n_scores = ids.len();
    let n_people = group_of.len();
    let mut p = Partial {
        has: vec![vec![0.0; n_people]; n_scores],
        miss: vec![vec![0.0; n_people]; n_scores],
        hla: if chrom == HLA_37.0 { vec![vec![0.0; n_people]; n_scores] } else { Vec::new() },
        user: vec![0.0; n_scores],
        usable: vec![0; n_scores],
        in_panel: vec![0; n_scores],
        read: vec![0; n_scores],
        deduced: vec![0; n_scores],
        anc: admix::Sites::default(),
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
    if !Panel::path(panel_dir, chrom).exists() {
        return Ok(p);
    }
    entries.sort_unstable_by_key(|e| e.pos);
    let mut panel = Panel::open(panel_dir, chrom)?;
    if panel.n_haps != 2 * n_people {
        return Err(PolygenicError::NoPanel);
    }
    // A whole genome in VCF lists only its differences: the reference genotype at the
    // positions of the scores and of the ancestry it does not list (`dna_db::assumed`). A file
    // on another build may have another reference base where GRCh37 has the rare allele:
    // there only where 1000 Genomes gives the alternative under 50 %.
    let other_build = fill.is_some_and(|f| !f.same_build());
    let wanted = |s: &&dna_db::panel::Site| {
        (!other_build || s.af < 0.5)
            && (entries.binary_search_by_key(&s.pos, |e| e.pos).is_ok() || (complement(s.reference) != s.alt && (admix::MIN_MAF..=1.0 - admix::MIN_MAF).contains(&s.af)))
    };
    let user = dna_ancestry::with_reference(user, chrom, fill, panel.sites.iter().filter(wanted).map(|s| (s.pos, s.reference)));
    let user: &[(u32, u8, u8, bool)] = &user;
    // The ancestry positions are read in the same pass, in panel order, so each block of
    // the panel is unpacked once.
    let anc_sel = ancestry_selection(&panel, user);
    let mut next_anc = 0usize;
    let mut d = vec![0f64; n_people];
    let mut i = 0usize;
    while i < entries.len() {
        let pos = entries[i].pos;
        let mut j = i;
        while j < entries.len() && entries[j].pos == pos {
            j += 1;
        }
        let first = panel.sites.partition_point(|s| s.pos < pos);
        collect_ancestry(&mut panel, &anc_sel, &mut next_anc, first, group_of, &mut p.anc)?;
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
                    if you.is_some() && chrom == HLA_37.0 && (HLA_37.1..=HLA_37.2).contains(&pos) {
                        for (a, x) in p.hla[s].iter_mut().zip(&d) {
                            *a += coef * x;
                        }
                    }
                }
                break;
            }
            k += 1;
        }
        i = j;
    }
    collect_ancestry(&mut panel, &anc_sel, &mut next_anc, usize::MAX, group_of, &mut p.anc)?;
    Ok(p)
}

/// Panel sites used for the ancestry proportions on this chromosome, with your copies of
/// the alternative allele: read (not deduced) positions with a single panel site, not A/T or
/// C/G, a common allele, at least `admix::SPACING` bases apart.
pub fn ancestry_selection(panel: &Panel, user: &[(u32, u8, u8, bool)]) -> Vec<(usize, u8)> {
    let sites = &panel.sites;
    let mut out = Vec::new();
    let mut last: Option<u32> = None;
    for &(pos, a, b, deduced) in user {
        if deduced || last.is_some_and(|l| pos < l + admix::SPACING) {
            continue;
        }
        let k = sites.partition_point(|s| s.pos < pos);
        if k >= sites.len() || sites[k].pos != pos || sites.get(k + 1).is_some_and(|s| s.pos == pos) {
            continue;
        }
        let s = sites[k];
        if complement(s.reference) == s.alt || !(admix::MIN_MAF..=1.0 - admix::MIN_MAF).contains(&s.af) {
            continue;
        }
        if let Some(g) = dosage(a, b, s.reference, s.alt) {
            out.push((k, g));
            last = Some(pos);
        }
    }
    out
}

/// Read the ancestry sites before panel site `upto`: reference copies per group and the
/// Latin American people one by one.
fn collect_ancestry(panel: &mut Panel, sel: &[(usize, u8)], next: &mut usize, upto: usize, group_of: &[Option<usize>], out: &mut admix::Sites) -> std::io::Result<()> {
    while let Some(&(k, g)) = sel.get(*next) {
        if k >= upto {
            break;
        }
        *next += 1;
        let bits = panel.site_bits(k)?;
        let mut alt = [0u32; admix::K];
        for (h, grp) in group_of.iter().enumerate() {
            let Some(c) = grp else { continue };
            let x = bit(bits, 2 * h) as u8 + bit(bits, 2 * h + 1) as u8;
            alt[*c] += x as u32;
            if *c == admix::AMR {
                out.amr.push(x);
            }
        }
        out.chrom.push(panel.chrom);
        out.you.push(g);
        out.alt.push(alt);
    }
    Ok(())
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0).max(1.0);
    (m, var.sqrt())
}

/// The extended HLA region (MHC) on GRCh37: chromosome 6, 28,477,797-33,448,354 (Genome
/// Reference Consortium).
const HLA_37: (u8, u32, u32) = (6, 28_477_797, 33_448_354);
/// From this share of the spread of a score, the HLA region carries most of it (`hla_heavy`).
const HLA_HEAVY: f64 = 0.5;

/// Share (0-1) of the spread of `whole` that comes from its part `part`: cov(part, whole) /
/// var(whole), so that the shares of the parts add up to 1.
fn variance_share(part: &[f64], whole: &[f64]) -> f64 {
    let (mp, _) = mean_sd(part);
    let (mw, sw) = mean_sd(whole);
    if sw == 0.0 || part.len() != whole.len() {
        return 0.0;
    }
    let n = (whole.len() as f64 - 1.0).max(1.0);
    (part.iter().zip(whole).map(|(x, y)| (x - mp) * (y - mw)).sum::<f64>() / n / (sw * sw)).clamp(0.0, 1.0)
}

/// From these percentile points (`percentile_shift`), doubtful and unreliable: what a bell
/// shaped score gives with a correlation of 0.9 and 0.75 between the partial and the
/// complete score, the limits used before (simulated with 503 people, the Europeans of the
/// panel: 22.9 and 35.6).
const SHIFT_DOUBTFUL: f64 = 23.0;
const SHIFT_UNRELIABLE: f64 = 36.0;

/// Percentile (0-100) of each value among all of them, ties sharing their average place.
fn ranks(v: &[f64]) -> Vec<f64> {
    let n = v.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
    let mut out = vec![0.0; n];
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && (v[order[j + 1]] - v[order[i]]).abs() <= 1e-12 {
            j += 1;
        }
        // Places i..=j (0-based) share their middle, as `below + half of equal`.
        let p = 100.0 * (i as f64 + (j - i + 1) as f64 / 2.0) / n as f64;
        for &k in &order[i..=j] {
            out[k] = p;
        }
        i = j + 1;
    }
    out
}

/// How far the percentile with only your variants strays from the one with the complete
/// score, among the reference people: the distance, in percentile points, that 9 in 10 of
/// them stay within.
fn percentile_shift(part: &[f64], whole: &[f64]) -> f64 {
    if part.len() != whole.len() || part.is_empty() {
        return 100.0;
    }
    let (a, b) = (ranks(part), ranks(whole));
    let mut d: Vec<f64> = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).collect();
    d.sort_by(f64::total_cmp);
    d[((0.9 * d.len() as f64) as usize).min(d.len() - 1)]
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

/// Where your score falls against a reference blended with your ancestry proportions `q`.
struct Blend {
    z: f64,
    percentile: f64,
    agreement: f64,
    shift: f64,
    density: Vec<f32>,
}

/// The expected score of a person is taken as the sum, over components, of their proportion
/// times the component's mean, and its variance as the same sum of the components' variances.
/// The mean is linear in the proportions for the same reason it is linear in the principal
/// components in Khera et al. (Circulation 2019): each copy of an allele comes from one
/// ancestry or another. For Europe, Africa and both Asias the mean and variance are those of
/// their reference people (so with one component at 100 % the result is the old one, against
/// that population). The Native American component has no unmixed people behind it: its
/// mean and variance are fitted on the Latin American people with their own proportions
/// (least squares of their scores, and of their squared deviations, on those proportions).
///
/// Percentile: the share of reference people, each standardised with their own expected
/// mean and spread, below your standardised score, weighted by your proportions.
fn blend(q: &[f64; admix::K], members: &[Vec<usize>], amr_q: &[[f64; admix::K]], has: &[f64], full: &[f64], user: f64) -> Blend {
    use admix::{AMR, K};
    let mut mean = [0.0; K];
    let mut var = [0.0; K];
    for k in (0..K).filter(|&k| k != AMR) {
        let part: Vec<f64> = members[k].iter().map(|&i| has[i]).collect();
        let (m, sd) = mean_sd(&part);
        mean[k] = m;
        var[k] = sd * sd;
    }
    // The Native American component, from the Latin Americans.
    let amr_scores: Vec<f64> = members[AMR].iter().map(|&i| has[i]).collect();
    let rest = |qi: &[f64; K], v: &[f64; K]| -> f64 { (0..K).filter(|&k| k != AMR).map(|k| qi[k] * v[k]).sum() };
    let w2: f64 = amr_q.iter().map(|qi| qi[AMR] * qi[AMR]).sum();
    if w2 > 1e-9 && amr_q.len() == amr_scores.len() {
        mean[AMR] = amr_q.iter().zip(&amr_scores).map(|(qi, s)| qi[AMR] * (s - rest(qi, &mean))).sum::<f64>() / w2;
        let fitted = amr_q.iter().zip(&amr_scores).map(|(qi, s)| {
            let e = s - rest(qi, &mean) - qi[AMR] * mean[AMR];
            qi[AMR] * (e * e - rest(qi, &var))
        });
        // Never below a quarter of the others' average spread (a handful of odd people
        // could make it absurdly small).
        let present: Vec<f64> = (0..K).filter(|&k| k != AMR && !members[k].is_empty()).map(|k| var[k]).collect();
        let floor = 0.25 * present.iter().sum::<f64>() / present.len().max(1) as f64;
        var[AMR] = (fitted.sum::<f64>() / w2).max(floor);
    }
    // Each reference person standardised with their own expected mean and spread.
    let standardised: Vec<Vec<f64>> = (0..K)
        .map(|k| {
            if k == AMR {
                amr_q
                    .iter()
                    .zip(&amr_scores)
                    .filter_map(|(qi, s)| {
                        let m: f64 = (0..K).map(|c| qi[c] * mean[c]).sum();
                        let v: f64 = (0..K).map(|c| qi[c] * var[c]).sum();
                        (v > 0.0).then(|| (s - m) / v.sqrt())
                    })
                    .collect()
            } else if var[k] > 0.0 {
                members[k].iter().map(|&i| (has[i] - mean[k]) / var[k].sqrt()).collect()
            } else {
                vec![]
            }
        })
        .collect();
    let weight: f64 = (0..K).filter(|&k| !standardised[k].is_empty()).map(|k| q[k]).sum();
    let m: f64 = (0..K).map(|k| q[k] * mean[k]).sum();
    let v: f64 = (0..K).map(|k| q[k] * var[k]).sum();
    if weight <= 0.0 || v <= 0.0 {
        return Blend { z: 0.0, percentile: 50.0, agreement: 0.0, shift: 100.0, density: vec![] };
    }
    let z = (user - m) / v.sqrt();
    let mut percentile = 0.0;
    let mut dens = vec![0f32; 81];
    let mut agreement = 0.0;
    let mut shift = 0.0;
    for k in (0..K).filter(|&k| !standardised[k].is_empty() && q[k] > 0.0) {
        let s = &standardised[k];
        let below = s.iter().filter(|&&x| x < z - 1e-12).count() as f64;
        let equal = s.iter().filter(|&&x| (x - z).abs() <= 1e-12).count() as f64;
        let w = q[k] / weight;
        percentile += w * 100.0 * (below + 0.5 * equal) / s.len() as f64;
        for (d, x) in dens.iter_mut().zip(density(s)) {
            *d += (w as f32) * x;
        }
        let part: Vec<f64> = members[k].iter().map(|&i| has[i]).collect();
        let whole: Vec<f64> = members[k].iter().map(|&i| full[i]).collect();
        agreement += w * correlation(&part, &whole);
        shift += w * percentile_shift(&part, &whole);
    }
    Blend { z, percentile, agreement, shift, density: dens }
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
    let group_of = reference_groups(&c)?;
    let user = user_sites(g, store)?;
    let assumed = dna_db::assumed::AssumedReference::new(g, store);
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
                        mine.push(chromosome(store, &panel_dir, chrom, &ids, user.get(&chrom).unwrap_or(&empty), assumed.as_ref(), &group_of));
                    }
                    mine
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("polygenic thread")).collect()
    });
    let n_people = group_of.len();
    let n = ids.len();
    let mut has = vec![vec![0f64; n_people]; n];
    let mut full = vec![vec![0f64; n_people]; n];
    let mut you = vec![0f64; n];
    let mut hla = vec![vec![0f64; n_people]; n];
    let (mut usable, mut in_panel, mut read, mut deduced) = (vec![0u64; n], vec![0u64; n], vec![0u64; n], vec![0u64; n]);
    let mut anc_parts: Vec<admix::Sites> = Vec::new();
    for r in results {
        let mut p = r?;
        anc_parts.push(std::mem::take(&mut p.anc));
        for s in 0..n {
            for i in 0..n_people {
                has[s][i] += p.has[s][i];
                full[s][i] += p.has[s][i] + p.miss[s][i];
            }
            if let Some(h) = p.hla.get(s) {
                for (a, x) in hla[s].iter_mut().zip(h) {
                    *a += x;
                }
            }
            you[s] += p.user[s];
            usable[s] += p.usable[s];
            in_panel[s] += p.in_panel[s];
            read[s] += p.read[s];
            deduced[s] += p.deduced[s];
        }
    }
    let members: Vec<Vec<usize>> = (0..admix::K).map(|k| (0..n_people).filter(|&i| group_of[i] == Some(k)).collect()).collect();
    let anc = ancestry(anc_parts, &members, threads);
    let q = anc.q;
    let closest = (0..admix::K).max_by(|&a, &b| q[a].total_cmp(&q[b])).unwrap_or(0);
    let mut scores = Vec::new();
    for (s, m) in metas.iter().enumerate() {
        let t = traits::by_pgs(&m.id).expect("known score");
        let by_population: Vec<PopScore> = (0..admix::K).map(|k| pop_score(POPS[k], &members[k], &has[s], &full[s], you[s])).collect();
        let mine = blend(&q, &members, &anc.amr_q, &has[s], &full[s], you[s]);
        let gwas = parse_shares(&m.gwas);
        let dev = parse_shares(&m.dev);
        let eval = parse_shares(&m.eval);
        let all_evaluations = load_evaluations(&c, &m.id, &m.pgp)?;
        // Shown: those with a metric the program reads.
        let evaluations: Vec<Evaluation> = all_evaluations.iter().filter(|e| !e.metrics.is_empty()).cloned().collect();
        let usable_n = usable[s];
        let mut reasons = Vec::new();
        // Two levels (the same criterion as the rest of the program): what the PGS Catalog
        // says of the score (who it was developed and evaluated in, and for which sex) gives
        // the score's level; what this file and the reference panel can read of it can only
        // lower it, and then the card says so (`source_level`).
        let mut source = Reliability::Good;
        let mut reading = Reliability::Good;
        let mut cap = |r: Reliability, reason: Reason, reasons: &mut Vec<Reason>| {
            reading = reading.max(r);
            reasons.push(reason);
        };
        let mut cap_source = |r: Reliability, reason: Reason, reasons: &mut Vec<Reason>| {
            source = source.max(r);
            reasons.push(reason);
        };
        if read[s] + deduced[s] == 0 {
            cap(Reliability::Poor, Reason { code: "nothing_read", value: None }, &mut reasons);
        } else if mine.shift >= SHIFT_UNRELIABLE {
            cap(Reliability::Poor, Reason { code: "shift_very_high", value: Some(mine.shift) }, &mut reasons);
        } else if mine.shift >= SHIFT_DOUBTFUL {
            cap(Reliability::Fair, Reason { code: "shift_high", value: Some(mine.shift) }, &mut reasons);
        }
        let panel_share = if m.variants > 0 { in_panel[s] as f64 / m.variants as f64 } else { 0.0 };
        if panel_share < 0.5 {
            cap(Reliability::Poor, Reason { code: "panel_low", value: Some(panel_share) }, &mut reasons);
        } else if panel_share < 0.8 {
            cap(Reliability::Fair, Reason { code: "panel_partial", value: Some(panel_share) }, &mut reasons);
        }
        // Each of your components against the people the score was developed with: the part
        // of you in groups that were under 10 % of them is not represented.
        let share = |v: &[Share], code: &str| -> f64 {
            v.iter().filter(|x| x.code == code || (code == "eur" && x.code == "mae")).map(|x| x.pct).sum::<f64>().min(100.0)
        };
        let codes: Vec<String> = POPS.iter().map(|p| p.to_ascii_lowercase()).collect();
        let dev_k: Vec<f64> = codes.iter().map(|c| share(&gwas, c).max(share(&dev, c))).collect();
        let dev_share: f64 = (0..admix::K).map(|k| q[k] * dev_k[k]).sum();
        let (unrepresented, unknown) = represented(&q, &gwas, &dev);
        if unrepresented >= UNREPRESENTED_MOST {
            // Evaluated in every group that makes up a real part of you and was missing.
            let evaluated = (0..admix::K)
                .filter(|&k| dev_k[k] < DEV_MIN && q[k] >= 0.1)
                .all(|k| share(&eval, &codes[k]) > 0.0 || all_evaluations.iter().any(|e| e.ancestry == codes[k]));
            if evaluated {
                cap_source(Reliability::Fair, Reason { code: "ancestry_dev", value: Some(unrepresented) }, &mut reasons);
            } else {
                cap_source(Reliability::Poor, Reason { code: "ancestry_none", value: Some(unrepresented) }, &mut reasons);
            }
        } else if unrepresented >= UNREPRESENTED_PART {
            cap_source(Reliability::Fair, Reason { code: "ancestry_partial", value: Some(unrepresented) }, &mut reasons);
        } else if unrepresented + unknown >= UNREPRESENTED_PART {
            cap_source(Reliability::Fair, Reason { code: "ancestry_multi", value: Some(unrepresented + unknown) }, &mut reasons);
        }
        if all_evaluations.is_empty() {
            cap_source(Reliability::Fair, Reason { code: "no_evaluation", value: None }, &mut reasons);
        }
        let other_sex = matches!((t.sex, g.sex), (Some("female"), Sex::Male) | (Some("male"), Sex::Female));
        if other_sex {
            cap_source(Reliability::Poor, Reason { code: "sex_mismatch", value: None }, &mut reasons);
        }
        // Most of the score in the HLA region, the hardest to read: a few positions read
        // differently move the percentile a lot. A problem of reading: one level down.
        let hla_share = variance_share(&hla[s], &has[s]);
        if hla_share >= HLA_HEAVY {
            let r = match reading.max(source) {
                Reliability::Good => Reliability::Fair,
                _ => Reliability::Poor,
            };
            reading = reading.max(r);
            reasons.push(Reason { code: "hla_heavy", value: Some(hla_share) });
        }
        let level = source.max(reading);
        let source_level = (level != source).then_some(source);
        let default_licence = m.licence.starts_with("PGS obtained from the Catalog should be cited");
        scores.push(ScoreResult {
            id: m.id.clone(),
            name: m.name.clone(),
            trait_key: t.key,
            trait_name: traits::name(t.name, lang),
            category: t.category,
            measure: t.measure,
            sex: t.sex,
            tab: t.tab,
            r2: t.r2,
            r2_with_others: t.r2_with_others,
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
            percentile_shift: mine.shift,
            density: mine.density,
            dev_share,
            unrepresented,
            by_population,
            hla_share,
            reliability: level,
            source_level,
            reasons,
        });
    }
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
        chip: g.format.is_chip(),
        closest: POPS[closest],
        ancestry_sites: anc.report.sites,
        ancestry: anc.report,
        scores,
    })
}

/// The part of you (0-1) in groups under `DEV_MIN` of the people a score was developed with,
/// and the part in groups missing by name but maybe in a "multi-ancestry" share that does not
/// say which (with Europeans or without them): those are not taken as missing, only as
/// unknown.
fn represented(q: &[f64; admix::K], gwas: &[Share], dev: &[Share]) -> (f64, f64) {
    let named = |v: &[Share], code: &str| v.iter().filter(|x| x.code == code || (code == "eur" && x.code == "mae")).map(|x| x.pct).sum::<f64>().min(100.0);
    let mixed = |v: &[Share], code: &str| if code == "eur" { 0.0 } else { v.iter().filter(|x| x.code == "mae" || x.code == "mao").map(|x| x.pct).sum::<f64>().min(100.0) };
    let (mut missing, mut unknown) = (0.0, 0.0);
    for (k, p) in POPS.iter().enumerate() {
        let c = p.to_ascii_lowercase();
        if named(gwas, &c).max(named(dev, &c)) >= DEV_MIN {
            continue;
        }
        if mixed(gwas, &c).max(mixed(dev, &c)) >= DEV_MIN {
            unknown += q[k];
        } else {
            missing += q[k];
        }
    }
    (missing, unknown)
}

/// Fewer ancestry positions than this: the proportions are not estimated (the same floor as
/// the Ancestry section's, `dna_ancestry`, whose calibration starts at about 3,000).
const MIN_ANCESTRY_SITES: usize = 3_000;

/// A development cohort with less than this % of a group does not represent it.
const DEV_MIN: f64 = 10.0;
/// Part of your ancestry not represented from which the score is "doubtful"…
const UNREPRESENTED_PART: f64 = 0.2;
/// …and from which it counts as developed in another population.
const UNREPRESENTED_MOST: f64 = 0.8;

/// Reference group of every 1000 Genomes person, in the panel's order.
pub fn reference_groups(c: &Connection) -> Result<Vec<Option<usize>>, PolygenicError> {
    let mut st = c.prepare("SELECT pop, super_pop FROM sample ORDER BY idx")?;
    let rows = st.query_map([], |r| Ok(admix::group(&r.get::<_, String>(0)?, &r.get::<_, String>(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

struct AncestryResult {
    q: [f64; admix::K],
    amr_q: Vec<[f64; admix::K]>,
    report: Ancestry,
}

/// Your ancestry proportions from the positions gathered on every chromosome.
fn ancestry(mut parts: Vec<admix::Sites>, members: &[Vec<usize>], threads: usize) -> AncestryResult {
    parts.retain(|p| !p.is_empty());
    parts.sort_by_key(|p| p.chrom[0]);
    let mut sites = admix::Sites::default();
    for p in parts {
        sites.append(p);
    }
    let sizes: [u32; admix::K] = std::array::from_fn(|k| members[k].len() as u32);
    let blocks = sites.blocks();
    let reference = admix::reference(&sites, &sizes, members[admix::AMR].len(), threads);
    let present: [bool; admix::K] = std::array::from_fn(|k| sizes[k] > 0);
    // Under `MIN_ANCESTRY_SITES` positions the proportions are noise: not estimated.
    let estimated = sites.len() >= MIN_ANCESTRY_SITES;
    let (q, se) = if estimated {
        let e = admix::estimate(&reference.f, &present, &sites.you, &blocks, threads);
        (e.q, e.se)
    } else {
        // Nothing (or too little) to compare: Europeans, as most scores.
        let mut q = [0.0; admix::K];
        q[admix::EUR] = 1.0;
        (q, [0.0; admix::K])
    };
    let components = (0..admix::K)
        .map(|k| Component { code: POPS[k], samples: sizes[k], share: q[k], se: se[k], low: (q[k] - 1.96 * se[k]).max(0.0), high: (q[k] + 1.96 * se[k]).min(1.0) })
        .collect();
    let mixed = estimated && q.iter().all(|&x| x < admix::MIXED_BELOW);
    AncestryResult {
        q,
        amr_q: reference.amr_q,
        report: Ancestry {
            estimated,
            components,
            mixed,
            threshold: admix::MIXED_BELOW,
            sites: sites.len() as u64,
            spacing: admix::SPACING,
            chromosomes: blocks.len() as u32,
        },
    }
}

#[cfg(test)]
mod tests;
