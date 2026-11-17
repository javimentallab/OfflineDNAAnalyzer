//! Developer tool: build `data/reference.tsv`, the archaic percentages of the 1000 Genomes
//! populations over every Sprime site of the imputation panel, and the two means used to
//! correct for the sites a file reads.
//! cargo run --release -p dna-archaic --example build_reference -- <data dir with sprime, imputation_panel and thousand_genomes> <out file>
use dna_archaic::reference::{anchor_freq_mean, anchor_mean, scan, summarise, to_tsv};
use dna_archaic::sprime::Sprime;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let sp = Sprime::load(&store.open("sprime").unwrap().expect("sprime not installed")).unwrap();
    let all: Vec<usize> = (0..sp.sites.len()).collect();
    let t = std::time::Instant::now();
    let s = scan(&store, &sp, &all).expect("imputation panel not installed");
    eprintln!("scan {:.0}s, sites found {:?}", t.elapsed().as_secs_f64(), s.sites);
    let pops = summarise(&sp, &s, [1.0, 1.0]);
    let full = anchor_mean(&sp, &s);
    // Frequencies over the same sites the panel has, so both means describe one site set.
    let found: Vec<usize> = all.iter().copied().filter(|&i| s.found[i]).collect();
    let freq = anchor_freq_mean(&store, &sp, &found).expect("1000 Genomes not installed");
    eprintln!("full mean {full:?}, frequency mean {freq:?}");
    std::fs::write(&a[2], to_tsv(&pops, s.sites, full, freq)).unwrap();
}
