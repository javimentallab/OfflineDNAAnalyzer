//! Where the imported databases live and what is installed.
//!
//! By default every database goes to `<data>/bases`. Any database can have its own
//! folder instead, on any disk: the download and the processing happen there too, so a
//! huge source never passes through the default disk. Next to each database a small
//! `<id>.json` records its version, so a folder that already holds it (another computer,
//! a reinstall) can be connected without downloading it again.

use crate::catalog::{self, Source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub version: String,
    pub installed_at: String,
    pub disk_bytes: u64,
    pub rows: u64,
    /// Importer schema the database was built with (see `Importer::schema`).
    #[serde(default)]
    pub schema: u32,
}

/// Progress of a database being fetched by the background downloader (development tool).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Background {
    /// `download`, `processing`, `installed`, `stopped` or `error`.
    pub phase: String,
    pub done: u64,
    pub total: u64,
    pub part: u32,
    pub parts: u32,
    pub error: Option<String>,
    /// Seconds since 1970 of the last update.
    pub updated: u64,
}

impl Background {
    /// Still working: downloading or processing, and updated recently.
    pub fn active(&self) -> bool {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        matches!(self.phase.as_str(), "download" | "processing") && now.saturating_sub(self.updated) < 180
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    #[serde(default)]
    bases: BTreeMap<String, Installed>,
    /// Databases kept outside the default folder.
    #[serde(default)]
    folders: BTreeMap<String, String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("that folder does not contain this database")]
    NotFound,
}

/// The data folder: `<data>/bases/<id>.sqlite` (or `.pt`) plus `manifest.json`.
#[derive(Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> std::io::Result<Store> {
        let root = root.into();
        std::fs::create_dir_all(root.join("bases"))?;
        std::fs::create_dir_all(root.join("downloads"))?;
        Ok(Store { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Folder that holds this database.
    pub fn base_dir(&self, id: &str) -> PathBuf {
        match self.manifest().folders.get(id) {
            Some(f) => PathBuf::from(f),
            None => self.root.join("bases"),
        }
    }

    /// True when the database has a folder of its own.
    pub fn has_own_folder(&self, id: &str) -> bool {
        self.manifest().folders.contains_key(id)
    }

    pub fn db_path(&self, id: &str) -> PathBuf {
        self.base_dir(id).join(format!("{id}.sqlite"))
    }

    /// Positional table of the big sources (`.pt`).
    pub fn table_path(&self, id: &str) -> PathBuf {
        self.base_dir(id).join(format!("{id}.pt"))
    }

    fn sidecar_path(&self, id: &str) -> PathBuf {
        self.base_dir(id).join(format!("{id}.json"))
    }

    fn file_name(id: &str) -> String {
        match catalog::source(id) {
            Some(s) if s.importer.is_table() => format!("{id}.pt"),
            // A folder of several files (see `aadr`).
            Some(s) if matches!(s.importer, catalog::Importer::Aadr | catalog::Importer::AadrHo | catalog::Importer::EstonianBiocentre) => format!("{id}.dataset"),
            Some(s) if s.importer.is_folder() => format!("{id}.panel"),
            _ => format!("{id}.sqlite"),
        }
    }

    /// Folder of a database stored as several files (the imputation panel).
    pub fn panel_dir(&self, id: &str) -> PathBuf {
        self.base_dir(id).join(format!("{id}.panel"))
    }

    /// Where part `n` of a multi-file download is written.
    pub fn download_part_path(&self, id: &str, n: usize) -> PathBuf {
        let p = self.download_path(id);
        p.with_extension(format!("{n}.download"))
    }

    /// The file that holds the imported data, whichever kind it is.
    pub fn data_path(&self, id: &str) -> PathBuf {
        self.base_dir(id).join(Self::file_name(id))
    }

    /// Open the positional table of an installed big source.
    pub fn table(&self, id: &str) -> std::io::Result<Option<crate::postable::Reader>> {
        if !self.is_current(id) {
            return Ok(None);
        }
        crate::postable::Reader::open(&self.table_path(id)).map(Some)
    }

    /// Where the download is written: in the database's own folder when it has one.
    pub fn download_path(&self, id: &str) -> PathBuf {
        self.download_dir(id).join(format!("{id}.download"))
    }

    /// Folder of the downloads of a database: its own folder when it has one.
    fn download_dir(&self, id: &str) -> PathBuf {
        if self.has_own_folder(id) {
            self.base_dir(id)
        } else {
            self.root.join("downloads")
        }
    }

    /// Where file `n` of the download of `s` is written (see `catalog::files_of`). A file
    /// that several databases need (`catalog::shared_download`: each ClinVar VCF, needed by
    /// both ClinVar databases) has the same name for all of them, so the databases whose
    /// downloads go to the same folder download it once. A database in a folder of its own
    /// on another disk gets its own copy there. While a database needs it, a note of its own
    /// next to it (`claim_shared`) keeps it from being deleted when another one finishes.
    pub fn download_dest(&self, s: &Source, n: usize) -> PathBuf {
        match catalog::files_of(s).get(n) {
            Some(url) if catalog::shared_download(url) => self.download_dir(s.id).join(format!("{}.download", shared_name(url))),
            _ if s.parts.is_empty() => self.download_path(s.id),
            _ => self.download_part_path(s.id, n),
        }
    }

    /// Where the files of the download of `id` that are its own (not shared, see
    /// `download_dest`) are written.
    fn own_download_dests(&self, id: &str) -> Vec<PathBuf> {
        match catalog::source(id) {
            Some(s) => catalog::files_of(s)
                .iter()
                .enumerate()
                .filter(|(_, u)| !catalog::shared_download(u))
                .map(|(n, _)| self.download_dest(s, n))
                .collect(),
            None => vec![self.download_path(id)],
        }
    }

    /// `path` is a download that `s` may share with other databases.
    pub fn is_shared_dest(&self, s: &Source, path: &Path) -> bool {
        catalog::files_of(s).iter().enumerate().any(|(n, u)| catalog::shared_download(u) && self.download_dest(s, n) == path)
    }

    /// Note that `s` needs its shared downloads (see `download_dest`) until it is installed
    /// or removed (`release_shared`). Call it before looking at what is already downloaded.
    pub fn claim_shared(&self, s: &Source) -> std::io::Result<()> {
        let dir = self.download_dir(s.id);
        for url in catalog::files_of(s).into_iter().filter(|u| catalog::shared_download(u)) {
            std::fs::create_dir_all(&dir)?;
            std::fs::write(dir.join(format!("{}.{}.want", shared_name(url), s.id)), b"")?;
        }
        Ok(())
    }

    /// `s` no longer needs its shared downloads: each one is deleted (with its unfinished
    /// part) when no other database has noted that it needs it.
    pub fn release_shared(&self, s: &Source) {
        release_shared_in(&self.download_dir(s.id), s);
    }

    fn manifest_path(&self) -> PathBuf {
        self.root.join("manifest.json")
    }

    fn manifest(&self) -> Manifest {
        std::fs::read(self.manifest_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, m: &Manifest) -> std::io::Result<()> {
        let tmp = self.manifest_path().with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(m)?)?;
        std::fs::rename(tmp, self.manifest_path())
    }

    pub fn installed(&self, id: &str) -> Option<Installed> {
        let m = self.manifest();
        let i = m.bases.get(id)?.clone();
        self.data_path(id).exists().then_some(i)
    }

    pub fn mark_installed(&self, id: &str, info: Installed) -> std::io::Result<()> {
        let _ = std::fs::write(self.sidecar_path(id), serde_json::to_vec_pretty(&info)?);
        let mut m = self.manifest();
        m.bases.insert(id.to_string(), info);
        self.save(&m)
    }

    pub fn remove(&self, id: &str) -> std::io::Result<()> {
        let mut m = self.manifest();
        m.bases.remove(id);
        self.save(&m)?;
        let dl = self.download_path(id);
        for p in [self.db_path(id), self.table_path(id), self.sidecar_path(id), dl.clone(), dl.with_extension("part"), dl.with_extension("partinfo"), crate::clinvar_history::previous_path(self, id)] {
            if p.exists() {
                std::fs::remove_file(p)?;
            }
        }
        if let Some(s) = catalog::source(id) {
            self.release_shared(s);
            for n in 0..s.parts.len() {
                let dl = self.download_part_path(id, n);
                for p in [dl.clone(), dl.with_extension("part"), dl.with_extension("partinfo")] {
                    if p.exists() {
                        std::fs::remove_file(p)?;
                    }
                }
            }
        }
        let dir = self.panel_dir(id);
        if dir.is_dir() {
            std::fs::remove_dir_all(dir)?;
        }
        let data = self.data_path(id);
        if data.is_dir() {
            std::fs::remove_dir_all(data)?;
        }
        Ok(())
    }

    /// Give a database its own folder (`None` = back to the default one). What is
    /// already installed, and an unfinished download (every file of it, finished or not),
    /// move with it.
    pub fn set_folder(&self, id: &str, folder: Option<&Path>) -> std::io::Result<()> {
        let old_dir = self.base_dir(id);
        let old_dl = self.download_path(id);
        let old_dests = self.own_download_dests(id);
        let new_dir = folder.map(Path::to_path_buf).unwrap_or_else(|| self.root.join("bases"));
        std::fs::create_dir_all(&new_dir)?;
        if old_dir != new_dir {
            for name in [Self::file_name(id), format!("{id}.json"), format!("{id}.previous.sqlite")] {
                let a = old_dir.join(&name);
                if a.exists() {
                    move_file(&a, &new_dir.join(&name))?;
                }
            }
        }
        let mut m = self.manifest();
        match folder {
            Some(f) => m.folders.insert(id.to_string(), f.display().to_string()),
            None => m.folders.remove(id),
        };
        self.save(&m)?;
        let new_dl = self.download_path(id);
        if old_dl != new_dl {
            // Shared downloads stay where they are, for the other databases of that folder;
            // this one no longer counts on them there.
            if let (Some(s), Some(old_dir)) = (catalog::source(id), old_dl.parent()) {
                release_shared_in(old_dir, s);
            }
            // The unfinished download: the files already finished, the one on its way and the
            // note of which file that one comes from.
            for (old, new) in old_dests.iter().zip(self.own_download_dests(id)) {
                for ext in ["download", "part", "partinfo"] {
                    let (a, b) = (old.with_extension(ext), new.with_extension(ext));
                    if a.exists() {
                        move_file(&a, &b)?;
                    }
                }
            }
        }
        // Databases installed before the version file existed get one now.
        if let Some(info) = self.installed(id)
            && !self.sidecar_path(id).exists()
        {
            std::fs::write(self.sidecar_path(id), serde_json::to_vec_pretty(&info)?)?;
        }
        Ok(())
    }

    /// Use a folder that already holds this database (processed by this program).
    pub fn connect(&self, id: &str, folder: &Path) -> Result<Installed, ConnectError> {
        let data = folder.join(Self::file_name(id));
        let side = folder.join(format!("{id}.json"));
        if !data.exists() || !side.exists() {
            return Err(ConnectError::NotFound);
        }
        let info: Installed = serde_json::from_slice(&std::fs::read(side)?).map_err(|_| ConnectError::NotFound)?;
        let mut m = self.manifest();
        m.folders.insert(id.to_string(), folder.display().to_string());
        m.bases.insert(id.to_string(), info.clone());
        self.save(&m)?;
        Ok(info)
    }

    fn background_path(&self, id: &str) -> PathBuf {
        self.root.join("downloads").join(format!("{id}.progress"))
    }

    /// What the background downloader says about this database, if anything.
    pub fn background(&self, id: &str) -> Option<Background> {
        std::fs::read(self.background_path(id)).ok().and_then(|b| serde_json::from_slice(&b).ok())
    }

    pub fn set_background(&self, id: &str, b: &Background) {
        let mut b = b.clone();
        b.updated = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        if let Ok(json) = serde_json::to_vec(&b) {
            let tmp = self.background_path(id).with_extension("progress.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(tmp, self.background_path(id));
            }
        }
    }

    /// Ask the background downloader to stop this database.
    pub fn stop_background(&self, id: &str) -> std::io::Result<()> {
        std::fs::write(self.root.join("downloads").join(format!("{id}.stop")), b"")
    }

    /// Installed and built with the current importer.
    pub fn is_current(&self, id: &str) -> bool {
        match (self.installed(id), catalog::source(id)) {
            (Some(i), Some(s)) => i.schema >= s.importer.schema(),
            _ => false,
        }
    }

    /// Open an installed database built with the current importer.
    pub fn open(&self, id: &str) -> rusqlite::Result<Option<rusqlite::Connection>> {
        if !self.is_current(id) {
            return Ok(None);
        }
        let c = rusqlite::Connection::open_with_flags(self.db_path(id), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(Some(c))
    }

    /// Catalogue entries with their installed state.
    pub fn list(&self) -> Vec<(&'static Source, Option<Installed>)> {
        catalog::SOURCES.iter().map(|s| (s, self.installed(s.id))).collect()
    }

    /// Databases installed here that the catalogue no longer lists (`catalog::SOURCES`): the
    /// program does not use them, and the Databases page offers to delete them. Nothing deletes
    /// them by itself (`remove` does, when asked).
    pub fn unused(&self) -> Vec<(String, Installed)> {
        self.manifest().bases.into_iter().filter(|(id, _)| !catalog::SOURCES.iter().any(|s| s.id == id)).collect()
    }
}

/// Name of a shared download (without extension): the end of its address, and a short hash
/// of the whole address so that two files with the same name (both ClinVar VCFs are
/// `clinvar.vcf.gz`) do not mix.
fn shared_name(url: &str) -> String {
    use md5::{Digest, Md5};
    let hash: String = Md5::digest(url.as_bytes()).iter().take(4).map(|b| format!("{b:02x}")).collect();
    let last: String = url
        .rsplit('/')
        .next()
        .unwrap_or("")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c } else { '_' })
        .collect();
    format!("shared-{hash}-{last}")
}

/// See `Store::release_shared`; `dir` is the folder of the database's downloads.
fn release_shared_in(dir: &Path, s: &Source) {
    for url in catalog::files_of(s).into_iter().filter(|u| catalog::shared_download(u)) {
        let name = shared_name(url);
        let _ = std::fs::remove_file(dir.join(format!("{name}.{}.want", s.id)));
        let others = std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
            let f = e.file_name();
            let f = f.to_string_lossy();
            f.starts_with(&format!("{name}.")) && f.ends_with(".want")
        });
        if !others {
            let dl = dir.join(format!("{name}.download"));
            for p in [dl.with_extension("part"), dl.with_extension("partinfo"), dl] {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

/// Rename, or copy and delete when the folders are on different disks. Works for
/// folders too (the imputation panel).
pub(crate) fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            move_file(&e.path(), &to.join(e.file_name()))?;
        }
        return std::fs::remove_dir(from);
    }
    std::fs::copy(from, to)?;
    std::fs::remove_file(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_folder_move_and_connect() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let id = "clingen_validity";
        std::fs::write(store.data_path(id), b"x").unwrap();
        let info = Installed { version: "v1".into(), installed_at: "d".into(), disk_bytes: 1, rows: 1, schema: 1 };
        store.mark_installed(id, info).unwrap();
        // Move to its own folder.
        let other = dir.path().join("other disk");
        store.set_folder(id, Some(&other)).unwrap();
        assert!(other.join("clingen_validity.sqlite").exists());
        assert!(other.join("clingen_validity.json").exists());
        assert!(store.installed(id).is_some());
        assert!(store.download_path(id).starts_with(&other));
        // A fresh program connects that folder.
        let store2 = Store::new(dir.path().join("data2")).unwrap();
        assert!(store2.installed(id).is_none());
        assert_eq!(store2.connect(id, &other).unwrap().version, "v1");
        assert!(store2.is_current(id));
        assert!(matches!(store2.connect("clinvar_grch37", &other), Err(ConnectError::NotFound)));
        // Back to the default folder.
        store.set_folder(id, None).unwrap();
        assert!(store.data_path(id).exists());
    }

    #[test]
    fn databases_no_longer_listed_are_unused_until_removed() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let info = Installed { version: "v1".into(), installed_at: "d".into(), disk_bytes: 5, rows: 1, schema: 1 };
        for id in ["clingen_validity", "kg_haplogroups", "gone_long_ago"] {
            std::fs::write(store.data_path(id), b"x").unwrap();
            store.mark_installed(id, info.clone()).unwrap();
        }
        let ids = |s: &Store| s.unused().into_iter().map(|(id, _)| id).collect::<Vec<_>>();
        assert_eq!(ids(&store), ["gone_long_ago", "kg_haplogroups"]);
        store.remove("kg_haplogroups").unwrap();
        store.remove("gone_long_ago").unwrap();
        assert!(ids(&store).is_empty());
        assert!(!store.data_path("kg_haplogroups").exists() && !store.data_path("gone_long_ago").exists());
        assert!(store.installed("clingen_validity").is_some());
    }

    #[test]
    fn parts_of_a_download_move_with_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let s = catalog::source("imputation_panel").unwrap();
        // Part 0 finished, part 1 on its way.
        let (p0, p1) = (store.download_dest(s, 0), store.download_dest(s, 1));
        std::fs::write(&p0, b"0").unwrap();
        std::fs::write(p1.with_extension("part"), b"1").unwrap();
        std::fs::write(p1.with_extension("partinfo"), b"etag").unwrap();
        let own = dir.path().join("other disk");
        store.set_folder(s.id, Some(&own)).unwrap();
        let (n0, n1) = (store.download_dest(s, 0), store.download_dest(s, 1));
        assert!(n0.starts_with(&own) && n0 != p0);
        assert_eq!(std::fs::read(&n0).unwrap(), b"0");
        assert_eq!(std::fs::read(n1.with_extension("part")).unwrap(), b"1");
        assert_eq!(std::fs::read(n1.with_extension("partinfo")).unwrap(), b"etag");
        assert!(!p0.exists() && !p1.with_extension("part").exists() && !p1.with_extension("partinfo").exists());
    }

    #[test]
    fn shared_downloads_by_folder() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let (a, b) = (catalog::source("clinvar_grch37").unwrap(), catalog::source("clinvar_grch38").unwrap());
        // Same folder: each VCF has one name for both; the chains are their own.
        assert_eq!(store.download_dest(a, 0), store.download_dest(b, 1));
        assert_eq!(store.download_dest(a, 1), store.download_dest(b, 0));
        assert_ne!(store.download_dest(a, 0), store.download_dest(a, 1));
        assert_eq!(store.download_dest(a, 2), store.download_part_path(a.id, 2));
        assert!(store.is_shared_dest(a, &store.download_dest(a, 1)) && !store.is_shared_dest(a, &store.download_dest(a, 2)));
        let other = catalog::source("clingen_validity").unwrap();
        assert_eq!(store.download_dest(other, 0), store.download_path(other.id));
        // Both need the GRCh37 VCF; it goes when neither does.
        let vcf37 = store.download_dest(a, 0);
        store.claim_shared(a).unwrap();
        store.claim_shared(b).unwrap();
        std::fs::write(&vcf37, b"x").unwrap();
        std::fs::write(vcf37.with_extension("part"), b"x").unwrap();
        store.remove(a.id).unwrap();
        assert!(vcf37.exists());
        // GRCh38 to a folder of its own (another disk): it no longer counts on the files of
        // the default folder, and gets its own copy there.
        let own = dir.path().join("other disk");
        store.set_folder(b.id, Some(&own)).unwrap();
        assert!(!vcf37.exists() && !vcf37.with_extension("part").exists());
        assert!(store.download_dest(b, 1).starts_with(&own));
        assert_ne!(store.download_dest(a, 0), store.download_dest(b, 1));
    }
}
