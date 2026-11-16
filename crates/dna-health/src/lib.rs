//! Health section: known disease variants (ClinVar), inheritance (ClinGen), the ACMG SF
//! genes and the classic markers. Not a diagnosis: every result tells how far it can be
//! trusted and the interface asks to confirm anything relevant with a clinical test.

pub mod classic;
pub mod findings;

use classic::ClassicResult;
use dna_core::{Build, Format, Genome};
use dna_db::{catalog::ACMG_SF_V3_3, Store};
use findings::{ClinVarRow, Coverage, Finding, Inheritance, MatchOptions};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, thiserror::Error)]
pub enum HealthError {
    #[error("ClinVar is not installed")]
    MissingClinVar,
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
}

#[derive(Clone, Debug, Serialize)]
pub struct HealthReport {
    pub clinvar_source: String,
    pub clinvar_version: String,
    pub clingen_version: Option<String>,
    /// The file is on another build than the ClinVar used: matched by rsid only.
    pub matched_by_rsid: bool,
    /// The file is a chip (not sequencing): rare findings are often false.
    pub chip: bool,
    /// VCF lists only differences: a position that is not there is unknown.
    pub sparse: bool,
    pub findings: Vec<Finding>,
    pub classic: Vec<ClassicResult>,
    pub coverage: Coverage,
}

/// The ClinVar database that fits the file's build, or the other one (by rsid).
fn pick_clinvar(store: &Store, build: Build) -> Option<(&'static str, Build)> {
    let order: [(&str, Build); 2] = if build == Build::GRCh38 {
        [("clinvar_grch38", Build::GRCh38), ("clinvar_grch37", Build::GRCh37)]
    } else {
        [("clinvar_grch37", Build::GRCh37), ("clinvar_grch38", Build::GRCh38)]
    };
    order.into_iter().find(|(id, _)| store.installed(id).is_some())
}

fn load_inheritance(store: &Store) -> rusqlite::Result<Inheritance> {
    let mut by_gene: HashMap<String, Vec<String>> = HashMap::new();
    if let Some(c) = store.open("clingen_validity")? {
        let mut st = c.prepare(
            "SELECT gene, moi FROM gene_validity WHERE classification IN ('Definitive','Strong','Moderate')",
        )?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows {
            let (gene, moi) = row?;
            let v = by_gene.entry(gene).or_default();
            if !v.contains(&moi) {
                v.push(moi);
            }
        }
    }
    Ok(Inheritance { by_gene })
}

pub fn analyse(g: &Genome, store: &Store) -> Result<HealthReport, HealthError> {
    let (id, db_build) = pick_clinvar(store, g.build).ok_or(HealthError::MissingClinVar)?;
    let conn = store.open(id)?.ok_or(HealthError::MissingClinVar)?;
    let inh = load_inheritance(store)?;
    let acmg: HashSet<&'static str> = ACMG_SF_V3_3.iter().copied().collect();
    let skip: HashSet<u32> = classic::classic_rsids().into_iter().collect();
    let opt = MatchOptions { db_build, acmg: &acmg, skip_rsids: &skip };

    let mut st = conn.prepare(
        "SELECT chrom, pos, ref, alt, rsid, vid, sig, stars, revstat, conditions, genes, consequence, af FROM variant",
    )?;
    let rows: Vec<ClinVarRow> = st
        .query_map([], |r| {
            Ok(ClinVarRow {
                chrom: r.get(0)?,
                pos: r.get(1)?,
                reference: r.get(2)?,
                alternate: r.get(3)?,
                rsid: r.get(4)?,
                vid: r.get(5)?,
                sig: r.get(6)?,
                stars: r.get::<_, i64>(7)? as u8,
                review: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                conditions: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                genes: r.get::<_, Option<String>>(10)?.unwrap_or_default(),
                consequence: r.get::<_, Option<String>>(11)?.unwrap_or_default(),
                af: r.get(12)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let (findings, coverage) = findings::match_rows(g, rows.into_iter(), &inh, &opt);
    Ok(HealthReport {
        clinvar_source: id.to_string(),
        clinvar_version: store.installed(id).map(|i| i.version).unwrap_or_default(),
        clingen_version: store.installed("clingen_validity").map(|i| i.version),
        matched_by_rsid: g.build != db_build,
        chip: g.format != Format::Vcf,
        sparse: g.format == Format::Vcf,
        findings,
        classic: classic::analyse(g),
        coverage,
    })
}

#[cfg(test)]
mod tests;
