//! Haplogrupos: el apartado (`dna_haplo::analyse`) con los cromosomas Y y mitocondrial de
//! personas de 1000 Genomes y de hombres antiguos de la AADR, comparado con lo publicado:
//!
//! - Y de 1000 Genomes: la rama de YFull del SNP más derivado que vio Poznik et al. 2016
//!   (base `kg_haplogroups`, como en `checks::expectations`). Chip: las posiciones del Y del
//!   23andMe que tiene el VCF del Y de la fase 3 (como `prepare`); completo: todo ese VCF.
//! - Mitocondria de 1000 Genomes: la secuencia completa (base `kg_haplogroups`) clasificada
//!   con PhyloTree por el propio programa. Chip: esa secuencia solo en las posiciones del
//!   23andMe. Con la secuencia entera es la verdad misma: no hay fila «completa».
//! - Y antiguo: el haplogrupo terminal de la AADR (`R-M417`…, base `aadr_haplogroups`), con
//!   las posiciones del Y de la AADR de cada hombre (completo) o solo las del chip. La AADR
//!   instalada no tiene posiciones mitocondriales: el mt antiguo no se puede medir.
//!
//! La sección compara tu haplogrupo con los de 1000 Genomes y la AADR, pero no lo usa para
//! decidirlo: no hace falta apartar a nadie para medir la llamada.

use super::{kg_list, opt_num, shuffle, Out, Rng};
use crate::checks::{expectations, Trees};
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};
use dna_db::Store;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::BufRead;

fn letter(c: char) -> Option<Allele> {
    match c {
        'A' => Some(Allele::A),
        'C' => Some(Allele::C),
        'G' => Some(Allele::G),
        'T' => Some(Allele::T),
        _ => None,
    }
}

/// Relación de lo obtenido con lo esperado: `exact`, `ancestor` (más general, con los niveles
/// que le faltan), `descendant` (más concreto) u `other` (otra rama, con los niveles que sube
/// hasta el antepasado común); `missing` si alguno no está en el árbol.
fn relation(names: &[String], tree: &dna_haplo::tree::Tree, expected: &str, got: &str) -> Value {
    let idx = |n: &str| names.iter().position(|x| x == n).map(|i| i as u32);
    let (Some(e), Some(g)) = (idx(expected), idx(got)) else { return json!({"kind": "missing"}) };
    let depth = |n: u32| tree.path(n).len() as i64;
    if e == g {
        json!({"kind": "exact", "levels": 0})
    } else if tree.is_ancestor(g, e) {
        json!({"kind": "ancestor", "levels": depth(e) - depth(g)})
    } else if tree.is_ancestor(e, g) {
        json!({"kind": "descendant", "levels": depth(g) - depth(e)})
    } else {
        let l = tree.lca(e, g);
        json!({"kind": "other", "levels": depth(e) - depth(l), "up_from_got": depth(g) - depth(l)})
    }
}

/// La rama de YFull de un SNP con su letra (`R-M417`), como `checks::expectations`.
fn y_node(yt: &dna_haplo::y::YTree, yf: &rusqlite::Connection, letter: char, snp: &str) -> Option<String> {
    let mut nodes: Vec<u32> = yf
        .prepare("SELECT node FROM snp WHERE name = ?1")
        .and_then(|mut q| q.query_map([snp], |r| r.get(0))?.collect::<Result<Vec<u32>, _>>())
        .unwrap_or_default();
    nodes.retain(|&n| yt.names[n as usize].starts_with(letter));
    let node = match nodes.first() {
        Some(&f) => Some(nodes.iter().fold(f, |a, &b| yt.tree.lca(a, b))),
        None => yt.names.iter().position(|n| *n == format!("{letter}-{}", snp.to_ascii_uppercase())).map(|i| i as u32),
    };
    node.map(|n| yt.names[n as usize].clone())
}

fn tree_json(t: &dna_haplo::TreeResult) -> Value {
    json!({"status": t.status, "haplogroup": t.haplogroup, "major": t.major, "level": t.reliability, "read": t.positions_read, "for": t.path_for, "against": t.path_against})
}

/// Posiciones del Y del chip (build 36 → GRCh37) y mitocondriales (en la rCRS: el build 36 de
/// 23andMe numera la mitocondria sobre la secuencia Yoruba, `prepare::mt_yoruba`).
fn chip_y_mt(store: &Store) -> std::io::Result<(Vec<u32>, Vec<u32>)> {
    let g = super::chip_genome()?;
    let calls: Vec<(u32, u8)> = g.variants.iter().filter(|v| v.chrom == Chrom::MT).filter_map(|v| crate::prepare::mt_call(&v.genotype.display()).map(|b| (v.pos, b))).collect();
    let yoruba = crate::prepare::mt_yoruba(&calls, &crate::prepare::rcrs(store)?);
    let lift = dna_db::liftover::Liftover::load(&store.open("liftover_grch36").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("liftover_grch36"))?).map_err(std::io::Error::other)?;
    let mut y = Vec::new();
    let mut mt = Vec::new();
    for v in &g.variants {
        if v.chrom == Chrom::Y {
            if let Some((24, p)) = lift.map(24, v.pos) {
                y.push(p);
            }
        } else if v.chrom == Chrom::MT
            && let Some(p) = crate::prepare::mt_on_rcrs(v.pos, yoruba)
        {
            mt.push(p);
        }
    }
    y.sort_unstable();
    y.dedup();
    mt.sort_unstable();
    mt.dedup();
    Ok((y, mt))
}

pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    match args.get(1).map(String::as_str) {
        Some("kg") => kg(store, args),
        Some("aadr") => aadr(store, args),
        Some("mt-check") => mt_check(store, args),
        _ => Err(std::io::Error::other("uso: accuracy haplo kg | aadr | mt-check <muestras>")),
    }
}

/// `accuracy haplo kg [--per-pop 20] [--full-per-pop 2] [--seed 1]`: `per-pop` personas de cada
/// población (Y de los hombres, mt de todas); el Y con todo el VCF, solo los `full-per-pop`
/// primeros hombres de cada población (unos 28 s cada uno: el apartado busca en YBrowse cada
/// una de sus 60.000 posiciones).
fn kg(store: &Store, args: &[String]) -> std::io::Result<()> {
    let per_pop = opt_num(args, "--per-pop", 20);
    let full_per_pop = opt_num(args, "--full-per-pop", 2);
    let mut full_done: HashMap<String, usize> = HashMap::new();
    let seed = opt_num(args, "--seed", 1) as u64;
    let list = super::pick(&kg_list()?, per_pop, seed, &std::collections::HashSet::new());
    let trees = Trees::load(store);
    let (Some(yt), Some(mtt)) = (&trees.y, &trees.mt) else { return Err(std::io::Error::other("faltan los árboles")) };
    let people: Vec<crate::people::Person> = list.iter().map(|p| crate::people::Person { sample: p.sample.clone(), pop: p.pop.clone(), super_pop: p.super_pop.clone(), sex: if p.male { "male".into() } else { "female".into() }, index: p.index }).collect();
    let expect = expectations(store, &people, &trees);
    let (chip_y, chip_mt) = chip_y_mt(store)?;
    // El VCF del Y: por hombre, su alelo en cada SNP bialélico.
    let mut y_of: HashMap<String, Vec<(u32, char)>> = HashMap::new();
    let mut y_sites: Vec<u32> = Vec::new();
    {
        let f = std::fs::File::open(crate::paths::kg_dir().join(crate::prepare::Y_VCF))?;
        let r = std::io::BufReader::new(flate2::read::MultiGzDecoder::new(f));
        let wanted: std::collections::HashSet<&str> = people.iter().map(|p| p.sample.as_str()).collect();
        let mut cols: Vec<Option<String>> = Vec::new();
        for line in r.lines() {
            let l = line?;
            if l.starts_with("#CHROM") {
                cols = l.split('\t').map(|c| wanted.contains(c).then(|| c.to_string())).collect();
                continue;
            }
            if l.starts_with('#') {
                continue;
            }
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() < 10 || c[3].len() != 1 || c[4].len() != 1 {
                continue;
            }
            let Ok(pos) = c[1].parse::<u32>() else { continue };
            let alleles = [c[3].chars().next().unwrap(), c[4].chars().next().unwrap()];
            if y_sites.last() == Some(&pos) {
                continue;
            }
            y_sites.push(pos);
            for (i, gt) in c.iter().enumerate().skip(9) {
                let Some(Some(name)) = cols.get(i) else { continue };
                let a = gt.split(':').next().unwrap_or(".");
                if let Some(k) = a.parse::<usize>().ok().filter(|&k| k < 2) {
                    y_of.entry(name.clone()).or_default().push((pos, alleles[k]));
                }
            }
        }
    }
    let chip_y: std::collections::HashSet<u32> = chip_y.into_iter().collect();
    let kgdb = store.open("kg_haplogroups").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("kg_haplogroups"))?;
    let rcrs: String = kgdb.query_row("SELECT value FROM meta WHERE key = 'rcrs'", [], |r| r.get(0)).map_err(std::io::Error::other)?;
    let mut out = Out::open("haplo_kg.jsonl", true)?;
    let n = people.len();
    for (k, (p, e)) in people.iter().zip(&expect).enumerate() {
        // Mitocondria: la secuencia completa en las posiciones del chip.
        let diffs: Option<String> = kgdb.query_row("SELECT diffs FROM mt_seq WHERE sample = ?1", [&p.sample], |r| r.get(0)).ok();
        let mt_variants: Vec<Variant> = match &diffs {
            Some(d) => {
                let alt: HashMap<u32, u8> = dna_db::kg_haplo::parse_diffs(d).collect();
                chip_mt
                    .iter()
                    .filter_map(|&pos| {
                        let b = match alt.get(&pos) {
                            Some(&b) => b,
                            None => *rcrs.as_bytes().get((pos as usize).checked_sub(1)?)?,
                        };
                        let a = letter(b as char)?;
                        Some(Variant { chrom: Chrom::MT, pos, rsid: None, reference: None, genotype: Genotype::Haploid(a), imputed: None })
                    })
                    .collect()
            }
            None => Vec::new(),
        };
        let y_all = y_of.get(&p.sample).cloned().unwrap_or_default();
        let male = p.sex == "male";
        let sex = if male { Sex::Male } else { Sex::Female };
        let y_var = |keep: &dyn Fn(u32) -> bool| -> Vec<Variant> {
            y_all.iter().filter(|(pos, _)| keep(*pos)).filter_map(|&(pos, c)| Some(Variant { chrom: Chrom::Y, pos, rsid: None, reference: None, genotype: Genotype::Haploid(letter(c)?), imputed: None })).collect()
        };
        let mut row = json!({"case": p.sample, "sample": p.sample, "pop": p.pop, "super_pop": p.super_pop, "male": male, "y_truth": e.y_node, "y_isogg": e.y_isogg, "y_major": e.y_major, "mt_truth": e.mt_full});
        let t0 = std::time::Instant::now();
        let full = male && {
            let n = full_done.entry(p.pop.clone()).or_default();
            *n += 1;
            *n <= full_per_pop
        };
        for (label, yv) in [("chip", if male { y_var(&|pos| chip_y.contains(&pos)) } else { Vec::new() }), ("full", if full { y_var(&|_| true) } else { Vec::new() })] {
            if label == "full" && !full {
                continue;
            }
            let mut variants = yv;
            if label == "chip" {
                variants.extend(mt_variants.iter().cloned());
            }
            let g = Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, sex, variants);
            let r = dna_haplo::analyse(&g, store, "es").map_err(|e| std::io::Error::other(e.to_string()))?;
            let mut part = json!({});
            if male {
                part["y"] = tree_json(&r.y);
                part["y_rel"] = e.y_node.as_deref().map(|t| relation(&yt.names, &yt.tree, t, &r.y.haplogroup)).unwrap_or(Value::Null);
            }
            if label == "chip" {
                part["mt"] = tree_json(&r.mt);
                part["mt_rel"] = e.mt_full.as_deref().map(|t| relation(&mtt.names, &mtt.tree, t, &r.mt.haplogroup)).unwrap_or(Value::Null);
            }
            row[label] = part;
        }
        row["seconds"] = json!(t0.elapsed().as_secs_f64());
        out.write(&row)?;
        eprintln!("[haplogrupos 1000G] {}/{n} {} {:.1} s", k + 1, p.sample, t0.elapsed().as_secs_f64());
    }
    Ok(())
}

/// `accuracy haplo aadr [--n 600] [--seed 1]`: hombres antiguos al azar con haplogrupo del Y
/// en la AADR y calidad «Pass».
fn aadr(store: &Store, args: &[String]) -> std::io::Result<()> {
    let want = opt_num(args, "--n", 600);
    let seed = opt_num(args, "--seed", 1) as u64;
    let aadr = dna_db::aadr::Aadr::open(store, dna_ancient::AADR).map_err(|e| std::io::Error::other(e.to_string()))?.ok_or_else(|| std::io::Error::other("falta la AADR"))?;
    let trees = Trees::load(store);
    let Some(yt) = &trees.y else { return Err(std::io::Error::other("falta YFull")) };
    let yf = store.open("yfull_ytree").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("yfull_ytree"))?;
    let hdb = store.open("aadr_haplogroups").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("aadr_haplogroups"))?;
    let terminal: HashMap<String, String> = hdb
        .prepare("SELECT genetic_id, y_terminal FROM person WHERE y_terminal != ''")
        .and_then(|mut q| q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<Result<_, _>>())
        .map_err(std::io::Error::other)?;
    let (chip_y, _) = chip_y_mt(store)?;
    let chip_y: std::collections::HashSet<u32> = chip_y.into_iter().collect();
    let mut pool: Vec<&dna_db::aadr::Sample> = aadr
        .samples
        .iter()
        .filter(|s| s.best && !s.present_day() && s.date_bp.is_some() && s.sex == "M" && dna_ancient::assessment_rank(&s.assessment) == 0 && terminal.contains_key(&s.genetic_id))
        .collect();
    let mut rng = Rng::new(seed);
    shuffle(&mut rng, &mut pool);
    pool.truncate(want);
    eprintln!("haplogrupos antiguos: {} hombres", pool.len());
    let ys: Vec<usize> = (0..aadr.snps.len()).filter(|&j| aadr.snps[j].chrom == 24).collect();
    let recs = std::sync::Mutex::new(HashMap::new());
    aadr.scan(&pool.iter().map(|s| s.idx).collect::<Vec<_>>(), 8, &|i, r| {
        let v: Vec<(u32, u8)> = ys.iter().filter_map(|&j| match dna_db::aadr::genotype(r, j) {
            0 => Some((aadr.snps[j].pos, aadr.snps[j].a2)),
            2 => Some((aadr.snps[j].pos, aadr.snps[j].a1)),
            _ => None,
        }).collect();
        recs.lock().unwrap().insert(i, v);
    }, &|| false)
    .map_err(|e| std::io::Error::other(e.to_string()))?;
    let recs = recs.into_inner().unwrap();
    let mut out = Out::open("haplo_aadr.jsonl", true)?;
    for s in &pool {
        let t = &terminal[&s.genetic_id];
        let (letter_c, snp) = match t.split_once('-') {
            Some((l, snp)) => (l.chars().next().unwrap_or('?'), snp.trim_end_matches(['~', '*']).to_string()),
            None => (t.chars().next().unwrap_or('?'), String::new()),
        };
        let truth = if snp.is_empty() { None } else { y_node(yt, &yf, letter_c, &snp) };
        let mut row = json!({"case": s.genetic_id, "individual": s.individual_id, "group": s.group_id, "date_bp": s.date_bp, "data_type": s.data_type, "y_terminal": t, "y_truth": truth});
        for label in ["full", "chip"] {
            let variants: Vec<Variant> = recs[&s.idx]
                .iter()
                .filter(|(pos, _)| label == "full" || chip_y.contains(pos))
                .filter_map(|&(pos, b)| {
                    let a = match b {
                        0 => Allele::A,
                        1 => Allele::C,
                        2 => Allele::G,
                        3 => Allele::T,
                        _ => return None,
                    };
                    Some(Variant { chrom: Chrom::Y, pos, rsid: None, reference: None, genotype: Genotype::Haploid(a), imputed: None })
                })
                .collect();
            let n = variants.len();
            let g = Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Male, variants);
            let r = dna_haplo::analyse(&g, store, "es").map_err(|e| std::io::Error::other(e.to_string()))?;
            row[label] = json!({"y": tree_json(&r.y), "y_rel": truth.as_deref().map(|x| relation(&yt.names, &yt.tree, x, &r.y.haplogroup)).unwrap_or(Value::Null), "y_positions": n});
        }
        out.write(&row)?;
    }
    Ok(())
}

/// `accuracy haplo mt-check HG03917,NA19701`: para ver de dónde sale un mt equivocado, el
/// resultado del apartado con las posiciones del chip, cuántas llamadas dio la vuelta por la
/// hebra, y la clasificación directa de las mismas llamadas sin darles la vuelta.
fn mt_check(store: &Store, args: &[String]) -> std::io::Result<()> {
    let who: Vec<String> = args.get(2).map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let (_, chip_mt) = chip_y_mt(store)?;
    let kgdb = store.open("kg_haplogroups").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("kg_haplogroups"))?;
    let rcrs: String = kgdb.query_row("SELECT value FROM meta WHERE key = 'rcrs'", [], |r| r.get(0)).map_err(std::io::Error::other)?;
    let conn = store.open("phylotree").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("phylotree"))?;
    let t = dna_haplo::mt::MtTree::load(&conn).map_err(std::io::Error::other)?;
    let origins = dna_haplo::origins::Origins::load("es");
    for sample in who {
        let diffs: String = kgdb.query_row("SELECT diffs FROM mt_seq WHERE sample = ?1", [&sample], |r| r.get(0)).map_err(std::io::Error::other)?;
        let alt: HashMap<u32, u8> = dna_db::kg_haplo::parse_diffs(&diffs).collect();
        let mut calls: HashMap<u32, u8> = HashMap::new();
        let mut variants = Vec::new();
        for &pos in &chip_mt {
            let b = match alt.get(&pos) {
                Some(&b) => b,
                None => match rcrs.as_bytes().get((pos as usize).wrapping_sub(1)) {
                    Some(&b) => b,
                    None => continue,
                },
            };
            let Some(a) = letter(b as char) else { continue };
            calls.insert(pos, "ACGT".find(b as char).unwrap() as u8);
            variants.push(Variant { chrom: Chrom::MT, pos, rsid: None, reference: None, genotype: Genotype::Haploid(a), imputed: None });
        }
        let g = Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Female, variants);
        let r = dna_haplo::analyse(&g, store, "es").map_err(|e| std::io::Error::other(e.to_string()))?;
        let mut turned = calls.clone();
        let n_turned = t.resolve_strand(&mut turned);
        let changed: Vec<String> = turned.iter().filter(|(p, b)| calls.get(p) != Some(b)).map(|(p, b)| format!("{p}:{}>{}", "ACGT".as_bytes()[calls[p] as usize] as char, "ACGT".as_bytes()[*b as usize] as char)).collect();
        let direct = dna_haplo::mt::analyse(&t, &calls, &origins);
        let flipped = dna_haplo::mt::analyse(&t, &turned, &origins);
        eprintln!("{sample}: apartado {} (vueltas {}, yoruba {}); sin dar la vuelta {}; dándola {}; cambiadas {:?}", r.mt.haplogroup, r.coverage.mt_turned, r.coverage.mt_yoruba, direct.haplogroup, flipped.haplogroup, changed);
        let _ = n_turned;
    }
    Ok(())
}
