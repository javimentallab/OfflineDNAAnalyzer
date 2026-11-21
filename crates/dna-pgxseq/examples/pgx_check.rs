//! Development tool: runs the CYP2D6 caller on BAM files and prints the result next to the
//! GeT-RM consensus: `pgx_check <folder of CPIC tables as JSON> <truth.tsv> <bam>...`
use dna_pgxseq::{cpic_defs, cyp2d6};
use dna_seq::{AlignmentFile, SeqKind};
use std::path::Path;

fn table(dir: &str, n: &str) -> Vec<serde_json::Value> {
    let t = std::fs::read_to_string(Path::new(dir).join(format!("{n}.json"))).unwrap();
    serde_json::from_str(&t).unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let truth: std::collections::HashMap<String, String> = std::fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(a, b)| (a.to_string(), b.trim().to_string()))
        .collect();
    let defs = cpic_defs::star_defs("CYP2D6", &table(&args[0], "allele_definition"), &table(&args[0], "allele_location_value"), &table(&args[0], "sequence_location"), &table(&args[0], "allele"));
    eprintln!("{} alleles", defs.len());
    for p in &args[2..] {
        let path = Path::new(p);
        let sample = path.file_stem().unwrap().to_string_lossy().to_string();
        let f = AlignmentFile::open(path, SeqKind::Bam, None).unwrap();
        let t0 = std::time::Instant::now();
        match cyp2d6::call(&f, &defs) {
            Ok(r) => println!(
                "{sample}\t{}\ttruth {}\ttotal {:.2} profile {:?} base {:.1} gene {:.1} {:?} {:?} alt {} unexpl {:?} vars {} ({:.1}s)",
                r.diplotype,
                truth.get(&sample).map(String::as_str).unwrap_or("?"),
                r.total_copies,
                r.profile.iter().map(|x| (x * 100.0).round() / 100.0).collect::<Vec<_>>(),
                r.baseline_depth,
                r.gene_depth,
                r.confidence,
                r.notes,
                r.alternatives,
                r.unexplained,
                r.variants.join(" ") + " DETAIL " + &r.detail,
                t0.elapsed().as_secs_f64()
            ),
            Err(e) => println!("{sample}\terror {e}"),
        }
    }
}
