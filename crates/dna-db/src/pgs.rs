//! PGS Catalog: polygenic scores (their variants and weights, harmonised to GRCh37), their
//! metadata and published performance, plus the list of the 1000 Genomes samples with
//! their population (the reference distributions are computed with the imputation panel,
//! whose haplotypes come in the order of this list).
//!
//! Everything goes into one SQLite file. The weights of each score and chromosome are a
//! deflate-compressed blob of fixed records: chrom u8, pos u32, effect allele u8, other allele u8, weight f32
//! (little-endian; alleles 0-3 = A C G T, 254 = not a single base, 255 = unknown). Only the
//! positions harmonised to GRCh37 are kept.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const RECORD: usize = 11;
pub const NOT_SNV: u8 = 254;
pub const UNKNOWN: u8 = 255;

/// One variant of a score.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    pub chrom: u8,
    pub pos: u32,
    pub effect: u8,
    pub other: u8,
    pub weight: f32,
}

fn allele(s: &str) -> u8 {
    match s.trim() {
        "A" | "a" => 0,
        "C" | "c" => 1,
        "G" | "g" => 2,
        "T" | "t" => 3,
        "" => UNKNOWN,
        _ => NOT_SNV,
    }
}

pub fn pack(ws: &[Weight]) -> std::io::Result<Vec<u8>> {
    let mut raw = Vec::with_capacity(ws.len() * RECORD);
    for w in ws {
        raw.push(w.chrom);
        raw.extend_from_slice(&w.pos.to_le_bytes());
        raw.push(w.effect);
        raw.push(w.other);
        raw.extend_from_slice(&w.weight.to_le_bytes());
    }
    let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(&raw)?;
    e.finish()
}

pub fn unpack(blob: &[u8]) -> std::io::Result<Vec<Weight>> {
    let mut raw = Vec::new();
    flate2::read::DeflateDecoder::new(blob).read_to_end(&mut raw)?;
    Ok(raw
        .as_chunks::<RECORD>().0.iter()
        .map(|c| Weight {
            chrom: c[0],
            pos: u32::from_le_bytes(c[1..5].try_into().unwrap()),
            effect: c[5],
            other: c[6],
            weight: f32::from_le_bytes(c[7..11].try_into().unwrap()),
        })
        .collect())
}

/// Parse a whole CSV text (fields may be quoted and hold commas, quotes and line breaks).
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cur)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cur));
                rows.push(std::mem::take(&mut row));
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() || !row.is_empty() {
        row.push(cur);
        rows.push(row);
    }
    rows
}

/// Rows as maps from the header names.
fn csv_records(path: &Path) -> Result<Vec<HashMap<String, String>>, ImportError> {
    let text = std::fs::read_to_string(path)?;
    let mut rows = csv_rows(text.trim_start_matches('\u{feff}')).into_iter();
    let header = rows.next().unwrap_or_default();
    Ok(rows
        .filter(|r| r.len() > 1)
        .map(|r| header.iter().cloned().zip(r).collect())
        .collect())
}

/// Header of a scoring file (`#key=value`) and its variants.
pub struct ScoringFile {
    pub header: HashMap<String, String>,
    pub weights: Vec<Weight>,
    /// Lines with a variant, whether usable or not.
    pub lines: u64,
}

pub fn read_scoring_file(path: &Path) -> Result<ScoringFile, ImportError> {
    let mut header = HashMap::new();
    let mut cols: Option<HashMap<String, usize>> = None;
    let mut weights = Vec::new();
    let mut lines = 0u64;
    let mut bad = false;
    crate::bgzf::for_each_line(path, &mut |_| {}, &mut |line| {
        if let Some(h) = line.strip_prefix('#') {
            if let Some((k, v)) = h.trim_start_matches('#').split_once('=') {
                header.insert(k.trim().to_string(), v.trim().to_string());
            }
            return true;
        }
        if line.is_empty() {
            return true;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let Some(c) = &cols else {
            cols = Some(f.iter().enumerate().map(|(i, n)| (n.trim().to_string(), i)).collect());
            return true;
        };
        lines += 1;
        let get = |name: &str| c.get(name).and_then(|&i| f.get(i)).map(|s| s.trim()).unwrap_or("");
        let (chrom, pos) = match (dna_core::Chrom::parse(get("hm_chr")), get("hm_pos").parse::<u32>()) {
            (Some(ch), Ok(p)) => (ch, p),
            _ => return true,
        };
        if !chrom.is_autosome() {
            return true;
        }
        let Ok(weight) = get("effect_weight").parse::<f32>() else {
            if !c.contains_key("effect_weight") {
                bad = true;
                return false;
            }
            return true;
        };
        let mut other = allele(get("other_allele"));
        if other == UNKNOWN {
            // Inferred by the harmonisation; several candidates are separated by '/'.
            let inferred = get("hm_inferOtherAllele");
            if !inferred.contains('/') {
                other = allele(inferred);
            }
        }
        weights.push(Weight { chrom: chrom.index(), pos, effect: allele(get("effect_allele")), other, weight });
        true
    })?;
    if bad || cols.is_none() || !header.contains_key("pgs_id") {
        return Err(ImportError::Format("a PGS Catalog scoring file"));
    }
    weights.sort_by_key(|w| (w.chrom, w.pos));
    Ok(ScoringFile { header, weights, lines })
}

fn field<'a>(r: &'a HashMap<String, String>, k: &str) -> &'a str {
    r.get(k).map(String::as_str).unwrap_or("")
}

/// Import the downloaded parts: the four metadata tables, the 1000 Genomes samples and
/// one scoring file per score. Parts are recognised by their content.
pub fn import(conn: &mut Connection, parts: &[PathBuf], on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE score(id TEXT PRIMARY KEY, name TEXT, reported_trait TEXT, method TEXT, weight_type TEXT,
            variants INTEGER, lines INTEGER, gwas_ancestry TEXT, dev_ancestry TEXT, eval_ancestry TEXT, pgp TEXT,
            pmid TEXT, doi TEXT, citation TEXT, licence TEXT, released TEXT);
         CREATE TABLE weights(id TEXT NOT NULL, chrom INTEGER NOT NULL, n INTEGER NOT NULL, data BLOB NOT NULL, PRIMARY KEY(id, chrom));
         CREATE TABLE performance(id TEXT NOT NULL, ppm TEXT, pgp TEXT, ancestry TEXT, individuals INTEGER,
            cases INTEGER, hr TEXT, odds_ratio TEXT, beta TEXT, auroc TEXT, cindex TEXT, other TEXT);
         CREATE TABLE sample(idx INTEGER PRIMARY KEY, sample TEXT NOT NULL, pop TEXT NOT NULL, super_pop TEXT NOT NULL, sex TEXT);",
    )?;
    let mut scores: Vec<(String, ScoringFile)> = Vec::new();
    let mut metadata: HashMap<&'static str, Vec<HashMap<String, String>>> = HashMap::new();
    let mut samples: Vec<[String; 4]> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if cancelled() {
            return Err(ImportError::Cancelled);
        }
        let mut head = [0u8; 2];
        let n = std::fs::File::open(p)?.read(&mut head)?;
        if n == 2 && head == [0x1f, 0x8b] {
            let sf = read_scoring_file(p)?;
            scores.push((sf.header["pgs_id"].clone(), sf));
        } else {
            let first = std::io::BufRead::lines(std::io::BufReader::new(std::fs::File::open(p)?)).next().transpose()?.unwrap_or_default();
            let first = first.trim_start_matches('\u{feff}');
            if first.starts_with("sample\tpop\tsuper_pop") {
                for line in std::fs::read_to_string(p)?.lines().skip(1) {
                    let f: Vec<&str> = line.split('\t').collect();
                    if f.len() >= 3 && !f[0].is_empty() {
                        samples.push([f[0].into(), f[1].into(), f[2].into(), f.get(3).copied().unwrap_or("").into()]);
                    }
                }
            } else if first.starts_with("Polygenic Score (PGS) ID,PGS Name") {
                metadata.insert("scores", csv_records(p)?);
            } else if first.starts_with("PGS Performance Metric (PPM) ID") {
                metadata.insert("performance", csv_records(p)?);
            } else if first.starts_with("PGS Sample Set (PSS)") {
                metadata.insert("evaluation", csv_records(p)?);
            } else if first.starts_with("Polygenic Score (PGS) ID,Stage of PGS Development") {
                metadata.insert("development", csv_records(p)?);
            } else {
                return Err(ImportError::Format("a PGS Catalog download"));
            }
        }
        on_progress(i as u64 + 1);
    }
    let (Some(meta), Some(perf), Some(eval)) = (metadata.get("scores"), metadata.get("performance"), metadata.get("evaluation")) else {
        return Err(ImportError::Format("the PGS Catalog metadata"));
    };
    if samples.is_empty() || scores.is_empty() {
        return Err(ImportError::Format("the PGS Catalog downloads"));
    }
    let wanted: HashSet<&str> = scores.iter().map(|(id, _)| id.as_str()).collect();
    // A sample set may have several samples (cohorts, ancestries), one row each.
    let mut eval_by_set: HashMap<&str, Vec<&HashMap<String, String>>> = HashMap::new();
    for r in eval {
        eval_by_set.entry(field(r, "PGS Sample Set (PSS)")).or_default().push(r);
    }
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    {
        let mut ins_s = tx.prepare("INSERT INTO score VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)")?;
        let mut ins_w = tx.prepare("INSERT INTO weights VALUES(?1,?2,?3,?4)")?;
        let mut ins_p = tx.prepare("INSERT INTO performance VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)")?;
        let mut ins_x = tx.prepare("INSERT INTO sample VALUES(?1,?2,?3,?4,?5)")?;
        for (i, s) in samples.iter().enumerate() {
            ins_x.execute(params![i as i64, s[0], s[1], s[2], s[3]])?;
        }
        for (id, sf) in &scores {
            let Some(m) = meta.iter().find(|r| field(r, "Polygenic Score (PGS) ID") == id) else {
                return Err(ImportError::Format("the PGS Catalog metadata (score missing)"));
            };
            let h = |k: &str| sf.header.get(k).cloned().unwrap_or_default();
            ins_s.execute(params![
                id,
                field(m, "PGS Name"),
                field(m, "Reported Trait"),
                field(m, "PGS Development Method"),
                field(m, "Type of Variant Weight"),
                field(m, "Number of Variants").parse::<i64>().unwrap_or(sf.lines as i64),
                sf.lines as i64,
                field(m, "Ancestry Distribution (%) - Source of Variant Associations (GWAS)"),
                field(m, "Ancestry Distribution (%) - Score Development/Training"),
                field(m, "Ancestry Distribution (%) - PGS Evaluation"),
                field(m, "PGS Publication (PGP) ID"),
                field(m, "Publication (PMID)"),
                field(m, "Publication (doi)"),
                h("citation"),
                field(m, "License/Terms of Use"),
                field(m, "Release Date"),
            ])?;
            // One blob per chromosome: the analysis works a chromosome at a time.
            for chrom in 1..=22u8 {
                let from = sf.weights.partition_point(|w| w.chrom < chrom);
                let to = sf.weights.partition_point(|w| w.chrom <= chrom);
                if to > from {
                    ins_w.execute(params![id, chrom, (to - from) as i64, pack(&sf.weights[from..to])?])?;
                }
            }
            rows += sf.weights.len() as u64;
        }
        for r in perf.iter().filter(|r| wanted.contains(field(r, "Evaluated Score"))) {
            let set: &[&HashMap<String, String>] = eval_by_set.get(field(r, "PGS Sample Set (PSS)")).map(Vec::as_slice).unwrap_or(&[]);
            // The total of the samples, only when every one of them gives the number.
            let num = |k: &str| -> Option<i64> {
                if set.is_empty() {
                    return None;
                }
                set.iter().map(|s| field(s, k).parse::<f64>().ok().map(|x| x as i64)).sum()
            };
            let mut ancestry: Vec<&str> = Vec::new();
            for s in set {
                let a = field(s, "Broad Ancestry Category");
                if !a.is_empty() && !ancestry.contains(&a) {
                    ancestry.push(a);
                }
            }
            ins_p.execute(params![
                field(r, "Evaluated Score"),
                field(r, "PGS Performance Metric (PPM) ID"),
                field(r, "PGS Publication (PGP) ID"),
                ancestry.join(", "),
                num("Number of Individuals"),
                num("Number of Cases"),
                field(r, "Hazard Ratio (HR)"),
                field(r, "Odds Ratio (OR)"),
                field(r, "Beta"),
                field(r, "Area Under the Receiver-Operating Characteristic Curve (AUROC)"),
                field(r, "Concordance Statistic (C-index)"),
                field(r, "Other Metric(s)"),
            ])?;
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX perf_id ON performance(id);")?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_with_line_breaks() {
        let r = csv_rows("a,b\n\"x, y\",\"two\nlines\"\n1,\"q\"\"\"\n");
        assert_eq!(r, vec![vec!["a", "b"], vec!["x, y", "two\nlines"], vec!["1", "q\""]]);
    }

    #[test]
    fn pack_round_trip() {
        let ws = vec![Weight { chrom: 1, pos: 12345, effect: 0, other: 3, weight: -0.25 }, Weight { chrom: 22, pos: 9, effect: NOT_SNV, other: UNKNOWN, weight: 1e-5 }];
        assert_eq!(unpack(&pack(&ws).unwrap()).unwrap(), ws);
    }

    #[test]
    fn sample_set_of_several_cohorts_is_added_up() {
        use flate2::{write::GzEncoder, Compression};
        let dir = tempfile::tempdir().unwrap();
        let files = [
            ("scores.csv", "Polygenic Score (PGS) ID,PGS Name\nPGS000010,X\n"),
            ("perf.csv", "PGS Performance Metric (PPM) ID,Evaluated Score,PGS Sample Set (PSS),PGS Publication (PGP) ID,Odds Ratio (OR)\nPPM1,PGS000010,PSS8,PGP1,1.5\nPPM2,PGS000010,PSS9,PGP1,1.4\n"),
            // PSS8: three cohorts, one without the number of cases; PSS9: two ancestries.
            (
                "eval.csv",
                "PGS Sample Set (PSS),Polygenic Score (PGS) ID,Number of Individuals,Number of Cases,Broad Ancestry Category\n\
PSS8,PGS000010,27271,,European\nPSS8,PGS000010,8749,108.0,European\nPSS8,PGS000010,6978,149.0,European\n\
PSS9,PGS000010,2878,320.0,European\nPSS9,PGS000010,1999,229.0,East Asian\n",
            ),
            ("samples.panel", "sample\tpop\tsuper_pop\tgender\nP1\tGBR\tEUR\tfemale\n"),
        ];
        let mut parts: Vec<PathBuf> = files
            .iter()
            .map(|(n, t)| {
                let p = dir.path().join(n);
                std::fs::write(&p, t).unwrap();
                p
            })
            .collect();
        let score = dir.path().join("PGS000010.txt.gz");
        let mut e = GzEncoder::new(std::fs::File::create(&score).unwrap(), Compression::fast());
        e.write_all(b"#pgs_id=PGS000010\nchr_name\tchr_position\teffect_allele\tother_allele\teffect_weight\thm_chr\thm_pos\n1\t100\tG\tA\t1.0\t1\t100\n").unwrap();
        e.finish().unwrap();
        parts.push(score);
        let mut conn = Connection::open_in_memory().unwrap();
        import(&mut conn, &parts, &mut |_| {}, &|| false).unwrap();
        let rows: Vec<(String, Option<i64>, Option<i64>)> = conn
            .prepare("SELECT ancestry, individuals, cases FROM performance ORDER BY ppm")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(rows, vec![("European".into(), Some(42998), None), ("European, East Asian".into(), Some(4877), Some(549))]);
    }

    #[test]
    fn reads_a_harmonised_scoring_file() {
        use flate2::{write::GzEncoder, Compression};
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("s.txt.gz");
        let text = "###PGS CATALOG SCORING FILE\n#format_version=2.0\n#pgs_id=PGS000001\n#citation=Someone et al. J (2020)\n\
rsID\tchr_name\teffect_allele\tother_allele\teffect_weight\thm_source\thm_rsID\thm_chr\thm_pos\thm_inferOtherAllele\n\
rs1\t1\tA\tG\t0.5\tENSEMBL\trs1\t1\t200\t\n\
rs2\t1\tT\t\t-0.1\tENSEMBL\trs2\t1\t100\tC\n\
rs3\tX\tA\tG\t0.2\tENSEMBL\trs3\tX\t5\t\n\
rs4\t2\tAT\tA\t0.2\tENSEMBL\trs4\t2\t5\t\n\
rs5\t2\tA\tG\t0.2\tENSEMBL\trs5\t\t\t\n";
        let mut e = GzEncoder::new(std::fs::File::create(&p).unwrap(), Compression::fast());
        e.write_all(text.as_bytes()).unwrap();
        e.finish().unwrap();
        let sf = read_scoring_file(&p).unwrap();
        assert_eq!(sf.lines, 5);
        assert_eq!(sf.header["citation"], "Someone et al. J (2020)");
        assert_eq!(
            sf.weights,
            vec![
                Weight { chrom: 1, pos: 100, effect: 3, other: 1, weight: -0.1 },
                Weight { chrom: 1, pos: 200, effect: 0, other: 2, weight: 0.5 },
                Weight { chrom: 2, pos: 5, effect: NOT_SNV, other: 0, weight: 0.2 },
            ]
        );
    }
}
