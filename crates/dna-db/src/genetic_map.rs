//! Genetic map: how many centimorgans (cM) along each chromosome every position sits, so
//! the length of a stretch of DNA can be told in recombination units, not only in bases.
//! Source: the HapMap phase II map lifted to GRCh37 (one text file per chromosome inside
//! a `.tar.gz`). Points closer than 0.005 cM and 50 kb to the previous one are dropped:
//! the interpolation error stays far below what the analyses can see.

use crate::import::ImportError;
use flate2::read::GzDecoder;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// Sex-averaged length in cM of each chromosome (1-22, then X) in the HapMap II map, and
/// its length in bases on GRCh37. Used when the map is not installed: then every
/// chromosome is taken as evenly recombining, which is a rough approximation.
pub const CHROM_CM: [f64; 23] = [
    286.3, 268.8, 223.4, 214.7, 204.1, 192.0, 187.2, 168.0, 166.4, 181.1, 158.2, 174.7, 125.7, 120.2, 141.9, 134.0, 128.5,
    117.7, 107.7, 108.3, 62.8, 74.1, 180.8,
];
pub const CHROM_LEN_37: [u32; 24] = [
    249_250_621, 243_199_373, 198_022_430, 191_154_276, 180_915_260, 171_115_067, 159_138_663, 146_364_022, 141_213_431,
    135_534_747, 135_006_516, 133_851_895, 115_169_878, 107_349_540, 102_531_392, 90_354_753, 81_195_210, 78_077_248,
    59_128_983, 63_025_520, 48_129_895, 51_304_566, 155_270_560, 59_373_566,
];

/// Import the HapMap `.tar.gz` into the `map` table.
pub fn import(conn: &mut Connection, path: &Path) -> Result<u64, ImportError> {
    conn.execute_batch("CREATE TABLE map(chrom INTEGER NOT NULL, pos INTEGER NOT NULL, cm REAL NOT NULL);")?;
    let mut tar = BufReader::with_capacity(1 << 20, GzDecoder::new(File::open(path)?));
    let tx = conn.transaction()?;
    let mut n = 0u64;
    {
        let mut ins = tx.prepare("INSERT INTO map VALUES(?1, ?2, ?3)")?;
        let mut header = [0u8; 512];
        loop {
            if tar.read_exact(&mut header).is_err() || header.iter().all(|&b| b == 0) {
                break;
            }
            let name = String::from_utf8_lossy(&header[..100]).trim_end_matches('\0').to_string();
            let size_txt = String::from_utf8_lossy(&header[124..136]).trim_matches(|c: char| c == '\0' || c == ' ').to_string();
            let size = u64::from_str_radix(&size_txt, 8).map_err(|_| ImportError::Format("genetic map"))?;
            let mut body = vec![0u8; size as usize];
            tar.read_exact(&mut body)?;
            let pad = (512 - size % 512) % 512;
            std::io::copy(&mut (&mut tar).take(pad), &mut std::io::sink())?;
            // genetic_map_GRCh37_chr1.txt ... chrX.txt; the pseudo-autosomal pieces are left out.
            let Some(chr) = name.rsplit('/').next().and_then(|f| f.strip_prefix("genetic_map_GRCh37_chr")).and_then(|f| f.strip_suffix(".txt"))
            else {
                continue;
            };
            let Some(chrom) = dna_core::Chrom::parse(chr) else { continue };
            let text = String::from_utf8_lossy(&body);
            let mut last: Option<(u32, f64)> = None;
            let mut pending: Option<(u32, f64)> = None;
            for line in text.lines().skip(1) {
                let f: Vec<&str> = line.split_whitespace().collect();
                if f.len() < 4 {
                    continue;
                }
                let (Ok(pos), Ok(cm)) = (f[1].parse::<u32>(), f[3].parse::<f64>()) else { continue };
                let keep = match last {
                    None => true,
                    Some((lp, lc)) => cm - lc >= 0.005 || pos - lp.min(pos) >= 50_000,
                };
                if keep {
                    ins.execute(params![chrom.index(), pos, cm])?;
                    n += 1;
                    last = Some((pos, cm));
                    pending = None;
                } else {
                    pending = Some((pos, cm));
                }
            }
            // The end of the chromosome always stays.
            if let Some((pos, cm)) = pending {
                ins.execute(params![chrom.index(), pos, cm])?;
                n += 1;
            }
        }
    }
    tx.commit()?;
    if n == 0 {
        return Err(ImportError::Format("genetic map"));
    }
    conn.execute_batch("CREATE INDEX map_pos ON map(chrom, pos);")?;
    Ok(n)
}

/// Positions to centimorgans on GRCh37.
pub struct GeneticMap {
    by_chrom: HashMap<u8, Vec<(u32, f64)>>,
    /// True when built from the real map; false = even recombination per chromosome.
    pub real: bool,
}

impl GeneticMap {
    pub fn load(c: &Connection) -> rusqlite::Result<GeneticMap> {
        let mut by_chrom: HashMap<u8, Vec<(u32, f64)>> = HashMap::new();
        let mut st = c.prepare("SELECT chrom, pos, cm FROM map ORDER BY chrom, pos")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, u8>(0)?, r.get::<_, u32>(1)?, r.get::<_, f64>(2)?)))?;
        for row in rows {
            let (c, p, cm) = row?;
            by_chrom.entry(c).or_default().push((p, cm));
        }
        Ok(GeneticMap { by_chrom, real: true })
    }

    /// The installed map, or the even approximation when it is not there.
    pub fn from_store(store: &crate::Store) -> GeneticMap {
        store
            .open("genetic_map")
            .ok()
            .flatten()
            .and_then(|c| GeneticMap::load(&c).ok())
            .filter(|m| !m.by_chrom.is_empty())
            .unwrap_or_else(GeneticMap::approximate)
    }

    pub fn approximate() -> GeneticMap {
        let mut by_chrom = HashMap::new();
        for c in 1..=23u8 {
            let i = c as usize - 1;
            by_chrom.insert(c, vec![(0, 0.0), (CHROM_LEN_37[i], CHROM_CM[i])]);
        }
        GeneticMap { by_chrom, real: false }
    }

    /// Centimorgans from the start of the chromosome (linear between map points; flat
    /// before the first and after the last).
    pub fn cm(&self, chrom: u8, pos: u32) -> f64 {
        let Some(v) = self.by_chrom.get(&chrom) else { return pos as f64 / 1e6 };
        let i = v.partition_point(|(p, _)| *p <= pos);
        if i == 0 {
            return v[0].1;
        }
        if i == v.len() {
            return v[v.len() - 1].1;
        }
        let (p0, c0) = v[i - 1];
        let (p1, c1) = v[i];
        c0 + (c1 - c0) * (pos - p0) as f64 / (p1 - p0).max(1) as f64
    }

    /// Length of the chromosome in cM.
    pub fn chrom_cm(&self, chrom: u8) -> f64 {
        self.by_chrom.get(&chrom).and_then(|v| v.last()).map(|x| x.1).unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tar_entry(out: &mut Vec<u8>, name: &str, body: &[u8]) {
        let mut h = [0u8; 512];
        h[..name.len()].copy_from_slice(name.as_bytes());
        let size = format!("{:011o}\0", body.len());
        h[124..136].copy_from_slice(size.as_bytes());
        h[156] = b'0';
        out.extend_from_slice(&h);
        out.extend_from_slice(body);
        out.extend(std::iter::repeat_n(0u8, (512 - body.len() % 512) % 512));
    }

    #[test]
    fn imports_tar_and_interpolates() {
        let dir = tempfile::tempdir().unwrap();
        let mut tar = Vec::new();
        tar_entry(&mut tar, "README.txt", b"hello");
        tar_entry(
            &mut tar,
            "genetic_map_GRCh37_chr22.txt",
            b"Chromosome\tPosition(bp)\tRate(cM/Mb)\tMap(cM)\nchr22\t1000000\t1\t0\nchr22\t1000100\t1\t0.0001\nchr22\t2000000\t1\t1.0\nchr22\t3000000\t1\t3.0\n",
        );
        tar_entry(&mut tar, "genetic_map_GRCh37_chrX_par1.txt", b"x\nchrX\t1\t1\t1\n");
        tar.extend(std::iter::repeat_n(0u8, 1024));
        let p = dir.path().join("m.tar.gz");
        let mut e = flate2::write::GzEncoder::new(File::create(&p).unwrap(), flate2::Compression::fast());
        e.write_all(&tar).unwrap();
        e.finish().unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        // The point 100 bases after the first is dropped (too close).
        assert_eq!(import(&mut c, &p).unwrap(), 3);
        let m = GeneticMap::load(&c).unwrap();
        assert!((m.cm(22, 1_500_000) - 0.5).abs() < 1e-9);
        assert!((m.cm(22, 2_500_000) - 2.0).abs() < 1e-9);
        assert_eq!(m.cm(22, 10), 0.0);
        assert_eq!(m.cm(22, 9_000_000), 3.0);
        assert_eq!(m.chrom_cm(22), 3.0);
        let a = GeneticMap::approximate();
        assert!((a.cm(22, CHROM_LEN_37[21]) - CHROM_CM[21]).abs() < 1e-9);
    }
}
