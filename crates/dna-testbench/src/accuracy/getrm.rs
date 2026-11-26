//! Fármacos con las muestras de referencia de GeT-RM (CDC) que están en la fase 3 de 1000
//! Genomes: para cada una se escriben dos ficheros con sus genotipos de la fase 3 en los genes de
//! farmacogenética (bajados por tramos del VCF de cada cromosoma con su índice tabix):
//!
//! - chip: un 23andMe (GRCh37) con las posiciones del chip del banco que caen en esos genes; donde
//!   la fase 3 no tiene variante se escribe la referencia (lo que lee un chip en casi todo el
//!   mundo), como hace `prepare`.
//! - completo: un VCF GRCh37 con todos los registros de la fase 3 en esos genes (con las
//!   inserciones y deleciones) y, en las posiciones de las tablas de CPIC que la fase 3 no tiene,
//!   la referencia (lo que diría una secuenciación que las lee). Es la cota de arriba con estos
//!   datos.
//!
//! `accuracy getrm-files --samples lista.txt` (una muestra por línea) escribe los ficheros en
//! `accuracy/getrm/files/` y las listas `getrm_chip.tsv` y `getrm_full.tsv` para
//! `accuracy files`. `accuracy cpic-export` guarda las tablas de CPIC que hacen falta para pasar
//! un diplotipo publicado a su fenotipo (`accuracy/cpic_tables.json`).

use super::{dir, kg_list, opt};
use crate::formats::{self, Fmt};
use crate::people::Person;
use crate::truth::Row;
use crate::{paths, prepare, tabix};
use dna_db::Store;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

/// Genes que lee Fármacos (y los que dan las tablas de GeT-RM), con un margen alrededor para
/// los promotores (CYP2C19*17, UGT1A1*28/*80, VKORC1 -1639).
const GENES: &[&str] = &[
    "ABCG2", "BCHE", "CACNA1S", "CFTR", "CYP2B6", "CYP2C19", "CYP2C9", "CYP2D6", "CYP3A4", "CYP3A5", "CYP4F2", "DPYD", "IFNL3", "NAT2", "NUDT15", "RYR1",
    "SLCO1B1", "TPMT", "UGT1A1", "VKORC1",
];
const MARGIN: u32 = 20_000;
/// rs12777823 (grupo CYP2C, warfarina), fuera de los genes.
const EXTRA: &[(u8, u32, u32)] = &[(10, 96_405_000, 96_406_000)];

fn vcf_name(chrom: u8) -> String {
    format!("ALL.chr{chrom}.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz")
}

/// Tramos de GRCh37 por cromosoma, unidos si se solapan.
fn regions(store: &Store) -> std::io::Result<BTreeMap<u8, Vec<(u32, u32)>>> {
    let conn = store.open("genes_grch37").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("falta genes_grch37"))?;
    let idx = dna_db::genes::GeneIndex::load(&conn).map_err(std::io::Error::other)?;
    let mut out: BTreeMap<u8, Vec<(u32, u32)>> = BTreeMap::new();
    for g in GENES {
        let (c, s, e) = idx.locate(g).ok_or_else(|| std::io::Error::other(format!("no encuentro {g} en genes_grch37")))?;
        out.entry(c).or_default().push((s.saturating_sub(MARGIN), e + MARGIN));
    }
    for &(c, s, e) in EXTRA {
        out.entry(c).or_default().push((s, e));
    }
    for v in out.values_mut() {
        v.sort();
        let mut merged: Vec<(u32, u32)> = Vec::new();
        for (s, e) in v.drain(..) {
            match merged.last_mut() {
                Some(l) if s <= l.1 => l.1 = l.1.max(e),
                _ => merged.push((s, e)),
            }
        }
        *v = merged;
    }
    Ok(out)
}

fn cpic_rows(store: &Store, name: &str) -> Vec<serde_json::Value> {
    let Some(c) = store.open("cpic").ok().flatten() else { return vec![] };
    c.query_row("SELECT json FROM tbl WHERE name=?1", [name], |r| r.get::<_, String>(0))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

/// Posiciones de las tablas de CPIC (GRCh38) pasadas a GRCh37, con su base de referencia y una
/// variante: chrom -> pos -> (rsid, ref, alt).
fn cpic_positions(store: &Store) -> HashMap<(u8, u32), (String, char, char)> {
    let lift = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok());
    let alv = cpic_rows(store, "allele_location_value");
    // El cromosoma de una posición es el del gen de los alelos que la usan.
    let chr_of_gene: HashMap<String, String> = cpic_rows(store, "gene")
        .iter()
        .filter_map(|g| Some((g.get("symbol")?.as_str()?.to_string(), g.get("chr")?.as_str()?.to_string())))
        .collect();
    let gene_of_def: HashMap<i64, String> = cpic_rows(store, "allele_definition")
        .iter()
        .filter_map(|d| Some((d.get("id")?.as_i64()?, d.get("genesymbol")?.as_str()?.to_string())))
        .collect();
    let mut alt_of: HashMap<i64, char> = HashMap::new();
    let mut chr_of: HashMap<i64, String> = HashMap::new();
    for v in &alv {
        if let (Some(l), Some(va)) = (v.get("locationid").and_then(|x| x.as_i64()), v.get("variantallele").and_then(|x| x.as_str())) {
            if va.len() == 1 && "ACGT".contains(va) {
                alt_of.entry(l).or_insert(va.as_bytes()[0] as char);
            }
            if let Some(c) = v.get("alleledefinitionid").and_then(|x| x.as_i64()).and_then(|d| gene_of_def.get(&d)).and_then(|g| chr_of_gene.get(g)) {
                chr_of.entry(l).or_insert_with(|| c.clone());
            }
        }
    }
    let mut out = HashMap::new();
    let Some(lift) = lift else { return out };
    for l in cpic_rows(store, "sequence_location") {
        let (Some(id), Some(pos), Some(cl)) = (l.get("id").and_then(|x| x.as_i64()), l.get("position").and_then(|x| x.as_i64()), l.get("chromosomelocation").and_then(|x| x.as_str())) else { continue };
        let Some(&alt) = alt_of.get(&id) else { continue };
        let Some(reference) = cl.split('>').next().and_then(|x| x.chars().last()).filter(|c| "ACGT".contains(*c)) else { continue };
        let chrom = chr_of.get(&id).and_then(|c| dna_core::Chrom::parse(c));
        let Some(chrom) = chrom.filter(|c| c.index() <= 22) else { continue };
        let Some((c37, p37)) = lift.map(chrom.index(), pos as u32) else { continue };
        if c37 != chrom.index() {
            continue;
        }
        let rs = l.get("dbsnpid").and_then(|x| x.as_str()).unwrap_or(".").to_string();
        out.insert((c37, p37), (rs, reference, alt));
    }
    out
}

/// `accuracy cpic-export`
pub fn export_cpic(store: &Store) -> std::io::Result<()> {
    let mut m = serde_json::Map::new();
    for t in ["gene", "allele_definition", "allele", "gene_result", "gene_result_lookup", "sequence_location", "allele_location_value"] {
        m.insert(t.into(), serde_json::Value::Array(cpic_rows(store, t)));
    }
    let v = store.installed("cpic").map(|i| i.version).unwrap_or_default();
    m.insert("version".into(), serde_json::Value::String(v));
    std::fs::create_dir_all(dir())?;
    std::fs::write(dir().join("cpic_tables.json"), serde_json::to_vec(&serde_json::Value::Object(m))?)?;
    eprintln!("{}", dir().join("cpic_tables.json").display());
    Ok(())
}

/// Letras de un GT con alelos de una base (vacío si no).
fn letters(gt: &str, alleles: &[&str]) -> String {
    let mut s = String::new();
    for a in gt.split(['|', '/']) {
        let Ok(i) = a.parse::<usize>() else { return String::new() };
        match alleles.get(i) {
            Some(x) if x.len() == 1 && "ACGT".contains(*x) => s.push_str(x),
            _ => return String::new(),
        }
    }
    s
}

/// `accuracy getrm-files --samples lista.txt`
pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--samples").ok_or_else(|| std::io::Error::other("falta --samples"))?;
    let wanted: Vec<String> = std::fs::read_to_string(list)?.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let kg = kg_list()?;
    let people: Vec<Person> = wanted
        .iter()
        .filter_map(|s| kg.iter().find(|p| &p.sample == s))
        .map(|p| Person { sample: p.sample.clone(), pop: p.pop.clone(), super_pop: p.super_pop.clone(), sex: if p.male { "male" } else { "female" }.into(), index: p.index })
        .collect();
    eprintln!("{} de {} muestras en 1000 Genomes", people.len(), wanted.len());
    let regs = regions(store)?;
    let cpic = cpic_positions(store);
    eprintln!("{} posiciones de CPIC en GRCh37", cpic.len());
    // Posiciones del chip del banco (las de cualquier persona del banco: son las mismas).
    let any = crate::people::saved().and_then(|v| v.first().cloned()).ok_or_else(|| std::io::Error::other("falta `prepare`"))?;
    let chip: Vec<Row> = crate::truth::read(&crate::truth::path(&any.sample))?.into_iter().filter(|r| r.chrom <= 22).collect();
    let in_regions = |c: u8, p: u32| regs.get(&c).is_some_and(|v| v.iter().any(|&(s, e)| p >= s && p <= e));
    let files = dir().join("getrm").join("files");
    std::fs::create_dir_all(&files)?;
    let kgdir = paths::kg_dir();
    // Por persona: filas del chip y líneas del VCF completo.
    let mut chip_rows: Vec<Vec<Row>> = vec![Vec::new(); people.len()];
    let mut vcf_lines: Vec<Vec<String>> = vec![Vec::new(); people.len()];
    let mut stats = serde_json::Map::new();
    for (&chrom, segs) in &regs {
        // Los registros de los tramos con solo estas muestras, guardados en disco (las líneas
        // enteras llevan 2.504 personas).
        let cache = dir().join("getrm").join(format!("phase3_chr{chrom}.tsv"));
        if !cache.exists() {
            let name = vcf_name(chrom);
            let tbi_path = kgdir.join(format!("{name}.tbi"));
            tabix::fetch_file(&format!("{}/{name}.tbi", prepare::KG), &tbi_path)?;
            let tbi = tabix::read_tbi(&tbi_path)?;
            let url = format!("{}/{name}", prepare::KG);
            let header = tabix::fetch_header(&url)?;
            let cols: Vec<&str> = header.split('\t').collect();
            let col: Vec<usize> = people.iter().map(|p| cols.iter().position(|c| *c == p.sample).ok_or_else(|| std::io::Error::other(format!("{} no está en {name}", p.sample)))).collect::<Result<_, _>>()?;
            let mut text = String::new();
            let _ = writeln!(text, "{}\t{}", cols[..9].join("\t"), people.iter().map(|p| p.sample.as_str()).collect::<Vec<_>>().join("\t"));
            for &(s, e) in segs {
                for l in tabix::fetch_region(&url, &tbi, &chrom.to_string(), s, e)? {
                    let f: Vec<&str> = l.split('\t').collect();
                    let gts: Vec<&str> = col.iter().map(|&c| f.get(c).copied().unwrap_or(".")).collect();
                    let _ = writeln!(text, "{}\t{}", f[..9].join("\t"), gts.join("\t"));
                }
            }
            std::fs::write(&cache, text)?;
        }
        let cached = std::fs::read_to_string(&cache)?;
        let mut cached_lines = cached.lines();
        let head: Vec<&str> = cached_lines.next().unwrap_or_default().split('\t').collect();
        let col: Vec<usize> = people.iter().map(|p| head.iter().position(|c| *c == p.sample).ok_or_else(|| std::io::Error::other(format!("{} no está en {}", p.sample, cache.display())))).collect::<Result<_, _>>()?;
        // pos -> (id, ref, alts, gts por persona) de los registros de una base.
        let mut seen: HashSet<u32> = HashSet::new();
        let mut snv: HashMap<u32, (String, String, Vec<String>)> = HashMap::new();
        let mut records = 0usize;
        {
            for l in cached_lines {
                let f: Vec<&str> = l.split('\t').collect();
                let Ok(pos) = f[1].parse::<u32>() else { continue };
                records += 1;
                seen.insert(pos);
                let alts: Vec<&str> = f[4].split(',').collect();
                let is_snv = f[3].len() == 1 && alts.iter().all(|a| a.len() == 1);
                // Solo variantes de secuencia (fuera las estructurales `<CN0>`…).
                let seq_alts = alts.iter().all(|a| !a.starts_with('<'));
                for (k, &c) in col.iter().enumerate() {
                    let gt = f.get(c).map(|g| g.split(':').next().unwrap_or(".")).unwrap_or(".");
                    if seq_alts {
                        vcf_lines[k].push(format!("{chrom}\t{}\t{}\t{}\t{}\t.\tPASS\t.\tGT\t{}", f[1], f[2], f[3], f[4], gt.replace('|', "/")));
                    }
                }
                if is_snv {
                    let all: Vec<&str> = std::iter::once(f[3]).chain(alts.iter().copied()).collect();
                    let gts: Vec<String> = col.iter().map(|&c| letters(f.get(c).map(|g| g.split(':').next().unwrap_or(".")).unwrap_or("."), &all)).collect();
                    snv.entry(pos).or_insert((f[2].to_string(), f[3].to_string(), gts));
                }
            }
        }
        // Posiciones de CPIC sin registro en la fase 3: la referencia.
        let mut filled = 0usize;
        for (&(c, p), (rs, rf, alt)) in &cpic {
            if c == chrom && in_regions(c, p) && !seen.contains(&p) {
                filled += 1;
                for v in vcf_lines.iter_mut() {
                    v.push(format!("{chrom}\t{p}\t{rs}\t{rf}\t{alt}\t.\tPASS\t.\tGT\t0/0"));
                }
            }
        }
        let mut chip_n = 0usize;
        for r in chip.iter().filter(|r| r.chrom == chrom && in_regions(r.chrom, r.pos)) {
            chip_n += 1;
            for (k, rows) in chip_rows.iter_mut().enumerate() {
                let gt = match snv.get(&r.pos) {
                    Some((_, rf, gts)) if rf.starts_with(r.reference) && !gts[k].is_empty() => gts[k].clone(),
                    _ => format!("{0}{0}", r.reference),
                };
                rows.push(Row { gt, ..r.clone() });
            }
        }
        stats.insert(chrom.to_string(), serde_json::json!({"tramos": segs, "registros": records, "cpic_rellenadas": filled, "chip": chip_n}));
        eprintln!("cromosoma {chrom}: {records} registros, {chip_n} posiciones del chip, {filled} de CPIC como referencia");
    }
    let mut chip_list = String::new();
    let mut full_list = String::new();
    for (k, p) in people.iter().enumerate() {
        let c = files.join(format!("{}.chip.txt", p.sample));
        std::fs::write(&c, formats::render(p, Fmt::TwentyThree, &chip_rows[k], None))?;
        let mut v = String::new();
        v.push_str("##fileformat=VCFv4.2\n");
        let _ = writeln!(v, "##source=OfflineDNAAnalyzer test bench: 1000 Genomes phase 3 genotypes of {} ({}) in pharmacogenes, CPIC positions not in phase 3 written as reference", p.sample, p.pop);
        v.push_str("##reference=GRCh37\n##FORMAT=<ID=GT,Number=1,Type=String,Description=\"Genotype\">\n");
        for c in regs.keys() {
            let _ = writeln!(v, "##contig=<ID={c}>");
        }
        let _ = writeln!(v, "#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\t{}", p.sample);
        let mut lines = std::mem::take(&mut vcf_lines[k]);
        lines.sort_by_key(|l| {
            let mut it = l.split('\t');
            (it.next().and_then(|x| x.parse::<u8>().ok()).unwrap_or(0), it.next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0))
        });
        for l in lines {
            v.push_str(&l);
            v.push('\n');
        }
        let f = files.join(format!("{}.full.vcf", p.sample));
        std::fs::write(&f, v)?;
        let _ = writeln!(chip_list, "{}\t{}", p.sample, c.display());
        let _ = writeln!(full_list, "{}\t{}", p.sample, f.display());
    }
    std::fs::write(dir().join("getrm").join("getrm_chip.tsv"), chip_list)?;
    std::fs::write(dir().join("getrm").join("getrm_full.tsv"), full_list)?;
    std::fs::write(dir().join("getrm").join("files.json"), serde_json::to_vec_pretty(&serde_json::Value::Object(stats))?)?;
    Ok(())
}
