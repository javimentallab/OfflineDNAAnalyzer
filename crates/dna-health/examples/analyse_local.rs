//! Developer tool: run the health section on a public test genome.
//! cargo run --release -p dna-health --example analyse_local -- <data dir> <dna file>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let t = std::time::Instant::now();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let s = g.summary();
    println!("read {:.1}s format={:?} build={:?} sex={:?} total={} called={} indels={}", t.elapsed().as_secs_f64(), s.format, s.build, s.sex, s.total, s.called, s.chip_indels);
    let t = std::time::Instant::now();
    let r = dna_health::analyse(&g, &store, &std::env::args().nth(3).unwrap_or("es".into())).unwrap();
    println!("health {:.1}s by_rsid={} coverage={:?}", t.elapsed().as_secs_f64(), r.matched_by_rsid, r.coverage);
    let mut counts = std::collections::BTreeMap::new();
    for f in &r.findings { *counts.entry(format!("{:?}/{:?}", f.category, f.reliability)).or_insert(0) += 1; }
    println!("{counts:#?}");
    for f in r.findings.iter().filter(|f| f.category.is_disease()).take(15) {
        println!("{:?} {:?} {:?} {} {} {} stars={} af={:?} {:?} {:?} acmg={} {:?}", f.category, f.reliability, f.interpretation, f.genes.join(","), f.genotype, f.conditions.first().map(|c| format!("{} | {:?} {:?}", c.en, c.local, c.origin)).unwrap_or_default(), f.stars, f.allele_frequency, f.inheritance, f.zygosity, f.acmg, f.reasons);
    }
    for v in &r.defences.variants { println!("defences {} copies={:?} genotype={:?} level={:?} from={:?} reasons={:?}", v.id, v.copies, v.genotype, v.reliability, v.source_level, v.reasons); }
    for c in &r.classic { println!("{} {} {:?} {:?} missing={:?}", c.id, c.result, c.reliability, c.observed.iter().map(|o| o.genotype.clone()).collect::<Vec<_>>(), c.missing); }
}
