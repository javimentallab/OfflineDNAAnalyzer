//! Preparar el banco: bajar lo mínimo de 1000 Genomes y escribir los ficheros sintéticos.
//!
//! De dónde sale cada genotipo (todo de la fase 3 de 1000 Genomes, GRCh37):
//! - Autosomas: el panel de imputación instalado (`imputation_panel`), que son los haplotipos
//!   en fase de la fase 3 de las 2.504 personas, en el orden de los VCF. Solo guarda las
//!   variantes de una base con frecuencia entre 0,5 % y 99,5 %. En las posiciones del chip que
//!   1000 Genomes tiene pero el panel no, el genotipo sale de las frecuencias de la tabla
//!   `thousand_genomes`, igual para todos: la referencia en las dos copias si es rara (menos del
//!   0,5 %) en las cinco superpoblaciones, el alternativo si es casi fijo (más del 99,5 %) en
//!   todas; si no (varios alternativos, una superpoblación en medio), la posición no se escribe
//!   (se cuentan en `prepare.json`).
//! - X: unos tramos del VCF del cromosoma X de la fase 3, bajados por rangos con su índice
//!   tabix (fuera de las regiones pseudoautosómicas, más el gen G6PD).
//! - Y: el VCF del cromosoma Y de la fase 3, entero (5,6 MB).
//! - Mitocondria: el VCF mitocondrial de la fase 3, entero (0,2 MB); donde no tiene variante,
//!   la base de la rCRS.
//!
//! Posiciones del chip: las de un 23andMe real (genoma público CC0 de Manu Sporny, build 36):
//! sus rsid se sitúan en GRCh37 con la tabla de 1000 Genomes instalada (`thousand_genomes`);
//! las del Y (sin rsid en 1000 Genomes) se mueven de build 36 a 37 con `liftover_grch36`, y
//! las mitocondriales, que el build 36 de 23andMe numera sobre la secuencia Yoruba
//! (NC_001807, como hg18 y el `chrM` de hg19), se pasan a la rCRS (`mt_yoruba`).

use crate::paths;
use crate::people::{self, Person};
use crate::tabix;
use crate::truth::{self, Row};
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub const KG: &str = "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502";
pub const X_VCF: &str = "ALL.chrX.phase3_shapeit2_mvncall_integrated_v1c.20130502.genotypes.vcf.gz";
pub const Y_VCF: &str = "ALL.chrY.phase3_integrated_v2b.20130502.genotypes.vcf.gz";
pub const MT_VCF: &str = "ALL.chrMT.phase3_callmom-v0_4.20130502.genotypes.vcf.gz";

/// Tramos del X: este número, de esta longitud, repartidos a lo largo del cromosoma (fuera de
/// las regiones pseudoautosómicas), más el gen G6PD (Fármacos).
const X_SEGMENTS: u32 = 12;
const X_SEGMENT_LEN: u32 = 400_000;
const PAR1_END: u32 = 2_699_520;
const PAR2_START: u32 = 154_931_044;
const G6PD: (u32, u32) = (153_755_000, 153_785_000);

#[derive(Default, Serialize, serde::Deserialize, Clone, Debug)]
pub struct PrepareStats {
    pub chip_file: String,
    pub chip_rsids: usize,
    /// Posiciones del chip escritas, por cromosoma.
    pub sites: BTreeMap<String, usize>,
    /// Autosómicas que el panel no tiene, raras en todas las superpoblaciones: escritas como
    /// referencia/referencia.
    pub autosomal_rare_as_reference: usize,
    /// Autosómicas que el panel no tiene con un alternativo casi fijo en todas: alternativo en
    /// las dos copias.
    #[serde(default)]
    pub autosomal_fixed_as_alt: usize,
    /// Autosómicas que el panel no tiene cuyo genotipo no se sabe (varios alternativos, o
    /// frecuencias en medio en alguna superpoblación): no se escriben.
    #[serde(default)]
    pub autosomal_left_out: usize,
    pub autosomal_in_panel: usize,
    pub chip_not_in_1000g: usize,
    pub x_segments: Vec<(u32, u32)>,
    pub x_bytes_downloaded: u64,
    pub y_chip: usize,
    pub y_lifted: usize,
    pub mt_chip: usize,
    pub mt_in_vcf: usize,
    /// La mitocondria del chip venía numerada sobre la secuencia Yoruba y se ha pasado a la
    /// rCRS (`mt_yoruba`).
    #[serde(default)]
    pub mt_yoruba: bool,
}

/// La rCRS, la secuencia de la mitocondria de GRCh37 y de la fase 3 (base `kg_haplogroups`).
pub fn rcrs(store: &Store) -> std::io::Result<Vec<u8>> {
    let s: String = store
        .open("kg_haplogroups")
        .map_err(std::io::Error::other)?
        .ok_or_else(|| std::io::Error::other("kg_haplogroups"))?
        .query_row("SELECT value FROM meta WHERE key = 'rcrs'", [], |r| r.get(0))
        .map_err(std::io::Error::other)?;
    Ok(s.into_bytes())
}

/// Si un fichero numera la mitocondria sobre la secuencia Yoruba (NC_001807, 16.571 bases: la
/// de hg18 y del `chrM` de hg19, que usa el build 36 de 23andMe) y no sobre la rCRS (16.569: la
/// de GRCh37, la de sus ficheros de build 37 y la de la fase 3). Se decide con lo leído, no con
/// la versión que dice el fichero: casi todas las lecturas de una base de la mitocondria son la
/// base de la rCRS, y con la otra numeración solo lo son las de los tramos que no se mueven (1
/// a 302). Con el 23andMe del banco, 719 de 2.584 tal cual y 2.529 pasadas a la rCRS; con un
/// 23andMe de build 37 del PGP, 2.985 de 3.020 tal cual y 896 pasadas. `calls`: posición y base
/// de cada lectura de una base (o de dos bases iguales).
pub fn mt_yoruba(calls: &[(u32, u8)], rcrs: &[u8]) -> bool {
    let base = |p: u32| rcrs.get((p as usize).wrapping_sub(1)).copied();
    let direct = calls.iter().filter(|(p, b)| base(*p) == Some(*b)).count();
    let moved = calls.iter().filter(|(p, b)| dna_haplo::mt::yoruba_to_rcrs(*p).and_then(base) == Some(*b)).count();
    // El mismo margen que usaba el apartado de Haplogrupos (`MtTree::renumber`, hasta que el
    // programa pasó a decidirlo en un solo sitio, `dna_core::mt::decide`).
    !calls.is_empty() && moved as f64 > direct as f64 + 0.1 * calls.len() as f64
}

/// La posición en la rCRS de una posición mitocondrial del fichero (`None` en los tramos de la
/// secuencia Yoruba que no tienen pareja base a base en la rCRS).
pub fn mt_on_rcrs(pos: u32, yoruba: bool) -> Option<u32> {
    if yoruba { dna_haplo::mt::yoruba_to_rcrs(pos) } else { Some(pos) }
}

/// La base de una lectura de la mitocondria (una letra, o dos iguales).
pub fn mt_call(genotype: &str) -> Option<u8> {
    let b = genotype.as_bytes();
    match b {
        [x] | [x, _] if b"ACGT".contains(x) && b.iter().all(|y| y == x) => Some(*x),
        _ => None,
    }
}

/// El fichero del chip: `DNA_TESTBENCH_CHIP`, o `testdata/public/sporny-23andme.txt` del
/// repositorio o de su checkout principal (cuando esto es un worktree).
pub fn chip_file() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("DNA_TESTBENCH_CHIP") {
        return Some(PathBuf::from(p));
    }
    let root = paths::repo_root();
    let mut c = vec![root.join("testdata").join("public").join("sporny-23andme.txt")];
    // .claude/worktrees/<nombre> -> el checkout principal.
    if let Some(main) = root.ancestors().nth(3) {
        c.push(main.join("testdata").join("public").join("sporny-23andme.txt"));
    }
    c.into_iter().find(|p| p.exists())
}

struct ChipSite {
    chrom36: String,
    pos36: u32,
    genotype: String,
}

/// Los identificadores internos de 23andMe (`i4001200`) van con este bit en los mapas.
const INTERNAL: u32 = 1 << 31;

fn rsid_of(id: u32) -> Option<u32> {
    (id & INTERNAL == 0).then_some(id)
}

fn internal_of(id: u32) -> Option<u32> {
    (id & INTERNAL != 0).then_some(id & !INTERNAL)
}

/// Por identificador, en orden: donde dos dan la misma posición se queda siempre el primero
/// (un rsid antes que un identificador interno), sea cual sea la ejecución.
fn read_chip(p: &Path) -> std::io::Result<BTreeMap<u32, ChipSite>> {
    let mut out = BTreeMap::new();
    for line in BufReader::new(std::fs::File::open(p)?).lines() {
        let line = line?;
        if line.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 4 {
            continue;
        }
        let id = c[0].trim();
        let rs = match id.strip_prefix('i').and_then(|n| n.parse::<u32>().ok()) {
            Some(n) if n < INTERNAL => n | INTERNAL,
            Some(_) => continue,
            None => match dna_core::parse_rsid(id) {
                Some(n) if n < INTERNAL => n,
                _ => continue,
            },
        };
        let Ok(pos) = c[2].trim().parse() else { continue };
        out.insert(rs, ChipSite { chrom36: c[1].trim().to_string(), pos36: pos, genotype: c[3].trim().to_string() });
    }
    Ok(out)
}

/// Un alternativo de la tabla `thousand_genomes` en una posición del chip.
#[derive(Clone, Copy, Debug)]
struct Freq {
    reference: u8,
    alt: u8,
    /// La menor y la mayor frecuencia de las cinco superpoblaciones (NaN si falta alguna).
    low: f32,
    high: f32,
}

impl Freq {
    /// `values`: las columnas de la tabla (`dna_db::big::KG_POPS`: todas y las cinco
    /// superpoblaciones).
    fn of(reference: u8, alt: u8, values: &[f32]) -> Freq {
        let pops = values.get(1..6).unwrap_or(&[]);
        let nan = pops.len() < 5 || pops.iter().any(|x| x.is_nan());
        let low = if nan { f32::NAN } else { pops.iter().copied().fold(f32::INFINITY, f32::min) };
        let high = if nan { f32::NAN } else { pops.iter().copied().fold(f32::NEG_INFINITY, f32::max) };
        Freq { reference, alt, low, high }
    }
}

/// Frecuencia por debajo de la cual el panel no guarda una variante (y por encima de 1 menos
/// ella, tampoco): la de `dna_db::panel`.
const PANEL_MIN_AF: f32 = 0.005;

/// El genotipo, igual para todo el mundo, de una posición autosómica que 1000 Genomes tiene y
/// el panel no: la referencia si todos sus alternativos son raros (menos del 0,5 %) en las
/// cinco superpoblaciones; el alternativo si es uno solo y casi fijo (más del 99,5 %) en todas.
/// Si no (varios alternativos frecuentes, una superpoblación en medio), no se sabe: `None`, y
/// la posición no se escribe.
fn outside_panel(reference: u8, freqs: &[Freq]) -> Option<u8> {
    let own: Vec<&Freq> = freqs.iter().filter(|f| f.reference == reference).collect();
    if own.is_empty() || own.len() != freqs.len() {
        return None;
    }
    if own.iter().all(|f| f.high < PANEL_MIN_AF) {
        return Some(reference);
    }
    match own[..] {
        [f] if f.low > 1.0 - PANEL_MIN_AF => Some(f.alt),
        _ => None,
    }
}

fn code_char(c: u8) -> char {
    ['A', 'C', 'G', 'T'].get(c as usize).copied().unwrap_or('N')
}

fn need(store: &Store, id: &str) -> std::io::Result<()> {
    if store.is_current(id) {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("falta la base {id} (instálala en el programa)")))
    }
}

/// Columnas de las personas en la línea `#CHROM` de un VCF.
fn columns(header: &str, people: &[Person]) -> Vec<Option<usize>> {
    let cols: Vec<&str> = header.split('\t').collect();
    people.iter().map(|p| cols.iter().position(|c| *c == p.sample)).collect()
}

/// Letras de un GT de VCF (`0|1`, `1`, `.`), solo con alelos de una base.
pub(crate) fn gt_letters(gt: &str, alleles: &[&str]) -> String {
    let gt = gt.split(':').next().unwrap_or(".");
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

/// Las posiciones del chip en GRCh37 (autosomas y X) que tiene 1000 Genomes.
struct OnGrch37 {
    /// Cuántas posiciones da el chip movido a GRCh37.
    wanted: usize,
    /// (cromosoma, posición) -> (identificador, referencia, alternativo) de la tabla.
    sites: BTreeMap<(u8, u32), (u32, u8, u8)>,
    /// Frecuencias de cada alternativo de la tabla en esas posiciones (para las que el panel no
    /// tiene): referencia, alternativo, la menor y la mayor de las cinco superpoblaciones.
    freqs: HashMap<(u8, u32), Vec<Freq>>,
}

/// Posiciones del chip (build 36) -> GRCh37 con `liftover_grch36`, y sus alelos de la tabla de
/// 1000 Genomes (autosomas y X). La tabla instalada no guarda los rsid, así que se casa por
/// posición; el rsid que se escribe es el del chip.
fn chip_on_grch37(store: &Store, chip: &BTreeMap<u32, ChipSite>, lift: &dna_db::liftover::Liftover) -> std::io::Result<OnGrch37> {
    let mut wanted: HashMap<(u8, u32), u32> = HashMap::new();
    for (rs, s) in chip {
        let Some(c) = dna_core::Chrom::parse(&s.chrom36).filter(|c| c.index() <= 23) else { continue };
        if let Some((c37, p37)) = lift.map(c.index(), s.pos36)
            && c37 == c.index()
        {
            wanted.entry((c37, p37)).or_insert(*rs);
        }
    }
    let mut sites: BTreeMap<(u8, u32), (u32, u8, u8)> = BTreeMap::new();
    let mut freqs: HashMap<(u8, u32), Vec<Freq>> = HashMap::new();
    let mut r = store.table("thousand_genomes")?.ok_or_else(|| std::io::Error::other("thousand_genomes"))?;
    while let Some((c, p, rf, alt)) = r.next_key()? {
        if let Some(&rs) = wanted.get(&(c, p)) {
            sites.entry((c, p)).or_insert((rs, rf, alt));
            freqs.entry((c, p)).or_default().push(Freq::of(rf, alt, &r.values()));
        }
    }
    Ok(OnGrch37 { wanted: wanted.len(), sites, freqs })
}

/// Fichero del banco con todas las posiciones autosómicas del chip en GRCh37 (`chip_sites`).
pub fn chip_sites_path() -> PathBuf {
    paths::bench_dir().join("chip_sites_grch37.tsv")
}

/// Todas las posiciones autosómicas del chip del banco en GRCh37 que tiene 1000 Genomes, con
/// su identificador y los alelos de la tabla, sin genotipo: también las que `prepare` no
/// escribe porque no sabe su genotipo para las personas del banco (`autosomal_left_out`). Las
/// medidas que escriben un chip con su propia verdad (GeT-RM, GIAB, `kgfam`) sacan de aquí las
/// posiciones, no de `truth/`, que no las tiene (`with_all_chip_sites`). Se guardan en
/// `chip_sites_path()`, con el fichero del chip y su tamaño en la primera línea, y se leen de
/// ahí mientras ese fichero sea el mismo.
pub fn chip_sites(store: &Store) -> std::io::Result<Vec<Row>> {
    let chip_path = chip_file().ok_or_else(|| std::io::Error::other("no encuentro el fichero del chip (DNA_TESTBENCH_CHIP)"))?;
    let stamp = format!("##chip={} bytes={}", chip_path.display(), std::fs::metadata(&chip_path)?.len());
    let cache = chip_sites_path();
    if std::fs::read_to_string(&cache).is_ok_and(|t| t.lines().next() == Some(stamp.as_str())) {
        return truth::read(&cache);
    }
    let lift = dna_db::liftover::Liftover::load(&store.open("liftover_grch36").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("liftover_grch36"))?)
        .map_err(std::io::Error::other)?;
    let on = chip_on_grch37(store, &read_chip(&chip_path)?, &lift)?;
    let rows: Vec<Row> = on
        .sites
        .range((1, 0)..(23, 0))
        .map(|(&(chrom, pos), &(rs, rf, alt))| Row { chrom, pos, rsid: rsid_of(rs), internal: internal_of(rs), reference: code_char(rf), alt: code_char(alt), gt: String::new() })
        .collect();
    truth::write(&cache, &rows)?;
    let text = std::fs::read_to_string(&cache)?;
    std::fs::write(&cache, format!("{stamp}\n{text}"))?;
    Ok(rows)
}

/// Las filas de `rows` (de `truth/`) y, en las posiciones autosómicas del chip que no tienen
/// (`chip_sites`), una fila sin genotipo; en orden.
pub fn with_all_chip_sites(store: &Store, rows: Vec<Row>) -> std::io::Result<Vec<Row>> {
    let have: HashSet<(u8, u32)> = rows.iter().map(|r| (r.chrom, r.pos)).collect();
    let mut out = rows;
    out.extend(chip_sites(store)?.into_iter().filter(|r| !have.contains(&(r.chrom, r.pos))));
    out.sort_by_key(|r| (r.chrom, r.pos));
    Ok(out)
}

fn open_vcf(p: &Path) -> std::io::Result<Box<dyn BufRead>> {
    Ok(Box::new(BufReader::new(flate2::read::MultiGzDecoder::new(std::fs::File::open(p)?))))
}

pub fn prepare(log: &dyn Fn(&str)) -> std::io::Result<PrepareStats> {
    let kg = paths::kg_dir();
    std::fs::create_dir_all(&kg)?;
    for f in [people::PANEL_FILE, Y_VCF, MT_VCF] {
        log(&format!("descargando {f}"));
        tabix::fetch_file(&format!("{KG}/{f}"), &kg.join(f))?;
    }
    let x_tbi = format!("{X_VCF}.tbi");
    tabix::fetch_file(&format!("{KG}/{x_tbi}"), &kg.join(&x_tbi))?;
    let people = people::load(&kg.join(people::PANEL_FILE))?;
    std::fs::write(paths::bench_dir().join("people.json"), serde_json::to_vec_pretty(&people)?)?;
    // El orden de la lista es el de los genotipos de la fase 3 (y del panel de imputación):
    // lo confirma la lista de poblaciones del programa.
    let pops: Vec<&str> = dna_ancestry::refs::kg_people();
    for p in &people {
        if pops.get(p.index) != Some(&p.pop.as_str()) {
            return Err(std::io::Error::other(format!("{}: el orden de la lista de 1000 Genomes no es el del panel", p.sample)));
        }
    }

    let store = paths::store_view().ok_or_else(|| std::io::Error::other("no hay bases instaladas"))?;
    for id in ["imputation_panel", "thousand_genomes", "liftover_grch36", "kg_haplogroups", "chain_grch37_38"] {
        need(&store, id)?;
    }
    let chip_path = chip_file().ok_or_else(|| std::io::Error::other("no encuentro el fichero del chip (DNA_TESTBENCH_CHIP)"))?;
    let chip = read_chip(&chip_path)?;
    let mut st = PrepareStats { chip_file: chip_path.display().to_string(), chip_rsids: chip.len(), ..Default::default() };
    let mut rows: Vec<Vec<Row>> = vec![Vec::new(); people.len()];

    // 1. Posiciones del chip en GRCh37 (`chip_on_grch37`).
    log("situando las posiciones del chip en GRCh37");
    let lift = dna_db::liftover::Liftover::load(&store.open("liftover_grch36").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("liftover_grch36"))?)
        .map_err(std::io::Error::other)?;
    let OnGrch37 { wanted, sites, freqs } = chip_on_grch37(&store, &chip, &lift)?;
    // Posiciones, no rsid: dos rsid del chip en la misma posición son una.
    st.chip_not_in_1000g = wanted - sites.len();

    // 2. Autosomas, del panel de imputación.
    let panel_dir = store.panel_dir("imputation_panel");
    for chrom in 1..=22u8 {
        log(&format!("cromosoma {chrom}"));
        let mut panel = Panel::open(&panel_dir, chrom)?;
        let mut by_pos: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, s) in panel.sites.iter().enumerate() {
            by_pos.entry(s.pos).or_default().push(i);
        }
        for (&(_, pos), &(rs, rf, alt)) in sites.range((chrom, 0)..(chrom + 1, 0)) {
            let cands = by_pos.get(&pos).cloned().unwrap_or_default();
            let pick = cands
                .iter()
                .copied()
                .find(|&i| panel.sites[i].reference == rf && panel.sites[i].alt == alt)
                .or_else(|| cands.iter().copied().find(|&i| panel.sites[i].reference == rf));
            match pick {
                Some(i) => {
                    st.autosomal_in_panel += 1;
                    let (prf, palt) = (panel.sites[i].reference, panel.sites[i].alt);
                    let bits = panel.site_bits(i)?.to_vec();
                    for (k, p) in people.iter().enumerate() {
                        let a = if bit(&bits, 2 * p.index) { palt } else { prf };
                        let b = if bit(&bits, 2 * p.index + 1) { palt } else { prf };
                        rows[k].push(Row { chrom, pos, rsid: rsid_of(rs), internal: internal_of(rs), reference: code_char(prf), alt: code_char(palt), gt: format!("{}{}", code_char(a), code_char(b)) });
                    }
                }
                None => {
                    let Some(gt) = outside_panel(rf, freqs.get(&(chrom, pos)).map(Vec::as_slice).unwrap_or(&[])) else {
                        st.autosomal_left_out += 1;
                        continue;
                    };
                    if gt == rf {
                        st.autosomal_rare_as_reference += 1;
                    } else {
                        st.autosomal_fixed_as_alt += 1;
                    }
                    for r in rows.iter_mut() {
                        r.push(Row { chrom, pos, rsid: rsid_of(rs), internal: internal_of(rs), reference: code_char(rf), alt: code_char(alt), gt: format!("{0}{0}", code_char(gt)) });
                    }
                }
            }
        }
    }

    // 3. X: tramos del VCF de la fase 3.
    let x_sites: Vec<(u32, (u32, u8, u8))> = sites.range((23, 0)..(24, 0)).map(|(&(_, p), &v)| (p, v)).filter(|(p, _)| *p > PAR1_END && *p < PAR2_START).collect();
    let mut segs = Vec::new();
    if !x_sites.is_empty() {
        for k in 0..X_SEGMENTS {
            let i = (k as usize * x_sites.len()) / X_SEGMENTS as usize;
            let b = x_sites[i].0;
            segs.push((b, (b + X_SEGMENT_LEN).min(PAR2_START - 1)));
        }
    }
    segs.push(G6PD);
    st.x_segments = segs.clone();
    let x_cache = kg.join("chrX.subset.vcf");
    let x_lines = x_subset(&kg, &x_cache, &segs, &people, &mut st, log)?;
    {
        let mut by_pos: HashMap<u32, Vec<&Vec<String>>> = HashMap::new();
        for l in &x_lines {
            if let Ok(p) = l[1].parse::<u32>() {
                by_pos.entry(p).or_default().push(l);
            }
        }
        for (pos, (rs, rf, alt)) in &x_sites {
            let Some(cands) = by_pos.get(pos) else { continue };
            let rfc = code_char(*rf).to_string();
            let Some(l) = cands.iter().find(|l| l[3] == rfc) else { continue };
            let alleles: Vec<&str> = std::iter::once(l[3].as_str()).chain(l[4].split(',')).collect();
            let altc = if alleles.iter().skip(1).any(|a| *a == code_char(*alt).to_string()) { code_char(*alt) } else { alleles.get(1).and_then(|a| a.chars().next()).unwrap_or('N') };
            for (k, _) in people.iter().enumerate() {
                let gt = gt_letters(&l[5 + k], &alleles);
                rows[k].push(Row { chrom: 23, pos: *pos, rsid: rsid_of(*rs), internal: internal_of(*rs), reference: code_char(*rf), alt: altc, gt });
            }
        }
    }

    // 4. Y: posiciones del chip (build 36) -> GRCh37, y el VCF del Y.
    log("cromosoma Y");
    let mut y_chip: HashMap<u32, u32> = HashMap::new();
    for (rs, s) in &chip {
        if s.chrom36 == "Y" {
            st.y_chip += 1;
            if let Some((24, p)) = lift.map(24, s.pos36) {
                y_chip.entry(p).or_insert(*rs);
            }
        }
    }
    st.y_lifted = y_chip.len();
    {
        let mut r = open_vcf(&kg.join(Y_VCF))?;
        let mut cols: Vec<Option<usize>> = Vec::new();
        let mut line = String::new();
        let mut done: HashSet<u32> = HashSet::new();
        while r.read_line(&mut line)? > 0 {
            let l = line.trim_end();
            if l.starts_with("#CHROM") {
                cols = columns(l, &people);
            } else if !l.starts_with('#') {
                let c: Vec<&str> = l.split('\t').collect();
                if let (Ok(pos), true) = (c[1].parse::<u32>(), c.len() > 9)
                    && let Some(&rs) = y_chip.get(&pos)
                {
                    let alleles: Vec<&str> = std::iter::once(c[3]).chain(c[4].split(',')).collect();
                    if c[3].len() == 1 && alleles.len() == 2 && alleles[1].len() == 1 && done.insert(pos) {
                        for (k, p) in people.iter().enumerate() {
                            let gt = match (p.is_male(), cols[k]) {
                                (true, Some(ci)) => gt_letters(c[ci], &alleles),
                                _ => String::new(),
                            };
                            rows[k].push(Row { chrom: 24, pos, rsid: rsid_of(rs), internal: internal_of(rs), reference: c[3].chars().next().unwrap(), alt: alleles[1].chars().next().unwrap(), gt });
                        }
                    }
                }
            }
            line.clear();
        }
    }

    // 5. Mitocondria: el VCF mitocondrial y, donde no tiene variante, la rCRS. Las posiciones
    // del chip, en la rCRS (`mt_yoruba`).
    log("mitocondria");
    let rcrs = rcrs(&store)?;
    let calls: Vec<(u32, u8)> = chip.values().filter(|s| s.chrom36 == "MT").filter_map(|s| mt_call(&s.genotype).map(|b| (s.pos36, b))).collect();
    st.mt_yoruba = mt_yoruba(&calls, &rcrs);
    let mut mt_chip: BTreeMap<u32, u32> = BTreeMap::new();
    for (rs, s) in chip.iter().filter(|(_, s)| s.chrom36 == "MT") {
        if let Some(pos) = mt_on_rcrs(s.pos36, st.mt_yoruba) {
            mt_chip.entry(pos).or_insert(*rs);
        }
    }
    st.mt_chip = mt_chip.len();
    let mut mt_lines: HashMap<u32, (Vec<String>, Vec<String>)> = HashMap::new();
    {
        let mut r = open_vcf(&kg.join(MT_VCF))?;
        let mut cols: Vec<Option<usize>> = Vec::new();
        let mut line = String::new();
        while r.read_line(&mut line)? > 0 {
            let l = line.trim_end();
            if l.starts_with("#CHROM") {
                cols = columns(l, &people);
            } else if !l.starts_with('#') {
                let c: Vec<&str> = l.split('\t').collect();
                if let Ok(pos) = c[1].parse::<u32>()
                    && mt_chip.contains_key(&pos) && !mt_lines.contains_key(&pos)
                {
                    let alleles: Vec<String> = std::iter::once(c[3]).chain(c[4].split(',')).map(str::to_string).collect();
                    let gts = cols.iter().map(|ci| ci.and_then(|i| c.get(i)).unwrap_or(&".").to_string()).collect();
                    mt_lines.insert(pos, (alleles, gts));
                }
            }
            line.clear();
        }
    }
    st.mt_in_vcf = mt_lines.len();
    for (&pos, &rs) in &mt_chip {
        let Some(base) = rcrs.get((pos as usize).wrapping_sub(1)).map(|&b| b as char).filter(|b| "ACGT".contains(*b)) else { continue };
        for (k, _) in people.iter().enumerate() {
            let (gt, alt) = match mt_lines.get(&pos) {
                Some((alleles, gts)) if alleles[0].len() == 1 => {
                    let a: Vec<&str> = alleles.iter().map(String::as_str).collect();
                    let alt = alleles.get(1).and_then(|x| x.chars().next()).filter(|_| alleles[1].len() == 1).unwrap_or(base);
                    (gt_letters(&gts[k], &a), alt)
                }
                Some(_) => (String::new(), base),
                None => (base.to_string(), base),
            };
            rows[k].push(Row { chrom: 25, pos, rsid: rsid_of(rs), internal: internal_of(rs), reference: base, alt, gt });
        }
    }

    // 6. Escribir la verdad y los formatos.
    for (k, p) in people.iter().enumerate() {
        rows[k].sort_by_key(|r| (r.chrom, r.pos));
        rows[k].dedup_by_key(|r| (r.chrom, r.pos));
        truth::write(&truth::path(&p.sample), &rows[k])?;
    }
    for r in &rows[0] {
        *st.sites.entry(r.chrom_name().to_string()).or_default() += 1;
    }
    let chain = dna_db::liftover::Liftover::load(&store.open("chain_grch37_38").map_err(std::io::Error::other)?.ok_or_else(|| std::io::Error::other("chain_grch37_38"))?)
        .map_err(std::io::Error::other)?;
    for (k, p) in people.iter().enumerate() {
        log(&format!("escribiendo los ficheros de {}", p.sample));
        crate::formats::write_all(p, &rows[k], &chain)?;
    }
    std::fs::write(paths::bench_dir().join("prepare.json"), serde_json::to_vec_pretty(&st)?)?;
    Ok(st)
}

/// Las líneas de los tramos del X, solo con las columnas fijas y las de las personas (en su
/// orden): `CHROM POS ID REF ALT` + un GT por persona. Se guardan en `cache` para no bajarlas
/// otra vez.
fn x_subset(kg: &Path, cache: &Path, segs: &[(u32, u32)], people: &[Person], st: &mut PrepareStats, log: &dyn Fn(&str)) -> std::io::Result<Vec<Vec<String>>> {
    let key = format!("##segments={segs:?};people={}", people.iter().map(|p| p.sample.as_str()).collect::<Vec<_>>().join(","));
    if let Ok(text) = std::fs::read_to_string(cache)
        && text.lines().next() == Some(key.as_str())
    {
        return Ok(text.lines().skip(1).map(|l| l.split('\t').map(str::to_string).collect()).collect());
    }
    let url = format!("{KG}/{X_VCF}");
    let tbi = tabix::read_tbi(&kg.join(format!("{X_VCF}.tbi")))?;
    let header = tabix::fetch_header(&url)?;
    let cols = columns(&header, people);
    if cols.iter().any(|c| c.is_none()) {
        return Err(std::io::Error::other("alguna persona no está en el VCF del X"));
    }
    let mut out = Vec::new();
    for &(b, e) in segs {
        log(&format!("bajando X:{b}-{e}"));
        let (from, _, to) = tbi.byte_range("X", b, e).ok_or_else(|| std::io::Error::other("tramo fuera del índice"))?;
        st.x_bytes_downloaded += to - from;
        for l in tabix::fetch_region(&url, &tbi, "X", b, e)? {
            let c: Vec<&str> = l.split('\t').collect();
            if cols.iter().any(|ci| ci.is_none_or(|i| i >= c.len())) {
                continue;
            }
            let mut row: Vec<String> = c[..5].iter().map(|s| s.to_string()).collect();
            row.extend(cols.iter().map(|ci| c[ci.unwrap()].split(':').next().unwrap_or(".").to_string()));
            out.push(row);
        }
    }
    let mut text = key + "\n";
    for r in &out {
        text.push_str(&r.join("\t"));
        text.push('\n');
    }
    std::fs::write(cache, text)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genotype_outside_the_panel() {
        let f = |alt: u8, pops: [f32; 5]| Freq::of(0, alt, &[0.0, pops[0], pops[1], pops[2], pops[3], pops[4]]);
        // Rara en todas las superpoblaciones: la referencia.
        assert_eq!(outside_panel(0, &[f(2, [0.001, 0.0, 0.004, 0.0, 0.002])]), Some(0));
        // Casi fija en todas: el alternativo (antes se escribía la referencia).
        assert_eq!(outside_panel(0, &[f(2, [0.999, 1.0, 0.997, 1.0, 0.998])]), Some(2));
        // Rara en conjunto pero frecuente en una superpoblación, dos alternativos frecuentes,
        // una frecuencia que falta: no se sabe.
        assert_eq!(outside_panel(0, &[f(2, [0.001, 0.0, 0.03, 0.0, 0.0])]), None);
        assert_eq!(outside_panel(0, &[f(2, [0.4, 0.4, 0.4, 0.4, 0.4]), f(3, [0.6, 0.6, 0.6, 0.6, 0.6])]), None);
        assert_eq!(outside_panel(0, &[f(2, [0.001, f32::NAN, 0.0, 0.0, 0.0])]), None);
        assert_eq!(outside_panel(0, &[]), None);
    }

    /// Un chip con la mitocondria en la numeración Yoruba (la de hg18: 11778 es la 11777 de la
    /// rCRS) y otro en la de la rCRS; en la rCRS, 11777 es C y 11778, G.
    #[test]
    fn mitochondria_on_the_yoruba_numbering() {
        // Una rCRS de juguete: posiciones con su base, el resto A.
        let mut rcrs = vec![b'A'; 16569];
        for (p, b) in [(100, b'C'), (500, b'G'), (2000, b'T'), (11777, b'C'), (11778, b'G'), (16300, b'T')] {
            rcrs[p - 1] = b;
        }
        // Lecturas de la rCRS escritas en la numeración Yoruba (+2 de 319 a 3108, +1 de 3109 a
        // 16183, +2 desde 16196).
        let yoruba = [(100, b'C'), (502, b'G'), (2002, b'T'), (11778, b'C'), (11779, b'G'), (16302, b'T')];
        assert!(mt_yoruba(&yoruba, &rcrs));
        assert_eq!(mt_on_rcrs(11778, true), Some(11777));
        assert_eq!(mt_on_rcrs(310, true), None);
        let rcrs_calls = [(100, b'C'), (500, b'G'), (2000, b'T'), (11777, b'C'), (11778, b'G'), (16300, b'T')];
        assert!(!mt_yoruba(&rcrs_calls, &rcrs));
        assert_eq!(mt_on_rcrs(11778, false), Some(11778));
        assert!(!mt_yoruba(&[], &rcrs));
        assert_eq!((mt_call("A"), mt_call("GG"), mt_call("AG"), mt_call("--"), mt_call("D")), (Some(b'A'), Some(b'G'), None, None, None));
    }
}
