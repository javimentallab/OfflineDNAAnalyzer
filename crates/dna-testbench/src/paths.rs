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

/// Las carpetas de configuración y de datos locales del sistema, las que usa Tauri para la
/// aplicación (`app_config_dir` y `app_local_data_dir` sin el identificador): Windows
/// `%APPDATA%` y `%LOCALAPPDATA%`; macOS `~/Library/Application Support` las dos; Linux y
/// demás `$XDG_CONFIG_HOME` (o `~/.config`) y `$XDG_DATA_HOME` (o `~/.local/share`).
fn system_dirs(os: &str, var: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> (Option<PathBuf>, Option<PathBuf>) {
    let home = var("HOME").map(PathBuf::from);
    let xdg = |name: &str, fallback: &[&str]| var(name).filter(|v| !v.is_empty()).map(PathBuf::from).or_else(|| home.as_ref().map(|h| fallback.iter().fold(h.clone(), |p, x| p.join(x))));
    match os {
        "windows" => (var("APPDATA").map(PathBuf::from), var("LOCALAPPDATA").map(PathBuf::from)),
        "macos" => {
            let d = home.as_ref().map(|h| h.join("Library").join("Application Support"));
            (d.clone(), d)
        }
        _ => (xdg("XDG_CONFIG_HOME", &[".config"]), xdg("XDG_DATA_HOME", &[".local", "share"])),
    }
}

/// La carpeta de datos del programa instalado: `DNA_DATA_DIR`, o la elegida en los ajustes de
/// la aplicación, o la de siempre (en Windows
/// `%LOCALAPPDATA%\com.javimentallab.offlinednaanalyzer\data`).
pub fn real_data_root() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("DNA_DATA_DIR") {
        return Some(PathBuf::from(d));
    }
    let id = "com.javimentallab.offlinednaanalyzer";
    let (config, local) = system_dirs(std::env::consts::OS, &|k| std::env::var_os(k));
    if let Some(cfg) = config {
        let settings = cfg.join(id).join("settings.json");
        if let Some(dir) = std::fs::read(&settings)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| v.get("data_dir").and_then(|d| d.as_str()).map(str::to_string))
            .filter(|d| !d.is_empty())
        {
            return Some(PathBuf::from(dir));
        }
    }
    Some(local?.join(id).join("data"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_of_each_system() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| std::ffi::OsString::from(*v));
        let linux = env(&[("HOME", "/home/a")]);
        assert_eq!(system_dirs("linux", &linux), (Some(PathBuf::from("/home/a/.config")), Some(PathBuf::from("/home/a/.local/share"))));
        let xdg = env(&[("HOME", "/home/a"), ("XDG_CONFIG_HOME", "/cfg"), ("XDG_DATA_HOME", "/data")]);
        assert_eq!(system_dirs("linux", &xdg), (Some(PathBuf::from("/cfg")), Some(PathBuf::from("/data"))));
        let mac = env(&[("HOME", "/Users/a")]);
        let sup = PathBuf::from("/Users/a/Library/Application Support");
        assert_eq!(system_dirs("macos", &mac), (Some(sup.clone()), Some(sup)));
        let win = env(&[("APPDATA", r"C:\R"), ("LOCALAPPDATA", r"C:\L")]);
        assert_eq!(system_dirs("windows", &win), (Some(PathBuf::from(r"C:\R")), Some(PathBuf::from(r"C:\L"))));
    }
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
    let mut bases = bases;
    let mut folders = BTreeMap::new();
    for id in bases.keys() {
        let dir = own.get(id).and_then(|v| v.as_str()).map(PathBuf::from).unwrap_or_else(|| real.join("bases"));
        folders.insert(id.clone(), serde_json::Value::String(dir.display().to_string()));
    }
    // Bases importadas aparte para el banco (p. ej. una base cuyo importador cambió de esquema
    // y que la carpeta real aún no ha vuelto a importar): `bases-propias/` del banco, con su
    // propio manifiesto (lo escribe `dna-db --example fetch_bases <banco>/bases-propias <id>`).
    // Mandan sobre las de la carpeta real, que no se toca.
    let extra = bench_dir().join("bases-propias");
    if let Some(m) = std::fs::read(extra.join("manifest.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) {
        let extra_folders = m.get("folders").and_then(|f| f.as_object()).cloned().unwrap_or_default();
        for (id, info) in m.get("bases").and_then(|b| b.as_object()).cloned().unwrap_or_default() {
            // Una base propia más vieja (esquema menor) que la instalada ya no manda: la carpeta
            // real se puso al día (2-dic: un PGS Catalog de esquema 2 tapaba al de esquema 3).
            let schema = |v: &serde_json::Value| v.get("schema").and_then(|s| s.as_u64()).unwrap_or(0);
            if bases.get(&id).is_some_and(|real| schema(real) > schema(&info)) {
                continue;
            }
            let dir = extra_folders.get(&id).and_then(|v| v.as_str()).map(PathBuf::from).unwrap_or_else(|| extra.join("bases"));
            folders.insert(id.clone(), serde_json::Value::String(dir.display().to_string()));
            bases.insert(id, info);
        }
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
