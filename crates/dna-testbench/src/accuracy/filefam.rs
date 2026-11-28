//! Parentesco y Familia con ficheros que ya están en disco (los del PGP y los de GIAB): las
//! mismas funciones que la aplicación (`dna_extras::compare` y `dna_family::analyse`).
//!
//! ```text
//! accuracy pairs --list parejas.tsv --out nombre    caso, fichero A, fichero B, relación esperada
//! accuracy trio --list trios.tsv --out nombre       caso, hijo, padre, madre
//! ```
//!
//! Una línea JSON por caso en `accuracy/<nombre>.jsonl`. Los casos que ya están se saltan;
//! `--fresh` rehace los de la lista y deja como estaban los demás casos del fichero (los de
//! otra lista con el mismo `--out`, como los «comun» de GIAB).

use super::{opt, rel_name, sval, Out};
use dna_core::Genome;
use dna_db::Store;
use serde_json::json;
use std::time::Instant;

fn lines(list: &str) -> std::io::Result<Vec<Vec<String>>> {
    Ok(std::fs::read_to_string(list)?.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(|l| l.split('\t').map(str::to_string).collect()).collect())
}

/// Los casos de la lista (primera columna).
fn cases(rows: &[Vec<String>]) -> std::collections::HashSet<String> {
    rows.iter().filter_map(|r| r.first().cloned()).collect()
}

pub fn pairs(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--list").ok_or_else(|| std::io::Error::other("falta --list"))?;
    let name = opt(args, "--out").ok_or_else(|| std::io::Error::other("falta --out"))?;
    let rows = lines(list)?;
    let mut out = Out::open_redo(&format!("{name}.jsonl"), args.iter().any(|a| a == "--fresh"), &cases(&rows))?;
    let mut cache_a: Option<(String, Genome)> = None;
    let n = rows.len();
    for (k, r) in rows.iter().enumerate() {
        let (Some(case), Some(a), Some(b)) = (r.first(), r.get(1), r.get(2)) else { continue };
        if out.done.contains(case) {
            continue;
        }
        let t = Instant::now();
        let open = |p: &str| Genome::open(std::path::Path::new(p)).map_err(|e| std::io::Error::other(format!("{p}: {e}")));
        if cache_a.as_ref().is_none_or(|(p, _)| p != a) {
            cache_a = Some((a.clone(), open(a)?));
        }
        let ga = &cache_a.as_ref().unwrap().1;
        let (fa, ba, sa) = (format!("{:?}", ga.format), format!("{:?}", ga.build), ga.sparse);
        let gb = &open(b)?;
        let res = dna_extras::compare(ga, gb, store);
        let mut v = json!({"case": case, "a": a, "b": b, "kind": r.get(3), "format_a": fa, "build_a": ba, "sparse_a": sa,
            "format_b": format!("{:?}", gb.format), "build_b": format!("{:?}", gb.build), "sparse_b": gb.sparse});
        match res {
            Ok(rep) => {
                let segs = |rel: dna_health::classic::Reliability| rep.segments.iter().filter(|x| x.reliability == rel).count();
                for (key, val) in [
                    ("relationship", sval(&rep.relationship)), ("alternatives", sval(&rep.alternatives)), ("reliability", json!(rel_name(rep.reliability))),
                    ("reasons", sval(&rep.reasons)), ("markers", json!(rep.markers)), ("discordant", json!(rep.discordant)), ("kinship", json!(rep.kinship)),
                    ("ibs0", json!(rep.ibs0)), ("total_cm", json!(rep.total_cm)), ("count", json!(rep.count)), ("longest_cm", json!(rep.longest_cm)),
                    ("full_cm", json!(rep.full_cm)), ("segments", json!(rep.segments.len())), ("segments_good", json!(segs(dna_health::classic::Reliability::Good))),
                ] {
                    v[key] = val;
                }
            }
            Err(e) => v["error"] = json!(e.to_string()),
        }
        v["seconds"] = json!(t.elapsed().as_secs_f64());
        out.write(&v)?;
        eprintln!("[parejas] {}/{n} {case} {} {:.1} s", k + 1, v.get("relationship").cloned().unwrap_or_default(), t.elapsed().as_secs_f64());
    }
    Ok(())
}

pub fn trio(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--list").ok_or_else(|| std::io::Error::other("falta --list"))?;
    let name = opt(args, "--out").ok_or_else(|| std::io::Error::other("falta --out"))?;
    let rows = lines(list)?;
    let mut out = Out::open_redo(&format!("{name}.jsonl"), args.iter().any(|a| a == "--fresh"), &cases(&rows))?;
    use dna_family::{Member, Role};
    for r in rows {
        let (Some(case), Some(c)) = (r.first(), r.get(1)) else { continue };
        if out.done.contains(case) {
            continue;
        }
        let t = Instant::now();
        let open = |p: &str| Genome::open(std::path::Path::new(p)).map_err(|e| std::io::Error::other(format!("{p}: {e}")));
        let you = open(c)?;
        let gf = r.get(2).filter(|p| !p.is_empty() && *p != "-").map(|p| open(p)).transpose()?;
        let gm = r.get(3).filter(|p| !p.is_empty() && *p != "-").map(|p| open(p)).transpose()?;
        let mut members = Vec::new();
        if let Some(g) = &gf {
            members.push(Member { id: 1, label: "padre".into(), role: Role::Father, genome: g });
        }
        if let Some(g) = &gm {
            members.push(Member { id: 2, label: "madre".into(), role: Role::Mother, genome: g });
        }
        let rep = dna_family::analyse(&you, None, &members, store, "es");
        let ph = rep.phase.as_ref();
        let pair_rel = |id: u32| rep.pairs.iter().find(|p| p.a == 0 && p.b == id).map(|p| match &p.kinship {
            Some(k) => json!({"relationship": sval(&k.relationship), "reliability": rel_name(k.reliability), "kinship": k.kinship, "markers": k.markers, "ibs0": k.ibs0}),
            None => json!({"error": sval(&p.error)}),
        });
        out.write(&json!({
            "case": case, "child": c, "father": r.get(2), "mother": r.get(3), "sparse": you.sparse,
            "parents_confirmed": ph.map(|p| sval(&p.parents_confirmed)), "phase_reliability": ph.and_then(|p| p.reliability).map(rel_name),
            "phase_reasons": ph.map(|p| sval(&p.reasons)), "compared": ph.map(|p| p.compared), "het": ph.map(|p| p.het), "phased": ph.map(|p| p.phased),
            "inconsistent": ph.map(|p| p.inconsistent),
            "chroms": ph.map(|p| p.chroms.iter().map(|c| json!([c.chrom, c.compared, c.het, c.phased, c.inconsistent, rel_name(c.reliability)])).collect::<Vec<_>>()),
            "kin_father": pair_rel(1), "kin_mother": pair_rel(2),
            "origins": ph.map(|p| p.origins.iter().map(|o| json!({"genes": o.genes, "chrom": o.chrom, "pos": o.pos, "origin": sval(&o.origin), "reliability": rel_name(o.reliability),
                "father_copies": o.father_copies, "mother_copies": o.mother_copies, "copies": o.copies})).collect::<Vec<_>>()),
            "seconds": t.elapsed().as_secs_f64(),
        }))?;
        eprintln!("[trío] {case} {:.0} s", t.elapsed().as_secs_f64());
    }
    Ok(())
}
