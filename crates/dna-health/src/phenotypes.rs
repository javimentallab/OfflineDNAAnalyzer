//! Human Phenotype Ontology in Health: for each gene of the results, the signs and symptoms
//! HPO describes in the diseases that a ClinVar result of yours names (same code or same
//! name, as MedlinePlus), with the evidence of each one (PCS, TAS, IEA), its frequency, onset
//! and sex. The level of each disease is that of the ClinVar result that names it; the
//! interface takes it from the findings (decided by the author, 30-nov), so it is not here.
//! Term names in the interface language only when HPO publishes an official translation
//! (`hpo_<language>`); otherwise in English.

use crate::disease_refs::ResultDisease;
use crate::names::ConditionName;
use dna_db::Store;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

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
    /// from electronic annotation): how well this sign is documented, not a level.
    pub evidence: String,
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
    /// The name of the disease of your results that names it.
    pub name: ConditionName,
    pub annotations: Vec<HpoAnnotation>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HpoGene {
    pub symbol: String,
    /// Those a ClinVar result of yours names; none when it names none (only `more`).
    pub diseases: Vec<HpoDisease>,
    /// Other diseases HPO links to the gene, not shown (by name: OMIM and Orphanet often
    /// describe the same one).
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

pub fn annotate(conn: &Connection, store: &Store, lang: &str, genes: &[String], diseases: &[ResultDisease]) -> rusqlite::Result<HpoReport> {
    let mut st_known = conn.prepare("SELECT name FROM disease WHERE id=?1")?;
    let mut st_gene = conn.prepare("SELECT d.id, d.name FROM gene_disease g JOIN disease d ON d.id = g.disease WHERE g.gene=?1 ORDER BY d.id")?;
    let mut st_ann = conn.prepare("SELECT term, negated, evidence, onset, frequency, sex FROM annotation WHERE disease=?1")?;
    let mut out = Vec::new();
    for g in genes {
        // The diseases of your ClinVar results with this gene (the others have no level).
        let mine: Vec<&ResultDisease> = diseases.iter().filter(|d| d.genes.contains(g) && d.reliability.is_some()).collect();
        let of_gene: Vec<(String, String)> = st_gene.query_map(params![g], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
        // (HPO id, HPO name, the disease of your results): by code, then by name.
        let mut chosen: Vec<(String, String, &ResultDisease)> = Vec::new();
        for d in &mine {
            for c in &d.codes {
                if chosen.iter().any(|(id, _, _)| id == c) {
                    continue;
                }
                if let Some(name) = st_known.query_map(params![c], |r| r.get::<_, String>(0))?.flatten().next() {
                    chosen.push((c.clone(), name, d));
                }
            }
        }
        for (id, name) in &of_gene {
            if chosen.iter().any(|(c, _, _)| c == id) {
                continue;
            }
            if let Some(d) = mine.iter().find(|d| d.name.en.eq_ignore_ascii_case(name)) {
                chosen.push((id.clone(), name.clone(), d));
            }
        }
        let shown: HashSet<String> = chosen.iter().map(|(_, n, _)| n.to_lowercase()).collect();
        let more = of_gene.iter().filter(|(id, _)| !chosen.iter().any(|(c, _, _)| c == id)).map(|(_, n)| n.to_lowercase()).filter(|n| !shown.contains(n)).collect::<HashSet<_>>().len() as u32;
        let mut list = Vec::new();
        for (id, _, d) in chosen {
            let mut annotations: Vec<HpoAnnotation> = Vec::new();
            let rows = st_ann.query_map(params![id], |r| {
                Ok(HpoAnnotation { term: r.get(0)?, negated: r.get(1)?, evidence: r.get(2)?, onset: r.get(3)?, frequency: r.get(4)?, sex: r.get(5)? })
            })?;
            for row in rows {
                let a = row?;
                let same = |b: &HpoAnnotation| {
                    (&b.term, &b.evidence, b.negated, &b.frequency, &b.onset, &b.sex) == (&a.term, &a.evidence, a.negated, &a.frequency, &a.onset, &a.sex)
                };
                if !annotations.iter().any(same) {
                    annotations.push(a);
                }
            }
            if !annotations.is_empty() {
                list.push(HpoDisease { id, name: d.name.clone(), annotations });
            }
        }
        if !list.is_empty() || more > 0 {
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

/// The official names of these HPO terms in `lang`, as an analysis in that language gives them:
/// the translation used (`hpo_es`; `None` in English or when it is not installed) and term ->
/// name for the terms it has. To show a saved result in another language without analysing it
/// again.
pub fn translated_names(store: &Store, lang: &str, ids: &[String]) -> rusqlite::Result<(Option<String>, BTreeMap<String, String>)> {
    let base = lang.split('-').next().unwrap_or(lang);
    let tr_id = format!("hpo_{base}");
    let mut names = BTreeMap::new();
    if base == "en" || !store.is_current(&tr_id) {
        return Ok((None, names));
    }
    let Some(tc) = store.open(&tr_id)? else { return Ok((None, names)) };
    let mut st = tc.prepare("SELECT name FROM label WHERE id=?1")?;
    for id in ids {
        if let Some(local) = st.query_map(params![id], |r| r.get::<_, String>(0))?.flatten().next() {
            names.insert(id.clone(), local);
        }
    }
    Ok((Some(tr_id), names))
}

#[cfg(test)]
#[path = "disease_info_tests.rs"]
mod tests;
