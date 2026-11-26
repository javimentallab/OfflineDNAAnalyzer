//! NHGRI-EBI GWAS Catalog: published associations between single variants and traits.
//! The download is a zip with one tab-separated file (positions on GRCh38); every
//! association of a single rsid is kept, with the fields the traits section shows.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Ancestries named in the sample description, as 1000 Genomes-style codes.
pub fn ancestries(sample: &str) -> String {
    let s = sample.to_ascii_lowercase();
    let mut out: Vec<&str> = Vec::new();
    let mut add = |code: &'static str, keys: &[&str]| {
        if keys.iter().any(|k| s.contains(k)) && !out.contains(&code) {
            out.push(code);
        }
    };
    add("eur", &["european", "british", "icelandic", "finnish", "dutch", "german", "italian", "spanish", "french", "polish", "danish", "swedish", "norwegian", "estonian", "irish", "greek", "russian", "sardinian"]);
    add("eas", &["east asian", "japanese", "chinese", "korean", "han ", "taiwanese", "vietnamese"]);
    add("afr", &["african"]);
    add("amr", &["hispanic", "latin", "mexican", "native american", "brazilian", "peruvian", "colombian"]);
    add("sas", &["south asian", "indian", "pakistani", "bangladeshi", "sri lankan"]);
    out.join(",")
}

/// Total number of people in a sample description: "1,234 European cases, 5,678 controls".
pub fn sample_size(sample: &str) -> Option<u64> {
    let mut total = 0u64;
    let mut num = String::new();
    let mut found = false;
    let flush = |num: &mut String, total: &mut u64, found: &mut bool| {
        if !num.is_empty() {
            if let Ok(n) = num.parse::<u64>() {
                *total += n;
                *found = true;
            }
            num.clear();
        }
    };
    let b: Vec<char> = sample.chars().collect();
    for (i, c) in b.iter().enumerate() {
        if c.is_ascii_digit() {
            num.push(*c);
        } else if *c == ',' && !num.is_empty() && b.get(i + 1).is_some_and(|x| x.is_ascii_digit()) {
            // Thousands separator.
        } else {
            flush(&mut num, &mut total, &mut found);
        }
    }
    flush(&mut num, &mut total, &mut found);
    found.then_some(total)
}

pub fn import(conn: &mut Connection, zip_path: &Path, on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let f = std::fs::File::open(zip_path)?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| ImportError::Format("the GWAS Catalog"))?;
    let name = zip
        .file_names()
        .filter_map(|n| n.ok().map(|n| n.to_string()))
        .find(|n| n.ends_with(".tsv"))
        .ok_or(ImportError::Format("the GWAS Catalog"))?;
    let entry = zip.by_name(&name).map_err(|_| ImportError::Format("the GWAS Catalog"))?;
    let mut lines = BufReader::with_capacity(1 << 20, entry).lines();
    let head = lines.next().ok_or(ImportError::Format("the GWAS Catalog"))??;
    let cols: Vec<&str> = head.split('\t').collect();
    let col = |k: &str| cols.iter().position(|c| *c == k).ok_or(ImportError::Format("the GWAS Catalog"));
    let (c_pubmed, c_author, c_date, c_sample, c_chr, c_pos, c_gene) =
        (col("PUBMEDID")?, col("FIRST AUTHOR")?, col("DATE")?, col("INITIAL SAMPLE SIZE")?, col("CHR_ID")?, col("CHR_POS")?, col("MAPPED_GENE")?);
    let (c_risk, c_snps, c_current, c_raf, c_p, c_mlog, c_or, c_ci, c_trait, c_uri, c_acc) = (
        col("STRONGEST SNP-RISK ALLELE")?,
        col("SNPS")?,
        col("SNP_ID_CURRENT")?,
        col("RISK ALLELE FREQUENCY")?,
        col("P-VALUE")?,
        col("PVALUE_MLOG")?,
        col("OR or BETA")?,
        col("95% CI (TEXT)")?,
        col("MAPPED_TRAIT")?,
        col("MAPPED_TRAIT_URI")?,
        col("STUDY ACCESSION")?,
    );
    conn.execute_batch(
        "CREATE TABLE assoc(rsid INTEGER NOT NULL, chrom TEXT, pos INTEGER, allele TEXT, p REAL, mlog REAL,
            effect REAL, ci TEXT, uris TEXT NOT NULL, traits TEXT, pubmed INTEGER, author TEXT, year INTEGER,
            accession TEXT, n INTEGER, ancestry TEXT, raf REAL, genes TEXT);
         CREATE TABLE term(term TEXT NOT NULL, id INTEGER NOT NULL);",
    )?;
    let tx = conn.transaction()?;
    let mut n = 0u64;
    let mut read = 0u64;
    {
        let mut ins_term = tx.prepare("INSERT INTO term VALUES(?1, ?2)")?;
        let mut ins = tx.prepare("INSERT INTO assoc VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)")?;
        for line in lines {
            let line = line?;
            read += 1;
            if read.is_multiple_of(50_000) {
                if cancelled() {
                    return Err(ImportError::Cancelled);
                }
                on_progress(read);
            }
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < cols.len() {
                continue;
            }
            // One variant per association: haplotypes and interactions are left out.
            let snps = c[c_snps].trim();
            if !snps.starts_with("rs") || snps.contains([';', ',', ' ', 'x']) {
                continue;
            }
            let rsid: Option<i64> = c[c_current].trim().parse().ok().or_else(|| snps[2..].parse().ok());
            let Some(rsid) = rsid else { continue };
            let uris = c[c_uri].trim();
            if uris.is_empty() {
                continue;
            }
            let allele = c[c_risk].trim().rsplit_once('-').map(|(_, a)| a.trim().to_ascii_uppercase()).filter(|a| !a.is_empty() && a.bytes().all(|b| b"ACGT".contains(&b)));
            let p: Option<f64> = c[c_p].trim().parse().ok();
            let mlog: Option<f64> = c[c_mlog].trim().parse().ok();
            let sample = c[c_sample];
            ins.execute(params![
                rsid,
                c[c_chr].trim(),
                c[c_pos].trim().parse::<i64>().ok(),
                allele,
                p,
                mlog,
                c[c_or].trim().parse::<f64>().ok(),
                c[c_ci].trim(),
                uris,
                c[c_trait].trim(),
                c[c_pubmed].trim().parse::<i64>().ok(),
                c[c_author].trim(),
                c[c_date].get(..4).and_then(|y| y.parse::<i64>().ok()),
                c[c_acc].trim(),
                sample_size(sample).map(|x| x as i64),
                ancestries(sample),
                c[c_raf].trim().parse::<f64>().ok(),
                c[c_gene].trim(),
            ])?;
            // Each ontology term (short form, `EFO_0003924`) points to the association.
            let id = tx.last_insert_rowid();
            for u in uris.split(',') {
                if let Some(t) = u.trim().rsplit('/').next().filter(|t| !t.is_empty()) {
                    ins_term.execute(params![t, id])?;
                }
            }
            n += 1;
        }
    }
    tx.execute_batch("CREATE INDEX assoc_rsid ON assoc(rsid); CREATE INDEX term_term ON term(term);")?;
    tx.commit()?;
    if n == 0 {
        return Err(ImportError::Format("the GWAS Catalog"));
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_text() {
        assert_eq!(super::sample_size("1,234 European ancestry cases, 5,678 European ancestry controls"), Some(6912));
        assert_eq!(super::sample_size("up to 941,280 European ancestry individuals"), Some(941_280));
        assert_eq!(super::sample_size("NR"), None);
        assert_eq!(super::ancestries("874 Chinese ancestry cases, 2,543 British controls"), "eur,eas");
    }
}
