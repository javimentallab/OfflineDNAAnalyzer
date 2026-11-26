//! Imputación: lo que deduce el programa desde un chip, para compararlo con el genoma completo
//! de la misma persona (`tools/accuracy/impute_compare.py`).
//!
//! `accuracy impute --list lista.tsv --out nombre [--chroms 20,21,22]`
//!
//! Cada fichero se abre como lo abre el programa y se imputa con `dna_impute::impute` y las
//! opciones de la aplicación salvo dos, que solo cambian lo que se guarda, no lo que se calcula:
//! se guardan también los genotipos deducidos iguales a la referencia (`keep_reference`) y los
//! de probabilidad por debajo del 90 % (`min_prob` 0; la aplicación los descarta). Así se ve
//! cada posición que el programa podría deducir y se aplica aquí su mismo corte. Solo unos
//! cromosomas (por defecto 20, 21 y 22: un 5 % de las posiciones del panel), porque cada uno se
//! imputa por separado y el resultado de uno no depende de los demás.
//!
//! Escribe `accuracy/<nombre>/<id>.imp.tsv.gz`: cromosoma, posición GRCh37, referencia,
//! alternativo, copias deducidas del alternativo, probabilidad y frecuencia del alternativo en
//! las 2.504 personas del panel. Solo las posiciones que el fichero no leyó.

use super::{dir, opt};
use dna_core::Genome;
use dna_db::panel::Panel;
use dna_db::Store;
use serde_json::json;
use std::collections::HashMap;
use std::io::Write;
use std::time::Instant;

pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--list").ok_or_else(|| std::io::Error::other("falta --list"))?;
    let name = opt(args, "--out").ok_or_else(|| std::io::Error::other("falta --out"))?;
    let chroms: Vec<u8> = opt(args, "--chroms").unwrap_or("20,21,22").split(',').filter_map(|c| c.parse().ok()).collect();
    let fresh = args.iter().any(|a| a == "--fresh");
    let out = dir().join(name);
    std::fs::create_dir_all(&out)?;
    // Frecuencia y alelos de cada sitio del panel, por cromosoma.
    let pdir = store.panel_dir("imputation_panel");
    let mut sites: HashMap<u8, HashMap<u32, Option<(u8, u8, f32)>>> = HashMap::new();
    for &c in &chroms {
        let t = Instant::now();
        let mut p = Panel::open(&pdir, c)?;
        let nh = p.n_haps as f32;
        let mut m: HashMap<u32, Option<(u8, u8, f32)>> = HashMap::with_capacity(p.sites.len());
        for i in 0..p.sites.len() {
            let s = p.sites[i];
            let ones: u32 = p.site_bits(i)?.iter().map(|b| b.count_ones()).sum();
            // Dos sitios en la misma posición (multialélica partida): no se sabe a cuál va el
            // genotipo deducido sin el alternativo; se deja fuera.
            m.entry(s.pos).and_modify(|e| *e = None).or_insert(Some((s.reference, s.alt, ones as f32 / nh)));
        }
        eprintln!("panel del cromosoma {c}: {} sitios, {:.0} s", m.len(), t.elapsed().as_secs_f64());
        sites.insert(c, m);
    }
    let text = std::fs::read_to_string(list)?;
    let rows: Vec<(&str, &str)> = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(id, rest)| (id, rest.split('\t').next().unwrap_or(rest))).collect();
    let mut summary = super::Out::open(&format!("{name}.jsonl"), fresh)?;
    for (id, path) in rows {
        let target = out.join(format!("{id}.imp.tsv.gz"));
        if !fresh && target.exists() {
            continue;
        }
        let t = Instant::now();
        let g = match Genome::open(std::path::Path::new(path)) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("{id}: no se abre ({e})");
                continue;
            }
        };
        let opt = dna_impute::Options {
            keep_reference_at: std::sync::Arc::new(crate::run::imputation_sites(store)),
            keep_reference: true,
            min_prob: 0.0,
            chromosomes: Some(chroms.clone()),
            ..Default::default()
        };
        let (imp, stats) = dna_impute::impute(&g, store, &opt, &|_, _| {}, &|| false).map_err(|e| std::io::Error::other(e.to_string()))?;
        let secs = t.elapsed().as_secs_f64();
        let base = |c: u8| ['A', 'C', 'G', 'T'].get(c as usize).copied().unwrap_or('N');
        let mut w = flate2::write::GzEncoder::new(std::io::BufWriter::new(std::fs::File::create(&target)?), flate2::Compression::fast());
        writeln!(w, "#chrom\tpos\tref\talt\tcopies\tprob\taf")?;
        let mut n = 0u64;
        let mut typed = 0u64;
        for v in &imp.variants {
            let c = v.chrom.index();
            let Some(m) = sites.get(&c) else { continue };
            if v.imputed.is_none() {
                typed += 1;
                continue;
            }
            let Some(Some((r, a, af))) = m.get(&v.pos) else { continue };
            let gt = v.genotype.display();
            let copies = gt.chars().filter(|&x| x == base(*a)).count();
            writeln!(w, "{c}\t{}\t{}\t{}\t{copies}\t{:.4}\t{:.5}", v.pos, base(*r), base(*a), v.imputed.unwrap_or(0.0), af)?;
            n += 1;
        }
        w.finish()?.flush()?;
        summary.write(&json!({"case": id, "id": id, "path": path, "build": format!("{:?}", g.build), "format": format!("{:?}", g.format),
            "typed_used": stats.typed_used, "deduced": n, "typed_in_output": typed, "impute_seconds": secs, "chroms": chroms}))?;
        eprintln!("[imputación] {id}: {n} posiciones deducidas, {} leídas usadas, {secs:.0} s", stats.typed_used);
    }
    Ok(())
}
