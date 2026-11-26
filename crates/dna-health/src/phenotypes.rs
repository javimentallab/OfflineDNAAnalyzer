//! Human Phenotype Ontology in Health: for each gene of the results, the signs and symptoms
//! HPO describes in its diseases, with the evidence of each one (PCS, TAS, IEA), its
//! frequency, onset and sex. Term names in the interface language only when HPO publishes
//! an official translation (`hpo_<language>`); otherwise in English.

use crate::classic::Reliability;
use crate::disease_refs::{level_for, source_level_for, worse, ResultDisease};
use crate::names::{ConditionName, Namer};
use dna_db::Store;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::BTreeMap;

/// Diseases shown for a gene when none of your results names one HPO describes.
const OTHER_DISEASES: usize = 4;

#[derive(Clone, Debug, Serialize)]
pub struct HpoTerm {
    /// In the interface language when HPO has an official translation, otherwise English.
    pub name: String,
    /// The English name, only when `name` is a translation.
    pub en: Option<String>,
    /// The body system it belongs to (a child of "Phenotypic abnormality", or "Clinical course").
    pub system: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HpoAnnotation {
    pub term: String,
    /// PCS (published clinical study), TAS (traceable author statement), IEA (inferred
    /// from electronic annotation).
    pub evidence: String,
    /// The evidence (PCS good, TAS fair, IEA poor), no better than the ClinVar level of the
    /// disease when it has one (see `disease_refs::level_for`).
    pub reliability: Reliability,
    /// The level without the reading of your file (HPO's evidence and ClinVar's level of the
    /// disease), only when the reading lowered it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    /// HPO says the disease does NOT have it.
    pub negated: bool,
    /// An HPO term (`HP:0040281`), a count (`12/13`) or a percentage (`45%`).
    pub frequency: Option<String>,
    /// An HPO term.
    pub onset: Option<String>,
    pub sex: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HpoDisease {
    /// `OMIM:219700`, `ORPHA:586`, `DECIPHER:1`.
    pub id: String,
    pub name: ConditionName,
    /// One of your results names it (otherwise it is only a disease of the gene).
    pub in_results: bool,
    pub annotations: Vec<HpoAnnotation>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HpoGene {
    pub symbol: String,
    pub diseases: Vec<HpoDisease>,
    /// Diseases of the gene in HPO that are not shown.
    pub more: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct HpoReport {
    /// The HPO release of the annotations (`2026-09-02`), shown next to the data as HPO asks.
    pub release: Option<String>,
    /// The official translation used for the term names (`hpo_es`), if any.
    pub translation: Option<String>,
    pub terms: BTreeMap<String, HpoTerm>,
    pub genes: Vec<HpoGene>,
}

fn evidence_level(e: &str) -> Reliability {
    match e {
        "PCS" => Reliability::Good,
        "TAS" => Reliability::Fair,
        _ => Reliability::Poor,
    }
}

/// Namer codes of an HPO disease id (`ORPHA:586` -> `Orphanet:586`).
fn namer_ids(id: &str) -> String {
    id.strip_prefix("ORPHA:").map(|c| format!("Orphanet:{c}")).unwrap_or_else(|| id.to_string())
}

#[allow(clippy::too_many_arguments)]
pub fn annotate(
    conn: &Connection,
    store: &Store,
    lang: &str,
    genes: &[String],
    diseases: &[ResultDisease],
    namer: &Namer,
) -> rusqlite::Result<HpoReport> {
    let mut st_known = conn.prepare("SELECT name FROM disease WHERE id=?1")?;
    let mut st_gene = conn.prepare("SELECT d.id, d.name FROM gene_disease g JOIN disease d ON d.id = g.disease WHERE g.gene=?1 ORDER BY d.id")?;
    let mut st_ann = conn.prepare("SELECT term, negated, evidence, onset, frequency, sex FROM annotation WHERE disease=?1")?;
    let mut out = Vec::new();
    for g in genes {
        // (HPO id, HPO name, the disease of your results)
        let mut chosen: Vec<(String, String, Option<&ResultDisease>)> = Vec::new();
        for d in diseases.iter().filter(|d| d.genes.contains(g)) {
            for c in &d.codes {
                if chosen.iter().any(|(id, _, _)| id == c) {
                    continue;
                }
                if let Some(name) = st_known.query_map(params![c], |r| r.get::<_, String>(0))?.flatten().next() {
                    chosen.push((c.clone(), name, Some(d)));
                }
            }
        }
        let mut more = 0u32;
        if chosen.is_empty() {
            let all: Vec<(String, String)> = st_gene.query_map(params![g], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
            more = all.len().saturating_sub(OTHER_DISEASES) as u32;
            chosen.extend(all.into_iter().take(OTHER_DISEASES).map(|(id, name)| (id, name, None)));
        }
        let mut list = Vec::new();
        for (id, hpo_name, d) in chosen {
            let level = level_for(d);
            let source = source_level_for(d).or(level);
            let mut annotations: Vec<HpoAnnotation> = Vec::new();
            let rows = st_ann.query_map(params![id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, bool>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                ))
            })?;
            for row in rows {
                let (term, negated, evidence, onset, frequency, sex) = row?;
                let reliability = level.map_or(evidence_level(&evidence), |l| worse(evidence_level(&evidence), l));
                let base = source.map_or(evidence_level(&evidence), |l| worse(evidence_level(&evidence), l));
                let a = HpoAnnotation { reliability, source_level: (base != reliability).then_some(base), term, evidence, negated, frequency, onset, sex };
                let same = |b: &HpoAnnotation| {
                    (&b.term, &b.evidence, b.negated, &b.frequency, &b.onset, &b.sex) == (&a.term, &a.evidence, a.negated, &a.frequency, &a.onset, &a.sex)
                };
                if !annotations.iter().any(same) {
                    annotations.push(a);
                }
            }
            if annotations.is_empty() {
                continue;
            }
            let name = match d {
                Some(d) => d.name.clone(),
                None => namer.name(&hpo_name, &namer_ids(&id)),
            };
            list.push(HpoDisease { id, name, in_results: d.is_some(), annotations });
        }
        if !list.is_empty() {
            out.push(HpoGene { symbol: g.clone(), diseases: list, more });
        }
    }
    // The names of every term used: signs, onsets, frequencies and their body systems.
    let mut terms: BTreeMap<String, HpoTerm> = BTreeMap::new();
    {
        let mut st_term = conn.prepare("SELECT name, system FROM term WHERE id=?1")?;
        let mut want: Vec<String> = Vec::new();
        for a in out.iter().flat_map(|g| g.diseases.iter()).flat_map(|d| d.annotations.iter()) {
            want.push(a.term.clone());
            want.extend(a.onset.iter().cloned());
            want.extend(a.frequency.iter().filter(|f| f.starts_with("HP:")).cloned());
        }
        let mut i = 0;
        while i < want.len() {
            let id = want[i].clone();
            i += 1;
            if terms.contains_key(&id) {
                continue;
            }
            if let Some((name, system)) = st_term.query_map(params![id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))?.flatten().next() {
                if let Some(s) = &system {
                    want.push(s.clone());
                }
                terms.insert(id, HpoTerm { name, en: None, system });
            }
        }
    }
    let base = lang.split('-').next().unwrap_or(lang);
    let tr_id = format!("hpo_{base}");
    let mut translation = None;
    if base != "en" && store.is_current(&tr_id)
        && let Some(tc) = store.open(&tr_id)?
    {
        let mut st = tc.prepare("SELECT name FROM label WHERE id=?1")?;
        for (id, t) in terms.iter_mut() {
            if let Some(local) = st.query_map(params![id], |r| r.get::<_, String>(0))?.flatten().next() {
                t.en = Some(std::mem::replace(&mut t.name, local));
            }
        }
        translation = Some(tr_id);
    }
    let release = conn.query_row("SELECT value FROM meta WHERE key='annotations_version'", [], |r| r.get::<_, String>(0)).ok().filter(|v| !v.is_empty());
    Ok(HpoReport { release, translation, terms, genes: out })
}

#[cfg(test)]
#[path = "disease_info_tests.rs"]
mod tests;
