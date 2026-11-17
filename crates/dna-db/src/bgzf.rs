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

/// Read whole blocks until they add up to `limit` bytes or the file ends. A file that
/// ends inside a block, or a block that is not BGZF, is an error.
fn read_batch(f: &mut impl Read, limit: usize) -> std::io::Result<(Vec<Vec<u8>>, usize)> {
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut size = 0;
    while size < limit {
        let mut h = [0u8; 18];
        let mut got = 0;
        while got < h.len() {
            match f.read(&mut h[got..]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        if got == 0 {
            break;
        }
        if got < h.len() || !is_bgzf(&h[..16]) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "broken BGZF block"));
        }
        let bsize = u16::from_le_bytes([h[16], h[17]]) as usize + 1;
        if bsize < h.len() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "broken BGZF block"));
        }
        let mut block = vec![0u8; bsize];
        block[..18].copy_from_slice(&h);
        f.read_exact(&mut block[18..]).map_err(|e| match e.kind() {
            std::io::ErrorKind::UnexpectedEof => std::io::Error::new(std::io::ErrorKind::InvalidData, "the file ends inside a BGZF block"),
            _ => e,
        })?;
        size += bsize;
        blocks.push(block);
    }
    Ok((blocks, size))
}

/// True when the file is BGZF (blocks that can be decompressed one by one).
pub fn is_bgzf_file(path: &Path) -> std::io::Result<bool> {
    let mut head = [0u8; 16];
    let n = File::open(path)?.read(&mut head)?;
    Ok(is_bgzf(&head[..n]))
}

/// Decompress every block of a BGZF file and check its CRC and length, on every core,
/// reading the next blocks while the previous ones are checked. Fails on the first
/// damaged block, on a file that ends inside a block, and on anything that is not BGZF.
pub fn verify(path: &Path) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Mutex};
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 32);
    let mut f = BufReader::with_capacity(1 << 20, File::open(path)?);
    let failed = AtomicBool::new(false);
    let first: Mutex<Option<std::io::Error>> = Mutex::new(None);
    let fail = |e: std::io::Error| {
        failed.store(true, Ordering::Relaxed);
        first.lock().unwrap().get_or_insert(e);
    };
    // Small batches keep the memory low (a few dozen of them in flight at most).
    let (tx, rx) = mpsc::sync_channel::<Vec<Vec<u8>>>(threads);
    let rx = Mutex::new(rx);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut out = Vec::with_capacity(1 << 16);
                loop {
                    let batch = match rx.lock().unwrap().recv() {
                        Ok(b) => b,
                        Err(_) => return,
                    };
                    for b in &batch {
                        out.clear();
                        // GzDecoder compares the CRC32 and the length at the end of the block.
                        if let Err(e) = GzDecoder::new(&b[..]).read_to_end(&mut out) {
                            fail(e);
                            return;
                        }
                    }
                    if failed.load(Ordering::Relaxed) {
                        return;
                    }
                }
            });
        }
        while !failed.load(Ordering::Relaxed) {
            match read_batch(&mut f, 2 << 20) {
                Ok((blocks, _)) if blocks.is_empty() => break,
                Ok((blocks, _)) => {
                    if tx.send(blocks).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    fail(e);
                    break;
                }
            }
        }
        drop(tx);
    });
    match first.into_inner().unwrap() {
        Some(e) => Err(e),
        None => Ok(()),
    }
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
        let (blocks, size) = read_batch(&mut f, BATCH)?;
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

    #[test]
    fn verify_finds_damage_and_truncation() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.gz");
        let mut good = Vec::new();
        let mut middle = 0;
        for i in 0..3000u32 {
            if i == 1500 {
                middle = good.len();
            }
            good.extend(bgzf_block(format!("line {i} {}
", "0|1	".repeat(200)).as_bytes()));
        }
        good.extend(bgzf_block(b""));
        std::fs::write(&p, &good).unwrap();
        assert!(is_bgzf_file(&p).unwrap());
        verify(&p).unwrap();
        // One bit changed inside the compressed data of a block in the middle.
        let mut bad = good.clone();
        bad[middle + 18 + 3] ^= 0x10;
        std::fs::write(&p, &bad).unwrap();
        assert!(verify(&p).is_err());
        // Cut in the middle of a block.
        std::fs::write(&p, &good[..good.len() - 40]).unwrap();
        assert!(verify(&p).is_err());
        // Bytes of more after the last block.
        let mut long = good.clone();
        long.extend_from_slice(&good[..30]);
        std::fs::write(&p, &long).unwrap();
        assert!(verify(&p).is_err());
    }
}
