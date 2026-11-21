//! The present-day people of the AADR "Human Origins" set (Allen Ancient DNA Resource, Reich
//! lab, Harvard): about 7,000 people of some 100 countries genotyped at 584,131 positions
//! (GRCh37), most of them on the Affymetrix Human Origins array and the rest from whole
//! genomes. The Ancestry section uses them as a reference by country and region.
//!
//! The download is the whole release (also thousands of ancient people); only the present-day
//! people that can be used are kept, and only the positions common among them.
//!
//! # Who is kept
//!
//! A record of the annotation is kept when it is present-day (date 0 BP), has a country, is
//! not a reference genome (chimpanzee, hg19…), the annotation does not flag it as doubtful
//! (assessment `QUESTIONABLE`, `CRITICAL` or `FAIL`), and its group label is not one the AADR
//! uses to set people aside: labels with `-` (`-o…` outliers, `-QCremove`, `-oRelative`
//! relatives, `-Dup` duplicates, `-Discovery` people used to choose the array's positions,
//! `-1`/`-2` subclusters), `Ignore_…`, `_WGA` (whole-genome amplified DNA, less reliable
//! genotypes) and `_1`/`_2` subclusters. A person with several records (array and genome)
//! keeps one: diploid before pseudo-haploid, then the one with most positions.
//!
//! # Files (folder `<id>.dataset`)
//!
//! * `people.tsv`: one line per person kept, in genotype order: individual id, genetic id,
//!   group label, country (AADR "Political Entity", in English), locality, latitude,
//!   longitude, data type, diploid (1/0), positions with data, publication.
//! * `sites.bin`: `HOSITES1`, u32 count, then per position chromosome (u8, 1-22), GRCh37
//!   position (u32 LE), reference allele and counted allele (u8, A=0 C=1 G=2 T=3), sorted.
//! * `genotypes.bin`: `HOGENO01`, u32 people, u32 positions, then one row per position of
//!   `ceil(people / 4)` bytes: person `i` in byte `i / 4`, bits `2 * (i % 4)`, the copies of
//!   the counted allele (0, 1, 2) or 3 when missing. Pseudo-haploid people (one read per
//!   position, data type "Shotgun") only have 0 or 2 and count as one allele.
//!
//! Positions kept: autosomal, both alleles A/C/G/T and not A/T or C/G (the array has none),
//! and both alleles common (`MIN_MAF`) among the people kept.

use crate::catalog::Source;
use crate::import::{today, ImportError};
use crate::store::{Installed, Store};
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Order of the downloaded parts (see the catalog).
pub const PART_ANNO: usize = 0;
pub const PART_IND: usize = 1;
pub const PART_SNP: usize = 2;
pub const PART_GENO: usize = 3;

pub const PEOPLE: &str = "people.tsv";
pub const SITES: &str = "sites.bin";
pub const GENOTYPES: &str = "genotypes.bin";
const SITES_MAGIC: &[u8; 8] = b"HOSITES1";
pub(crate) const GENO_MAGIC: &[u8; 8] = b"HOGENO01";
const GENO_HEADER: u64 = 16;
const TGENO_HEADER: u64 = 48;
/// Both alleles at least this common among the people kept.
pub const MIN_MAF: f64 = 0.05;
/// Positions transposed at a time on import (a multiple of 4).
const CHUNK: usize = 65_536;

/// One person kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Person {
    pub individual_id: String,
    pub genetic_id: String,
    /// AADR group label (`Spanish`, `TSI`, `Basque`…).
    pub group: String,
    /// AADR "Political Entity", in English.
    pub country: String,
    pub locality: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub data_type: String,
    /// Both alleles called; otherwise one read per position (counts as one allele).
    pub diploid: bool,
    /// Positions of the Human Origins set with data.
    pub snps: u32,
    pub publication: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub chrom: u8,
    pub pos: u32,
    pub reference: u8,
    /// The allele whose copies the genotypes count.
    pub alt: u8,
}

#[derive(Debug, thiserror::Error)]
pub enum HoError {
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("the AADR Human Origins files are damaged: {0}")]
    Damaged(String),
}

/// Copies of the counted allele of person `i` in a genotype row (3 = no data).
#[inline]
pub fn genotype(row: &[u8], i: usize) -> u8 {
    (row[i >> 2] >> (2 * (i & 3))) & 3
}

/// The installed dataset.
pub struct Ho {
    dir: PathBuf,
    pub people: Vec<Person>,
    pub sites: Vec<Site>,
    /// Bytes of each genotype row.
    pub row_len: usize,
}

impl Ho {
    /// The dataset if it is installed with the current importer.
    pub fn open(store: &Store, id: &str) -> Result<Option<Ho>, HoError> {
        if !store.is_current(id) {
            return Ok(None);
        }
        Ho::open_dir(&store.data_path(id)).map(Some)
    }

    pub fn open_dir(dir: &Path) -> Result<Ho, HoError> {
        let people = read_people(&dir.join(PEOPLE))?;
        let sites = read_sites(&dir.join(SITES))?;
        let row_len = people.len().div_ceil(4);
        let mut head = [0u8; GENO_HEADER as usize];
        File::open(dir.join(GENOTYPES))?.read_exact(&mut head)?;
        let n_people = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        let n_sites = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        let len = std::fs::metadata(dir.join(GENOTYPES))?.len();
        if &head[..8] != GENO_MAGIC || n_people != people.len() || n_sites != sites.len() || len != GENO_HEADER + (row_len * sites.len()) as u64 {
            return Err(HoError::Damaged("genotype file".into()));
        }
        Ok(Ho { dir: dir.to_path_buf(), people, sites, row_len })
    }

    /// Positions of one chromosome (indices into `sites`).
    pub fn chrom_range(&self, chrom: u8) -> std::ops::Range<usize> {
        let a = self.sites.partition_point(|s| s.chrom < chrom);
        let b = self.sites.partition_point(|s| s.chrom <= chrom);
        a..b
    }

    /// Read the genotype rows of the positions `idx` (sorted, ascending) and give each one
    /// to `f(index, row)`. Every call opens its own file, so several threads can read.
    pub fn rows(&self, idx: &[usize], mut f: impl FnMut(usize, &[u8])) -> std::io::Result<()> {
        let mut file = File::open(self.dir.join(GENOTYPES))?;
        let mut row = vec![0u8; self.row_len];
        let mut at = u64::MAX;
        for &j in idx {
            let off = GENO_HEADER + (j * self.row_len) as u64;
            if off != at {
                file.seek(SeekFrom::Start(off))?;
            }
            file.read_exact(&mut row)?;
            at = off + self.row_len as u64;
            f(j, &row);
        }
        Ok(())
    }
}

fn read_sites(path: &Path) -> Result<Vec<Site>, HoError> {
    let b = std::fs::read(path)?;
    if b.len() < 12 || &b[..8] != SITES_MAGIC {
        return Err(HoError::Damaged("position list".into()));
    }
    let n = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
    if b.len() != 12 + 7 * n {
        return Err(HoError::Damaged("position list size".into()));
    }
    Ok(b[12..]
        .chunks_exact(7)
        .map(|c| Site { chrom: c[0], pos: u32::from_le_bytes(c[1..5].try_into().unwrap()), reference: c[5], alt: c[6] })
        .collect())
}

fn opt_num(s: &str) -> Option<f64> {
    s.parse::<f64>().ok().filter(|x| x.is_finite())
}

fn read_people(path: &Path) -> Result<Vec<Person>, HoError> {
    let text = std::fs::read_to_string(path)?;
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 11 {
            return Err(HoError::Damaged("people list".into()));
        }
        out.push(Person {
            individual_id: f[0].into(),
            genetic_id: f[1].into(),
            group: f[2].into(),
            country: f[3].into(),
            locality: f[4].into(),
            lat: opt_num(f[5]),
            lon: opt_num(f[6]),
            data_type: f[7].into(),
            diploid: f[8] == "1",
            snps: f[9].parse().unwrap_or(0),
            publication: f[10].into(),
        });
    }
    Ok(out)
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

pub(crate) fn write_people(path: &Path, people: &[Person]) -> std::io::Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    writeln!(w, "#individual_id\tgenetic_id\tgroup\tcountry\tlocality\tlat\tlon\tdata_type\tdiploid\tsnps\tpublication")?;
    let n = |x: Option<f64>| x.map(|v| v.to_string()).unwrap_or_default();
    for p in people {
        writeln!(
            w,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            clean(&p.individual_id),
            clean(&p.genetic_id),
            clean(&p.group),
            clean(&p.country),
            clean(&p.locality),
            n(p.lat),
            n(p.lon),
            clean(&p.data_type),
            p.diploid as u8,
            p.snps,
            clean(&p.publication)
        )?;
    }
    w.flush()
}

pub(crate) fn write_sites(path: &Path, sites: &[Site]) -> std::io::Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    w.write_all(SITES_MAGIC)?;
    w.write_all(&(sites.len() as u32).to_le_bytes())?;
    for s in sites {
        w.write_all(&[s.chrom])?;
        w.write_all(&s.pos.to_le_bytes())?;
        w.write_all(&[s.reference, s.alt])?;
    }
    w.flush()
}

/// Columns of the annotation, found by the start of their long header names.
struct Columns {
    genetic_id: usize,
    individual_id: Option<usize>,
    date_mean: usize,
    group: usize,
    locality: Option<usize>,
    country: usize,
    lat: Option<usize>,
    lon: Option<usize>,
    data_type: Option<usize>,
    snps: Option<usize>,
    assessment: Option<usize>,
    publication: Option<usize>,
}

fn columns(header: &str) -> Result<Columns, ImportError> {
    let h: Vec<String> = header.split('\t').map(|x| x.trim().trim_matches('"').split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase()).collect();
    let find = |starts: &str| h.iter().position(|x| x.starts_with(starts));
    let need = |o: Option<usize>| o.ok_or(ImportError::Format("the AADR annotation file"));
    let snps = h.iter().position(|x| x.starts_with("snps hit on autosomal targets") && x.contains(" on ho snpset"));
    Ok(Columns {
        genetic_id: need(find("genetic id"))?,
        individual_id: find("individual id").or(find("master id")),
        date_mean: need(find("date mean in bp"))?,
        group: need(find("group id"))?,
        locality: find("locality"),
        country: need(find("political entity"))?,
        lat: find("lat"),
        lon: find("long"),
        data_type: find("data type"),
        snps: snps.or(find("snps hit on autosomal targets")),
        assessment: h.iter().position(|x| x == "assessment"),
        publication: find("publication abbreviation").or(find("publication")),
    })
}

/// AADR writes `..` for an empty field, and quotes some texts.
fn field<'a>(f: &[&'a str], i: Option<usize>) -> &'a str {
    match i.and_then(|i| f.get(i)).map(|x| x.trim().trim_matches('"').trim()) {
        Some("..") | None => "",
        Some(x) => x,
    }
}

/// Whether a group label is one the AADR uses to set people aside (see the module notes).
pub fn set_aside(group: &str) -> bool {
    let g = group.trim();
    if g.is_empty() || g.contains('-') || g.to_ascii_lowercase().starts_with("ignore") || g.ends_with("_WGA") {
        return true;
    }
    // `Yakut_1`, `BedouinB_2`: subclusters of a population.
    matches!(g.rsplit_once('_'), Some((head, tail)) if !head.is_empty() && !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()))
}

/// The present-day people of the annotation that can be used, one record each, with their
/// record number in the genotype file. `ind`: the genetic ids in genotype order.
pub fn people_from_annotation(anno: &str, ind: &[String]) -> Result<Vec<(u32, Person)>, ImportError> {
    let mut lines = anno.lines();
    let cols = columns(lines.next().ok_or(ImportError::Format("the AADR annotation file"))?)?;
    let index: std::collections::HashMap<&str, u32> = ind.iter().enumerate().map(|(i, g)| (g.as_str(), i as u32)).collect();
    let mut best: std::collections::HashMap<String, (u32, Person)> = std::collections::HashMap::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let gid = field(&f, Some(cols.genetic_id));
        let Some(&rec) = index.get(gid) else { continue };
        if field(&f, Some(cols.date_mean)).parse::<f64>().ok() != Some(0.0) {
            continue;
        }
        let group = field(&f, Some(cols.group));
        let country = field(&f, Some(cols.country));
        let data_type = field(&f, cols.data_type);
        let assessment = field(&f, cols.assessment).to_ascii_uppercase();
        if country.is_empty()
            || gid.ends_with(".REF")
            || data_type.eq_ignore_ascii_case("Reference Genome")
            || set_aside(group)
            || ["QUESTIONABLE", "CRITICAL", "FAIL"].iter().any(|w| assessment.contains(w))
        {
            continue;
        }
        let diploid = data_type.eq_ignore_ascii_case("HumanOrigins") || gid.ends_with(".DG") || gid.ends_with(".HO") || data_type.to_ascii_lowercase().contains("diploid");
        let p = Person {
            individual_id: Some(field(&f, cols.individual_id)).filter(|x| !x.is_empty()).unwrap_or(gid).to_string(),
            genetic_id: gid.to_string(),
            group: group.to_string(),
            country: country.to_string(),
            locality: field(&f, cols.locality).to_string(),
            lat: opt_num(&field(&f, cols.lat).replace(',', "")),
            lon: opt_num(&field(&f, cols.lon).replace(',', "")),
            data_type: data_type.to_string(),
            diploid,
            snps: field(&f, cols.snps).replace(',', "").parse().unwrap_or(0),
            publication: field(&f, cols.publication).to_string(),
        };
        // One record per person: diploid first, then the one with most positions.
        let better = |old: &Person| (p.diploid, p.snps) > (old.diploid, old.snps);
        match best.get(&p.individual_id) {
            Some((_, old)) if !better(old) => {}
            _ => {
                best.insert(p.individual_id.clone(), (rec, p));
            }
        }
    }
    let mut out: Vec<(u32, Person)> = best.into_values().collect();
    out.sort_by_key(|x| x.0);
    Ok(out)
}

fn base(s: &str) -> u8 {
    match s {
        "A" => 0,
        "C" => 1,
        "G" => 2,
        "T" => 3,
        _ => 255,
    }
}

/// Import a downloaded release: parts in the catalog order (annotation, people, positions,
/// genotypes). The downloads are removed once it is installed.
pub fn import(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    if downloaded.len() != 4 {
        return Err(ImportError::Format("the AADR Human Origins release (four files)"));
    }
    let final_dir = store.data_path(s.id);
    let tmp = final_dir.with_extension("dataset.tmp");
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
    let result = build(&tmp, downloaded, on_progress, cancelled);
    let (people, sites) = match result {
        Ok(x) => x,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
    };
    if final_dir.exists() {
        std::fs::remove_dir_all(&final_dir)?;
    }
    std::fs::rename(&tmp, &final_dir)?;
    let disk: u64 = std::fs::read_dir(&final_dir)?.filter_map(|e| e.ok()?.metadata().ok()).map(|m| m.len()).sum();
    let info = Installed { version: version.to_string(), installed_at: today(), disk_bytes: disk, rows: people as u64, schema: s.importer.schema() };
    store.mark_installed(s.id, info.clone())?;
    let _ = sites;
    for f in downloaded {
        let _ = std::fs::remove_file(f);
    }
    Ok(info)
}

/// Write the dataset into `dir`; returns the people and positions kept.
fn build(dir: &Path, downloaded: &[PathBuf], on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<(usize, usize), ImportError> {
    // Positions, in genotype order.
    let mut snps: Vec<(u8, u32, u8, u8)> = Vec::with_capacity(600_000);
    for line in BufReader::with_capacity(1 << 20, File::open(&downloaded[PART_SNP])?).lines() {
        let line = line?;
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        if f.len() < 6 {
            return Err(ImportError::Format("the AADR position list"));
        }
        let chrom: u8 = f[1].parse().unwrap_or(0);
        let pos: u32 = f[3].parse().map_err(|_| ImportError::Format("the AADR position list"))?;
        // The genotypes count allele 1 (column 5).
        snps.push((chrom, pos, base(f[5]), base(f[4])));
    }
    let ind: Vec<String> = BufReader::new(File::open(&downloaded[PART_IND])?)
        .lines()
        .map(|l| l.map(|l| l.split_whitespace().next().unwrap_or("").to_string()))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect();
    let anno = std::fs::read(&downloaded[PART_ANNO])?;
    let kept = people_from_annotation(&String::from_utf8_lossy(&anno), &ind)?;
    if kept.is_empty() {
        return Err(ImportError::Format("the AADR annotation file (no present-day people)"));
    }
    on_progress(1);

    // The genotype file must describe these people and positions.
    let geno = &downloaded[PART_GENO];
    let mut head = [0u8; TGENO_HEADER as usize];
    File::open(geno)?.read_exact(&mut head)?;
    let head_text = String::from_utf8_lossy(&head);
    let h: Vec<&str> = head_text.trim_end_matches('\0').split_whitespace().collect();
    if h.first() != Some(&"TGENO") || h.get(1).and_then(|x| x.parse::<usize>().ok()) != Some(ind.len()) || h.get(2).and_then(|x| x.parse::<usize>().ok()) != Some(snps.len()) {
        return Err(ImportError::Format("the AADR genotype file (TGENO)"));
    }
    let rl = snps.len().div_ceil(4);
    if std::fs::metadata(geno)?.len() != TGENO_HEADER + (rl * ind.len()) as u64 {
        return Err(ImportError::Format("the AADR genotype file (size)"));
    }

    // Transposed a chunk of positions at a time: each person's bytes for the chunk, then one
    // row per position.
    let n = kept.len();
    let row_len = n.div_ceil(4);
    let mut out = BufWriter::with_capacity(1 << 22, File::create(dir.join(GENOTYPES))?);
    out.write_all(GENO_MAGIC)?;
    out.write_all(&[0u8; 8])?;
    let mut sites: Vec<Site> = Vec::new();
    let threads = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4).clamp(1, 8);
    let mut row = vec![0u8; row_len];
    for (ci, start) in (0..snps.len()).step_by(CHUNK).enumerate() {
        if cancelled() {
            return Err(ImportError::Cancelled);
        }
        let end = (start + CHUNK).min(snps.len());
        let (b0, b1) = (start / 4, end.div_ceil(4));
        let width = b1 - b0;
        let mut buf = vec![0u8; n * width];
        let per = n.div_ceil(threads);
        std::thread::scope(|sc| -> std::io::Result<()> {
            let hs: Vec<_> = buf
                .chunks_mut(per * width)
                .enumerate()
                .map(|(t, part)| {
                    let kept = &kept;
                    sc.spawn(move || -> std::io::Result<()> {
                        let mut file = File::open(geno)?;
                        for (k, dest) in part.chunks_mut(width).enumerate() {
                            let rec = kept[t * per + k].0 as u64;
                            file.seek(SeekFrom::Start(TGENO_HEADER + rec * rl as u64 + b0 as u64))?;
                            file.read_exact(dest)?;
                        }
                        Ok(())
                    })
                })
                .collect();
            for h in hs {
                h.join().expect("AADR HO reader thread")?;
            }
            Ok(())
        })?;
        for j in start..end {
            let (chrom, pos, r, a) = snps[j];
            if !(1..=22).contains(&chrom) || r > 3 || a > 3 || r == a || r + a == 3 {
                continue;
            }
            let (byte, shift) = ((j >> 2) - b0, 6 - 2 * (j & 3));
            row.iter_mut().for_each(|x| *x = 0);
            let (mut alt, mut called) = (0u32, 0u32);
            for (i, (_, p)) in kept.iter().enumerate() {
                let g = (buf[i * width + byte] >> shift) & 3;
                row[i >> 2] |= g << (2 * (i & 3));
                if g == 3 {
                    continue;
                }
                if p.diploid {
                    alt += g as u32;
                    called += 2;
                } else {
                    alt += (g / 2) as u32;
                    called += 1;
                }
            }
            if called == 0 {
                continue;
            }
            let af = alt as f64 / called as f64;
            if !(MIN_MAF..=1.0 - MIN_MAF).contains(&af) {
                continue;
            }
            out.write_all(&row)?;
            sites.push(Site { chrom, pos, reference: r, alt: a });
        }
        on_progress(2 + ci as u64);
    }
    if sites.windows(2).any(|w| (w[0].chrom, w[0].pos) >= (w[1].chrom, w[1].pos)) {
        return Err(ImportError::Format("the AADR position list (not sorted)"));
    }
    out.flush()?;
    let mut f = out.into_inner().map_err(|e| e.into_error())?;
    f.seek(SeekFrom::Start(8))?;
    f.write_all(&(n as u32).to_le_bytes())?;
    f.write_all(&(sites.len() as u32).to_le_bytes())?;
    drop(f);
    write_sites(&dir.join(SITES), &sites)?;
    let people: Vec<Person> = kept.into_iter().map(|(_, p)| p).collect();
    write_people(&dir.join(PEOPLE), &people)?;
    Ok((people.len(), sites.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A release of five records (four people) and six positions, in the AADR formats.
    fn write_release(dir: &Path) -> Vec<PathBuf> {
        let anno = "Genetic ID (suffices…)\tIndividual ID\t\"Date mean in BP in years before 1950 CE [OxCal mu]\"\tGroup ID\tLocality\tPolitical Entity\tLatitude\tLongitude\tData type\tSNPs hit on autosomal targets (Computed using easystats on 1240k snpset)\tSNPs hit on autosomal targets (Computed using easystats on HO snpset)\tASSESSMENT\tPublication abbreviation\n\
A1.HO\tA1\t0\tSpanish\tGirona (Catalonia)\tSpain\t42.3\t2.9\tHumanOrigins\t..\t500000\tPass\tBiagini2019\n\
A1.DG\tA1\t0\tSpanish\tGirona (Catalonia)\tSpain\t42.3\t2.9\tShotgun.diploid\t..\t580000\tPass\tX2022\n\
B2.SG\tB2\t0\tFrench\tParis\tFrance\t48.8\t2.3\tShotgun\t..\t300000\tPROVISIONAL_PASS\tY\n\
C3.HO\tC3\t0\tFrench-o\tParis\tFrance\t48.8\t2.3\tHumanOrigins\t..\t500000\tPass\tY\n\
D4.AG\tD4\t3500\tSpain_BA\tLa Bastida\tSpain\t37.9\t-1.5\t1240k\t..\t200000\tPass\tZ\n\
E5.HO\tE5\t0\tIBS\t..\tSpain\t..\t..\tHumanOrigins\t..\t500000\tQuestionable\tZ\n\
F6.HO\tF6\t0\tTuscan\tFlorence\tItaly\t43.8\t11.2\tHumanOrigins\t..\t500000\tPass\tZ\n";
        let ind = "A1.HO M Spanish\nA1.DG M Spanish\nB2.SG F French\nC3.HO M French-o\nD4.AG M Spain_BA\nE5.HO F IBS\nF6.HO F Tuscan\n";
        // Six positions: two kept (A/G, C/T); X chromosome, A/T, rare and a lone common one.
        let snp = "rs1 1 0.0 100 G A\nrs2 1 0.0 200 T C\nrs3 1 0.0 300 A T\nrs4 2 0.0 50 G A\nrs5 23 0.0 10 A C\nrs6 22 0.0 70 C T\n";
        let rec = |v: [u8; 6]| -> [u8; 2] {
            let mut b = [0xFFu8; 2];
            for (j, x) in v.iter().enumerate() {
                b[j >> 2] &= !(3 << (6 - 2 * (j & 3)));
                b[j >> 2] |= x << (6 - 2 * (j & 3));
            }
            b
        };
        let mut geno = format!("TGENO {:7} {:7} 0 0", 7, 6).into_bytes();
        geno.resize(48, 0);
        geno.extend(rec([0, 0, 0, 0, 0, 0])); // A1.HO (not kept: A1.DG has more positions)
        geno.extend(rec([2, 1, 1, 0, 1, 1])); // A1.DG
        geno.extend(rec([0, 2, 2, 0, 2, 3])); // B2.SG pseudo-haploid
        geno.extend(rec([2, 2, 2, 2, 2, 2])); // C3.HO set aside
        geno.extend(rec([2, 2, 2, 2, 2, 2])); // D4.AG ancient
        geno.extend(rec([2, 2, 2, 2, 2, 2])); // E5.HO questionable
        geno.extend(rec([1, 0, 1, 0, 2, 2])); // F6.HO
        let paths: Vec<PathBuf> = ["anno", "ind", "snp", "geno"].iter().map(|n| dir.join(format!("r.{n}"))).collect();
        std::fs::write(&paths[0], anno).unwrap();
        std::fs::write(&paths[1], ind).unwrap();
        std::fs::write(&paths[2], snp).unwrap();
        std::fs::write(&paths[3], geno).unwrap();
        paths
    }

    #[test]
    fn keeps_usable_present_day_people_once() {
        assert!(set_aside("Tubalar-QCremove") && set_aside("Greek_WGA") && set_aside("Yakut_1") && set_aside("Ignore_Iranian"));
        assert!(!set_aside("Spanish") && !set_aside("Yemeni_Desert") && !set_aside("Russian_Archangelsk_Pinezhsky") && !set_aside("IBS_CanaryIslands"));
    }

    #[test]
    fn imports_and_reads_the_present_day_people() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let parts = write_release(dir.path());
        let src = crate::catalog::source("aadr_ho").unwrap();
        let info = crate::import::import(&store, src, &parts, "v66.p1", &mut |_| {}, &|| false).unwrap();
        assert_eq!(info.rows, 3);
        assert!(!parts[3].exists(), "the downloads are removed");
        let ho = Ho::open(&store, "aadr_ho").unwrap().unwrap();
        let ids: Vec<&str> = ho.people.iter().map(|p| p.genetic_id.as_str()).collect();
        assert_eq!(ids, vec!["A1.DG", "B2.SG", "F6.HO"]);
        assert!(ho.people[0].diploid && !ho.people[1].diploid);
        assert_eq!(ho.people[0].locality, "Girona (Catalonia)");
        assert_eq!(ho.people[2].lat, Some(43.8));
        // Kept: rs1 (1:100, counted G), rs2 (1:200, counted T), rs4 (2:50). Dropped: A/T,
        // X chromosome; rs6 is common (1 + 1 + 2 of 2 + 1 + 2 alleles... ) but checked below.
        let pos: Vec<(u8, u32)> = ho.sites.iter().map(|s| (s.chrom, s.pos)).collect();
        assert!(pos.contains(&(1, 100)) && pos.contains(&(1, 200)) && !pos.contains(&(1, 300)) && !pos.iter().any(|p| p.0 == 23));
        // rs4: nobody carries G (0 copies everywhere): too rare.
        assert!(!pos.contains(&(2, 50)));
        assert_eq!(ho.sites[0], Site { chrom: 1, pos: 100, reference: 0, alt: 2 });
        let mut seen = Vec::new();
        ho.rows(&[0, 1], |j, row| seen.push((j, (0..3).map(|i| genotype(row, i)).collect::<Vec<_>>()))).unwrap();
        assert_eq!(seen, vec![(0, vec![2, 0, 1]), (1, vec![1, 2, 0])]);
        // rs6 on chromosome 22: missing for the pseudo-haploid person.
        let k = ho.sites.iter().position(|s| s.chrom == 22).unwrap();
        ho.rows(&[k], |_, row| assert_eq!(genotype(row, 1), 3)).unwrap();
        assert_eq!(ho.chrom_range(1), 0..2);
        store.remove("aadr_ho").unwrap();
        assert!(!store.data_path("aadr_ho").exists());
    }
}
