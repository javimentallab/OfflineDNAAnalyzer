//! The files of other people (partner, parents, siblings, other relatives) loaded besides
//! yours: one list for "Family and partner" and for the kinship tab of Extras. They stay in
//! memory only; when the analysis is kept (encrypted), the interface saves where they are, with
//! their names and roles, and opens them again next time.

use crate::{extras_error, AppState, RelativeOpened, UiError, R};
use dna_core::{Genome, Summary};
use dna_family::Role;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};

pub struct FamilyFile {
    pub id: u32,
    pub path: String,
    pub file_name: String,
    pub label: String,
    pub role: Role,
    pub genome: Arc<Genome>,
}

#[derive(Default)]
pub struct FamilyState {
    files: Mutex<Vec<FamilyFile>>,
}

impl FamilyState {
    pub fn clear(&self) {
        self.files.lock().unwrap().clear();
    }

    fn get(&self, id: u32) -> Option<(Arc<Genome>, String)> {
        self.files.lock().unwrap().iter().find(|f| f.id == id).map(|f| (f.genome.clone(), f.file_name.clone()))
    }

    /// Forget the file holding this genome.
    pub fn remove_genome(&self, g: &Arc<Genome>) {
        self.files.lock().unwrap().retain(|f| !Arc::ptr_eq(&f.genome, g));
    }
}

impl FamilyFileView {
    pub fn id(&self) -> u32 {
        self.id
    }
}

#[derive(Serialize)]
pub struct FamilyFileView {
    id: u32,
    path: String,
    file_name: String,
    label: String,
    role: Role,
    summary: Summary,
}

fn view(f: &FamilyFile) -> FamilyFileView {
    FamilyFileView { id: f.id, path: f.path.clone(), file_name: f.file_name.clone(), label: f.label.clone(), role: f.role, summary: f.genome.summary() }
}

async fn read(path: &str) -> R<Genome> {
    let p = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || Genome::open(&p))
        .await
        .map_err(|e| UiError::new("read", e))?
        .map_err(|e| match e {
            dna_core::ReadError::UnknownFormat => UiError::new("unknown_format", e),
            dna_core::ReadError::NoGenotypes => UiError::new("no_genotypes", e),
            _ => UiError::new("read", e),
        })
}

/// Add a file to the list. `id`: the one it had in a kept analysis, so its results still
/// point to it; a new one otherwise. `label` empty: the file name.
/// `role` None: a new file is `Other`, one already loaded keeps its own.
pub async fn add(fam: &FamilyState, path: String, role: Option<Role>, label: String, id: Option<u32>) -> R<FamilyFileView> {
    let g = Arc::new(read(&path).await?);
    let file_name = Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut files = fam.files.lock().unwrap();
    // The same file twice: the second time only updates its name and role.
    if let Some(f) = files.iter_mut().find(|f| f.path == path) {
        if let Some(r) = role {
            f.role = r;
        }
        if !label.is_empty() {
            f.label = label;
        }
        f.genome = g;
        return Ok(view(f));
    }
    let next = files.iter().map(|f| f.id).max().unwrap_or(0) + 1;
    let id = id.filter(|i| *i > 0 && !files.iter().any(|f| f.id == *i)).unwrap_or(next);
    let label = if label.is_empty() { file_name.clone() } else { label };
    let f = FamilyFile { id, path, file_name, label, role: role.unwrap_or(Role::Other), genome: g };
    let v = view(&f);
    files.push(f);
    Ok(v)
}

#[tauri::command]
pub fn family_list(fam: State<FamilyState>) -> Vec<FamilyFileView> {
    fam.files.lock().unwrap().iter().map(view).collect()
}

#[tauri::command]
pub async fn family_add(fam: State<'_, FamilyState>, path: String, role: Role, label: String, id: Option<u32>) -> R<FamilyFileView> {
    add(&fam, path, Some(role), label, id).await
}

#[tauri::command]
pub fn family_update(fam: State<FamilyState>, id: u32, role: Role, label: String) -> R<()> {
    let mut files = fam.files.lock().unwrap();
    let f = files.iter_mut().find(|f| f.id == id).ok_or_else(|| UiError::new("not_found", id))?;
    f.role = role;
    if !label.trim().is_empty() {
        f.label = label.trim().to_string();
    }
    Ok(())
}

/// Forget a file: nothing of it stays in memory (nor in Extras, if it was compared there).
#[tauri::command]
pub fn family_remove(st: State<AppState>, fam: State<FamilyState>, id: u32) {
    let mut files = fam.files.lock().unwrap();
    if let Some(i) = files.iter().position(|f| f.id == id) {
        let f = files.remove(i);
        let mut rel = st.relative.lock().unwrap();
        if rel.as_ref().is_some_and(|(g, _)| Arc::ptr_eq(g, &f.genome)) {
            *rel = None;
        }
    }
}

fn members(fam: &FamilyState) -> Vec<(u32, String, Role, Arc<Genome>)> {
    fam.files.lock().unwrap().iter().map(|f| (f.id, f.label.clone(), f.role, f.genome.clone())).collect()
}

/// Family and partner. With imputation, only your file is imputed, and only the carrier
/// comparison uses the deduced positions.
#[tauri::command]
pub async fn analyse_family(app: AppHandle, st: State<'_, AppState>, fam: State<'_, FamilyState>, lang: String, imputed: bool) -> R<dna_family::FamilyReport> {
    let you = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let list = members(&fam);
    if list.is_empty() {
        return Err(UiError::new("no_family", ""));
    }
    let imp = if imputed { Some(crate::imputed_found(&app, &st).await?) } else { None };
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || {
        let others: Vec<dna_family::Member> = list.iter().map(|(id, label, role, g)| dna_family::Member { id: *id, label: label.clone(), role: *role, genome: g }).collect();
        dna_family::analyse(&you, imp.as_deref(), &others, &store, &lang)
    })
    .await
    .map_err(|e| UiError::new("analysis", e))
}

/// Your two copies as a table (tab-separated text), with the files marked as father and mother.
#[tauri::command]
pub async fn family_export_phase(st: State<'_, AppState>, fam: State<'_, FamilyState>, path: String) -> R<u64> {
    let you = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let list = members(&fam);
    let find = |r: Role| list.iter().find(|m| m.2 == r).map(|m| m.3.clone());
    let (father, mother) = (find(Role::Father), find(Role::Mother));
    if father.is_none() && mother.is_none() {
        return Err(UiError::new("no_parents", ""));
    }
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || {
        let rows = dna_family::phased_table(&you, father.as_deref(), mother.as_deref(), &store);
        let mut text = String::from("# Your two copies separated with your parents' files (OfflineDNAAnalyzer). Positions on GRCh37 when the file could be placed there.\n");
        text.push_str("chromosome\tposition\tfrom_father\tfrom_mother\n");
        for (c, p, a, b) in &rows {
            text.push_str(&format!("{c}\t{p}\t{a}\t{b}\n"));
        }
        std::fs::write(&path, text).map(|_| rows.len() as u64)
    })
    .await
    .map_err(|e| UiError::new("disk", e))?
    .map_err(|e| UiError::new("disk", e))
}

/// Extras: compare with one of the loaded files.
#[tauri::command]
pub async fn compare_relative(st: State<'_, AppState>, fam: State<'_, FamilyState>, id: u32) -> R<RelativeOpened> {
    let you = st.genome.lock().unwrap().clone().ok_or_else(|| UiError::new("no_file", ""))?;
    let (other, file_name) = fam.get(id).ok_or_else(|| UiError::new("not_found", id))?;
    let store = st.store();
    let o2 = other.clone();
    let kinship = tauri::async_runtime::spawn_blocking(move || dna_extras::compare(&you, &o2, &store))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map_err(extras_error)?;
    let summary = other.summary();
    *st.relative.lock().unwrap() = Some((other, file_name.clone()));
    Ok(RelativeOpened { file_name, summary, kinship })
}
