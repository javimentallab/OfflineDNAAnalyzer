//! Where the imported databases live and what is installed.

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

#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    #[serde(default)]
    bases: BTreeMap<String, Installed>,
}

/// The data folder: `<data>/bases/<id>.sqlite` plus `manifest.json`.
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

    pub fn db_path(&self, id: &str) -> PathBuf {
        self.root.join("bases").join(format!("{id}.sqlite"))
    }

    /// Positional table of the big sources (`.pt`).
    pub fn table_path(&self, id: &str) -> PathBuf {
        self.root.join("bases").join(format!("{id}.pt"))
    }

    /// The file that holds the imported data, whichever kind it is.
    pub fn data_path(&self, id: &str) -> PathBuf {
        match catalog::source(id) {
            Some(s) if s.importer.is_table() => self.table_path(id),
            _ => self.db_path(id),
        }
    }

    /// Open the positional table of an installed big source.
    pub fn table(&self, id: &str) -> std::io::Result<Option<crate::postable::Reader>> {
        if !self.is_current(id) {
            return Ok(None);
        }
        crate::postable::Reader::open(&self.table_path(id)).map(Some)
    }

    pub fn download_path(&self, id: &str) -> PathBuf {
        self.root.join("downloads").join(format!("{id}.download"))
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
        let mut m = self.manifest();
        m.bases.insert(id.to_string(), info);
        self.save(&m)
    }

    pub fn remove(&self, id: &str) -> std::io::Result<()> {
        let mut m = self.manifest();
        m.bases.remove(id);
        self.save(&m)?;
        for p in [self.db_path(id), self.table_path(id), self.download_path(id)] {
            if p.exists() {
                std::fs::remove_file(p)?;
            }
        }
        Ok(())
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
