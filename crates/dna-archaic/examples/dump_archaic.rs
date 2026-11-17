//! Developer tool: write the Neanderthal and Denisovan report as JSON (for interface tests)
//! and print a summary.
//! cargo run --release -p dna-archaic --example dump_archaic -- <data dir> <dna file> <lang> <out dir> [imputed]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let imputed = a.get(5).map(String::as_str) == Some("imputed");
    let g = if imputed {
        let t = std::time::Instant::now();
        let (gi, st) = dna_impute::impute(&g, &store, &dna_impute::Options::default(), &|_, _| {}, &|| false).unwrap();
        eprintln!("imputation {:?} in {:.1}s", st, t.elapsed().as_secs_f64());
        gi
    } else {
        g
    };
    let t = std::time::Instant::now();
    let r = dna_archaic::analyse(&g, &store, &a[3]).unwrap();
    eprintln!("analysis in {:.1}s", t.elapsed().as_secs_f64());
    for e in &r.estimates {
        eprintln!(
            "{:?}: {:.3} % ± {:.3} ({} sites read, {} imputed, {} copies, covered {:.1} %) {:?} {:?}",
            e.class, e.percent, e.se, e.sites_read, e.sites_imputed, e.archaic_copies, e.covered_percent, e.reliability, e.reasons
        );
    }
    if let Some(rf) = &r.reference {
        eprintln!("reference {} sites {:?} percentile {:?}", rf.source, rf.sites, rf.percentile_neanderthal);
        for p in &rf.pops {
            eprintln!("  {} {} N {:.3} [{:.3}-{:.3}]  D {:.4}", p.pop, p.n, p.neanderthal.p50, p.neanderthal.p10, p.neanderthal.p90, p.denisovan.p50);
        }
    }
    let count = |rel| r.regions.iter().filter(|x| x.reliability == rel).count();
    eprintln!(
        "regions carried {} (good {}, fair {}, poor {}); coverage {:?}",
        r.regions.len(),
        count(dna_archaic::Reliability::Good),
        count(dna_archaic::Reliability::Fair),
        count(dna_archaic::Reliability::Poor),
        r.coverage
    );
    for e in &r.effects {
        eprintln!("effect {} copies {:?} {:?} {}", e.id, e.copies, e.reliability, e.title);
    }
    eprintln!("vindija {} regions, {}/{} matched; denisova {} regions, {}/{}", r.vindija.regions.len(), r.vindija.matched, r.vindija.compared, r.denisova.regions.len(), r.denisova.matched, r.denisova.compared);
    eprintln!("frequencies {} items, genes {}", r.frequencies.len(), r.genes.len());
    let out = std::path::Path::new(&a[4]);
    let name = if imputed { format!("archaic-imputed-{}.json", a[3]) } else { format!("archaic-{}.json", a[3]) };
    std::fs::write(out.join(name), serde_json::to_vec(&r).unwrap()).unwrap();
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id)}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
}
