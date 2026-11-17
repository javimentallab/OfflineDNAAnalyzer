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
            Some(s) if s.importer == catalog::Importer::ImputationPanel => format!("{id}.panel"),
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
        if self.has_own_folder(id) {
            self.base_dir(id).join(format!("{id}.download"))
        } else {
            self.root.join("downloads").join(format!("{id}.download"))
        }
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
            for n in 0..s.parts.len() {
                let dl = self.download_part_path(id, n);
                for p in [dl.clone(), dl.with_extension("part"), dl.with_extension("partinfo")] {
                    if p.exists() {
                        std::fs::remove_file(p)?;
                    }
                }
            }
        }
        // PROVISIONAL (AADR of the history branch): the genotypes stay next to the database.
        let geno = crate::aadr::geno_path(&self.db_path(id));
        if id == "aadr" && geno.exists() {
            std::fs::remove_file(geno)?;
        }
        let dir = self.panel_dir(id);
        if dir.is_dir() {
            std::fs::remove_dir_all(dir)?;
        }
        Ok(())
    }

    /// Give a database its own folder (`None` = back to the default one). What is
    /// already installed, and an unfinished download, move with it.
    pub fn set_folder(&self, id: &str, folder: Option<&Path>) -> std::io::Result<()> {
        let old_dir = self.base_dir(id);
        let old_dl = self.download_path(id);
        let new_dir = folder.map(Path::to_path_buf).unwrap_or_else(|| self.root.join("bases"));
        std::fs::create_dir_all(&new_dir)?;
        if old_dir != new_dir {
            // `aadr.geno`: PROVISIONAL, the genotypes of the AADR of the history branch.
            for name in [Self::file_name(id), format!("{id}.json"), format!("{id}.previous.sqlite"), format!("{id}.geno")] {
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
            // The unfinished download, with the note of which file it comes from.
            for ext in ["part", "partinfo"] {
                let (a, b) = (old_dl.with_extension(ext), new_dl.with_extension(ext));
                if a.exists() {
                    move_file(&a, &b)?;
                }
            }
        }
        // Databases installed before the version file existed get one now.
        if let Some(info) = self.installed(id) {
            if !self.sidecar_path(id).exists() {
                std::fs::write(self.sidecar_path(id), serde_json::to_vec_pretty(&info)?)?;
            }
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
}

/// Rename, or copy and delete when the folders are on different disks. Works for
/// folders too (the imputation panel).
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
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
}
