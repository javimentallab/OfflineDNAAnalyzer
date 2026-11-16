//! Reading big `.gz` files line by line. BGZF files (independent gzip blocks, as used by
//! CADD, gnomAD, 1000 Genomes and ClinVar) are decompressed on every core; plain gzip
//! falls back to one core.

use flate2::read::{GzDecoder, MultiGzDecoder};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

/// Compressed bytes per batch handed to the worker threads.
const BATCH: usize = 32 << 20;

fn is_bgzf(head: &[u8]) -> bool {
    // gzip magic, FEXTRA flag, and a "BC" subfield.
    head.len() >= 16 && head[0] == 0x1f && head[1] == 0x8b && head[3] & 4 != 0 && head[12] == b'B' && head[13] == b'C'
}

/// Call `on_line` for every line (without the line end). `on_line` returns false to stop.
/// `on_progress` receives the compressed bytes read so far.
pub fn for_each_line(
    path: &Path,
    on_progress: &mut dyn FnMut(u64),
    on_line: &mut dyn FnMut(&str) -> bool,
) -> std::io::Result<()> {
    let mut head = [0u8; 16];
    let n = File::open(path)?.read(&mut head)?;
    if !is_bgzf(&head[..n]) {
        let mut r = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(File::open(path)?));
        let mut line = String::new();
        loop {
            line.clear();
            if r.read_line(&mut line)? == 0 {
                return Ok(());
            }
            if !on_line(line.trim_end_matches(['\r', '\n'])) {
                return Ok(());
            }
        }
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 32);
    let mut f = BufReader::with_capacity(1 << 20, File::open(path)?);
    let mut done = 0u64;
    let mut carry: Vec<u8> = Vec::new();
    loop {
        // Collect whole blocks up to the batch size.
        let mut blocks: Vec<Vec<u8>> = Vec::new();
        let mut size = 0;
        while size < BATCH {
            let mut h = [0u8; 18];
            match f.read_exact(&mut h) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(e),
            }
            if !is_bgzf(&h[..16]) {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "broken BGZF block"));
            }
            let bsize = u16::from_le_bytes([h[16], h[17]]) as usize + 1;
            let mut block = vec![0u8; bsize];
            block[..18].copy_from_slice(&h);
            f.read_exact(&mut block[18..])?;
            size += bsize;
            blocks.push(block);
        }
        if blocks.is_empty() {
            break;
        }
        done += size as u64;
        // Decompress the batch in parallel, keeping the order.
        let per = blocks.len().div_ceil(threads);
        let parts: Vec<std::io::Result<Vec<u8>>> = std::thread::scope(|s| {
            let handles: Vec<_> = blocks
                .chunks(per)
                .map(|chunk| {
                    s.spawn(move || {
                        let mut out = Vec::with_capacity(chunk.len() * 65536);
                        for b in chunk {
                            GzDecoder::new(&b[..]).read_to_end(&mut out)?;
                        }
                        Ok(out)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().expect("decompression thread")).collect()
        });
        for part in parts {
            carry.extend_from_slice(&part?);
        }
        // Hand over complete lines; keep the unfinished one for the next batch.
        let last_nl = match carry.iter().rposition(|&b| b == b'\n') {
            Some(i) => i,
            None => continue,
        };
        let text = String::from_utf8_lossy(&carry[..last_nl]);
        for line in text.split('\n') {
            if !on_line(line.trim_end_matches('\r')) {
                return Ok(());
            }
        }
        drop(text);
        carry.drain(..=last_nl);
        on_progress(done);
    }
    if !carry.is_empty() {
        let text = String::from_utf8_lossy(&carry);
        on_line(text.trim_end_matches(['\r', '\n']));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn bgzf_block(data: &[u8]) -> Vec<u8> {
        // Minimal BGZF block written by hand: gzip header with the BC extra field.
        let mut deflated = Vec::new();
        let mut e = flate2::write::DeflateEncoder::new(&mut deflated, flate2::Compression::fast());
        e.write_all(data).unwrap();
        e.finish().unwrap();
        let mut crc = flate2::Crc::new();
        crc.update(data);
        let total = 18 + deflated.len() + 8;
        let mut b = vec![0x1f, 0x8b, 8, 4, 0, 0, 0, 0, 0, 0xff, 6, 0, b'B', b'C', 2, 0];
        b.extend_from_slice(&((total - 1) as u16).to_le_bytes());
        b.extend_from_slice(&deflated);
        b.extend_from_slice(&crc.sum().to_le_bytes());
        b.extend_from_slice(&(data.len() as u32).to_le_bytes());
        b
    }

    #[test]
    fn lines_across_blocks() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.gz");
        let mut f = File::create(&p).unwrap();
        f.write_all(&bgzf_block(b"one\ntw")).unwrap();
        f.write_all(&bgzf_block(b"o\nthree\n")).unwrap();
        f.write_all(&bgzf_block(b"")).unwrap();
        drop(f);
        let mut lines = vec![];
        for_each_line(&p, &mut |_| {}, &mut |l| {
            if !l.is_empty() {
                lines.push(l.to_string());
            }
            true
        })
        .unwrap();
        assert_eq!(lines, vec!["one", "two", "three"]);
    }
}
