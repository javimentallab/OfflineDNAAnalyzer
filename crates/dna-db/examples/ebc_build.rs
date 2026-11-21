//! Developer tool: build the Estonian Biocentre dataset from already downloaded files.
//! cargo run --release -p dna-db --example ebc_build -- <folder with <stem>.bim/.fam/.bed> <output folder> [min coverage]
//! The downloads are only read; the output folder gets the files of `<id>.dataset`.
use dna_db::ebc::{build, MIN_COVERAGE, SETS};
use std::path::{Path, PathBuf};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let raw = Path::new(&a[1]);
    let out = Path::new(&a[2]);
    let coverage: f64 = a.get(3).map(|x| x.parse().unwrap()).unwrap_or(MIN_COVERAGE);
    let parts: Vec<PathBuf> = SETS.iter().flat_map(|s| ["bim", "fam", "bed"].map(|e| raw.join(format!("{}.{}", s.stem, e)))).collect();
    std::fs::create_dir_all(out).unwrap();
    let t = std::time::Instant::now();
    let stats = build(out, &parts, coverage, &mut |n| eprint!("{n} "), &|| false).unwrap();
    eprintln!();
    println!("{stats:?}");
    let disk: u64 = std::fs::read_dir(out).unwrap().filter_map(|e| e.ok()?.metadata().ok()).map(|m| m.len()).sum();
    println!("{} MB, {:.1} s", disk / 1_000_000, t.elapsed().as_secs_f64());
}
