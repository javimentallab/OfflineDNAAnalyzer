//! Medicines section: how your variants change the response to medicines. For now the
//! drug-response entries of ClinVar; CPIC and DPWG come next.

use crate::findings::{self, Category, Finding, MatchOptions};
use crate::genes::{gene_infos, GeneInfo};
use crate::names::Namer;
use crate::{load_clinvar_rows, load_inheritance, pick_clinvar, BaseUse, HealthError};
use dna_core::{Build, Genome};
use dna_db::Store;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize)]
pub struct DrugsReport {
    pub clinvar_version: String,
    pub matched_by_rsid: bool,
    pub chip: bool,
    /// What a position the file does not list means (see HealthReport::listing).
    pub listing: dna_core::Listing,
    /// ClinVar entries classified as drug response that your file carries.
    pub findings: Vec<Finding>,
    /// Drug-response positions in ClinVar, and how many your file reads.
    pub drug_total: u64,
    pub genes: Vec<GeneInfo>,
    pub bases_used: Vec<BaseUse>,
    pub imputed_positions: u64,
    /// CPIC: your pharmacogenes and the recommendations for the medicines that depend on them.
    pub cpic: crate::cpic::CpicResult,
    pub cpic_installed: bool,
    /// ClinPGx clinical annotations whose genotype your file reads.
    pub clinpgx: crate::clinpgx::ClinPgxResult,
    /// DPWG recommendations for your genes.
    pub dpwg: crate::dpwg::DpwgResult,
    /// FDA Table of Pharmacogenetic Associations: the groups of the table you are in.
    pub fda: crate::fda::FdaResult,
    /// CYP2D6 and HLA read from the reads of a BAM or CRAM (None: the file is not an alignment).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_reads: Option<crate::pgx_seq::SeqPgx>,
}

pub fn analyse_drugs(g: &Genome, store: &Store, lang: &str) -> Result<DrugsReport, HealthError> {
    analyse_drugs_reads(g, store, lang, None)
}

/// The same; with the alignment the genome came from, also the genes that need its reads.
pub fn analyse_drugs_reads(g: &Genome, store: &Store, lang: &str, alignment: Option<&dna_seq::AlignmentFile>) -> Result<DrugsReport, HealthError> {
    let (id, db_build) = pick_clinvar(store, g.build).ok_or(HealthError::MissingClinVar)?;
    let conn = store.open(id)?.ok_or(HealthError::MissingClinVar)?;
    let inh = load_inheritance(store)?;
    let orpha_id = format!("orphanet_{lang}");
    let namer = Namer::new(lang, if dna_db::catalog::source(&orpha_id).is_some() { store.open(&orpha_id)? } else { None });
    let acmg = HashSet::new();
    let skip = HashSet::new();
    let to_db = findings::ToDbBuild::load(store, g.build, db_build);
    let opt = MatchOptions { drugs: true, db_build, acmg: &acmg, skip_rsids: &skip, to_db: to_db.as_ref() };
    let rows = load_clinvar_rows(&conn, store, db_build)?;
    let drug_total = rows.iter().filter(|r| Category::from_clinvar(&r.sig) == Category::DrugResponse).count() as u64;
    let (findings, _) = findings::match_rows(g, rows.into_iter(), &inh, &namer, &opt);
    let suffix = if db_build == Build::GRCh38 { "grch38" } else { "grch37" };
    let genes = gene_infos(store, suffix, &findings, &[], &[], &inh, &namer);
    let mut bases_used = vec![BaseUse { id: id.to_string(), version: store.installed(id).map(|i| i.version).unwrap_or_default() }];
    for extra in ["cpic".to_string(), "clinpgx_clinical".to_string(), "dpwg".to_string(), "fda_pgx".to_string(), "imgt_hla".to_string(), "thousand_genomes".to_string(), "gnomad_exomes".to_string(), format!("genes_{suffix}"), "imputation_panel".to_string()] {
        if store.is_current(&extra) && (extra != "imputation_panel" || g.imputed_count() > 0) && (extra != "imgt_hla" || alignment.is_some()) {
            bases_used.push(BaseUse { id: extra.clone(), version: store.installed(&extra).map(|i| i.version).unwrap_or_default() });
        }
    }
    let from_reads = alignment.map(|f| crate::pgx_seq::analyse(f, store));
    let cpic = crate::cpic::analyse_with(g, store, lang, from_reads.as_ref().map(|r| r.calls.as_slice()).unwrap_or(&[]));
    let clinpgx = crate::clinpgx::analyse(g, store, lang, &cpic.calls);
    let dpwg = crate::dpwg::analyse(g, store, lang, &cpic.calls);
    let fda = crate::fda::analyse(g, store, lang, &cpic.calls);
    Ok(DrugsReport {
        clinvar_version: store.installed(id).map(|i| i.version).unwrap_or_default(),
        matched_by_rsid: g.build != db_build,
        chip: g.format.is_chip(),
        listing: g.listing,
        findings,
        drug_total,
        genes,
        bases_used,
        imputed_positions: g.imputed_count() as u64,
        cpic,
        clinpgx,
        dpwg,
        fda,
        cpic_installed: store.is_current("cpic"),
        from_reads,
    })
}
