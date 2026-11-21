//! Dónde está cada cosa, y la vista de solo lectura de las bases instaladas.

use dna_db::Store;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Raíz del repositorio (o del worktree) que contiene este crate.
pub fn repo_root() -> PathBuf {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    p.canonicalize().unwrap_or(p)
}

/// Carpeta de trabajo del banco (descargas, ficheros generados, resultados). Fuera del git
/// (`/testdata/public/`). Se puede cambiar con `DNA_TESTBENCH_DIR`.
pub fn bench_dir() -> PathBuf {
    match std::env::var_os("DNA_TESTBENCH_DIR") {
        Some(d) => PathBuf::from(d),
        None => repo_root().join("testdata").join("public").join("testbench"),
    }
}

pub fn kg_dir() -> PathBuf {
    bench_dir().join("kg")
}

pub fn files_dir() -> PathBuf {
    bench_dir().join("files")
}

pub fn truth_dir() -> PathBuf {
    bench_dir().join("truth")
}

pub fn out_dir() -> PathBuf {
    bench_dir().join("out")
}

/// Informe dentro del git.
pub fn report_path() -> PathBuf {
    repo_root().join("testdata").join("testbench").join("INFORME.md")
}

/// La carpeta de datos del programa instalado: `DNA_DATA_DIR`, o la de la configuración de
/// la aplicación, o la de siempre (`%LOCALAPPDATA%\com.javimentallab.offlinednaanalyzer\data`).
pub fn real_data_root() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("DNA_DATA_DIR") {
        return Some(PathBuf::from(d));
    }
    let id = "com.javimentallab.offlinednaanalyzer";
    if let Some(cfg) = std::env::var_os("APPDATA") {
        let settings = Path::new(&cfg).join(id).join("settings.json");
        if let Some(dir) = std::fs::read(&settings)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| v.get("data_dir").and_then(|d| d.as_str()).map(str::to_string))
            .filter(|d| !d.is_empty())
        {
            return Some(PathBuf::from(dir));
        }
    }
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local").join("share")))?;
    Some(local.join(id).join("data"))
}

/// Las bases instaladas, en SOLO LECTURA: una carpeta propia del banco con una copia del
/// `manifest.json` en la que cada base apunta a su carpeta real (la de por defecto o la suya
/// propia, p. ej. `D:\dna-bbdd`). Así el programa las abre donde están, pero cualquier cosa
/// que intentara escribir (carpetas `bases` y `downloads`, el manifiesto) cae en la vista y
/// nunca en la carpeta real. Las SQLite se abren siempre con `SQLITE_OPEN_READ_ONLY`.
/// `None` si no hay ninguna base instalada.
pub fn store_view() -> Option<Store> {
    let real = real_data_root()?;
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(real.join("manifest.json")).ok()?).ok()?;
    let bases = manifest.get("bases")?.as_object()?.clone();
    if bases.is_empty() {
        return None;
    }
    let own = manifest.get("folders").and_then(|f| f.as_object()).cloned().unwrap_or_default();
    let mut folders = BTreeMap::new();
    for id in bases.keys() {
        let dir = own.get(id).and_then(|v| v.as_str()).map(PathBuf::from).unwrap_or_else(|| real.join("bases"));
        folders.insert(id.clone(), serde_json::Value::String(dir.display().to_string()));
    }
    let view = bench_dir().join("store-view");
    std::fs::create_dir_all(&view).ok()?;
    let m = serde_json::json!({ "bases": bases, "folders": folders });
    let path = view.join("manifest.json");
    let bytes = serde_json::to_vec_pretty(&m).ok()?;
    if std::fs::read(&path).ok().as_deref() != Some(&bytes[..]) {
        std::fs::write(&path, bytes).ok()?;
    }
    Store::new(view).ok()
}

/// Las bases instaladas y al día (con el importador actual).
pub fn current_bases(store: &Store) -> Vec<String> {
    dna_db::SOURCES.iter().filter(|s| store.is_current(s.id)).map(|s| s.id.to_string()).collect()
}
