//! Opening sequencing files (crate `dna-seq`): BAM and CRAM, genotyped at the positions the
//! sections look at, and full mitochondrial sequences in FASTA.
//!
//! The positions come from each section: Health and Medicines (ClinVar, CPIC), Traits,
//! "Your traits in history", the polygenic scores and the ancient populations (the same
//! positions the imputation keeps), and the Y SNPs of the Haplogroups; the mitochondria is
//! read whole. Each list is in the build its database uses and is moved to the build of
//! the file with the UCSC chains when they are installed.

use crate::{UiError, R};
use dna_core::{Build, Chrom, Genome};
use dna_db::Store;
use dna_seq::{SeqError, SeqInfo, SeqKind, SiteSet};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

/// What the open sequencing file is (kept while it is open, for "Your file" and for a
/// later analysis that needs to go back to the reads).
#[derive(Default)]
pub struct SeqState {
    pub cancel: Arc<AtomicBool>,
    pub info: Mutex<Option<SeqInfo>>,
    /// The alignment and its reference FASTA, to read again a region later.
    pub source: Mutex<Option<(PathBuf, Option<PathBuf>)>>,
}

#[derive(Clone, Serialize)]
struct SeqProgress {
    done: u64,
    total: u64,
}

pub fn ui_error(e: SeqError) -> UiError {
    UiError::new(e.code(), e)
}

/// The positions to genotype in `build`, and the chains that were missing to move some of
/// them there.
pub fn sites_for(store: &Store, build: Build) -> (SiteSet, Vec<String>) {
    let mut s37 = SiteSet::default();
    let mut s38 = SiteSet::default();
    s37.extend_positions(crate::imputation_sites(store).iter());
    for (b, list) in dna_health::seq_sites::sequencing_sites(store, build) {
        let target = if b == Build::GRCh38 { &mut s38 } else { &mut s37 };
        for (c, p, r, a, rs) in list {
            if let Some(ch) = dna_seq::sites::chrom_from_index(c) {
                target.add(ch, p, r, a, rs);
            }
        }
    }
    for (p, anc, der) in dna_haplo::seq_sites::y_sites(store) {
        s38.add(Chrom::Y, p, Some(anc), Some(der), None);
    }
    s37.finish();
    s38.finish();
    let mut missing = Vec::new();
    let (mut own, other, chain) = match build {
        Build::GRCh38 => (s38, s37, "chain_grch37_38"),
        _ => (s37, s38, "liftover_grch38"),
    };
    if !other.is_empty() {
        match store.open(chain).ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()) {
            // The mitochondria keeps its position: GRCh37 and GRCh38 number it on the rCRS, and
            // the chain's GRCh37 side is hg19's `chrM`, the Yoruba sequence (`dna_core::mt`).
            Some(l) => own.merge(other.mapped(|c, p| {
                if c == Chrom::MT {
                    return Some((c, p));
                }
                l.map(c.index(), p).and_then(|(c2, p2)| dna_seq::sites::chrom_from_index(c2).map(|x| (x, p2)))
            })),
            None => missing.push(chain.to_string()),
        }
    }
    own.finish();
    (own, missing)
}

/// Reads a sequencing file; `None` when it is not one (then it is a chip or a VCF).
pub async fn open(app: &AppHandle, seq: &State<'_, SeqState>, store: Store, path: &Path, reference: Option<PathBuf>) -> R<Option<(Genome, SeqInfo)>> {
    let p = path.to_path_buf();
    let kind = dna_seq::sniff(&p).map_err(|e| UiError::new("read", e))?;
    let Some(kind) = kind else { return Ok(None) };
    let cancel = seq.cancel.clone();
    cancel.store(false, Ordering::Relaxed);
    let app2 = app.clone();
    let r2 = reference.clone();
    let out = tauri::async_runtime::spawn_blocking(move || -> Result<(Genome, SeqInfo), SeqError> {
        if kind == SeqKind::Fasta {
            let g = dna_seq::read_mt_fasta(&p)?;
            return Ok((g.genome, g.info));
        }
        let missing = Mutex::new(Vec::new());
        let sites = |b: Build| {
            let (s, m) = sites_for(&store, b);
            *missing.lock().unwrap() = m;
            s
        };
        let g = dna_seq::read_alignment(
            &p,
            kind,
            r2.as_deref(),
            &sites,
            &dna_seq::RunOptions::default(),
            &|done, total| {
                let _ = app2.emit("seq-progress", SeqProgress { done, total });
            },
            &|| cancel.load(Ordering::Relaxed),
        )?;
        let mut info = g.info;
        for m in missing.into_inner().unwrap() {
            info.warnings.push(format!("needs_base:{m}"));
        }
        Ok((g.genome, info))
    })
    .await
    .map_err(|e| UiError::new("read", e))?
    .map_err(ui_error)?;
    *seq.info.lock().unwrap() = Some(out.1.clone());
    *seq.source.lock().unwrap() = (kind != SeqKind::Fasta).then(|| (path.to_path_buf(), reference));
    Ok(Some(out))
}

/// Stop reading a BAM or CRAM.
#[tauri::command]
pub fn cancel_open(seq: State<SeqState>) {
    seq.cancel.store(true, Ordering::Relaxed);
}

pub fn forget(seq: &State<SeqState>) {
    *seq.info.lock().unwrap() = None;
    *seq.source.lock().unwrap() = None;
}
