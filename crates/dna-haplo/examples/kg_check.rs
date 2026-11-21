//! Developer tool for the base `kg_haplogroups`: how the 1000 Genomes people are placed on
//! the trees, and what a few haplogroups give.
//! cargo run --release -p dna-haplo --example kg_check -- <data dir> [mt hg] [Y hg] [mt main branch] [Y main branch]
//! The data dir must have PhyloTree, YFull and `kg_haplogroups` installed.
use dna_haplo::{kg, mt::MtTree, y::YTree, TreeResult};
use std::collections::BTreeMap;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let pt = store.open("phylotree").unwrap().expect("phylotree");
    let mt_tree = MtTree::load(&pt).unwrap();
    // KG_PARTS=<folder with the four downloaded files>: install the base from copies of them.
    if let Ok(dir) = std::env::var("KG_PARTS") {
        let names = ["1000Y.sample_level_haplogroup_calls.ver5.txt", "chrMT_sequences_2534.20160505.fasta.gz", "rCRS.fasta.gz", "integrated_call_samples_v3.20130502.ALL.panel"];
        let parts: Vec<std::path::PathBuf> = (0..4)
            .map(|i| {
                let to = store.download_part_path(kg::BASE, i);
                std::fs::copy(std::path::Path::new(&dir).join(names[i]), &to).unwrap();
                to
            })
            .collect();
        let t = std::time::Instant::now();
        let info = dna_db::import::import(&store, &dna_db::kg_haplo::SOURCE, &parts, "2016-01-14", &mut |_| {}, &|| false).unwrap();
        eprintln!("installed: {} rows, {} bytes, {:.2} s", info.rows, info.disk_bytes, t.elapsed().as_secs_f64());
    }
    let kgc = store.open(kg::BASE).unwrap().expect("kg_haplogroups");
    let yf = store.open("yfull_ytree").unwrap().expect("yfull_ytree");
    let yt = YTree::load(&yf).unwrap();

    let t = std::time::Instant::now();
    let mt = kg::place_mt(&kgc, &mt_tree).unwrap();
    eprintln!("mt: {} people classified in {:.2} s", mt.len(), t.elapsed().as_secs_f64());
    let mut top: BTreeMap<String, u32> = BTreeMap::new();
    for p in &mt {
        let n = mt_tree.names[mt_tree.named(p.node.unwrap()) as usize].clone();
        let major: String = n.chars().take(1).collect();
        *top.entry(major).or_default() += 1;
    }
    eprintln!("mt letters: {top:?}");

    let t = std::time::Instant::now();
    let y = kg::place_y(&kgc, &yf, &yt).unwrap();
    let coarse = y.iter().filter(|p| p.coarse && p.node.is_some()).count();
    let none = y.iter().filter(|p| p.node.is_none()).count();
    eprintln!("Y: {} men placed in {:.2} s; {coarse} only by letter, {none} not placed", y.len(), t.elapsed().as_secs_f64());
    for p in y.iter().filter(|p| p.coarse || p.node.is_none()).take(5) {
        eprintln!("  {} {} -> {:?}", p.pop, p.isogg, p.node.map(|n| yt.names[n as usize].clone()));
    }

    let mut mres = TreeResult::empty("ok");
    mres.haplogroup = a.get(2).cloned().unwrap_or_else(|| "H1".into());
    mres.major = a.get(4).cloned().unwrap_or_else(|| "H".into());
    let mut yres = TreeResult::empty("ok");
    yres.haplogroup = a.get(3).cloned().unwrap_or_else(|| "R-DF27".into());
    yres.major = a.get(5).cloned().unwrap_or_else(|| "R-M269".into());
    for round in ["first", "cached"] {
        let t = std::time::Instant::now();
        kg::analyse(&store, &mt_tree, &mres, &yres).unwrap();
        eprintln!("analyse ({round}): {:.3} s", t.elapsed().as_secs_f64());
    }
    let r = kg::analyse(&store, &mt_tree, &mres, &yres).unwrap();
    for line in [&r.mt, &r.y] {
        eprintln!(
            "{} ({}): near {} major {}; same {} near {} major {} of {} people",
            line.haplogroup, line.status, line.near, line.major, line.same, line.near_count, line.major_count, line.people
        );
    }
    for i in r.items.iter().take(12) {
        let b: Vec<String> = i.branches.iter().map(|c| format!("{} ({})", c.name, c.count)).collect();
        eprintln!("  {} {} {:5} {}/{} {}", i.kind, i.pop, i.level, i.carriers, i.total, b.join(", "));
    }
}
