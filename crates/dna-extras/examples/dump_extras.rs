//! Developer tool: write the Extras report as JSON (for interface tests and screenshots).
//! cargo run --release -p dna-extras --example dump_extras -- <data dir> <dna file> <lang> <out dir> [normal|imputed] [relative file]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let t = std::time::Instant::now();
    let imputed = if a.get(5).map(String::as_str) == Some("imputed") {
        let (gi, st) = dna_impute::impute(&g, &store, &dna_impute::Options::default(), &|_, _| {}, &|| false).unwrap();
        eprintln!("imputation {:?} in {:.1}s", st, t.elapsed().as_secs_f64());
        Some(gi)
    } else {
        None
    };
    let t = std::time::Instant::now();
    let mut r = dna_extras::analyse(&g, imputed.as_ref(), &store, &a[3]).unwrap();
    eprintln!("analysis in {:.1}s", t.elapsed().as_secs_f64());
    if let Some(rel) = a.get(6) {
        let t = std::time::Instant::now();
        let other = dna_core::Genome::open(std::path::Path::new(rel)).unwrap();
        r.kinship = Some(dna_extras::compare(&g, &other, &store).unwrap());
        eprintln!("kinship in {:.1}s", t.elapsed().as_secs_f64());
    }
    let out = std::path::Path::new(&a[4]);
    std::fs::create_dir_all(out).unwrap();
    let suffix = if imputed.is_some() { "-imputed" } else { "" };
    std::fs::write(out.join(format!("extras-{}{suffix}.json", a[3])), serde_json::to_vec(&r).unwrap()).unwrap();
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id), "background": null}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
    // Short summary on screen.
    let roh = &r.roh;
    eprintln!(
        "ROH: {} tracts, {:.1} cM total, F_ROH {:.4}, F_long {:.4}, longest {:.1} cM, estimate {:?} ({:?}), lod {}",
        roh.tracts.len(),
        roh.total_cm,
        roh.froh,
        roh.f_long,
        roh.longest_cm,
        roh.estimate,
        roh.estimate_reliability,
        roh.lod_available
    );
    for t in roh.tracts.iter().take(8) {
        eprintln!("  chr{} {}-{} {:.2} cM {:.2} Mb {} markers {} hets lod {:?} {:?} {:?}", t.chrom, t.start, t.end, t.length_cm, t.length_mb, t.markers, t.hets, t.lod.map(|x| x.round()), t.reliability, t.reasons);
    }
    let s = &r.sex;
    eprintln!("Sex: X {} called, het {:.4}; Y {}/{} ({:.3}); autosomal het {:.3}; {:?}", s.x_called, s.x_het_rate, s.y_called, s.y_total, s.y_rate, s.autosomal_het_rate, s.findings.iter().map(|f| (f.kind, f.reliability)).collect::<Vec<_>>());
    let c = &r.clinvar;
    eprintln!("ClinVar: available {} {} -> {}, {} before, {} after, {} changes", c.available, c.previous_version, c.current_version, c.before_count, c.after_count, c.changes.len());
    if let Some(k) = &r.kinship {
        eprintln!(
            "Kinship: {} markers, {} discordant, phi {:.4}, ibs0 {:.4}, total {:.0} cM in {}, longest {:.1}, full {:.0} cM -> {:?} {:?} ({:?}) {:?}",
            k.markers, k.discordant, k.kinship, k.ibs0, k.total_cm, k.count, k.longest_cm, k.full_cm, k.relationship, k.alternatives, k.reliability, k.reasons
        );
    }
    eprintln!("Imputation: {:?}", (r.imputation.done, r.imputation.read, r.imputation.deduced, r.imputation.good, r.imputation.fair, r.imputation.poor));
}
