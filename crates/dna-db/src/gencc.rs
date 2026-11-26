//! GenCC (Gene Curation Coalition): how strong the evidence is that a gene causes a
//! disease, as submitted by many curation groups (ClinGen, Orphanet, the PanelApps of
//! Genomics England and Australia, G2P, laboratories...). One row per submission. The
//! columns are found by their names: GenCC has changed its format before.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::path::Path;

/// Call `f` with each row of a tab-separated text whose fields may be quoted (`"..."`, with
/// `""` for a quote) and then hold tabs and line breaks. As in most CSV readers, a quote
/// counts only at the start of a field.
pub fn tsv_each(text: &str, mut f: impl FnMut(Vec<String>)) {
    let mut row: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut at_start = true;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cur.push(ch);
            }
            continue;
        }
        match ch {
            '"' if at_start => {
                quoted = true;
                at_start = false;
            }
            '\t' => {
                row.push(std::mem::take(&mut cur));
                at_start = true;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                row.push(std::mem::take(&mut cur));
                f(std::mem::take(&mut row));
                at_start = true;
            }
            c => {
                cur.push(c);
                at_start = false;
            }
        }
    }
    if !cur.is_empty() || !row.is_empty() {
        row.push(cur);
        f(row);
    }
}

/// GenCC classification titles, as the program writes them: `Disputed Evidence` and
/// `Refuted Evidence` become `Disputed` and `Refuted`, the words ClinGen uses.
pub fn classification(title: &str) -> String {
    let t = title.trim();
    let base = t.strip_suffix(" Evidence").unwrap_or(t);
    let known = match base.to_ascii_lowercase().as_str() {
        "definitive" => "Definitive",
        "strong" => "Strong",
        "moderate" => "Moderate",
        "supportive" => "Supportive",
        "limited" => "Limited",
        "disputed" => "Disputed",
        "refuted" => "Refuted",
        "no known disease relationship" => "No Known Disease Relationship",
        "animal model only" => "Animal Model Only",
        _ => return base.to_string(),
    };
    known.to_string()
}

/// Mode of inheritance (an HPO term) as the abbreviations ClinGen uses: AD, AR, XL, SD,
/// MT, UD; and XLR, XLD, YL and DG for the ones ClinGen does not use.
pub fn moi(curie: &str, title: &str) -> &'static str {
    match curie.trim() {
        "HP:0000006" => "AD",
        "HP:0000007" => "AR",
        "HP:0001417" => "XL",
        "HP:0001419" => "XLR",
        "HP:0001423" => "XLD",
        "HP:0032113" => "SD",
        "HP:0001427" => "MT",
        "HP:0001450" => "YL",
        "HP:0010984" => "DG",
        "HP:0000005" => "UD",
        _ => {
            let t = title.to_ascii_lowercase();
            if t.contains("autosomal dominant") {
                "AD"
            } else if t.contains("autosomal recessive") {
                "AR"
            } else if t.contains("x-linked recessive") {
                "XLR"
            } else if t.contains("x-linked dominant") {
                "XLD"
            } else if t.contains("x-linked") {
                "XL"
            } else if t.contains("semidominant") {
                "SD"
            } else if t.contains("mitochondrial") {
                "MT"
            } else if t.contains("y-linked") {
                "YL"
            } else if t.contains("digenic") {
                "DG"
            } else {
                "UD"
            }
        }
    }
}

/// The GenCC submissions file into the table `submission`.
pub fn import(conn: &mut Connection, path: &Path, cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    conn.execute_batch(
        "CREATE TABLE submission(gene TEXT NOT NULL, disease TEXT, mondo TEXT, original TEXT,
            classification TEXT NOT NULL, moi TEXT, submitter TEXT, date TEXT, url TEXT, hgnc TEXT);",
    )?;
    let tx = conn.transaction()?;
    let mut n = 0u64;
    let mut header: Option<Vec<String>> = None;
    let mut cols: Option<Cols> = None;
    let mut err: Option<ImportError> = None;
    {
        let mut ins = tx.prepare("INSERT INTO submission VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)")?;
        tsv_each(text, |r| {
            if err.is_some() {
                return;
            }
            let Some(c) = &cols else {
                // The first line is the header; without the columns needed it is not GenCC
                // (an error page, for example).
                let h: Vec<String> = r.iter().map(|x| x.trim().to_string()).collect();
                cols = Cols::find(&h);
                if cols.is_none() {
                    err = Some(ImportError::Format("GenCC"));
                }
                header = Some(h);
                return;
            };
            let get = |i: Option<usize>| i.and_then(|i| r.get(i)).map(|s| s.trim()).unwrap_or("");
            let gene = get(Some(c.gene));
            let class = get(Some(c.classification));
            if gene.is_empty() || class.is_empty() {
                return;
            }
            let url = get(c.url);
            let date = get(c.date);
            let res = ins.execute(params![
                gene,
                get(Some(c.disease)),
                get(Some(c.mondo)),
                get(c.original),
                classification(class),
                moi(get(c.moi_curie), get(c.moi_title)),
                get(c.submitter),
                date.get(..10).unwrap_or(date),
                // Some submitters put other text where the report link goes.
                url.starts_with("http").then_some(url),
                Some(get(c.hgnc)).filter(|h| h.starts_with("HGNC:")),
            ]);
            match res {
                Ok(_) => {
                    n += 1;
                    if n.is_multiple_of(5000) && cancelled() {
                        err = Some(ImportError::Cancelled);
                    }
                }
                Err(e) => err = Some(e.into()),
            }
        });
    }
    if let Some(e) = err {
        return Err(e);
    }
    if header.is_none() || n == 0 {
        return Err(ImportError::Format("GenCC"));
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX submission_gene ON submission(gene);")?;
    Ok(n)
}

/// Where each column the program uses is.
struct Cols {
    gene: usize,
    disease: usize,
    mondo: usize,
    classification: usize,
    original: Option<usize>,
    moi_curie: Option<usize>,
    moi_title: Option<usize>,
    submitter: Option<usize>,
    date: Option<usize>,
    url: Option<usize>,
    /// `HGNC:1100`: the gene's page on GenCC's site.
    hgnc: Option<usize>,
}

impl Cols {
    fn find(h: &[String]) -> Option<Cols> {
        let at = |name: &str| h.iter().position(|x| x == name);
        Some(Cols {
            gene: at("gene_symbol")?,
            disease: at("disease_title")?,
            mondo: at("disease_curie")?,
            classification: at("classification_title")?,
            original: at("disease_original_curie"),
            moi_curie: at("moi_curie"),
            moi_title: at("moi_title"),
            submitter: at("submitter_title"),
            date: at("submitted_as_date"),
            url: at("submitted_as_public_report_url"),
            hgnc: at("gene_curie"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_fields_hold_tabs_and_line_breaks() {
        let mut rows = Vec::new();
        tsv_each("a\t\"b\tc\nd\"\te\r\nf\t5' end \"x\"\tg\n\"\"\"q\"\"\"\t\t\n", |r| rows.push(r));
        assert_eq!(
            rows,
            vec![
                vec!["a", "b\tc\nd", "e"],
                vec!["f", "5' end \"x\"", "g"],
                vec!["\"q\"", "", ""],
            ]
        );
    }

    #[test]
    fn names_and_inheritance() {
        assert_eq!(classification("Disputed Evidence"), "Disputed");
        assert_eq!(classification("Refuted Evidence"), "Refuted");
        assert_eq!(classification("Definitive"), "Definitive");
        assert_eq!(classification("Animal Model Only"), "Animal Model Only");
        assert_eq!(moi("HP:0000007", "Autosomal recessive"), "AR");
        assert_eq!(moi("HP:0001417", "X-linked"), "XL");
        assert_eq!(moi("", "X-linked recessive inheritance"), "XLR");
        assert_eq!(moi("HP:9999999", "Unknown"), "UD");
    }
}
