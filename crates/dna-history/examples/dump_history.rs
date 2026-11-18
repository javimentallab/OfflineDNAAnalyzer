//! Developer tool: the "Your traits in history" report as JSON (interface tests and
//! screenshots).
//! cargo run -p dna-history --example dump_history -- <new data dir> <dna file> <lang> <out dir> <aadr subset dir | -> [bases dir ...]
//! `aadr subset dir`: an AADR subset in the AADR formats (`tools/history/aadr_subset.py`),
//! imported into the new data dir; `-` to take the AADR from a bases dir instead.
//! `bases dir`: folders of processed databases (e.g. the default `bases` folder and the one
//! chosen for the big ones). The AADR, 1000 Genomes, the imputation panel, HGDP, SGDP and the
//! RefSeq genes found there are CONNECTED (read where they are, never copied or changed).
use dna_db::Store;
use std::path::Path;

const CONNECT: [&str; 6] = ["aadr", "thousand_genomes", "imputation_panel", "hgdp", "sgdp", "genes_grch37"];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = Store::new(&a[1]).unwrap();
    for dir in a.iter().skip(6).map(Path::new) {
        for id in CONNECT {
            if !store.is_current(id) && store.connect(id, dir).is_ok() {
                eprintln!("{id}: connected from {}", dir.display());
            }
        }
    }
    if !store.is_current("aadr") && a[5] != "-" {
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
        // The importer of "Ancient populations" (it marks the base as installed).
        let src = dna_db::catalog::source("aadr").unwrap();
        dna_db::import::import(&store, src, &parts, "v66.p1 (subset)", &mut |_| {}, &|| false).unwrap();
    }
    let g = dna_core::Genome::open(Path::new(&a[2])).unwrap();
    let t = std::time::Instant::now();
    let r = dna_history::analyse(&g, &store, &a[3]).unwrap();
    eprintln!("history in {:.2}s", t.elapsed().as_secs_f64());
    let out = Path::new(&a[4]);
    std::fs::create_dir_all(out).unwrap();
    let json = serde_json::to_vec(&r).unwrap();
    eprintln!("report: {} KB, {} places", json.len() / 1024, r.places.len());
    std::fs::write(out.join(format!("history-{}.json", a[3])), json).unwrap();
    std::fs::write(out.join("summary.json"), serde_json::to_vec(&g.summary()).unwrap()).unwrap();
    let bases: Vec<serde_json::Value> = store
        .list()
        .into_iter()
        .map(|(s, i)| serde_json::json!({"source": s, "installed": i, "busy": false, "current": store.is_current(s.id), "folder": store.base_dir(s.id).display().to_string(), "own_folder": store.has_own_folder(s.id), "background": null}))
        .collect();
    std::fs::write(out.join("bases.json"), serde_json::to_vec(&bases).unwrap()).unwrap();
    println!("AADR people: {}; unread: {:?}", r.aadr_samples, r.unread);
    let show = std::env::var("REGIONS").unwrap_or_else(|_| "south_asia,iberia,world".into());
    for v in &r.variants {
        let a = v.aadr.as_ref().unwrap();
        println!("{} {} {} copies={} study={:?} found={}", v.id, v.gene, v.genotype, v.copies, v.study_reliability, a.found);
        for reg in show.split(',') {
            let cells: Vec<String> = a.cells.iter().filter(|c| c.region == reg).map(|c| format!("{}:{:.2}({})", c.epoch, c.freq, c.n)).collect();
            let s = a.region(reg);
            let today = v.today.as_ref().and_then(|t| t.by_region.iter().find(|x| x.region == reg)).map(|x| format!("{:.2} {} {:?}", x.freq, x.source, x.people));
            println!(
                "   {reg}: {:?} {:?} first={:?} common_from={:?} today={:?}\n      {}",
                s.map(|s| s.reliability),
                s.map(|s| &s.reasons),
                s.and_then(|s| s.first.as_ref()).map(|c| (&c.id, &c.group, c.year)),
                s.and_then(|s| s.common_from.as_ref()),
                today,
                cells.join(" ")
            );
        }
    }
}
