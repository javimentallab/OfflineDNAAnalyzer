//! A small reader of Apache Parquet files, enough for the files GTEx publishes (written by
//! pyarrow): flat columns, required or optional, PLAIN or dictionary encoded, in data pages of
//! version 1 or 2, uncompressed, Snappy or gzip. Columns are read whole, one at a time. Not a
//! general reader: nested columns, other encodings and other codecs are refused with
//! `ImportError::Format`.

use crate::import::ImportError;

const BAD: ImportError = ImportError::Format("a Parquet file");

// ---------------------------------------------------------------------------------------
// Thrift compact protocol (the footer and the page headers).

#[derive(Debug, Clone)]
enum Tv {
    Bool(bool),
    Int(i64),
    Double,
    Bin(Vec<u8>),
    List(Vec<Tv>),
    Map,
    Struct(Vec<(i16, Tv)>),
}

impl Tv {
    fn field(&self, id: i16) -> Option<&Tv> {
        match self {
            Tv::Struct(f) => f.iter().find(|(i, _)| *i == id).map(|(_, v)| v),
            _ => None,
        }
    }
    fn int(&self, id: i16) -> Option<i64> {
        match self.field(id)? {
            Tv::Int(i) => Some(*i),
            _ => None,
        }
    }
    fn bool(&self, id: i16) -> Option<bool> {
        match self.field(id)? {
            Tv::Bool(b) => Some(*b),
            _ => None,
        }
    }
    fn str(&self, id: i16) -> Option<String> {
        match self.field(id)? {
            Tv::Bin(b) => Some(String::from_utf8_lossy(b).into_owned()),
            _ => None,
        }
    }
    fn list(&self, id: i16) -> &[Tv] {
        match self.field(id) {
            Some(Tv::List(v)) => v,
            _ => &[],
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, ImportError> {
        let x = *self.b.get(self.p).ok_or(BAD)?;
        self.p += 1;
        Ok(x)
    }
    fn varint(&mut self) -> Result<u64, ImportError> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let x = self.byte()?;
            v |= u64::from(x & 0x7f) << shift;
            if x & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(BAD)
    }
    fn zigzag(&mut self) -> Result<i64, ImportError> {
        let v = self.varint()?;
        Ok((v >> 1) as i64 ^ -((v & 1) as i64))
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], ImportError> {
        let end = self.p.checked_add(n).filter(|e| *e <= self.b.len()).ok_or(BAD)?;
        let s = &self.b[self.p..end];
        self.p = end;
        Ok(s)
    }

    fn value(&mut self, ty: u8, depth: u8) -> Result<Tv, ImportError> {
        if depth > 32 {
            return Err(BAD);
        }
        Ok(match ty {
            1 => Tv::Bool(true),
            2 => Tv::Bool(false),
            3 => Tv::Int(self.byte()? as i8 as i64),
            4..=6 => Tv::Int(self.zigzag()?),
            7 => {
                self.take(8)?;
                Tv::Double
            }
            8 => {
                let n = self.varint()? as usize;
                Tv::Bin(self.take(n)?.to_vec())
            }
            9 | 10 => {
                let h = self.byte()?;
                let n = if h >> 4 == 15 { self.varint()? as usize } else { (h >> 4) as usize };
                let et = h & 0x0f;
                let mut v = Vec::with_capacity(n.min(4096));
                for _ in 0..n {
                    // Booleans inside a list take one byte each.
                    v.push(if et == 1 || et == 2 { Tv::Bool(self.byte()? == 1) } else { self.value(et, depth + 1)? });
                }
                Tv::List(v)
            }
            11 => {
                let n = self.varint()? as usize;
                if n > 0 {
                    let kv = self.byte()?;
                    for _ in 0..n {
                        self.value(kv >> 4, depth + 1)?;
                        self.value(kv & 0x0f, depth + 1)?;
                    }
                }
                Tv::Map
            }
            12 => self.structure(depth + 1)?,
            _ => return Err(BAD),
        })
    }

    fn structure(&mut self, depth: u8) -> Result<Tv, ImportError> {
        let mut fields = Vec::new();
        let mut last: i16 = 0;
        loop {
            let h = self.byte()?;
            if h == 0 {
                return Ok(Tv::Struct(fields));
            }
            let delta = h >> 4;
            let id = if delta == 0 { self.zigzag()? as i16 } else { last + delta as i16 };
            last = id;
            let v = self.value(h & 0x0f, depth)?;
            fields.push((id, v));
        }
    }
}

// ---------------------------------------------------------------------------------------
// Snappy (raw format).

fn snappy(src: &[u8]) -> Result<Vec<u8>, ImportError> {
    let mut r = Reader { b: src, p: 0 };
    let len = r.varint()? as usize;
    let mut out: Vec<u8> = Vec::with_capacity(len);
    while r.p < src.len() {
        let tag = r.byte()?;
        match tag & 3 {
            0 => {
                let mut n = (tag >> 2) as usize;
                if n >= 60 {
                    let bytes = n - 59;
                    let b = r.take(bytes)?;
                    n = b.iter().rev().fold(0usize, |a, x| (a << 8) | *x as usize);
                }
                out.extend_from_slice(r.take(n + 1)?);
            }
            kind => {
                let (n, off) = match kind {
                    1 => (((tag >> 2) & 7) as usize + 4, (((tag >> 5) as usize) << 8) | r.byte()? as usize),
                    2 => {
                        let b = r.take(2)?;
                        ((tag >> 2) as usize + 1, u16::from_le_bytes([b[0], b[1]]) as usize)
                    }
                    _ => {
                        let b = r.take(4)?;
                        ((tag >> 2) as usize + 1, u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
                    }
                };
                if off == 0 || off > out.len() {
                    return Err(BAD);
                }
                let start = out.len() - off;
                // The copy may overlap what it writes.
                for i in 0..n {
                    let x = out[start + i];
                    out.push(x);
                }
            }
        }
    }
    if out.len() != len {
        return Err(BAD);
    }
    Ok(out)
}

fn decompress(codec: i64, src: &[u8], size: usize) -> Result<Vec<u8>, ImportError> {
    match codec {
        0 => Ok(src.to_vec()),
        1 => snappy(src),
        2 => {
            use std::io::Read;
            let mut out = Vec::with_capacity(size);
            flate2::read::MultiGzDecoder::new(src).read_to_end(&mut out)?;
            Ok(out)
        }
        _ => Err(ImportError::Format("a Parquet file with a known compression (Snappy or gzip)")),
    }
}

// ---------------------------------------------------------------------------------------
// RLE / bit-packed hybrid (definition levels and dictionary indices).

fn hybrid(b: &[u8], bit_width: u8, count: usize, out: &mut Vec<u32>) -> Result<(), ImportError> {
    if bit_width > 32 {
        return Err(BAD);
    }
    let mut r = Reader { b, p: 0 };
    let target = out.len() + count;
    let bytes = (bit_width as usize).div_ceil(8);
    while out.len() < target {
        let h = r.varint()?;
        if h & 1 == 1 {
            let groups = (h >> 1) as usize;
            let data = r.take(groups * bit_width as usize)?;
            let mask: u64 = if bit_width == 32 { u32::MAX as u64 } else { (1u64 << bit_width) - 1 };
            for i in 0..groups * 8 {
                if out.len() == target {
                    break;
                }
                let bit = i * bit_width as usize;
                let mut v: u64 = 0;
                for k in 0..((bit % 8 + bit_width as usize).div_ceil(8)) {
                    v |= u64::from(*data.get(bit / 8 + k).unwrap_or(&0)) << (8 * k);
                }
                out.push(((v >> (bit % 8)) & mask) as u32);
            }
        } else {
            let n = (h >> 1) as usize;
            let vb = r.take(bytes)?;
            let v = vb.iter().rev().fold(0u32, |a, x| (a << 8) | *x as u32);
            for _ in 0..n.min(target - out.len()) {
                out.push(v);
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Columns.

/// A column read whole: one entry per row (`None` = null).
#[derive(Debug, Clone)]
pub enum Column {
    /// Text values: the distinct strings and, for each row, which one.
    Text { values: Vec<String>, rows: Vec<Option<u32>> },
    Number(Vec<Option<f64>>),
}

impl Column {
    pub fn text(&self, row: usize) -> Option<&str> {
        match self {
            Column::Text { values, rows } => rows.get(row).copied().flatten().and_then(|i| values.get(i as usize)).map(String::as_str),
            Column::Number(_) => None,
        }
    }
    pub fn number(&self, row: usize) -> Option<f64> {
        match self {
            Column::Number(v) => v.get(row).copied().flatten(),
            Column::Text { .. } => None,
        }
    }
}

/// A Parquet file held in memory.
pub struct File<'a> {
    data: &'a [u8],
    meta: Tv,
    /// Name, physical type and whether it can be null, of each leaf column.
    columns: Vec<(String, i64, bool)>,
    pub rows: u64,
}

impl<'a> File<'a> {
    pub fn open(data: &'a [u8]) -> Result<File<'a>, ImportError> {
        if data.len() < 12 || &data[..4] != b"PAR1" || &data[data.len() - 4..] != b"PAR1" {
            return Err(BAD);
        }
        let n = u32::from_le_bytes(data[data.len() - 8..data.len() - 4].try_into().map_err(|_| BAD)?) as usize;
        let start = data.len().checked_sub(8 + n).ok_or(BAD)?;
        let meta = Reader { b: &data[start..data.len() - 8], p: 0 }.structure(0)?;
        let schema = meta.list(2);
        // The first element is the root; flat files only (no element with children below it).
        if schema.iter().skip(1).any(|e| e.int(5).unwrap_or(0) > 0) {
            return Err(ImportError::Format("a flat Parquet file"));
        }
        let columns = schema
            .iter()
            .skip(1)
            .map(|e| (e.str(4).unwrap_or_default(), e.int(1).unwrap_or(-1), e.int(3).unwrap_or(0) == 1))
            .collect();
        let rows = meta.int(3).unwrap_or(0) as u64;
        Ok(File { data, meta, columns, rows })
    }

    /// Every value of the column `name`, over all row groups.
    pub fn column(&self, name: &str) -> Result<Column, ImportError> {
        let idx = self.columns.iter().position(|c| c.0 == name).ok_or(ImportError::Format("a Parquet file with the expected columns"))?;
        let (_, ty, optional) = self.columns[idx].clone();
        let mut col = match ty {
            6 => Column::Text { values: Vec::new(), rows: Vec::new() },
            1 | 2 | 4 | 5 => Column::Number(Vec::new()),
            _ => return Err(ImportError::Format("a Parquet file with text and number columns")),
        };
        for rg in self.meta.list(4) {
            let chunk = rg.list(1).get(idx).ok_or(BAD)?;
            let md = chunk.field(3).ok_or(BAD)?;
            let codec = md.int(4).unwrap_or(0);
            let num_values = md.int(5).unwrap_or(0) as usize;
            let first = md.int(11).filter(|x| *x > 0).unwrap_or(md.int(9).ok_or(BAD)?) as usize;
            self.read_chunk(first, num_values, codec, ty, optional, &mut col)?;
        }
        Ok(col)
    }

    fn read_chunk(&self, mut p: usize, num_values: usize, codec: i64, ty: i64, optional: bool, col: &mut Column) -> Result<(), ImportError> {
        // Dictionary of this chunk: texts are kept as indices into `values` (`dict_base`
        // is where this chunk's dictionary starts), numbers as values.
        let mut dict_base: u32 = 0;
        let mut num_dict: Vec<f64> = Vec::new();
        let mut done = 0usize;
        while done < num_values {
            let mut r = Reader { b: self.data, p };
            let header = r.structure(0)?;
            let compressed = header.int(3).ok_or(BAD)? as usize;
            let uncompressed = header.int(2).ok_or(BAD)? as usize;
            let body = r.take(compressed)?;
            p = r.p;
            match header.int(1) {
                Some(2) => {
                    let dh = header.field(7).ok_or(BAD)?;
                    let n = dh.int(1).unwrap_or(0) as usize;
                    let raw = decompress(codec, body, uncompressed)?;
                    match col {
                        Column::Text { values, .. } => {
                            dict_base = values.len() as u32;
                            plain_texts(&raw, n, values)?;
                        }
                        Column::Number(_) => {
                            num_dict.clear();
                            plain_numbers(&raw, ty, n, &mut num_dict)?;
                        }
                    }
                }
                Some(0) => {
                    let dh = header.field(5).ok_or(BAD)?;
                    let n = dh.int(1).ok_or(BAD)? as usize;
                    let encoding = dh.int(2).unwrap_or(0);
                    let raw = decompress(codec, body, uncompressed)?;
                    let (defs, rest) = if optional {
                        let len = u32::from_le_bytes(raw.get(..4).ok_or(BAD)?.try_into().map_err(|_| BAD)?) as usize;
                        let mut d = Vec::with_capacity(n);
                        hybrid(raw.get(4..4 + len).ok_or(BAD)?, 1, n, &mut d)?;
                        (Some(d), &raw[4 + len..])
                    } else {
                        (None, &raw[..])
                    };
                    self.values(col, ty, encoding, n, defs, rest, dict_base, &num_dict)?;
                    done += n;
                }
                Some(3) => {
                    let dh = header.field(8).ok_or(BAD)?;
                    let n = dh.int(1).ok_or(BAD)? as usize;
                    let encoding = dh.int(4).unwrap_or(0);
                    let dl = dh.int(5).unwrap_or(0) as usize;
                    let rl = dh.int(6).unwrap_or(0) as usize;
                    let levels = body.get(..dl + rl).ok_or(BAD)?;
                    let defs = if optional {
                        let mut d = Vec::with_capacity(n);
                        hybrid(&levels[rl..], 1, n, &mut d)?;
                        Some(d)
                    } else {
                        None
                    };
                    let rest = &body[dl + rl..];
                    let raw = if dh.bool(7).unwrap_or(true) { decompress(codec, rest, uncompressed - dl - rl)? } else { rest.to_vec() };
                    self.values(col, ty, encoding, n, defs, &raw, dict_base, &num_dict)?;
                    done += n;
                }
                // Index pages and others: skipped.
                _ => {}
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn values(&self, col: &mut Column, ty: i64, encoding: i64, n: usize, defs: Option<Vec<u32>>, raw: &[u8], dict_base: u32, num_dict: &[f64]) -> Result<(), ImportError> {
        let present = defs.as_ref().map_or(n, |d| d.iter().filter(|x| **x == 1).count());
        let mut pos = defs.map(|d| d.into_iter().map(|x| x == 1).collect::<Vec<bool>>());
        let mut put = |vals: &mut dyn Iterator<Item = Option<f64>>, texts: &mut dyn Iterator<Item = u32>, col: &mut Column| {
            for i in 0..n {
                let has = pos.as_mut().is_none_or(|p| p[i]);
                match col {
                    Column::Text { rows, .. } => rows.push(if has { texts.next() } else { None }),
                    Column::Number(v) => v.push(if has { vals.next().flatten() } else { None }),
                }
            }
        };
        match encoding {
            0 => match col {
                Column::Text { values, .. } => {
                    let base = values.len() as u32;
                    plain_texts(raw, present, values)?;
                    put(&mut std::iter::empty(), &mut (base..base + present as u32), col);
                }
                Column::Number(_) => {
                    let mut v = Vec::with_capacity(present);
                    plain_numbers(raw, ty, present, &mut v)?;
                    put(&mut v.into_iter().map(Some), &mut std::iter::empty(), col);
                }
            },
            2 | 8 => {
                let width = *raw.first().ok_or(BAD)?;
                let mut idx = Vec::with_capacity(present);
                if present > 0 {
                    hybrid(&raw[1..], width, present, &mut idx)?;
                }
                match col {
                    Column::Text { .. } => put(&mut std::iter::empty(), &mut idx.into_iter().map(|i| dict_base + i), col),
                    Column::Number(_) => put(&mut idx.into_iter().map(|i| num_dict.get(i as usize).copied()), &mut std::iter::empty(), col),
                }
            }
            _ => return Err(ImportError::Format("a Parquet file with PLAIN or dictionary encoding")),
        }
        Ok(())
    }
}

fn plain_texts(raw: &[u8], n: usize, out: &mut Vec<String>) -> Result<(), ImportError> {
    let mut r = Reader { b: raw, p: 0 };
    for _ in 0..n {
        let len = u32::from_le_bytes(r.take(4)?.try_into().map_err(|_| BAD)?) as usize;
        out.push(String::from_utf8_lossy(r.take(len)?).into_owned());
    }
    Ok(())
}

fn plain_numbers(raw: &[u8], ty: i64, n: usize, out: &mut Vec<f64>) -> Result<(), ImportError> {
    let mut r = Reader { b: raw, p: 0 };
    for _ in 0..n {
        out.push(match ty {
            1 => i32::from_le_bytes(r.take(4)?.try_into().map_err(|_| BAD)?) as f64,
            2 => i64::from_le_bytes(r.take(8)?.try_into().map_err(|_| BAD)?) as f64,
            4 => f32::from_le_bytes(r.take(4)?.try_into().map_err(|_| BAD)?) as f64,
            5 => f64::from_le_bytes(r.take(8)?.try_into().map_err(|_| BAD)?),
            _ => return Err(BAD),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snappy_literals_and_overlapping_copies() {
        // "abcabcabcabc": literal "abc" (tag 2<<2), then a copy of 9 bytes at offset 3
        // (1-byte-offset copy: length 4..11 in bits 2-4, offset in bits 5-7 and one byte).
        let src = [12u8, 0b0000_1000, b'a', b'b', b'c', (0b101 << 2) | 1, 3];
        assert_eq!(snappy(&src).unwrap(), b"abcabcabcabc");
    }

    #[test]
    fn hybrid_runs_and_packed_groups() {
        // RLE run of 3 values 5 (width 3), then one bit-packed group of 8 values 0..7.
        let mut b = vec![3 << 1, 5];
        b.push(1 << 1 | 1);
        // 0..7 packed in 3 bits each, LSB first: 24 bits.
        let mut bits: u32 = 0;
        for i in 0..8u32 {
            bits |= i << (3 * i);
        }
        b.extend_from_slice(&bits.to_le_bytes()[..3]);
        let mut out = Vec::new();
        hybrid(&b, 3, 11, &mut out).unwrap();
        assert_eq!(out, vec![5, 5, 5, 0, 1, 2, 3, 4, 5, 6, 7]);
    }
}
