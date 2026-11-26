//! Ascendencia: personas de 1000 Genomes de las 26 poblaciones, cada una apartada de todas
//! las referencias (`dna_ancestry::leave_out`), con las posiciones del chip, con las de todo
//! el panel y con las que da cada formato de fichero del banco.
//!
//! Por caso se guarda lo que enseña cada pestaña: los componentes (o países) con su parte, su
//! intervalo y su nivel, y las diez poblaciones más parecidas. Los aciertos se cuentan en
//! `tools/accuracy/resumen.py` (la verdad de cada población está allí).

use super::{chip_positions, kg_list, opt_num, panel_people, pick, related, KgPerson, Out};
use dna_ancestry::leave_out::{analyse_kg_person, Opened};
use dna_ancestry::{AncestryReport, UserSites};
use dna_db::Store;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::time::Instant;

fn rel<T: serde::Serialize>(r: &T) -> Value {
    serde_json::to_value(r).unwrap_or(Value::Null)
}

/// Lo que enseña cada pestaña, en corto.
pub fn compact(r: &AncestryReport) -> Value {
    let refs: Vec<Value> = r
        .references
        .iter()
        .map(|x| {
            let mut comps: Vec<&dna_ancestry::Component> = x.components.iter().filter(|c| c.share >= 0.005).collect();
            comps.sort_by(|a, b| b.share.total_cmp(&a.share));
            let countries: Vec<Value> = x
                .countries
                .as_ref()
                .map(|cs| {
                    let mut v: Vec<&dna_ancestry::CountryShare> = cs.iter().filter(|c| c.share >= 0.005).collect();
                    v.sort_by(|a, b| b.share.total_cmp(&a.share));
                    v.iter().map(|c| json!([c.code, c.share, c.low, c.high, rel(&c.reliability), c.continent])).collect()
                })
                .unwrap_or_default();
            json!({
                "tab": x.tab,
                "sites": x.sites,
                "comps": comps.iter().map(|c| json!([c.code, c.share, c.low, c.high, rel(&c.reliability), c.continent, c.country, c.world_region])).collect::<Vec<_>>(),
                "countries": countries,
                "pops": x.populations.iter().take(10).map(|p| json!([p.code, p.label, p.country, p.component, rel(&p.reliability), p.distance, p.continent])).collect::<Vec<_>>(),
            })
        })
        .collect();
    Value::Array(refs)
}

/// Positions «completas»: las de todas las referencias (AADR Human Origins, Estonian
/// Biocentre, HGDP, SGDP) y, para 1000 Genomes, las del panel con el alelo menos común en el
/// 5 % o más, una cada 2.000 bases como mucho (el análisis toma una cada 20.000).
fn full_positions(store: &Store, opened: &Opened) -> std::io::Result<Vec<Vec<u32>>> {
    let mut out: Vec<Vec<u32>> = vec![Vec::new(); 22];
    for (h, _) in opened.ho.iter().chain(opened.ebc.iter()) {
        for s in &h.sites {
            if (1..=22).contains(&s.chrom) {
                out[s.chrom as usize - 1].push(s.pos);
            }
        }
    }
    for id in ["hgdp", "sgdp"] {
        if !store.is_current(id) {
            continue;
        }
        let d = store.panel_dir(id);
        for c in 1..=22u8 {
            if dna_db::ancref::chrom_path(&d, c).exists() {
                out[c as usize - 1].extend(dna_db::ancref::Reader::open(&d, c)?.sites.iter().map(|s| s.pos));
            }
        }
    }
    let pd = store.panel_dir("imputation_panel");
    for c in 1..=22u8 {
        if !dna_db::panel::Panel::path(&pd, c).exists() {
            continue;
        }
        let p = dna_db::panel::Panel::open(&pd, c)?;
        let mut last: Option<u32> = None;
        for s in &p.sites {
            if s.af < 0.05 || s.af > 0.95 || last.is_some_and(|l| s.pos < l + 2_000) {
                continue;
            }
            out[c as usize - 1].push(s.pos);
            last = Some(s.pos);
        }
    }
    for v in out.iter_mut() {
        v.sort_unstable();
        v.dedup();
    }
    Ok(out)
}

fn run_cases(store: &Store, opened: &Opened, people: &[KgPerson], sites: Vec<UserSites>, label: &str, out: &mut Out) -> std::io::Result<()> {
    let n = people.len();
    for (k, (p, user)) in people.iter().zip(sites).enumerate() {
        let case = format!("{}:{label}", p.sample);
        if out.done.contains(&case) {
            continue;
        }
        let t = Instant::now();
        let read: usize = user.values().map(Vec::len).sum();
        let r = analyse_kg_person(store, opened, &user, p.index, &p.sample, 8).map_err(|e| std::io::Error::other(e.to_string()))?;
        let secs = t.elapsed().as_secs_f64();
        out.write(&json!({"case": case, "sample": p.sample, "pop": p.pop, "super_pop": p.super_pop, "positions": label, "read": read, "seconds": secs, "refs": compact(&r)}))?;
        eprintln!("[ascendencia {label}] {}/{n} {} {} {:.0} s", k + 1, p.sample, p.pop, secs);
    }
    Ok(())
}

/// `accuracy ancestry [--per-pop 3] [--full-per-pop 1] [--seed 1] [--fresh]`
pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    let per_pop = opt_num(args, "--per-pop", 3);
    let full_per_pop = opt_num(args, "--full-per-pop", 1);
    let seed = opt_num(args, "--seed", 1) as u64;
    let list = kg_list()?;
    let skip = related()?;
    let mut people = pick(&list, per_pop, seed, &skip);
    // Para probar: solo las primeras.
    people.truncate(opt_num(args, "--limit", usize::MAX));
    eprintln!("ascendencia: {} personas ({} por población, sin parientes); {} con todas las posiciones", people.len(), per_pop, 26 * full_per_pop.min(per_pop));
    let opened = Opened::open(store)?;
    let mut out = Out::open("ancestry.jsonl", args.iter().any(|a| a == "--fresh"))?;
    // Con las posiciones del chip.
    let chip = chip_positions(store)?;
    let who: Vec<usize> = people.iter().map(|p| p.index).collect();
    let sites = panel_people(store, &who, &|c| Some(chip[c as usize - 1].clone()), &|_| true)?;
    run_cases(store, &opened, &people, sites, "chip", &mut out)?;
    // Con todas las posiciones (las primeras de cada población).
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
    if !full.is_empty() {
        let pos = full_positions(store, &opened)?;
        eprintln!("posiciones completas: {}", pos.iter().map(Vec::len).sum::<usize>());
        let todo: Vec<KgPerson> = full.iter().filter(|p| !out.done.contains(&format!("{}:full", p.sample))).cloned().collect();
        if !todo.is_empty() {
            let who: Vec<usize> = todo.iter().map(|p| p.index).collect();
            let sites = panel_people(store, &who, &|c| Some(pos[c as usize - 1].clone()), &|_| true)?;
            run_cases(store, &opened, &todo, sites, "full", &mut out)?;
        }
    }
    Ok(())
}

/// `accuracy ancestry-formats`: las 12 personas del banco, leídas de cada fichero de cada
/// formato. Se guarda cuántas posiciones da cada formato y en cuántas difiere del 23andMe; se
/// analiza cada juego de posiciones distinto (los iguales dan el mismo resultado).
pub fn run_formats(store: &Store, args: &[String]) -> std::io::Result<()> {
    let people = crate::people::saved().ok_or_else(|| std::io::Error::other("falta `prepare`"))?;
    let list = kg_list()?;
    let opened = Opened::open(store)?;
    let mut out = Out::open("ancestry_formats.jsonl", args.iter().any(|a| a == "--fresh"))?;
    for p in &people {
        let kp = list.iter().find(|x| x.sample == p.sample).ok_or_else(|| std::io::Error::other(p.sample.clone()))?.clone();
        let mut seen: Vec<(String, UserSites)> = Vec::new();
        for f in crate::formats::ALL {
            let case = format!("{}:{}", p.sample, f.key());
            let g = dna_core::Genome::open(&crate::formats::path(&p.sample, f)).map_err(|e| std::io::Error::other(e.to_string()))?;
            let user = dna_ancestry::genome_sites(&g, store).map_err(|e| std::io::Error::other(e.to_string()))?;
            let read: usize = user.values().map(Vec::len).sum();
            let same = seen.iter().find(|(_, u)| *u == user).map(|(k, _)| k.clone());
            // Diferencias con el primero (23andMe): posiciones que faltan o sobran y genotipos distintos.
            let (missing, extra, differ) = match seen.first() {
                Some((_, base)) => diff(base, &user),
                None => (0, 0, 0),
            };
            if out.done.contains(&case) {
                seen.push((f.key().to_string(), user));
                continue;
            }
            let t = Instant::now();
            let refs = match &same {
                Some(_) => Value::Null,
                None => compact(&analyse_kg_person(store, &opened, &user, kp.index, &kp.sample, 8).map_err(|e| std::io::Error::other(e.to_string()))?),
            };
            out.write(&json!({"case": case, "sample": p.sample, "pop": p.pop, "super_pop": p.super_pop, "positions": f.key(), "read": read, "same_as": same, "missing_vs_23andme": missing, "extra_vs_23andme": extra, "differ_vs_23andme": differ, "seconds": t.elapsed().as_secs_f64(), "refs": refs}))?;
            eprintln!("[ascendencia formatos] {} {} {} posiciones {}", p.sample, f.key(), read, same.as_deref().map(|s| format!("= {s}")).unwrap_or_default());
            seen.push((f.key().to_string(), user));
        }
    }
    Ok(())
}

fn diff(a: &UserSites, b: &UserSites) -> (usize, usize, usize) {
    let (mut missing, mut extra, mut differ) = (0, 0, 0);
    for c in 1..=22u8 {
        let empty = Vec::new();
        let va = a.get(&c).unwrap_or(&empty);
        let vb = b.get(&c).unwrap_or(&empty);
        let mb: std::collections::HashMap<u32, (u8, u8)> = vb.iter().map(|x| (x.0, (x.1.min(x.2), x.1.max(x.2)))).collect();
        let pa: HashSet<u32> = va.iter().map(|x| x.0).collect();
        for x in va {
            match mb.get(&x.0) {
                None => missing += 1,
                Some(g) if *g != (x.1.min(x.2), x.1.max(x.2)) => differ += 1,
                _ => {}
            }
        }
        extra += vb.iter().filter(|x| !pa.contains(&x.0)).count();
    }
    (missing, extra, differ)
}
