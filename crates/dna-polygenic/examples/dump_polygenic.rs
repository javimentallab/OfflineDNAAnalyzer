//! Developer tool: write the polygenic report as JSON (for interface tests) and a summary.
//! cargo run --release -p dna-polygenic --example dump_polygenic -- <data dir> <dna file> <lang> <out dir> [imputed]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    // The file summary and the databases, as the interface receives them (for shots.mjs).
    let out = std::path::Path::new(&a[4]);
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id)}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
    let imputed = a.get(5).map(String::as_str) == Some("imputed");
    let g = if imputed {
        let t = std::time::Instant::now();
        // The same positions kept as the program's shared imputation (`imputation_sites`).
        let mut keep = dna_traits::imputation_sites(&store);
        keep.extend(dna_polygenic::score_positions(&store).unwrap().iter());
        let opt = dna_impute::Options { keep_reference_at: std::sync::Arc::new(keep), ..Default::default() };
        let (gi, st) = dna_impute::impute(&g, &store, &opt, &|_, _| {}, &|| false).unwrap();
        eprintln!("imputation {:?} in {:.1}s", st, t.elapsed().as_secs_f64());
        gi
    } else {
        g
    };
    let t = std::time::Instant::now();
    let r = dna_polygenic::analyse(&g, &store, &a[3]).unwrap();
    eprintln!("analysis in {:.1}s; closest {} ({} sites)", t.elapsed().as_secs_f64(), r.closest, r.ancestry_sites);
    eprintln!("  mixed {} ({} positions, {} chromosomes)", r.ancestry.mixed, r.ancestry.sites, r.ancestry.chromosomes);
    for p in &r.ancestry.components {
        eprintln!("  {} {:5.1} % ± {:.1} ({:.1}-{:.1})", p.code, 100.0 * p.share, 100.0 * p.se, 100.0 * p.low, 100.0 * p.high);
    }
    for s in &r.scores {
        eprintln!(
            "{} {:<28} pct {:5.1} z {:+.2} r {:.3} | variants {} usable {} panel {} read {} deduced {} | {:?} {:?}",
            s.id,
            s.trait_key,
            s.percentile,
            s.z,
            s.agreement,
            s.variants,
            s.usable,
            s.in_panel,
            s.read,
            s.deduced,
            s.reliability,
            s.reasons.iter().map(|x| x.code).collect::<Vec<_>>()
        );
    }
    let name = if imputed { format!("polygenic-imputed-{}.json", a[3]) } else { format!("polygenic-{}.json", a[3]) };
    std::fs::write(std::path::Path::new(&a[4]).join(name), serde_json::to_vec(&r).unwrap()).unwrap();
}
