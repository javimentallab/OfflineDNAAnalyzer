//! Developer tool: analyse a DNA file and print the haplogroups report as JSON.
//! cargo run --release -p dna-haplo --example dump_haplo -- <data dir> <DNA file> [language] [lift37] > report.json
//! `lift37` first moves a GRCh36 file to GRCh37 with the installed chain, to try the path of
//! the usual GRCh37 files (GRCh37 -> GRCh38 for the Y).
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let mut g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    if a.get(4).map(|s| s.as_str()) == Some("lift37") {
        let c = store.open("liftover_grch36").unwrap().expect("liftover_grch36 not installed");
        let l = dna_db::liftover::Liftover::load(&c).unwrap();
        let vs: Vec<dna_core::Variant> = g
            .variants
            .iter()
            .filter_map(|v| {
                let mut v = v.clone();
                if v.chrom != dna_core::Chrom::MT {
                    let (c, p) = l.map(v.chrom.index(), v.pos)?;
                    if c != v.chrom.index() {
                        return None;
                    }
                    v.pos = p;
                }
                Some(v)
            })
            .collect();
        g = dna_core::Genome::from_variants(g.format, dna_core::Build::GRCh37, g.sex, vs);
    }
    let t = std::time::Instant::now();
    let r = dna_haplo::analyse(&g, &store, a.get(3).map(|s| s.as_str()).unwrap_or("es")).unwrap();
    eprintln!(
        "{:.2} s; mt {} ({:?}, {}, {}+/{}-), Y {} {} ({:?}, {}, {}+/{}-)",
        t.elapsed().as_secs_f64(),
        r.mt.haplogroup,
        r.mt.reliability,
        r.mt.stop,
        r.mt.path_for,
        r.mt.path_against,
        r.y.status,
        r.y.haplogroup,
        r.y.reliability,
        r.y.stop,
        r.y.path_for,
        r.y.path_against
    );
    println!("{}", serde_json::to_string_pretty(&r).unwrap());
}
