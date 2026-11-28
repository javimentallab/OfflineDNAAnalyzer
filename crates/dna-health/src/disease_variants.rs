//! Only the ClinVar matching of Health (findings, inheritance from ClinGen and GenCC, how far
//! each one can be trusted), for several files at once: "Family and partner" compares the
//! disease variants of two people. Nothing else of the Health analysis is computed.

use crate::findings::{self, ClinVarRow, Coverage, Finding, MatchOptions};
use crate::names::Namer;
use crate::{classic, load_clinvar_rows, load_inheritance, pick_clinvar, HealthError};
use dna_core::{Build, Genome};
use dna_db::{catalog::ACMG_SF_V3_3, Store};
use std::collections::HashSet;

pub struct DiseaseVariants {
    pub findings: Vec<Finding>,
    pub coverage: Coverage,
    /// The ClinVar database used (GRCh37 or GRCh38) and its version.
    pub clinvar_source: &'static str,
    pub clinvar_version: String,
    /// Build of that database: positions of the findings are on it.
    pub db_build: Build,
}

fn copy_row(r: &ClinVarRow) -> ClinVarRow {
    ClinVarRow {
        chrom: r.chrom,
        pos: r.pos,
        reference: r.reference.clone(),
        alternate: r.alternate.clone(),
        rsid: r.rsid,
        vid: r.vid,
        sig: r.sig.clone(),
        stars: r.stars,
        review: r.review.clone(),
        conditions: r.conditions.clone(),
        condition_ids: r.condition_ids.clone(),
        genes: r.genes.clone(),
        consequence: r.consequence.clone(),
        af: r.af,
        af_source: r.af_source,
        lifted_from: r.lifted_from.clone(),
    }
}

/// The Health findings (not drug responses) of each file, in the same order. A ClinVar table
/// is read once for every file that uses it.
pub fn disease_variants(genomes: &[&Genome], store: &Store, lang: &str) -> Result<Vec<DiseaseVariants>, HealthError> {
    let inh = load_inheritance(store)?;
    let orpha_id = format!("orphanet_{lang}");
    let orpha = if dna_db::catalog::source(&orpha_id).is_some() { store.open(&orpha_id)? } else { None };
    let namer = Namer::new(lang, orpha);
    let acmg: HashSet<&'static str> = ACMG_SF_V3_3.iter().copied().collect();
    let skip: HashSet<u32> = classic::classic_rsids().into_iter().collect();
    let mut loaded: Option<(&'static str, Vec<ClinVarRow>)> = None;
    let mut out = Vec::with_capacity(genomes.len());
    for g in genomes {
        let (id, db_build) = pick_clinvar(store, g.build).ok_or(HealthError::MissingClinVar)?;
        if loaded.as_ref().is_none_or(|(l, _)| *l != id) {
            let conn = store.open(id)?.ok_or(HealthError::MissingClinVar)?;
            loaded = Some((id, load_clinvar_rows(&conn, store, db_build)?));
        }
        let rows = &loaded.as_ref().unwrap().1;
        let to_db = findings::ToDbBuild::load(store, g.build, db_build);
        let opt = MatchOptions { drugs: false, db_build, acmg: &acmg, skip_rsids: &skip, to_db: to_db.as_ref() };
        let (findings, coverage) = findings::match_rows(g, rows.iter().map(copy_row), &inh, &namer, &opt);
        out.push(DiseaseVariants {
            findings,
            coverage,
            clinvar_source: id,
            clinvar_version: store.installed(id).map(|i| i.version).unwrap_or_default(),
            db_build,
        });
    }
    Ok(out)
}
