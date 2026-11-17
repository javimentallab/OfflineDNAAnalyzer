//! Developer tool: the "Your traits in history" report as JSON (interface tests and
//! screenshots), with an AADR subset in the AADR formats (`tools/history/aadr_subset.py`).
//! cargo run -p dna-history --example dump_history -- <new data dir> <dna file> <lang> <out dir> <aadr subset dir> [bases dir]
//! `bases dir`: a folder of processed databases to borrow 1000 Genomes (connected, not
//! copied) and the RefSeq genes (copied) from.
use dna_db::{Installed, Store};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = Store::new(&a[1]).unwrap();
    if !store.is_current("aadr") {
        let sub = Path::new(&a[5]);
        let tmp = Path::new(&a[1]).join("downloads");
        let parts: Vec<_> = ["subset.anno", "subset.ind", "subset.snp", "subset.geno"]
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let p = tmp.join(format!("aadr.{i}.download"));
                std::fs::copy(sub.join(f), &p).unwrap();
                p
            })
            .collect();
        let db = store.db_path("aadr");
        let mut conn = rusqlite_open(&db);
        let rows = dna_db::aadr::import(&mut conn, &parts, &db, &mut |_| {}, &|| false).unwrap();
        drop(conn);
        let info = Installed { version: "v66.p1 (subset)".into(), installed_at: dna_db::import::today(), disk_bytes: std::fs::metadata(&db).unwrap().len(), rows, schema: 1 };
        store.mark_installed("aadr", info).unwrap();
    }
    if let Some(bases) = a.get(6).map(Path::new) {
        if !store.is_current("thousand_genomes") {
            let _ = store.connect("thousand_genomes", bases);
        }
        if !store.is_current("genes_grch37") && bases.join("genes_grch37.sqlite").exists() {
            std::fs::copy(bases.join("genes_grch37.sqlite"), store.db_path("genes_grch37")).unwrap();
            let info = Installed { version: "test".into(), installed_at: dna_db::import::today(), disk_bytes: 1, rows: 1, schema: 1 };
            store.mark_installed("genes_grch37", info).unwrap();
        }
    }
    let g = dna_core::Genome::open(Path::new(&a[2])).unwrap();
    let t = std::time::Instant::now();
    let r = dna_history::analyse(&g, &store, &a[3]).unwrap();
    eprintln!("history in {:.2}s", t.elapsed().as_secs_f64());
    let out = Path::new(&a[4]);
    std::fs::create_dir_all(out).unwrap();
    std::fs::write(out.join(format!("history-{}.json", a[3])), serde_json::to_vec(&r).unwrap()).unwrap();
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id), "background": null}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
    println!("AADR people: {}; unread: {:?}", r.aadr_samples, r.unread);
    for v in &r.variants {
        let a = v.aadr.as_ref().unwrap();
        let iberia: Vec<String> = a.cells.iter().filter(|c| c.region == "iberia").map(|c| format!("{}:{:.2}({})", c.epoch, c.freq, c.n)).collect();
        println!(
            "{} {} {} copies={} study={:?} aadr={:?} {:?} first={:?} common_from={:?}\n   {}",
            v.id,
            v.gene,
            v.genotype,
            v.copies,
            v.study_reliability,
            v.aadr_reliability,
            v.aadr_reasons,
            a.first_iberia.as_ref().map(|c| (&c.id, &c.group, c.year)),
            a.common_from,
            iberia.join(" ")
        );
        if let Some(t) = &v.today {
            println!("   today {:?} {:?}", t.continents, t.populations);
        }
    }
}

fn rusqlite_open(p: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open(p).unwrap()
}
