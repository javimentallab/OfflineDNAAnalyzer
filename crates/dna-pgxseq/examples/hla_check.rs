//! Development tool: types HLA in BAM files and compares with the typing of the 1000 Genomes
//! (Gourraud et al. 2014). `hla_check <folder with the IPD-IMGT/HLA alignments> <hla_diversity.txt> <bam>...`
use dna_pgxseq::hla::{self, HlaDb, SeqRow, GENES};
use dna_seq::{AlignmentFile, SeqKind};
use std::path::{Path, PathBuf};

fn load(dir: &str) -> HlaDb {
    let db = Path::new(dir).join("imgt_hla.sqlite");
    if !db.exists() {
        let mut conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);").unwrap();
        let parts: Vec<PathBuf> = ["A", "B", "C", "DRB1", "DQA1", "DQB1"].iter().map(|g| Path::new(dir).join(format!("{g}_nuc.txt"))).collect();
        let n = dna_db::imgt_hla::import(&mut conn, &parts, &|| false).unwrap();
        eprintln!("imported {n} alleles");
    }
    let conn = rusqlite::Connection::open(&db).unwrap();
    let mut genes = vec![];
    for (gene, nexon) in GENES {
        let mut rows: std::collections::BTreeMap<i64, SeqRow> = Default::default();
        let mut st = conn.prepare("SELECT s.id, s.exon2, s.exon3, a.name FROM seq s JOIN allele a ON a.seq = s.id WHERE s.gene = ?1").unwrap();
        let it = st.query_map([gene], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))).unwrap();
        for x in it.flatten() {
            let e = rows.entry(x.0).or_insert_with(|| SeqRow { exon2: x.1.into_bytes(), exon3: if nexon > 1 { x.2.into_bytes() } else { vec![] }, names: vec![] });
            e.names.push(x.3);
        }
        genes.push(rows.into_values().collect());
    }
    HlaDb { genes }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let db = load(&args[0]);
    for (i, g) in db.genes.iter().enumerate() {
        eprintln!("{}: {} sequences", GENES[i].0, g.len());
    }
    // sample -> gene -> alleles of the 1000 Genomes typing
    let mut truth: std::collections::HashMap<String, Vec<Vec<String>>> = Default::default();
    for l in std::fs::read_to_string(&args[1]).unwrap().lines().skip(1) {
        let f: Vec<String> = l.split_whitespace().map(|x| x.trim_matches('"').to_string()).collect();
        if f.len() >= 12 {
            // A B C DRB1 DQB1 (two columns each)
            truth.insert(f[0].clone(), vec![vec![f[2].clone(), f[3].clone()], vec![f[4].clone(), f[5].clone()], vec![f[6].clone(), f[7].clone()], vec![f[8].clone(), f[9].clone()], vec![], vec![f[10].clone(), f[11].clone()]]);
        }
    }
    for p in &args[2..] {
        let path = Path::new(p);
        let sample = path.file_stem().unwrap().to_string_lossy().to_string();
        let f = AlignmentFile::open(path, SeqKind::Bam, None).unwrap();
        let t0 = std::time::Instant::now();
        match hla::type_all(&f, &db) {
            Ok(calls) => {
                for c in calls {
                    let gi = GENES.iter().position(|g| g.0 == c.gene).unwrap();
                    let t = truth.get(&sample).map(|v| v[gi].join(" , ")).unwrap_or_default();
                    println!(
                        "{sample}\t{}\t{}\ttruth {t}\treads {} depth {:.1} covered {:.2} margin {:.1} mm {:.2} {:?} {:?} ({:.1}s)",
                        c.gene,
                        c.alleles.iter().map(|a| a.name.clone() + &if a.also.is_empty() { String::new() } else { format!("[{}]", a.also.join("|")) }).collect::<Vec<_>>().join(" , "),
                        c.reads,
                        c.depth,
                        c.covered,
                        c.margin,
                        c.mismatch_rate,
                        c.confidence,
                        c.notes,
                        t0.elapsed().as_secs_f64()
                    );
                }
            }
            Err(e) => println!("{sample}\terror {e}"),
        }
    }
}
