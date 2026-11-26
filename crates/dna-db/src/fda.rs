//! FDA Table of Pharmacogenetic Associations. The FDA publishes it only as a web page
//! with three tables, one per section (1: the data support therapeutic management
//! recommendations; 2: potential impact on safety or response; 3: potential impact on
//! pharmacokinetic properties only), each with the columns Drug, Gene, Affected Subgroups
//! and Description of Gene-Drug Interaction. Tables and columns are found by their
//! header, and the section by the heading before each table.

use crate::clinpgx::html_text;
use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::path::Path;

const WHAT: &str = "the FDA Table of Pharmacogenetic Associations (three tables with the columns Drug, Gene, Affected Subgroups and Description)";

/// Fewer rows than this means the page was not read right (147 in September 2026).
const MIN_ROWS: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub section: u8,
    pub drug: String,
    pub gene: String,
    pub subgroup: String,
    pub description: String,
}

/// Where each `<tag ...>…</tag>` is in `lower` (the page in ASCII lower case, so that the
/// byte positions are those of the page): the start of the opening tag and the span of
/// its content.
fn elements(lower: &str, tag: &str, from: usize, to: usize) -> Vec<(usize, usize, usize)> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = vec![];
    let mut at = from;
    while let Some(i) = lower[at..to].find(&open).map(|i| i + at) {
        let after = i + open.len();
        // `<th` is not `<thead`, `<tr` is not `<track`.
        if !lower[after..].starts_with(|c: char| c == '>' || c.is_ascii_whitespace()) {
            at = after;
            continue;
        }
        let Some(gt) = lower[after..to].find('>').map(|j| after + j + 1) else { break };
        let Some(end) = lower[gt..to].find(&close).map(|j| gt + j) else { break };
        out.push((i, gt, end));
        at = end + close.len();
    }
    out
}

/// Text of a cell: footnote marks (`<sup>3</sup>`) are not part of it.
fn cell_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut kept = String::with_capacity(html.len());
    let mut at = 0;
    for (i, _, end) in elements(&lower, "sup", 0, lower.len()) {
        kept.push_str(&html[at..i]);
        at = end + "</sup>".len();
    }
    kept.push_str(&html[at..]);
    html_text(&kept)
}

/// The section a table belongs to, from the nearest heading before it ("Section 2: …").
fn section_before(html: &str, lower: &str, at: usize) -> Option<u8> {
    let h = ["<h2", "<h3"].iter().filter_map(|t| lower[..at].rfind(t)).max()?;
    let end = lower[h..at].find("</h").map(|e| h + e)?;
    let text = html_text(&html[h..end]).to_lowercase();
    let n = text.strip_prefix("section")?.trim_start().chars().next()?.to_digit(10)?;
    u8::try_from(n).ok().filter(|n| (1..=3).contains(n))
}

/// The rows of the three sections. An error if a section or a column is missing, or if
/// there are fewer than `min_rows` rows: never an empty or partial table.
pub fn parse(html: &str, min_rows: usize) -> Result<Vec<Row>, ImportError> {
    let lower = html.to_ascii_lowercase();
    let mut rows = vec![];
    let mut tables = 0u8;
    for (start, content, end) in elements(&lower, "table", 0, lower.len()) {
        let head: Vec<String> = elements(&lower, "th", content, end).into_iter().map(|(_, a, b)| cell_text(&html[a..b]).to_lowercase()).collect();
        let col = |f: &dyn Fn(&str) -> bool| head.iter().position(|x| f(x));
        let (Some(drug), Some(gene), Some(sub), Some(desc)) = (
            col(&|x| x == "drug"),
            col(&|x| x == "gene"),
            col(&|x| x.contains("subgroup")),
            col(&|x| x.contains("description")),
        ) else {
            continue;
        };
        tables += 1;
        let section = section_before(html, &lower, start).unwrap_or(tables);
        for (_, a, b) in elements(&lower, "tr", content, end) {
            let cells: Vec<String> = elements(&lower, "td", a, b).into_iter().map(|(_, x, y)| cell_text(&html[x..y])).collect();
            let get = |i: usize| cells.get(i).cloned().unwrap_or_default();
            let row = Row { section, drug: get(drug), gene: get(gene), subgroup: get(sub), description: get(desc) };
            if row.drug.is_empty() || row.gene.is_empty() || row.subgroup.is_empty() {
                continue;
            }
            rows.push(row);
        }
    }
    let all_sections = (1..=3).all(|s| rows.iter().any(|r| r.section == s));
    if !all_sections || rows.len() < min_rows {
        return Err(ImportError::Format(WHAT));
    }
    Ok(rows)
}

pub fn import(conn: &mut Connection, path: &Path) -> Result<u64, ImportError> {
    let bytes = std::fs::read(path)?;
    let rows = parse(&String::from_utf8_lossy(&bytes), MIN_ROWS)?;
    conn.execute_batch(
        "CREATE TABLE assoc(section INTEGER NOT NULL, drug TEXT NOT NULL, gene TEXT NOT NULL, subgroup TEXT NOT NULL,
                            description TEXT NOT NULL);",
    )?;
    let tx = conn.transaction()?;
    {
        let mut ins = tx.prepare("INSERT INTO assoc VALUES(?1,?2,?3,?4,?5)")?;
        for r in &rows {
            ins.execute(params![r.section, r.drug, r.gene, r.subgroup, r.description])?;
        }
    }
    tx.commit()?;
    Ok(rows.len() as u64)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A page shaped like the FDA one: `n` rows per section, plus a table that is not one
    /// of them.
    pub(crate) fn page(n: usize) -> String {
        let mut s = String::from("<html><body><h2>On this page:</h2><table><tr><th>Other</th></tr><tr><td>x</td></tr></table>");
        for sec in 1..=3 {
            s.push_str(&format!("<h2><a class=\"ck-anchor\" id=\"section{sec}\"></a>Section {sec}: Pharmacogenetic Associations</h2>"));
            s.push_str("<div class=\"table-responsive\"><table class=\"table\" data-order=\"[ 0, &quot;asc&quot; ]\"><thead><tr><th scope=\"col\">Drug</th><th scope=\"col\">Gene</th><th scope=\"col\">Affected Subgroups+</th><th scope=\"col\">Description of Gene-Drug Interaction</th></tr></thead><tbody>");
            for i in 0..n {
                s.push_str(&format!(
                    "<tr><td><strong>Drug{sec}x{i}</strong></td><td>CYP2C19</td><td>Ultrarapid metabolizers<a href=\"#ft3\"><sup>3</sup></a></td><td>Results in higher\n systemic concentrations. Use &gt; 5&nbsp;mg.</td></tr>"
                ));
            }
            s.push_str("</tbody></table></div><h2>&nbsp;</h2>");
        }
        s.push_str("<h2>Content current as of:</h2><p><time datetime=\"2026-09-10T02:52:00Z\">09/10/2026</time></p></body></html>");
        s
    }

    #[test]
    fn reads_the_three_sections() {
        let rows = parse(&page(2), 6).unwrap();
        assert_eq!(rows.len(), 6);
        assert_eq!(rows.iter().map(|r| r.section).collect::<Vec<_>>(), vec![1, 1, 2, 2, 3, 3]);
        let r = &rows[2];
        assert_eq!((r.drug.as_str(), r.gene.as_str(), r.subgroup.as_str()), ("Drug2x0", "CYP2C19", "Ultrarapid metabolizers"));
        assert_eq!(r.description, "Results in higher systemic concentrations. Use > 5 mg.");
    }

    #[test]
    fn a_changed_page_is_an_error() {
        // Too few rows.
        assert!(parse(&page(2), MIN_ROWS).is_err());
        // A section missing.
        let p = page(2);
        let cut = p.find("<h2><a class=\"ck-anchor\" id=\"section3\"").unwrap();
        assert!(parse(&format!("{}</body></html>", &p[..cut]), 4).is_err());
        // A column renamed.
        assert!(parse(&p.replace("Affected Subgroups+", "Who"), 6).is_err());
        // Not the page at all.
        assert!(parse("<html>Access denied</html>", 0).is_err());
    }

    /// The real page, when downloaded: `FDA_PAGE=path cargo test -p dna-db real_page -- --ignored`.
    #[test]
    #[ignore]
    fn real_page() {
        let p = std::env::var("FDA_PAGE").expect("FDA_PAGE");
        let rows = parse(&std::fs::read_to_string(p).unwrap(), MIN_ROWS).unwrap();
        let n = |s: u8| rows.iter().filter(|r| r.section == s).count();
        eprintln!("{} rows: {} / {} / {}", rows.len(), n(1), n(2), n(3));
        assert!(rows.iter().all(|r| !r.description.is_empty() && !r.description.contains('<')));
    }

    #[test]
    fn imports_into_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::Store::new(dir.path()).unwrap();
        let p = dir.path().join("fda.html");
        std::fs::write(&p, page(40)).unwrap();
        let src = crate::catalog::source("fda_pgx").unwrap();
        let info = crate::import::import(&store, src, std::slice::from_ref(&p), "2026-09-10", &mut |_| {}, &|| false).unwrap();
        assert_eq!(info.rows, 120);
        let c = store.open("fda_pgx").unwrap().unwrap();
        let n: i64 = c.query_row("SELECT COUNT(*) FROM assoc WHERE section=3", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 40);
        // A short page does not replace a good database with an empty one.
        std::fs::write(&p, page(3)).unwrap();
        assert!(crate::import::import(&store, src, &[p], "2026-09-11", &mut |_| {}, &|| false).is_err());
        assert_eq!(store.installed("fda_pgx").unwrap().version, "2026-09-10");
    }
}
