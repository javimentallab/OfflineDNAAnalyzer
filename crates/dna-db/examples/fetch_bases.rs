//! Development tool: download and process databases in the background, independently of
//! the app, into the same data folder (and each database's own folder). Resumes partial
//! downloads, and checks every part before processing (see `download::fetch_url`); parts
//! finished in an earlier run are checked again at the start. Writes one line of progress
//! per database to `<data>/downloads/<id>.progress` and a log to
//! `<data>/downloads/fetch.log`. To stop one, create `<id>.stop` in the same folder as its
//! progress file.
//!
//! fetch_bases <data dir> <id> [id...]

use dna_db::store::Background;
use dna_db::{catalog, download, import, Store};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn log(store: &Store, msg: &str) {
    let p = store.root().join("downloads").join("fetch.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "{t} {msg}");
    }
}

fn phase(store: &Store, id: &str, phase: &str, error: Option<String>) {
    let mut b = store.background(id).unwrap_or_default();
    b.phase = phase.into();
    b.error = error;
    store.set_background(id, &b);
}

async fn run(store: Store, id: String) {
    let Some(src) = catalog::source(&id) else {
        log(&store, &format!("{id}: unknown database"));
        return;
    };
    if store.is_current(&id) {
        log(&store, &format!("{id}: already installed"));
        phase(&store, &id, "installed", None);
        return;
    }
    let _ = std::fs::remove_file(store.root().join("downloads").join(format!("{id}.stop")));
    let stop_file = store.root().join("downloads").join(format!("{id}.stop"));
    let stop = Arc::new(AtomicBool::new(false));
    let c = download::client();
    let version = match download::latest_version(&c, src).await {
        Ok(v) => v,
        Err(e) => {
            log(&store, &format!("{id}: version check failed: {e}"));
            "unknown".into()
        }
    };
    // Each file with its MD5 when it is known (published next to it, or in the 1000
    // Genomes index); without it, compressed files are checked by decompressing them.
    let (urls, no_index) = download::files(&c, src).await;
    if let Some(why) = no_index {
        log(&store, &format!("{id}: no MD5 from the index ({why}), checking by decompressing only"));
    }
    let with_md5 = urls.iter().filter(|(_, m)| matches!(m, download::Md5::Known(_))).count();
    if with_md5 > 0 {
        log(&store, &format!("{id}: MD5 of {with_md5} of {} files known (1000 Genomes index or Dataverse)", urls.len()));
    }
    let total = src.approx_download_mb as u64 * 1_000_000;
    // Parts finished in an earlier run: a damaged one is downloaded again. A file another
    // database also needs (the ClinVar VCFs) is downloaded once for both.
    phase(&store, &id, "download", None);
    let dests = match download::prepare(&c, &store, src, &urls).await {
        Ok((dests, deleted)) => {
            for (n, why) in deleted {
                log(&store, &format!("{id}: part {} of {} was not usable ({why}), downloading it again", n + 1, urls.len()));
            }
            dests
        }
        Err(e) => {
            log(&store, &format!("{id}: {e}"));
            phase(&store, &id, "error", Some(e.to_string()));
            return;
        }
    };
    let mut finished = 0u64;
    for (n, (url, md5)) in urls.iter().enumerate() {
        let dest = dests[n].clone();
        if dest.exists() {
            finished += std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
            continue;
        }
        let mut attempts = 0;
        loop {
            let mut last = std::time::Instant::now();
            let stop2 = stop.clone();
            let sf = stop_file.clone();
            let r = download::fetch_url(
                &c,
                url,
                md5,
                &dest,
                |p| {
                    if last.elapsed().as_secs() >= 2 {
                        last = std::time::Instant::now();
                        let total = if urls.len() == 1 { p.total.unwrap_or(total) } else { total };
                        store.set_background(
                            &id,
                            &Background {
                                phase: "download".into(),
                                done: finished + p.done,
                                total,
                                part: n as u32 + 1,
                                parts: urls.len() as u32,
                                ..Default::default()
                            },
                        );
                    }
                },
                move || {
                    if sf.exists() {
                        stop2.store(true, Ordering::Relaxed);
                    }
                    stop2.load(Ordering::Relaxed)
                },
            )
            .await;
            match r {
                Ok(()) => break,
                Err(download::DownloadError::Cancelled) => {
                    log(&store, &format!("{id}: stopped"));
                    phase(&store, &id, "stopped", None);
                    return;
                }
                Err(e) => {
                    attempts += 1;
                    log(&store, &format!("{id}: part {n} failed ({e}), attempt {attempts}"));
                    // Too many downloads from this address (GenCC allows about 20 a day):
                    // trying again only uses up the rest.
                    if attempts >= 20 || e.rate_limited() {
                        phase(&store, &id, "error", Some(e.to_string()));
                        return;
                    }
                    // A damaged file was deleted: again from zero at once. A network
                    // hiccup: wait and resume from where it was.
                    if !matches!(e, download::DownloadError::Corrupt(_) | download::DownloadError::Checksum) {
                        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                    }
                }
            }
        }
        finished += std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
        log(&store, &format!("{id}: part {} of {} downloaded and checked", n + 1, urls.len()));
    }
    phase(&store, &id, "processing", None);
    log(&store, &format!("{id}: processing"));
    let store2 = store.clone();
    let id2 = id.clone();
    let stop3 = stop.clone();
    let r = tokio::task::spawn_blocking(move || {
        import::import(
            &store2,
            src,
            &dests,
            &version,
            &mut |n| {
                let mut b = store2.background(&id2).unwrap_or_default();
                b.phase = "processing".into();
                b.done = n;
                b.total = 0;
                store2.set_background(&id2, &b);
            },
            &|| stop3.load(Ordering::Relaxed) || stop_file.exists(),
        )
    })
    .await;
    match r {
        Ok(Ok(info)) => {
            log(&store, &format!("{id}: installed, {} rows, {} MB", info.rows, info.disk_bytes / 1_000_000));
            phase(&store, &id, "installed", None);
        }
        Ok(Err(e)) => {
            log(&store, &format!("{id}: processing failed: {e}"));
            phase(&store, &id, "error", Some(e.to_string()));
        }
        Err(e) => log(&store, &format!("{id}: task failed: {e}")),
    }
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = Store::new(&a[1]).expect("data folder");
    log(&store, &format!("start: {}", a[2..].join(", ")));
    let tasks: Vec<_> = a[2..].iter().map(|id| tokio::spawn(run(store.clone(), id.clone()))).collect();
    for t in tasks {
        let _ = t.await;
    }
    log(&store, "all done");
}
