//! Archaic variants with a studied effect on health (tab «Archaic variants» of Health): the
//! effects of the table of the Neanderthal and Denisovan section marked `health`
//! (`dna_archaic::effects`), read the same way (on GRCh37, with the liftOver chain of the
//! file's build when it is another one). No database classifies them, so they have no level,
//! except Poco fiable when the position was deduced by imputation (the rule of Health).

use crate::classic::Reliability;
use dna_archaic::effects::{Reference, SnpCall};
use dna_core::{Build, Genome};
use dna_db::Store;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct ArchaicVariant {
    pub id: String,
    pub genes: Vec<String>,
    /// `neanderthal` or `denisovan`.
    pub archaic: String,
    pub categories: Vec<String>,
    /// `None` (no database gives a level), or Poco fiable when deduced by imputation.
    pub reliability: Option<Reliability>,
    /// Codes of `archaic.reason.*`: `imputed`, `snps_disagree`.
    pub reasons: Vec<String>,
    pub title: String,
    pub effect: String,
    pub detail: String,
    pub note: String,
    /// The texts are the English ones: this language has no table yet.
    pub untranslated: bool,
    pub snps: Vec<SnpCall>,
    /// Archaic copies you carry (from the first position read), if any is read.
    pub copies: Option<u8>,
    pub imputed: bool,
    pub references: Vec<Reference>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ArchaicSection {
    /// The liftOver chain the file's build needs and that is not installed: nothing is read.
    pub missing_base: Option<String>,
    /// Every variant of the table, read or not (`copies` None).
    pub variants: Vec<ArchaicVariant>,
}

pub fn section(g: &Genome, store: &Store, lang: &str) -> ArchaicSection {
    let lift = match g.build {
        Build::GRCh36 => Some("liftover_grch36"),
        Build::GRCh38 => Some("liftover_grch38"),
        _ => None,
    };
    let Some(mut calls) = dna_archaic::geno::Calls::new(g, store) else {
        return ArchaicSection { missing_base: lift.filter(|id| !store.is_current(id)).map(String::from), variants: Vec::new() };
    };
    // A file that lists only its differences: an effect position it does not list is the
    // reference (as in the Neanderthal and Denisovan section).
    if let Some(a) = dna_db::assumed::AssumedReference::new(g, store) {
        let table = dna_archaic::effects::table();
        calls.add_reference(&a, table.iter().filter(|e| e.health).flat_map(|e| e.snps.iter().map(|s| (s.chrom, s.pos, s.reference))));
    }
    let variants = dna_archaic::effects::evaluate(&calls, lang, true)
        .into_iter()
        .map(|e| {
            // Not the level of the table (`evidence_*`): this section has none.
            let reasons: Vec<String> = e.reasons.into_iter().filter(|r| !r.starts_with("evidence_")).collect();
            ArchaicVariant {
                id: e.id,
                genes: e.genes,
                archaic: e.archaic,
                categories: e.categories,
                reliability: e.imputed.then_some(Reliability::Poor),
                reasons,
                title: e.title,
                effect: e.effect,
                detail: e.detail,
                note: e.note,
                untranslated: e.untranslated,
                snps: e.snps,
                copies: e.copies,
                imputed: e.imputed,
                references: e.references,
            }
        })
        .collect();
    ArchaicSection { missing_base: None, variants }
}
