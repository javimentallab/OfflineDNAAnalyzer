//! MedlinePlus Genetics (U.S. National Library of Medicine): the plain-language summaries of
//! about 1,300 conditions and 1,500 genes, in English, from `ghr-summaries.xml`.
//!
//! Kept as published: the paragraphs of each text (inline marks such as italics dropped),
//! the inheritance as MedlinePlus writes it, the related genes, the OMIM numbers and the
//! review date. The file is generated again every day; its version is the date of its newest
//! summary (`content_version` in `meta`), not the date of the file.

use crate::import::ImportError;
use quick_xml::events::Event;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Default)]
struct Summary {
    name: String,
    symbol: String,
    url: String,
    paragraphs: Vec<String>,
    inheritance: Vec<String>,
    genes: Vec<String>,
    omim: Vec<String>,
    related: Vec<(String, String)>,
    reviewed: String,
    published: String,
}

/// Runs of white space (line breaks of the file included) become one space.
fn squeeze(s: &str, out: &mut String) {
    let mut space = out.ends_with(' ');
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !space && !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(ch);
            space = false;
        }
    }
}

pub fn import(conn: &mut Connection, path: &Path, cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE condition(id INTEGER PRIMARY KEY, name TEXT NOT NULL, url TEXT NOT NULL, description TEXT NOT NULL,
            inheritance TEXT NOT NULL, reviewed TEXT, published TEXT);
         CREATE TABLE condition_gene(condition INTEGER NOT NULL, gene TEXT NOT NULL);
         CREATE TABLE condition_ref(ref TEXT NOT NULL, condition INTEGER NOT NULL);
         CREATE TABLE gene(symbol TEXT PRIMARY KEY, name TEXT NOT NULL, url TEXT NOT NULL, function TEXT NOT NULL,
            reviewed TEXT, published TEXT);
         CREATE TABLE gene_condition(gene TEXT NOT NULL, name TEXT NOT NULL, url TEXT NOT NULL);",
    )?;
    let mut rd = quick_xml::Reader::from_reader(BufReader::with_capacity(1 << 20, File::open(path)?));
    let tx = conn.transaction()?;
    let mut n = 0u64;
    let mut seen_root = false;
    let mut newest = String::new();
    {
        let mut ins_c = tx.prepare("INSERT INTO condition(name, url, description, inheritance, reviewed, published) VALUES(?1,?2,?3,?4,?5,?6)")?;
        let mut ins_cg = tx.prepare("INSERT INTO condition_gene VALUES(?1, ?2)")?;
        let mut ins_cr = tx.prepare("INSERT INTO condition_ref VALUES(?1, ?2)")?;
        let mut ins_g = tx.prepare("INSERT OR IGNORE INTO gene VALUES(?1,?2,?3,?4,?5,?6)")?;
        let mut ins_gc = tx.prepare("INSERT INTO gene_condition VALUES(?1, ?2, ?3)")?;
        let mut buf = Vec::new();
        let mut path: Vec<String> = Vec::new();
        let mut text = String::new();
        let mut para = String::new();
        let mut in_p = false;
        let mut s = Summary::default();
        let (mut role, mut db, mut key, mut rel_name) = (String::new(), String::new(), String::new(), String::new());
        loop {
            match rd.read_event_into(&mut buf) {
                Err(_) => return Err(ImportError::Format("MedlinePlus Genetics")),
                Ok(Event::Eof) => break,
                Ok(Event::Start(e)) => {
                    let qname = e.name();
                    let full: &str = qname.as_ref();
                    // `html:p` and `p` alike: only the XHTML of the texts has a prefix.
                    let tag = full.rsplit(':').next().unwrap_or(full).to_string();
                    match tag.as_str() {
                        "summaries" => seen_root = true,
                        "health-condition-summary" | "gene-summary" => s = Summary::default(),
                        "p" => {
                            in_p = true;
                            para.clear();
                        }
                        _ => {}
                    }
                    path.push(tag);
                    text.clear();
                }
                Ok(Event::Empty(e)) => {
                    let qname = e.name();
                    let full: &str = qname.as_ref();
                    if in_p && full.ends_with("br") {
                        para.truncate(para.trim_end().len());
                        para.push('\n');
                    }
                }
                Ok(Event::Text(t)) => {
                    let chunk = t.into_inner();
                    text.push_str(&chunk);
                    if in_p {
                        squeeze(&chunk, &mut para);
                    }
                }
                Ok(Event::GeneralRef(r)) => {
                    let c = if let Ok(Some(c)) = r.resolve_char_ref() {
                        c.to_string()
                    } else {
                        let name: &str = r.as_ref();
                        match name {
                            "amp" => "&",
                            "lt" => "<",
                            "gt" => ">",
                            "quot" => "\"",
                            "apos" => "'",
                            _ => "",
                        }
                        .to_string()
                    };
                    text.push_str(&c);
                    if in_p {
                        para.push_str(&c);
                    }
                }
                Ok(Event::End(_)) => {
                    let tag = path.pop().unwrap_or_default();
                    let parent = path.last().map(String::as_str);
                    let v = text.trim().to_string();
                    match (tag.as_str(), parent) {
                        ("name", Some("health-condition-summary" | "gene-summary")) => s.name = v,
                        ("gene-symbol", Some("gene-summary")) => s.symbol = v,
                        ("ghr-page", Some("health-condition-summary" | "gene-summary")) => s.url = v,
                        ("text-role", _) => role = v,
                        ("p", _) => {
                            in_p = false;
                            let p = para.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
                            if !p.is_empty() && (role == "description" || role == "function") {
                                s.paragraphs.push(p);
                            }
                        }
                        ("memo", Some("inheritance-pattern")) if !v.is_empty() => s.inheritance.push(v),
                        ("gene-symbol", Some("related-gene")) if !v.is_empty() => s.genes.push(v),
                        ("db", Some("db-key")) => db = v,
                        ("key", Some("db-key")) => key = v,
                        ("db-key", _) => {
                            if db == "OMIM" && !key.is_empty() {
                                s.omim.push(format!("OMIM:{key}"));
                            }
                            db.clear();
                            key.clear();
                        }
                        ("name", Some("related-health-condition")) => rel_name = v,
                        ("ghr-page", Some("related-health-condition")) => s.related.push((std::mem::take(&mut rel_name), v)),
                        ("reviewed", Some("health-condition-summary" | "gene-summary")) => s.reviewed = v,
                        ("published", Some(_)) => {
                            if v > newest && v.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
                                newest = v.clone();
                            }
                            s.published = v;
                        }
                        ("health-condition-summary", _) if !s.name.is_empty() => {
                            ins_c.execute(params![
                                s.name,
                                s.url,
                                s.paragraphs.join("\n\n"),
                                s.inheritance.join("|"),
                                s.reviewed,
                                s.published
                            ])?;
                            let id = tx.last_insert_rowid();
                            s.genes.dedup();
                            for g in &s.genes {
                                ins_cg.execute(params![id, g])?;
                            }
                            for r in &s.omim {
                                ins_cr.execute(params![r, id])?;
                            }
                            n += 1;
                        }
                        ("gene-summary", _) if !s.symbol.is_empty() => {
                            ins_g.execute(params![s.symbol, s.name, s.url, s.paragraphs.join("\n\n"), s.reviewed, s.published])?;
                            for (name, url) in &s.related {
                                ins_gc.execute(params![s.symbol, name, url])?;
                            }
                            n += 1;
                        }
                        _ => {}
                    }
                    if n.is_multiple_of(500) && cancelled() {
                        return Err(ImportError::Cancelled);
                    }
                    text.clear();
                }
                _ => {}
            }
            buf.clear();
        }
        if !seen_root || n == 0 {
            return Err(ImportError::Format("MedlinePlus Genetics"));
        }
        tx.execute("INSERT INTO meta VALUES('content_version', ?1)", params![newest])?;
    }
    tx.commit()?;
    conn.execute_batch(
        "CREATE INDEX condition_gene_gene ON condition_gene(gene); CREATE INDEX condition_ref_ref ON condition_ref(ref);
         CREATE INDEX gene_condition_gene ON gene_condition(gene);",
    )?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use crate::store::Store;

    const XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<summaries xmlns="https://medlineplus.gov/download/ghr-summaries-20990101.xsd" xmlns:html="http://www.w3.org/1999/xhtml">
<health-condition-summary id="1">
<name>Cystic fibrosis</name>
<ghr-page>https://medlineplus.gov/genetics/condition/cystic-fibrosis</ghr-page>
<text-list><text><text-role>description</text-role><html><html:p>Cystic fibrosis is an inherited disease
  that affects the <html:i>lungs</html:i> &amp; other organs.</html:p><html:p>Second paragraph.</html:p></html></text></text-list>
<inheritance-pattern-list><inheritance-pattern><code>ar</code><memo>Autosomal recessive</memo></inheritance-pattern></inheritance-pattern-list>
<related-gene-list><related-gene><gene-symbol>CFTR</gene-symbol><ghr-page>https://medlineplus.gov/genetics/gene/cftr</ghr-page></related-gene></related-gene-list>
<db-key-list><db-key><db>MeSH</db><key>D003550</key></db-key><db-key><db>OMIM</db><key>219700</key></db-key></db-key-list>
<reviewed>2017-08</reviewed>
<published>2020-08-18</published>
</health-condition-summary>
<gene-summary id="2">
<gene-symbol>CFTR</gene-symbol>
<name>CF transmembrane conductance regulator</name>
<ghr-page>https://medlineplus.gov/genetics/gene/cftr</ghr-page>
<text-list><text><text-role>function</text-role><html><html:p>The <html:i>CFTR</html:i> gene provides instructions.<html:br/>A new line.</html:p></html></text></text-list>
<related-health-condition-list><related-health-condition><name>Cystic fibrosis</name><ghr-page>https://medlineplus.gov/genetics/condition/cystic-fibrosis</ghr-page></related-health-condition></related-health-condition-list>
<db-key-list><db-key><db>NCBI Gene</db><key>1080</key></db-key></db-key-list>
<reviewed>2023-02</reviewed>
<published>2026-11-16</published>
</gene-summary>
<chromosome-summary id="3"><name>7</name><reviewed>2020-01</reviewed><published>2021-01-01</published></chromosome-summary>
</summaries>"#;

    #[test]
    fn imports_conditions_and_genes() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let p = dir.path().join("ghr.xml");
        std::fs::write(&p, XML).unwrap();
        let src = crate::catalog::source("medlineplus_genetics").unwrap();
        // The version asked for is replaced by the date of the newest summary.
        let info = crate::import::import(&store, src, &[p], "2026-11-18", &mut |_| {}, &|| false).unwrap();
        assert_eq!((info.rows, info.version.as_str()), (2, "2026-11-16"));
        let c = store.open("medlineplus_genetics").unwrap().unwrap();
        let (desc, inh, reviewed): (String, String, String) = c
            .query_row("SELECT description, inheritance, reviewed FROM condition c JOIN condition_ref r ON r.condition = c.id WHERE r.ref = 'OMIM:219700'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!(desc, "Cystic fibrosis is an inherited disease that affects the lungs & other organs.\n\nSecond paragraph.");
        assert_eq!((inh.as_str(), reviewed.as_str()), ("Autosomal recessive", "2017-08"));
        let gene: String = c.query_row("SELECT gene FROM condition_gene", [], |r| r.get(0)).unwrap();
        assert_eq!(gene, "CFTR");
        let (name, function): (String, String) = c.query_row("SELECT name, function FROM gene WHERE symbol='CFTR'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(name, "CF transmembrane conductance regulator");
        assert_eq!(function, "The CFTR gene provides instructions.\nA new line.");
        let rel: i64 = c.query_row("SELECT count(*) FROM gene_condition WHERE gene='CFTR'", [], |r| r.get(0)).unwrap();
        assert_eq!(rel, 1);
        // Not the file.
        let bad = dir.path().join("bad.xml");
        std::fs::write(&bad, "<html><body>busy</body></html>").unwrap();
        assert!(crate::import::import(&store, src, &[bad], "x", &mut |_| {}, &|| false).is_err());
    }
}
