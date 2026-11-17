//! The Allen Ancient DNA Resource (AADR, Reich lab, Harvard), "1240K" release: thousands of
//! ancient and present-day people genotyped at about 1.23 million positions (GRCh37).
//!
//! It is shared by two sections: "Ancient populations" (which ancient people your DNA is most
//! like) and "Your traits in history" (how common each allele was in each period and region).
//!
//! # What the importer keeps (folder `<id>.dataset`)
//!
//! * `samples.sqlite`, table `sample`, one row per genotype record, in record order:
//!   `idx` (record number in `genotypes.tgeno`), `genetic_id` (with the AADR suffix of the
//!   data type: `.AG`, `.SG`, `.DG`…), `individual_id` (the same person may have several
//!   records, one per data type), `best` (1 on the record of each person with most positions:
//!   use only those to count people once), `group_id` (AADR group label, e.g.
//!   `Spain_LateAntiquity`), `locality`, `country` (as AADR writes it, in English), `lat`,
//!   `lon`, `date_bp` (mean date in years before 1950; 0 = present-day), `date_sd`, `date_text`
//!   (the full date as AADR gives it), `data_type`, `diploid` (1 = both alleles called, 0 =
//!   one randomly chosen read per position: "pseudo-haploid"), `snps` (autosomal positions of
//!   the 1240K set with data), `sex`, `assessment` (AADR quality: `Pass`, `PROVISIONAL_PASS`,
//!   `Questionable`, `CRITICAL`…), `publication`, `doi`, `y_haplogroup`, `mt_haplogroup`,
//!   `family` (relatives in the same data, as AADR notes them).
//! * `snps.bin`: the positions, in genotype order (sorted by chromosome and position).
//!   Header `AADRSNP1` + count (u32 LE), then 11 bytes per position: chromosome (u8: 1-22,
//!   23 = X, 24 = Y, 90 = MT, 91 = XY), GRCh37 position (u32 LE), allele 1 and allele 2 (u8
//!   codes A=0 C=1 G=2 T=3, 255 other), rsID number (u32 LE, 0 if none).
//! * `pca.bin` and `coords.bin`: principal components computed on the present-day people and
//!   the place of every record among them (see `aadr_pca`), to compare genomes by distance.
//! * `genotypes.tgeno`: the original AADR genotype file, unchanged ("TGENO", transposed
//!   packed EIGENSTRAT): a 48-byte text header `TGENO <people> <positions> <hash> <hash>`,
//!   then one record per person (`.ind` order = `idx`) of `ceil(positions / 4)` bytes.
//!   Position `j` is in byte `j / 4`, bits `6 - 2 * (j % 4)` and up (the first position in
//!   the highest two bits): the number of copies of **allele 1** (0, 1 or 2), 3 = no data.
//!   Pseudo-haploid records only have 0 or 2.
//!
//! # Frequencies by period and region
//!
//! [`Aadr::scan`] reads the records of the chosen people (by `idx`) in parallel; with
//! [`genotype`] each one gives its allele-1 copies at any position. An allele frequency in a
//! group of people is `sum(copies) / sum(alleles)`, where a pseudo-haploid record adds 1
//! allele (`copies / 2`) and a diploid one adds 2.

use crate::catalog::Source;
use crate::import::{today, ImportError};
use crate::store::{Installed, Store};
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Order of the downloaded parts (see the catalog).
pub const PART_ANNO: usize = 0;
pub const PART_IND: usize = 1;
pub const PART_SNP: usize = 2;
pub const PART_GENO: usize = 3;

pub const SAMPLES: &str = "samples.sqlite";
pub const SNPS: &str = "snps.bin";
pub const GENOTYPES: &str = "genotypes.tgeno";
const TGENO_HEADER: u64 = 48;
const SNP_MAGIC: &[u8; 8] = b"AADRSNP1";
const SNP_BYTES: usize = 11;

/// One position of the 1240K set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snp {
    pub chrom: u8,
    pub pos: u32,
    /// Allele counted by the genotypes (A=0 C=1 G=2 T=3, 255 other).
    pub a1: u8,
    pub a2: u8,
    pub rsid: u32,
}

/// One genotype record (a person, or one data type of a person).
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub idx: u32,
    pub genetic_id: String,
    pub individual_id: String,
    pub best: bool,
    pub group_id: String,
    pub locality: String,
    pub country: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub date_bp: Option<u32>,
    pub date_sd: Option<u32>,
    pub date_text: String,
    pub data_type: String,
    pub diploid: bool,
    pub snps: u32,
    pub sex: String,
    pub assessment: String,
    pub publication: String,
    pub doi: String,
    pub y_haplogroup: String,
    pub mt_haplogroup: String,
    pub family: String,
}

impl Sample {
    pub fn present_day(&self) -> bool {
        self.date_bp == Some(0)
    }
}

pub fn base_code(s: &str) -> u8 {
    match s {
        "A" => 0,
        "C" => 1,
        "G" => 2,
        "T" => 3,
        _ => 255,
    }
}

/// Allele-1 copies at position `j` of a genotype record (3 = no data).
#[inline]
pub fn genotype(record: &[u8], j: usize) -> u8 {
    (record[j >> 2] >> (6 - 2 * (j & 3))) & 3
}

/// The installed dataset.
pub struct Aadr {
    dir: PathBuf,
    pub samples: Vec<Sample>,
    pub snps: Vec<Snp>,
    /// Bytes of each genotype record.
    pub record_len: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum AadrError {
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("the AADR files are damaged: {0}")]
    Damaged(String),
}

impl Aadr {
    /// The dataset if it is installed with the current importer.
    pub fn open(store: &Store, id: &str) -> Result<Option<Aadr>, AadrError> {
        if !store.is_current(id) {
            return Ok(None);
        }
        Aadr::open_dir(&store.data_path(id)).map(Some)
    }

    pub fn open_dir(dir: &Path) -> Result<Aadr, AadrError> {
        let snps = read_snps(&dir.join(SNPS))?;
        let c = Connection::open_with_flags(dir.join(SAMPLES), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let samples = load_samples(&c)?;
        let record_len = snps.len().div_ceil(4);
        let len = std::fs::metadata(dir.join(GENOTYPES))?.len();
        if len != TGENO_HEADER + (record_len * samples.len()) as u64 {
            return Err(AadrError::Damaged(format!("genotype file of {len} bytes")));
        }
        Ok(Aadr { dir: dir.to_path_buf(), samples, snps, record_len })
    }

    /// The principal components and every record's place among them (read from disk on
    /// each call: about 100 MB).
    pub fn pca(&self) -> Result<(crate::aadr_pca::Pca, Vec<crate::aadr_pca::Coords>), AadrError> {
        let pca = crate::aadr_pca::Pca::read(&self.dir.join(crate::aadr_pca::PCA_FILE))?;
        let coords = crate::aadr_pca::read_coords(&self.dir.join(crate::aadr_pca::COORDS_FILE))?;
        if pca.mean.len() != self.snps.len() || coords.len() != self.samples.len() {
            return Err(AadrError::Damaged("principal components".into()));
        }
        Ok((pca, coords))
    }

    /// Index of a GRCh37 position in the genotype records.
    pub fn find(&self, chrom: u8, pos: u32) -> Option<usize> {
        self.snps.binary_search_by(|s| (s.chrom, s.pos).cmp(&(chrom, pos))).ok()
    }

    /// Read the records `idx` (any order; read in file order) on several threads and give
    /// each one to `f(idx, record)`. Each thread reads a contiguous run of the file.
    pub fn scan(&self, idx: &[u32], threads: usize, f: &(dyn Fn(u32, &[u8]) + Sync), cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), AadrError> {
        let mut idx = idx.to_vec();
        idx.sort_unstable();
        idx.dedup();
        if idx.is_empty() {
            return Ok(());
        }
        let threads = threads.clamp(1, idx.len());
        let chunk = idx.len().div_ceil(threads);
        let path = self.dir.join(GENOTYPES);
        let rl = self.record_len;
        std::thread::scope(|s| {
            let handles: Vec<_> = idx
                .chunks(chunk)
                .map(|part| {
                    let path = &path;
                    s.spawn(move || -> Result<(), AadrError> {
                        let mut file = File::open(path)?;
                        let mut buf = vec![0u8; rl];
                        let mut at = u64::MAX;
                        for (n, &i) in part.iter().enumerate() {
                            if n % 64 == 0 && cancelled() {
                                return Ok(());
                            }
                            let off = TGENO_HEADER + i as u64 * rl as u64;
                            if off != at {
                                file.seek(SeekFrom::Start(off))?;
                            }
                            file.read_exact(&mut buf)?;
                            at = off + rl as u64;
                            f(i, &buf);
                        }
                        Ok(())
                    })
                })
                .collect();
            handles.into_iter().try_for_each(|h| h.join().expect("AADR reader thread"))
        })
    }

    /// Allele-1 copies (3 = no data) of the records `idx` at a few positions `cols` (indices
    /// of `snps`), reading only the bytes that hold them: for sections that need a handful
    /// of positions, not whole records. Result: one row per record of `idx` (same order),
    /// one value per position of `cols` (same order).
    pub fn columns(&self, idx: &[u32], cols: &[usize], threads: usize) -> Result<Vec<Vec<u8>>, AadrError> {
        if idx.is_empty() || cols.is_empty() {
            return Ok(vec![Vec::new(); idx.len()]);
        }
        if let Some(&j) = cols.iter().find(|&&j| j >= self.snps.len()) {
            return Err(AadrError::Damaged(format!("position {j} out of range")));
        }
        // Runs of nearby bytes, each read at once.
        let mut bytes: Vec<usize> = cols.iter().map(|j| j >> 2).collect();
        bytes.sort_unstable();
        bytes.dedup();
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for b in bytes {
            match runs.last_mut() {
                Some((_, end)) if b < *end + 4096 => *end = b + 1,
                _ => runs.push((b, b + 1)),
            }
        }
        let path = self.dir.join(GENOTYPES);
        let rl = self.record_len as u64;
        let threads = threads.clamp(1, idx.len());
        let chunk = idx.len().div_ceil(threads);
        let runs = &runs;
        let path = &path;
        std::thread::scope(|s| {
            let handles: Vec<_> = idx
                .chunks(chunk)
                .map(|part| {
                    s.spawn(move || -> Result<Vec<Vec<u8>>, AadrError> {
                        let mut file = File::open(path)?;
                        let mut out = Vec::with_capacity(part.len());
                        let mut bufs: Vec<Vec<u8>> = runs.iter().map(|(a, b)| vec![0u8; b - a]).collect();
                        // Run of each position.
                        let run_of: Vec<usize> = cols.iter().map(|&j| runs.partition_point(|(a, _)| *a <= j >> 2) - 1).collect();
                        for &i in part {
                            for (&(a, _), buf) in runs.iter().zip(bufs.iter_mut()) {
                                file.seek(SeekFrom::Start(TGENO_HEADER + i as u64 * rl + a as u64))?;
                                file.read_exact(buf)?;
                            }
                            out.push(cols.iter().zip(&run_of).map(|(&j, &r)| (bufs[r][(j >> 2) - runs[r].0] >> (6 - 2 * (j & 3))) & 3).collect());
                        }
                        Ok(out)
                    })
                })
                .collect();
            let mut all = Vec::with_capacity(idx.len());
            for h in handles {
                all.extend(h.join().expect("AADR reader thread")?);
            }
            Ok(all)
        })
    }
}

fn read_snps(path: &Path) -> Result<Vec<Snp>, AadrError> {
    let bytes = std::fs::read(path)?;
    if bytes.len() < 12 || &bytes[..8] != SNP_MAGIC {
        return Err(AadrError::Damaged("position list".into()));
    }
    let n = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    if bytes.len() != 12 + n * SNP_BYTES {
        return Err(AadrError::Damaged("position list size".into()));
    }
    Ok(bytes[12..]
        .chunks_exact(SNP_BYTES)
        .map(|b| Snp {
            chrom: b[0],
            pos: u32::from_le_bytes(b[1..5].try_into().unwrap()),
            a1: b[5],
            a2: b[6],
            rsid: u32::from_le_bytes(b[7..11].try_into().unwrap()),
        })
        .collect())
}

fn load_samples(c: &Connection) -> Result<Vec<Sample>, AadrError> {
    let mut st = c.prepare(
        "SELECT idx, genetic_id, individual_id, best, group_id, locality, country, lat, lon, date_bp, date_sd, date_text,
                data_type, diploid, snps, sex, assessment, publication, doi, y_haplogroup, mt_haplogroup, family
         FROM sample ORDER BY idx",
    )?;
    let rows = st.query_map([], |r| {
        Ok(Sample {
            idx: r.get(0)?,
            genetic_id: r.get(1)?,
            individual_id: r.get(2)?,
            best: r.get::<_, i64>(3)? != 0,
            group_id: r.get(4)?,
            locality: r.get(5)?,
            country: r.get(6)?,
            lat: r.get(7)?,
            lon: r.get(8)?,
            date_bp: r.get(9)?,
            date_sd: r.get(10)?,
            date_text: r.get(11)?,
            data_type: r.get(12)?,
            diploid: r.get::<_, i64>(13)? != 0,
            snps: r.get(14)?,
            sex: r.get(15)?,
            assessment: r.get(16)?,
            publication: r.get(17)?,
            doi: r.get(18)?,
            y_haplogroup: r.get(19)?,
            mt_haplogroup: r.get(20)?,
            family: r.get(21)?,
        })
    })?;
    let v: Vec<Sample> = rows.collect::<Result<_, _>>()?;
    if v.iter().enumerate().any(|(i, s)| s.idx as usize != i) {
        return Err(AadrError::Damaged("sample order".into()));
    }
    Ok(v)
}

/// Columns of the `.anno` file, found by the start of their (long) header names, so a
/// release that adds or moves columns still imports.
struct Columns {
    genetic_id: usize,
    individual_id: Option<usize>,
    publication: Option<usize>,
    doi: Option<usize>,
    date_mean: usize,
    date_sd: Option<usize>,
    date_text: Option<usize>,
    group: usize,
    locality: Option<usize>,
    country: Option<usize>,
    lat: usize,
    lon: usize,
    data_type: Option<usize>,
    snps: Option<usize>,
    sex: Option<usize>,
    family: Option<usize>,
    y: Option<usize>,
    mt: Option<usize>,
    assessment: Option<usize>,
}

fn columns(header: &str) -> Result<Columns, ImportError> {
    let h: Vec<String> = header.split('\t').map(|x| x.trim().trim_matches('"').split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase()).collect();
    let find = |starts: &str| h.iter().position(|x| x.starts_with(starts));
    let all = |starts: &str| h.iter().enumerate().filter(|(_, x)| x.starts_with(starts)).map(|(i, _)| i).collect::<Vec<_>>();
    let need = |o: Option<usize>| o.ok_or(ImportError::Format("the AADR annotation file"));
    Ok(Columns {
        genetic_id: need(find("genetic id"))?,
        individual_id: find("individual id").or(find("master id")),
        publication: find("publication abbreviation").or(find("publication")),
        doi: find("doi"),
        date_mean: need(find("date mean in bp"))?,
        date_sd: find("date standard deviation"),
        date_text: find("full date"),
        group: need(find("group id"))?,
        locality: find("locality"),
        country: find("political entity"),
        lat: need(find("lat"))?,
        lon: need(find("long"))?,
        data_type: find("data type"),
        // "SNPs hit on autosomal targets (... on 1240k snpset)"; older releases have one column.
        snps: all("snps hit on autosomal targets").into_iter().find(|&i| h[i].contains("1240k")).or(find("snps hit on autosomal targets")),
        sex: find("molecular sex"),
        family: find("family relations"),
        y: find("y haplogroup in isogg").or(find("y haplogroup")),
        mt: find("mtdna haplogroup"),
        assessment: h.iter().position(|x| x == "assessment"),
    })
}

/// AADR writes `..` for an empty field, and quotes some texts.
fn field<'a>(f: &[&'a str], i: Option<usize>) -> &'a str {
    match i.and_then(|i| f.get(i)).map(|x| x.trim().trim_matches('"').trim()) {
        Some("..") | None => "",
        Some(x) => x,
    }
}

fn num<T: std::str::FromStr>(f: &[&str], i: Option<usize>) -> Option<T> {
    field(f, i).replace(',', "").parse().ok()
}

/// Import a downloaded release: parts in the catalog order (annotations, people, positions,
/// genotypes). The genotype file is moved, not copied.
pub fn import(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    if downloaded.len() != 4 {
        return Err(ImportError::Format("the AADR release (four files)"));
    }
    let final_dir = store.data_path(s.id);
    let tmp = final_dir.with_extension("dataset.tmp");
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;

    // Positions.
    let mut snps: Vec<Snp> = Vec::with_capacity(1_300_000);
    for line in BufReader::with_capacity(1 << 20, File::open(&downloaded[PART_SNP])?).lines() {
        let line = line?;
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        if f.len() < 6 {
            return Err(ImportError::Format("the AADR position list"));
        }
        let chrom: u8 = match f[1] {
            "X" => 23,
            "Y" => 24,
            "MT" => 90,
            "XY" => 91,
            c => c.parse().map_err(|_| ImportError::Format("the AADR position list"))?,
        };
        let pos: u32 = f[3].parse().map_err(|_| ImportError::Format("the AADR position list"))?;
        let rsid = f[0].strip_prefix("rs").and_then(|x| x.parse().ok()).unwrap_or(0);
        snps.push(Snp { chrom, pos, a1: base_code(f[4]), a2: base_code(f[5]), rsid });
    }
    if snps.windows(2).any(|w| (w[0].chrom, w[0].pos) > (w[1].chrom, w[1].pos)) {
        return Err(ImportError::Format("the AADR position list (not sorted)"));
    }
    {
        let mut w = BufWriter::new(File::create(tmp.join(SNPS))?);
        w.write_all(SNP_MAGIC)?;
        w.write_all(&(snps.len() as u32).to_le_bytes())?;
        for p in &snps {
            w.write_all(&[p.chrom])?;
            w.write_all(&p.pos.to_le_bytes())?;
            w.write_all(&[p.a1, p.a2])?;
            w.write_all(&p.rsid.to_le_bytes())?;
        }
        w.flush()?;
    }
    on_progress(1);
    if cancelled() {
        return Err(ImportError::Cancelled);
    }

    // People, in genotype order.
    let ind: Vec<String> = BufReader::new(File::open(&downloaded[PART_IND])?)
        .lines()
        .map(|l| l.map(|l| l.split_whitespace().next().unwrap_or("").to_string()))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect();
    let text = std::fs::read(&downloaded[PART_ANNO])?;
    let text = String::from_utf8_lossy(&text);
    let mut lines = text.lines();
    let cols = columns(lines.next().ok_or(ImportError::Format("the AADR annotation file"))?)?;
    let mut by_id: std::collections::HashMap<&str, Sample> = std::collections::HashMap::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let gid = field(&f, Some(cols.genetic_id));
        if gid.is_empty() {
            continue;
        }
        let data_type = field(&f, cols.data_type);
        let s = Sample {
            genetic_id: gid.to_string(),
            individual_id: Some(field(&f, cols.individual_id)).filter(|x| !x.is_empty()).unwrap_or(gid).to_string(),
            group_id: field(&f, Some(cols.group)).to_string(),
            locality: field(&f, cols.locality).to_string(),
            country: field(&f, cols.country).to_string(),
            lat: num(&f, Some(cols.lat)),
            lon: num(&f, Some(cols.lon)),
            date_bp: num::<f64>(&f, Some(cols.date_mean)).filter(|x| *x >= 0.0).map(|x| x.round() as u32),
            date_sd: num::<f64>(&f, cols.date_sd).filter(|x| *x >= 0.0).map(|x| x.round() as u32),
            date_text: field(&f, cols.date_text).to_string(),
            data_type: data_type.to_string(),
            diploid: gid.ends_with(".DG") || data_type.to_ascii_lowercase().contains("diploid"),
            snps: num(&f, cols.snps).unwrap_or(0),
            sex: field(&f, cols.sex).to_string(),
            assessment: field(&f, cols.assessment).to_string(),
            publication: field(&f, cols.publication).to_string(),
            doi: field(&f, cols.doi).to_string(),
            y_haplogroup: field(&f, cols.y).to_string(),
            mt_haplogroup: field(&f, cols.mt).to_string(),
            family: field(&f, cols.family).to_string(),
            ..Default::default()
        };
        by_id.insert(gid, s);
    }
    let mut samples: Vec<Sample> = Vec::with_capacity(ind.len());
    for (i, id) in ind.iter().enumerate() {
        // A person in the genotypes without annotation keeps only its name.
        let mut s = by_id.remove(id.as_str()).unwrap_or_else(|| Sample { genetic_id: id.clone(), individual_id: id.clone(), ..Default::default() });
        s.idx = i as u32;
        samples.push(s);
    }
    // The record of each person with most positions.
    let mut best: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (i, s) in samples.iter().enumerate() {
        let e = best.entry(s.individual_id.as_str()).or_insert(i);
        if samples[*e].snps < s.snps {
            *e = i;
        }
    }
    let best: std::collections::HashSet<usize> = best.into_values().collect();
    for (i, s) in samples.iter_mut().enumerate() {
        s.best = best.contains(&i);
    }

    // The genotype file must describe these people and positions.
    let geno = &downloaded[PART_GENO];
    let mut head = [0u8; TGENO_HEADER as usize];
    File::open(geno)?.read_exact(&mut head)?;
    let head_text = String::from_utf8_lossy(&head);
    let h: Vec<&str> = head_text.trim_end_matches('\0').split_whitespace().collect();
    if h.first() != Some(&"TGENO") || h.get(1).and_then(|x| x.parse::<usize>().ok()) != Some(samples.len()) || h.get(2).and_then(|x| x.parse::<usize>().ok()) != Some(snps.len()) {
        return Err(ImportError::Format("the AADR genotype file (TGENO)"));
    }
    let expected = TGENO_HEADER + (snps.len().div_ceil(4) * samples.len()) as u64;
    if std::fs::metadata(geno)?.len() != expected {
        return Err(ImportError::Format("the AADR genotype file (size)"));
    }
    on_progress(2);

    {
        let mut conn = Connection::open(tmp.join(SAMPLES))?;
        conn.execute_batch(
            "PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;
             CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
             CREATE TABLE sample(idx INTEGER PRIMARY KEY, genetic_id TEXT NOT NULL, individual_id TEXT NOT NULL, best INTEGER NOT NULL,
                group_id TEXT NOT NULL, locality TEXT NOT NULL, country TEXT NOT NULL, lat REAL, lon REAL, date_bp INTEGER, date_sd INTEGER,
                date_text TEXT NOT NULL, data_type TEXT NOT NULL, diploid INTEGER NOT NULL, snps INTEGER NOT NULL, sex TEXT NOT NULL,
                assessment TEXT NOT NULL, publication TEXT NOT NULL, doi TEXT NOT NULL, y_haplogroup TEXT NOT NULL,
                mt_haplogroup TEXT NOT NULL, family TEXT NOT NULL);",
        )?;
        let tx = conn.transaction()?;
        {
            let mut ins = tx.prepare("INSERT INTO sample VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22)")?;
            for s in &samples {
                ins.execute(params![
                    s.idx,
                    s.genetic_id,
                    s.individual_id,
                    s.best as i64,
                    s.group_id,
                    s.locality,
                    s.country,
                    s.lat,
                    s.lon,
                    s.date_bp,
                    s.date_sd,
                    s.date_text,
                    s.data_type,
                    s.diploid as i64,
                    s.snps,
                    s.sex,
                    s.assessment,
                    s.publication,
                    s.doi,
                    s.y_haplogroup,
                    s.mt_haplogroup,
                    s.family
                ])?;
            }
            tx.execute("INSERT INTO meta VALUES('source', ?1), ('version', ?2), ('positions', ?3)", params![s.id, version, snps.len() as i64])?;
        }
        tx.commit()?;
        conn.execute_batch("CREATE INDEX sample_group ON sample(group_id); CREATE INDEX sample_date ON sample(date_bp);")?;
    }
    if cancelled() {
        return Err(ImportError::Cancelled);
    }
    // Last, so a failure before leaves the download where it was.
    move_or_copy(geno, &tmp.join(GENOTYPES))?;
    on_progress(3);
    let refs = crate::aadr_pca::reference_people(&samples);
    if let Err(e) = crate::aadr_pca::build(&tmp, &tmp.join(GENOTYPES), &snps, samples.len(), &refs, on_progress, cancelled) {
        // The genotype file goes back to the download, so trying again does not download it.
        let _ = move_or_copy(&tmp.join(GENOTYPES), geno);
        return Err(if cancelled() { ImportError::Cancelled } else { ImportError::Io(e) });
    }
    if final_dir.exists() {
        std::fs::remove_dir_all(&final_dir)?;
    }
    std::fs::rename(&tmp, &final_dir)?;
    let disk: u64 = std::fs::read_dir(&final_dir)?.filter_map(|e| e.ok()?.metadata().ok()).map(|m| m.len()).sum();
    let info = Installed { version: version.to_string(), installed_at: today(), disk_bytes: disk, rows: samples.len() as u64, schema: s.importer.schema() };
    store.mark_installed(s.id, info.clone())?;
    for f in downloaded {
        let _ = std::fs::remove_file(f);
    }
    Ok(info)
}

fn move_or_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    std::fs::remove_file(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A release of three people and six positions, written in the AADR formats.
    fn write_release(dir: &Path) -> Vec<PathBuf> {
        let anno = "Genetic ID (suffices…)\tMaster ID\tIndividual ID\tSkeletal code\t\"Date mean in BP in years before 1950 CE [OxCal mu]\"\t\"Date standard deviation in BP\"\tFull Date One of two formats.\tGroup ID\tLocality\tPolitical Entity\tLatitude\tLongitude\tData type\tSNPs hit on autosomal targets (Computed using easystats on 1240k snpset)\tMolecular Sex\tASSESSMENT\tPublication abbreviation\n\
A1.AG\tA1\tA1\t..\t3500\t50\t1600-1500 calBCE\tSpain_BA\tLa Bastida\tSpain\t37.9\t-1.5\t1240k\t500000\tM\tPass\tOlaldeScience2019\n\
A1.SG\tA1\tA1\t..\t3500\t50\t1600-1500 calBCE\tSpain_BA\tLa Bastida\tSpain\t37.9\t-1.5\tShotgun\t600000\tM\tPass\tOlaldeScience2019\n\
B2.DG\tB2\tB2\t..\t0\t0\tpresent\tIBS\t..\tSpain\t40.4\t-3.7\tShotgun.diploid\t1100000\tF\tPass\t1KG\n";
        let ind = "A1.AG M Spain_BA\nA1.SG M Spain_BA\nB2.DG F IBS\n";
        let snp = "rs1 1 0.0 100 A G\nrs2 1 0.0 200 C T\nrs3 2 0.0 50 G A\nrs4 22 0.0 70 T C\nx5 23 0.0 10 A C\nrs6 24 0.0 20 G T\n";
        // Six positions -> 2 bytes per record. Values: copies of allele 1, 3 = missing.
        let rec = |v: [u8; 6]| -> [u8; 2] {
            let mut b = [0xFFu8; 2];
            for (j, x) in v.iter().enumerate() {
                b[j >> 2] &= !(3 << (6 - 2 * (j & 3)));
                b[j >> 2] |= x << (6 - 2 * (j & 3));
            }
            b
        };
        let mut geno = format!("TGENO {:7} {:7} 0 0", 3, 6).into_bytes();
        geno.resize(48, 0);
        geno.extend(rec([2, 0, 3, 2, 3, 3]));
        geno.extend(rec([2, 0, 0, 3, 3, 3]));
        geno.extend(rec([1, 2, 0, 1, 2, 3]));
        let paths: Vec<PathBuf> = ["anno", "ind", "snp", "geno"].iter().map(|n| dir.join(format!("r.{n}"))).collect();
        std::fs::write(&paths[0], anno).unwrap();
        std::fs::write(&paths[1], ind).unwrap();
        std::fs::write(&paths[2], snp).unwrap();
        std::fs::write(&paths[3], geno).unwrap();
        paths
    }

    #[test]
    fn imports_and_reads_a_release() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let parts = write_release(dir.path());
        let src = crate::catalog::source("aadr").unwrap();
        let info = crate::import::import(&store, src, &parts, "v66.p1", &mut |_| {}, &|| false).unwrap();
        assert_eq!(info.rows, 3);
        assert!(!parts[3].exists(), "the genotype file is moved");
        let a = Aadr::open(&store, "aadr").unwrap().unwrap();
        assert_eq!(a.snps.len(), 6);
        assert_eq!(a.find(1, 200), Some(1));
        assert_eq!(a.find(22, 70), Some(3));
        assert_eq!(a.snps[0], Snp { chrom: 1, pos: 100, a1: 0, a2: 2, rsid: 1 });
        assert_eq!(a.snps[4].chrom, 23);
        assert_eq!(a.samples[0].group_id, "Spain_BA");
        assert_eq!(a.samples[0].date_bp, Some(3500));
        assert!(!a.samples[0].best && a.samples[1].best, "the record with most positions");
        assert!(a.samples[2].diploid && a.samples[2].present_day());
        let seen = std::sync::Mutex::new(Vec::new());
        a.scan(&[2, 0], 2, &|i, r| seen.lock().unwrap().push((i, (0..6).map(|j| genotype(r, j)).collect::<Vec<_>>())), &|| false).unwrap();
        let mut seen = seen.into_inner().unwrap();
        seen.sort();
        assert_eq!(seen, vec![(0, vec![2, 0, 3, 2, 3, 3]), (2, vec![1, 2, 0, 1, 2, 3])]);
        // A few positions only, in any order.
        assert_eq!(a.columns(&[2, 0], &[4, 0, 3], 2).unwrap(), vec![vec![2, 1, 1], vec![3, 2, 2]]);
        assert!(a.columns(&[0], &[6], 1).is_err());
        // Removing it leaves nothing behind.
        store.remove("aadr").unwrap();
        assert!(!store.data_path("aadr").exists());
    }

    #[test]
    fn rejects_a_genotype_file_of_other_people() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let parts = write_release(dir.path());
        std::fs::write(&parts[1], "A1.AG M Spain_BA\nB2.DG F IBS\n").unwrap();
        let src = crate::catalog::source("aadr").unwrap();
        assert!(crate::import::import(&store, src, &parts, "v", &mut |_| {}, &|| false).is_err());
        assert!(parts[3].exists(), "the download stays");
    }
}
