//! The diseases of the Health results (the conditions of ClinVar and of the predictions, and
//! the diseases ClinGen proves for the genes found), each with its OMIM and Orphanet codes,
//! so the databases that describe diseases (MedlinePlus, HPO) can find them.
//!
//! Those databases say nothing about your variants: what they describe fits you as far as
//! the result that brings the disease does. Hence the reliability of each disease (the best
//! of the results that name it) and of each gene (the best of its results), which their tabs
//! use for their Reliable / Doubtful / Unreliable sub-tabs. Decided by the author (25-nov): a
//! disease takes the level of ClinVar's review stars of the results that name it (the best of
//! them), lowered as those results are by the reading of your file (`source_level` keeps
//! ClinVar's); a disease that no ClinVar result names (only a prediction, or ClinGen through
//! the gene) has no level, since no database classifies it. HPO shows only the diseases that a
//! ClinVar result names, at that result's level (decided by the author, 30-nov); the evidence
//! code of each sign (PCS, TAS, IEA) is only a label, not a level.

use crate::classic::Reliability;
use crate::extra::Prediction;
use crate::findings::Finding;
use crate::genes::GeneInfo;
use crate::names::ConditionName;
use rusqlite::{params, Connection};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug)]
pub struct ResultDisease {
    pub name: ConditionName,
    /// OMIM and Orphanet codes as HPO writes them (`OMIM:219700`, `ORPHA:586`).
    pub codes: Vec<String>,
    /// It came only with MONDO codes, and Orphanet (when installed) has none of them.
    pub mondo_only: bool,
    pub genes: Vec<String>,
    /// Every result that brings it was deduced by imputation, none was read.
    pub deduced: bool,
    /// The best level among the ClinVar results that name it (their review stars, lowered by
    /// the reading of your file); `None` when no ClinVar result names it.
    pub reliability: Option<Reliability>,
    /// The same from the review stars alone, when the reading lowered it.
    pub source_level: Option<Reliability>,
}

/// ClinGen levels that prove a gene causes a disease (the ones that give the inheritance).
const PROVEN: [&str; 3] = ["Definitive", "Strong", "Moderate"];

pub fn best(a: Reliability, b: Reliability) -> Reliability {
    a.better(b)
}

pub fn worse(a: Reliability, b: Reliability) -> Reliability {
    a.worse(b)
}

/// ClinVar's review stars as a level, the classification ClinVar itself gives (decided by the
/// author, 25-nov): two or more stars Fiable, one Con dudas, none Poco fiable.
pub fn stars_level(stars: u8) -> Reliability {
    match stars {
        s if s >= 2 => Reliability::Good,
        1 => Reliability::Fair,
        _ => Reliability::Poor,
    }
}

/// The better of two levels that may be missing (a missing one does not count).
pub fn best_known(a: Option<Reliability>, b: Option<Reliability>) -> Option<Reliability> {
    match (a, b) {
        (Some(x), Some(y)) => Some(best(x, y)),
        (x, None) => x,
        (None, y) => y,
    }
}

/// `orpha` is the Orphanet database of the interface language, when installed: its links
/// turn the MONDO codes of ClinGen into Orphanet codes.
pub fn collect(findings: &[Finding], predictions: &[Prediction], genes: &[GeneInfo], orpha: Option<&Connection>) -> Vec<ResultDisease> {
    // Genes with something read (not deduced): their ClinGen diseases are not deduced.
    let mut read: HashSet<&str> = HashSet::new();
    read.extend(findings.iter().filter(|f| f.imputed.is_none()).flat_map(|f| f.genes.iter().map(String::as_str)));
    read.extend(predictions.iter().filter(|p| p.imputed.is_none()).flat_map(|p| p.genes.iter().map(String::as_str)));
    read.extend(genes.iter().filter(|g| g.variants.iter().any(|v| v.from == "classic")).map(|g| g.symbol.as_str()));
    let mut by_name: BTreeMap<String, ResultDisease> = BTreeMap::new();
    let mut add = |name: &ConditionName, genes: &[String], deduced: bool, reliability: Option<Reliability>, source: Option<Reliability>| {
        let d = by_name.entry(name.en.to_lowercase()).or_insert_with(|| ResultDisease {
            name: name.clone(),
            codes: Vec::new(),
            mondo_only: false,
            genes: Vec::new(),
            deduced: true,
            reliability: None,
            source_level: None,
        });
        for id in &name.ids {
            if !d.name.ids.contains(id) {
                d.name.ids.push(id.clone());
            }
        }
        if d.name.orpha_code.is_none() {
            d.name.orpha_code.clone_from(&name.orpha_code);
        }
        for g in genes {
            if !d.genes.contains(g) {
                d.genes.push(g.clone());
            }
        }
        d.deduced &= deduced;
        d.reliability = best_known(d.reliability, reliability);
        // Kept as the stars' level for now; only said below when the reading lowered it.
        d.source_level = best_known(d.source_level, source);
    };
    // ClinVar results: the level of their review stars, as the result has it after the reading.
    for f in findings {
        for c in &f.conditions {
            add(c, &f.genes, f.imputed.is_some(), Some(f.reliability), Some(f.source_level.unwrap_or(f.reliability)));
        }
    }
    // Predictions and ClinGen's diseases of the genes: no database classifies them, no level.
    for p in predictions {
        for c in &p.conditions {
            add(c, &p.genes, p.imputed.is_some(), None, None);
        }
    }
    for g in genes {
        for c in g.clingen.iter().filter(|c| PROVEN.contains(&c.classification.as_str())) {
            add(&c.disease, std::slice::from_ref(&g.symbol), !read.contains(g.symbol.as_str()), None, None);
        }
    }
    let mut out: Vec<ResultDisease> = by_name.into_values().collect();
    for d in &mut out {
        if d.source_level == d.reliability {
            d.source_level = None;
        }
        let (codes, mondo_only) = codes_of(&d.name, orpha);
        d.codes = codes;
        d.mondo_only = mondo_only;
        d.genes.sort();
    }
    out
}

/// The level of what a database says about a disease: the level of the ClinVar results that
/// name it (`d`); `None` for a disease no ClinVar result names.
pub fn level_for(d: Option<&ResultDisease>) -> Option<Reliability> {
    d.and_then(|d| d.reliability)
}

/// ClinVar's own level for that disease, only when the reading of your file lowered it.
pub fn source_level_for(d: Option<&ResultDisease>) -> Option<Reliability> {
    d.and_then(|d| d.source_level)
}

/// What MedlinePlus Genetics and HPO say about the genes and diseases of the results, each
/// `None` when that database is not installed. A failure of one of them does not stop the
/// analysis: its tab then says nothing.
pub fn annotate(
    store: &dna_db::Store,
    lang: &str,
    orpha_id: &str,
    findings: &[Finding],
    predictions: &[Prediction],
    genes: &[GeneInfo],
) -> (Option<Vec<crate::medline::MedlineGene>>, Option<crate::phenotypes::HpoReport>) {
    let medline = store.open("medlineplus_genetics").ok().flatten();
    let hpo = store.open("hpo").ok().flatten();
    if medline.is_none() && hpo.is_none() {
        return (None, None);
    }
    let orpha = store.open(orpha_id).ok().flatten();
    let diseases = collect(findings, predictions, genes, orpha.as_ref());
    let symbols: Vec<String> = genes.iter().map(|g| g.symbol.clone()).collect();
    let m = medline.map(|c| crate::medline::annotate(&c, lang, &symbols, &diseases).unwrap_or_default());
    let h = hpo.and_then(|c| crate::phenotypes::annotate(&c, store, lang, &symbols, &diseases).ok());
    (m, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::{Category, Interpretation, Zygosity};

    fn finding(stars: u8, reliability: Reliability, source_level: Option<Reliability>) -> Finding {
        Finding {
            variation_id: Some(1),
            rsid: None,
            chrom: "7".into(),
            pos: 1,
            reference: "A".into(),
            alternate: "G".into(),
            genes: vec!["CFTR".into()],
            conditions: vec![ConditionName { en: "Cystic fibrosis".into(), local: None, origin: None, orpha_code: None, ids: vec!["OMIM:219700".into()] }],
            gene_validity: vec![],
            significance: "Pathogenic".into(),
            category: Category::Pathogenic,
            stars,
            review: String::new(),
            consequence: vec![],
            allele_frequency: None,
            frequency_source: None,
            alphamissense: None,
            cadd: None,
            genotype: "AG".into(),
            imputed: None,
            copies: 1,
            zygosity: Zygosity::Heterozygous,
            acmg: false,
            inheritance: vec![],
            interpretation: Interpretation::Carrier,
            reliability,
            source_level,
            reasons: vec![],
            lifted_from: None,
        }
    }

    /// A disease takes its result's level after the reading, and says ClinVar's when lowered.
    #[test]
    fn the_reading_of_the_result_lowers_its_disease() {
        let lowered = collect(&[finding(3, Reliability::Poor, Some(Reliability::Good))], &[], &[], None);
        assert_eq!((lowered[0].reliability, lowered[0].source_level), (Some(Reliability::Poor), Some(Reliability::Good)));
        let read = collect(&[finding(3, Reliability::Good, None)], &[], &[], None);
        assert_eq!((read[0].reliability, read[0].source_level), (Some(Reliability::Good), None));
    }
}

fn codes_of(name: &ConditionName, orpha: Option<&Connection>) -> (Vec<String>, bool) {
    let mut codes: Vec<String> = Vec::new();
    let mut push = |c: String| {
        if !codes.contains(&c) {
            codes.push(c);
        }
    };
    let mut mondo = Vec::new();
    for id in &name.ids {
        if id.starts_with("OMIM:") {
            push(id.clone());
        } else if let Some(c) = id.strip_prefix("Orphanet:") {
            push(format!("ORPHA:{c}"));
        } else if id.starts_with("MONDO:") {
            mondo.push(id.as_str());
        }
    }
    if let Some(c) = &name.orpha_code {
        push(format!("ORPHA:{c}"));
    }
    // MONDO -> Orphanet. Orphanet -> OMIM is not used: an Orphanet group would bring every
    // OMIM disease under it.
    if let Some(o) = orpha {
        for m in &mondo {
            if let Ok(mut st) = o.prepare_cached("SELECT code FROM xref WHERE ref=?1")
                && let Ok(rows) = st.query_map(params![m], |r| r.get::<_, String>(0))
            {
                for c in rows.flatten() {
                    push(format!("ORPHA:{c}"));
                }
            }
        }
    }
    let mondo_only = codes.is_empty() && !mondo.is_empty();
    (codes, mondo_only)
}
