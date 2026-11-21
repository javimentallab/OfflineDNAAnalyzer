//! Repeat expansions (crate `dna-repeats`), in the Health section. Only with an indexed BAM or
//! CRAM (chips do not read repeats), and only when the person asks for it: it is never part of
//! "Analyse" or "Analyse everything", and its results are not kept with the saved analysis.

use crate::seq::SeqState;
use crate::{AppState, UiError, R};
use dna_core::Sex;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::LazyLock;
use tauri::{AppHandle, Emitter, State};

static CANCEL: LazyLock<Arc<AtomicBool>> = LazyLock::new(|| Arc::new(AtomicBool::new(false)));

#[derive(Clone, Serialize)]
struct Progress {
    done: usize,
    total: usize,
}

#[tauri::command]
pub async fn analyse_repeats(app: AppHandle, st: State<'_, AppState>, sq: State<'_, SeqState>) -> R<dna_repeats::RepeatsReport> {
    let (path, reference) = sq.source.lock().unwrap().clone().ok_or_else(|| UiError::new("repeats_needs_sequencing", ""))?;
    let sex = st.genome.lock().unwrap().as_ref().map(|g| g.sex).unwrap_or(Sex::Unknown);
    let cancel = CANCEL.clone();
    cancel.store(false, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || -> Result<dna_repeats::RepeatsReport, UiError> {
        let kind = dna_seq::sniff(&path).map_err(|e| UiError::new("read", e))?.ok_or_else(|| UiError::new("repeats_needs_sequencing", ""))?;
        let file = dna_seq::AlignmentFile::open(&path, kind, reference.as_deref()).map_err(crate::seq::ui_error)?;
        dna_repeats::analyse(
            &file,
            sex,
            &|done, total| {
                let _ = app.emit("repeats-progress", Progress { done, total });
            },
            &|| cancel.load(Ordering::Relaxed),
        )
        .map_err(|e| UiError::new(e.code(), e))
    })
    .await
    .map_err(|e| UiError::new("analysis", e))?
}

#[tauri::command]
pub fn cancel_repeats() {
    CANCEL.store(true, Ordering::Relaxed);
}
