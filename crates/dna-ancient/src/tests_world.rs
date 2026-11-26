//! The world models on the real AADR (opened read-only), for a public genome and for AADR
//! people. Ignored by default; run with
//! `DNA_AADR_DIR=<folder aadr.dataset> DNA_SAMPLE=<file> [DNA_CHAIN36=<hg18ToHg19.over.chain.gz>]
//! cargo test -p dna-ancient --release -- --ignored --nocapture world_on_the_real_aadr`
//! and `DNA_PEOPLE=HG00124,HG01631 … world_of_aadr_people` (individual IDs without `.SG`;
//! with `DNA_SAMPLE`, only the positions that file reads, as a chip would).
use super::*;
use dna_core::Genome;
use std::path::Path;

fn shares(parts: &[peoples::PeopleShare]) -> String {
    parts.iter().map(|p| format!("{} {:.0}±{:.0}", p.key, p.share * 100.0, p.se.unwrap_or(f64::NAN) * 100.0)).collect::<Vec<_>>().join(", ")
}

/// Print the world and regional results for some calls.
fn show(title: &str, aadr: &Aadr, calls: &Calls, exclude: Option<&str>, region: Option<&str>) {
    let t0 = std::time::Instant::now();
    let counted = count(aadr, calls, exclude, &|| false).unwrap();
    let t1 = t0.elapsed();
    let models = fit_models(aadr, calls, &counted);
    let regional = fit_peoples(aadr, calls, &counted, &|| false);
    let t2 = t0.elapsed();
    let (world, wpeoples) = fit_world(aadr, calls, &counted, &|| false).unwrap();
    let t3 = t0.elapsed();
    eprintln!(
        "== {title}: {} positions, region {:?}; reading {:.1} s, published models + areas {:.1} s, WORLD {:.1} s",
        calls.list.len(),
        region,
        t1.as_secs_f64(),
        (t2 - t1).as_secs_f64(),
        (t3 - t2).as_secs_f64()
    );
    let w = &world.model;
    eprintln!(
        "  WORLD MODEL  STAGE {} p={:.3e} {:?} tried {} fitting {} snps {} blocks {}\n    {}\n    candidates {:?}\n    reasons {:?}",
        world.stage,
        w.p_value.unwrap_or(f64::NAN),
        w.reliability,
        world.tried,
        world.fitting,
        w.snps,
        w.blocks,
        w.parts.iter().map(|p| format!("{} {:.0}±{:.0}", p.key, p.share * 100.0, p.se.unwrap_or(f64::NAN) * 100.0)).collect::<Vec<_>>().join(", "),
        world.candidates,
        w.reasons
    );
    for a in world.alternatives.iter().take(3) {
        eprintln!("      also p={:.3} {}", a.p_value, shares(&a.parts));
    }
    let own = region.and_then(|r| models.iter().find(|m| m.regions.iter().any(|x| x == r) && !m.parts.is_empty()));
    let best = models.iter().filter(|m| !m.parts.is_empty() && m.proposable != Some(false)).max_by(|a, b| a.p_value.unwrap_or(-1.0).total_cmp(&b.p_value.unwrap_or(-1.0)));
    for (label, m) in [("REGIONAL (own region)", own), ("REGIONAL (best p)", best)] {
        if let Some(m) = m {
            eprintln!(
                "  {label} {}: p={:.3e} {:?} {}",
                m.id,
                m.p_value.unwrap_or(f64::NAN),
                m.reliability,
                m.parts.iter().map(|p| format!("{} {:.0}±{:.0}", p.key, p.share * 100.0, p.se.unwrap_or(f64::NAN) * 100.0)).collect::<Vec<_>>().join(", ")
            );
        }
    }
    let f = &wpeoples;
    eprintln!(
        "  WORLD PEOPLES p={:.3e} {:?} tried {} fitting {} snps {} pool {} candidates {:?}\n    {}\n    reasons {:?}",
        f.p_value.unwrap_or(f64::NAN),
        f.reliability,
        f.tried,
        f.fitting,
        f.snps,
        f.pool.len(),
        f.candidates,
        shares(&f.parts),
        f.reasons
    );
    for a in f.alternatives.iter().take(3) {
        eprintln!("      also p={:.3} {}", a.p_value, shares(&a.parts));
    }
    for fit in regional.fits.iter().filter(|x| region.is_some_and(|r| x.regions.iter().any(|y| y == r))) {
        eprintln!("  REGIONAL PEOPLES {}: p={:.3e} {:?} {}", fit.id, fit.p_value.unwrap_or(f64::NAN), fit.reliability, shares(&fit.parts));
    }
    // The mixtures of all eras in full (`DNA_DUMP=<folder>`), to compare them across changes.
    if let Ok(dir) = std::env::var("DNA_DUMP") {
        let all = serde_json::json!({ "fits": regional.fits, "peoples": regional.peoples, "world": wpeoples });
        let name = title.split(' ').next().unwrap_or("dump");
        std::fs::write(Path::new(&dir).join(format!("{name}.json")), serde_json::to_string_pretty(&all).unwrap()).unwrap();
    }
    let t4 = std::time::Instant::now();
    let by_period = fit_by_era(aadr, calls, &counted, &|| false);
    eprintln!("  BY ERA: {} eras in {:.1} s ({} more groups counted)", by_period.len(), t4.elapsed().as_secs_f64(), counted.era_pops.len());
    for e in &by_period {
        let w = e.world.as_ref().unwrap();
        eprintln!(
            "    {:<15} {:>2} peoples, world p={:.3e} {:?} {} {:?}",
            e.period,
            e.peoples.len(),
            w.p_value.unwrap_or(f64::NAN),
            w.reliability,
            shares(&w.parts),
            w.reasons
        );
        for fit in e.fits.iter().filter(|x| !x.candidates.is_empty() && region.is_some_and(|r| x.regions.iter().any(|y| y == r))) {
            eprintln!("      own area {}: p={:.3e} {:?} {} (candidates {:?})", fit.id, fit.p_value.unwrap_or(f64::NAN), fit.reliability, shares(&fit.parts), fit.candidates);
        }
    }
    if std::env::var("DNA_LIST_PERIODS").is_ok() {
        // The peoples of each era: "*" marks those that only the mixtures by era have, "+" those
        // with people of their `later` labels in it.
        for e in &by_period {
            let mark = |k: &str| {
                let def = peoples::people(k).unwrap();
                let info = e.infos.iter().find(|i| i.key == k).unwrap();
                if def.labels.is_empty() {
                    format!("{k}*")
                } else if info.groups.iter().any(|g| def.later.contains(&g.as_str())) {
                    format!("{k}+")
                } else {
                    k.to_string()
                }
            };
            eprintln!("    {} ({}): {}", e.period, e.peoples.len(), e.peoples.iter().map(|k| mark(k)).collect::<Vec<_>>().join(", "));
            let most = e.fits.iter().map(|f| (f.candidates.len(), f.id.as_str())).max().unwrap();
            eprintln!("      most candidates in an area: {} ({})", most.0, most.1);
        }
    }
}

/// A store with the 36 → 37 chain imported (a file on build 36 needs it).
fn store_with_chain(tmp: &Path) -> Store {
    let store = Store::new(tmp.join("data")).unwrap();
    if let Ok(chain) = std::env::var("DNA_CHAIN36") {
        // The import deletes what it imports: a copy.
        let copy = tmp.join("chain.gz");
        std::fs::copy(chain, &copy).unwrap();
        dna_db::import::import(&store, dna_db::catalog::source("liftover_grch36").unwrap(), &[copy], "test", &mut |_| {}, &|| false).unwrap();
    }
    store
}

#[test]
#[ignore]
fn world_on_the_real_aadr() {
    let aadr = Aadr::open_dir(Path::new(&std::env::var("DNA_AADR_DIR").expect("DNA_AADR_DIR"))).unwrap();
    let g = Genome::open(Path::new(&std::env::var("DNA_SAMPLE").expect("DNA_SAMPLE"))).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let store = store_with_chain(tmp.path());
    let calls = Calls::new(&g, &aadr, &store).unwrap();
    show("public sample", &aadr, &calls, None, std::env::var("DNA_REGION").ok().as_deref());
}

#[test]
#[ignore]
fn world_of_aadr_people() {
    let aadr = Aadr::open_dir(Path::new(&std::env::var("DNA_AADR_DIR").expect("DNA_AADR_DIR"))).unwrap();
    let mask: Option<std::collections::HashSet<u32>> = std::env::var("DNA_SAMPLE").ok().map(|f| {
        let g = Genome::open(Path::new(&f)).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let store = store_with_chain(tmp.path());
        Calls::new(&g, &aadr, &store).unwrap().list.iter().map(|c| c.snp).collect()
    });
    for id in std::env::var("DNA_PEOPLE").expect("DNA_PEOPLE").split(',') {
        let s = aadr.samples.iter().find(|s| s.best && s.individual_id == id).unwrap_or_else(|| panic!("{id}"));
        let rec = std::sync::Mutex::new(Vec::new());
        aadr.scan(&[s.idx], 1, &|_, r| *rec.lock().unwrap() = r.to_vec(), &|| false).unwrap();
        let rec = rec.into_inner().unwrap();
        let mut calls = Calls::default();
        for (j, snp) in aadr.snps.iter().enumerate() {
            let v = dna_db::aadr::genotype(&rec, j);
            if v == 3 || !(1..=22).contains(&snp.chrom) || calls::ambiguous(snp.a1, snp.a2) || mask.as_ref().is_some_and(|m| !m.contains(&(j as u32))) {
                continue;
            }
            calls.list.push(calls::Call { snp: j as u32, copies: v, imputed: false });
        }
        let region = dna_core::world::world_region_of(&s.country, s.lat, s.lon);
        show(&format!("{id} ({} {})", s.group_id, s.country), &aadr, &calls, Some(id), region);
    }
}

/// The whole analysis with timing, on the public sample: `DNA_BASES_DIR=<folder with
/// aadr.dataset and aadr.json>` (read only; a temporary store is pointed at it).
#[test]
#[ignore]
fn analyse_timing() {
    let g = Genome::open(Path::new(&std::env::var("DNA_SAMPLE").expect("DNA_SAMPLE"))).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let store = store_with_chain(tmp.path());
    store.connect(AADR, Path::new(&std::env::var("DNA_BASES_DIR").expect("DNA_BASES_DIR"))).unwrap();
    let t0 = std::time::Instant::now();
    let rep = analyse(&g, &store, &|| false).unwrap();
    eprintln!("analysis of Ancient populations: {:.1} s; world model present: {}", t0.elapsed().as_secs_f64(), rep.world.is_some());
}
