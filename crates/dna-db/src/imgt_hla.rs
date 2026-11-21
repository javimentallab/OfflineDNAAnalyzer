//! IPD-IMGT/HLA: the sequences of every named allele of the HLA genes, from the alignments
//! the database publishes on GitHub (`alignments/<gene>_nuc.txt`, one per gene).
//!
//! Each alignment gives the coding sequence of every allele against a reference allele:
//! `-` the same base as the reference, `.` a gap, `*` not sequenced, `|` the boundary
//! between two exons. The program keeps only the exons that HLA typing reads (exons 2 and 3
//! of class I genes, exon 2 of class II genes: the ones that make the peptide-binding
//! groove and tell the alleles apart) and only the alleles where they are fully known.
//! Alleles with the same sequence of those exons share one row of `seq`.
//!
//! Licence: Creative Commons Attribution-NoDerivs; the user downloads the files from the
//! original source and they are only read on this computer, never passed on.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::path::Path;

/// Genes read, in the order of the downloaded parts, with the exons typed.
pub const GENES: &[(&str, &[usize])] = &[("HLA-A", &[2, 3]), ("HLA-B", &[2, 3]), ("HLA-C", &[2, 3]), ("HLA-DRB1", &[2]), ("HLA-DQA1", &[2]), ("HLA-DQB1", &[2])];

/// One allele of an alignment: its name and each exon (1-based index - 1), `None` when the
/// exon is not fully sequenced.
#[derive(Clone, Debug, PartialEq)]
pub struct AlignedAllele {
    pub name: String,
    pub exons: Vec<Option<String>>,
}

/// The release in the header (`# version: IPD-IMGT/HLA 3.66.0`).
pub fn release(text: &str) -> Option<String> {
    text.lines().take(20).find_map(|l| l.strip_prefix("# version:")).map(|v| v.trim().trim_start_matches("IPD-IMGT/HLA").trim().to_string())
}

/// Reads one `<gene>_nuc.txt` alignment.
pub fn parse_alignment(text: &str) -> Vec<AlignedAllele> {
    let mut order: Vec<String> = vec![];
    let mut rows: HashMap<String, String> = HashMap::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with("cDNA") || t.starts_with("AA codon") || t.starts_with("gDNA") || t.starts_with("Please see") {
            continue;
        }
        let mut parts = t.splitn(2, char::is_whitespace);
        let name = parts.next().unwrap_or("");
        // The line of exon marks has only `|`.
        if !name.contains('*') {
            continue;
        }
        let seq: String = parts.next().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
        match rows.get_mut(name) {
            Some(r) => r.push_str(&seq),
            None => {
                order.push(name.to_string());
                rows.insert(name.to_string(), seq);
            }
        }
    }
    let Some(reference) = order.first().and_then(|n| rows.get(n)).map(|s| s.as_bytes().to_vec()) else { return vec![] };
    let mut out = Vec::with_capacity(order.len());
    for name in &order {
        let row = rows[name].as_bytes();
        let mut exons: Vec<Option<String>> = vec![Some(String::new())];
        for (col, &r) in reference.iter().enumerate() {
            if r == b'|' {
                exons.push(Some(String::new()));
                continue;
            }
            // Rows that end early are not sequenced beyond.
            let c = row.get(col).copied().unwrap_or(b'*');
            let cur = exons.last_mut().unwrap();
            let base = match c {
                b'-' => r,
                b'*' => {
                    *cur = None;
                    continue;
                }
                b'|' => continue,
                x => x,
            };
            if base == b'.' {
                continue;
            }
            if let Some(s) = cur {
                s.push(base.to_ascii_uppercase() as char);
            }
        }
        // An exon whose bases are all unknown is "not sequenced", not empty.
        for e in &mut exons {
            if e.as_deref() == Some("") {
                *e = None;
            }
        }
        out.push(AlignedAllele { name: name.clone(), exons });
    }
    out
}

/// The parts are the six alignments in the order of `GENES`.
pub fn import(conn: &mut Connection, parts: &[std::path::PathBuf], cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE seq(id INTEGER PRIMARY KEY, gene TEXT NOT NULL, exon2 TEXT NOT NULL, exon3 TEXT NOT NULL);
         CREATE TABLE allele(name TEXT PRIMARY KEY, gene TEXT NOT NULL, seq INTEGER NOT NULL);
         CREATE INDEX allele_seq ON allele(seq);",
    )?;
    if parts.len() != GENES.len() {
        return Err(ImportError::Format("the IPD-IMGT/HLA alignments (one per gene)"));
    }
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    let mut next_id = 0i64;
    let mut release_seen: Option<String> = None;
    for ((gene, exons), path) in GENES.iter().zip(parts) {
        if cancelled() {
            return Err(ImportError::Cancelled);
        }
        let text = read_text(path)?;
        if release_seen.is_none() {
            release_seen = release(&text);
        }
        let alleles = parse_alignment(&text);
        let prefix = format!("{}*", gene.trim_start_matches("HLA-"));
        if alleles.len() < 50 || !alleles[0].name.starts_with(&prefix) {
            return Err(ImportError::Format("the IPD-IMGT/HLA alignments (one per gene)"));
        }
        let mut ids: HashMap<(String, String), i64> = HashMap::new();
        for a in alleles {
            let get = |i: usize| a.exons.get(i - 1).cloned().flatten();
            let Some(e2) = get(exons[0]) else { continue };
            let e3 = if exons.len() > 1 {
                match get(exons[1]) {
                    Some(x) => x,
                    None => continue,
                }
            } else {
                String::new()
            };
            let key = (e2, e3);
            let id = match ids.get(&key) {
                Some(id) => *id,
                None => {
                    next_id += 1;
                    tx.execute("INSERT INTO seq VALUES(?1, ?2, ?3, ?4)", params![next_id, gene, key.0, key.1])?;
                    ids.insert(key, next_id);
                    next_id
                }
            };
            tx.execute("INSERT OR IGNORE INTO allele VALUES(?1, ?2, ?3)", params![format!("HLA-{}", a.name), gene, id])?;
            rows += 1;
        }
    }
    if let Some(r) = release_seen {
        tx.execute("INSERT INTO meta VALUES('content_version', ?1)", params![r])?;
    }
    tx.commit()?;
    Ok(rows)
}

fn read_text(path: &Path) -> Result<String, ImportError> {
    let bytes = std::fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# file: A_nuc.txt
# version: IPD-IMGT/HLA 3.66.0

 cDNA              1
 AA codon          -24
                   |
 A*01:01:01:01     ATG GC|C GTC A|TG GCG
 A*02:01:01:01     --- --|- --- -|-- -T-
 A*03:01           --- **|* *** *|-- ---
 A*04:01           --- --|- -.- -|-- ---

 cDNA              20
 A*01:01:01:01     CC|A
 A*02:01:01:01     --|-
 A*03:01           --|-
 A*04:01           -A|
";

    /// An alignment of `n` alleles of one gene: the reference and changes in exons 2 and 3.
    fn alignment(gene: &str, n: usize) -> String {
        let mut t = String::from("# file: test
# version: IPD-IMGT/HLA 9.9.9

 cDNA              1
 AA codon          -24
                   |
");
        t.push_str(&format!(" {gene}*01:01:01:01     ATGGC|CGTCA|TGGCGCC|ATTT
"));
        for k in 2..=n {
            // Exon 2 changes at one place, exon 3 at another.
            let c2 = ["-", "A", "C", "G", "T"][k % 5];
            let c3 = ["-", "A", "C", "G", "T"][(k / 5) % 5];
            t.push_str(&format!(" {gene}*{:02}:01     -----|{c2}----|{c3}------|----
", k));
        }
        t
    }

    #[test]
    fn imports_the_six_genes() {
        let dir = tempfile::tempdir().unwrap();
        let mut parts = vec![];
        for (g, _) in GENES {
            let path = dir.path().join(format!("{g}.txt"));
            std::fs::write(&path, alignment(g.trim_start_matches("HLA-"), 60)).unwrap();
            parts.push(path);
        }
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);").unwrap();
        let rows = import(&mut conn, &parts, &|| false).unwrap();
        assert_eq!(rows, 6 * 60);
        // Alleles with the same exons share a row; the version comes from the header.
        let seqs: i64 = conn.query_row("SELECT COUNT(*) FROM seq WHERE gene='HLA-B'", [], |r| r.get(0)).unwrap();
        assert!(seqs > 5 && seqs <= 60);
        let name: String = conn.query_row("SELECT a.name FROM allele a JOIN seq s ON s.id=a.seq WHERE s.gene='HLA-DRB1' AND a.name='HLA-DRB1*01:01:01:01'", [], |r| r.get(0)).unwrap();
        assert_eq!(name, "HLA-DRB1*01:01:01:01");
        let v: String = conn.query_row("SELECT value FROM meta WHERE key='content_version'", [], |r| r.get(0)).unwrap();
        assert_eq!(v, "9.9.9");
        // Class II keeps only exon 2; class I keeps 2 and 3.
        let (e2, e3): (String, String) = conn.query_row("SELECT exon2, exon3 FROM seq s JOIN allele a ON a.seq=s.id WHERE a.name='HLA-A*01:01:01:01'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((e2.as_str(), e3.as_str()), ("CGTCA", "TGGCGCC"));
        let e3: String = conn.query_row("SELECT exon3 FROM seq s JOIN allele a ON a.seq=s.id WHERE a.name='HLA-DQA1*01:01:01:01'", [], |r| r.get(0)).unwrap();
        assert_eq!(e3, "");
        // Too few alleles is not an alignment of the gene.
        std::fs::write(&parts[0], alignment("A", 10)).unwrap();
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);").unwrap();
        assert!(import(&mut conn, &parts, &|| false).is_err());
    }

    #[test]
    fn reads_the_alignment() {
        assert_eq!(release(SAMPLE).as_deref(), Some("3.66.0"));
        let a = parse_alignment(SAMPLE);
        assert_eq!(a.len(), 4);
        assert_eq!(a[0].exons, vec![Some("ATGGC".into()), Some("CGTCA".into()), Some("TGGCGCC".into()), Some("A".into())]);
        assert_eq!(a[1].exons[2].as_deref(), Some("TGGTGCC"));
        // Not sequenced in exon 2.
        assert_eq!(a[2].exons[1], None);
        assert_eq!(a[2].exons[2].as_deref(), Some("TGGCGCC"));
        // A gap, and a row that ends early.
        assert_eq!(a[3].exons[1].as_deref(), Some("CGCA"));
        assert_eq!(a[3].exons[2].as_deref(), Some("TGGCGCA"));
        assert_eq!(a[3].exons[3], None);
    }
}
