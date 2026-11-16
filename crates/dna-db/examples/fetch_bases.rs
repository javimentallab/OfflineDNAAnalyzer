//! Development tool: download and process databases in the background, independently of
//! the app, into the same data folder (and each database's own folder). Resumes partial
//! downloads. Writes one line of progress per database to `<data>/downloads/<id>.progress`
//! and a log to `<data>/downloads/fetch.log`. To stop one, create `<id>.stop` in the same
//! folder as its progress file.
//!
//! fetch_bases <data dir> <id> [id...]

use dna_db::{catalog, download, import, Store};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn log(store: &Store, msg: &str) {
    let p = store.root().join("downloads").join("fetch.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "{t} {msg}");
    }
}

fn progress_path(store: &Store, id: &str) -> PathBuf {
    store.root().join("downloads").join(format!("{id}.progress"))
}

fn set_progress(store: &Store, id: &str, text: &str) {
    let _ = std::fs::write(progress_path(store, id), text);
}

async fn run(store: Store, id: String) {
    let Some(src) = catalog::source(&id) else {
        log(&store, &format!("{id}: unknown database"));
        return;
    };
    if store.is_current(&id) {
        log(&store, &format!("{id}: already installed"));
        set_progress(&store, &id, "installed");
        return;
    }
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
    let urls: Vec<(&str, Option<&str>)> =
        if src.parts.is_empty() { vec![(src.url, src.md5_url)] } else { src.parts.iter().map(|u| (*u, None)).collect() };
    let total = src.approx_download_mb as u64 * 1_000_000;
    let mut dests = Vec::new();
    let mut finished = 0u64;
    for (n, (url, md5)) in urls.iter().enumerate() {
        let dest = if src.parts.is_empty() { store.download_path(&id) } else { store.download_part_path(&id, n) };
        dests.push(dest.clone());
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
                *md5,
                &dest,
                |p| {
                    if last.elapsed().as_secs() >= 2 {
                        last = std::time::Instant::now();
                        let done = finished + p.done;
                        set_progress(
                            &store,
                            &id,
                            &format!("download {:.2} GB of ~{:.1} GB (part {} of {})", done as f64 / 1e9, total as f64 / 1e9, n + 1, urls.len()),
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
                    set_progress(&store, &id, "stopped");
                    return;
                }
                Err(e) => {
                    attempts += 1;
                    log(&store, &format!("{id}: part {n} failed ({e}), attempt {attempts}"));
                    if attempts >= 20 {
                        set_progress(&store, &id, &format!("error: {e}"));
                        return;
                    }
                    // Network hiccup: wait and resume from where it was.
                    tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                }
            }
        }
        finished += std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
        log(&store, &format!("{id}: part {} of {} downloaded", n + 1, urls.len()));
    }
    set_progress(&store, &id, "processing");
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
            &mut |n| set_progress(&store2, &id2, &format!("processing ({n})")),
            &|| stop3.load(Ordering::Relaxed) || stop_file.exists(),
        )
    })
    .await;
    match r {
        Ok(Ok(info)) => {
            log(&store, &format!("{id}: installed, {} rows, {} MB", info.rows, info.disk_bytes / 1_000_000));
            set_progress(&store, &id, "installed");
        }
        Ok(Err(e)) => {
            log(&store, &format!("{id}: processing failed: {e}"));
            set_progress(&store, &id, &format!("error: {e}"));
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
