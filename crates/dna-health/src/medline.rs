//! MedlinePlus Genetics in Health: for each gene of the results, its plain-language summary
//! and the conditions MedlinePlus links to it, with their description and inheritance, in
//! English as MedlinePlus publishes them; in another language, with their first two sentences
//! translated automatically when the program has them (`medline_lead`).

use crate::classic::Reliability;
use crate::disease_refs::{best_known, level_for, source_level_for, ResultDisease};
use crate::medline_lead::{Lead, Leads};
use crate::names::ConditionName;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct MedlineText {
    pub name: String,
    pub url: String,
    /// Paragraphs separated by an empty line.
    pub text: String,
    /// Month of the last review (`2023-02`).
    pub reviewed: Option<String>,
    /// `text` with its first two sentences in the language of the analysis (`None`: in English,
    /// or no translation of them). Missing in results saved before 2-dic; the interface puts
    /// it in the language chosen (lib/relocalize.ts).
    pub lead: Option<Lead>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MedlineCondition {
    pub summary: MedlineText,
    /// As MedlinePlus writes it (`Autosomal recessive`).
    pub inheritance: Vec<String>,
    /// See `disease_refs::level_for`: `None` when no ClinVar result names it.
    pub reliability: Option<Reliability>,
    /// ClinVar's level, only when the reading of your file lowered it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    /// The disease of your results it describes (same OMIM code or same name), if any.
    pub matches: Option<ConditionName>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MedlineGene {
    pub symbol: String,
    pub summary: Option<MedlineText>,
    pub conditions: Vec<MedlineCondition>,
    /// The best of its conditions; `None` when none has a level.
    pub reliability: Option<Reliability>,
}

fn opt(s: Option<String>) -> Option<String> {
    s.filter(|x| !x.is_empty())
}

/// `genes`: every gene of the results, in order; `lang`: that of the analysis.
pub fn annotate(conn: &Connection, lang: &str, genes: &[String], diseases: &[ResultDisease]) -> rusqlite::Result<Vec<MedlineGene>> {
    let mut out = Vec::new();
    let leads = Leads::load(lang);
    let mut st_gene = conn.prepare("SELECT name, url, function, reviewed FROM gene WHERE symbol=?1")?;
    let mut st_linked = conn.prepare("SELECT condition FROM condition_gene WHERE gene=?1")?;
    let mut st_by_ref = conn.prepare("SELECT condition FROM condition_ref WHERE ref=?1")?;
    let mut st_by_name = conn.prepare("SELECT id FROM condition WHERE lower(name)=lower(?1)")?;
    let mut st_cond = conn.prepare("SELECT name, url, description, inheritance, reviewed FROM condition WHERE id=?1")?;
    let mut st_refs = conn.prepare("SELECT ref FROM condition_ref WHERE condition=?1")?;
    for g in genes {
        let summary = st_gene
            .query_row(params![g], |r| {
                let (url, text): (String, String) = (r.get(1)?, r.get(2)?);
                Ok(MedlineText { name: r.get(0)?, lead: leads.get(&url, &text), url, text, reviewed: opt(r.get(3)?) })
            })
            .optional()?;
        // The conditions MedlinePlus links to the gene, and those of your results with this
        // gene that MedlinePlus describes (by OMIM code or by name).
        let mine: Vec<&ResultDisease> = diseases.iter().filter(|d| d.genes.contains(g)).collect();
        let mut ids: Vec<i64> = st_linked.query_map(params![g], |r| r.get(0))?.collect::<Result<_, _>>()?;
        for d in &mine {
            for c in d.codes.iter().filter(|c| c.starts_with("OMIM:")) {
                ids.extend(st_by_ref.query_map(params![c], |r| r.get::<_, i64>(0))?.flatten());
            }
            ids.extend(st_by_name.query_map(params![d.name.en], |r| r.get::<_, i64>(0))?.flatten());
        }
        let mut seen = std::collections::HashSet::new();
        ids.retain(|i| seen.insert(*i));
        let mut conditions = Vec::new();
        for id in ids {
            let (name, url, text, inheritance, reviewed): (String, String, String, String, Option<String>) =
                st_cond.query_row(params![id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?;
            let refs: Vec<String> = st_refs.query_map(params![id], |r| r.get(0))?.collect::<Result<_, _>>()?;
            let matched = mine
                .iter()
                .find(|d| d.codes.iter().any(|c| refs.contains(c)) || d.name.en.eq_ignore_ascii_case(&name))
                .copied();
            conditions.push(MedlineCondition {
                summary: MedlineText { name, lead: leads.get(&url, &text), url, text, reviewed: opt(reviewed) },
                inheritance: inheritance.split('|').filter(|x| !x.is_empty()).map(str::to_string).collect(),
                reliability: level_for(matched),
                source_level: source_level_for(matched),
                matches: matched.map(|d| d.name.clone()),
            });
        }
        if summary.is_none() && conditions.is_empty() {
            continue;
        }
        // Your diseases first, then the others by name.
        conditions.sort_by_key(|a| (a.matches.is_none(), a.summary.name.to_lowercase()));
        let reliability = conditions.iter().map(|c| c.reliability).fold(None, best_known);
        out.push(MedlineGene { symbol: g.clone(), summary, conditions, reliability });
    }
    Ok(out)
}
