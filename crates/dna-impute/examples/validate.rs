//! Developer tool: hide one read position in N on some chromosomes, deduce them and compare.
//! cargo run --release -p dna-impute --example validate -- <data dir> <dna file> <every N> <chrom> [chrom...]
use std::collections::{HashMap, HashSet};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let every: usize = a[3].parse().unwrap();
    let chroms: Vec<u8> = a[4..].iter().map(|c| c.parse().unwrap()).collect();
    // Place the file on GRCh37 the same way the engine does, to choose what to hide.
    let (placed, _) = dna_impute::impute(
        &g,
        &store,
        &dna_impute::Options { chromosomes: Some(vec![]), ..Default::default() },
        &|_, _| {},
        &|| false,
    )
    .unwrap();
    let mut truth: HashMap<(u8, u32), String> = HashMap::new();
    let mut mask = HashSet::new();
    let mut i = 0usize;
    for v in &placed.variants {
        if chroms.contains(&v.chrom.index()) && v.genotype.is_called() && !v.genotype.has_chip_indel() {
            i += 1;
            if i.is_multiple_of(every) {
                mask.insert((v.chrom.index(), v.pos));
                let mut al: Vec<String> = v.genotype.alleles().iter().map(|x| x.as_str().to_string()).collect();
                al.sort();
                truth.insert((v.chrom.index(), v.pos), al.concat());
            }
        }
    }
    let t = std::time::Instant::now();
    let opt = dna_impute::Options { chromosomes: Some(chroms.clone()), keep_reference: true, mask, ..Default::default() };
    let (out, stats) = dna_impute::impute(&g, &store, &opt, &|_, _| {}, &|| false).unwrap();
    println!("{stats:?} in {:.1}s", t.elapsed().as_secs_f64());
    let (mut n, mut ok, mut n_alt, mut ok_alt) = (0, 0, 0, 0);
    for v in out.variants.iter().filter(|v| v.imputed.is_some()) {
        if let Some(tr) = truth.get(&(v.chrom.index(), v.pos)) {
            let mut al: Vec<String> = v.genotype.alleles().iter().map(|x| x.as_str().to_string()).collect();
            al.sort();
            let got = al.concat();
            let r = v.reference.as_deref().unwrap_or("");
            n += 1;
            let good = &got == tr || {
                // The file may report the other strand.
                let comp: String = tr.chars().map(|c| match c { 'A' => 'T', 'T' => 'A', 'C' => 'G', 'G' => 'C', x => x }).collect();
                let mut c: Vec<char> = comp.chars().collect();
                c.sort();
                c.into_iter().collect::<String>() == got
            };
            ok += good as u32;
            if got != format!("{r}{r}") {
                n_alt += 1;
                ok_alt += good as u32;
            }
        }
    }
    println!(
        "hidden {} · deduced with >=90 %: {} ({:.1} %) · right: {:.2} % · with the alternative allele: {} right {:.2} %",
        truth.len(),
        n,
        100.0 * n as f64 / truth.len().max(1) as f64,
        100.0 * ok as f64 / n.max(1) as f64,
        n_alt,
        100.0 * ok_alt as f64 / n_alt.max(1) as f64
    );
}
