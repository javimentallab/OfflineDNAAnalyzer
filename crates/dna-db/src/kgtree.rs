//! The MD5 of the files of the 1000 Genomes FTP. 1000 Genomes publishes no `.md5` next to
//! each file, but lists every file of its FTP with its size and MD5 in `current.tree`
//! (about 115 MB, one line per file, not sorted). Only a small piece of it is read: first
//! the bytes where the files we use were in the edition known when this was written
//! (one request with `Range`); if they are not all there (the index changed), the whole
//! index is read as it arrives and the reading stops as soon as every file is found.
//!
//! A line: `ftp/release/20130502/ALL.chr22....vcf.gz<TAB>file<TAB>size<TAB>date<TAB>md5<TAB>`.
//!
//! What it adds to decompressing the file whole (CRC, `integrity`): that the file is the
//! one 1000 Genomes published, not only a whole compressed file.

use crate::download::DownloadError;
use futures_util::StreamExt;
use reqwest::header;
use std::collections::HashMap;
use std::time::Duration;

pub const TREE_URL: &str = "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/current.tree";
/// Paths in the index are relative to this.
const ROOT: &str = "https://ftp.1000genomes.ebi.ac.uk/vol1/";
/// Bytes of the index that held the files we use (`release/20130502`) in the edition of
/// 18-Nov-2024 (115 552 611 bytes), with 64 KB of margin on both sides: the sample list at
/// 83 080 957, and the chromosomes and the sites file between 107 681 159 and 107 689 029.
const HINTS: &[(u64, u64)] = &[(83_015_421, 83_146_493), (107_615_623, 107_754_565)];
/// Waiting longer than this for the index is not worth it: the files are still checked
/// by decompressing them (CRC).
const RANGE_TIMEOUT: Duration = Duration::from_secs(90);
const WHOLE_TIMEOUT: Duration = Duration::from_secs(20 * 60);

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub size: u64,
    pub md5: String,
}

/// The index path of a file of the 1000 Genomes FTP; None for any other server.
pub fn tree_path(url: &str) -> Option<&str> {
    url.strip_prefix(ROOT).filter(|p| p.starts_with("ftp/"))
}

/// One line of the index: path and entry (files only).
fn parse_line(line: &[u8]) -> Option<(&str, Entry)> {
    let line = std::str::from_utf8(line).ok()?;
    let mut f = line.trim_end_matches(['\r', '\n']).split('\t');
    let path = f.next()?;
    if f.next()? != "file" {
        return None;
    }
    let size = f.next()?.trim().parse().ok()?;
    let _date = f.next()?;
    let md5 = f.next()?.trim().to_ascii_lowercase();
    (md5.len() == 32 && md5.bytes().all(|b| b.is_ascii_hexdigit())).then_some((path, Entry { size, md5 }))
}

/// Take the wanted paths from whole lines of `buf`; returns how many bytes were used (the
/// rest is the start of a line still arriving).
fn scan(buf: &[u8], wanted: &[&str], found: &mut HashMap<String, Entry>) -> usize {
    let mut used = 0;
    while let Some(nl) = buf[used..].iter().position(|&b| b == b'\n') {
        let line = &buf[used..used + nl];
        if let Some((path, e)) = parse_line(line)
            && wanted.contains(&path)
        {
            found.insert(path.to_string(), e);
        }
        used += nl + 1;
    }
    used
}

/// The size and MD5 of these files of the 1000 Genomes FTP, by URL. URLs of other servers
/// are left out without asking anything. Files missing from the index are missing from
/// the answer.
pub async fn lookup(c: &reqwest::Client, urls: &[&str]) -> Result<HashMap<String, Entry>, DownloadError> {
    let wanted: Vec<&str> = urls.iter().filter_map(|u| tree_path(u)).collect();
    if wanted.is_empty() {
        return Ok(HashMap::new());
    }
    let mut found = HashMap::new();
    for &range in HINTS {
        // A failure here is not final: the whole index is the next try.
        let _ = tokio::time::timeout(RANGE_TIMEOUT, read_range(c, range, &wanted, &mut found)).await;
        if wanted.iter().all(|p| found.contains_key(*p)) {
            break;
        }
    }
    if !wanted.iter().all(|p| found.contains_key(*p)) {
        tokio::time::timeout(WHOLE_TIMEOUT, read_whole(c, &wanted, &mut found))
            .await
            .map_err(|_| DownloadError::Io(std::io::Error::new(std::io::ErrorKind::TimedOut, "the 1000 Genomes index is too slow")))??;
    }
    Ok(urls.iter().filter_map(|u| Some((u.to_string(), found.get(tree_path(u)?)?.clone()))).collect())
}

async fn read_range(c: &reqwest::Client, (from, to): (u64, u64), wanted: &[&str], found: &mut HashMap<String, Entry>) -> Result<(), DownloadError> {
    let r = c.get(TREE_URL).header(header::ACCEPT_ENCODING, "identity").header(header::RANGE, format!("bytes={from}-{to}")).send().await?;
    if r.status().as_u16() != 206 {
        return Err(DownloadError::Status(r.status().as_u16()));
    }
    let body = r.bytes().await?;
    // The first line is cut unless the range starts at the beginning of the file.
    let start = if from == 0 { 0 } else { body.iter().position(|&b| b == b'\n').map(|p| p + 1).unwrap_or(body.len()) };
    scan(&body[start..], wanted, found);
    Ok(())
}

async fn read_whole(c: &reqwest::Client, wanted: &[&str], found: &mut HashMap<String, Entry>) -> Result<(), DownloadError> {
    let r = c.get(TREE_URL).header(header::ACCEPT_ENCODING, "identity").send().await?;
    if !r.status().is_success() {
        return Err(DownloadError::Status(r.status().as_u16()));
    }
    let mut stream = r.bytes_stream();
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = stream.next().await {
        buf.extend_from_slice(&chunk?);
        let used = scan(&buf, wanted, found);
        buf.drain(..used);
        if wanted.iter().all(|p| found.contains_key(*p)) {
            return Ok(());
        }
    }
    buf.push(b'\n');
    scan(&buf, wanted, found);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the real server: `cargo test -p dna-db kgtree -- --ignored`. Every file of the
    /// catalogue on the 1000 Genomes FTP must be found with the ranges alone.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn real_index() {
        let urls: Vec<&str> = crate::SOURCES.iter().flat_map(|s| std::iter::once(s.url).chain(s.parts.iter().copied())).filter(|u| tree_path(u).is_some()).collect();
        let urls: Vec<&str> = urls.into_iter().fold(Vec::new(), |mut v, u| {
            if !v.contains(&u) {
                v.push(u);
            }
            v
        });
        let wanted: Vec<&str> = urls.iter().filter_map(|u| tree_path(u)).collect();
        let c = crate::download::client();
        let mut found = HashMap::new();
        for &range in HINTS {
            read_range(&c, range, &wanted, &mut found).await.unwrap();
        }
        assert_eq!(found.len(), wanted.len(), "the ranges no longer hold every file: update HINTS");
        let all = lookup(&c, &urls).await.unwrap();
        let chr22 = all.iter().find(|(u, _)| u.contains("ALL.chr22.")).unwrap().1;
        assert_eq!(chr22, &Entry { size: 205_612_353, md5: "afdf383a32fcef939ca8a468bef23759".into() });
        for (u, e) in &all {
            eprintln!("{} {} {}", e.md5, e.size, u.rsplit('/').next().unwrap());
        }
    }

    #[test]
    fn paths_and_lines() {
        let u = "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr22.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz";
        assert_eq!(tree_path(u), Some("ftp/release/20130502/ALL.chr22.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz"));
        assert_eq!(tree_path("https://ftp.ebi.ac.uk/pub/databases/spot/pgs/x.csv"), None);
        let text = b"ftp/a/x.gz\tfile\t12\t2016-05-05 12:56:24\tBCEC4336E09A4F65C7161BCBE32884A9\t\nftp/a\tdirectory\t4096\t2016-05-05 12:56:24\t\t\nftp/a/y.gz\tfile\t7\t2016-05-05 12:56:24\tnot-a-hash\t\nftp/a/z.gz\tfi";
        let mut found = HashMap::new();
        let used = scan(text, &["ftp/a/x.gz", "ftp/a/y.gz", "ftp/a", "ftp/a/z.gz"], &mut found);
        assert_eq!(&text[used..], b"ftp/a/z.gz\tfi", "the cut line waits for the rest");
        assert_eq!(found.len(), 1);
        assert_eq!(found["ftp/a/x.gz"], Entry { size: 12, md5: "bcec4336e09a4f65c7161bcbe32884a9".into() });
    }
}
