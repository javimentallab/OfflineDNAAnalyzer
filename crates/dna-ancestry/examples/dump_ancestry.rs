//! Developer tool: write the ancestry report as JSON (for interface tests) and a summary.
//! cargo run --release -p dna-ancestry --example dump_ancestry -- <data dir> <dna file> <lang> <out dir>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let out = std::path::Path::new(&a[4]);
    std::fs::create_dir_all(out).unwrap();
    // The file summary and the databases, as the interface receives them (for the shots).
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id)}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
    let t = std::time::Instant::now();
    let r = dna_ancestry::analyse(&g, &store, &a[3]).unwrap();
    eprintln!("analysis in {:.1}s", t.elapsed().as_secs_f64());
    for x in &r.references {
        eprintln!("== {} ({} positions, {} deduced, {} chromosomes, {} people)", x.id, x.sites, x.deduced_sites, x.chromosomes, x.people);
        let mut comps: Vec<_> = x.components.iter().filter(|c| c.share > 0.0).collect();
        comps.sort_by(|a, b| b.share.total_cmp(&a.share));
        for c in comps {
            eprintln!("  {:<22} {:5.1} % ± {:4.1} ({:5.1}-{:5.1}) {:?} {:?}", c.code, 100.0 * c.share, 100.0 * c.se, 100.0 * c.low, 100.0 * c.high, c.reliability, c.reasons);
        }
        for p in x.populations.iter().take(8) {
            eprintln!("  #{:<2} {:<16} {:6.2} ({} people) {:?}", p.rank, p.code, p.distance, p.samples, p.reliability);
        }
    }
    std::fs::write(out.join(format!("ancestry-{}.json", a[3])), serde_json::to_vec(&r).unwrap()).unwrap();
}
