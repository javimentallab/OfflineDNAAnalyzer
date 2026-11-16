//! Developer tool: list disease names that would still show in English.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let r = dna_health::analyse(&g, &store, &a[3]).unwrap();
    let (mut total, mut left) = (0, std::collections::BTreeSet::new());
    for f in &r.findings {
        for c in f.conditions.iter().chain(f.gene_validity.iter().map(|g| &g.disease)) {
            total += 1;
            let rule = c.en.to_lowercase().ends_with("-related disorder") || c.en.to_lowercase().ends_with("-related disorders");
            if c.local.is_none() && !rule { left.insert(c.en.clone()); }
        }
    }
    println!("{total} names shown, {} still in English: {left:?}", left.len());
}
