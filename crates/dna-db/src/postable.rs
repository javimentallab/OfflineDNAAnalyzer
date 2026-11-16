//! Compact positional tables for the very large sources (CADD, gnomAD, AlphaMissense,
//! 1000 Genomes): fixed-size records sorted by chromosome, position and alleles.
//! Only single-base changes are stored. Analyses read them once from start to end,
//! alongside the sorted DNA file, so nothing big is kept in memory.
//!
//! Layout: `ODNAPT1\0`, then u32 value count, u32 text bytes, u64 record count, then the
//! records: chrom u8 (1-22, 23 X, 24 Y, 25 MT), pos u32, ref u8, alt u8, values f32 each,
//! text bytes (UTF-8, padded with zeros). All little-endian.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"ODNAPT1\0";

pub fn base_code(b: &str) -> Option<u8> {
    match b {
        "A" | "a" => Some(0),
        "C" | "c" => Some(1),
        "G" | "g" => Some(2),
        "T" | "t" => Some(3),
        _ => None,
    }
}

pub fn code_base(c: u8) -> &'static str {
    ["A", "C", "G", "T"].get(c as usize).copied().unwrap_or("N")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub chrom: u8,
    pub pos: u32,
    pub reference: u8,
    pub alt: u8,
    pub values: Vec<f32>,
    pub text: String,
}

/// Writes a table from records in any order: one temporary file per chromosome, each
/// sorted in memory at the end.
pub struct Writer {
    dest: PathBuf,
    values: usize,
    text: usize,
    parts: HashMap<u8, BufWriter<File>>,
    tmp: PathBuf,
}

impl Writer {
    pub fn new(dest: &Path, values: usize, text: usize) -> std::io::Result<Writer> {
        let tmp = dest.with_extension("parts");
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp)?;
        }
        std::fs::create_dir_all(&tmp)?;
        Ok(Writer { dest: dest.to_path_buf(), values, text, parts: HashMap::new(), tmp })
    }

    fn record_len(&self) -> usize {
        7 + 4 * self.values + self.text
    }

    fn encode(&self, chrom: u8, pos: u32, reference: u8, alt: u8, values: &[f32], text: &str, out: &mut Vec<u8>) {
        out.push(chrom);
        out.extend_from_slice(&pos.to_le_bytes());
        out.push(reference);
        out.push(alt);
        for i in 0..self.values {
            out.extend_from_slice(&values.get(i).copied().unwrap_or(f32::NAN).to_le_bytes());
        }
        let t = text.as_bytes();
        let n = t.len().min(self.text);
        // Never cut a UTF-8 character in half.
        let n = (0..=n).rev().find(|&k| text.is_char_boundary(k)).unwrap_or(0);
        out.extend_from_slice(&t[..n]);
        out.extend(std::iter::repeat_n(0u8, self.text - n));
    }

    pub fn push(&mut self, chrom: u8, pos: u32, reference: u8, alt: u8, values: &[f32], text: &str) -> std::io::Result<()> {
        let mut buf = Vec::with_capacity(self.record_len());
        self.encode(chrom, pos, reference, alt, values, text, &mut buf);
        if !self.parts.contains_key(&chrom) {
            let f = File::create(self.tmp.join(format!("{chrom}.part")))?;
            self.parts.insert(chrom, BufWriter::with_capacity(1 << 20, f));
        }
        self.parts.get_mut(&chrom).unwrap().write_all(&buf)
    }

    /// Sort each chromosome and write the final file. Returns the record count.
    pub fn finish(mut self) -> std::io::Result<u64> {
        let len = self.record_len();
        for (_, mut w) in self.parts.drain() {
            w.flush()?;
        }
        let out_tmp = self.dest.with_extension("pt.tmp");
        let mut out = BufWriter::with_capacity(1 << 20, File::create(&out_tmp)?);
        out.write_all(MAGIC)?;
        out.write_all(&(self.values as u32).to_le_bytes())?;
        out.write_all(&(self.text as u32).to_le_bytes())?;
        out.write_all(&0u64.to_le_bytes())?;
        let mut total = 0u64;
        for chrom in 1u8..=25 {
            let p = self.tmp.join(format!("{chrom}.part"));
            if !p.exists() {
                continue;
            }
            let data = std::fs::read(&p)?;
            let mut recs: Vec<&[u8]> = data.chunks_exact(len).collect();
            recs.sort_by_key(|r| (u32::from_le_bytes([r[1], r[2], r[3], r[4]]), r[5], r[6]));
            recs.dedup_by(|a, b| a[..7] == b[..7]);
            for r in &recs {
                out.write_all(r)?;
            }
            total += recs.len() as u64;
            drop(recs);
            std::fs::remove_file(&p)?;
        }
        out.flush()?;
        let mut f = out.into_inner().map_err(|e| e.into_error())?;
        f.seek(SeekFrom::Start(16))?;
        f.write_all(&total.to_le_bytes())?;
        drop(f);
        std::fs::remove_dir_all(&self.tmp)?;
        if self.dest.exists() {
            std::fs::remove_file(&self.dest)?;
        }
        std::fs::rename(out_tmp, &self.dest)?;
        Ok(total)
    }
}

pub struct Reader {
    r: BufReader<File>,
    pub values: usize,
    pub text: usize,
    pub count: u64,
    buf: Vec<u8>,
}

impl Reader {
    pub fn open(p: &Path) -> std::io::Result<Reader> {
        let mut r = BufReader::with_capacity(1 << 20, File::open(p)?);
        let mut head = [0u8; 24];
        r.read_exact(&mut head)?;
        if &head[..8] != MAGIC {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not a positional table"));
        }
        let values = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        let text = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        let count = u64::from_le_bytes(head[16..24].try_into().unwrap());
        Ok(Reader { r, values, text, count, buf: vec![0; 7 + 4 * values + text] })
    }

    /// Next record's key only (chrom, pos, ref, alt); call `values`/`text` for the rest.
    pub fn next_key(&mut self) -> std::io::Result<Option<(u8, u32, u8, u8)>> {
        match self.r.read_exact(&mut self.buf) {
            Ok(()) => Ok(Some((self.buf[0], u32::from_le_bytes(self.buf[1..5].try_into().unwrap()), self.buf[5], self.buf[6]))),
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn values(&self) -> Vec<f32> {
        (0..self.values)
            .map(|i| f32::from_le_bytes(self.buf[7 + 4 * i..11 + 4 * i].try_into().unwrap()))
            .collect()
    }

    pub fn text(&self) -> String {
        let t = &self.buf[7 + 4 * self.values..];
        let end = t.iter().position(|&b| b == 0).unwrap_or(t.len());
        String::from_utf8_lossy(&t[..end]).into_owned()
    }

    /// The text field read as a decimal number (rsids), without allocating.
    pub fn text_number(&self) -> Option<u32> {
        let t = &self.buf[7 + 4 * self.values..];
        let mut n: u32 = 0;
        let mut any = false;
        for &b in t {
            if b == 0 {
                break;
            }
            if !b.is_ascii_digit() {
                return None;
            }
            n = n.checked_mul(10)?.checked_add((b - b'0') as u32)?;
            any = true;
        }
        any.then_some(n)
    }

    /// Every record at the given positions, which must be sorted by (chrom, pos).
    /// One sequential pass over the file.
    pub fn lookup(mut self, wanted: &[(u8, u32)]) -> std::io::Result<Vec<Record>> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < wanted.len() {
            let Some((c, p, r, a)) = self.next_key()? else { break };
            while i < wanted.len() && wanted[i] < (c, p) {
                i += 1;
            }
            if i < wanted.len() && wanted[i] == (c, p) {
                out.push(Record { chrom: c, pos: p, reference: r, alt: a, values: self.values(), text: self.text() });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_sort_and_lookup() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.pt");
        let mut w = Writer::new(&p, 2, 6).unwrap();
        w.push(2, 500, 0, 2, &[0.5, 1.0], "B").unwrap();
        w.push(1, 300, 1, 3, &[0.25, 2.0], "ññññ").unwrap();
        w.push(1, 100, 0, 1, &[0.1, 3.0], "first").unwrap();
        w.push(1, 100, 0, 2, &[0.2, 4.0], "").unwrap();
        w.push(23, 10, 3, 0, &[0.9], "X").unwrap();
        assert_eq!(w.finish().unwrap(), 5);
        let r = Reader::open(&p).unwrap();
        assert_eq!(r.count, 5);
        let got = r.lookup(&[(1, 100), (1, 200), (1, 300), (23, 10)]).unwrap();
        assert_eq!(got.len(), 4);
        assert_eq!(got[0].text, "first");
        assert_eq!(got[1].values, vec![0.2, 4.0]);
        assert_eq!(got[2].text, "ñññ", "cut at a character boundary");
        assert!(got[3].values[1].is_nan());
    }
}
