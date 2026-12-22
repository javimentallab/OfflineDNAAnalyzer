//! Desktop application. The window has no network access; this Rust side downloads the
//! public databases (and checks for newer versions) and does everything else offline.

use dna_core::{Genome, Summary};
use dna_db::{download, import, Store};
use dna_health::HealthReport;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

mod vault;
mod repeats;
mod seq;
mod family;
mod localize;

/// The notice at first launch: 1 = «Understood»; 2 = «I accept» the terms of use and the
/// privacy policy (third version of the legal texts, approved by the jurist on 21-dic-2026).
/// Raising it shows the notice again to whoever accepted an older one.
const NOTICE_VERSION: u32 = 2;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// Interface language; empty = follow the system.
    language: String,
    /// Where the databases are stored; empty = default folder.
    data_dir: String,
    /// The user accepted the notice (not a diagnosis, limited liability). Kept for older versions.
    notice_accepted: bool,
    /// The version of the notice the user accepted (see NOTICE_VERSION).
    notice_version: u32,
    /// Look for newer database versions when the program opens.
    check_updates_on_start: bool,
    /// Keep the open file and its analysis on disk until another file is opened.
    keep_analysis: bool,
    /// The person chose to keep it without a password (see vault.rs).
    keep_unencrypted: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { language: String::new(), data_dir: String::new(), notice_accepted: false, notice_version: 0, check_updates_on_start: true, keep_analysis: false, keep_unencrypted: false }
    }
}

struct AppState {
    settings_path: PathBuf,
    default_data_dir: PathBuf,
    settings: Mutex<Settings>,
    store: Mutex<Store>,
    genome: Mutex<Option<Arc<Genome>>>,
    /// The open file with the deduced positions added, once imputed, shared by every
    /// section; with the versions of the databases that chose the positions it keeps.
    imputed: Mutex<Option<(String, Arc<Genome>)>>,
    /// That one without the genotypes deduced as the reference (see `imputed_found`), and
    /// the imputation it comes from.
    imputed_found: Mutex<Option<(Arc<Genome>, Arc<Genome>)>>,
    /// Goes up with each "Cancel" of the imputation (`cancel_imputation`). Every analysis notes
    /// it before it waits for the imputation; if it changed, that analysis is cancelled too,
    /// instead of starting the imputation again from scratch once the one cancelled stops.
    impute_epoch: Arc<AtomicU64>,
    /// Set by "Cancel" while Ancestry is being analysed (`cancel_ancestry`).
    ancestry_cancel: Arc<AtomicBool>,
    /// Goes up with each "Cancel" of Ancient populations (`cancel_ancient`): an analysis that
    /// started before stops.
    ancient_epoch: Arc<AtomicU64>,
    /// Held while imputing, so analyses started together share one imputation.
    impute_lock: tokio::sync::Mutex<()>,
    file_name: Mutex<Option<String>>,
    jobs: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

/// Errors reach the interface as a code it can translate, plus the technical detail.
#[derive(Debug, Serialize)]
struct UiError {
    code: &'static str,
    detail: String,
}

impl UiError {
    fn new(code: &'static str, detail: impl ToString) -> UiError {
        UiError { code, detail: detail.to_string() }
    }
}

type R<T> = Result<T, UiError>;

impl AppState {
    fn store(&self) -> Store {
        self.store.lock().unwrap().clone()
    }

    /// The saved analysis, next to the settings.
    fn saved_path(&self) -> PathBuf {
        self.settings_path.with_file_name("saved-analysis.json")
    }

    fn forget_saved(&self) {
        let _ = std::fs::remove_file(self.saved_path());
        let _ = std::fs::remove_file(self.encrypted_path());
    }

    fn save_settings(&self) -> R<()> {
        let s = self.settings.lock().unwrap().clone();
        if let Some(parent) = self.settings_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| UiError::new("disk", e))?;
        }
        let json = serde_json::to_vec_pretty(&s).map_err(|e| UiError::new("disk", e))?;
        std::fs::write(&self.settings_path, json).map_err(|e| UiError::new("disk", e))
    }
}

#[derive(Serialize)]
struct SettingsView {
    language: String,
    data_dir: String,
    default_data_dir: String,
    notice_accepted: bool,
    check_updates_on_start: bool,
    keep_analysis: bool,
    version: &'static str,
}

#[tauri::command]
fn get_settings(st: State<AppState>) -> SettingsView {
    let s = st.settings.lock().unwrap().clone();
    SettingsView {
        language: s.language,
        data_dir: st.store().root().display().to_string(),
        default_data_dir: st.default_data_dir.display().to_string(),
        notice_accepted: s.notice_version >= NOTICE_VERSION,
        check_updates_on_start: s.check_updates_on_start,
        keep_analysis: s.keep_analysis,
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
fn set_language(st: State<AppState>, language: String) -> R<()> {
    st.settings.lock().unwrap().language = language;
    st.save_settings()
}

#[tauri::command]
fn accept_notice(st: State<AppState>) -> R<()> {
    let mut s = st.settings.lock().unwrap();
    s.notice_accepted = true;
    s.notice_version = NOTICE_VERSION;
    drop(s);
    st.save_settings()
}

/// Keep the analysis on disk; turning it off deletes what was saved.
#[tauri::command]
fn set_keep_analysis(st: State<AppState>, vault: State<vault::Vault>, enabled: bool) -> R<()> {
    st.settings.lock().unwrap().keep_analysis = enabled;
    if !enabled {
        st.settings.lock().unwrap().keep_unencrypted = false;
        vault.lock();
        st.forget_saved();
    }
    st.save_settings()
}

/// Save the open file and its results, only when the person chose to keep them.
#[tauri::command]
fn save_analysis(st: State<AppState>, vault: State<vault::Vault>, data: serde_json::Value) -> R<()> {
    vault::save(&st, &vault, &data)
}

#[tauri::command]
fn load_analysis(st: State<AppState>, vault: State<vault::Vault>) -> Option<serde_json::Value> {
    vault::load(&st, &vault)
}

#[tauri::command]
fn clear_analysis(st: State<AppState>) {
    st.forget_saved();
}

#[tauri::command]
fn set_check_updates(st: State<AppState>, enabled: bool) -> R<()> {
    st.settings.lock().unwrap().check_updates_on_start = enabled;
    st.save_settings()
}

/// Change the databases folder, moving what is already there.
#[tauri::command]
async fn set_data_dir(st: State<'_, AppState>, path: String) -> R<String> {
    if !st.jobs.lock().unwrap().is_empty() {
        return Err(UiError::new("busy", ""));
    }
    let new_root = if path.is_empty() { st.default_data_dir.clone() } else { PathBuf::from(&path) };
    let old = st.store();
    if old.root() == new_root {
        return Ok(new_root.display().to_string());
    }
    let old_root = old.root().to_path_buf();
    let target = new_root.clone();
    tauri::async_runtime::spawn_blocking(move || move_tree(&old_root, &target))
        .await
        .map_err(|e| UiError::new("disk", e))?
        .map_err(|e| UiError::new("disk", e))?;
    let store = Store::new(&new_root).map_err(|e| UiError::new("disk", e))?;
    *st.store.lock().unwrap() = store;
    st.settings.lock().unwrap().data_dir = if path.is_empty() { String::new() } else { path };
    st.save_settings()?;
    Ok(new_root.display().to_string())
}

fn move_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for sub in ["bases", "downloads"] {
        let (a, b) = (from.join(sub), to.join(sub));
        std::fs::create_dir_all(&b)?;
        if a.exists() {
            for e in std::fs::read_dir(&a)? {
                let e = e?;
                let dest = b.join(e.file_name());
                if std::fs::rename(e.path(), &dest).is_err() {
                    std::fs::copy(e.path(), &dest)?;
                    std::fs::remove_file(e.path())?;
                }
            }
        }
    }
    let m = from.join("manifest.json");
    if m.exists() {
        std::fs::copy(&m, to.join("manifest.json"))?;
        std::fs::remove_file(m)?;
    }
    Ok(())
}

#[derive(Serialize)]
struct Opened {
    file_name: String,
    /// Where it is, to open it again when the analysis is kept.
    path: String,
    summary: Summary,
    /// BAM, CRAM or mitochondrial FASTA: what it covers.
    sequencing: Option<dna_seq::SeqInfo>,
    /// The reference FASTA given for a CRAM.
    reference: Option<String>,
}

/// `reference`: the FASTA a CRAM was made with, when it asks for it.
#[tauri::command]
async fn open_dna(app: AppHandle, st: State<'_, AppState>, sq: State<'_, seq::SeqState>, fam: State<'_, family::FamilyState>, path: String, reference: Option<String>) -> R<Opened> {
    let p = PathBuf::from(&path);
    let (g, sequencing) = match seq::open(&app, &sq, st.store(), &p, reference.as_ref().map(PathBuf::from)).await? {
        Some((g, info)) => (g, Some(info)),
        None => {
            seq::forget(&sq);
            let g = tauri::async_runtime::spawn_blocking(move || Genome::open(&p))
                .await
                .map_err(|e| UiError::new("read", e))?
                .map_err(|e| match e {
                    dna_core::ReadError::UnknownFormat => UiError::new("unknown_format", e),
                    dna_core::ReadError::NoGenotypes => UiError::new("no_genotypes", e),
                    _ => UiError::new("read", e),
                })?;
            (g, None)
        }
    };
    let summary = g.summary();
    let file_name = Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    // Another file: the other people's files were the relatives of the previous one ("Father",
    // "Mother"…), so they go too, as when the file is closed (decided by the author, 9-dic). Only
    // once the new file has been read: a file that fails keeps everything as it was. The kept
    // analysis adds them back after this when the program starts.
    fam.clear();
    *st.genome.lock().unwrap() = Some(Arc::new(g));
    *st.imputed.lock().unwrap() = None;
    *st.imputed_found.lock().unwrap() = None;
    *st.file_name.lock().unwrap() = Some(file_name.clone());
    Ok(Opened { file_name, path, summary, sequencing, reference })
}

/// Forget the file: nothing about it stays in memory.
#[tauri::command]
fn close_dna(st: State<AppState>, sq: State<seq::SeqState>, fam: State<family::FamilyState>) {
    seq::forget(&sq);
    fam.clear();
    st.forget_saved();
    *st.genome.lock().unwrap() = None;
    *st.imputed.lock().unwrap() = None;
    *st.imputed_found.lock().unwrap() = None;
    *st.file_name.lock().unwrap() = None;
}

#[derive(Serialize)]
struct BaseView {
    source: &'static dna_db::Source,
    installed: Option<dna_db::Installed>,
    busy: bool,
    /// Built with the current importer; otherwise it must be processed again.
    current: bool,
    /// Folder that holds it, and whether it is its own (not the default one).
    folder: String,
    own_folder: bool,
    /// Being fetched by the background downloader (development tool).
    background: Option<dna_db::store::Background>,
}

#[tauri::command]
fn list_bases(st: State<AppState>) -> Vec<BaseView> {
    let jobs = st.jobs.lock().unwrap();
    st.store()
        .list()
        .into_iter()
        .map(|(source, installed)| {
            let store = st.store();
            let current = store.is_current(source.id);
            let folder = store.base_dir(source.id).display().to_string();
            let own_folder = store.has_own_folder(source.id);
            let background = store.background(source.id).filter(|b| b.active());
            BaseView { source, installed, busy: jobs.contains_key(source.id), current, folder, own_folder, background }
        })
        .collect()
}

#[derive(Serialize)]
struct Latest {
    id: &'static str,
    latest: Option<String>,
    error: Option<String>,
}

/// Ask each source for its latest version (network).
#[tauri::command]
async fn check_updates() -> Vec<Latest> {
    let c = download::client();
    let mut out = Vec::new();
    for s in dna_db::SOURCES {
        match download::latest_version(&c, s).await {
            Ok(v) => out.push(Latest { id: s.id, latest: Some(v), error: None }),
            Err(e) => out.push(Latest { id: s.id, latest: None, error: Some(e.to_string()) }),
        }
    }
    out
}

#[derive(Clone, Serialize)]
struct BaseProgress {
    id: String,
    /// `download`, `import`, `done`, `error`, `cancelled`.
    phase: &'static str,
    done: u64,
    total: Option<u64>,
    error: Option<String>,
}

/// Download a database from its original source and import it.
#[tauri::command]
async fn install_base(app: AppHandle, st: State<'_, AppState>, id: String) -> R<()> {
    let src = dna_db::catalog::source(&id).ok_or_else(|| UiError::new("unknown_base", &id))?;
    if st.store().background(&id).is_some_and(|b| b.active()) {
        return Err(UiError::new("busy", &id));
    }
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut jobs = st.jobs.lock().unwrap();
        if jobs.contains_key(&id) {
            return Err(UiError::new("busy", &id));
        }
        jobs.insert(id.clone(), cancel.clone());
    }
    let store = st.store();
    let result = run_install(&app, &store, src, cancel.clone()).await;
    st.jobs.lock().unwrap().remove(&id);
    let (phase, error) = match &result {
        Ok(()) => ("done", None),
        Err(e) if e.code == "cancelled" => ("cancelled", None),
        Err(e) => ("error", Some(e.detail.clone())),
    };
    let _ = app.emit("base-progress", BaseProgress { id, phase, done: 0, total: None, error });
    result
}

async fn run_install(app: &AppHandle, store: &Store, src: &'static dna_db::Source, cancel: Arc<AtomicBool>) -> R<()> {
    let c = download::client();
    let version = download::latest_version(&c, src)
        .await
        .map_err(|e| UiError::new(if e.rate_limited() { "rate_limited" } else { "network" }, e))?;
    let id = src.id.to_string();
    // One file, or several (one per chromosome): progress adds them up. Each with its MD5
    // when it is known (published next to it, or in the 1000 Genomes index).
    let (urls, _no_index) = download::files(&c, src).await;
    let total_estimate = src.approx_download_mb as u64 * 1_000_000;
    // A finished download (renamed only after it completed and passed its checks) is not
    // fetched again, only the processing is repeated. One left by an earlier run is checked
    // again first, and downloaded again if it is damaged. A file another database also
    // needs (the ClinVar VCFs) is downloaded once for both (`Store::download_dest`).
    let _ = app.emit("base-progress", BaseProgress { id: id.clone(), phase: "download", done: 0, total: None, error: None });
    let (dests, _deleted) = download::prepare(&c, store, src, &urls).await.map_err(|e| UiError::new("disk", e))?;
    let mut finished = 0u64;
    let several = !src.parts.is_empty();
    for (n, (url, md5)) in urls.iter().enumerate() {
        let dest = &dests[n];
        if dest.exists() {
            finished += std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
            continue;
        }
        // A network cut resumes where it stopped; a damaged file was deleted and starts
        // again from zero. Both count as attempts.
        let mut attempts = 0;
        loop {
            let mut last = std::time::Instant::now();
            let cancel_dl = cancel.clone();
            let r = download::fetch_url(
                &c,
                url,
                md5,
                dest,
                |p| {
                    if last.elapsed().as_millis() > 200 {
                        last = std::time::Instant::now();
                        let (done, total) = if several { (finished + p.done, Some(total_estimate)) } else { (p.done, p.total) };
                        let _ = app.emit("base-progress", BaseProgress { id: id.clone(), phase: "download", done, total, error: None });
                    }
                },
                move || cancel_dl.load(Ordering::Relaxed),
            )
            .await;
            match r {
                Ok(()) => break,
                Err(e) if e.retryable() && attempts < 5 => {
                    attempts += 1;
                    for _ in 0..20 {
                        if cancel.load(Ordering::Relaxed) {
                            return Err(UiError::new("cancelled", ""));
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    }
                }
                Err(e) => {
                    return Err(match e {
                        download::DownloadError::Cancelled => UiError::new("cancelled", ""),
                        download::DownloadError::Checksum | download::DownloadError::Corrupt(_) => UiError::new("checksum", e),
                        // Too many downloads from this address: said as such, not tried again.
                        _ if e.rate_limited() => UiError::new("rate_limited", e),
                        _ => UiError::new("network", e),
                    })
                }
            }
        }
        finished += std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    }
    let _ = app.emit("base-progress", BaseProgress { id: id.clone(), phase: "import", done: 0, total: None, error: None });
    let app2 = app.clone();
    let store2 = store.clone();
    tauri::async_runtime::spawn_blocking(move || {
        import::import(
            &store2,
            src,
            &dests,
            &version,
            &mut |n| {
                let _ = app2.emit(
                    "base-progress",
                    BaseProgress { id: id.clone(), phase: "import", done: n, total: None, error: None },
                );
            },
            &|| cancel.load(Ordering::Relaxed),
        )
    })
    .await
    .map_err(|e| UiError::new("import", e))?
    .map_err(|e| match e {
        import::ImportError::Cancelled => UiError::new("cancelled", ""),
        _ => UiError::new("import", e),
    })?;
    Ok(())
}

#[tauri::command]
fn cancel_base(st: State<AppState>, id: String) {
    if let Some(flag) = st.jobs.lock().unwrap().get(&id) {
        flag.store(true, Ordering::Relaxed);
    }
    if st.store().background(&id).is_some_and(|b| b.active()) {
        let _ = st.store().stop_background(&id);
    }
}

/// Keep a database in a folder of its own (empty path = the default folder). What is
/// already there moves with it.
#[tauri::command]
async fn set_base_folder(st: State<'_, AppState>, id: String, path: String) -> R<()> {
    if st.jobs.lock().unwrap().contains_key(&id) {
        return Err(UiError::new("busy", &id));
    }
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || {
        let folder = (!path.is_empty()).then(|| PathBuf::from(path));
        store.set_folder(&id, folder.as_deref())
    })
    .await
    .map_err(|e| UiError::new("disk", e))?
    .map_err(|e| UiError::new("disk", e))
}

/// Use a folder that already holds this database, without downloading it again.
#[tauri::command]
fn connect_base(st: State<AppState>, id: String, path: String) -> R<()> {
    if st.jobs.lock().unwrap().contains_key(&id) {
        return Err(UiError::new("busy", &id));
    }
    st.store().connect(&id, Path::new(&path)).map(|_| ()).map_err(|e| match e {
        dna_db::store::ConnectError::NotFound => UiError::new("base_not_in_folder", e),
        _ => UiError::new("disk", e),
    })
}

#[derive(Serialize)]
struct UnusedBase {
    id: String,
    installed: dna_db::Installed,
    folder: String,
}

/// Databases installed that the program no longer uses (`Store::unused`); `remove_base`
/// deletes them when the user asks.
#[tauri::command]
fn list_unused_bases(st: State<AppState>) -> Vec<UnusedBase> {
    let store = st.store();
    store.unused().into_iter().map(|(id, installed)| UnusedBase { folder: store.base_dir(&id).display().to_string(), id, installed }).collect()
}

#[tauri::command]
fn remove_base(st: State<AppState>, id: String) -> R<()> {
    if st.jobs.lock().unwrap().contains_key(&id) || st.store().background(&id).is_some_and(|b| b.active()) {
        return Err(UiError::new("busy", &id));
    }
    st.store().remove(&id).map_err(|e| UiError::new("disk", e))
}

#[derive(Clone, Serialize)]
struct ImputeProgress {
    done: u32,
    total: u32,
}

/// Databases that decide which deduced "same as the reference" genotypes the imputation
/// keeps, with their versions: installing or updating one of them imputes again.
fn imputation_key(store: &Store) -> String {
    ["imputation_panel", "pgs_catalog", "gwas_catalog", "liftover_grch36", "liftover_grch38", dna_ancient::AADR]
        .iter()
        .map(|id| format!("{id}={}", store.installed(id).filter(|_| store.is_current(id)).map(|i| i.version).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join(";")
}

/// Positions where the imputation keeps the deduced genotype even without the alternative
/// allele, for every section that needs to tell "deduced as no copy" from "not deduced":
/// the polygenic scores, the traits (HIrisPlex-S, single-gene traits, GWAS Catalog) and the
/// ancient populations (the AADR positions: the comparisons need both alleles) and the
/// variants of "Your traits in history".
fn imputation_sites(store: &Store) -> dna_impute::Sites {
    let mut keep = dna_traits::imputation_sites(store);
    keep.extend(dna_history::imputation_sites());
    if let Ok(scores) = dna_polygenic::score_positions(store) {
        keep.extend(scores.iter());
    }
    keep.extend(dna_ancient::imputation_sites(store));
    keep
}

/// The open file with imputed positions, computed once per file and shared by every
/// section.
async fn imputed_genome(app: &AppHandle, st: &State<'_, AppState>) -> R<Arc<Genome>> {
    let epoch = st.impute_epoch.clone();
    let mine = epoch.load(Ordering::SeqCst);
    let key = imputation_key(&st.store());
    let cached = || st.imputed.lock().unwrap().as_ref().filter(|(k, _)| *k == key).map(|(_, g)| g.clone());
    if let Some(g) = cached() {
        return Ok(g);
    }
    let _one_at_a_time = st.impute_lock.lock().await;
    // Another analysis may have imputed it while this one waited.
    if let Some(g) = cached() {
        return Ok(g);
    }
    // Cancelled while it waited.
    if epoch.load(Ordering::SeqCst) != mine {
        return Err(UiError::new("cancelled", ""));
    }
    let g = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let source = g.clone();
    let store = st.store();
    let app2 = app.clone();
    let (imp, _stats) = tauri::async_runtime::spawn_blocking(move || {
        let opt = dna_impute::Options { keep_reference_at: Arc::new(imputation_sites(&store)), ..Default::default() };
        dna_impute::impute(
            &g,
            &store,
            &opt,
            &|done, total| {
                let _ = app2.emit("impute-progress", ImputeProgress { done, total });
            },
            &|| epoch.load(Ordering::Relaxed) != mine,
        )
    })
    .await
    .map_err(|e| UiError::new("analysis", e))?
    .map_err(|e| match e {
        dna_impute::ImputeError::NoPanel => UiError::new("no_panel", e),
        dna_impute::ImputeError::NoLiftover => UiError::new("no_liftover", e),
        dna_impute::ImputeError::Cancelled => UiError::new("cancelled", e),
        _ => UiError::new("analysis", e),
    })?;
    let imp = Arc::new(imp);
    // Kept only if the same file is still open.
    if st.genome.lock().unwrap().as_ref().is_some_and(|open| Arc::ptr_eq(open, &source)) {
        *st.imputed.lock().unwrap() = Some((key, imp.clone()));
    }
    Ok(imp)
}

/// The shared imputation without the genotypes deduced as the reference, for the sections
/// that do not ask for them (Health, Drugs, Neanderthal, Extras): with them, their counts
/// would depend on the positions the polygenic scores and the traits ask for.
async fn imputed_found(app: &AppHandle, st: &State<'_, AppState>) -> R<Arc<Genome>> {
    let full = imputed_genome(app, st).await?;
    if let Some((from, g)) = st.imputed_found.lock().unwrap().as_ref()
        && Arc::ptr_eq(from, &full)
    {
        return Ok(g.clone());
    }
    let f2 = full.clone();
    let found = Arc::new(tauri::async_runtime::spawn_blocking(move || f2.without_deduced_reference()).await.map_err(|e| UiError::new("analysis", e))?);
    if st.imputed.lock().unwrap().as_ref().is_some_and(|(_, g)| Arc::ptr_eq(g, &full)) {
        *st.imputed_found.lock().unwrap() = Some((full, found.clone()));
    }
    Ok(found)
}

#[tauri::command]
fn cancel_imputation(st: State<AppState>) {
    st.impute_epoch.fetch_add(1, Ordering::SeqCst);
}

/// Width and height in inches of the paper the user's region uses (Windows regional
/// settings): US Letter or Legal where that is the norm, A4 everywhere else.
#[cfg(windows)]
fn paper_inches() -> (f64, f64) {
    use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_IPAPERSIZE, LOCALE_RETURN_NUMBER};
    let mut buf = [0u16; 2];
    // A null locale name is the user's default locale; with LOCALE_RETURN_NUMBER the value
    // comes back as a 32-bit number in the buffer.
    let n = unsafe { GetLocaleInfoEx(windows::core::PCWSTR::null(), LOCALE_IPAPERSIZE | LOCALE_RETURN_NUMBER, Some(&mut buf)) };
    let size = if n > 0 { u32::from(buf[0]) | (u32::from(buf[1]) << 16) } else { 9 };
    match size {
        1 => (8.5, 11.0),  // US Letter
        5 => (8.5, 14.0),  // US Legal
        _ => (8.27, 11.69), // A4 (9) and anything else
    }
}

/// Save the page as printed (the full report) to a PDF file, without the print preview.
#[tauri::command]
async fn save_pdf(window: tauri::WebviewWindow, path: String) -> R<()> {
    #[cfg(windows)]
    {
        let (tx, rx) = std::sync::mpsc::channel::<Result<bool, String>>();
        let fail = tx.clone();
        window
            .with_webview(move |wv| {
                use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2Environment6, ICoreWebView2_7};
                use windows::core::{Interface, HSTRING};
                let run = || -> windows::core::Result<()> {
                    let core = unsafe { wv.controller().CoreWebView2()? };
                    let w7: ICoreWebView2_7 = core.cast()?;
                    let env6: ICoreWebView2Environment6 = wv.environment().cast()?;
                    let settings = unsafe { env6.CreatePrintSettings()? };
                    unsafe { settings.SetShouldPrintBackgrounds(true)? };
                    // WebView2 defaults to US Letter: use the paper of the user's region instead.
                    let (width, height) = paper_inches();
                    unsafe {
                        settings.SetPageWidth(width)?;
                        settings.SetPageHeight(height)?;
                    }
                    let done = webview2_com::PrintToPdfCompletedHandler::create(Box::new(move |hr, ok| {
                        let _ = tx.send(hr.map(|_| ok).map_err(|e| e.to_string()));
                        Ok(())
                    }));
                    unsafe { w7.PrintToPdf(&HSTRING::from(path.as_str()), &settings, &done) }
                };
                if let Err(e) = run() {
                    let _ = fail.send(Err(e.to_string()));
                }
            })
            .map_err(|e| UiError::new("pdf", e))?;
        let result = tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(std::time::Duration::from_secs(180)))
            .await
            .map_err(|e| UiError::new("pdf", e))?
            .map_err(|e| UiError::new("pdf", e))?;
        match result {
            Ok(true) => Ok(()),
            Ok(false) => Err(UiError::new("pdf", "not written")),
            Err(e) => Err(UiError::new("pdf", e)),
        }
    }
    #[cfg(target_os = "linux")]
    {
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let target = PathBuf::from(&path);
        let _ = std::fs::remove_file(&target);
        window
            .with_webview(move |wv| {
                use gtk::glib;
                use webkit2gtk::{PrintOperation, PrintOperationExt};
                let settings = gtk::PrintSettings::new();
                // GTK's printer that writes a file: its name is translated into the language
                // of the system, so it is looked up the same way GTK names it.
                settings.set_printer(&glib::dgettext(Some("gtk30"), "Print to File"));
                settings.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
                let uri = glib::filename_to_uri(&path, None).map(|u| u.to_string()).unwrap_or_else(|_| format!("file://{path}"));
                settings.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(&uri));
                // The paper of the user's region (A4, or US Letter where that is the norm).
                let setup = gtk::PageSetup::new();
                setup.set_paper_size_and_default_margins(&gtk::PaperSize::new(None));
                let op = PrintOperation::new(&wv.inner());
                op.set_print_settings(&settings);
                op.set_page_setup(&setup);
                // The operation must live until it ends: the handlers keep it and let it go then.
                let keep = std::rc::Rc::new(std::cell::RefCell::new(Some(op.clone())));
                let (done, fail) = (tx.clone(), tx);
                let (k1, k2) = (keep.clone(), keep);
                op.connect_finished(move |_| {
                    let _ = done.send(Ok(()));
                    k1.borrow_mut().take();
                });
                op.connect_failed(move |_, e| {
                    let _ = fail.send(Err(e.to_string()));
                    k2.borrow_mut().take();
                });
                op.print();
            })
            .map_err(|e| UiError::new("pdf", e))?;
        // A failure comes before the end; after the end, the file must be there.
        let result = tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(std::time::Duration::from_secs(180)))
            .await
            .map_err(|e| UiError::new("pdf", e))?
            .map_err(|e| UiError::new("pdf", e))?;
        match result {
            Ok(()) if target.is_file() => Ok(()),
            Ok(()) => Err(UiError::new("pdf", "not written")),
            Err(e) => Err(UiError::new("pdf", e)),
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (window, path);
        Err(UiError::new("unsupported", ""))
    }
}

/// The system print dialog, instead of the browser's print preview. Async, like `save_pdf`:
/// the webview runs the call on the main thread and the answer is awaited off it.
#[tauri::command]
async fn print_page(window: tauri::WebviewWindow) -> R<()> {
    #[cfg(windows)]
    {
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        window
            .with_webview(move |wv| {
                use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_16, COREWEBVIEW2_PRINT_DIALOG_KIND_SYSTEM};
                use windows::core::Interface;
                let shown = (|| -> windows::core::Result<()> {
                    let core = unsafe { wv.controller().CoreWebView2()? };
                    let w16: ICoreWebView2_16 = core.cast()?;
                    unsafe { w16.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_SYSTEM) }
                })();
                // Nobody waits any more only if the command already gave up: nothing to do then.
                let _ = tx.send(shown.map_err(|e| e.to_string()));
            })
            .map_err(|e| UiError::new("pdf", e))?;
        tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(std::time::Duration::from_secs(30)))
            .await
            .map_err(|e| UiError::new("pdf", e))?
            .map_err(|e| UiError::new("pdf", e))?
            .map_err(|e| UiError::new("pdf", e))
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        Err(UiError::new("unsupported", ""))
    }
}

#[tauri::command]
async fn analyse_drugs(app: AppHandle, st: State<'_, AppState>, sq: State<'_, seq::SeqState>, lang: String, imputed: bool) -> R<dna_health::drugs::DrugsReport> {
    let g = if imputed {
        imputed_found(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    // A BAM or CRAM that is open: CYP2D6 and HLA need its reads (a chip cannot give them).
    let alignment = sq.source.lock().unwrap().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let file = alignment.and_then(|(path, reference)| {
            let kind = dna_seq::sniff(&path).ok().flatten().filter(|k| *k != dna_seq::SeqKind::Fasta)?;
            dna_seq::AlignmentFile::open(&path, kind, reference.as_deref()).ok()
        });
        dna_health::drugs::analyse_drugs_reads(&g, &store, &lang, file.as_ref())
    })
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_health::HealthError::MissingClinVar => UiError::new("missing_clinvar", e),
            _ => UiError::new("analysis", e),
        })
}

#[tauri::command]
async fn analyse_health(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<HealthReport> {
    let g = if imputed {
        imputed_found(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_health::analyse(&g, &store, &lang))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_health::HealthError::MissingClinVar => UiError::new("missing_clinvar", e),
            _ => UiError::new("analysis", e),
        })
}

#[tauri::command]
async fn analyse_polygenic(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<dna_polygenic::PolygenicReport> {
    let g = if imputed {
        imputed_genome(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_polygenic::analyse(&g, &store, &lang))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_polygenic::PolygenicError::MissingScores => UiError::new("missing_scores", e),
            dna_polygenic::PolygenicError::NoPanel => UiError::new("no_panel", e),
            dna_polygenic::PolygenicError::NoLiftover => UiError::new("no_liftover", e),
            _ => UiError::new("analysis", e),
        })
}

#[tauri::command]
async fn analyse_archaic(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<dna_archaic::ArchaicReport> {
    let g = if imputed {
        imputed_found(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_archaic::analyse(&g, &store, &lang))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_archaic::ArchaicError::MissingSprime => UiError::new("missing_sprime", e),
            dna_archaic::ArchaicError::NoLiftover => UiError::new("no_liftover", e),
            _ => UiError::new("analysis", e),
        })
}

/// Haplogroups: mitochondria and Y. Always on the file as read: the imputation only deduces
/// autosomal positions, so it adds nothing here.
#[tauri::command]
async fn analyse_haplogroups(st: State<'_, AppState>, lang: String) -> R<dna_haplo::HaploReport> {
    let g = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_haplo::analyse(&g, &store, &lang))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_haplo::HaploError::MissingPhyloTree => UiError::new("missing_phylotree", e),
            _ => UiError::new("analysis", e),
        })
}

fn extras_error(e: dna_extras::ExtrasError) -> UiError {
    match e {
        dna_extras::ExtrasError::Kinship(dna_extras::kinship::KinshipError::NoLiftover) => UiError::new("no_liftover", e),
        dna_extras::ExtrasError::Kinship(dna_extras::kinship::KinshipError::NoOverlap) => UiError::new("no_overlap", e),
        _ => UiError::new("analysis", e),
    }
}

/// Extras: consanguinity, sex chromosomes, imputation and ClinVar changes (the kinship
/// comparison lives in Family and partner).
#[tauri::command]
async fn analyse_extras(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<dna_extras::ExtrasReport> {
    let read = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let imp = if imputed { Some(imputed_found(&app, &st).await?) } else { None };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_extras::analyse(&read, imp.as_deref(), &store, &lang))
    .await
    .map_err(|e| UiError::new("analysis", e))?
    .map_err(extras_error)
}

/// Ancient populations: the published mixture models of every region of the world (all of them
/// at once, the interface shows the one of your region) and the ancient people most like you
/// (AADR). Reads the genotypes of the AADR people it needs.
#[tauri::command]
async fn analyse_ancient(app: AppHandle, st: State<'_, AppState>, imputed: bool) -> R<dna_ancient::AncientReport> {
    let epoch = st.ancient_epoch.clone();
    let mine = epoch.load(Ordering::SeqCst);
    let g = if imputed {
        imputed_genome(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_ancient::analyse(&g, &store, &|| epoch.load(Ordering::Relaxed) != mine))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_ancient::AncientError::MissingAadr => UiError::new("missing_aadr", e),
            dna_ancient::AncientError::NoLiftover => UiError::new("no_liftover", e),
            dna_ancient::AncientError::Cancelled => UiError::new("cancelled", e),
            _ => UiError::new("analysis", e),
        })
}

/// Stop the Ancient populations analysis under way (if any).
#[tauri::command]
fn cancel_ancient(st: State<AppState>) {
    st.ancient_epoch.fetch_add(1, Ordering::SeqCst);
}

/// The ABO group of the open file for the summary of «Tu fichero» (asked by the author, 25-nov):
/// `o`, `a`, `b`, `ab` or `not_o`; `None` when the file cannot read it. Rh cannot be read.
#[tauri::command]
fn blood_abo(st: State<AppState>) -> R<Option<&'static str>> {
    let g = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let to37 = dna_health::findings::ToDbBuild::load(&st.store(), g.build, dna_core::Build::GRCh37);
    Ok(dna_traits::blood::analyse(&g, to37.as_ref()).results.into_iter().find(|r| r.id == "abo").map(|r| r.result))
}

#[tauri::command]
async fn analyse_traits(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<dna_traits::TraitsReport> {
    let g = if imputed {
        imputed_genome(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_traits::analyse(&g, &store, &lang))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| UiError::new("analysis", e))
}

/// Present-day ancestry against 1000 Genomes, HGDP and SGDP. With imputation, the deduced
/// positions are used only where the shared imputation keeps every genotype. Stops with
/// `cancelled` soon after `cancel_ancestry`.
#[tauri::command]
async fn analyse_ancestry(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<dna_ancestry::AncestryReport> {
    let cancel = st.ancestry_cancel.clone();
    cancel.store(false, Ordering::Relaxed);
    let g = if imputed {
        imputed_genome(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || {
        let kept = imputed.then(|| imputation_sites(&store));
        dna_ancestry::analyse_cancellable(&g, &store, &lang, kept.as_ref(), &dna_ancestry::Cancel::new(cancel))
    })
    .await
    .map_err(|e| UiError::new("analysis", e))?
    .map_err(|e| match e {
        dna_ancestry::AncestryError::NoReference => UiError::new("missing_reference", e),
        dna_ancestry::AncestryError::NoLiftover => UiError::new("no_liftover", e),
        dna_ancestry::AncestryError::Cancelled => UiError::new("cancelled", e),
        _ => UiError::new("analysis", e),
    })
}

/// Stop the Ancestry analysis under way (if any).
#[tauri::command]
fn cancel_ancestry(st: State<AppState>) {
    st.ancestry_cancel.store(true, Ordering::Relaxed);
}

/// Your traits in history: the variants of the table and their frequency through time in the
/// ancient genomes. With imputation it uses the shared one that keeps the deduced reference
/// genotypes at its positions (like Traits), so "no copy" is told from "not deduced".
#[tauri::command]
async fn analyse_history(app: AppHandle, st: State<'_, AppState>, lang: String, imputed: bool) -> R<dna_history::HistoryReport> {
    let g = if imputed {
        imputed_genome(&app, &st).await?
    } else {
        st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?
    };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_history::analyse(&g, &store, &lang))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(|e| match e {
            dna_history::HistoryError::MissingAadr => UiError::new("missing_aadr", e),
            _ => UiError::new("analysis", e),
        })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // On Linux the file dialogs open in the working folder, and the AppImage starts
            // inside its own read-only mount: start them in Downloads (where the DNA file
            // usually is) or, without it, in the home folder. Nothing else uses this folder.
            #[cfg(target_os = "linux")]
            if let Some(dir) = app.path().download_dir().ok().filter(|d| d.is_dir()).or_else(|| app.path().home_dir().ok()) {
                let _ = std::env::set_current_dir(dir);
            }
            let config = app.path().app_config_dir()?;
            let default_data_dir = app.path().app_local_data_dir()?.join("data");
            let settings_path = config.join("settings.json");
            let settings: Settings = std::fs::read(&settings_path)
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            let root = if settings.data_dir.is_empty() { default_data_dir.clone() } else { PathBuf::from(&settings.data_dir) };
            let store = Store::new(&root)?;
            app.manage(AppState {
                settings_path,
                default_data_dir,
                settings: Mutex::new(settings),
                store: Mutex::new(store),
                genome: Mutex::new(None),
                imputed: Mutex::new(None),
                imputed_found: Mutex::new(None),
                impute_epoch: Arc::new(AtomicU64::new(0)),
                ancestry_cancel: Arc::new(AtomicBool::new(false)),
                ancient_epoch: Arc::new(AtomicU64::new(0)),
                impute_lock: tokio::sync::Mutex::new(()),
                file_name: Mutex::new(None),
                jobs: Mutex::new(HashMap::new()),
            });
            app.manage(vault::Vault::default());
            app.manage(seq::SeqState::default());
            app.manage(family::FamilyState::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_language,
            accept_notice,
            set_check_updates,
            set_keep_analysis,
            save_analysis,
            load_analysis,
            clear_analysis,
            vault::vault_status,
            vault::vault_unlock,
            vault::vault_enable,
            vault::vault_change_password,
            vault::vault_forget,
            set_data_dir,
            open_dna,
            close_dna,
            seq::cancel_open,
            repeats::analyse_repeats,
            repeats::cancel_repeats,
            list_bases,
            check_updates,
            install_base,
            cancel_base,
            remove_base,
            list_unused_bases,
            set_base_folder,
            connect_base,
            analyse_health,
            analyse_drugs,
            save_pdf,
            print_page,
            cancel_imputation,
            analyse_polygenic,
            analyse_extras,
            analyse_archaic,
            analyse_haplogroups,
            analyse_traits,
            blood_abo,
            analyse_ancient,
            analyse_ancestry,
            cancel_ancestry,
            cancel_ancient,
            analyse_history,
            family::family_list,
            family::family_add,
            family::family_update,
            family::family_remove,
            family::analyse_family,
            family::family_export_phase,
            localize::localized_texts,
            localize::condition_names,
            localize::hpo_names,
            localize::medline_leads,
        ])
        .build(tauri::generate_context!())
        .expect("error while running OfflineDNAAnalyzer")
        .run(|app, event| {
            // The key of the saved analysis does not outlive the program.
            if let tauri::RunEvent::Exit = event {
                app.state::<vault::Vault>().lock();
            }
        });
}
