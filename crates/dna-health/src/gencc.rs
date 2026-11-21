//! GenCC in the Health section: what many curation groups say about the genes of the
//! results, disease by disease, graded Reliable / Some doubt / Unreliable.
//!
//! - ClinGen's own submissions to GenCC are left out: they are the ClinGen tab.
//! - Where ClinGen has curated a gene, ClinGen decides its inheritance. Where it has not,
//!   GenCC's reliable pairs (definitive or strong evidence, the sources agreeing) give the
//!   inheritance and make it a disease gene for AlphaMissense and CADD.

use crate::classic::Reliability;
use crate::findings::{Curation, Inheritance};
use crate::names::{ConditionName, Namer};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const ID: &str = "gencc";
/// ClinGen's name as a GenCC submitter.
const CLINGEN: &str = "ClinGen";

/// One submission: who says it, how strong the evidence is, and when.
#[derive(Clone, Debug, Serialize)]
pub struct GenccSource {
    pub submitter: String,
    /// Definitive, Strong, Moderate, Supportive, Limited, Disputed, Refuted, No Known
    /// Disease Relationship, Animal Model Only.
    pub classification: String,
    pub moi: String,
    /// Date of the submission (`YYYY-MM-DD`).
    pub date: String,
    pub url: Option<String>,
}

/// One disease of the gene, with every source that speaks of it.
#[derive(Clone, Debug, Serialize)]
pub struct GenccDisease {
    pub disease: ConditionName,
    pub mondo: String,
    /// Inheritance named by its sources (unknown left out).
    pub moi: Vec<String>,
    /// The strongest classification of its sources.
    pub best: String,
    pub sources: Vec<GenccSource>,
    pub reliability: Reliability,
    /// Some sources say at least moderate and others limited or less, or some dispute it.
    pub disagree: bool,
    /// ClinGen has its own curation of this gene and disease (ClinGen tab).
    pub in_clingen: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct GenccGene {
    pub symbol: String,
    /// `HGNC:1100`, for the gene's page on GenCC's site.
    pub hgnc: Option<String>,
    /// ClinGen has curated this gene: its inheritance and the reading of your variants
    /// come from ClinGen.
    pub clingen_curated: bool,
    /// Inheritance the program takes from GenCC for this gene (only when ClinGen has not
    /// curated it and GenCC has a reliable disease).
    pub inheritance: Vec<String>,
    pub diseases: Vec<GenccDisease>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GenccSection {
    pub installed: bool,
    pub version: Option<String>,
    pub genes: Vec<GenccGene>,
}

struct Row {
    gene: String,
    hgnc: Option<String>,
    disease: String,
    mondo: String,
    source: GenccSource,
}

fn read_rows(st: &mut rusqlite::Statement, params: impl rusqlite::Params) -> rusqlite::Result<Vec<Row>> {
    let rows = st.query_map(params, |r| {
        let s = |i: usize| -> rusqlite::Result<String> { Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default()) };
        Ok(Row {
            gene: s(0)?,
            hgnc: r.get(8)?,
            disease: s(1)?,
            mondo: s(2)?,
            source: GenccSource { classification: s(3)?, moi: s(4)?, submitter: s(5)?, date: s(6)?, url: r.get(7)? },
        })
    })?;
    // ClinGen's submissions are the ClinGen tab.
    rows.filter(|r| r.as_ref().map_or(true, |r| r.source.submitter != CLINGEN)).collect()
}

const COLUMNS: &str = "gene, disease, mondo, classification, moi, submitter, date, url, hgnc";

/// How far one gene-disease pair can be trusted from what its sources say: the strongest
/// classification, the reliability and whether the sources disagree. At most "Some doubt"
/// when they disagree (at least moderate against limited or less) or one disputes or
/// refutes it.
pub fn grade(classes: &[&str]) -> (String, Reliability, bool) {
    let best = classes.iter().copied().min_by_key(|c| crate::classification_rank(c)).unwrap_or("");
    let at_least_moderate = classes.iter().any(|c| matches!(*c, "Definitive" | "Strong" | "Moderate"));
    let weak = classes.iter().any(|c| matches!(*c, "Limited" | "Disputed" | "Refuted" | "No Known Disease Relationship" | "Animal Model Only"));
    let disputed = |c: &str| matches!(c, "Disputed" | "Refuted");
    let any_disputed = classes.iter().any(|c| disputed(c));
    let disagree = (at_least_moderate && weak) || (any_disputed && classes.iter().any(|c| !disputed(c)));
    let mut rel = match best {
        "Definitive" | "Strong" => Reliability::Good,
        "Moderate" | "Supportive" => Reliability::Fair,
        _ => Reliability::Poor,
    };
    if (disagree || any_disputed) && rel == Reliability::Good {
        rel = Reliability::Fair;
    }
    (best.to_string(), rel, disagree)
}

struct Pair {
    disease: String,
    mondo: String,
    sources: Vec<GenccSource>,
    best: String,
    reliability: Reliability,
    disagree: bool,
}

/// The submissions of one gene, grouped by disease (MONDO) and graded.
fn pairs(rows: Vec<Row>) -> Vec<Pair> {
    let mut by: BTreeMap<String, (String, Vec<GenccSource>)> = BTreeMap::new();
    for r in rows {
        let key = if r.mondo.is_empty() { r.disease.to_lowercase() } else { r.mondo.clone() };
        let e = by.entry(key).or_insert_with(|| (r.disease.clone(), Vec::new()));
        e.1.push(r.source);
        if e.0.is_empty() {
            e.0 = r.disease;
        }
    }
    by.into_iter()
        .map(|(key, (disease, mut sources))| {
            sources.sort_by(|a, b| crate::classification_rank(&a.classification).cmp(&crate::classification_rank(&b.classification)).then(b.date.cmp(&a.date)));
            let classes: Vec<&str> = sources.iter().map(|s| s.classification.as_str()).collect();
            let (best, reliability, disagree) = grade(&classes);
            let mondo = if key.starts_with("MONDO:") { key } else { String::new() };
            Pair { disease, mondo, sources, best, reliability, disagree }
        })
        .collect()
}

/// Inheritance of a reliable pair: what its definitive and strong sources say (unknown left out).
fn pair_moi(p: &Pair, only_strong: bool) -> Vec<String> {
    let mut m: Vec<String> = p
        .sources
        .iter()
        .filter(|s| !only_strong || matches!(s.classification.as_str(), "Definitive" | "Strong"))
        .map(|s| s.moi.clone())
        .filter(|m| !m.is_empty() && m != "UD")
        .collect();
    m.sort();
    m.dedup();
    m
}

/// For the genes ClinGen has not curated, the inheritance of GenCC's reliable pairs,
/// added to `by_gene` (with `UD` when none is known): they become disease genes.
pub fn add_inheritance(store: &Store, curations: &HashMap<String, Vec<Curation>>, by_gene: &mut HashMap<String, Vec<String>>) -> rusqlite::Result<()> {
    let Some(conn) = store.open(ID)? else { return Ok(()) };
    let mut st = conn.prepare(&format!("SELECT {COLUMNS} FROM submission"))?;
    let mut per_gene: HashMap<String, Vec<Row>> = HashMap::new();
    for r in read_rows(&mut st, rusqlite::params![])? {
        if !curations.contains_key(&r.gene) {
            per_gene.entry(r.gene.clone()).or_default().push(r);
        }
    }
    for (gene, rows) in per_gene {
        let good: Vec<Pair> = pairs(rows).into_iter().filter(|p| p.reliability == Reliability::Good).collect();
        if good.is_empty() {
            continue;
        }
        let mut moi: Vec<String> = good.iter().flat_map(|p| pair_moi(p, true)).collect();
        moi.sort();
        moi.dedup();
        if moi.is_empty() {
            moi.push("UD".into());
        }
        by_gene.insert(gene, moi);
    }
    Ok(())
}

/// What GenCC says about each gene of the results.
pub fn section(store: &Store, symbols: &[String], inh: &Inheritance, namer: &Namer) -> rusqlite::Result<GenccSection> {
    let Some(conn) = store.open(ID)? else { return Ok(GenccSection::default()) };
    let mut st = conn.prepare(&format!("SELECT {COLUMNS} FROM submission WHERE gene=?1"))?;
    let mut genes = Vec::new();
    for sym in symbols {
        let rows = read_rows(&mut st, rusqlite::params![sym])?;
        if rows.is_empty() {
            continue;
        }
        let hgnc = rows.iter().find_map(|r| r.hgnc.clone());
        let curated = inh.curations.get(sym);
        let clingen_mondo: HashSet<&str> = curated.into_iter().flatten().map(|c| c.mondo.as_str()).collect();
        let mut diseases: Vec<GenccDisease> = pairs(rows)
            .into_iter()
            .map(|p| GenccDisease {
                disease: namer.name(&p.disease, &p.mondo),
                moi: pair_moi(&p, false),
                in_clingen: !p.mondo.is_empty() && clingen_mondo.contains(p.mondo.as_str()),
                mondo: p.mondo,
                best: p.best,
                sources: p.sources,
                reliability: p.reliability,
                disagree: p.disagree,
            })
            .collect();
        let rank = |r: Reliability| match r {
            Reliability::Good => 0,
            Reliability::Fair => 1,
            Reliability::Poor => 2,
        };
        diseases.sort_by(|a, b| {
            (rank(a.reliability), crate::classification_rank(&a.best), a.disease.en.to_lowercase())
                .cmp(&(rank(b.reliability), crate::classification_rank(&b.best), b.disease.en.to_lowercase()))
        });
        genes.push(GenccGene {
            symbol: sym.clone(),
            hgnc,
            clingen_curated: curated.is_some(),
            inheritance: if curated.is_some() { vec![] } else { inh.by_gene.get(sym).cloned().unwrap_or_default() },
            diseases,
        });
    }
    Ok(GenccSection { installed: true, version: store.installed(ID).map(|i| i.version), genes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grades_each_pair() {
        let g = |c: &[&str]| grade(c);
        assert_eq!(g(&["Definitive", "Strong"]), ("Definitive".into(), Reliability::Good, false));
        // Sources that disagree: at most "some doubt".
        assert_eq!(g(&["Definitive", "Limited"]), ("Definitive".into(), Reliability::Fair, true));
        assert_eq!(g(&["Strong", "Refuted"]), ("Strong".into(), Reliability::Fair, true));
        assert_eq!(g(&["Supportive", "Disputed"]), ("Supportive".into(), Reliability::Fair, true));
        assert_eq!(g(&["Moderate", "Supportive"]), ("Moderate".into(), Reliability::Fair, false));
        // A disputed relationship on its own is unreliable, not a disagreement.
        assert_eq!(g(&["Disputed", "Refuted"]), ("Disputed".into(), Reliability::Poor, false));
        assert_eq!(g(&["Limited", "Supportive"]), ("Supportive".into(), Reliability::Fair, false));
        assert_eq!(g(&["Animal Model Only"]), ("Animal Model Only".into(), Reliability::Poor, false));
    }
}
