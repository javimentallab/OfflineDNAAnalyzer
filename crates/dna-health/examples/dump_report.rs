//! Developer tool: write the health report and file summary as JSON (for interface tests).
//! cargo run -p dna-health --example dump_report -- <data dir> <dna file> <lang> <out dir>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    // Optional fifth argument "imputed": analyse with imputation.
    let g = if a.get(5).map(String::as_str) == Some("imputed") {
        let t = std::time::Instant::now();
        let (gi, st) = dna_impute::impute(&g, &store, &dna_impute::Options::default(), &|_, _| {}, &|| false).unwrap();
        eprintln!("imputation {:?} in {:.1}s", st, t.elapsed().as_secs_f64());
        gi
    } else {
        g
    };
    let r = dna_health::analyse(&g, &store, &a[3]).unwrap();
    let drugs = dna_health::drugs::analyse_drugs(&g, &store, &a[3]).unwrap();
    std::fs::write(std::path::Path::new(&a[4]).join(format!("drugs-{}.json", a[3])), serde_json::to_vec(&drugs).unwrap()).unwrap();
    let out = std::path::Path::new(&a[4]);
    std::fs::write(out.join(format!("health-{}.json", a[3])), serde_json::to_vec(&r).unwrap()).unwrap();
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id)}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
}
