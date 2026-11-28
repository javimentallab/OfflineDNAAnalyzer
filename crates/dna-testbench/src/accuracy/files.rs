//! Salud, Fármacos y Rasgos con ficheros de verdad (los de personas del Personal Genome
//! Project, los de GIAB o los escritos para las muestras de GeT-RM): cada fichero se abre como
//! lo abre la aplicación y se pasa por los apartados con `run::section`, las mismas funciones
//! que usa la aplicación. Se guarda el informe entero de cada apartado (lo que recibe la
//! interfaz) y la comparación con la verdad la hacen los guiones de `tools/accuracy/`.
//!
//! `accuracy files --list lista.tsv --out nombre [--sections health,drugs,traits] [--imputed] [--fresh]`
//!
//! La lista tiene una línea por fichero: identificador, tabulador, ruta. Los informes quedan
//! en `accuracy/<nombre>/<identificador>.json`; los ya hechos se saltan (salvo con `--fresh`).

use super::{dir, opt};
use dna_core::Genome;
use dna_db::Store;
use serde_json::json;
use std::fmt::Write as _;
use std::time::Instant;

/// `accuracy chip-sites --list lista.tsv --out nombre`: lo que lee el programa de cada fichero,
/// con la posición del fichero y la de GRCh37 (las de build 36 pasadas con `liftover_grch36`,
/// las de GRCh38 con `liftover_grch38`) y la base de referencia de GRCh37 cuando la tabla de 1000
/// Genomes la tiene, para compararlo posición a posición con un genoma completo:
/// `accuracy/<nombre>/<identificador>.sites.tsv`. La mitocondria, en la rCRS: un fichero que la
/// numera sobre la secuencia Yoruba (el build 36 de 23andMe) se pasa a la rCRS
/// (`prepare::mt_yoruba`).
pub fn sites(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--list").ok_or_else(|| std::io::Error::other("falta --list"))?;
    let name = opt(args, "--out").ok_or_else(|| std::io::Error::other("falta --out"))?;
    let out = dir().join(name);
    std::fs::create_dir_all(&out)?;
    let lift = |id: &str| store.open(id).ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok());
    let (l36, l38) = (lift("liftover_grch36"), lift("liftover_grch38"));
    let rcrs = crate::prepare::rcrs(store)?;
    // id -> (cromosoma, posición del fichero, posición en GRCh37, rsid, genotipo)
    let mut all: Vec<(String, Vec<(u8, u32, Option<u32>, Option<u32>, String)>)> = Vec::new();
    for line in std::fs::read_to_string(list)?.lines().filter(|l| !l.trim().is_empty()) {
        let Some((id, rest)) = line.split_once('\t') else { continue };
        let path = rest.split('\t').next().unwrap_or(rest);
        let g = match Genome::open(std::path::Path::new(path)) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("{id}: no se abre ({e})");
                continue;
            }
        };
        let l = match g.build {
            dna_core::Build::GRCh36 => l36.as_ref(),
            dna_core::Build::GRCh38 => l38.as_ref(),
            _ => None,
        };
        let calls: Vec<(u32, u8)> = g.variants.iter().filter(|v| v.chrom == dna_core::Chrom::MT).filter_map(|v| crate::prepare::mt_call(&v.genotype.display()).map(|b| (v.pos, b))).collect();
        let yoruba = crate::prepare::mt_yoruba(&calls, &rcrs);
        let rows: Vec<_> = g
            .variants
            .iter()
            .map(|v| {
                let c = v.chrom.index();
                let pos37 = match (g.build, l, c) {
                    (_, _, 25) => crate::prepare::mt_on_rcrs(v.pos, yoruba),
                    (dna_core::Build::GRCh37, _, _) => Some(v.pos),
                    (_, Some(l), _) => l.map(c, v.pos).filter(|x| x.0 == c).map(|x| x.1),
                    _ => None,
                };
                (c, v.pos, pos37, v.rsid, v.genotype.display())
            })
            .collect();
        eprintln!("{id}: {:?} {:?}, {} posiciones, {} sin GRCh37{}", g.format, g.build, rows.len(), rows.iter().filter(|r| r.2.is_none()).count(), if yoruba { ", mitocondria Yoruba pasada a la rCRS" } else { "" });
        all.push((id.to_string(), rows));
    }
    let mut wanted: Vec<(u8, u32)> = all.iter().flat_map(|(_, r)| r.iter().filter_map(|x| x.2.map(|p| (x.0, p)))).collect();
    wanted.sort_unstable();
    wanted.dedup();
    let mut reference: std::collections::HashMap<(u8, u32), &'static str> = std::collections::HashMap::new();
    if let Ok(Some(t)) = store.table("thousand_genomes") {
        for r in t.lookup(&wanted)? {
            reference.entry((r.chrom, r.pos)).or_insert(dna_db::postable::code_base(r.reference));
        }
    }
    eprintln!("{} posiciones distintas, {} con la referencia de 1000 Genomes", wanted.len(), reference.len());
    for (id, rows) in all {
        let mut s = String::with_capacity(rows.len() * 30);
        s.push_str("#chrom\tpos\tpos37\trsid\tgenotype\tref37\n");
        for (c, pos, p37, rs, gt) in rows {
            let rf = p37.and_then(|p| reference.get(&(c, p))).copied().unwrap_or("");
            let p37 = p37.map(|p| p.to_string()).unwrap_or_default();
            let rs = rs.map(|r| r.to_string()).unwrap_or_default();
            let _ = writeln!(s, "{c}\t{pos}\t{p37}\t{rs}\t{gt}\t{rf}");
        }
        std::fs::write(out.join(format!("{id}.sites.tsv")), s)?;
    }
    Ok(())
}

pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--list").ok_or_else(|| std::io::Error::other("falta --list"))?;
    let name = opt(args, "--out").ok_or_else(|| std::io::Error::other("falta --out"))?;
    let sections: Vec<String> = opt(args, "--sections").unwrap_or("health,drugs,traits").split(',').map(str::to_string).collect();
    let imputed = args.iter().any(|a| a == "--imputed");
    let fresh = args.iter().any(|a| a == "--fresh");
    let out = dir().join(name);
    std::fs::create_dir_all(&out)?;
    let text = std::fs::read_to_string(list)?;
    // Identificador y ruta (las columnas que siga habiendo detrás de la ruta no se usan).
    let rows: Vec<(&str, &str)> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .map(|(id, rest)| (id, rest.split('\t').next().unwrap_or(rest)))
        .collect();
    let n = rows.len();
    for (k, (id, path)) in rows.into_iter().enumerate() {
        let target = out.join(format!("{id}{}.json", if imputed { ".imp" } else { "" }));
        if !fresh && target.exists() {
            continue;
        }
        let t = Instant::now();
        let g = match Genome::open(std::path::Path::new(path)) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("[{name}] {}/{n} {id}: no se abre ({e})", k + 1);
                std::fs::write(&target, serde_json::to_vec(&json!({"id": id, "path": path, "open_error": e.to_string()}))?)?;
                continue;
            }
        };
        let only: Vec<&str> = sections.iter().map(String::as_str).collect();
        let (runs, impute_error) = if imputed {
            match crate::run::impute(&g, store) {
                Ok((full, found)) => (crate::run::all(&g, Some((&full, &found)), store, "es", Some(&only)), None),
                Err(e) => (vec![], Some(e)),
            }
        } else {
            (crate::run::all(&g, None, store, "es", Some(&only)), None)
        };
        let errs: Vec<String> = runs.iter().filter_map(|s| s.error.as_ref().map(|e| format!("{}: {e}", s.section))).collect();
        let v = json!({
            "id": id, "path": path, "imputed": imputed, "impute_error": impute_error,
            "format": format!("{:?}", g.format), "build": format!("{:?}", g.build), "sex": format!("{:?}", g.sex),
            "variants": g.variants.len(), "summary": g.summary(), "sections": runs, "seconds": t.elapsed().as_secs_f64(),
        });
        std::fs::write(&target, serde_json::to_vec(&v)?)?;
        eprintln!("[{name}] {}/{n} {id} {:.0} s {}", k + 1, t.elapsed().as_secs_f64(), errs.join(" | "));
    }
    Ok(())
}
