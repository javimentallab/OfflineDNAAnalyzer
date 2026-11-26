//! Population references for the present-day ancestry section (HGDP, SGDP): how many copies
//! of each allele every population carries at each common single-base variant, on GRCh37.
//! Only counts per population are kept, not the people: that is all a mixture with fixed
//! frequencies and a comparison with each population need, and it is far smaller.
//!
//! Folder `<id>.panel` with `pops.json` (the populations: code, region, place, people) and
//! one file per chromosome `chr<N>.ar`: `ODNAAR1\0`, u32 populations, u32 sites, u32 sites
//! per block, u8 1 if the called copies are stored (some genotypes missing) else 0; then per
//! site pos u32, ref u8, alt u8; per block u64 offset and u32 length; then the blocks,
//! deflate-compressed: per site the alt copies of each population (u8) and, when stored, the
//! called copies of each population (u8; otherwise twice its people).
//!
//! Only sites with both alleles common (`MIN_MAF` over all the people) and not A/T or C/G
//! are kept: the strand of those could be misread on a chip.

use crate::import::ImportError;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"ODNAAR1\0";
pub const BLOCK: usize = 1024;
/// Both alleles at least this common among all the reference people.
pub const MIN_MAF: f64 = 0.05;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PopInfo {
    /// Name used by the source (e.g. `Basque`, `Mbuti`).
    pub code: String,
    /// Region of the source (e.g. `EUROPE`, `WestEurasia`).
    pub region: String,
    /// Average place of its people; unknown for some.
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    /// People used.
    pub samples: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RefMeta {
    pub pops: Vec<PopInfo>,
}

pub fn meta_path(dir: &Path) -> PathBuf {
    dir.join("pops.json")
}

pub fn chrom_path(dir: &Path, chrom: u8) -> PathBuf {
    dir.join(format!("chr{chrom}.ar"))
}

pub fn read_meta(dir: &Path) -> std::io::Result<RefMeta> {
    let b = std::fs::read(meta_path(dir))?;
    serde_json::from_slice(&b).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

pub fn write_meta(dir: &Path, m: &RefMeta) -> std::io::Result<()> {
    std::fs::write(meta_path(dir), serde_json::to_vec_pretty(m)?)
}

/// True for the pairs whose strand cannot be told apart (A/T, C/G); codes A=0 C=1 G=2 T=3.
pub fn ambiguous(r: u8, a: u8) -> bool {
    r + a == 3
}

/// Keeps the sites of one source chromosome by chromosome, in temporary files (positions
/// may come unsorted, e.g. after moving them to GRCh37), and writes the final files.
pub struct Collector {
    dir: PathBuf,
    n_pops: usize,
    with_called: bool,
    tmp: Vec<Option<BufWriter<File>>>,
    pub kept: u64,
}

impl Collector {
    pub fn new(dir: &Path, n_pops: usize, with_called: bool) -> std::io::Result<Collector> {
        std::fs::create_dir_all(dir)?;
        Ok(Collector { dir: dir.to_path_buf(), n_pops, with_called, tmp: (0..=22).map(|_| None).collect(), kept: 0 })
    }

    fn record_len(&self) -> usize {
        6 + self.n_pops * if self.with_called { 2 } else { 1 }
    }

    /// One site: alt copies (and called copies) per population. Returns false when it is
    /// not kept (rare, ambiguous strand, not an autosome).
    pub fn push(&mut self, chrom: u8, pos: u32, r: u8, a: u8, alt: &[u8], called: &[u8], total_alleles: u32) -> std::io::Result<bool> {
        if !(1..=22).contains(&chrom) || r > 3 || a > 3 || r == a || ambiguous(r, a) || total_alleles == 0 {
            return Ok(false);
        }
        let n_alt: u32 = alt.iter().map(|&x| x as u32).sum();
        let af = n_alt as f64 / total_alleles as f64;
        if !(MIN_MAF..=1.0 - MIN_MAF).contains(&af) {
            return Ok(false);
        }
        let slot = &mut self.tmp[chrom as usize];
        if slot.is_none() {
            *slot = Some(BufWriter::with_capacity(1 << 20, File::create(self.dir.join(format!("chr{chrom}.tmp")))?));
        }
        let w = slot.as_mut().unwrap();
        w.write_all(&pos.to_le_bytes())?;
        w.write_all(&[r, a])?;
        w.write_all(alt)?;
        if self.with_called {
            w.write_all(called)?;
        }
        self.kept += 1;
        Ok(true)
    }

    /// Sort each chromosome and write `chr<N>.ar`; a position seen twice is dropped.
    pub fn finish(mut self) -> Result<u64, ImportError> {
        let len = self.record_len();
        let mut total = 0u64;
        for chrom in 1..=22u8 {
            let Some(mut w) = self.tmp[chrom as usize].take() else { continue };
            w.flush()?;
            drop(w);
            let tmp = self.dir.join(format!("chr{chrom}.tmp"));
            let mut raw = Vec::new();
            File::open(&tmp)?.read_to_end(&mut raw)?;
            std::fs::remove_file(&tmp)?;
            let mut recs: Vec<&[u8]> = raw.chunks_exact(len).collect();
            let pos = |r: &[u8]| u32::from_le_bytes(r[0..4].try_into().unwrap());
            recs.sort_by_key(|r| pos(r));
            // Two variants at one position (or two positions moved onto one): neither is sure.
            let mut keep: Vec<&[u8]> = Vec::with_capacity(recs.len());
            let mut i = 0;
            while i < recs.len() {
                let mut j = i + 1;
                while j < recs.len() && pos(recs[j]) == pos(recs[i]) {
                    j += 1;
                }
                if j == i + 1 {
                    keep.push(recs[i]);
                }
                i = j;
            }
            total += keep.len() as u64;
            write_chrom(&chrom_path(&self.dir, chrom), self.n_pops, self.with_called, &keep)?;
        }
        Ok(total)
    }
}

fn write_chrom(path: &Path, n_pops: usize, with_called: bool, recs: &[&[u8]]) -> std::io::Result<()> {
    let tmp = path.with_extension("ar.tmp");
    let mut out = BufWriter::with_capacity(1 << 20, File::create(&tmp)?);
    out.write_all(MAGIC)?;
    out.write_all(&(n_pops as u32).to_le_bytes())?;
    out.write_all(&(recs.len() as u32).to_le_bytes())?;
    out.write_all(&(BLOCK as u32).to_le_bytes())?;
    out.write_all(&[with_called as u8])?;
    for r in recs {
        out.write_all(&r[0..6])?;
    }
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    for chunk in recs.chunks(BLOCK) {
        let mut e = DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        for r in chunk {
            e.write_all(&r[6..])?;
        }
        blocks.push(e.finish()?);
    }
    let mut off = 0u64;
    for b in &blocks {
        out.write_all(&off.to_le_bytes())?;
        out.write_all(&(b.len() as u32).to_le_bytes())?;
        off += b.len() as u64;
    }
    for b in &blocks {
        out.write_all(b)?;
    }
    out.flush()?;
    drop(out);
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    std::fs::rename(tmp, path)
}

#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub pos: u32,
    pub reference: u8,
    pub alt: u8,
}

/// One chromosome of a population reference.
pub struct Reader {
    pub n_pops: usize,
    pub sites: Vec<Site>,
    with_called: bool,
    index: Vec<(u64, u32)>,
    data_start: u64,
    file: File,
    cache: Option<(usize, Vec<u8>)>,
}

impl Reader {
    pub fn open(dir: &Path, chrom: u8) -> std::io::Result<Reader> {
        let mut f = BufReader::new(File::open(chrom_path(dir, chrom))?);
        let mut head = [0u8; 21];
        f.read_exact(&mut head)?;
        if &head[..8] != MAGIC {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not a population reference"));
        }
        let n_pops = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        let n_sites = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        let with_called = head[20] == 1;
        let mut buf = vec![0u8; n_sites * 6];
        f.read_exact(&mut buf)?;
        let sites = buf
            .as_chunks::<6>().0.iter()
            .map(|c| Site { pos: u32::from_le_bytes(c[0..4].try_into().unwrap()), reference: c[4], alt: c[5] })
            .collect();
        let n_blocks = n_sites.div_ceil(BLOCK);
        let mut ib = vec![0u8; n_blocks * 12];
        f.read_exact(&mut ib)?;
        let index = ib
            .as_chunks::<12>().0.iter()
            .map(|c| (u64::from_le_bytes(c[0..8].try_into().unwrap()), u32::from_le_bytes(c[8..12].try_into().unwrap())))
            .collect();
        let data_start = 21 + (n_sites * 6) as u64 + (n_blocks * 12) as u64;
        Ok(Reader { n_pops, sites, with_called, index, data_start, file: f.into_inner(), cache: None })
    }

    fn record_len(&self) -> usize {
        self.n_pops * if self.with_called { 2 } else { 1 }
    }

    /// Alt copies per population and, if stored, called copies per population.
    pub fn counts(&mut self, site: usize) -> std::io::Result<(&[u8], Option<&[u8]>)> {
        let b = site / BLOCK;
        if self.cache.as_ref().is_none_or(|(cb, _)| *cb != b) {
            let (off, len) = self.index[b];
            self.file.seek(SeekFrom::Start(self.data_start + off))?;
            let mut comp = vec![0u8; len as usize];
            self.file.read_exact(&mut comp)?;
            let mut out = Vec::with_capacity(BLOCK * self.record_len());
            DeflateDecoder::new(&comp[..]).read_to_end(&mut out)?;
            self.cache = Some((b, out));
        }
        let len = self.record_len();
        let n = self.n_pops;
        let i = (site % BLOCK) * len;
        let rec = &self.cache.as_ref().unwrap().1[i..i + len];
        Ok(if self.with_called { (&rec[..n], Some(&rec[n..])) } else { (rec, None) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = Collector::new(dir.path(), 2, true).unwrap();
        // Kept: common, A/G. Dropped: rare, A/T, chromosome X, duplicated position.
        assert!(c.push(1, 300, 0, 2, &[3, 1], &[4, 4], 8).unwrap());
        assert!(c.push(1, 100, 1, 3, &[1, 2], &[4, 3], 7).unwrap());
        assert!(!c.push(1, 200, 0, 2, &[0, 0], &[4, 4], 8).unwrap());
        assert!(!c.push(1, 250, 0, 3, &[2, 2], &[4, 4], 8).unwrap());
        assert!(!c.push(23, 250, 0, 2, &[2, 2], &[4, 4], 8).unwrap());
        assert!(c.push(2, 50, 0, 2, &[2, 2], &[4, 4], 8).unwrap());
        assert!(c.push(2, 50, 1, 3, &[2, 2], &[4, 4], 8).unwrap());
        assert_eq!(c.finish().unwrap(), 2);
        let mut r = Reader::open(dir.path(), 1).unwrap();
        assert_eq!(r.sites.iter().map(|s| s.pos).collect::<Vec<_>>(), vec![100, 300]);
        let (alt, called) = r.counts(0).unwrap();
        assert_eq!(alt, &[1, 2]);
        assert_eq!(called, Some(&[4u8, 3][..]));
        let (alt, _) = r.counts(1).unwrap();
        assert_eq!(alt, &[3, 1]);
        let r2 = Reader::open(dir.path(), 2).unwrap();
        assert!(r2.sites.is_empty());
    }
}
