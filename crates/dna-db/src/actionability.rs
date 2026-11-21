//! ClinGen Actionability: for a gene and a disease, whether something can be done
//! medically (prevention, surveillance, treatment) when a variant that causes the disease
//! is found. Two downloads, the adult and the paediatric reports, each a tab-separated
//! summary of the consensus assertions. The columns are found by their names.

use crate::gencc::tsv_each;
use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::path::PathBuf;

/// The consensus assertion, in one word: Definitive, Strong, Moderate, Limited,
/// Insufficient (the two "N/A - Insufficient evidence"), Pending (not concluded yet) and
/// NoAssertion (the scoring group could not meet).
pub fn assertion(text: &str) -> String {
    let t = text.trim();
    let l = t.to_ascii_lowercase();
    let word = if l.starts_with("definitive") {
        "Definitive"
    } else if l.starts_with("strong") {
        "Strong"
    } else if l.starts_with("moderate") {
        "Moderate"
    } else if l.starts_with("limited") {
        "Limited"
    } else if l.contains("insufficient") {
        "Insufficient"
    } else if l.contains("pending") {
        "Pending"
    } else if l.starts_with("no assertion") {
        "NoAssertion"
    } else {
        return t.to_string();
    };
    word.to_string()
}

/// The adult and paediatric summaries into the table `curation`. Retracted curations and
/// those about a single variant (not a gene) are left out.
pub fn import(conn: &mut Connection, parts: &[PathBuf]) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE curation(gene TEXT NOT NULL, context TEXT NOT NULL, doc TEXT NOT NULL, disease TEXT,
            omim TEXT, mondo TEXT, assertion TEXT NOT NULL, updated TEXT);",
    )?;
    let tx = conn.transaction()?;
    let mut n = 0u64;
    {
        let mut ins = tx.prepare("INSERT INTO curation VALUES(?1,?2,?3,?4,?5,?6,?7,?8)")?;
        for (i, p) in parts.iter().enumerate() {
            let bytes = std::fs::read(p)?;
            let text = String::from_utf8_lossy(&bytes);
            // The service sometimes answers with an error page instead of the table.
            let mut cols: Option<Vec<String>> = None;
            let mut rows: Vec<Vec<String>> = Vec::new();
            tsv_each(text.trim_start_matches('\u{feff}'), |r| {
                if cols.is_none() {
                    cols = Some(r.iter().map(|h| h.trim().trim_start_matches('#').trim().to_string()).collect());
                } else if r.len() > 1 {
                    rows.push(r);
                }
            });
            let cols = cols.unwrap_or_default();
            let at = |name: &str| cols.iter().position(|h| h == name);
            let (Some(doc), Some(gene), Some(asrt)) = (at("docId"), at("geneOrVariant"), at("consensusAssertion")) else {
                return Err(ImportError::Format("ClinGen Actionability"));
            };
            let (disease, omim, mondo, updated) = (at("disease"), at("omim"), at("mondo"), at("lastUpdated"));
            let (status, kind, context) = (at("status-overall"), at("curationType"), at("context"));
            for r in &rows {
                let get = |c: Option<usize>| c.and_then(|c| r.get(c)).map(|s| s.trim()).unwrap_or("");
                if get(status).eq_ignore_ascii_case("retracted") || (kind.is_some() && get(kind) != "Gene-Condition") {
                    continue;
                }
                let g = get(Some(gene));
                if g.is_empty() || g.contains([',', ' ']) {
                    continue;
                }
                let ctx = match get(context) {
                    "" if i == 0 => "Adult",
                    "" => "Pediatric",
                    c => c,
                };
                let up = get(updated);
                let mondo = get(mondo).trim_start_matches("MONDO:");
                ins.execute(params![
                    g,
                    ctx,
                    get(Some(doc)),
                    get(disease),
                    get(omim).trim_start_matches("OMIM:"),
                    mondo,
                    assertion(get(Some(asrt))),
                    (!up.is_empty()).then(|| crate::download::http_date_to_iso(up)),
                ])?;
                n += 1;
            }
        }
    }
    if n == 0 {
        return Err(ImportError::Format("ClinGen Actionability"));
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX curation_gene ON curation(gene);")?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assertion_words() {
        assert_eq!(assertion("Strong Actionability"), "Strong");
        assert_eq!(assertion("N/A - Insufficient evidence: early rule-out"), "Insufficient");
        assert_eq!(assertion("Assertion Pending"), "Pending");
        assert_eq!(assertion("No Assertion: scoring group absence"), "NoAssertion");
    }

    #[test]
    fn imports_both_summaries() {
        let dir = tempfile::tempdir().unwrap();
        let head = "# docId\tiri\tcurationType\tlatestSearchDate\tlastUpdated\tlastAuthor\tcontext\tcontextIri\trelease\tgeneOrVariant\tgeneOmim\tdisease\tomim\tmondo\tconsensusAssertion\tstatus-assertion\tstatus-overall\tstatus-stg1\n";
        let adult = format!(
            "{head}AC100\t/AC100\tGene-Condition\tx\tWed, 04 Aug 2021 21:09:20 -0000\tx\tAdult\tx\t1\tFBN1\t134797\tMarfan Syndrome\t154700\t0007947\tDefinitive Actionability\tComplete\tReleased\tComplete\n\
AC022\t/AC022\tGene-Condition\tx\tThu, 04 Apr 2019 16:27:31 -0000\tx\tAdult\tx\t2\tSDHD\t602690\tParagangliomas\t168000\t\tAssertion Pending\tIncomplete\tRetracted\tComplete\n\
AC1065\t/AC1065\tVariant-Condition\tx\tThu, 04 Apr 2019 16:27:31 -0000\tx\tAdult\tx\t2\tGRCh38 (chrX:1-2)x2,GRCh38 (chrY:1-5)x1\t\tKlinefelter\t\t\tStrong Actionability\tComplete\tReleased\tComplete\n"
        );
        let ped = format!("{head}AC003\t/AC003\tGene-Condition\tx\tWed, 09 Feb 2022 12:21:04 -0000\tx\tPediatric\tx\t1\tWT1\t607102\tWilms tumor\t194070\t0008679\tModerate Actionability\tComplete\tReleased\tComplete\n");
        let (a, p) = (dir.path().join("a.tsv"), dir.path().join("p.tsv"));
        std::fs::write(&a, adult).unwrap();
        std::fs::write(&p, ped).unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        assert_eq!(import(&mut c, &[a.clone(), p.clone()]).unwrap(), 2);
        let (ctx, asrt, up, mondo): (String, String, String, String) = c
            .query_row("SELECT context, assertion, updated, mondo FROM curation WHERE gene='FBN1'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap();
        assert_eq!((ctx.as_str(), asrt.as_str(), up.as_str(), mondo.as_str()), ("Adult", "Definitive", "2021-08-04", "0007947"));
        // An error page instead of the table.
        std::fs::write(&p, "<html><body>500 Internal Server Error</body></html>").unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        assert!(matches!(import(&mut c, &[a, p]), Err(ImportError::Format(_))));
    }
}
