//! Downloads from the original sources: resumable, checked with MD5 when the source
//! publishes one. This and the version check are the only network access.

use crate::catalog::{Source, VersionProbe};
use futures_util::StreamExt;
use md5::{Digest, Md5};
use std::path::Path;
use tokio::io::AsyncWriteExt;

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("network error: {0}")]
    Net(#[from] reqwest::Error),
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("the server answered {0}")]
    Status(u16),
    #[error("the downloaded file is damaged (MD5 does not match)")]
    Checksum,
    #[error("cancelled")]
    Cancelled,
}

pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("OfflineDNAAnalyzer/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(20))
        .build()
        .expect("HTTP client")
}

/// Latest version the source offers, as text (`2026-11-08` or a date header).
pub async fn latest_version(c: &reqwest::Client, s: &Source) -> Result<String, DownloadError> {
    match s.probe {
        VersionProbe::Md5FileDate => {
            let text = c.get(s.md5_url.unwrap_or(s.url)).send().await?.error_for_status()?.text().await?;
            Ok(date_in_md5_line(&text).unwrap_or_else(|| text.split_whitespace().next().unwrap_or("").to_string()))
        }
        VersionProbe::LastModified => {
            let r = c.head(s.url).send().await?;
            if !r.status().is_success() {
                return Err(DownloadError::Status(r.status().as_u16()));
            }
            // Without a date header (APIs), the version is the day of the download.
            Ok(r.headers()
                .get(reqwest::header::LAST_MODIFIED)
                .and_then(|v| v.to_str().ok())
                .map(http_date_to_iso)
                .unwrap_or_else(crate::import::today))
        }
    }
}

/// `abc...  /path/clinvar_20261108.vcf.gz` -> `2026-11-08`.
pub fn date_in_md5_line(text: &str) -> Option<String> {
    // Look only at the file name: the hash itself may contain eight digits in a row.
    let text = text.split_whitespace().last()?.rsplit('/').next()?;
    let b = text.as_bytes();
    (0..=b.len().saturating_sub(8)).find_map(|i| {
        let w = &text[i..i + 8];
        let before_ok = i == 0 || !b[i - 1].is_ascii_digit();
        let after_ok = b.get(i + 8).is_none_or(|c| !c.is_ascii_digit());
        if before_ok && after_ok && w.bytes().all(|c| c.is_ascii_digit()) && (w.starts_with("19") || w.starts_with("20")) {
            Some(format!("{}-{}-{}", &w[0..4], &w[4..6], &w[6..8]))
        } else {
            None
        }
    })
}

/// `Mon, 09 Nov 2026 15:02:07 GMT` -> `2026-11-09`.
pub fn http_date_to_iso(h: &str) -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let p: Vec<&str> = h.split_whitespace().collect();
    if p.len() >= 4 {
        if let Some(m) = M.iter().position(|x| *x == p[2]) {
            return format!("{}-{:02}-{:0>2}", p[3], m + 1, p[1]);
        }
    }
    h.to_string()
}

pub struct Progress {
    pub done: u64,
    pub total: Option<u64>,
}

/// Download `s.url` into `dest`, resuming a previous partial file.
pub async fn fetch(
    c: &reqwest::Client,
    s: &Source,
    dest: &Path,
    on_progress: impl FnMut(Progress),
    cancelled: impl Fn() -> bool,
) -> Result<(), DownloadError> {
    fetch_url(c, s.url, s.md5_url, dest, on_progress, cancelled).await
}

/// Download one URL into `dest`, resuming a previous partial file.
pub async fn fetch_url(
    c: &reqwest::Client,
    url: &str,
    md5_url: Option<&str>,
    dest: &Path,
    mut on_progress: impl FnMut(Progress),
    cancelled: impl Fn() -> bool,
) -> Result<(), DownloadError> {
    let part = dest.with_extension("part");
    let mut have = tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
    let mut req = c.get(url);
    if have > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }
    let resp = req.send().await?;
    let status = resp.status();
    if status.as_u16() == 416 {
        // Already complete.
    } else if !status.is_success() {
        return Err(DownloadError::Status(status.as_u16()));
    }
    let resumed = status.as_u16() == 206;
    if !resumed {
        have = 0;
    }
    let total = resp.content_length().map(|l| l + have);
    let mut file = if resumed {
        tokio::fs::OpenOptions::new().append(true).open(&part).await?
    } else {
        tokio::fs::File::create(&part).await?
    };
    if status.as_u16() != 416 {
        let mut stream = resp.bytes_stream();
        let mut done = have;
        while let Some(chunk) = stream.next().await {
            if cancelled() {
                file.flush().await?;
                return Err(DownloadError::Cancelled);
            }
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            done += chunk.len() as u64;
            on_progress(Progress { done, total });
        }
    }
    file.flush().await?;
    drop(file);

    if let Some(md5_url) = md5_url {
        let expected = c.get(md5_url).send().await?.error_for_status()?.text().await?;
        let expected = expected.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
        let part2 = part.clone();
        let got = tokio::task::spawn_blocking(move || md5_of(&part2)).await.expect("md5 task")?;
        if got != expected {
            let _ = tokio::fs::remove_file(&part).await;
            return Err(DownloadError::Checksum);
        }
    }
    tokio::fs::rename(&part, dest).await?;
    Ok(())
}

fn md5_of(p: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut h = Md5::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_texts() {
        assert_eq!(
            date_in_md5_line("a4971520f2c31e7b15cdffa06ec6c2ac  /x/vcf_GRCh37/clinvar_20261108.vcf.gz").as_deref(),
            Some("2026-11-08")
        );
        assert_eq!(http_date_to_iso("Mon, 09 Nov 2026 15:02:07 GMT"), "2026-11-09");
    }
}
