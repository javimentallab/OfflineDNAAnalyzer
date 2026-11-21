//! The diseases of the Health results (the conditions of ClinVar and of the predictions, and
//! the diseases ClinGen proves for the genes found), each with its OMIM and Orphanet codes,
//! so the databases that describe diseases (MedlinePlus, HPO) can find them.
//!
//! Those databases say nothing about your variants: what they describe fits you as far as
//! the result that brings the disease does. Hence the reliability of each disease (the best
//! of the results that name it) and of each gene (the best of its results), which their tabs
//! use for their Reliable / Doubtful / Unreliable sub-tabs. PROVISIONAL split, still to be
//! decided by the author: a disease named by a result takes that result's reliability; a
//! disease the database only links to the gene is at most "fair"; anything deduced is "poor".
//! HPO also lowers each sign to its evidence (PCS good, TAS fair, IEA poor).

use crate::classic::{ClassicResult, Reliability};
use crate::extra::Prediction;
use crate::findings::Finding;
use crate::genes::GeneInfo;
use crate::names::ConditionName;
use rusqlite::{params, Connection};
use std::collections::{BTreeMap, HashMap, HashSet};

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
    /// The best reliability of the results that name it. A disease that only ClinGen links
    /// to a gene of your results (no variant of yours names it) is at most "fair".
    pub reliability: Reliability,
}

/// ClinGen levels that prove a gene causes a disease (the ones that give the inheritance).
const PROVEN: [&str; 3] = ["Definitive", "Strong", "Moderate"];

fn rank(r: Reliability) -> u8 {
    match r {
        Reliability::Good => 0,
        Reliability::Fair => 1,
        Reliability::Poor => 2,
    }
}

pub fn best(a: Reliability, b: Reliability) -> Reliability {
    if rank(a) <= rank(b) {
        a
    } else {
        b
    }
}

pub fn worse(a: Reliability, b: Reliability) -> Reliability {
    if rank(a) >= rank(b) {
        a
    } else {
        b
    }
}

/// What something deduced by imputation is worth in Health: always "poor".
fn read_or_poor(r: Reliability, imputed: bool) -> Reliability {
    if imputed {
        Reliability::Poor
    } else {
        r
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
    let mut add = |name: &ConditionName, genes: &[String], deduced: bool, reliability: Reliability| {
        let d = by_name.entry(name.en.to_lowercase()).or_insert_with(|| ResultDisease {
            name: name.clone(),
            codes: Vec::new(),
            mondo_only: false,
            genes: Vec::new(),
            deduced: true,
            reliability: Reliability::Poor,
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
        d.reliability = best(d.reliability, read_or_poor(reliability, deduced));
    };
    for f in findings {
        for c in &f.conditions {
            add(c, &f.genes, f.imputed.is_some(), f.reliability);
        }
    }
    for p in predictions {
        for c in &p.conditions {
            add(c, &p.genes, p.imputed.is_some(), p.reliability);
        }
    }
    for g in genes {
        for c in g.clingen.iter().filter(|c| PROVEN.contains(&c.classification.as_str())) {
            add(&c.disease, std::slice::from_ref(&g.symbol), !read.contains(g.symbol.as_str()), Reliability::Fair);
        }
    }
    let mut out: Vec<ResultDisease> = by_name.into_values().collect();
    for d in &mut out {
        let (codes, mondo_only) = codes_of(&d.name, orpha);
        d.codes = codes;
        d.mondo_only = mondo_only;
        d.genes.sort();
    }
    out
}

/// The best reliability of the results of each gene (deduced ones count as "poor").
pub fn gene_levels(findings: &[Finding], predictions: &[Prediction], classic: &[ClassicResult]) -> HashMap<String, Reliability> {
    let mut m: HashMap<String, Reliability> = HashMap::new();
    let mut put = |g: &str, r: Reliability| {
        let e = m.entry(g.to_string()).or_insert(r);
        *e = best(*e, r);
    };
    for f in findings {
        for g in &f.genes {
            put(g, read_or_poor(f.reliability, f.imputed.is_some()));
        }
    }
    for p in predictions {
        for g in &p.genes {
            put(g, read_or_poor(p.reliability, p.imputed.is_some()));
        }
    }
    for c in classic.iter().filter(|c| !c.observed.is_empty()) {
        for g in c.gene.split('/') {
            put(g, c.reliability);
        }
    }
    m
}

/// How far what a database says about a disease of gene `gene` fits you: as far as the
/// result that names it (`d`); a disease of the gene that no result of yours names is at
/// most "fair", and no better than the gene's own results.
pub fn level_for(d: Option<&ResultDisease>, gene: &str, levels: &HashMap<String, Reliability>) -> Reliability {
    match d {
        Some(d) if d.deduced => Reliability::Poor,
        Some(d) => d.reliability,
        None => worse(Reliability::Fair, levels.get(gene).copied().unwrap_or(Reliability::Poor)),
    }
}

/// What MedlinePlus Genetics and HPO say about the genes and diseases of the results, each
/// `None` when that database is not installed. A failure of one of them does not stop the
/// analysis: its tab then says nothing.
#[allow(clippy::too_many_arguments)]
pub fn annotate(
    store: &dna_db::Store,
    lang: &str,
    orpha_id: &str,
    findings: &[Finding],
    predictions: &[Prediction],
    classic: &[ClassicResult],
    genes: &[GeneInfo],
    namer: &crate::names::Namer,
) -> (Option<Vec<crate::medline::MedlineGene>>, Option<crate::phenotypes::HpoReport>) {
    let medline = store.open("medlineplus_genetics").ok().flatten();
    let hpo = store.open("hpo").ok().flatten();
    if medline.is_none() && hpo.is_none() {
        return (None, None);
    }
    let orpha = store.open(orpha_id).ok().flatten();
    let diseases = collect(findings, predictions, genes, orpha.as_ref());
    let levels = gene_levels(findings, predictions, classic);
    let symbols: Vec<String> = genes.iter().map(|g| g.symbol.clone()).collect();
    let m = medline.map(|c| crate::medline::annotate(&c, &symbols, &diseases, &levels).unwrap_or_default());
    let h = hpo.and_then(|c| crate::phenotypes::annotate(&c, store, lang, &symbols, &diseases, &levels, namer).ok());
    (m, h)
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
            if let Ok(mut st) = o.prepare_cached("SELECT code FROM xref WHERE ref=?1") {
                if let Ok(rows) = st.query_map(params![m], |r| r.get::<_, String>(0)) {
                    for c in rows.flatten() {
                        push(format!("ORPHA:{c}"));
                    }
                }
            }
        }
    }
    let mondo_only = codes.is_empty() && !mondo.is_empty();
    (codes, mondo_only)
}
