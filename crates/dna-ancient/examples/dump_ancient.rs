//! Developer tool for the ancient populations section.
//!
//! * `prepare <data dir> <dir with v66.p1_1240K.{anno,ind,snp,geno}> [folder with liftover_grch36]`:
//!   import an AADR release (or a subset of it, see `tools/dev/aadr_subset.py`) into a data
//!   folder, copying the genotype file first, and connect the GRCh36 chain.
//! * `dump <data dir> <dna file> <lang> <out dir> [imputed]`: write the report as JSON (for
//!   interface tests) and print a summary.
//! * `validate <data dir> <genetic id>...`: run the analysis on AADR people themselves (their
//!   genotypes as a file; one-read people as homozygous) and print their shares and closest
//!   groups, to compare with what the papers give.
use dna_ancient::{analyse, AncientReport};
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};
use dna_db::aadr::{genotype, Aadr};
use dna_db::Store;
use std::path::Path;

fn summary(r: &AncientReport) {
    if let Some(c) = &r.components {
        let s: Vec<String> = c.parts.iter().map(|p| format!("{} {:.1} ± {:.1}", p.key, p.share * 100.0, p.se.unwrap_or(f64::NAN) * 100.0)).collect();
        eprintln!("  model: {} ({} positions, {:?})", s.join(", "), c.snps, c.reliability);
    }
    let n: usize = std::env::var("SHOW_GROUPS").ok().and_then(|x| x.parse().ok()).unwrap_or(8);
    for g in r.groups.iter().take(n) {
        eprintln!("  group {:>4} {:<45} {:<14} {:.3} ({} people, {} positions, {:?})", g.rank, g.group_id, g.period, g.distance, g.people, g.snps, g.reliability);
    }
    for p in r.individuals.iter().take(5) {
        eprintln!("  person {:>4} {:<16} {:<40} {:.3} ({} positions, {:?})", p.rank, p.genetic_id, p.group_id, p.distance, p.snps, p.reliability);
    }
    eprintln!("  coverage {:?}", r.coverage);
}

fn code(b: u8) -> Allele {
    match b {
        0 => Allele::A,
        1 => Allele::C,
        2 => Allele::G,
        _ => Allele::T,
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = Store::new(&a[2]).unwrap();
    match a[1].as_str() {
        "prepare" => {
            let src = Path::new(&a[3]);
            let tmp = store.root().join("downloads");
            let parts: Vec<_> = ["anno", "ind", "snp", "geno"]
                .iter()
                .map(|x| {
                    let to = tmp.join(format!("aadr.{x}"));
                    std::fs::copy(src.join(format!("v66.p1_1240K.{x}")), &to).unwrap();
                    to
                })
                .collect();
            let t = std::time::Instant::now();
            let info = dna_db::import::import(&store, dna_db::catalog::source("aadr").unwrap(), &parts, "v66.p1", &mut |_| {}, &|| false).unwrap();
            eprintln!("imported {} people in {:.1}s", info.rows, t.elapsed().as_secs_f64());
            if let Some(lift) = a.get(4) {
                store.connect("liftover_grch36", Path::new(lift)).unwrap();
            }
        }
        "dump" => {
            let g = Genome::open(Path::new(&a[3])).unwrap();
            let g = if a.get(6).map(String::as_str) == Some("imputed") {
                let opt = dna_impute::Options { keep_reference_at: std::sync::Arc::new(dna_ancient::imputation_sites(&store).into_iter().collect()), ..Default::default() };
                let t = std::time::Instant::now();
                let (gi, st) = dna_impute::impute(&g, &store, &opt, &|_, _| {}, &|| false).unwrap();
                eprintln!("imputation {:?} in {:.1}s", st, t.elapsed().as_secs_f64());
                gi
            } else {
                g
            };
            let t = std::time::Instant::now();
            let r = analyse(&g, &store, &|| false).unwrap();
            eprintln!("analysis in {:.1}s", t.elapsed().as_secs_f64());
            summary(&r);
            let _ = a[4].as_str();
            let out = Path::new(&a[5]);
            std::fs::create_dir_all(out).unwrap();
            std::fs::write(out.join("ancient.json"), serde_json::to_vec(&r).unwrap()).unwrap();
        }
        "validate" => {
            let aadr = Aadr::open(&store, "aadr").unwrap().expect("AADR not installed");
            // Only the positions a chip reads (CHIP_MASK=<dna file>), to check chips.
            let mask: Option<std::collections::HashSet<u32>> = std::env::var("CHIP_MASK").ok().map(|f| {
                let g = Genome::open(Path::new(&f)).unwrap();
                dna_ancient::calls::Calls::new(&g, &aadr, &store).unwrap().list.iter().map(|c| c.snp).collect()
            });
            for id in &a[3..] {
                let s = aadr.samples.iter().find(|s| &s.genetic_id == id).expect("no such person").clone();
                let rec = std::sync::Mutex::new(Vec::new());
                aadr.scan(&[s.idx], 1, &|_, r| *rec.lock().unwrap() = r.to_vec(), &|| false).unwrap();
                let rec = rec.into_inner().unwrap();
                let variants: Vec<Variant> = aadr
                    .snps
                    .iter()
                    .enumerate()
                    .filter(|(j, p)| (1..=22).contains(&p.chrom) && p.a1 < 4 && p.a2 < 4 && genotype(&rec, *j) < 3)
                    .filter(|(j, _)| mask.as_ref().is_none_or(|m| m.contains(&(*j as u32))))
                    .map(|(j, p)| {
                        let v = genotype(&rec, j);
                        let (x, y) = match v {
                            2 => (p.a1, p.a1),
                            1 => (p.a1, p.a2),
                            _ => (p.a2, p.a2),
                        };
                        Variant { chrom: Chrom::autosome(p.chrom).unwrap(), pos: p.pos, rsid: None, reference: None, genotype: Genotype::Diploid(code(x), code(y)), imputed: None }
                    })
                    .collect();
                let g = Genome::from_variants(Format::Vcf, Build::GRCh37, Sex::Unknown, variants);
                eprintln!("{id} ({}, {} positions):", s.group_id, g.variants.len());
                let r = analyse(&g, &store, &|| false).unwrap();
                summary(&r);
                if let Ok(dir) = std::env::var("DUMP_DIR") {
                    std::fs::write(Path::new(&dir).join(format!("ancient-{id}.json")), serde_json::to_vec(&r).unwrap()).unwrap();
                }
            }
        }
        "pcs" => {
            // Mean of the first components per group, and a file placed among them.
            let aadr = Aadr::open(&store, "aadr").unwrap().unwrap();
            let (pca, coords) = aadr.pca().unwrap();
            let mut by: std::collections::BTreeMap<&str, (usize, [f64; 6])> = Default::default();
            for s in &aadr.samples {
                let c = &coords[s.idx as usize];
                if c.positions < 2000 {
                    continue;
                }
                let e = by.entry(s.group_id.as_str()).or_insert((0, [0.0; 6]));
                e.0 += 1;
                for k in 0..6 {
                    e.1[k] += c.pc[k] as f64;
                }
            }
            for g in &a[4..] {
                if let Some((n, s)) = by.get(g.as_str()) {
                    eprintln!("{g:<40} {n:>3} {:?}", s.map(|x| (x / *n as f64 * 10.0).round() / 10.0));
                }
            }
            let g = Genome::open(Path::new(&a[3])).unwrap();
            let calls = dna_ancient::calls::Calls::new(&g, &aadr, &store).unwrap();
            let you = pca.place(calls.list.iter().map(|c| (c.snp as usize, c.copies)));
            eprintln!("file {:?}", you.pc.iter().take(6).map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>());
        }
        _ => eprintln!("prepare | dump | validate | pcs"),
    }
}
