//! Extras y Familia con personas de 1000 Genomes: sexo, parentesco, tramos de homocigosis y la
//! separación de las dos copias con los ficheros de los padres. Las familias son las que publica
//! 1000 Genomes: las 31 personas emparentadas que quedaron fuera de las 2.504 de la fase 3
//! (`20140625_related_individuals.txt`), cuyos genotipos están aparte
//! (`supporting/related_samples_vcf`), y sus parientes, que sí están entre las 2.504.
//!
//! ```text
//! accuracy kgfam build [--per-pop 10]      genotipos en las posiciones del chip (caché)
//! accuracy kgfam sex                       las 2.535 personas
//! accuracy kgfam roh                       las elegidas por población (--per-pop)
//! accuracy kgfam kinship                   parejas emparentadas y no emparentadas
//! accuracy kgfam family                    los 4 tríos (padre, madre e hijo)
//! ```
//!
//! Posiciones: las del chip del banco (las de `prepare`, `truth/HG00096.tsv`, y las autosómicas
//! que `prepare` no escribe, `prepare::chip_sites`, sin genotipo) en los autosomas y el Y; en el X, todas las del chip que tiene el VCF del X de la fase 3 (`prepare`
//! solo baja unos tramos del X: con ellos el sexo no llega a Fiable). Autosomas de las 2.504, del
//! panel de imputación (donde el panel no tiene la variante, lo mismo que escribe `prepare` para
//! todos, de las frecuencias de 1000 Genomes); de las 31 emparentadas, de su VCF, en las mismas
//! posiciones y con la misma regla (si su VCF no tiene la posición, la referencia). Sin
//! mitocondria (no la usa ninguna de estas medidas).
//!
//! Cada persona se escribe en memoria en el formato pedido (`formats::render`) y se lee con el
//! lector del programa (`reader::read_text`), así que pasa por lo mismo que un fichero.

use super::{dir, opt, opt_num, rel_name, sval, Out};
use crate::formats::{self, Fmt};
use crate::people::Person;
use crate::prepare::gt_letters;
use crate::truth::Row;
use crate::{paths, prepare, tabix};
use dna_core::Genome;
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use flate2::read::MultiGzDecoder;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const RELATED_DIR: &str = "supporting/related_samples_vcf";
pub const RELATED_PANEL: &str = "related_samples_panel.20140910.ALL.panel";

fn related_vcf(chrom: &str) -> String {
    if chrom == "Y" {
        "ALL.chrY.phase3_integrated_v2a_related_samples.20130502.genotypes.vcf.gz".into()
    } else {
        format!("ALL.chr{chrom}.phase3_shapeit2_mvncall_integrated_v5_related_samples.20130502.genotypes.vcf.gz")
    }
}

fn cache() -> PathBuf {
    dir().join("kgfam")
}

fn related_dir() -> PathBuf {
    paths::kg_dir().join("related")
}

/// Una persona de 1000 Genomes: de las 2.504 (`index` en el panel) o de las 31 emparentadas.
#[derive(Clone, Debug)]
pub struct Sample {
    pub sample: String,
    pub pop: String,
    pub super_pop: String,
    pub male: bool,
    pub index: Option<usize>,
}

impl Sample {
    fn person(&self) -> Person {
        Person { sample: self.sample.clone(), pop: self.pop.clone(), super_pop: self.super_pop.clone(), sex: if self.male { "male" } else { "female" }.into(), index: self.index.unwrap_or(0) }
    }
}

/// Relación publicada entre dos personas.
#[derive(Clone, Debug)]
pub struct Relation {
    pub a: String,
    pub b: String,
    /// `parent_child`, `siblings`, `second_degree`, `spouses` (padres de un trío),
    /// `siblings_deduced` (dos hermanos de la misma persona), `unrelated`, `unrelated_other_pop`.
    pub kind: String,
}

/// Las 2.535 personas.
pub fn samples() -> std::io::Result<Vec<Sample>> {
    let mut out: Vec<Sample> = super::kg_list()?
        .into_iter()
        .map(|p| Sample { sample: p.sample, pop: p.pop, super_pop: p.super_pop, male: p.male, index: Some(p.index) })
        .collect();
    let p = related_dir().join(RELATED_PANEL);
    tabix::fetch_file(&format!("{}/{RELATED_DIR}/{RELATED_PANEL}", prepare::KG), &p)?;
    for l in std::fs::read_to_string(&p)?.lines() {
        let c: Vec<&str> = l.split('\t').map(str::trim).collect();
        if c.len() >= 4 && !c[0].is_empty() && c[0] != "sample" {
            out.push(Sample { sample: c[0].into(), pop: c[1].into(), super_pop: c[2].into(), male: c[3] == "male", index: None });
        }
    }
    Ok(out)
}

/// Las relaciones de la lista de 1000 Genomes (y los padres de cada trío como pareja).
pub fn relations() -> std::io::Result<Vec<Relation>> {
    super::related()?;
    let text = std::fs::read_to_string(paths::kg_dir().join(super::RELATED_FILE))?;
    let mut out = Vec::new();
    let mut sib_of: HashMap<String, Vec<String>> = HashMap::new();
    for l in text.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').map(str::trim).collect();
        if c.len() < 4 {
            continue;
        }
        let s = c[0].to_string();
        let Some((kind, who)) = c[3].split_once(':') else { continue };
        let who: Vec<String> = who.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
        match kind.trim() {
            "trio" if who.len() == 2 => {
                out.push(Relation { a: s.clone(), b: who[0].clone(), kind: "parent_child".into() });
                out.push(Relation { a: s.clone(), b: who[1].clone(), kind: "parent_child".into() });
                out.push(Relation { a: who[0].clone(), b: who[1].clone(), kind: "spouses".into() });
            }
            "Parent" => out.extend(who.iter().map(|w| Relation { a: s.clone(), b: w.clone(), kind: "parent_child".into() })),
            "Sibling" => {
                for w in &who {
                    out.push(Relation { a: s.clone(), b: w.clone(), kind: "siblings".into() });
                    sib_of.entry(w.clone()).or_default().push(s.clone());
                }
            }
            "Second Order" => out.extend(who.iter().map(|w| Relation { a: s.clone(), b: w.clone(), kind: "second_degree".into() })),
            _ => {}
        }
    }
    for v in sib_of.values() {
        for i in 0..v.len() {
            for j in i + 1..v.len() {
                out.push(Relation { a: v[i].clone(), b: v[j].clone(), kind: "siblings_deduced".into() });
            }
        }
    }
    Ok(out)
}

/// Los tríos: (hijo, padre, madre).
pub fn trios(all: &HashMap<String, Sample>) -> std::io::Result<Vec<(String, String, String)>> {
    super::related()?;
    let text = std::fs::read_to_string(paths::kg_dir().join(super::RELATED_FILE))?;
    let mut out = Vec::new();
    for l in text.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').map(str::trim).collect();
        if let Some(who) = c.get(3).and_then(|r| r.strip_prefix("trio:")) {
            let w: Vec<&str> = who.split(',').map(str::trim).collect();
            if w.len() == 2 {
                let male0 = all.get(w[0]).is_some_and(|s| s.male);
                let (f, m) = if male0 { (w[0], w[1]) } else { (w[1], w[0]) };
                out.push((c[0].to_string(), f.to_string(), m.to_string()));
            }
        }
    }
    Ok(out)
}

/// Una posición de la caché.
#[derive(Clone, Debug)]
struct Site {
    chrom: u8,
    pos: u32,
    rsid: Option<u32>,
    internal: Option<u32>,
    reference: char,
    alt: char,
}

fn read_sites(p: &Path) -> std::io::Result<Vec<Site>> {
    let mut out = Vec::new();
    for l in std::fs::read_to_string(p)?.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 5 || c[0].starts_with('#') {
            continue;
        }
        let ch = |s: &str| s.chars().next().unwrap_or('N');
        out.push(Site {
            chrom: c[0].parse().unwrap_or(0),
            pos: c[1].parse().unwrap_or(0),
            rsid: c[2].strip_prefix("rs").and_then(|n| n.parse().ok()),
            internal: c[2].strip_prefix('i').and_then(|n| n.parse().ok()),
            reference: ch(c[3]),
            alt: ch(c[4]),
        });
    }
    Ok(out)
}

fn write_sites(p: &Path, sites: &[Site]) -> std::io::Result<()> {
    let mut s = String::from("#chrom\tpos37\tid\tref\talt\n");
    for x in sites {
        let id = match (x.rsid, x.internal) {
            (Some(n), _) => format!("rs{n}"),
            (None, Some(n)) => format!("i{n}"),
            _ => ".".into(),
        };
        s.push_str(&format!("{}\t{}\t{id}\t{}\t{}\n", x.chrom, x.pos, x.reference, x.alt));
    }
    std::fs::write(p, s)
}

/// Genotipo en dos bytes: `AG`, `A.` (haploide), `--` (sin lectura).
fn code(letters: &str) -> [u8; 2] {
    let b = letters.as_bytes();
    match b.len() {
        2 => [b[0], b[1]],
        1 => [b[0], b'.'],
        _ => *b"--",
    }
}

fn decode(c: &[u8]) -> String {
    match c {
        [b'-', _] => String::new(),
        [a, b'.'] => (*a as char).to_string(),
        [a, b] => format!("{}{}", *a as char, *b as char),
        _ => String::new(),
    }
}

fn open_gz(p: &Path) -> std::io::Result<Box<dyn BufRead>> {
    Ok(Box::new(BufReader::with_capacity(1 << 20, MultiGzDecoder::new(std::fs::File::open(p)?))))
}

/// Registros de un VCF en las posiciones `want` (solo cambios de una base con un alelo), con
/// las letras de las personas `who` (columna o `None`). Para cada posición, el primero que
/// encaje con `fits(ref, alt)`.
fn scan_vcf(r: &mut dyn BufRead, want: &HashSet<u32>, who: &[String], fits: &dyn Fn(u32, &str, &str) -> bool) -> std::io::Result<HashMap<u32, (char, char, Vec<String>)>> {
    let mut out = HashMap::new();
    let mut cols: Vec<Option<usize>> = Vec::new();
    let mut line = Vec::with_capacity(1 << 16);
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if line.starts_with(b"##") {
            continue;
        }
        if line.starts_with(b"#CHROM") {
            let h = String::from_utf8_lossy(&line);
            let names: Vec<&str> = h.trim_end().split('\t').collect();
            cols = who.iter().map(|s| names.iter().position(|n| n == s)).collect();
            continue;
        }
        // Solo la posición, antes de partir la línea entera.
        let mut it = line.splitn(3, |&c| c == b'\t');
        let _ = it.next();
        let Some(p) = it.next().and_then(|p| std::str::from_utf8(p).ok()).and_then(|p| p.parse::<u32>().ok()) else { continue };
        if !want.contains(&p) || out.contains_key(&p) {
            continue;
        }
        let l = String::from_utf8_lossy(&line);
        let c: Vec<&str> = l.trim_end().split('\t').collect();
        if c.len() < 10 || c[3].len() != 1 || c[4].len() != 1 || !"ACGT".contains(c[3]) || !"ACGT".contains(c[4]) || !fits(p, c[3], c[4]) {
            continue;
        }
        let alleles = [c[3], c[4]];
        let gts = cols.iter().map(|ci| ci.and_then(|i| c.get(i)).map(|g| gt_letters(g, &alleles)).unwrap_or_default()).collect();
        out.insert(p, (c[3].chars().next().unwrap(), c[4].chars().next().unwrap(), gts));
    }
    Ok(out)
}

/// Posiciones del X del chip del banco (build 36) en GRCh37, con su identificador.
fn chip_x(store: &Store) -> std::io::Result<BTreeMap<u32, (Option<u32>, Option<u32>)>> {
    let p = prepare::chip_file().ok_or_else(|| std::io::Error::other("no encuentro el fichero del chip"))?;
    let lift = dna_db::liftover::Liftover::load(&store.open("liftover_grch36").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("liftover_grch36"))?).map_err(std::io::Error::other)?;
    let mut out = BTreeMap::new();
    for l in BufReader::new(std::fs::File::open(p)?).lines() {
        let l = l?;
        let c: Vec<&str> = l.split('\t').map(str::trim).collect();
        if l.starts_with('#') || c.len() < 4 || c[1] != "X" {
            continue;
        }
        let (rs, internal) = if let Some(n) = c[0].strip_prefix('i').and_then(|n| n.parse::<u32>().ok()) {
            (None, Some(n))
        } else {
            (dna_core::parse_rsid(c[0]), None)
        };
        let Ok(pos) = c[2].parse::<u32>() else { continue };
        if let Some((23, p37)) = lift.map(23, pos) {
            out.entry(p37).or_insert((rs, internal));
        }
    }
    Ok(out)
}

/// `kgfam build`: la caché de genotipos.
fn build(store: &Store, args: &[String]) -> std::io::Result<()> {
    let t0 = Instant::now();
    let per_pop = opt_num(args, "--per-pop", 10);
    let all = samples()?;
    let rels = relations()?;
    let chosen = chosen(&all, &rels, per_pop)?;
    let full: Vec<&Sample> = all.iter().filter(|s| chosen.contains(&s.sample)).collect();
    eprintln!("{} personas, {} con todos los autosomas", all.len(), full.len());
    let c = cache();
    std::fs::create_dir_all(c.join("gt"))?;
    let related: Vec<String> = all.iter().filter(|s| s.index.is_none()).map(|s| s.sample.clone()).collect();
    let rdir = related_dir();
    for ch in (1..=22).map(|n: u8| n.to_string()).chain(["X".into(), "Y".into()]) {
        let f = related_vcf(&ch);
        tabix::fetch_file(&format!("{}/{RELATED_DIR}/{f}", prepare::KG), &rdir.join(&f))?;
    }

    // 1. Autosomas y Y: las filas del banco, con las posiciones autosómicas del chip que
    //    `prepare` no escribe (`prepare::chip_sites`; sin genotipo: fuera del panel y con
    //    frecuencias que no lo dicen, aquí tampoco se sabe).
    let template = prepare::with_all_chip_sites(store, crate::truth::read(&crate::truth::path("HG00096"))?)?;
    let auto: Vec<Site> = template.iter().filter(|r| (1..=22).contains(&r.chrom)).map(|r| Site { chrom: r.chrom, pos: r.pos, rsid: r.rsid, internal: r.internal, reference: r.reference, alt: r.alt }).collect();
    let ysites: Vec<Site> = template.iter().filter(|r| r.chrom == 24).map(|r| Site { chrom: 24, pos: r.pos, rsid: r.rsid, internal: r.internal, reference: r.reference, alt: r.alt }).collect();
    let outside: HashMap<(u8, u32), String> = template.iter().filter(|r| (1..=22).contains(&r.chrom)).map(|r| ((r.chrom, r.pos), r.gt.clone())).collect();

    // 2. X: el VCF de la fase 3 entero, leído al vuelo con curl (1,9 GB; solo se guardan las
    //    posiciones del chip), y el de las emparentadas.
    let xmap = chip_x(store)?;
    let want_x: HashSet<u32> = xmap.keys().copied().collect();
    let names: Vec<String> = all.iter().map(|s| s.sample.clone()).collect();
    let xcache = c.join("chrX.chip.tsv.gz");
    let xrec: HashMap<u32, (char, char, Vec<String>)> = if xcache.exists() {
        let mut out = HashMap::new();
        for l in open_gz(&xcache)?.lines() {
            let l = l?;
            let v: Vec<&str> = l.split('\t').collect();
            if v.len() < 3 || v[0].starts_with('#') {
                continue;
            }
            let ch = |s: &str| s.chars().next().unwrap_or('N');
            out.insert(v[0].parse().unwrap_or(0), (ch(v[1]), ch(v[2]), v[3..].iter().map(|g| if *g == "-" { String::new() } else { g.to_string() }).collect()));
        }
        out
    } else {
        eprintln!("leyendo el VCF del X de la fase 3 ({} posiciones del chip)", want_x.len());
        let t = Instant::now();
        let main_names: Vec<String> = all.iter().filter(|s| s.index.is_some()).map(|s| s.sample.clone()).collect();
        // Si ya está bajado entero (`kg/`, p. ej. por tramos en paralelo: el servidor da poco por
        // conexión), de disco; si no, al vuelo con curl.
        let local = paths::kg_dir().join(prepare::X_VCF);
        let main = if local.exists() {
            scan_vcf(&mut *open_gz(&local)?, &want_x, &main_names, &|_, _, _| true)?
        } else {
            let mut child = std::process::Command::new("curl").args(["-s", "-f", "--retry", "3", &format!("{}/{}", prepare::KG, prepare::X_VCF)]).stdout(std::process::Stdio::piped()).spawn()?;
            let stdout = child.stdout.take().ok_or_else(|| std::io::Error::other("curl sin salida"))?;
            let mut r = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(BufReader::with_capacity(1 << 20, stdout)));
            let main = scan_vcf(&mut r, &want_x, &main_names, &|_, _, _| true)?;
            let st = child.wait()?;
            if !st.success() {
                return Err(std::io::Error::other(format!("curl falló ({st}) con el X")));
            }
            main
        };
        eprintln!("X de la fase 3: {} posiciones en {:.0} s", main.len(), t.elapsed().as_secs_f64());
        let mut rr = open_gz(&rdir.join(related_vcf("X")))?;
        let rel = scan_vcf(&mut rr, &want_x, &related, &|p, a, b| main.get(&p).is_some_and(|m| m.0.to_string() == a && m.1.to_string() == b))?;
        let mut out = HashMap::new();
        let mut text = String::from("#pos\tref\talt\t");
        text.push_str(&names.join("\t"));
        text.push('\n');
        for (p, (a, b, g)) in main {
            let mut gts = g;
            let rg = rel.get(&p).map(|x| x.2.clone()).unwrap_or_else(|| vec![String::new(); related.len()]);
            gts.extend(rg);
            text.push_str(&format!("{p}\t{a}\t{b}\t{}\n", gts.iter().map(|g| if g.is_empty() { "-" } else { g.as_str() }).collect::<Vec<_>>().join("\t")));
            out.insert(p, (a, b, gts));
        }
        let mut w = flate2::write::GzEncoder::new(std::fs::File::create(&xcache)?, flate2::Compression::default());
        w.write_all(text.as_bytes())?;
        w.finish()?;
        out
    };
    let mut xpos: Vec<u32> = xrec.keys().copied().collect();
    xpos.sort_unstable();
    let xsites: Vec<Site> = xpos.iter().map(|p| {
        let (rs, internal) = xmap[p];
        let (a, b, _) = &xrec[p];
        Site { chrom: 23, pos: *p, rsid: rs, internal, reference: *a, alt: *b }
    }).collect();

    // 3. Y: el VCF de la fase 3 (en el banco) y el de las emparentadas.
    let want_y: HashSet<u32> = ysites.iter().map(|s| s.pos).collect();
    let ytab: HashMap<u32, (char, char)> = ysites.iter().map(|s| (s.pos, (s.reference, s.alt))).collect();
    let fits_y = |p: u32, a: &str, b: &str| ytab.get(&p).is_some_and(|x| x.0.to_string() == a && x.1.to_string() == b);
    let ymain = scan_vcf(&mut *open_gz(&paths::kg_dir().join(prepare::Y_VCF))?, &want_y, &names, &fits_y)?;
    let yrel = scan_vcf(&mut *open_gz(&rdir.join(related_vcf("Y")))?, &want_y, &names, &fits_y)?;

    // X e Y de todas.
    let xy: Vec<Site> = xsites.iter().chain(ysites.iter()).cloned().collect();
    write_sites(&c.join("sites_xy.tsv"), &xy)?;
    write_sites(&c.join("sites_auto.tsv"), &auto)?;
    for (k, s) in all.iter().enumerate() {
        let mut b = Vec::with_capacity(xy.len() * 2);
        for x in &xsites {
            b.extend_from_slice(&code(&xrec[&x.pos].2[k]));
        }
        for y in &ysites {
            let g = if !s.male {
                String::new()
            } else if s.index.is_some() {
                ymain.get(&y.pos).map(|r| r.2[k].clone()).unwrap_or_default()
            } else {
                yrel.get(&y.pos).map(|r| r.2[k].clone()).unwrap_or_default()
            };
            b.extend_from_slice(&code(&g));
        }
        std::fs::write(c.join("gt").join(format!("{}.xy", s.sample)), b)?;
    }
    eprintln!("X e Y escritos ({} + {} posiciones) en {:.0} s", xsites.len(), ysites.len(), t0.elapsed().as_secs_f64());

    // 4. Autosomas de las elegidas.
    let panel_dir = store.panel_dir("imputation_panel");
    let mut gts: Vec<Vec<u8>> = vec![Vec::with_capacity(auto.len() * 2); full.len()];
    let rel_full: Vec<String> = full.iter().filter(|s| s.index.is_none()).map(|s| s.sample.clone()).collect();
    for chrom in 1..=22u8 {
        let t = Instant::now();
        let mut panel = Panel::open(&panel_dir, chrom)?;
        let mut by_pos: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, s) in panel.sites.iter().enumerate() {
            by_pos.entry(s.pos).or_default().push(i);
        }
        let here: Vec<&Site> = auto.iter().filter(|s| s.chrom == chrom).collect();
        // Sitio del panel de cada fila: el mismo alelo de referencia y alternativo que escribió
        // `prepare` (las filas del banco llevan los del panel cuando está).
        let code_char = |c: u8| ['A', 'C', 'G', 'T'].get(c as usize).copied().unwrap_or('N');
        let pick: Vec<Option<usize>> = here
            .iter()
            .map(|s| by_pos.get(&s.pos).and_then(|c| c.iter().copied().find(|&i| code_char(panel.sites[i].reference) == s.reference && code_char(panel.sites[i].alt) == s.alt)))
            .collect();
        let want: HashSet<u32> = here.iter().zip(&pick).filter(|(_, p)| p.is_some()).map(|(s, _)| s.pos).collect();
        let tab: HashMap<u32, (char, char)> = here.iter().map(|s| (s.pos, (s.reference, s.alt))).collect();
        let rel = if rel_full.is_empty() {
            HashMap::new()
        } else {
            scan_vcf(&mut *open_gz(&rdir.join(related_vcf(&chrom.to_string())))?, &want, &rel_full, &|p, a, b| tab.get(&p).is_some_and(|x| x.0.to_string() == a && x.1.to_string() == b))?
        };
        for (s, pk) in here.iter().zip(&pick) {
            let refref = format!("{0}{0}", s.reference);
            match pk {
                Some(i) => {
                    let bits = panel.site_bits(*i)?.to_vec();
                    let mut rk = 0;
                    for (k, p) in full.iter().enumerate() {
                        let g = match p.index {
                            Some(ix) => {
                                let a = if bit(&bits, 2 * ix) { s.alt } else { s.reference };
                                let b = if bit(&bits, 2 * ix + 1) { s.alt } else { s.reference };
                                format!("{a}{b}")
                            }
                            None => {
                                let g = rel.get(&s.pos).map(|r| r.2[rk].clone()).unwrap_or_else(|| refref.clone());
                                rk += 1;
                                g
                            }
                        };
                        gts[k].extend_from_slice(&code(&g));
                    }
                }
                // Fuera del panel, `prepare` escribe el mismo genotipo para todos (de las
                // frecuencias de 1000 Genomes): el de la plantilla.
                None => {
                    let same = outside.get(&(s.chrom, s.pos)).map(String::as_str).unwrap_or("");
                    for g in gts.iter_mut() {
                        g.extend_from_slice(&code(same));
                    }
                }
            }
        }
        eprintln!("cromosoma {chrom}: {} posiciones, {} en el panel, {} de las emparentadas, {:.0} s", here.len(), want.len(), rel.len(), t.elapsed().as_secs_f64());
    }
    for (k, s) in full.iter().enumerate() {
        std::fs::write(c.join("gt").join(format!("{}.auto", s.sample)), &gts[k])?;
    }
    let mut list = String::from("#sample\tpop\tsuper_pop\tsex\tin_2504\tautosomes\n");
    for s in &all {
        list.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", s.sample, s.pop, s.super_pop, if s.male { "male" } else { "female" }, s.index.is_some(), chosen.contains(&s.sample)));
    }
    std::fs::write(c.join("samples.tsv"), list)?;
    eprintln!("hecho en {:.0} s", t0.elapsed().as_secs_f64());
    Ok(())
}

/// Las personas con autosomas: las de las relaciones y `per_pop` sin parientes de cada
/// población (al azar con semilla fija).
fn chosen(all: &[Sample], rels: &[Relation], per_pop: usize) -> std::io::Result<HashSet<String>> {
    let names: HashSet<&str> = all.iter().map(|s| s.sample.as_str()).collect();
    let mut out: HashSet<String> = HashSet::new();
    for r in rels {
        if names.contains(r.a.as_str()) && names.contains(r.b.as_str()) {
            out.insert(r.a.clone());
            out.insert(r.b.clone());
        }
    }
    // Las de las familias, fuera de la lista antes de barajar (como se eligieron las medidas).
    let list: Vec<super::KgPerson> = super::kg_list()?.into_iter().filter(|p| !out.contains(&p.sample)).collect();
    for p in super::pick(&list, per_pop, 3_2026, &HashSet::new()) {
        out.insert(p.sample);
    }
    Ok(out)
}

/// Lo guardado por `build`.
pub struct Bank {
    pub samples: Vec<Sample>,
    pub by_name: HashMap<String, usize>,
    auto: Vec<Site>,
    xy: Vec<Site>,
    pub chain: dna_db::liftover::Liftover,
}

impl Bank {
    pub fn load(store: &Store) -> std::io::Result<Bank> {
        let c = cache();
        let samples = samples()?;
        let by_name = samples.iter().enumerate().map(|(i, s)| (s.sample.clone(), i)).collect();
        let chain = dna_db::liftover::Liftover::load(&store.open("chain_grch37_38").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("chain_grch37_38"))?).map_err(std::io::Error::other)?;
        Ok(Bank { samples, by_name, auto: read_sites(&c.join("sites_auto.tsv"))?, xy: read_sites(&c.join("sites_xy.tsv"))?, chain })
    }

    pub fn has_autosomes(&self, s: &str) -> bool {
        cache().join("gt").join(format!("{s}.auto")).exists()
    }

    pub fn sample(&self, s: &str) -> Option<&Sample> {
        self.by_name.get(s).map(|&i| &self.samples[i])
    }

    /// Las filas de una persona (autosomas si se pide y están, X e Y).
    pub fn rows(&self, s: &str, autosomes: bool) -> std::io::Result<Vec<Row>> {
        let c = cache().join("gt");
        let mut out = Vec::new();
        let mut add = |sites: &[Site], b: &[u8]| {
            for (k, x) in sites.iter().enumerate() {
                let g = b.get(2 * k..2 * k + 2).map(decode).unwrap_or_default();
                out.push(Row { chrom: x.chrom, pos: x.pos, rsid: x.rsid, internal: x.internal, reference: x.reference, alt: x.alt, gt: g });
            }
        };
        if autosomes {
            let b = std::fs::read(c.join(format!("{s}.auto")))?;
            add(&self.auto, &b);
        }
        let b = std::fs::read(c.join(format!("{s}.xy")))?;
        add(&self.xy, &b);
        Ok(out)
    }

    /// La persona en un formato, leída con el lector del programa.
    pub fn genome(&self, s: &str, f: Fmt, autosomes: bool) -> std::io::Result<Genome> {
        let smp = self.sample(s).ok_or_else(|| std::io::Error::other(format!("{s} no está en 1000 Genomes")))?;
        let rows = self.rows(s, autosomes)?;
        let text = formats::render(&smp.person(), f, &rows, Some(&self.chain));
        let p = dna_core::reader::read_text(std::io::Cursor::new(text.into_bytes())).map_err(|e| std::io::Error::other(e.to_string()))?;
        Ok(Genome::from_parsed(p))
    }
}

/// `kgfam sex`: el sexo de las 2.535 personas, en 23andMe (y una de cada diez en los demás
/// formatos). Solo X e Y: el sexo no mira los autosomas.
fn sex(store: &Store, args: &[String]) -> std::io::Result<()> {
    let bank = Bank::load(store)?;
    let mut out = Out::open("kgfam_sex.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let t = Instant::now();
    for (k, s) in bank.samples.iter().enumerate() {
        let fmts: Vec<Fmt> = if k % 10 == 0 { formats::ALL.to_vec() } else { vec![Fmt::TwentyThree] };
        for f in fmts {
            let case = format!("{}:{}", s.sample, f.key());
            if out.done.contains(&case) {
                continue;
            }
            let g = bank.genome(&s.sample, f, false)?;
            let r = dna_extras::sex::analyse(&g);
            out.write(&json!({
                "case": case, "sample": s.sample, "pop": s.pop, "super_pop": s.super_pop, "truth": if s.male { "male" } else { "female" },
                "in_2504": s.index.is_some(), "format": f.key(), "genome_sex": sval(&g.sex),
                "call": r.findings.first().map(|x| sval(&x.kind)), "reliability": r.findings.first().map(|x| rel_name(x.reliability)),
                "findings": sval(&r.findings), "x_called": r.x_called, "x_het_rate": r.x_het_rate, "y_total": r.y_total, "y_rate": r.y_rate,
            }))?;
        }
    }
    eprintln!("sexo: {:.0} s", t.elapsed().as_secs_f64());
    Ok(())
}

/// `kgfam roh`: el apartado Extras entero (sin imputación) de cada persona con autosomas.
fn roh(store: &Store, args: &[String]) -> std::io::Result<()> {
    let bank = Bank::load(store)?;
    let mut out = Out::open("kgfam_roh.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let fmts: Vec<Fmt> = opt(args, "--formats").map(|v| v.split(',').filter_map(Fmt::from_key).collect()).unwrap_or_else(|| vec![Fmt::TwentyThree]);
    let rels = relations()?;
    let related: HashSet<&str> = rels.iter().flat_map(|r| [r.a.as_str(), r.b.as_str()]).collect();
    let who: Vec<&Sample> = bank.samples.iter().filter(|s| bank.has_autosomes(&s.sample)).collect();
    let n = who.len();
    for (k, s) in who.into_iter().enumerate() {
        for &f in &fmts {
            let case = format!("{}:{}", s.sample, f.key());
            if out.done.contains(&case) {
                continue;
            }
            let t = Instant::now();
            let g = bank.genome(&s.sample, f, true)?;
            let r = dna_extras::analyse(&g, None, store, "es").map_err(|e| std::io::Error::other(e.to_string()))?;
            let tracts = |rel: dna_health::classic::Reliability| r.roh.tracts.iter().filter(|x| x.reliability == rel).count();
            out.write(&json!({
                "case": case, "sample": s.sample, "pop": s.pop, "super_pop": s.super_pop, "format": f.key(), "related": related.contains(s.sample.as_str()),
                "markers": r.roh.markers, "froh": r.roh.froh, "f_long": r.roh.f_long, "total_cm": r.roh.total_cm, "total_mb": r.roh.total_mb, "longest_cm": r.roh.longest_cm,
                "estimate": sval(&r.roh.estimate), "estimate_reliability": rel_name(r.roh.estimate_reliability), "tracts": r.roh.tracts.len(),
                "tracts_good": tracts(dna_health::classic::Reliability::Good), "tracts_fair": tracts(dna_health::classic::Reliability::Fair), "tracts_poor": tracts(dna_health::classic::Reliability::Poor),
                "tract_list": r.roh.tracts.iter().map(|x| json!([x.chrom_index, x.start, x.end, x.length_cm, rel_name(x.reliability)])).collect::<Vec<_>>(),
                "lod": r.roh.lod_available, "map_real": r.roh.map_real,
                "sex_call": r.sex.findings.first().map(|x| sval(&x.kind)), "seconds": t.elapsed().as_secs_f64(),
            }))?;
            eprintln!("[roh] {}/{n} {} {} {:.1} s", k + 1, s.sample, f.key(), t.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

fn kinship_json(r: &dna_extras::kinship::KinshipReport) -> serde_json::Value {
    let segs = |rel: dna_health::classic::Reliability| r.segments.iter().filter(|x| x.reliability == rel).count();
    json!({
        "relationship": sval(&r.relationship), "alternatives": sval(&r.alternatives), "reliability": rel_name(r.reliability), "reasons": sval(&r.reasons),
        "markers": r.markers, "discordant": r.discordant, "kinship": r.kinship, "ibs0": r.ibs0, "total_cm": r.total_cm, "count": r.count,
        "longest_cm": r.longest_cm, "full_cm": r.full_cm, "segments": r.segments.len(), "segments_good": segs(dna_health::classic::Reliability::Good),
        "segments_fair": segs(dna_health::classic::Reliability::Fair), "segments_poor": segs(dna_health::classic::Reliability::Poor),
    })
}

/// `kgfam kinship`: las relaciones publicadas y parejas sin parentesco (de la misma población y
/// de otra), en 23andMe frente a 23andMe y con el segundo fichero en otros formatos.
fn kinship(store: &Store, args: &[String]) -> std::io::Result<()> {
    let bank = Bank::load(store)?;
    let mut out = Out::open("kgfam_kinship.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let unrelated_per_pop = opt_num(args, "--unrelated-per-pop", 2);
    let mut pairs: Vec<Relation> = relations()?.into_iter().filter(|r| bank.has_autosomes(&r.a) && bank.has_autosomes(&r.b)).collect();
    let in_rel: HashSet<String> = pairs.iter().flat_map(|r| [r.a.clone(), r.b.clone()]).collect();
    // Sin parentesco: de las elegidas al azar de cada población (sin las de las relaciones).
    let mut by_pop: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for s in bank.samples.iter().filter(|s| s.index.is_some() && bank.has_autosomes(&s.sample) && !in_rel.contains(&s.sample)) {
        by_pop.entry(s.pop.clone()).or_default().push(s.sample.clone());
    }
    let pops: Vec<String> = by_pop.keys().cloned().collect();
    for (pi, (_, v)) in by_pop.iter().enumerate() {
        for k in 0..unrelated_per_pop {
            if let (Some(a), Some(b)) = (v.get(2 * k), v.get(2 * k + 1)) {
                pairs.push(Relation { a: a.clone(), b: b.clone(), kind: "unrelated".into() });
            }
        }
        // Una de otra población (la siguiente de la lista).
        let other = &by_pop[&pops[(pi + 1) % pops.len()]];
        if let (Some(a), Some(b)) = (v.last(), other.first()) {
            pairs.push(Relation { a: a.clone(), b: b.clone(), kind: "unrelated_other_pop".into() });
        }
    }
    let combos: Vec<(Fmt, Fmt)> = vec![(Fmt::TwentyThree, Fmt::TwentyThree), (Fmt::TwentyThree, Fmt::Ancestry), (Fmt::TwentyThree, Fmt::Vcf38), (Fmt::MyHeritage, Fmt::Ftdna)];
    let n = pairs.len();
    let mut cache_a: Option<(String, Fmt, Genome)> = None;
    for (k, r) in pairs.iter().enumerate() {
        for &(fa, fb) in &combos {
            let case = format!("{}-{}:{}-{}", r.a, r.b, fa.key(), fb.key());
            if out.done.contains(&case) {
                continue;
            }
            let t = Instant::now();
            if cache_a.as_ref().is_none_or(|(s, f, _)| *s != r.a || *f != fa) {
                cache_a = Some((r.a.clone(), fa, bank.genome(&r.a, fa, true)?));
            }
            let ga = &cache_a.as_ref().unwrap().2;
            let gb = bank.genome(&r.b, fb, true)?;
            let res = dna_extras::compare(ga, &gb, store);
            let mut v = json!({
                "case": case, "a": r.a, "b": r.b, "kind": r.kind, "pop_a": bank.sample(&r.a).map(|s| s.pop.clone()), "pop_b": bank.sample(&r.b).map(|s| s.pop.clone()),
                "format_a": fa.key(), "format_b": fb.key(), "seconds": 0.0,
            });
            match res {
                Ok(rep) => {
                    if let (Some(o), serde_json::Value::Object(m)) = (v.as_object_mut(), kinship_json(&rep)) {
                        o.extend(m);
                    }
                }
                Err(e) => v["error"] = json!(e.to_string()),
            }
            v["seconds"] = json!(t.elapsed().as_secs_f64());
            out.write(&v)?;
            eprintln!("[parentesco] {}/{n} {case} {} {:.1} s", k + 1, v.get("relationship").cloned().unwrap_or_default(), t.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

/// Lo que dice la verdad de una posición del hijo: (alelo del padre, alelo de la madre) cuando
/// se puede saber con los tres genotipos.
fn truth_phase(c: &str, f: &str, m: &str, x_male: bool) -> Option<(char, char)> {
    let cv: Vec<char> = c.chars().collect();
    if x_male || cv.len() != 2 {
        return None;
    }
    let (a, b) = (cv[0], cv[1]);
    if a == b {
        return Some((a, a));
    }
    let hom = |g: &str| {
        let v: Vec<char> = g.chars().collect();
        ((v.len() == 2 && v[0] == v[1]) || v.len() == 1).then(|| v[0])
    };
    let other = |x: char| if x == a { b } else { a };
    if let Some(p) = hom(f).filter(|p| *p == a || *p == b) {
        return Some((p, other(p)));
    }
    if let Some(q) = hom(m).filter(|q| *q == a || *q == b) {
        return Some((other(q), q));
    }
    None
}

fn origin_truth(f: Option<u8>, m: Option<u8>) -> &'static str {
    match (f.unwrap_or(0) > 0, m.unwrap_or(0) > 0) {
        (true, true) => "both",
        (true, false) => "father",
        (false, true) => "mother",
        _ => "neither",
    }
}

/// `kgfam family`: los cuatro tríos, con los papeles bien puestos y con errores a propósito.
fn family(store: &Store, args: &[String]) -> std::io::Result<()> {
    let bank = Bank::load(store)?;
    let mut out = Out::open("kgfam_family.jsonl", args.iter().any(|a| a == "--fresh"))?;
    let all: HashMap<String, Sample> = bank.samples.iter().map(|s| (s.sample.clone(), s.clone())).collect();
    let trios = trios(&all)?;
    let rels = relations()?;
    let in_rel: HashSet<&str> = rels.iter().flat_map(|r| [r.a.as_str(), r.b.as_str()]).collect();
    use dna_family::{Member, Role};
    for (child, father, mother) in &trios {
        if !bank.has_autosomes(child) || !bank.has_autosomes(father) || !bank.has_autosomes(mother) {
            eprintln!("{child}: faltan autosomas");
            continue;
        }
        let pop = all[child].pop.clone();
        // Un hombre y una mujer de la misma población sin parentesco, para hacer de padres falsos.
        let stranger = |male: bool| bank.samples.iter().find(|s| s.pop == pop && s.male == male && s.index.is_some() && bank.has_autosomes(&s.sample) && !in_rel.contains(s.sample.as_str())).map(|s| s.sample.clone());
        let (fake_f, fake_m) = (stranger(true), stranger(false));
        let truth_rows: HashMap<String, Vec<Row>> = [child, father, mother].iter().map(|s| Ok(((*s).clone(), bank.rows(s, true)?))).collect::<std::io::Result<_>>()?;
        let pos_of = |rows: &[Row]| -> HashMap<(u8, u32), String> { rows.iter().map(|r| ((r.chrom, r.pos), r.gt.clone())).collect() };
        let (tc, tf, tm) = (pos_of(&truth_rows[child]), pos_of(&truth_rows[father]), pos_of(&truth_rows[mother]));
        let child_male = all[child].male;
        // (nombre, formato del hijo, padre (muestra, formato), madre (muestra, formato))
        type Who = Option<(String, Fmt)>;
        let mut cases: Vec<(String, Fmt, Who, Who)> = vec![
            ("trio".into(), Fmt::TwentyThree, Some((father.clone(), Fmt::TwentyThree)), Some((mother.clone(), Fmt::TwentyThree))),
            ("trio_child_ancestrydna".into(), Fmt::Ancestry, Some((father.clone(), Fmt::TwentyThree)), Some((mother.clone(), Fmt::TwentyThree))),
            ("trio_child_vcf38".into(), Fmt::Vcf38, Some((father.clone(), Fmt::TwentyThree)), Some((mother.clone(), Fmt::TwentyThree))),
            ("trio_ftdna".into(), Fmt::Ftdna, Some((father.clone(), Fmt::Ftdna)), Some((mother.clone(), Fmt::Ftdna))),
            ("father_only".into(), Fmt::TwentyThree, Some((father.clone(), Fmt::TwentyThree)), None),
            ("mother_only".into(), Fmt::TwentyThree, None, Some((mother.clone(), Fmt::TwentyThree))),
            ("swapped_roles".into(), Fmt::TwentyThree, Some((mother.clone(), Fmt::TwentyThree)), Some((father.clone(), Fmt::TwentyThree))),
        ];
        if let Some(ff) = &fake_f {
            cases.push(("wrong_father".into(), Fmt::TwentyThree, Some((ff.clone(), Fmt::TwentyThree)), Some((mother.clone(), Fmt::TwentyThree))));
        }
        if let Some(fm) = &fake_m {
            cases.push(("wrong_mother".into(), Fmt::TwentyThree, Some((father.clone(), Fmt::TwentyThree)), Some((fm.clone(), Fmt::TwentyThree))));
        }
        // El padre como «tú» y el hijo marcado como padre (el programa no puede saber quién es quién).
        cases.push(("parent_as_you".into(), Fmt::TwentyThree, Some((child.clone(), Fmt::TwentyThree)), None));
        for (name, cf, fa, mo) in cases {
            let case = format!("{child}:{name}");
            if out.done.contains(&case) {
                continue;
            }
            let t = Instant::now();
            let you_id = if name == "parent_as_you" { father.clone() } else { child.clone() };
            let you = bank.genome(&you_id, cf, true)?;
            let gf = fa.as_ref().map(|(s, f)| bank.genome(s, *f, true)).transpose()?;
            let gm = mo.as_ref().map(|(s, f)| bank.genome(s, *f, true)).transpose()?;
            let mut members = Vec::new();
            if let Some(g) = &gf {
                members.push(Member { id: 1, label: "padre".into(), role: Role::Father, genome: g });
            }
            if let Some(g) = &gm {
                members.push(Member { id: 2, label: "madre".into(), role: Role::Mother, genome: g });
            }
            let rep = dna_family::analyse(&you, None, &members, store, "es");
            // Lo heredado de cada uno, frente a la verdad (solo los casos con el hijo como «tú»
            // y los padres de verdad en su sitio).
            let mut phase_check = serde_json::Value::Null;
            let real_parents = name.starts_with("trio") || name == "father_only" || name == "mother_only";
            if real_parents {
                let table = dna_family::phased_table(&you, gf.as_ref(), gm.as_ref(), store);
                let mut cnt: BTreeMap<String, u64> = BTreeMap::new();
                let mut by_chrom_x: BTreeMap<String, u64> = BTreeMap::new();
                let seen: HashSet<(u8, u32)> = table.iter().filter_map(|(c, p, _, _)| dna_core::Chrom::parse(c).map(|c| (c.index(), *p))).collect();
                for (c, p, pa, ma) in &table {
                    let Some(ci) = dna_core::Chrom::parse(c).map(|c| c.index()) else { continue };
                    let key = (ci, *p);
                    let (Some(cg), Some(fg), Some(mg)) = (tc.get(&key), tf.get(&key), tm.get(&key)) else {
                        *cnt.entry("not_in_truth".into()).or_default() += 1;
                        continue;
                    };
                    let het = pa != ma;
                    let tp = truth_phase(cg, if fa.is_some() { fg } else { "" }, if mo.is_some() { mg } else { "" }, ci == 23 && child_male);
                    let truth_any = truth_phase(cg, fg, mg, ci == 23 && child_male);
                    let k = match (tp, truth_any) {
                        (Some(x), _) if x == (*pa, *ma) => "right",
                        (Some(_), _) => "wrong",
                        (None, Some(x)) if x == (*pa, *ma) => "right_unknowable_with_these_files",
                        (None, Some(_)) => "wrong_unknowable_with_these_files",
                        (None, None) => "unknowable",
                    };
                    *cnt.entry(format!("{}_{k}", if het { "het" } else { "hom" })).or_default() += 1;
                    if ci == 23 {
                        *by_chrom_x.entry(format!("{}_{k}", if het { "het" } else { "hom" })).or_default() += 1;
                    }
                }
                // Heterocigotas del hijo que la verdad sabe separar con estos ficheros y el programa no.
                let mut missed = 0u64;
                let mut het_child = 0u64;
                let mut knowable = 0u64;
                for r in &truth_rows[child] {
                    if r.gt.len() != 2 || r.gt.as_bytes()[0] == r.gt.as_bytes()[1] || r.chrom > 23 {
                        continue;
                    }
                    het_child += 1;
                    let key = (r.chrom, r.pos);
                    let fg = if fa.is_some() { tf.get(&key).map(String::as_str).unwrap_or("") } else { "" };
                    let mg = if mo.is_some() { tm.get(&key).map(String::as_str).unwrap_or("") } else { "" };
                    if truth_phase(&r.gt, fg, mg, r.chrom == 23 && child_male).is_some() {
                        knowable += 1;
                        if !seen.contains(&key) {
                            missed += 1;
                        }
                    }
                }
                phase_check = json!({"counts": cnt, "x": by_chrom_x, "child_het": het_child, "knowable_het": knowable, "knowable_het_not_phased": missed});
            }
            // Origen de las variantes de enfermedad frente a los genotipos de verdad de los padres.
            let origins: Vec<serde_json::Value> = rep
                .phase
                .as_ref()
                .map(|p| {
                    p.origins
                        .iter()
                        .map(|o| {
                            let key = dna_core::Chrom::parse(&o.chrom).map(|c| (c.index(), o.pos));
                            let copies = |m: &HashMap<(u8, u32), String>| key.and_then(|k| m.get(&k)).map(|g| g.chars().filter(|c| o.alternate.len() == 1 && c.to_string() == o.alternate).count() as u8);
                            json!({"genes": o.genes, "pos": o.pos, "chrom": o.chrom, "alt": o.alternate, "origin": sval(&o.origin), "reliability": rel_name(o.reliability),
                                "truth": if real_parents { serde_json::Value::from(origin_truth(copies(&tf), copies(&tm))) } else { serde_json::Value::Null }, "category": sval(&o.category)})
                        })
                        .collect()
                })
                .unwrap_or_default();
            let pair_rel = |id: u32| rep.pairs.iter().find(|p| p.a == 0 && p.b == id).and_then(|p| p.kinship.as_ref()).map(|k| json!({"relationship": sval(&k.relationship), "reliability": rel_name(k.reliability), "kinship": k.kinship}));
            let ph = rep.phase.as_ref();
            out.write(&json!({
                "case": case, "child": child, "pop": pop, "child_male": child_male, "test": name, "child_format": cf.key(), "you": you_id,
                "father": fa.as_ref().map(|x| x.0.clone()), "mother": mo.as_ref().map(|x| x.0.clone()),
                "parents_confirmed": ph.map(|p| sval(&p.parents_confirmed)), "phase_reliability": ph.and_then(|p| p.reliability).map(rel_name),
                "phase_reasons": ph.map(|p| sval(&p.reasons)), "compared": ph.map(|p| p.compared), "het": ph.map(|p| p.het), "phased": ph.map(|p| p.phased), "inconsistent": ph.map(|p| p.inconsistent),
                "chroms": ph.map(|p| p.chroms.iter().map(|c| json!([c.chrom, c.compared, c.het, c.phased, c.inconsistent, rel_name(c.reliability), sval(&c.reasons)])).collect::<Vec<_>>()),
                "kin_father": pair_rel(1), "kin_mother": pair_rel(2), "phase_check": phase_check, "origins": origins,
                "sides": rep.sides.len(), "triangles": rep.triangles.len(), "seconds": t.elapsed().as_secs_f64(),
            }))?;
            eprintln!("[familia] {case} {:.1} s", t.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

/// `kgfam export <persona> <formato> <fichero>`: una persona de la caché escrita como fichero, para
/// probar a mano en la app (Familia y pareja con un trío de verdad, 9-dic).
fn export(store: &Store, args: &[String]) -> std::io::Result<()> {
    let (Some(s), Some(fk), Some(out)) = (args.get(2), args.get(3), args.get(4)) else {
        return Err(std::io::Error::other("uso: accuracy kgfam export <persona> <formato> <fichero>"));
    };
    let f = formats::ALL.into_iter().find(|f| f.key() == fk).ok_or_else(|| std::io::Error::other(format!("formato desconocido: {fk}")))?;
    let bank = Bank::load(store)?;
    let smp = bank.sample(s).ok_or_else(|| std::io::Error::other(format!("{s} no está en 1000 Genomes")))?;
    let rows = bank.rows(s, bank.has_autosomes(s))?;
    std::fs::write(out, formats::render(&smp.person(), f, &rows, Some(&bank.chain)))?;
    eprintln!("{s}: {} posiciones → {out}", rows.len());
    Ok(())
}

pub fn run(store: &Store, args: &[String]) -> std::io::Result<()> {
    match args.get(1).map(String::as_str) {
        Some("build") => build(store, args),
        Some("sex") => sex(store, args),
        Some("roh") => roh(store, args),
        Some("kinship") => kinship(store, args),
        Some("family") => family(store, args),
        Some("export") => export(store, args),
        _ => Err(std::io::Error::other("uso: accuracy kgfam build | sex | roh | kinship | family | export")),
    }
}
