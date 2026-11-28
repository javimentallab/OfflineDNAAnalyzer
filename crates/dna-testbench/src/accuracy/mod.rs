//! Cuántas veces acierta cada apartado de origen (Ascendencia, Poblaciones antiguas,
//! Neandertal y denisovano, Haplogrupos) con personas públicas de origen conocido: 1000
//! Genomes (fase 3) y la AADR. Cada persona se aparta de todas las referencias en las que
//! está. Explicación y resultados: `docs/aciertos-origen.md`.
//!
//! Cada medida escribe una línea JSON por caso en `testdata/public/testbench/accuracy/`
//! (fuera del git); `tools/accuracy/resumen.py` saca de ellas las tablas.
//!
//! Posiciones: las de un chip de 23andMe (el fichero público CC0 del banco, el mismo de
//! `prepare`), las de todo el panel o la AADR («completo», la cota de arriba) y, para ver el
//! efecto de los formatos, las que da cada fichero del banco al leerlo.

pub mod ancestry;
pub mod ancient;
pub mod archaic;
pub mod filefam;
pub mod files;
pub mod getrm;
pub mod haplo;
pub mod impute;
pub mod kgfam;
pub mod rsid_elsewhere;

use crate::{paths, prepare, tabix};
use dna_db::panel::{bit, Panel};
use dna_db::Store;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;

pub use dna_ancestry::calibrate::Rng;

/// Baraja `v` con `rng` (Fisher-Yates): con la misma semilla, siempre el mismo orden.
pub fn shuffle<T>(rng: &mut Rng, v: &mut [T]) {
    for i in (1..v.len()).rev() {
        let j = rng.below(i + 1);
        v.swap(i, j);
    }
}

/// El nivel de un hallazgo clásico, como lo escriben las medidas.
pub(crate) fn rel_name(r: dna_health::classic::Reliability) -> &'static str {
    use dna_health::classic::Reliability::*;
    match r {
        Good => "good",
        Fair => "fair",
        Poor => "poor",
    }
}

/// Un valor como JSON (nulo si no se puede).
pub(crate) fn sval<T: serde::Serialize>(v: &T) -> serde_json::Value {
    serde_json::to_value(v).unwrap_or_default()
}

/// Carpeta de los resultados.
pub fn dir() -> PathBuf {
    paths::bench_dir().join("accuracy")
}

/// Una persona de la fase 3 de 1000 Genomes.
#[derive(Clone, Debug)]
pub struct KgPerson {
    pub sample: String,
    pub pop: String,
    pub super_pop: String,
    pub male: bool,
    /// Orden de los genotipos de la fase 3 (el del panel de imputación).
    pub index: usize,
}

/// Lista de parientes que publica 1000 Genomes (muestras con un pariente en la fase 3).
pub const RELATED_FILE: &str = "20140625_related_individuals.txt";

/// Las 2.504 personas, en el orden del panel (baja la lista de muestras si falta).
pub fn kg_list() -> std::io::Result<Vec<KgPerson>> {
    let kg = paths::kg_dir();
    std::fs::create_dir_all(&kg)?;
    let p = kg.join(crate::people::PANEL_FILE);
    tabix::fetch_file(&format!("{}/{}", prepare::KG, crate::people::PANEL_FILE), &p)?;
    let text = std::fs::read_to_string(&p)?;
    let out: Vec<KgPerson> = text
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() >= 4)
        .enumerate()
        .map(|(i, c)| KgPerson { sample: c[0].into(), pop: c[1].into(), super_pop: c[2].into(), male: c[3] == "male", index: i })
        .collect();
    // El orden tiene que ser el de la lista de poblaciones del programa (la del panel).
    let pops = dna_ancestry::refs::kg_people();
    if out.len() != pops.len() || out.iter().any(|p| pops[p.index] != p.pop) {
        return Err(std::io::Error::other("el orden de la lista de 1000 Genomes no es el del panel"));
    }
    Ok(out)
}

/// Las muestras con algún pariente en 1000 Genomes (lista publicada por 1000 Genomes): las 31
/// que quedaron fuera de la fase 3 (primera columna) y sus parientes, que están entre las
/// 2.504 (cuarta, `trio:HG00731,HG00732`). Las 31 están en la AADR: una persona de las 2.504
/// con un pariente entre ellas lo tendría en la referencia de Poblaciones antiguas y en la
/// AADR Human Origins de Ascendencia.
pub fn related() -> std::io::Result<HashSet<String>> {
    let p = paths::kg_dir().join(RELATED_FILE);
    tabix::fetch_file(&format!("{}/{}", prepare::KG, RELATED_FILE), &p)?;
    Ok(related_in(&std::fs::read_to_string(&p)?))
}

fn related_in(text: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for l in text.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').map(str::trim).collect();
        out.extend(c.first().filter(|s| !s.is_empty()).map(|s| s.to_string()));
        if let Some((_, who)) = c.get(3).and_then(|r| r.split_once(':')) {
            out.extend(who.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string));
        }
    }
    out
}

/// `per_pop` personas de cada población, al azar con la semilla `seed` (siempre las mismas),
/// dejando fuera las de `skip`. Se baraja la población entera y se toman, en ese orden, las
/// primeras que no están en `skip`: apartar a alguien solo cambia esa persona por la siguiente,
/// no las de las demás poblaciones.
pub fn pick(list: &[KgPerson], per_pop: usize, seed: u64, skip: &HashSet<String>) -> Vec<KgPerson> {
    let mut rng = Rng::new(seed);
    let mut pops: Vec<&str> = list.iter().map(|p| p.pop.as_str()).collect();
    pops.sort_unstable();
    pops.dedup();
    let mut out = Vec::new();
    for pop in pops {
        let mut pool: Vec<&KgPerson> = list.iter().filter(|p| p.pop == pop).collect();
        shuffle(&mut rng, &mut pool);
        out.extend(pool.into_iter().filter(|p| !skip.contains(&p.sample)).take(per_pop).cloned());
    }
    out
}

/// El fichero del chip (23andMe, build 36) como lo lee el programa.
pub fn chip_genome() -> std::io::Result<dna_core::Genome> {
    let p = prepare::chip_file().ok_or_else(|| std::io::Error::other("no encuentro el fichero del chip (DNA_TESTBENCH_CHIP)"))?;
    dna_core::Genome::open(&p).map_err(|e| std::io::Error::other(e.to_string()))
}

/// Posiciones autosómicas del chip en GRCh37 (índice: cromosoma - 1), ordenadas.
pub fn chip_positions(store: &Store) -> std::io::Result<Vec<Vec<u32>>> {
    let g = chip_genome()?;
    let sites = dna_ancestry::genome_sites(&g, store).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok((1..=22u8).map(|c| sites.get(&c).map(|v| v.iter().map(|x| x.0).collect()).unwrap_or_default()).collect())
}

/// Genotipos de varias personas del panel (índices) en las posiciones que da `positions` para
/// cada autosoma (`None`: todas las del panel que da `keep`), como los lee Ascendencia:
/// posición, alelos (A=0 C=1 G=2 T=3), leído. Las posiciones del chip que el panel no tiene
/// (variantes más raras) no se dan.
pub fn panel_people(store: &Store, who: &[usize], positions: &(dyn Fn(u8) -> Option<Vec<u32>> + Sync), keep: &(dyn Fn(&dna_db::panel::Site) -> bool + Sync)) -> std::io::Result<Vec<dna_ancestry::UserSites>> {
    let dir = store.panel_dir("imputation_panel");
    let next = std::sync::atomic::AtomicUsize::new(0);
    let parts: Vec<(u8, std::io::Result<Vec<Vec<(u32, u8, u8, bool)>>>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..8)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if i >= 22 {
                            break;
                        }
                        let chrom = i as u8 + 1;
                        let job = || -> std::io::Result<Vec<Vec<(u32, u8, u8, bool)>>> {
                            let mut out = vec![Vec::new(); who.len()];
                            if !Panel::path(&dir, chrom).exists() {
                                return Ok(out);
                            }
                            let mut panel = Panel::open(&dir, chrom)?;
                            let ks: Vec<usize> = match positions(chrom) {
                                Some(list) => list
                                    .iter()
                                    .filter_map(|&pos| {
                                        let k = panel.sites.partition_point(|s| s.pos < pos);
                                        let s = panel.sites.get(k)?;
                                        (s.pos == pos && panel.sites.get(k + 1).is_none_or(|x| x.pos != pos)).then_some(k)
                                    })
                                    .collect(),
                                None => (0..panel.sites.len()).filter(|&k| keep(&panel.sites[k]) && (k == 0 || panel.sites[k - 1].pos != panel.sites[k].pos) && panel.sites.get(k + 1).is_none_or(|x| x.pos != panel.sites[k].pos)).collect(),
                            };
                            for k in ks {
                                let s = panel.sites[k];
                                let bits = panel.site_bits(k)?;
                                for (t, &i) in who.iter().enumerate() {
                                    let a = if bit(bits, 2 * i) { s.alt } else { s.reference };
                                    let b = if bit(bits, 2 * i + 1) { s.alt } else { s.reference };
                                    out[t].push((s.pos, a, b, false));
                                }
                            }
                            Ok(out)
                        };
                        mine.push((chrom, job()));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("hilo del panel")).collect()
    });
    let mut out: Vec<dna_ancestry::UserSites> = vec![HashMap::new(); who.len()];
    for (chrom, r) in parts {
        for (t, v) in r?.into_iter().enumerate() {
            if !v.is_empty() {
                out[t].insert(chrom, v);
            }
        }
    }
    Ok(out)
}

/// Fichero JSONL de resultados: una línea por caso. `fresh` lo empieza de nuevo; si no, se
/// añade y los casos ya hechos (`done`) se pueden saltar.
pub struct Out {
    file: std::fs::File,
    pub done: HashSet<String>,
}

impl Out {
    pub fn open(name: &str, fresh: bool) -> std::io::Result<Out> {
        std::fs::create_dir_all(dir())?;
        let p = dir().join(name);
        let mut done = HashSet::new();
        if !fresh
            && let Ok(text) = std::fs::read_to_string(&p)
        {
            for l in text.lines() {
                if let Some(k) = serde_json::from_str::<serde_json::Value>(l).ok().and_then(|v| v.get("case").and_then(|c| c.as_str()).map(str::to_string)) {
                    done.insert(k);
                }
            }
        }
        let file = std::fs::OpenOptions::new().create(true).write(true).append(!fresh).truncate(fresh).open(&p)?;
        Ok(Out { file, done })
    }

    /// Para las órdenes que pasan una lista de casos que puede ser solo una parte del fichero
    /// (`pairs`, `trio`): con `fresh` se rehacen los casos de `cases` y las líneas de los demás
    /// se quedan como estaban (y cuentan como hechas); sin `fresh`, como `open`.
    pub fn open_redo(name: &str, fresh: bool, cases: &HashSet<String>) -> std::io::Result<Out> {
        if fresh {
            let p = dir().join(name);
            if let Ok(text) = std::fs::read_to_string(&p) {
                // Se escribe aparte y se pone en su sitio: si se corta, el fichero de antes queda entero.
                let tmp = dir().join(format!("{name}.tmp"));
                std::fs::write(&tmp, other_cases(&text, cases))?;
                std::fs::rename(&tmp, &p)?;
            }
        }
        Out::open(name, false)
    }

    pub fn write(&mut self, v: &serde_json::Value) -> std::io::Result<()> {
        writeln!(self.file, "{}", serde_json::to_string(v).unwrap_or_default())?;
        self.file.flush()
    }
}

/// Las líneas de un fichero de resultados que no son de los casos `cases`.
fn other_cases(text: &str, cases: &HashSet<String>) -> String {
    let case_of = |l: &str| serde_json::from_str::<serde_json::Value>(l).ok().and_then(|v| v.get("case").and_then(|c| c.as_str()).map(str::to_string));
    text.lines().filter(|l| case_of(l).is_none_or(|c| !cases.contains(&c))).map(|l| format!("{l}\n")).collect()
}

/// Valor de una opción `--nombre valor`.
pub fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).map(String::as_str)
}

pub fn opt_num(args: &[String], name: &str, default: usize) -> usize {
    opt(args, name).and_then(|v| v.parse().ok()).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--fresh` en `trio` y `pairs` con una lista de parte de los casos: se van solo los de
    /// la lista; los demás (los «comun» de GIAB) se quedan.
    #[test]
    fn redoing_some_cases_keeps_the_others() {
        let text = "{\"case\":\"HG002_trio\",\"x\":1}\n{\"case\":\"comun_HG002\",\"x\":2}\n{\"case\":\"HG003_par\",\"x\":3}\n";
        let redo = HashSet::from(["HG002_trio".to_string(), "HG003_par".to_string()]);
        assert_eq!(other_cases(text, &redo), "{\"case\":\"comun_HG002\",\"x\":2}\n");
        assert_eq!(other_cases(text, &HashSet::new()), text);
    }

    #[test]
    fn relatives_of_both_columns() {
        let text = "Sample \tPopulation\tGender\tReason for exclusion\n\
HG00733\tPUR\tfemale\ttrio:HG00731,HG00732\n\
NA19660\tMXL\tfemale\tSecond Order:NA19664\n";
        let r = related_in(text);
        for s in ["HG00733", "HG00731", "HG00732", "NA19660", "NA19664"] {
            assert!(r.contains(s), "{s}");
        }
        assert_eq!(r.len(), 5);
    }

    #[test]
    fn skipping_someone_changes_only_that_person() {
        let list: Vec<KgPerson> = (0..40)
            .map(|i| KgPerson { sample: format!("S{i}"), pop: ["AAA", "BBB", "CCC", "DDD"][i % 4].into(), super_pop: "X".into(), male: false, index: i })
            .collect();
        let none = pick(&list, 3, 7, &HashSet::new());
        let gone = none[1].sample.clone();
        let some = pick(&list, 3, 7, &HashSet::from([gone.clone()]));
        assert!(!some.iter().any(|p| p.sample == gone));
        let changed: Vec<_> = none.iter().zip(&some).filter(|(a, b)| a.sample != b.sample).collect();
        // Solo la población de esa persona: las suyas siguientes suben un puesto.
        assert!(changed.iter().all(|(a, _)| a.pop == none[1].pop), "{changed:?}");
        assert_eq!(none.len(), some.len());
    }
}
