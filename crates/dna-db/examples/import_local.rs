//! Developer tool: import an already downloaded file into a data folder.
//! cargo run --release -p dna-db --example import_local -- <data dir> <source id> <file> <version>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let src = dna_db::catalog::source(&a[2]).expect("unknown source");
    let copy = store.download_path(src.id);
    std::fs::copy(&a[3], &copy).unwrap();
    let t = std::time::Instant::now();
    let info = dna_db::import::import(&store, src, &copy, &a[4], &mut |n| eprintln!("{n} lines"), &|| false).unwrap();
    println!("{} rows, {} MB, {:.1} s", info.rows, info.disk_bytes / 1_000_000, t.elapsed().as_secs_f64());
}
