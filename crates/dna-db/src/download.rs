//! Downloads from the original sources: resumable, and checked before they count as
//! finished: with MD5 when the source publishes one next to the file; otherwise, for
//! compressed files, by decompressing them whole (see `integrity`), plus the MD5 that the
//! 1000 Genomes index lists for the files of its FTP (see `kgtree`). This and the version
//! check are the only network access.
//!
//! Resuming: `<dest>.part` holds what has arrived and `<dest>.partinfo` the ETag or date
//! of the file it comes from. Every attempt puts what it received on the disk and closes
//! the file before it ends, so the next one measures the real size. The next one asks
//! for the rest with `Range` (and `If-Range`, so a file changed on the server starts
//! again from zero) and keeps the answer only if its `Content-Range` starts exactly where
//! the `.part` ends; otherwise it starts again from zero.

use crate::catalog::{Source, VersionProbe};
use futures_util::StreamExt;
use md5::{Digest, Md5 as Md5Hasher};
use reqwest::header;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("network error: {}", with_causes(.0))]
    Net(#[from] reqwest::Error),
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("the server answered {0}")]
    Status(u16),
    #[error("the downloaded file is damaged (MD5 does not match)")]
    Checksum,
    #[error("the downloaded file is damaged ({0})")]
    Corrupt(String),
    #[error("the server sent {got} bytes of {expected}")]
    Size { got: u64, expected: u64 },
    #[error("cancelled")]
    Cancelled,
}

impl DownloadError {
    /// Worth another attempt: the network, or a damaged file that was deleted. Not "too many
    /// requests" (429): some sources allow a few downloads a day (GenCC, about 20), and
    /// trying again only uses them up.
    pub fn retryable(&self) -> bool {
        match self {
            DownloadError::Net(_) | DownloadError::Checksum | DownloadError::Corrupt(_) | DownloadError::Size { .. } => true,
            DownloadError::Status(s) => *s >= 500 || *s == 408,
            DownloadError::Io(_) | DownloadError::Cancelled => false,
        }
    }

    /// The source refuses because of too many downloads from this address.
    pub fn rate_limited(&self) -> bool {
        matches!(self, DownloadError::Status(429))
    }
}

/// reqwest says only "error decoding response body" for any failure while the body
/// arrives; the reason (connection reset, early end...) is in its sources.
fn with_causes(e: &reqwest::Error) -> String {
    let mut s = e.to_string();
    let mut cause = std::error::Error::source(e);
    while let Some(c) = cause {
        s.push_str(": ");
        s.push_str(&c.to_string());
        cause = c.source();
    }
    s
}

pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("OfflineDNAAnalyzer/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(20))
        // A server that stops sending (fda.gov leaves some requests hanging) is a network
        // error worth another attempt, which resumes, instead of a wait without end.
        .read_timeout(std::time::Duration::from_secs(90))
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
        VersionProbe::TextFile(url) => {
            let text = c.get(url).send().await?.error_for_status()?.text().await?;
            Ok(text_file_version(&text))
        }
        VersionProbe::Dataverse => Ok(dataverse_release(c, s).await?.0),
        VersionProbe::NewestInColumn(column) => {
            let urls: Vec<&str> = if s.parts.is_empty() { vec![s.url] } else { s.parts.to_vec() };
            let mut newest: Option<String> = None;
            for u in urls {
                let r = c.get(u).send().await?;
                if !r.status().is_success() {
                    return Err(DownloadError::Status(r.status().as_u16()));
                }
                if let Some(d) = newest_in_column(&r.text().await?, column) {
                    newest = newest.max(Some(d));
                }
            }
            // No date at all: the service answered something else (an error page).
            newest.ok_or_else(|| DownloadError::Corrupt(format!("no {column} column in the answer")))
        }
        VersionProbe::NewestXmlDate(tag) => {
            // The whole file, compressed on the way when the server can (8 MB become 1.6).
            let r = c.get(s.url).header(header::ACCEPT_ENCODING, "gzip").send().await?.error_for_status()?;
            let gzip = r.headers().get(header::CONTENT_ENCODING).is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"gzip"));
            let body = r.bytes().await?;
            let text = if gzip {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut flate2::read::MultiGzDecoder::new(&body[..]), &mut s)?;
                s
            } else {
                String::from_utf8_lossy(&body).into_owned()
            };
            newest_xml_date(&text, tag).ok_or_else(|| DownloadError::Corrupt(format!("no <{tag}> date in the file")))
        }
        VersionProbe::GitHubCommit(api) => {
            let text = c.get(api).header(header::ACCEPT, "application/vnd.github+json").send().await?.error_for_status()?.text().await?;
            github_commit_version(&text).ok_or_else(|| DownloadError::Corrupt("GitHub: no commit for the file".into()))
        }
        VersionProbe::PageDate(marker) => Ok(page_version(&page_text(c, s.url, PAGE_TIMEOUT).await?, marker)),
    }
}

/// The newest date (`YYYY-MM-DD`) in a column of a tab-separated text whose first line names
/// the columns (it may start with `#`). Dates as in HTTP headers or already `YYYY-MM-DD`.
pub fn newest_in_column(text: &str, column: &str) -> Option<String> {
    let mut lines = text.lines();
    let header = lines.next()?;
    let at = header.split('\t').position(|h| h.trim().trim_start_matches('#').trim() == column)?;
    lines
        .filter_map(|l| l.split('\t').nth(at))
        .map(|v| http_date_to_iso(v.trim()))
        .filter(|d| d.len() == 10 && d.as_bytes()[4] == b'-' && d.as_bytes()[7] == b'-')
        .max()
}

/// The newest date (`YYYY-MM-DD`, or `YYYY-MM`) found in the `<tag>` elements of an XML text.
pub fn newest_xml_date(text: &str, tag: &str) -> Option<String> {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut newest: Option<&str> = None;
    let mut rest = text;
    while let Some(i) = rest.find(&open) {
        rest = &rest[i + open.len()..];
        let Some(j) = rest.find(&close) else { break };
        let v = rest[..j].trim();
        let date_like = v.len() >= 7 && v.as_bytes()[..4].iter().all(u8::is_ascii_digit) && v.bytes().all(|b| b.is_ascii_digit() || b == b'-');
        if date_like && newest.is_none_or(|n| v > n) {
            newest = Some(v);
        }
        rest = &rest[j..];
    }
    newest.map(str::to_string)
}

/// The version in a small text file: the whole text (`14.06.0`), or the `# version:` line of
/// a header (IPD-IMGT/HLA's `release_version.txt`: `3.66.0`, the same the import keeps from
/// its files, so an installed release is not offered again as new).
pub fn text_file_version(text: &str) -> String {
    if let Some(v) = crate::imgt_hla::release(text).filter(|v| !v.is_empty()) {
        return v;
    }
    let v = text.trim();
    if v.is_empty() || v.len() > 40 { crate::import::today() } else { v.to_string() }
}

/// `2026-02-16 (b8a74c1)` from the GitHub answer to `commits?path=...&per_page=1`: the day
/// and the commit of the last change of the file.
pub fn github_commit_version(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let c = v.as_array()?.first()?;
    let date = c["commit"]["committer"]["date"].as_str().or_else(|| c["commit"]["author"]["date"].as_str())?;
    let sha = c["sha"].as_str()?;
    (date.len() >= 10 && sha.len() >= 7).then(|| format!("{} ({})", &date[..10], &sha[..7]))
}

/// Attempts and time limit of each one for the pages read whole to learn their version:
/// some servers (fda.gov) leave a request hanging now and then.
const PAGE_TRIES: usize = 3;
const PAGE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

async fn page_text(c: &reqwest::Client, url: &str, timeout: std::time::Duration) -> Result<String, DownloadError> {
    let mut last = None;
    for _ in 0..PAGE_TRIES {
        match async { c.get(url).timeout(timeout).send().await?.error_for_status()?.text().await }.await {
            Ok(t) => return Ok(t),
            Err(e) => match e.status() {
                // The page is not there, or the server refuses: asking again does not help.
                Some(s) if s.is_client_error() => return Err(DownloadError::Status(s.as_u16())),
                _ => last = Some(e),
            },
        }
    }
    Err(DownloadError::Net(last.expect("at least one attempt")))
}

/// The date a page gives after `marker` (`datetime="2026-09-10…"` or `09/10/2026`, as
/// `2026-09-10`); otherwise a fingerprint of its tables, which changes when they change.
pub fn page_version(text: &str, marker: &str) -> String {
    if let Some(i) = text.find(marker) {
        // Close to the marker only: up to the end of the next few lines of HTML.
        let near: String = text[i..].chars().take(600).collect();
        if let Some(d) = near.split("datetime=\"").nth(1).and_then(|d| d.get(..10)) {
            let b = d.as_bytes();
            if b.len() == 10 && b[4] == b'-' && b[7] == b'-' && d.bytes().filter(u8::is_ascii_digit).count() == 8 {
                return d.to_string();
            }
        }
        let b = near.as_bytes();
        for k in 0..b.len().saturating_sub(9) {
            let w = &b[k..k + 10];
            let digits = |r: std::ops::Range<usize>| w[r].iter().all(u8::is_ascii_digit);
            if w[2] == b'/' && w[5] == b'/' && digits(0..2) && digits(3..5) && digits(6..10) {
                let w = std::str::from_utf8(w).unwrap_or_default();
                return format!("{}-{}-{}", &w[6..10], &w[0..2], &w[3..5]);
            }
        }
    }
    let start = text.find("<table").unwrap_or(0);
    let end = text.rfind("</table>").map(|e| e + "</table>".len()).filter(|e| *e > start).unwrap_or(text.len());
    let mut h = Md5Hasher::new();
    h.update(&text.as_bytes()[start..end]);
    let hex: String = h.finalize().iter().take(4).map(|b| format!("{b:02x}")).collect();
    format!("tables-{hex}")
}

/// Harvard Dataverse API: the files of the latest published version of a dataset.
const DATAVERSE_API: &str = "https://dataverse.harvard.edu/api";

/// The latest release of a Dataverse source: its name (the prefix of its file names, such
/// as `v66.p1`) and, for each part, its download address and MD5.
pub async fn dataverse_release(c: &reqwest::Client, s: &Source) -> Result<(String, Vec<(String, String)>), DownloadError> {
    let bad = |why: &str| DownloadError::Corrupt(format!("Dataverse: {why}"));
    let (_, doi, wanted) = crate::catalog::DATAVERSE.iter().find(|(id, _, _)| *id == s.id).ok_or_else(|| bad("unknown dataset"))?;
    let url = format!("{DATAVERSE_API}/datasets/:persistentId/?persistentId={doi}");
    let r = c.get(url).send().await?;
    if !r.status().is_success() {
        return Err(DownloadError::Status(r.status().as_u16()));
    }
    let v: serde_json::Value = serde_json::from_str(&r.text().await?).map_err(|_| bad("not JSON"))?;
    let files = v["data"]["latestVersion"]["files"].as_array().ok_or_else(|| bad("no file list"))?;
    parse_dataverse(files, wanted).ok_or_else(|| bad("the expected files are not in the latest version"))
}

/// Find each wanted file (by the end of its name) in a Dataverse file list. What comes before
/// that end is the release (`v66.p1`), without `_`: `v66.p1_compatibility_HO.aadr.PUB.anno`
/// is not the file `_HO.aadr.PUB.anno` of release `v66.p1`.
fn parse_dataverse(files: &[serde_json::Value], wanted: &[(&str, &str)]) -> Option<(String, Vec<(String, String)>)> {
    let mut label = String::new();
    let mut out = Vec::new();
    for (suffix, _) in wanted {
        let f = files.iter().find(|f| f["dataFile"]["filename"].as_str().is_some_and(|n| n.strip_suffix(suffix).is_some_and(|r| !r.is_empty() && !r.contains('_'))))?;
        let name = f["dataFile"]["filename"].as_str()?;
        let id = f["dataFile"]["id"].as_u64()?;
        let md5 = f["dataFile"]["md5"].as_str().or_else(|| f["dataFile"]["checksum"]["value"].as_str()).unwrap_or("");
        label = name[..name.len() - suffix.len()].to_string();
        out.push((format!("{DATAVERSE_API}/access/datafile/{id}"), md5.to_ascii_lowercase()));
    }
    Some((label, out))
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
    if p.len() >= 4
        && let Some(m) = M.iter().position(|x| *x == p[2])
    {
        return format!("{}-{:02}-{:0>2}", p[3], m + 1, p[1]);
    }
    h.to_string()
}

/// How a download's MD5 is known.
#[derive(Clone, Debug, PartialEq)]
pub enum Md5 {
    /// Not published: compressed files are checked by decompressing them (CRC).
    None,
    /// A `.md5` file next to the data.
    Url(&'static str),
    /// Listed in an index (1000 Genomes): checked as well as the CRC.
    Known(String),
}

/// The files of a source, with how each is checked. For the files of the 1000 Genomes FTP
/// the MD5 comes from its index; if the index does not answer, the second value says why
/// and those files are checked by decompressing them only.
pub async fn files(c: &reqwest::Client, s: &'static Source) -> (Vec<(String, Md5)>, Option<String>) {
    if s.parts.is_empty()
        && let Some(m) = s.md5_url
    {
        return (vec![(s.url.to_string(), Md5::Url(m))], None);
    }
    if s.probe == VersionProbe::Dataverse {
        // The files of the latest release; if Dataverse does not answer, the pinned ones.
        return match dataverse_release(c, s).await {
            Ok((_, list)) => (list.into_iter().map(|(u, m)| (u, if m.is_empty() { Md5::None } else { Md5::Known(m) })).collect(), None),
            Err(e) => {
                let pinned = crate::catalog::DATAVERSE.iter().find(|(id, _, _)| *id == s.id).map(|(_, _, w)| *w).unwrap_or(&[]);
                let list = s.parts.iter().enumerate().map(|(i, u)| (u.to_string(), pinned.get(i).map(|(_, m)| Md5::Known(m.to_string())).unwrap_or(Md5::None))).collect();
                (list, Some(format!("Dataverse: {e}")))
            }
        };
    }
    let urls: Vec<&'static str> = if s.parts.is_empty() { vec![s.url] } else { s.parts.to_vec() };
    let (known, why) = match crate::kgtree::lookup(c, &urls).await {
        Ok(k) => {
            let missing = urls.iter().filter(|u| crate::kgtree::tree_path(u).is_some() && !k.contains_key(**u)).count();
            (k, (missing > 0).then(|| format!("{missing} files are not in the 1000 Genomes index")))
        }
        Err(e) => (Default::default(), Some(format!("1000 Genomes index: {e}"))),
    };
    // A part that is the main file of a source with a published MD5 (the two ClinVar VCFs
    // in each ClinVar database) is checked against it.
    let published = |u: &str| crate::catalog::SOURCES.iter().find(|x| x.url == u).and_then(|x| x.md5_url).map(Md5::Url);
    let out = urls
        .into_iter()
        .map(|u| (u.to_string(), known.get(u).map(|e| Md5::Known(e.md5.clone())).or_else(|| published(u)).unwrap_or(Md5::None)))
        .collect();
    (out, why)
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
    let md5 = s.md5_url.map(Md5::Url).unwrap_or(Md5::None);
    fetch_url(c, s.url, &md5, dest, on_progress, cancelled).await
}

/// Download one URL into `dest`, resuming a previous partial file. `dest` appears only
/// when the download is complete and has passed its checks; a damaged one is deleted.
///
/// Two downloads into the same `dest` in this program (two databases that share a file,
/// see `Store::download_dest`) go one after the other: the second one waits, and finds
/// the file finished, or resumes it if the first one stopped. Between two programs (the
/// app and `fetch_bases`) the second one fails instead, when it opens the `.part`.
pub async fn fetch_url(
    c: &reqwest::Client,
    url: &str,
    md5: &Md5,
    dest: &Path,
    mut on_progress: impl FnMut(Progress),
    cancelled: impl Fn() -> bool,
) -> Result<(), DownloadError> {
    let lock = dest_lock(dest);
    let _one_at_a_time = loop {
        if let Ok(g) = lock.clone().try_lock_owned() {
            break g;
        }
        if cancelled() {
            return Err(DownloadError::Cancelled);
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    };
    if dest.exists() {
        return Ok(());
    }
    let part = dest.with_extension("part");
    let info = dest.with_extension("partinfo");
    receive(c, url, &part, &info, &mut on_progress, &cancelled).await?;

    let (expected, published) = match md5 {
        // A server may answer the `.md5` with a page (an error, a redirect to a portal):
        // then there is no MD5 to compare with, and the file is checked as one without it.
        Md5::Url(md5_url) => {
            let text = c.get(*md5_url).send().await?.error_for_status()?.text().await?;
            let m = md5_in(&text);
            let found = m.is_some();
            (m, found)
        }
        Md5::Known(m) => (Some(m.to_ascii_lowercase()), false),
        Md5::None => (None, false),
    };
    if let Some(expected) = expected {
        let part2 = part.clone();
        let got = tokio::task::spawn_blocking(move || md5_of(&part2)).await.expect("md5 task")?;
        if got != expected {
            discard(&part, &info).await;
            return Err(DownloadError::Checksum);
        }
    }
    // A published `.md5` is enough; otherwise the file is also decompressed whole.
    if !published
        && let Err(why) = check_blocking(part.clone(), url.to_string()).await
    {
        discard(&part, &info).await;
        return Err(DownloadError::Corrupt(why));
    }
    tokio::fs::rename(&part, dest).await?;
    let _ = tokio::fs::remove_file(&info).await;
    Ok(())
}

/// Before downloading `s` (its files as `files` gives them): where each one goes
/// (`Store::download_dest`), after noting that `s` needs the files it shares with other
/// databases (`Store::claim_shared`) and deleting those finished earlier that cannot be
/// used: damaged ones (`damaged`) and shared ones that are no longer the published edition
/// (`outdated`). Returns the destinations and, for each file deleted, its index and why.
pub async fn prepare(
    c: &reqwest::Client,
    store: &crate::Store,
    s: &Source,
    files: &[(String, Md5)],
) -> std::io::Result<(Vec<PathBuf>, Vec<(usize, String)>)> {
    store.claim_shared(s)?;
    let dests: Vec<PathBuf> = (0..files.len()).map(|n| store.download_dest(s, n)).collect();
    let earlier: Vec<_> = dests.iter().zip(files).map(|(d, (u, m))| (d.clone(), u.as_str(), m.clone())).collect();
    let mut deleted = damaged(&earlier).await;
    for (n, (d, (_, md5))) in dests.iter().zip(files).enumerate() {
        if store.is_shared_dest(s, d) && d.exists() && !deleted.iter().any(|(k, _)| *k == n) && outdated(c, d, md5).await {
            deleted.push((n, "an earlier edition".into()));
        }
    }
    for (n, _) in &deleted {
        let _ = std::fs::remove_file(&dests[*n]);
    }
    Ok((dests, deleted))
}

/// One lock per destination file, for the downloads of this program.
fn dest_lock(dest: &Path) -> std::sync::Arc<tokio::sync::Mutex<()>> {
    static LOCKS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<PathBuf, std::sync::Arc<tokio::sync::Mutex<()>>>>> =
        std::sync::LazyLock::new(Default::default);
    LOCKS.lock().unwrap_or_else(|e| e.into_inner()).entry(dest.to_path_buf()).or_default().clone()
}

/// A finished download that is no longer the file the source publishes: its published or
/// listed MD5 has changed. For the downloads shared by several databases (see
/// `Store::download_dest`), which may wait for days until the last of them is installed
/// while ClinVar publishes a new edition every week. Without an MD5, or when the server
/// does not answer, it counts as current.
pub async fn outdated(c: &reqwest::Client, path: &Path, md5: &Md5) -> bool {
    let expected = match md5 {
        Md5::Url(u) => match async { c.get(*u).send().await?.error_for_status()?.text().await }.await {
            Ok(t) => match md5_in(&t) {
                Some(m) => m,
                None => return false,
            },
            Err(_) => return false,
        },
        Md5::Known(m) => m.to_ascii_lowercase(),
        Md5::None => return false,
    };
    let p = path.to_path_buf();
    match tokio::task::spawn_blocking(move || md5_of(&p)).await {
        Ok(Ok(got)) => !expected.is_empty() && got != expected,
        _ => false,
    }
}

/// Check downloads finished in an earlier run before they are used: those without a
/// published `.md5` are decompressed whole, and compared with the MD5 of the index when
/// it is known (it may not have been when they were downloaded); those with one passed it
/// before they got their name. Runs a few files at once; each BGZF file already uses every
/// core. Returns the index and the reason of each damaged one; deleting it is up to the
/// caller.
pub async fn damaged(files: &[(PathBuf, &str, Md5)]) -> Vec<(usize, String)> {
    let gate = std::sync::Arc::new(tokio::sync::Semaphore::new(4));
    let mut tasks = Vec::new();
    for (n, (path, url, md5)) in files.iter().enumerate() {
        if matches!(md5, Md5::Url(_)) || !path.exists() {
            continue;
        }
        let gate = gate.clone();
        let (path, url, md5) = (path.clone(), url.to_string(), md5.clone());
        let task = tokio::spawn(async move {
            let _permit = gate.acquire_owned().await;
            if let Md5::Known(expected) = md5 {
                let p2 = path.clone();
                let got = tokio::task::spawn_blocking(move || md5_of(&p2)).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
                if got != expected.to_ascii_lowercase() {
                    return Err("MD5 does not match".to_string());
                }
            }
            check_blocking(path, url).await
        });
        tasks.push((n, task));
    }
    let mut bad = Vec::new();
    for (n, t) in tasks {
        match t.await {
            Ok(Ok(())) => {}
            Ok(Err(why)) => bad.push((n, why)),
            Err(e) => bad.push((n, e.to_string())),
        }
    }
    bad
}

/// The MD5 a `.md5` file gives (its first word, 32 hexadecimal digits), in lower case.
fn md5_in(text: &str) -> Option<String> {
    let w = text.split_whitespace().next()?;
    (w.len() == 32 && w.bytes().all(|b| b.is_ascii_hexdigit())).then(|| w.to_ascii_lowercase())
}

async fn check_blocking(path: PathBuf, url: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || crate::integrity::check(&path, &url)).await.unwrap_or_else(|e| Err(e.to_string()))
}

async fn discard(part: &Path, info: &Path) {
    let _ = tokio::fs::remove_file(part).await;
    let _ = tokio::fs::remove_file(info).await;
}

/// Bring `part` up to the whole file.
async fn receive(
    c: &reqwest::Client,
    url: &str,
    part: &Path,
    info: &Path,
    on_progress: &mut impl FnMut(Progress),
    cancelled: &impl Fn() -> bool,
) -> Result<(), DownloadError> {
    // A second round, from zero, when what is on disk cannot be continued.
    for _ in 0..2 {
        let have = tokio::fs::metadata(part).await.map(|m| m.len()).unwrap_or(0);
        // No compression on the way: the bytes must be those of the file, so that a
        // range of them continues the `.part`.
        let mut req = c.get(url).header(header::ACCEPT_ENCODING, "identity");
        if have > 0 {
            req = req.header(header::RANGE, format!("bytes={have}-"));
            if let Ok(v) = tokio::fs::read_to_string(info).await
                && !v.trim().is_empty()
            {
                req = req.header(header::IF_RANGE, v.trim());
            }
        }
        let resp = req.send().await?;
        let status = resp.status().as_u16();
        let (start, total) = match status {
            200 => (0, resp.content_length()),
            206 => match content_range(resp.headers()) {
                Some(ContentRange { start, total }) if start == have && have > 0 => (have, total),
                // Another range than the one asked for: not trusted, start again.
                _ => {
                    discard(part, info).await;
                    continue;
                }
            },
            416 => {
                // Nothing left to send: finished if the server's size is what is on disk
                // (the checks follow); otherwise the `.part` is longer than the file.
                let total = content_range(resp.headers()).and_then(|r| r.total);
                if have > 0 && total == Some(have) {
                    return Ok(());
                }
                discard(part, info).await;
                continue;
            }
            _ => return Err(DownloadError::Status(status)),
        };
        if start == 0 {
            // Remember which file this is, for `If-Range` when resuming.
            match validator(resp.headers()) {
                Some(v) => tokio::fs::write(info, v).await?,
                None => {
                    let _ = tokio::fs::remove_file(info).await;
                }
            }
        }
        return write_body(resp, part, start, total, on_progress, cancelled).await;
    }
    Err(DownloadError::Corrupt("the server does not resume this file consistently".into()))
}

/// Write the body at `start`, and leave it on the disk whatever happens.
async fn write_body(
    resp: reqwest::Response,
    part: &Path,
    start: u64,
    total: Option<u64>,
    on_progress: &mut impl FnMut(Progress),
    cancelled: &impl Fn() -> bool,
) -> Result<(), DownloadError> {
    let mut file = open_for_writing(part, start == 0).await?;
    if start > 0 {
        let len = file.metadata().await?.len();
        if len != start {
            return Err(DownloadError::Io(std::io::Error::other(format!(
                "the partial file changed while resuming ({len} bytes instead of {start})"
            ))));
        }
        file.seek(std::io::SeekFrom::Start(start)).await?;
    }
    let mut w = tokio::io::BufWriter::with_capacity(1 << 20, file);
    let mut done = start;
    let received = async {
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            if cancelled() {
                return Err(DownloadError::Cancelled);
            }
            let chunk = chunk?;
            w.write_all(&chunk).await?;
            done += chunk.len() as u64;
            on_progress(Progress { done, total });
        }
        Ok(())
    }
    .await;
    // Also after a cut or a cancel: wait for every write in flight, put it on the disk
    // and close the file, so that the next attempt measures what is really there.
    let saved = async {
        w.flush().await?;
        let file = w.into_inner();
        file.sync_all().await
    }
    .await;
    received?;
    saved?;
    if let Some(expected) = total
        && done != expected
    {
        if done > expected {
            let _ = tokio::fs::remove_file(part).await;
        }
        return Err(DownloadError::Size { got: done, expected });
    }
    Ok(())
}

async fn open_for_writing(part: &Path, fresh: bool) -> std::io::Result<tokio::fs::File> {
    let mut o = tokio::fs::OpenOptions::new();
    o.write(true).create(true).truncate(fresh);
    // One writer only: a second download of the same file (the app and the background
    // tool at once) fails here instead of mixing its bytes in. Readers are allowed.
    #[cfg(windows)]
    o.share_mode(0x1);
    o.open(part).await
}

struct ContentRange {
    start: u64,
    total: Option<u64>,
}

/// `Content-Range: bytes 500-999/1000` or `bytes */1000`.
fn content_range(h: &header::HeaderMap) -> Option<ContentRange> {
    let v = h.get(header::CONTENT_RANGE)?.to_str().ok()?.trim();
    let v = v.strip_prefix("bytes")?.trim_start();
    let (range, total) = v.split_once('/')?;
    let total = total.trim().parse().ok();
    if range.trim() == "*" {
        return Some(ContentRange { start: u64::MAX, total });
    }
    let (a, b) = range.split_once('-')?;
    let start: u64 = a.trim().parse().ok()?;
    let end: u64 = b.trim().parse().ok()?;
    (end >= start).then_some(ContentRange { start, total })
}

/// A strong ETag, or else the date: what `If-Range` accepts.
fn validator(h: &header::HeaderMap) -> Option<String> {
    let get = |k: header::HeaderName| h.get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
    get(header::ETAG).filter(|e| !e.starts_with("W/")).or_else(|| get(header::LAST_MODIFIED))
}

fn md5_of(p: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut h = Md5Hasher::new();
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
        assert_eq!(text_file_version("14.06.0\n"), "14.06.0");
        assert_eq!(
            text_file_version("# file: release_version.txt\n# date: 2026-10-14\n# version: IPD-IMGT/HLA 3.66.0\n# author: IPD Team\n"),
            "3.66.0"
        );
        assert_eq!(
            date_in_md5_line("a4971520f2c31e7b15cdffa06ec6c2ac  /x/vcf_GRCh37/clinvar_20261108.vcf.gz").as_deref(),
            Some("2026-11-08")
        );
        assert_eq!(http_date_to_iso("Mon, 09 Nov 2026 15:02:07 GMT"), "2026-11-09");
        let tsv = "# docId\tlastUpdated\tgene\nAC1\tThu, 04 Apr 2019 16:27:31 -0000\tA\nAC2\tTue, 10 Nov 2026 08:00:00 -0000\tB\nAC3\t\tC\n";
        assert_eq!(newest_in_column(tsv, "lastUpdated").as_deref(), Some("2026-11-10"));
        assert_eq!(newest_in_column("<html>error</html>", "lastUpdated"), None);
        assert!(DownloadError::Status(429).rate_limited() && !DownloadError::Status(429).retryable());
        assert!(DownloadError::Status(503).retryable());
    }

    #[test]
    fn versions_from_content_and_github() {
        let xml = "<summaries><a><published>2020-09-08</published></a><b><published>2026-11-16</published></b>\
                   <c><published>2025-01-31</published><reviewed>2027-01</reviewed></c><published>soon</published></summaries>";
        assert_eq!(newest_xml_date(xml, "published").as_deref(), Some("2026-11-16"));
        assert_eq!(newest_xml_date(xml, "reviewed").as_deref(), Some("2027-01"));
        assert_eq!(newest_xml_date("<x/>", "published"), None);
        let gh = r#"[{"sha":"b8a74c1fa917adb47ff09b323dce72f940bb7a07","commit":{"committer":{"date":"2026-02-16T17:26:46Z"}}}]"#;
        assert_eq!(github_commit_version(gh).as_deref(), Some("2026-02-16 (b8a74c1)"));
        assert_eq!(github_commit_version("[]"), None);
        assert_eq!(github_commit_version(r#"{"message":"API rate limit exceeded"}"#), None);
    }

    #[test]
    fn page_versions() {
        let m = "Content current as of";
        let fda = "<h2 class=\"x\">Content current as of:</h2>\n<p><time datetime=\"2026-09-10T02:52:00Z\">09/10/2026</time>\n</p>";
        assert_eq!(page_version(fda, m), "2026-09-10");
        assert_eq!(page_version("<h2>Content current as of:</h2><p>09/10/2026</p>", m), "2026-09-10");
        // Without the date, the tables: the same tables give the same version.
        let a = page_version("<p>menu 1</p><table><tr><td>a</td></tr></table>", m);
        assert!(a.starts_with("tables-"));
        assert_eq!(a, page_version("<p>menu 2</p><table><tr><td>a</td></tr></table>", m));
        assert_ne!(a, page_version("<table><tr><td>b</td></tr></table>", m));
        // A date far from the marker is not the page's.
        let far = format!("Content current as of: {} 09/10/2026", "x".repeat(700));
        assert!(page_version(&far, m).starts_with("tables-"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn page_read_again_when_the_server_hangs() {
        let page = b"<h2>Content current as of:</h2><p><time datetime=\"2026-09-10T02:52:00Z\">09/10/2026</time></p>".to_vec();
        let srv = serve(page, vec![Act::Hang]);
        let text = page_text(&client(), &srv.url, std::time::Duration::from_secs(1)).await.unwrap();
        assert_eq!(page_version(&text, "Content current as of"), "2026-09-10");
        // Every attempt hangs: a network error, not a wait without end.
        let srv = serve(vec![], vec![Act::Hang; PAGE_TRIES]);
        let e = page_text(&client(), &srv.url, std::time::Duration::from_secs(1)).await.unwrap_err();
        assert!(matches!(e, DownloadError::Net(_)) && e.retryable(), "{e}");
    }

    use crate::testserver::{noise, serve, Act};
    use std::io::Write;

    fn gz(data: &[u8]) -> Vec<u8> {
        let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        e.write_all(data).unwrap();
        e.finish().unwrap()
    }

    /// Download as the callers do: again while the error is worth another attempt.
    async fn get(url: &str, dest: &Path) -> Result<usize, DownloadError> {
        let c = client();
        let mut tries = 0;
        loop {
            tries += 1;
            match fetch_url(&c, url, &Md5::None, dest, |_| {}, || false).await {
                Ok(()) => return Ok(tries),
                Err(e) if e.retryable() && tries < 8 => {}
                Err(e) => return Err(e),
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn resumes_after_cuts() {
        let data = gz(&noise(3_000_000, 1));
        for plan in [
            vec![Act::Cut(1)],
            vec![Act::Cut(16_384)],
            vec![Act::Cut(1_300_001), Act::Cut(5), Act::Cut(777_777)],
            // A server that ignores the range sends the whole file again.
            vec![Act::Cut(2_000_000), Act::IgnoreRange],
        ] {
            let srv = serve(data.clone(), plan.clone());
            let dir = tempfile::tempdir().unwrap();
            let dest = dir.path().join("x.download");
            let tries = get(&srv.url, &dest).await.unwrap();
            assert_eq!(std::fs::read(&dest).unwrap(), data, "{plan:?}");
            let cuts = plan.iter().filter(|a| matches!(a, Act::Cut(_))).count();
            assert_eq!(tries, cuts + 1);
            assert!(!dest.with_extension("part").exists() && !dest.with_extension("partinfo").exists());
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn another_range_starts_again() {
        let data = gz(&noise(3_000_000, 2));
        let srv = serve(data.clone(), vec![Act::Cut(2_000_000), Act::StartEarlier(1000)]);
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x.download");
        get(&srv.url, &dest).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        // Asked from 2 000 000, got another range, asked for everything.
        assert_eq!(*srv.asked.lock().unwrap(), vec![None, Some(2_000_000), None]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn leftover_part_complete_or_too_long() {
        let data = gz(&noise(500_000, 3));
        // Complete but not yet renamed: 416, checked, kept, nothing downloaded again.
        let srv = serve(data.clone(), vec![]);
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x.download");
        std::fs::write(dest.with_extension("part"), &data).unwrap();
        get(&srv.url, &dest).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        assert_eq!(*srv.asked.lock().unwrap(), vec![Some(data.len() as u64)]);
        // Longer than the file: thrown away and downloaded from zero.
        let srv = serve(data.clone(), vec![]);
        let dest = dir.path().join("y.download");
        let mut long = data.clone();
        long.extend_from_slice(&data[..1000]);
        std::fs::write(dest.with_extension("part"), &long).unwrap();
        get(&srv.url, &dest).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        assert_eq!(*srv.asked.lock().unwrap(), vec![Some(long.len() as u64), None]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn file_changed_on_the_server() {
        let old = gz(&noise(2_000_000, 4));
        let new = gz(&noise(2_000_000, 5));
        let srv = serve(old, vec![Act::Cut(1_000_000)]);
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x.download");
        let c = client();
        assert!(fetch_url(&c, &srv.url, &Md5::None, &dest, |_| {}, || false).await.is_err());
        assert_eq!(std::fs::read_to_string(dest.with_extension("partinfo")).unwrap(), "\"v1\"");
        // A new version appears before the resume: If-Range makes the server send it whole.
        *srv.data.lock().unwrap() = new.clone();
        *srv.etag.lock().unwrap() = "\"v2\"".into();
        get(&srv.url, &dest).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), new);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn damaged_download_is_deleted_and_fetched_again() {
        let good = gz(&noise(1_000_000, 6));
        let mut bad = good.clone();
        bad[600_000] ^= 0x20;
        let srv = serve(bad, vec![]);
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x.download");
        let c = client();
        let e = fetch_url(&c, &srv.url, &Md5::None, &dest, |_| {}, || false).await.unwrap_err();
        assert!(matches!(e, DownloadError::Corrupt(_)) && e.retryable(), "{e}");
        assert!(!dest.exists() && !dest.with_extension("part").exists());
        // The next attempt starts from zero and gets the good file.
        *srv.data.lock().unwrap() = good.clone();
        get(&srv.url, &dest).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), good);
        assert_eq!(*srv.asked.lock().unwrap(), vec![None, None]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn md5_from_the_index() {
        let data = gz(&noise(400_000, 8));
        let dir = tempfile::tempdir().unwrap();
        let c = client();
        // The listed MD5 (any case) and a whole file: kept.
        let srv = serve(data.clone(), vec![]);
        std::fs::write(dir.path().join("x.bin"), &data).unwrap();
        let right = md5_of(&dir.path().join("x.bin")).unwrap().to_uppercase();
        let dest = dir.path().join("a.download");
        fetch_url(&c, &srv.url, &Md5::Known(right), &dest, |_| {}, || false).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        // A whole compressed file that is not the one listed: deleted, worth another try.
        let srv = serve(data.clone(), vec![]);
        let dest = dir.path().join("b.download");
        let e = fetch_url(&c, &srv.url, &Md5::Known("0123456789abcdef0123456789abcdef".into()), &dest, |_| {}, || false).await.unwrap_err();
        assert!(matches!(e, DownloadError::Checksum) && e.retryable());
        assert!(!dest.exists() && !dest.with_extension("part").exists());
    }

    /// A `.md5` answered with a web page: no MD5 to compare with, the file is checked by
    /// decompressing it (it used to be deleted as damaged and downloaded again without end).
    #[tokio::test(flavor = "multi_thread")]
    async fn md5_file_that_is_a_page() {
        let data = gz(&noise(300_000, 10));
        let srv = serve(data.clone(), vec![]);
        let page = serve(b"<!DOCTYPE html><html><body>Moved</body></html>".to_vec(), vec![]);
        let md5 = Md5::Url(Box::leak(page.url.clone().into_boxed_str()));
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x.download");
        let c = client();
        fetch_url(&c, &srv.url, &md5, &dest, |_| {}, || false).await.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        assert!(!outdated(&c, &dest, &md5).await);
        // A damaged file is still found out.
        let mut bad = data.clone();
        bad[150_000] ^= 0x20;
        *srv.data.lock().unwrap() = bad;
        let dest = dir.path().join("y.download");
        assert!(matches!(fetch_url(&c, &srv.url, &md5, &dest, |_| {}, || false).await, Err(DownloadError::Corrupt(_))));
        assert_eq!(md5_in("D41D8CD98F00B204E9800998ECF8427E  file.gz\n").as_deref(), Some("d41d8cd98f00b204e9800998ecf8427e"));
        assert_eq!(md5_in("<html>"), None);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn finished_parts_are_checked() {
        let dir = tempfile::tempdir().unwrap();
        let good = gz(&noise(300_000, 7));
        let mut bad = good.clone();
        bad[100_000] ^= 1;
        let (a, b, c) = (dir.path().join("a.0.download"), dir.path().join("a.1.download"), dir.path().join("a.2.download"));
        std::fs::write(&a, &good).unwrap();
        std::fs::write(&b, &bad).unwrap();
        std::fs::write(&c, &bad).unwrap();
        let d = dir.path().join("a.4.download");
        std::fs::write(&d, &good).unwrap();
        let good_md5 = md5_of(&a).unwrap().to_uppercase();
        let files = vec![
            (a.clone(), "https://x/chr1.vcf.gz", Md5::None),
            (b, "https://x/chr2.vcf.gz", Md5::None),
            // With a published MD5: checked before it got its name.
            (c, "https://x/chr3.vcf.gz", Md5::Url("https://x/chr3.vcf.gz.md5")),
            (dir.path().join("missing"), "https://x/chr4.vcf.gz", Md5::None),
            // Whole (CRC) but not the file the index lists.
            (d, "https://x/chr5.vcf.gz", Md5::Known("00000000000000000000000000000000".into())),
            (a, "https://x/chr1.vcf.gz", Md5::Known(good_md5)),
        ];
        let bad: Vec<usize> = damaged(&files).await.into_iter().map(|(n, _)| n).collect();
        assert_eq!(bad, vec![1, 4]);
    }

    /// Both ClinVar databases installed at once: the GRCh38 VCF (second file of one, first of
    /// the other) is asked for once, and stays until the second database is installed.
    #[tokio::test(flavor = "multi_thread")]
    async fn shared_file_downloaded_once() {
        let data = gz(&noise(2_000_000, 9));
        let srv = serve(data.clone(), vec![]);
        let dir = tempfile::tempdir().unwrap();
        let store = crate::Store::new(dir.path()).unwrap();
        let (a, b) = (crate::catalog::source("clinvar_grch37").unwrap(), crate::catalog::source("clinvar_grch38").unwrap());
        let files = |s: &crate::Source| crate::catalog::files_of(s).iter().map(|_| (srv.url.clone(), Md5::None)).collect::<Vec<_>>();
        let c = client();
        let (da, _) = prepare(&c, &store, a, &files(a)).await.unwrap();
        let (db, _) = prepare(&c, &store, b, &files(b)).await.unwrap();
        assert_eq!(da[1], db[0]);
        assert_ne!(da[2], db[2], "each chain is its own file");
        let (ra, rb) = tokio::join!(
            fetch_url(&c, &srv.url, &Md5::None, &da[1], |_| {}, || false),
            fetch_url(&c, &srv.url, &Md5::None, &db[0], |_| {}, || false)
        );
        ra.unwrap();
        rb.unwrap();
        assert_eq!(*srv.asked.lock().unwrap(), vec![None]);
        assert_eq!(std::fs::read(&db[0]).unwrap(), data);
        // A later run finds it finished and keeps it (no MD5 to compare with).
        let (again, deleted) = prepare(&c, &store, b, &files(b)).await.unwrap();
        assert!(again[0].exists() && deleted.is_empty());
        // The first database installed leaves it for the other; the second one deletes it.
        store.release_shared(a);
        assert!(db[0].exists());
        store.release_shared(b);
        assert!(!db[0].exists());
    }

    /// The first download of a shared file is cut: the one waiting resumes it.
    #[tokio::test(flavor = "multi_thread")]
    async fn shared_file_resumed_by_the_other() {
        let data = gz(&noise(2_000_000, 10));
        let srv = serve(data.clone(), vec![Act::Cut(700_000)]);
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("shared-x.download");
        let c = client();
        let (first, second) = tokio::join!(
            fetch_url(&c, &srv.url, &Md5::None, &dest, |_| {}, || false),
            fetch_url(&c, &srv.url, &Md5::None, &dest, |_| {}, || false)
        );
        assert!(first.is_err() && first.unwrap_err().retryable());
        second.unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        assert_eq!(*srv.asked.lock().unwrap(), vec![None, Some(700_000)]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn shared_file_of_an_earlier_edition() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.download");
        std::fs::write(&p, b"old edition").unwrap();
        let md5 = md5_of(&p).unwrap();
        let c = client();
        let published = |text: String| Md5::Url(Box::leak(serve(text.into_bytes(), vec![]).url.into_boxed_str()));
        assert!(!outdated(&c, &p, &published(format!("{md5}  /pub/clinvar/clinvar_20261108.vcf.gz\n"))).await);
        assert!(outdated(&c, &p, &published("0123456789abcdef0123456789abcdef  /pub/clinvar/clinvar_20261115.vcf.gz\n".into())).await);
        assert!(!outdated(&c, &p, &Md5::None).await);
    }

    #[cfg(windows)]
    #[tokio::test(flavor = "multi_thread")]
    async fn one_writer_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.part");
        let first = open_for_writing(&p, true).await.unwrap();
        assert!(open_for_writing(&p, false).await.is_err());
        // Reading (the size, a check) is still possible.
        assert!(std::fs::metadata(&p).is_ok());
        drop(first);
        assert!(open_for_writing(&p, false).await.is_ok());
    }

    #[test]
    fn dataverse_file_list() {
        let v: serde_json::Value = serde_json::from_str(
            r#"[{"dataFile":{"id":11,"filename":"v66.p1_1240K.aadr.PUB.anno","md5":"AA"}},
                {"dataFile":{"id":12,"filename":"v66.p1_HO.aadr.PUB.anno","md5":"bb"}},
                {"dataFile":{"id":13,"filename":"v66.p1_1240K.aadr.patch.PUB.geno","md5":"cc"}}]"#,
        )
        .unwrap();
        let (label, files) = parse_dataverse(v.as_array().unwrap(), &[("_1240K.aadr.PUB.anno", ""), ("_1240K.aadr.patch.PUB.geno", "")]).unwrap();
        assert_eq!(label, "v66.p1");
        assert_eq!(files, vec![(format!("{DATAVERSE_API}/access/datafile/11"), "aa".to_string()), (format!("{DATAVERSE_API}/access/datafile/13"), "cc".to_string())]);
        assert!(parse_dataverse(v.as_array().unwrap(), &[("_1240K.aadr.patch.PUB.ind", "")]).is_none());
        // The Human Origins set, not its "compatibility" subset listed before it.
        let v: serde_json::Value = serde_json::from_str(
            r#"[{"dataFile":{"id":21,"filename":"v66.p1_compatibility_HO.aadr.patch.PUB.snp","md5":"x"}},
                {"dataFile":{"id":22,"filename":"v66.p1_HO.aadr.patch.PUB.snp","md5":"y"}}]"#,
        )
        .unwrap();
        let (label, files) = parse_dataverse(v.as_array().unwrap(), &[("_HO.aadr.patch.PUB.snp", "")]).unwrap();
        assert_eq!(label, "v66.p1");
        assert_eq!(files[0].1, "y");
    }

    #[test]
    fn content_ranges() {
        let mut h = header::HeaderMap::new();
        h.insert(header::CONTENT_RANGE, "bytes 500000000-946995711/946995712".parse().unwrap());
        let r = content_range(&h).unwrap();
        assert_eq!((r.start, r.total), (500_000_000, Some(946_995_712)));
        h.insert(header::CONTENT_RANGE, "bytes */946995712".parse().unwrap());
        assert_eq!(content_range(&h).unwrap().total, Some(946_995_712));
        h.insert(header::CONTENT_RANGE, "bytes 5-9/*".parse().unwrap());
        assert_eq!(content_range(&h).unwrap().total, None);
        h.insert(header::CONTENT_RANGE, "bytes 9-5/10".parse().unwrap());
        assert!(content_range(&h).is_none());
    }
}
