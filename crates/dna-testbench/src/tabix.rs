//! Lo justo de tabix para bajar por rangos HTTP solo unos tramos de un VCF comprimido con
//! BGZF (el cromosoma X de 1000 Genomes pesa 1,9 GB; aquí se bajan unas decenas de MB).

use flate2::read::{DeflateDecoder, MultiGzDecoder};
use std::io::Read;
use std::path::Path;
use std::process::Command;

/// El índice lineal de un `.tbi`: por cada secuencia, el desplazamiento virtual del primer
/// registro de cada ventana de 16 kb.
pub struct Tbi {
    pub names: Vec<String>,
    pub ioff: Vec<Vec<u64>>,
}

fn i32_at(b: &[u8], p: &mut usize) -> std::io::Result<i32> {
    let s = b.get(*p..*p + 4).ok_or_else(|| std::io::Error::other("índice tabix cortado"))?;
    *p += 4;
    Ok(i32::from_le_bytes(s.try_into().unwrap()))
}

fn u64_at(b: &[u8], p: &mut usize) -> std::io::Result<u64> {
    let s = b.get(*p..*p + 8).ok_or_else(|| std::io::Error::other("índice tabix cortado"))?;
    *p += 8;
    Ok(u64::from_le_bytes(s.try_into().unwrap()))
}

pub fn read_tbi(path: &Path) -> std::io::Result<Tbi> {
    let mut b = Vec::new();
    MultiGzDecoder::new(std::fs::File::open(path)?).read_to_end(&mut b)?;
    if b.get(..4) != Some(b"TBI\x01") {
        return Err(std::io::Error::other("no es un índice tabix"));
    }
    let mut p = 4;
    let n_ref = i32_at(&b, &mut p)? as usize;
    p += 4 * 6; // format, col_seq, col_beg, col_end, meta, skip
    let l_nm = i32_at(&b, &mut p)? as usize;
    let names = b
        .get(p..p + l_nm)
        .ok_or_else(|| std::io::Error::other("índice tabix cortado"))?
        .split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect();
    p += l_nm;
    let mut ioff = Vec::with_capacity(n_ref);
    for _ in 0..n_ref {
        let n_bin = i32_at(&b, &mut p)?;
        for _ in 0..n_bin {
            p += 4; // bin
            let n_chunk = i32_at(&b, &mut p)? as usize;
            p += 16 * n_chunk;
        }
        let n_intv = i32_at(&b, &mut p)? as usize;
        let mut v = Vec::with_capacity(n_intv);
        for _ in 0..n_intv {
            v.push(u64_at(&b, &mut p)?);
        }
        ioff.push(v);
    }
    Ok(Tbi { names, ioff })
}

impl Tbi {
    /// Bytes comprimidos `[desde, hasta)` que contienen los registros que empiezan en
    /// `[beg, end]` (posiciones de 1 en adelante), y el desplazamiento dentro del primer bloque.
    pub fn byte_range(&self, seq: &str, beg: u32, end: u32) -> Option<(u64, u16, u64)> {
        let r = self.names.iter().position(|n| n == seq)?;
        let v = &self.ioff[r];
        let w0 = ((beg.saturating_sub(1)) >> 14) as usize;
        let start = (0..=w0.min(v.len().checked_sub(1)?)).rev().map(|w| v[w]).find(|&o| o != 0)?;
        let w1 = ((end.saturating_sub(1)) >> 14) as usize + 1;
        let stop = v.iter().skip(w1).copied().find(|&o| o > start).map(|o| (o >> 16) + 0x1_0000)?;
        Some((start >> 16, (start & 0xffff) as u16, stop))
    }
}

/// Descomprime los bloques BGZF enteros que haya en `bytes` (el último puede quedar cortado
/// por el rango pedido: se deja).
pub fn inflate_blocks(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len() * 6);
    let mut p = 0usize;
    while p + 18 <= bytes.len() {
        if bytes[p] != 0x1f || bytes[p + 1] != 0x8b {
            return Err(std::io::Error::other("bloque BGZF mal formado"));
        }
        let xlen = u16::from_le_bytes([bytes[p + 10], bytes[p + 11]]) as usize;
        let mut q = p + 12;
        let mut bsize = None;
        while q + 4 <= p + 12 + xlen {
            let (si1, si2) = (bytes[q], bytes[q + 1]);
            let slen = u16::from_le_bytes([bytes[q + 2], bytes[q + 3]]) as usize;
            if si1 == b'B' && si2 == b'C' && slen == 2 {
                bsize = Some(u16::from_le_bytes([bytes[q + 4], bytes[q + 5]]) as usize + 1);
            }
            q += 4 + slen;
        }
        let bsize = bsize.ok_or_else(|| std::io::Error::other("bloque sin BSIZE"))?;
        if p + bsize > bytes.len() {
            break;
        }
        let data = &bytes[p + 12 + xlen..p + bsize - 8];
        DeflateDecoder::new(data).read_to_end(&mut out)?;
        p += bsize;
    }
    Ok(out)
}

/// Baja `[from, to)` de `url` con curl (incluido en Windows 10 y posteriores, y en Linux/macOS).
pub fn fetch_range(url: &str, from: u64, to: u64) -> std::io::Result<Vec<u8>> {
    let out = Command::new("curl")
        .args(["-s", "-f", "--retry", "3", "-m", "600", "-r", &format!("{from}-{}", to.saturating_sub(1)), url])
        .output()?;
    if !out.status.success() {
        return Err(std::io::Error::other(format!("curl falló ({}) con {url}", out.status)));
    }
    Ok(out.stdout)
}

/// Baja un fichero entero con curl.
pub fn fetch_file(url: &str, dest: &Path) -> std::io::Result<()> {
    if dest.exists() {
        return Ok(());
    }
    let tmp = dest.with_extension("part");
    let st = Command::new("curl").args(["-s", "-f", "--retry", "3", "-m", "1800", "-o"]).arg(&tmp).arg(url).status()?;
    if !st.success() {
        return Err(std::io::Error::other(format!("curl falló ({st}) con {url}")));
    }
    std::fs::rename(tmp, dest)
}

/// Las líneas de los registros de `seq:beg-end` de un VCF remoto con su índice local.
pub fn fetch_region(url: &str, tbi: &Tbi, seq: &str, beg: u32, end: u32) -> std::io::Result<Vec<String>> {
    let (from, skip, mut to) = tbi.byte_range(seq, beg, end).ok_or_else(|| std::io::Error::other(format!("{seq}:{beg}-{end} fuera del índice")))?;
    // El índice lineal solo da un tope aproximado: en los VCF con variantes estructurales largas
    // (1000 Genomes), una ventana posterior puede apuntar a un registro de antes y el tramo
    // pedido se queda corto. Se pide el doble hasta ver un registro pasado `end` (o el final
    // del fichero).
    loop {
        let raw = fetch_range(url, from, to)?;
        let short = (raw.len() as u64) < to - from;
        let text = inflate_blocks(&raw)?;
        let text = &text[(skip as usize).min(text.len())..];
        let mut out = Vec::new();
        let mut past_end = false;
        for line in text.split(|&c| c == b'\n') {
            let Ok(l) = std::str::from_utf8(line) else { continue };
            let mut cols = l.splitn(3, '\t');
            let (Some(c), Some(p)) = (cols.next(), cols.next()) else { continue };
            if c != seq {
                // Otro cromosoma detrás: este ya se acabó.
                past_end |= !out.is_empty();
                continue;
            }
            let Ok(p) = p.parse::<u32>() else { continue };
            if p > end {
                past_end = true;
                break;
            }
            if p >= beg && l.split('\t').count() > 9 {
                out.push(l.to_string());
            }
        }
        if past_end || short {
            return Ok(out);
        }
        to = from + 2 * (to - from);
    }
}

/// La línea `#CHROM` de un VCF remoto (está en los primeros bloques).
pub fn fetch_header(url: &str) -> std::io::Result<String> {
    let raw = fetch_range(url, 0, 1 << 20)?;
    let text = inflate_blocks(&raw)?;
    let s = String::from_utf8_lossy(&text);
    s.lines().find(|l| l.starts_with("#CHROM")).map(str::to_string).ok_or_else(|| std::io::Error::other("sin línea #CHROM"))
}
