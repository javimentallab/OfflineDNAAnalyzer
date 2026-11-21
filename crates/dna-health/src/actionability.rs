//! ClinGen Actionability in the Health section: for each gene of the results, whether
//! something can be done medically if a variant that causes the disease is confirmed.
//! Graded by the consensus assertion; curations still pending are left out. Each one says
//! whether its disease is one of those of your results in the gene.

use crate::classic::{ClassicResult, Reliability};
use crate::extra::Prediction;
use crate::findings::{Finding, Inheritance};
use crate::gencc::GenccSection;
use crate::names::{ConditionName, Namer};
use dna_db::Store;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

pub const ID: &str = "clingen_actionability";

#[derive(Clone, Debug, Serialize)]
pub struct ActionItem {
    pub disease: ConditionName,
    /// `MONDO:...` and `OMIM:...`, when the curation gives them.
    pub mondo: Option<String>,
    pub omim: Option<String>,
    /// Definitive, Strong, Moderate, Limited or Insufficient.
    pub assertion: String,
    /// `adult` or `pediatric`.
    pub context: String,
    /// Last update of the curation (`YYYY-MM-DD`).
    pub updated: Option<String>,
    pub url: String,
    /// The disease is one of those of your results in this gene.
    pub matches_results: bool,
    pub reliability: Reliability,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActionGene {
    pub symbol: String,
    pub items: Vec<ActionItem>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ActionabilitySection {
    pub installed: bool,
    pub version: Option<String>,
    pub genes: Vec<ActionGene>,
}

/// Reliability of a consensus assertion; `None` for those that do not conclude.
pub fn reliability(assertion: &str) -> Option<Reliability> {
    match assertion {
        "Definitive" | "Strong" => Some(Reliability::Good),
        "Moderate" => Some(Reliability::Fair),
        "Limited" | "Insufficient" => Some(Reliability::Poor),
        _ => None,
    }
}

fn add_ids(set: &mut HashSet<String>, ids: &str) {
    for id in ids.split(['|', ',']).map(str::trim).filter(|x| x.starts_with("MONDO:") || x.starts_with("OMIM:")) {
        set.insert(id.to_string());
    }
}

/// The diseases of your results in each gene, as identifiers (`MONDO:`, `OMIM:`) and
/// lower-case names: those ClinVar gives for your variants; for the genes with only
/// predictions or classic markers, the diseases ClinGen (at least moderate) or GenCC
/// (reliable) tie to the gene.
pub fn result_diseases(
    clinvar: &rusqlite::Connection,
    findings: &[Finding],
    predictions: &[Prediction],
    classic: &[ClassicResult],
    inh: &Inheritance,
    gencc: &GenccSection,
) -> HashMap<String, HashSet<String>> {
    let mut out: HashMap<String, HashSet<String>> = HashMap::new();
    let mut st = clinvar.prepare("SELECT condition_ids FROM variant WHERE chrom=?1 AND pos=?2 AND alt=?3").ok();
    for f in findings {
        let mut ids = HashSet::new();
        if let (Some(st), Some(c)) = (st.as_mut(), dna_core::Chrom::parse(&f.chrom)) {
            if let Ok(rows) = st.query_map(rusqlite::params![c.index(), f.pos, f.alternate], |r| r.get::<_, Option<String>>(0)) {
                for s in rows.flatten().flatten() {
                    add_ids(&mut ids, &s);
                }
            }
        }
        for c in &f.conditions {
            ids.insert(c.en.to_lowercase());
        }
        for g in &f.genes {
            out.entry(g.clone()).or_default().extend(ids.iter().cloned());
        }
    }
    let others = predictions.iter().flat_map(|p| p.genes.iter().cloned()).chain(classic.iter().flat_map(|c| c.gene.split('/').map(str::to_string)));
    for g in others {
        if out.contains_key(&g) {
            continue;
        }
        let mut ids = HashSet::new();
        for c in inh.curations.get(&g).into_iter().flatten() {
            if matches!(c.classification.as_str(), "Definitive" | "Strong" | "Moderate") {
                add_ids(&mut ids, &c.mondo);
                ids.insert(c.disease.to_lowercase());
            }
        }
        for d in gencc.genes.iter().filter(|x| x.symbol == g).flat_map(|x| &x.diseases) {
            if d.reliability == Reliability::Good {
                add_ids(&mut ids, &d.mondo);
                ids.insert(d.disease.en.to_lowercase());
            }
        }
        out.insert(g, ids);
    }
    out
}

/// What ClinGen Actionability says about each gene of the results.
pub fn section(store: &Store, symbols: &[String], diseases: &HashMap<String, HashSet<String>>, namer: &Namer) -> rusqlite::Result<ActionabilitySection> {
    let Some(conn) = store.open(ID)? else { return Ok(ActionabilitySection::default()) };
    let mut st = conn.prepare("SELECT context, doc, disease, omim, mondo, assertion, updated FROM curation WHERE gene=?1")?;
    let mut genes = Vec::new();
    let empty = HashSet::new();
    for sym in symbols {
        let yours = diseases.get(sym).unwrap_or(&empty);
        let mut items: Vec<ActionItem> = st
            .query_map(rusqlite::params![sym], |r| {
                let s = |i: usize| -> rusqlite::Result<String> { Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default()) };
                Ok((s(0)?, s(1)?, s(2)?, s(3)?, s(4)?, s(5)?, r.get::<_, Option<String>>(6)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .filter_map(|(context, doc, disease, omim, mondo, assertion, updated)| {
                let reliability = reliability(&assertion)?;
                let mondo = (!mondo.is_empty()).then(|| format!("MONDO:{mondo}"));
                let omim = (!omim.is_empty()).then(|| format!("OMIM:{omim}"));
                let ids: Vec<&str> = mondo.iter().chain(omim.iter()).map(String::as_str).collect();
                let matches_results = ids.iter().any(|i| yours.contains(*i)) || yours.contains(&disease.to_lowercase());
                let ctx = if context.eq_ignore_ascii_case("pediatric") { "Pediatric" } else { "Adult" };
                Some(ActionItem {
                    disease: namer.name(&disease, &ids.join(",")),
                    url: format!("https://actionability.clinicalgenome.org/ac/{ctx}/ui/stg2SummaryRpt?doc={doc}"),
                    mondo,
                    omim,
                    assertion,
                    context: ctx.to_ascii_lowercase(),
                    updated,
                    matches_results,
                    reliability,
                })
            })
            .collect();
        if items.is_empty() {
            continue;
        }
        let rank = |a: &ActionItem| {
            let r = match a.reliability {
                Reliability::Good => 0,
                Reliability::Fair => 1,
                Reliability::Poor => 2,
            };
            let s = ["Definitive", "Strong", "Moderate", "Limited", "Insufficient"].iter().position(|x| *x == a.assertion).unwrap_or(9);
            (r, !a.matches_results, s, a.context.clone())
        };
        items.sort_by_key(rank);
        genes.push(ActionGene { symbol: sym.clone(), items });
    }
    Ok(ActionabilitySection { installed: true, version: store.installed(ID).map(|i| i.version), genes })
}

#[cfg(test)]
mod tests {
    #[test]
    fn assertions_to_reliability() {
        use super::reliability;
        use crate::classic::Reliability::*;
        assert_eq!(reliability("Definitive"), Some(Good));
        assert_eq!(reliability("Strong"), Some(Good));
        assert_eq!(reliability("Moderate"), Some(Fair));
        assert_eq!(reliability("Insufficient"), Some(Poor));
        assert_eq!(reliability("Pending"), None);
        assert_eq!(reliability("NoAssertion"), None);
    }
}
