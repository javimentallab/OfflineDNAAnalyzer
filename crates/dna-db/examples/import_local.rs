//! Developer tool: import an already downloaded file into a data folder.
//! cargo run --release -p dna-db --example import_local -- <data dir> <source id> <file> <version>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let src = dna_db::catalog::source(&a[2]).expect("unknown source");
    // Several files may follow the version for multi-part sources: <dir> <id> <file> <version> [more files].
    let mut files = vec![a[3].clone()];
    files.extend(a.iter().skip(5).cloned());
    let copies: Vec<std::path::PathBuf> = files
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let c = store.download_part_path(src.id, n);
            std::fs::copy(f, &c).unwrap();
            c
        })
        .collect();
    let t = std::time::Instant::now();
    let info = dna_db::import::import(&store, src, &copies, &a[4], &mut |n| eprintln!("{n} lines"), &|| false).unwrap();
    println!("{} rows, {} MB, {:.1} s", info.rows, info.disk_bytes / 1_000_000, t.elapsed().as_secs_f64());
}
