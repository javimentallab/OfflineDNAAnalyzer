//! Neandertal y denisovano: las mismas personas de 1000 Genomes que Ascendencia (misma
//! semilla), con las posiciones del chip y con todas las posiciones de Sprime que tiene el
//! panel, pasadas por el apartado (`dna_archaic::analyse`). Los promedios por población se
//! comparan con los publicados en `tools/accuracy/resumen.py`.
//!
//! No se puede apartar a la persona: Sprime (Browning et al. 2018) se calculó con estos
//! mismos genomas de 1000 Genomes, y la corrección por las posiciones leídas sale de las
//! personas no africanas del panel (una entre unas 1.500; su efecto es despreciable).

use super::{chip_positions, kg_list, opt_num, panel_people, pick, related, KgPerson, Out};
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};
use dna_db::Store;
use serde_json::json;
use std::time::Instant;

fn letter(b: u8) -> Allele {
    match b {
        0 => Allele::A,
        1 => Allele::C,
        2 => Allele::G,
        _ => Allele::T,
    }
}

/// Un genoma de chip (GRCh37) con los autosomas que se dan.
pub fn autosomal_genome(user: &dna_ancestry::UserSites, sex: Sex) -> Genome {
    let mut variants = Vec::new();
    for (&c, v) in user {
        for &(pos, a, b, _) in v {
            variants.push(Variant { chrom: Chrom::autosome(c).unwrap(), pos, rsid: None, reference: None, genotype: Genotype::Diploid(letter(a), letter(b)), imputed: None });
        }
    }
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, sex, variants)
}

fn run_set(store: &Store, people: &[KgPerson], users: Vec<dna_ancestry::UserSites>, label: &str, out: &mut Out) -> std::io::Result<()> {
    let n = people.len();
    for (k, (p, u)) in people.iter().zip(users).enumerate() {
        let case = format!("{}:{label}", p.sample);
        if out.done.contains(&case) {
            continue;
        }
        let t = Instant::now();
        let g = autosomal_genome(&u, if p.male { Sex::Male } else { Sex::Female });
        drop(u);
        let r = dna_archaic::analyse(&g, store, "es").map_err(|e| std::io::Error::other(e.to_string()))?;
        out.write(&json!({
            "case": case, "sample": p.sample, "pop": p.pop, "super_pop": p.super_pop, "positions": label, "read": g.variants.len(), "seconds": t.elapsed().as_secs_f64(),
            "estimates": r.estimates.iter().map(|e| json!({"class": e.class, "percent": e.percent, "se": e.se, "level": e.reliability, "sites": e.sites_read, "raw": e.raw_percent, "k": e.correction, "with": e.corrected_with})).collect::<Vec<_>>(),
            "percentile": r.reference.as_ref().and_then(|x| x.percentile_neanderthal),
        }))?;
        eprintln!("[neandertal {label}] {}/{n} {} {} {:.0} s", k + 1, p.sample, p.pop, t.elapsed().as_secs_f64());
    }
    Ok(())
}

/// `accuracy archaic [--per-pop 3] [--full-per-pop 1] [--seed 1]`
pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    let per_pop = opt_num(args, "--per-pop", 3);
    let full_per_pop = opt_num(args, "--full-per-pop", 1);
    let seed = opt_num(args, "--seed", 1) as u64;
    let list = kg_list()?;
    let people = pick(&list, per_pop, seed, &related()?);
    let mut out = Out::open("archaic.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let chip = chip_positions(store)?;
    let who: Vec<usize> = people.iter().map(|p| p.index).collect();
    let users = panel_people(store, &who, &|c| Some(chip[c as usize - 1].clone()), &|_| true)?;
    run_set(store, &people, users, "chip", &mut out)?;
    // Todas las posiciones de Sprime que tiene el panel.
    let conn = store.open("sprime").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("falta Sprime"))?;
    let sp = dna_archaic::sprime::Sprime::load(&conn).map_err(std::io::Error::other)?;
    let mut pos: Vec<Vec<u32>> = vec![Vec::new(); 22];
    for s in &sp.sites {
        if (1..=22).contains(&s.chrom) {
            pos[s.chrom as usize - 1].push(s.pos);
        }
    }
    for v in pos.iter_mut() {
        v.sort_unstable();
        v.dedup();
    }
    drop(sp);
    let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let full: Vec<KgPerson> = people
        .iter()
        .filter(|p| {
            let n = seen.entry(p.pop.as_str()).or_default();
            *n += 1;
            *n <= full_per_pop
        })
        .cloned()
        .collect();
    let who: Vec<usize> = full.iter().map(|p| p.index).collect();
    let users = panel_people(store, &who, &|c| Some(pos[c as usize - 1].clone()), &|_| true)?;
    run_set(store, &full, users, "full", &mut out)
}
