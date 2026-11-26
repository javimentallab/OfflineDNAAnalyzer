//! Poblaciones antiguas, con personas de la AADR (sus propios genotipos de la AADR, con todas
//! sus posiciones o solo con las del chip), cada una apartada de todos los grupos. En `near` y
//! `peoples`, solo personas sin parientes anotados en la AADR (`has_relatives`): el apartado
//! aparta a la persona, no a sus parientes.
//!
//! - `near`: personas antiguas de grupo conocido, repartidas por periodo y región del mundo:
//!   ¿el grupo más cercano es el suyo, o uno de su misma cultura, periodo y región? Con la
//!   lista de cercanos del apartado (`dna_ancient::leave_out::nearest_excluding`, la misma de
//!   `analyse_excluding`), con la persona fuera de la lista y del centro de su grupo, sin el
//!   resto del análisis (los modelos, que aquí no hacen falta y tardan).
//! - `peoples`: personas de los pueblos de la historia de cada época: ¿su pueblo es la parte
//!   más grande de la mezcla de su época (mundial y de su zona) y de la de todas las épocas?
//!   «Su zona» es la de origen de su pueblo (`peoples::ORIGINS`, desde el 26-nov); la del lugar
//!   donde se halló la persona se guarda aparte (`area_found`).
//! - `kg`: personas de 1000 Genomes (están en la AADR con su genoma entero): el análisis
//!   entero del apartado, para comparar los modelos publicados con lo que dicen los artículos
//!   y ver si los pueblos de la historia cambian con las posiciones del chip.

use super::{kg_list, opt, opt_num, related, shuffle, Out, Rng};
use dna_ancient::calls::Calls;
use dna_ancient::leave_out::{nearest_excluding, peoples_excluding, record_calls};
use dna_ancient::peoples::PeopleFit;
use dna_ancient::{assessment_rank, eras, periods};
use dna_db::aadr::{Aadr, Sample};
use dna_db::aadr_pca::Coords;
use dna_db::Store;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;
use std::time::Instant;

/// Personas con menos posiciones no salen en la lista del apartado (`MIN_SNPS` de
/// `dna_ancient`).
const MIN_SNPS: u32 = 2_000;

fn aadr_open(store: &Store) -> std::io::Result<Aadr> {
    Aadr::open(store, dna_ancient::AADR).map_err(|e| std::io::Error::other(e.to_string()))?.ok_or_else(|| std::io::Error::other("falta la AADR"))
}

/// Las posiciones de la AADR que lee el chip.
fn chip_mask(store: &Store, aadr: &Aadr) -> std::io::Result<HashSet<u32>> {
    let g = super::chip_genome()?;
    let calls = Calls::new(&g, aadr, store).ok_or_else(|| std::io::Error::other("falta la cadena 36 → 37"))?;
    Ok(calls.list.iter().map(|c| c.snp).collect())
}

/// Los registros de unas personas.
fn records(aadr: &Aadr, idx: &[u32]) -> std::io::Result<HashMap<u32, Vec<u8>>> {
    let out = Mutex::new(HashMap::new());
    aadr.scan(idx, 8, &|i, r| {
        out.lock().unwrap().insert(i, r.to_vec());
    }, &|| false)
    .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(out.into_inner().unwrap())
}

/// La AADR anota los parientes detectados (`1.0d:I2176:I2177`, «family relations»): 3.747 de
/// sus filas. Las que los tienen aciertan su grupo bastante más (26-nov, `near` con el chip: el
/// suyo, 31 % frente a 21 %; mismo periodo y región, 55 % frente a 38 %).
fn has_relatives(s: &Sample) -> bool {
    !s.family.trim().is_empty()
}

fn region_of(s: &Sample) -> Option<&'static str> {
    dna_core::world::world_region_of(&s.country, s.lat, s.lon)
}

fn rel<T: serde::Serialize>(r: &T) -> Value {
    serde_json::to_value(r).unwrap_or(Value::Null)
}

pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    match args.get(1).map(String::as_str) {
        Some("near") => near(store, args),
        Some("peoples") => peoples(store, args),
        Some("kg") => kg(store, args),
        Some("origins") => origins(store),
        _ => Err(std::io::Error::other("uso: accuracy ancient near | peoples | kg | origins")),
    }
}

/// `accuracy ancient near [--per-cell 4] [--seed 1]`: hasta `per-cell` personas de cada
/// periodo y región (de grupos distintos si se puede), de calidad «Pass», con 100.000
/// posiciones o más y de grupos con al menos otras 3 personas.
fn near(store: &Store, args: &[String]) -> std::io::Result<()> {
    let per_cell = opt_num(args, "--per-cell", 4);
    let seed = opt_num(args, "--seed", 1) as u64;
    let aadr = aadr_open(store)?;
    let (pca, coords) = aadr.pca().map_err(|e| std::io::Error::other(e.to_string()))?;
    let mask = chip_mask(store, &aadr)?;
    // Las personas que el apartado compara (como en `analyse_excluding`).
    let listed: Vec<&Sample> = aadr.samples.iter().filter(|s| s.best && !s.present_day() && s.date_bp.is_some() && !periods::is_archaic(&s.group_id) && coords[s.idx as usize].positions >= MIN_SNPS).collect();
    let mut by_group: BTreeMap<&str, Vec<&Sample>> = BTreeMap::new();
    for s in &listed {
        if assessment_rank(&s.assessment) < 2 {
            by_group.entry(s.group_id.as_str()).or_default().push(s);
        }
    }
    // Candidatas por periodo y región.
    let mut cells: BTreeMap<(String, String), Vec<&Sample>> = BTreeMap::new();
    for s in &listed {
        let g = &by_group.get(s.group_id.as_str()).map(|v| v.len()).unwrap_or(0);
        if assessment_rank(&s.assessment) != 0 || coords[s.idx as usize].positions < 100_000 || *g < 4 || periods::is_outlier(&s.group_id) {
            continue;
        }
        let region = region_of(s).unwrap_or("?");
        let period = periods::period(&s.group_id, s.date_bp, region_of(s));
        cells.entry((period.to_string(), region.to_string())).or_default().push(s);
    }
    let mut rng = Rng::new(seed);
    let mut tests: Vec<&Sample> = Vec::new();
    for list in cells.values() {
        let mut pool = list.clone();
        shuffle(&mut rng, &mut pool);
        // Sin las que tienen parientes en la AADR: el apartado solo aparta a la persona, y un
        // pariente en la referencia acerca su grupo. Después de barajar, para no cambiar las de
        // las demás casillas.
        pool.retain(|s| !has_relatives(s));
        // De grupos distintos primero.
        let mut used: HashSet<&str> = HashSet::new();
        let mut mine: Vec<&Sample> = Vec::new();
        for s in &pool {
            if mine.len() < per_cell && used.insert(s.group_id.as_str()) {
                mine.push(s);
            }
        }
        for s in &pool {
            if mine.len() < per_cell && !mine.iter().any(|m| m.idx == s.idx) {
                mine.push(s);
            }
        }
        tests.extend(mine);
    }
    eprintln!("cercanos: {} personas de {} periodos y regiones", tests.len(), cells.len());
    let recs = records(&aadr, &tests.iter().map(|s| s.idx).collect::<Vec<_>>())?;
    let mut out = Out::open("ancient_near.jsonl", true)?;
    for s in &tests {
        let rec = &recs[&s.idx];
        let region = region_of(s);
        let period = periods::period(&s.group_id, s.date_bp, region);
        for (label, m) in [("full", None), ("chip", Some(&mask))] {
            let calls = record_calls(&aadr, rec, m);
            let you: Coords = pca.place(calls.list.iter().map(|c| (c.snp as usize, c.copies)));
            // Personas y grupos como en el apartado, con la persona fuera de la lista y del
            // centro de su grupo.
            let (people, groups, _) = nearest_excluding(&aadr, &coords, &you, Some(&s.individual_id));
            let groups: Vec<Value> = groups
                .iter()
                .map(|g| json!({"group": g.group_id, "level": rel(&g.reliability), "period": g.period, "region": g.region, "cultures": g.cultures, "people": g.people}))
                .collect();
            let own_rank = groups.iter().position(|g| g["group"] == s.group_id.as_str()).map(|r| r + 1);
            // Los primeros de cada nivel y los 10 primeros.
            let mut first_of: BTreeMap<String, Value> = BTreeMap::new();
            for v in &groups {
                let l = v["level"].as_str().unwrap_or("").to_string();
                first_of.entry(l).or_insert_with(|| v.clone());
            }
            out.write(&json!({
                "case": format!("{}:{label}", s.individual_id),
                "individual": s.individual_id, "group": s.group_id, "period": period, "region": region,
                "cultures": periods::cultures(&s.group_id), "date_bp": s.date_bp, "country": s.country,
                "positions": label, "calls": calls.list.len(), "compared": you.positions,
                "own_rank": own_rank, "groups": groups.len(),
                "top_groups": groups.iter().take(10).cloned().collect::<Vec<_>>(),
                "first_of_level": first_of,
                "top_people": people.iter().take(5).map(|x| json!({"id": x.individual_id, "group": x.group_id, "period": x.period, "region": x.region})).collect::<Vec<_>>(),
            }))?;
        }
    }
    Ok(())
}

fn fit_json(f: &PeopleFit) -> Value {
    json!({
        "id": f.id, "p": f.p_value, "level": rel(&f.reliability), "snps": f.snps,
        "parts": f.parts.iter().map(|p| json!([p.key, p.share, p.se])).collect::<Vec<_>>(),
        "candidates": f.candidates, "pool": f.pool, "reasons": f.reasons,
    })
}

/// El ajuste de la zona de una región del mundo.
fn area_of<'a>(fits: &'a [PeopleFit], region: Option<&str>) -> Option<&'a PeopleFit> {
    let r = region?;
    fits.iter().find(|f| f.regions.iter().any(|x| x == r))
}

/// La zona de una persona de un pueblo: la de la zona de origen de su pueblo
/// (`peoples::ORIGINS`; si tiene varias, la de su lugar cuando es una de ellas) y, si esa
/// región no tiene mezcla propia (el norte de África, el Cáucaso…), la de su lugar.
fn zone_of<'a>(fits: &'a [PeopleFit], key: &str, found: Option<&str>) -> Option<&'a PeopleFit> {
    let o = dna_ancient::peoples::origin(key);
    let first = if found.is_some_and(|r| o.contains(&r)) { found } else { o.first().copied() };
    area_of(fits, first).or_else(|| o.iter().find_map(|r| area_of(fits, Some(r)))).or_else(|| area_of(fits, found))
}

/// `accuracy ancient peoples [--per-people 1] [--two-from 30] [--seed 1] [--limit N]`: de cada
/// pueblo de cada época con al menos 6 personas útiles, `per-people` al azar, y una más de
/// los que tienen `two-from` o más (de los usados: como mucho `MAX_PER_PEOPLE`, 20, así que
/// con 30 no hay ninguno).
fn peoples(store: &Store, args: &[String]) -> std::io::Result<()> {
    let per = opt_num(args, "--per-people", 1);
    let two_from = opt_num(args, "--two-from", 30);
    let seed = opt_num(args, "--seed", 1) as u64;
    let limit = opt_num(args, "--limit", usize::MAX);
    let aadr = aadr_open(store)?;
    let mask = chip_mask(store, &aadr)?;
    let mut rng = Rng::new(seed);
    // (persona, pueblo, época, en la lista de todas las épocas)
    let mut tests: Vec<(u32, &'static str, &'static str, bool)> = Vec::new();
    for &era in eras::ERAS {
        for f in eras::find(&aadr, None, era) {
            if f.members.len() < dna_ancient::peoples::MIN_PEOPLE + 1 {
                continue;
            }
            let mut pool = f.members.clone();
            shuffle(&mut rng, &mut pool);
            let take = if f.members.len() >= two_from { per + 1 } else { per };
            // Sin parientes en la AADR (como en `near`).
            for &i in pool.iter().filter(|&&i| !has_relatives(&aadr.samples[i as usize])).take(take) {
                let s = &aadr.samples[i as usize];
                tests.push((i, f.def.key, era, f.def.labels.contains(&s.group_id.as_str())));
            }
        }
    }
    tests.truncate(limit);
    eprintln!("pueblos: {} personas", tests.len());
    let recs = records(&aadr, &tests.iter().map(|t| t.0).collect::<Vec<_>>())?;
    let mut out = Out::open("ancient_peoples.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let n = tests.len();
    for (k, &(i, key, era, in_all)) in tests.iter().enumerate() {
        let s = &aadr.samples[i as usize];
        let region = region_of(s);
        for (label, m) in [("full", None), ("chip", Some(&mask))] {
            let case = format!("{}:{label}", s.individual_id);
            if out.done.contains(&case) {
                continue;
            }
            let t = Instant::now();
            let calls = record_calls(&aadr, &recs[&i], m);
            let r = peoples_excluding(&aadr, &calls, Some(&s.individual_id)).map_err(|e| std::io::Error::other(e.to_string()))?;
            let e = r.by_period.iter().find(|p| p.period == era);
            out.write(&json!({
                "case": case, "individual": s.individual_id, "group": s.group_id, "people": key, "era": era, "in_all_eras": in_all,
                "region": region, "country": s.country, "date_bp": s.date_bp, "positions": label, "calls": calls.list.len(), "seconds": t.elapsed().as_secs_f64(),
                "origin": dna_ancient::peoples::origin(key),
                "all": {"world": r.world.as_ref().map(fit_json), "area": zone_of(&r.fits, key, region).map(fit_json), "area_found": area_of(&r.fits, region).map(fit_json)},
                "era_fit": {
                    "world": e.and_then(|e| e.world.as_ref()).map(fit_json),
                    "area": e.and_then(|e| zone_of(&e.fits, key, region)).map(fit_json),
                    "area_found": e.and_then(|e| area_of(&e.fits, region)).map(fit_json),
                },
            }))?;
            eprintln!("[pueblos] {}/{n} {} {} {era} {label} {} posiciones, {:.0} s", k + 1, s.individual_id, key, calls.list.len(), t.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

/// Un genoma (como un fichero de chip en GRCh37) con las llamadas de un registro de la AADR.
fn genome_of(aadr: &Aadr, calls: &Calls) -> dna_core::Genome {
    let letter = |b: u8| match b {
        0 => dna_core::Allele::A,
        1 => dna_core::Allele::C,
        2 => dna_core::Allele::G,
        _ => dna_core::Allele::T,
    };
    let variants = calls
        .list
        .iter()
        .map(|c| {
            let s = aadr.snps[c.snp as usize];
            let (x, y) = match c.copies {
                2 => (s.a1, s.a1),
                1 => (s.a1, s.a2),
                _ => (s.a2, s.a2),
            };
            dna_core::Variant { chrom: dna_core::Chrom::autosome(s.chrom).unwrap(), pos: s.pos, rsid: None, reference: None, genotype: dna_core::Genotype::Diploid(letter(x), letter(y)), imputed: None }
        })
        .collect();
    dna_core::Genome::from_variants(dna_core::Format::TwentyThreeAndMe, dna_core::Build::GRCh37, dna_core::Sex::Unknown, variants)
}

/// `accuracy ancient kg [--pops CEU,GBR,IBS,TSI,FIN] [--per-pop 4] [--others 1] [--seed 1]`:
/// `per-pop` personas sin parientes de esas poblaciones y `others` de cada una de las demás.
fn kg(store: &Store, args: &[String]) -> std::io::Result<()> {
    let pops: Vec<String> = opt(args, "--pops").unwrap_or("CEU,GBR,IBS,TSI,FIN").split(',').map(str::to_string).collect();
    let per_pop = opt_num(args, "--per-pop", 4);
    let others = opt_num(args, "--others", 1);
    let seed = opt_num(args, "--seed", 1) as u64;
    let aadr = aadr_open(store)?;
    let mask = chip_mask(store, &aadr)?;
    let list = kg_list()?;
    let skip = related()?;
    let picked = super::pick(&list, per_pop.max(others), seed, &skip);
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut tests: Vec<(super::KgPerson, u32)> = Vec::new();
    for p in picked {
        let want = if pops.contains(&p.pop) { per_pop } else { others };
        let n = seen.entry(p.pop.clone()).or_default();
        if *n >= want {
            continue;
        }
        if let Some(s) = aadr.samples.iter().find(|s| s.best && s.individual_id == p.sample) {
            *n += 1;
            tests.push((p, s.idx));
        }
    }
    eprintln!("1000 Genomes en la AADR: {} personas", tests.len());
    let recs = records(&aadr, &tests.iter().map(|t| t.1).collect::<Vec<_>>())?;
    let mut out = Out::open("ancient_kg.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let n = tests.len();
    for (k, (p, i)) in tests.iter().enumerate() {
        let s = &aadr.samples[*i as usize];
        for (label, m) in [("full", None), ("chip", Some(&mask))] {
            let case = format!("{}:{label}", p.sample);
            if out.done.contains(&case) {
                continue;
            }
            let t = Instant::now();
            let calls = record_calls(&aadr, &recs[i], m);
            let g = genome_of(&aadr, &calls);
            let r = dna_ancient::analyse_excluding(&g, store, Some(&p.sample), &|| false).map_err(|e| std::io::Error::other(e.to_string()))?;
            let peoples = r.peoples.as_ref();
            let world_parts = r.world.as_ref().map(|w| json!({"stage": w.stage, "p": w.model.p_value, "level": rel(&w.model.reliability), "parts": w.model.parts.iter().map(|x| json!([x.key, x.share, x.se])).collect::<Vec<_>>()}));
            out.write(&json!({
                "case": case, "sample": p.sample, "pop": p.pop, "super_pop": p.super_pop, "aadr_group": s.group_id, "positions": label,
                "calls": calls.list.len(), "seconds": t.elapsed().as_secs_f64(),
                "models": r.models.iter().map(|m| json!({"id": m.id, "regions": m.regions, "p": m.p_value, "level": rel(&m.reliability), "proposable": m.proposable, "snps": m.snps,
                    "parts": m.parts.iter().map(|x| json!([x.key, x.share, x.se, x.dropped])).collect::<Vec<_>>()})).collect::<Vec<_>>(),
                "world_sources": world_parts,
                "peoples_world": peoples.and_then(|x| x.world.as_ref()).map(fit_json),
                "peoples_areas": peoples.map(|x| x.fits.iter().filter(|f| !f.parts.is_empty()).map(fit_json).collect::<Vec<_>>()),
                "by_era": peoples.map(|x| x.by_period.iter().map(|e| json!({"era": e.period, "world": e.world.as_ref().map(fit_json), "areas": e.fits.iter().filter(|f| !f.parts.is_empty()).map(fit_json).collect::<Vec<_>>()})).collect::<Vec<_>>()),
                "top_groups": r.groups.iter().take(5).map(|g| json!([g.group_id, rel(&g.reliability), g.period, g.region])).collect::<Vec<_>>(),
            }))?;
            eprintln!("[1000G antiguas] {}/{n} {} {} {label} {} posiciones, {:.0} s", k + 1, p.sample, p.pop, calls.list.len(), t.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

/// `accuracy ancient origins`: para decidir la zona de origen genético de cada pueblo de la
/// historia (docs/pueblos-por-epocas.md), dónde se hallaron sus personas y a qué grupos se
/// parecen más entre los componentes principales de la AADR: los antiguos más cercanos (sin
/// sus propias etiquetas), los más cercanos de antes de su época (al menos 300 años más
/// antiguos, con el recuento de sus regiones) y los actuales más cercanos, con la región del
/// mundo de cada uno, y lo mismo para cada persona que usan los ajustes (`used_votes`). Escribe
/// `ancient_origins.tsv` (una línea por pueblo) y avisa de los pueblos sin zona en el mapa y de
/// la zona con más candidatos de cada época. Con `DNA_ORIGINS_DETAIL=avars,huns…`, el grupo
/// más cercano de cada persona usada de esos pueblos; con `DNA_ORIGINS_CENTRES=1`, el centro de
/// la zona de cada pueblo.
fn origins(store: &Store) -> std::io::Result<()> {
    const KK: usize = dna_db::aadr_pca::K;
    struct G<'a> {
        id: &'a str,
        n: usize,
        pc: [f64; KK],
        region: &'static str,
        date: f64,
        today: bool,
    }
    let aadr = aadr_open(store)?;
    let (_, coords) = aadr.pca().map_err(|e| std::io::Error::other(e.to_string()))?;
    let usable = |s: &Sample| s.best && assessment_rank(&s.assessment) < 2 && coords[s.idx as usize].positions >= MIN_SNPS;
    let mut by: BTreeMap<&str, Vec<&Sample>> = BTreeMap::new();
    for s in aadr.samples.iter().filter(|s| usable(s) && !periods::is_archaic(&s.group_id) && !periods::is_outlier(&s.group_id)) {
        by.entry(s.group_id.as_str()).or_default().push(s);
    }
    // Centro pesado por la raíz de las posiciones, como en el apartado.
    let centre = |ss: &[&Sample]| {
        let mut c = [0f64; KK];
        let mut w = 0.0;
        for s in ss {
            let x = &coords[s.idx as usize];
            let wi = (x.positions as f64).sqrt();
            for (k, v) in c.iter_mut().enumerate() {
                *v += wi * x.pc[k] as f64;
            }
            w += wi;
        }
        c.map(|v| v / w)
    };
    let regions = |ss: &[&Sample]| {
        let mut m: BTreeMap<&'static str, usize> = BTreeMap::new();
        for s in ss {
            *m.entry(region_of(s).unwrap_or("?")).or_default() += 1;
        }
        m
    };
    let groups: Vec<G> = by
        .iter()
        .filter(|(_, ss)| ss.len() >= 3)
        .map(|(id, ss)| {
            let region = regions(ss).into_iter().max_by_key(|x| x.1).map(|x| x.0).unwrap_or("?");
            let dates: Vec<f64> = ss.iter().filter_map(|s| s.date_bp.map(f64::from)).collect();
            G { id, n: ss.len(), pc: centre(ss), region, date: dates.iter().sum::<f64>() / dates.len().max(1) as f64, today: ss.iter().all(|s| s.present_day()) }
        })
        .collect();
    let d = |a: &[f64; KK], b: &[f64; KK]| a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt();
    let show = |v: &[&(f64, &G)]| v.iter().map(|(x, g)| format!("{} ({}, {:.0} BP, {}, {:.3})", g.id, g.region, g.date, g.n, x)).collect::<Vec<_>>().join("; ");
    let mut out = String::from("people\tpeople_n\tdate_bp\tfound\tareas\tnearest_ancient\tnearest_older\tolder_votes\tnearest_today\tused_n\tused_votes\n");
    // Las personas que usan los ajustes (las de todas las épocas y las de cada época).
    let mut used: HashMap<&str, HashSet<u32>> = HashMap::new();
    for f in dna_ancient::peoples::find(&aadr, None) {
        used.entry(f.def.key).or_default().extend(f.members.iter().copied());
    }
    for &era in eras::ERAS {
        for f in eras::find(&aadr, None, era) {
            used.entry(f.def.key).or_default().extend(f.members.iter().copied());
        }
    }
    for def in dna_ancient::peoples::PEOPLES {
        let labels: Vec<&str> = def.labels.iter().chain(def.later).copied().collect();
        let ss: Vec<&Sample> = labels.iter().flat_map(|l| by.get(l).cloned().unwrap_or_default()).collect();
        if ss.is_empty() {
            continue;
        }
        let c = centre(&ss);
        let dates: Vec<f64> = ss.iter().filter_map(|s| s.date_bp.map(f64::from)).collect();
        let date = dates.iter().sum::<f64>() / dates.len().max(1) as f64;
        let found: Vec<String> = regions(&ss).iter().map(|(r, n)| format!("{r} {n}")).collect();
        let areas: Vec<&str> = dna_ancient::peoples::AREAS.iter().filter(|a| a.peoples.contains(&def.key) || a.later.contains(&def.key)).map(|a| a.id).collect();
        let mut near: Vec<(f64, &G)> = groups.iter().filter(|g| !labels.contains(&g.id)).map(|g| (d(&c, &g.pc), g)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ancient: Vec<&(f64, &G)> = near.iter().filter(|x| !x.1.today).take(8).collect();
        let older: Vec<&(f64, &G)> = near.iter().filter(|x| !x.1.today && x.1.date > date + 300.0).take(10).collect();
        let mut votes: BTreeMap<&str, usize> = BTreeMap::new();
        for x in &older {
            *votes.entry(x.1.region).or_default() += 1;
        }
        let votes: Vec<String> = votes.iter().map(|(r, n)| format!("{r} {n}")).collect();
        let today: Vec<&(f64, &G)> = near.iter().filter(|x| x.1.today).take(5).collect();
        // Cada persona usada: la región del grupo más cercano de al menos 300 años antes.
        let mut each: BTreeMap<&str, usize> = BTreeMap::new();
        let mine = used.get(def.key).cloned().unwrap_or_default();
        for &i in &mine {
            let s = &aadr.samples[i as usize];
            let x = &coords[i as usize];
            let pc: [f64; KK] = std::array::from_fn(|k| x.pc[k] as f64);
            let when = s.date_bp.map(f64::from).unwrap_or(date);
            let best = groups.iter().filter(|g| !labels.contains(&g.id) && !g.today && g.date > when + 300.0).min_by(|a, b| d(&pc, &a.pc).total_cmp(&d(&pc, &b.pc)));
            *each.entry(best.map(|g| g.region).unwrap_or("?")).or_default() += 1;
            if std::env::var("DNA_ORIGINS_DETAIL").is_ok_and(|v| v.split(',').any(|k| k == def.key)) {
                eprintln!("{} {} {} {:?} -> {:?}", def.key, s.individual_id, s.group_id, s.date_bp, best.map(|g| (g.id, g.region)));
            }
        }
        let each: Vec<String> = each.iter().map(|(r, n)| format!("{r} {n}")).collect();
        out.push_str(&format!("{}\t{}\t{date:.0}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", def.key, ss.len(), found.join(", "), areas.join(", "), show(&ancient), show(&older[..older.len().min(8)]), votes.join(", "), show(&today), mine.len(), each.join(", ")));
    }
    // Los pueblos con personas en la mezcla que no tendrían zona en el mapa.
    for (era, found) in std::iter::once(("all", dna_ancient::peoples::find(&aadr, None))).chain(eras::ERAS.iter().map(|&e| (e, eras::find(&aadr, None, e)))) {
        for f in found.iter().filter(|f| !f.members.is_empty() && f.info.area.is_empty()) {
            eprintln!("sin zona en el mapa: {} ({era})", f.def.key);
        }
        // Candidatos con bastantes personas en cada zona (los de la mezcla).
        let mut most = (0, "");
        for a in dna_ancient::peoples::AREAS {
            let later: &[&str] = if era == "all" { &[] } else { a.later };
            let n = a.peoples.iter().chain(later).filter(|k| found.iter().any(|f| f.def.key == **k && !f.members.is_empty())).count();
            if n > most.0 {
                most = (n, a.id);
            }
        }
        eprintln!("más candidatos en una zona ({era}): {} ({})", most.0, most.1);
        if era == "all" && std::env::var("DNA_ORIGINS_CENTRES").is_ok() {
            for f in found.iter().filter(|f| !f.members.is_empty()) {
                eprintln!("centro de la zona: {} {:?} {:.1?} {:.1?}", f.def.key, f.info.zones, f.info.lat, f.info.lon);
            }
        }
    }
    let path = super::dir().join("ancient_origins.tsv");
    std::fs::create_dir_all(super::dir())?;
    std::fs::write(&path, &out)?;
    eprintln!("{}", path.display());
    Ok(())
}
