//! ClinPGx (formerly PharmGKB) clinical annotations: variant-medicine associations with
//! their level of evidence, and the text for each genotype or allele.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::io::Read;
use std::path::Path;

fn read_member(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Result<String, ImportError> {
    let mut f = zip.by_name(name).map_err(|_| ImportError::Format("ClinPGx clinical annotations"))?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

/// Rows of a tab-separated file as maps from the header names.
fn rows(text: &str) -> Vec<std::collections::HashMap<&str, &str>> {
    let mut lines = text.lines();
    let Some(head) = lines.next() else { return vec![] };
    let cols: Vec<&str> = head.split('\t').collect();
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| cols.iter().copied().zip(l.split('\t').map(unquote)).collect())
        .collect()
}

/// A field written between quotes, with its inner quotes doubled.
fn unquote(f: &str) -> &str {
    f.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(f)
}

pub fn import_clinical(conn: &mut Connection, zip_path: &Path) -> Result<u64, ImportError> {
    let f = std::fs::File::open(zip_path)?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| ImportError::Format("ClinPGx clinical annotations"))?;
    let ann = read_member(&mut zip, "clinical_annotations.tsv")?;
    let alleles = read_member(&mut zip, "clinical_ann_alleles.tsv")?;
    conn.execute_batch(
        "CREATE TABLE ann(id TEXT PRIMARY KEY, variant TEXT NOT NULL, gene TEXT, level TEXT, score REAL, category TEXT,
                          drugs TEXT, phenotypes TEXT, url TEXT, population TEXT);
         CREATE TABLE allele(id TEXT NOT NULL, genotype TEXT NOT NULL, text TEXT NOT NULL, function TEXT);
         CREATE INDEX allele_id ON allele(id);",
    )?;
    let tx = conn.transaction()?;
    let mut n = 0u64;
    {
        let mut ins = tx.prepare("INSERT OR REPLACE INTO ann VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)")?;
        for r in rows(&ann) {
            let g = |k: &str| r.get(k).copied().unwrap_or("").trim();
            if g("Clinical Annotation ID").is_empty() {
                continue;
            }
            ins.execute(params![
                g("Clinical Annotation ID"),
                g("Variant/Haplotypes"),
                g("Gene"),
                g("Level of Evidence"),
                g("Score").parse::<f64>().ok(),
                g("Phenotype Category"),
                g("Drug(s)"),
                g("Phenotype(s)"),
                g("URL").replace("www.pharmgkb.org", "www.clinpgx.org"),
                g("Specialty Population"),
            ])?;
            n += 1;
        }
        let mut ins = tx.prepare("INSERT INTO allele VALUES(?1,?2,?3,?4)")?;
        for r in rows(&alleles) {
            let g = |k: &str| r.get(k).copied().unwrap_or("").trim();
            ins.execute(params![g("Clinical Annotation ID"), g("Genotype/Allele"), g("Annotation Text").replace("\"\"", "\""), g("Allele Function")])?;
        }
    }
    tx.commit()?;
    if n == 0 {
        return Err(ImportError::Format("ClinPGx clinical annotations"));
    }
    Ok(n)
}

/// Text of an HTML fragment: tags removed, entities decoded, spaces collapsed.
pub(crate) fn html_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Pieces between `open` and `close`, in order.
pub(crate) fn between<'a>(s: &'a str, open: &str, close: &str) -> Vec<&'a str> {
    let mut v = vec![];
    let mut rest = s;
    while let Some(i) = rest.find(open) {
        let after = &rest[i + open.len()..];
        let Some(j) = after.find(close) else { break };
        v.push(&after[..j]);
        rest = &after[j + close.len()..];
    }
    v
}

/// DPWG guidelines from the ClinPGx guideline annotations: one row per genotype or
/// phenotype and medicine, as the tables of each guideline give them.
pub fn import_dpwg(conn: &mut Connection, zip_path: &Path) -> Result<u64, ImportError> {
    let f = std::fs::File::open(zip_path)?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| ImportError::Format("ClinPGx guideline annotations"))?;
    conn.execute_batch(
        "CREATE TABLE guideline(id TEXT PRIMARY KEY, name TEXT, url TEXT, genes TEXT, drugs TEXT, action INTEGER);
         CREATE TABLE row(guideline TEXT NOT NULL, label TEXT NOT NULL, drug TEXT, description TEXT, recommendation TEXT,
                          alt_header TEXT, alt_recommendation TEXT, evidence TEXT, relevance TEXT);",
    )?;
    let tx = conn.transaction()?;
    let mut n = 0u64;
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).map_err(|_| ImportError::Format("ClinPGx guideline annotations"))?;
        if !file.name().is_ok_and(|n| n.ends_with(".json")) {
            continue;
        }
        let mut s = String::new();
        file.read_to_string(&mut s)?;
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) else { continue };
        let g = &v["guideline"];
        if g["source"].as_str() != Some("DPWG") {
            continue;
        }
        let id = g["id"].as_str().map(str::to_string).or_else(|| g["id"].as_i64().map(|x| x.to_string())).unwrap_or_default();
        let names = |k: &str, f: &str| {
            g[k].as_array().map(|a| a.iter().filter_map(|x| x[f].as_str()).collect::<Vec<_>>().join(";")).unwrap_or_default()
        };
        tx.execute(
            "INSERT OR REPLACE INTO guideline VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                id,
                g["name"].as_str().unwrap_or(""),
                format!("https://www.clinpgx.org/guidelineAnnotation/{id}"),
                names("relatedGenes", "symbol"),
                names("relatedChemicals", "name"),
                g["recommendation"].as_bool().unwrap_or(false) as i64,
            ],
        )?;
        // Tables come in several layouts: columns are found by their header. The current
        // ones name the medicine; the older ones (before 2018) do not, and are used only
        // when a guideline has nothing newer.
        let html = g["textMarkdown"]["html"].as_str().unwrap_or("");
        let tables: Vec<(Vec<String>, Vec<Vec<String>>)> = between(html, "<table", "</table>")
            .into_iter()
            .map(|t| {
                let head: Vec<String> = between(t, "<th>", "</th>").into_iter().map(|h| html_text(h).to_lowercase()).collect();
                let rows = between(t, "<tbody>", "</tbody>")
                    .into_iter()
                    .flat_map(|b| between(b, "<tr>", "</tr>"))
                    .map(|tr| between(tr, "<td>", "</td>").into_iter().map(html_text).collect())
                    .collect();
                (head, rows)
            })
            .filter(|(h, _)| h.iter().any(|x| x.contains("recommendation")))
            .collect();
        let has_drug = |h: &Vec<String>| h.iter().any(|x| x == "drug");
        let newest = tables.iter().any(|(h, _)| has_drug(h));
        let all_drugs = names("relatedChemicals", "name");
        for (head, rows) in tables.iter().filter(|(h, _)| !newest || has_drug(h)) {
            let col = |f: &dyn Fn(&str) -> bool| head.iter().position(|x| f(x));
            let drug_c = col(&|x| x == "drug");
            let desc_c = col(&|x| x.contains("description") || x.contains("implications"));
            let recs: Vec<usize> = head.iter().enumerate().filter(|(_, x)| x.contains("recommendation")).map(|(i, _)| i).collect();
            let ev_c = col(&|x| x.contains("level of evidence"));
            let rel_c = col(&|x| x.contains("clinical relevance"));
            for tds in rows {
                let get = |c: Option<usize>| c.and_then(|i| tds.get(i)).cloned().unwrap_or_default();
                let label = tds.first().cloned().unwrap_or_default();
                if label.is_empty() || recs.is_empty() {
                    continue;
                }
                let (alt_h, alt_r) = match recs.get(1) {
                    Some(&i) => (head[i].clone(), get(Some(i))),
                    None => (String::new(), String::new()),
                };
                tx.execute(
                    "INSERT INTO row VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                    params![
                        id,
                        label,
                        if drug_c.is_some() { get(drug_c) } else { all_drugs.clone() },
                        get(desc_c),
                        get(Some(recs[0])),
                        alt_h,
                        alt_r,
                        get(ev_c),
                        get(rel_c),
                    ],
                )?;
            }
        }
        n += 1;
    }
    tx.commit()?;
    if n == 0 {
        return Err(ImportError::Format("ClinPGx guideline annotations"));
    }
    Ok(n)
}
