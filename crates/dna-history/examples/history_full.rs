//! Developer tool: "Your traits in history" (and "Ancient populations") with the installed
//! databases as the program uses them, with and without imputation, timing each step.
//!
//! cargo run --release -p dna-history --example history_full -- <new data dir> <dna file> <lang> <out dir> <normal|imputed|both> [ancient] -- <bases dir> [bases dir ...]
//!
//! `bases dir`: folders of processed databases (the default `bases` folder and the one chosen
//! for the big ones). Every database found there is CONNECTED to the new data dir: read where
//! it is (SQLite read-only, files only opened for reading), never copied or changed. Only the
//! manifest of the new data dir is written.
//! With `ancient`, "Ancient populations" is analysed too on the same genome.
//! The imputation is the one shared by every section in the program (`src-tauri`
//! `imputed_genome`): the deduced reference genotypes are kept at the positions of traits,
//! history, polygenic scores and the AADR.
use dna_db::Store;
use std::path::Path;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sep = a.iter().position(|x| x == "--").expect("-- before the bases dirs");
    let (data, file, lang, out, mode) = (&a[1], &a[2], &a[3], Path::new(&a[4]), a[5].as_str());
    let with_ancient = a[6..sep].iter().any(|x| x == "ancient");
    let store = Store::new(data).unwrap();
    for dir in a[sep + 1..].iter().map(Path::new) {
        for s in dna_db::catalog::SOURCES {
            if !store.is_current(s.id) && store.connect(s.id, dir).is_ok() {
                eprintln!("{}: connected from {}", s.id, dir.display());
            }
        }
    }
    std::fs::create_dir_all(out).unwrap();
    let t = Instant::now();
    let g = dna_core::Genome::open(Path::new(file)).unwrap();
    eprintln!("[time] open file: {:.2}s ({} variants)", t.elapsed().as_secs_f64(), g.variants.len());

    if mode == "normal" || mode == "both" {
        run(&g, &store, lang, out, "normal", with_ancient);
    }
    if mode == "imputed" || mode == "both" {
        let t = Instant::now();
        let mut keep = dna_traits::imputation_sites(&store);
        keep.extend(dna_history::imputation_sites());
        if let Ok(scores) = dna_polygenic::score_positions(&store) {
            keep.extend(scores.iter());
        }
        keep.extend(dna_ancient::imputation_sites(&store));
        eprintln!("[time] positions to keep: {:.2}s ({} positions)", t.elapsed().as_secs_f64(), keep.len());
        let t = Instant::now();
        let opt = dna_impute::Options { keep_reference_at: std::sync::Arc::new(keep), ..Default::default() };
        let (imp, stats) = dna_impute::impute(&g, &store, &opt, &|done, total| eprint!("\r  imputing {done}/{total}  "), &|| false).unwrap();
        eprintln!("\n[time] imputation: {:.1}s ({} variants, {} deduced; {stats:?})", t.elapsed().as_secs_f64(), imp.variants.len(), imp.imputed_count());
        run(&imp, &store, lang, out, "imputed", with_ancient);
    }
}

fn run(g: &dna_core::Genome, store: &Store, lang: &str, out: &Path, tag: &str, with_ancient: bool) {
    let t = Instant::now();
    let r = dna_history::analyse(g, store, lang).unwrap();
    let secs = t.elapsed().as_secs_f64();
    let json = serde_json::to_vec(&r).unwrap();
    eprintln!("[time] history {tag}: {secs:.2}s; report {} KB; AADR people {}; {} variants read, {} unread", json.len() / 1024, r.aadr_samples, r.variants.len(), r.unread.len());
    std::fs::write(out.join(format!("history-{tag}-{lang}.json")), json).unwrap();
    for v in &r.variants {
        let a = v.aadr.as_ref().unwrap();
        let w = a.region(dna_history::ancient::WORLD).unwrap();
        println!(
            "{tag} {:<22} {} copies={} imputed={} study={:?} found={} world n={} {:?} first={:?} confirmed={:?}",
            v.id,
            v.genotype,
            v.copies,
            v.imputed,
            v.study_reliability,
            a.found,
            w.n,
            w.reliability,
            w.first.as_ref().map(|c| (&c.id, &c.group, c.year)),
            w.first_confirmed.as_ref().map(|c| (&c.id, &c.group, c.year, c.snps, w.first_carriers)),
        );
    }
    if with_ancient {
        let t = Instant::now();
        let r = dna_ancient::analyse(g, store, &|| false).unwrap();
        let json = serde_json::to_vec(&r).unwrap();
        eprintln!("[time] ancient {tag}: {:.2}s; report {} KB; {} models, {} groups, {} people", t.elapsed().as_secs_f64(), json.len() / 1024, r.models.len(), r.groups.len(), r.individuals.len());
        std::fs::write(out.join(format!("ancient-{tag}.json")), json).unwrap();
    }
}
