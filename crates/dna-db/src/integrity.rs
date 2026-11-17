//! Whether a downloaded compressed file is whole, for the sources that publish no MD5.
//! Every gzip member (every BGZF block, on every core) and every zip entry is
//! decompressed and its CRC compared: a damaged, cut or lengthened file fails.

use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Format {
    Gzip,
    Zip,
}

/// What the file name in the URL promises (`.gz`, `.bgz`, `.zip`).
fn by_name(url: &str) -> Option<Format> {
    let path = url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase();
    if path.ends_with(".gz") || path.ends_with(".bgz") || path.ends_with(".tgz") {
        Some(Format::Gzip)
    } else if path.ends_with(".zip") {
        Some(Format::Zip)
    } else {
        None
    }
}

/// What the first bytes say.
fn by_content(head: &[u8]) -> Option<Format> {
    if head.starts_with(&[0x1f, 0x8b]) {
        Some(Format::Gzip)
    } else if head.starts_with(b"PK\x03\x04") || head.starts_with(b"PK\x05\x06") {
        Some(Format::Zip)
    } else {
        None
    }
}

/// Check the file downloaded from `url`. `Err` says what is wrong with it. Files that
/// are not compressed (by name or by content) have nothing to check.
pub fn check(path: &Path, url: &str) -> Result<(), String> {
    let mut head = [0u8; 4];
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let n = f.read(&mut head).map_err(|e| e.to_string())?;
    drop(f);
    let format = match (by_name(url), by_content(&head[..n])) {
        (Some(want), Some(got)) if want != got => return Err(format!("expected {want:?}, got {got:?}")),
        (Some(want), None) => return Err(format!("not a {want:?} file")),
        (_, Some(got)) => got,
        (None, None) => return Ok(()),
    };
    let r = match format {
        Format::Gzip => gzip(path),
        Format::Zip => zip(path),
    };
    r.map_err(|e| e.to_string())
}

fn gzip(path: &Path) -> std::io::Result<()> {
    if crate::bgzf::is_bgzf_file(path)? {
        return crate::bgzf::verify(path);
    }
    // Plain gzip, maybe several members: one core. MultiGzDecoder checks the CRC of each
    // member, and fails on anything after the last one that is not another member.
    let f = std::io::BufReader::with_capacity(1 << 20, File::open(path)?);
    std::io::copy(&mut flate2::read::MultiGzDecoder::new(f), &mut std::io::sink())?;
    Ok(())
}

fn zip(path: &Path) -> std::io::Result<()> {
    let mut a = zip::ZipArchive::new(std::io::BufReader::new(File::open(path)?)).map_err(std::io::Error::other)?;
    for i in 0..a.len() {
        let mut entry = a.by_index(i).map_err(std::io::Error::other)?;
        // Reading an entry to its end compares its CRC32.
        std::io::copy(&mut entry, &mut std::io::sink())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn gz(data: &[u8]) -> Vec<u8> {
        let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        e.write_all(data).unwrap();
        e.finish().unwrap()
    }

    #[test]
    fn gzip_zip_and_names() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.download");
        let data = crate::testserver::noise(200_000, 3);
        // Two members, as some sources publish.
        let mut two = gz(&data);
        two.extend(gz(b"tail\n"));
        std::fs::write(&p, &two).unwrap();
        assert_eq!(check(&p, "https://x/a.vcf.gz"), Ok(()));
        // Damaged second member, cut, lengthened.
        let mut bad = two.clone();
        let at = bad.len() - 12;
        bad[at] ^= 1;
        std::fs::write(&p, &bad).unwrap();
        assert!(check(&p, "https://x/a.vcf.gz").is_err());
        std::fs::write(&p, &two[..two.len() - 3]).unwrap();
        assert!(check(&p, "https://x/a.vcf.gz").is_err());
        let mut long = two.clone();
        long.extend_from_slice(b"garbage");
        std::fs::write(&p, &long).unwrap();
        assert!(check(&p, "https://x/a.vcf.gz").is_err());
        // An HTML error page saved as a .gz.
        std::fs::write(&p, b"<html>busy</html>").unwrap();
        assert!(check(&p, "https://x/a.vcf.gz?x=1").is_err());
        // Plain text with a plain name: nothing to check.
        assert_eq!(check(&p, "https://x/api/list"), Ok(()));
        // Zip: good, then one byte of the stored entry changed.
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("a.txt", opts).unwrap();
        z.write_all(&data[..5000]).unwrap();
        let zbytes = z.finish().unwrap().into_inner();
        std::fs::write(&p, &zbytes).unwrap();
        assert_eq!(check(&p, "https://x/a.zip"), Ok(()));
        let mut zbad = zbytes.clone();
        zbad[100] ^= 1;
        std::fs::write(&p, &zbad).unwrap();
        assert!(check(&p, "https://x/a.zip").is_err());
        // The empty file the old resume left behind.
        std::fs::write(&p, b"").unwrap();
        assert!(check(&p, "https://x/a.vcf.gz").is_err());
    }
}
