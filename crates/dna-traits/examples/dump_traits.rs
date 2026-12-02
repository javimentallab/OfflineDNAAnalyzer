//! Developer tool: write the traits report, the file summary and the databases as JSON
//! (for interface tests and screenshots).
//! cargo run -p dna-traits --example dump_traits -- <data dir> <dna file> <lang> <out dir> [imputed]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let imputed = a.get(5).map(String::as_str) == Some("imputed");
    let g = if imputed {
        let t = std::time::Instant::now();
        // The same positions kept as the program's shared imputation (`imputation_sites`).
        let mut keep = dna_traits::imputation_sites(&store);
        if let Ok(scores) = dna_polygenic::score_positions(&store) {
            keep.extend(scores.iter());
        }
        let opt = dna_impute::Options { keep_reference_at: std::sync::Arc::new(keep), ..Default::default() };
        let (gi, st) = dna_impute::impute(&g, &store, &opt, &|_, _| {}, &|| false).unwrap();
        eprintln!("imputation {:?} in {:.1}s", st, t.elapsed().as_secs_f64());
        gi
    } else {
        g
    };
    let t = std::time::Instant::now();
    let r = dna_traits::analyse(&g, &store, &a[3]).unwrap();
    eprintln!("traits in {:.1}s", t.elapsed().as_secs_f64());
    let out = std::path::Path::new(&a[4]);
    std::fs::create_dir_all(out).unwrap();
    let name = if imputed { format!("traits-{}-imputed.json", a[3]) } else { format!("traits-{}.json", a[3]) };
    std::fs::write(out.join(name), serde_json::to_vec(&r).unwrap()).unwrap();
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id), "background": null}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
    // A short text summary on the console.
    for p in [&r.eye, &r.hair, &r.skin].into_iter().flatten() {
        println!("{}: {} {:.3} ({}) {:?} {:?} {:?} shade={:?} read {}/{} deduced {}", p.model, p.predicted, p.probability, p.conclusion, p.reliability, p.reasons, p.probabilities, p.shade, p.read, p.total, p.deduced);
    }
    for b in &r.blocked {
        println!("blocked {}: missing {:?}", b.model, b.missing);
    }
    for t in &r.traits {
        println!("{} {} {} copies={} {:?}{}", t.id, t.gene, t.genotype, t.copies, t.reliability, if t.imputed { " (deduced)" } else { "" });
    }
    println!("missing: {:?}", r.traits_missing);
    let count = |x: dna_traits::Reliability| r.gwas.findings.iter().filter(|f| f.reliability == x).count();
    println!(
        "gwas: {} associations, {} variants, {} read, findings good {} fair {} poor {}",
        r.gwas.associations,
        r.gwas.variants,
        r.gwas.variants_read,
        count(dna_traits::Reliability::Good),
        count(dna_traits::Reliability::Fair),
        count(dna_traits::Reliability::Poor)
    );
    println!("genes: {}, with 1000G: {}", r.genes.len(), r.genes.iter().filter(|g| g.variants.iter().any(|v| v.kg.is_some())).count());
    println!("hirisplex read: {}/{}", r.hirisplex.iter().filter(|c| c.genotype.is_some()).count(), r.hirisplex.len());
    for t in &r.personality.traits {
        println!("big five {}: {} in the catalogue, {} read, unread {:?}", t.key, t.catalogue, t.variants.len(), t.unread.iter().map(|u| u.rsid).collect::<Vec<_>>());
        for v in &t.variants {
            println!("  rs{} {:?} {} copies={} of {} {:?} studies {:?}", v.rsid, v.genes, v.genotype, v.copies, v.allele, v.strand, v.studies.iter().map(|s| (&s.author, s.year, s.direction, s.effect, s.unit)).collect::<Vec<_>>());
        }
    }
}
