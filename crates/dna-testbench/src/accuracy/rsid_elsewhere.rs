//! Filas de ClinVar cuyo rsid nombra en el fichero una línea de otra posición (la del fichero,
//! movida a GRCh37 con las cadenas del programa, `findings::ToDbBuild`): lo que se dejó de
//! tomar con la regla del 28-nov (`findings::file_lines`) y lo que se sigue tomando (las I/D de
//! un chip, la mitocondria y lo que se recupera).
//!
//! `accuracy rsid-elsewhere --list lista.tsv --out nombre`
//!
//! La lista, como la de `accuracy files` (identificador, tabulador, ruta). Escribe
//! `accuracy/<nombre>.tsv`: una línea por fichero y fila de ClinVar GRCh37, con la línea del
//! fichero, la distancia, el genotipo y si `file_lines` la toma ahora.

use super::{dir, opt};
use dna_core::{Build, Chrom, Genome};
use dna_db::Store;
use dna_health::findings::{dosage, file_lines, ToDbBuild};
use std::collections::HashMap;
use std::fmt::Write as _;

struct Row {
    chrom: u8,
    pos: u32,
    reference: String,
    alt: String,
    vid: Option<i64>,
    sig: String,
    stars: i64,
    genes: String,
    af: Option<f64>,
}

fn chrom_of(c: u8) -> Option<Chrom> {
    match c {
        1..=22 => Chrom::autosome(c),
        23 => Some(Chrom::X),
        24 => Some(Chrom::Y),
        25 => Some(Chrom::MT),
        _ => None,
    }
}

pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    let list = opt(args, "--list").ok_or_else(|| std::io::Error::other("falta --list"))?;
    let name = opt(args, "--out").ok_or_else(|| std::io::Error::other("falta --out"))?;
    let conn = store.open("clinvar_grch37").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("falta clinvar_grch37"))?;
    let mut by_rsid: HashMap<u32, Vec<Row>> = HashMap::new();
    {
        let mut st = conn.prepare("SELECT chrom, pos, ref, alt, rsid, vid, sig, stars, genes, af FROM variant WHERE rsid IS NOT NULL").map_err(std::io::Error::other)?;
        let mut q = st.query([]).map_err(std::io::Error::other)?;
        while let Some(r) = q.next().map_err(std::io::Error::other)? {
            let rs: i64 = r.get(4).map_err(std::io::Error::other)?;
            let Ok(rs) = u32::try_from(rs) else { continue };
            by_rsid.entry(rs).or_default().push(Row {
                chrom: r.get(0).map_err(std::io::Error::other)?,
                pos: r.get(1).map_err(std::io::Error::other)?,
                reference: r.get(2).map_err(std::io::Error::other)?,
                alt: r.get(3).map_err(std::io::Error::other)?,
                vid: r.get(5).map_err(std::io::Error::other)?,
                sig: r.get(6).map_err(std::io::Error::other)?,
                stars: r.get(7).map_err(std::io::Error::other)?,
                genes: r.get::<_, Option<String>>(8).map_err(std::io::Error::other)?.unwrap_or_default(),
                af: r.get(9).map_err(std::io::Error::other)?,
            });
        }
    }
    let mut recs: Vec<(String, Option<(u8, u32)>, (u8, u32))> = Vec::new();
    let head = String::from("id\tbuild\trsid\tline_chrom\tline_pos\tline_pos37\trow_chrom\trow_pos\tdiff\tgenotype\tchip_indel\ttaken_now\tcopies\tref\talt\tvid\tsig\tstars\tgenes\taf\tref_line\tref_row\n");
    let mut lifts: HashMap<Build, Option<ToDbBuild>> = HashMap::new();
    for line in std::fs::read_to_string(list)?.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let Some((id, rest)) = line.split_once('\t') else { continue };
        let path = rest.split('\t').next().unwrap_or(rest);
        let g = match Genome::open(std::path::Path::new(path)) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("{id}: no se abre ({e})");
                continue;
            }
        };
        let to_db = lifts.entry(g.build).or_insert_with(|| ToDbBuild::load(store, g.build, Build::GRCh37)).as_ref();
        let mut n = 0;
        for v in g.variants.iter().filter(|v| v.genotype.is_called()) {
            let Some(rows) = v.rsid.and_then(|rs| by_rsid.get(&rs)) else { continue };
            // La línea del rsid es la que da `Genome::by_rsid` (la primera leída).
            if v.rsid.and_then(|rs| g.by_rsid(rs)).is_none_or(|w| !std::ptr::eq(w, v)) {
                continue;
            }
            let p37 = if g.build == Build::GRCh37 { Some(v.pos) } else { to_db.and_then(|t| t.map(v.chrom.index(), v.pos)).filter(|x| x.0 == v.chrom.index()).map(|x| x.1) };
            for r in rows {
                let Some(chrom) = chrom_of(r.chrom) else { continue };
                if chrom == v.chrom && p37 == Some(r.pos) {
                    continue;
                }
                // Con el mismo ensamblaje, una línea en la posición de ClinVar manda sobre la del rsid.
                if g.build == Build::GRCh37 && !g.at(chrom, r.pos).is_empty() {
                    continue;
                }
                let taken = file_lines(&g, chrom, r.pos, v.rsid.map(i64::from), Build::GRCh37, to_db).iter().any(|w| std::ptr::eq(*w, v));
                let alleles = v.genotype.alleles();
                let indel = !alleles.is_empty() && alleles.iter().all(|a| a.is_chip_indel());
                let copies = dosage(v, &r.reference, &r.alt).map(|d| format!("{}{}", d.0, if d.1 { "f" } else { "" })).unwrap_or_else(|| "-".into());
                let diff = match (p37, chrom == v.chrom) {
                    (Some(p), true) => (i64::from(p) - i64::from(r.pos)).to_string(),
                    _ => String::new(),
                };
                let mut s = String::new();
                let _ = write!(
                    s,
                    "{id}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{diff}\t{}\t{}\t{}\t{copies}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    g.build,
                    v.rsid.unwrap_or(0),
                    v.chrom,
                    v.pos,
                    p37.map(|p| p.to_string()).unwrap_or_default(),
                    chrom,
                    r.pos,
                    v.genotype.display(),
                    u8::from(indel),
                    u8::from(taken),
                    r.reference,
                    r.alt,
                    r.vid.map(|x| x.to_string()).unwrap_or_default(),
                    r.sig,
                    r.stars,
                    r.genes,
                    r.af.map(|x| x.to_string()).unwrap_or_default(),
                );
                recs.push((s, p37.map(|p| (v.chrom.index(), p)), (r.chrom, r.pos)));
                n += 1;
            }
        }
        eprintln!("{id}: {:?} {:?}, {n} filas con el rsid en otra posición", g.format, g.build);
    }
    // La base de referencia de GRCh37 en la posición de la línea y en la de ClinVar, de las
    // tablas que la tienen (las que puede usar el programa): 1000 Genomes, gnomAD, CADD y ClinVar.
    let mut wanted: Vec<(u8, u32)> = recs.iter().flat_map(|r| r.1.into_iter().chain(std::iter::once(r.2))).collect();
    wanted.sort_unstable();
    wanted.dedup();
    let mut refs: HashMap<(u8, u32), std::collections::BTreeSet<String>> = HashMap::new();
    for t in ["thousand_genomes", "gnomad_exomes", "cadd_grch37"] {
        if let Ok(Some(tab)) = store.table(t) {
            for r in tab.lookup(&wanted)? {
                refs.entry((r.chrom, r.pos)).or_default().insert(format!("{}:{t}", dna_db::postable::code_base(r.reference)));
            }
        }
    }
    {
        let mut st = conn.prepare("SELECT ref FROM variant WHERE chrom = ?1 AND pos = ?2 AND length(ref) = 1 AND lifted_from IS NULL").map_err(std::io::Error::other)?;
        for &(c, p) in &wanted {
            let got: Vec<String> = st.query_map(rusqlite::params![c, p], |r| r.get(0)).map_err(std::io::Error::other)?.flatten().collect();
            for b in got {
                refs.entry((c, p)).or_default().insert(format!("{b}:clinvar"));
            }
        }
    }
    let show = |k: &(u8, u32)| refs.get(k).map(|s| s.iter().cloned().collect::<Vec<_>>().join(",")).unwrap_or_default();
    let mut s = head;
    for (line, l37, row) in &recs {
        let _ = writeln!(s, "{line}\t{}\t{}", l37.as_ref().map(show).unwrap_or_default(), show(row));
    }
    std::fs::create_dir_all(dir())?;
    let p = dir().join(format!("{name}.tsv"));
    std::fs::write(&p, s)?;
    eprintln!("{}", p.display());
    Ok(())
}
