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

/// Texts of the Medicines section in `lang`, from their English originals, as an analysis in
/// that language writes them: to show a saved result in another language without analysing it
/// again. `kind` says which texts they are (each source translates in its own way):
/// `cpic`, `clinpgx` (annotation texts), `clinpgx_name` (medicines and diseases of ClinPGx),
/// `dpwg`, `fda` (medicines and groups) and `fda_text` (descriptions). An unknown kind gives the
/// texts back unchanged.
pub fn translate(lang: &str, kind: &str, texts: &[String]) -> Vec<String> {
    let lang = lang.split('-').next().unwrap_or(lang);
    match kind {
        "cpic" => {
            let m = crate::cpic::translations(lang);
            texts.iter().map(|t| crate::cpic::tr(&m, t)).collect()
        }
        "clinpgx" | "clinpgx_name" => {
            let m = crate::clinpgx::translations(lang);
            texts.iter().map(|t| if kind == "clinpgx" { crate::clinpgx::tr_text(&m, t) } else { crate::clinpgx::tr_word(&m, t) }).collect()
        }
        "dpwg" => {
            let m = crate::dpwg::translations(lang);
            texts.iter().map(|t| crate::dpwg::tr(&m, t)).collect()
        }
        "fda" | "fda_text" => {
            let m = crate::fda::translations(lang);
            texts.iter().map(|t| if kind == "fda" { crate::fda::tr(&m, t) } else { crate::fda::tr_text(&m, t) }).collect()
        }
        _ => texts.to_vec(),
    }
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

#[cfg(test)]
mod translate_tests {
    use super::translate;

    fn one(lang: &str, kind: &str, text: &str) -> String {
        translate(lang, kind, &[text.to_string()]).remove(0)
    }

    /// The same texts an analysis in that language writes, from the English originals.
    #[test]
    fn translates_from_the_english_originals() {
        assert_eq!(one("es", "cpic", "Typical myopathy risk and statin exposure."), "Riesgo de miopatía y exposición a estatinas habituales.");
        assert_eq!(one("es", "clinpgx_name", "Asthma"), "Asma");
        assert_eq!(
            one("es", "fda_text", "Results in higher systemic concentrations.  Refer to FDA labeling for specific dosing recommendations."),
            "Aumenta las concentraciones sistémicas. Las recomendaciones de dosis concretas están en la ficha técnica de la FDA."
        );
        assert_eq!(one("es", "fda", "Warfarin"), "Warfarina");
        assert_eq!(one("es-ES", "fda", "Warfarin"), "Warfarina");
        // DPWG also knows the names of ClinPGx and CPIC.
        assert_eq!(one("es", "dpwg", "(R)-methadone"), "(R)-metadona");
        // DPWG gives the program's own summary, in English too.
        assert_eq!(one("en", "dpwg", "[texto de la KNMP retirado]"), "Eliglustat is contraindicated; do not use it.");
        assert_eq!(one("es", "dpwg", "[texto de la KNMP retirado]"), "El eliglustat está contraindicado; no usarlo.");
        // In English, or with no table, the original.
        assert_eq!(one("en", "fda", "Warfarin"), "Warfarin");
        assert_eq!(one("xx", "cpic", "Typical myopathy risk and statin exposure."), "Typical myopathy risk and statin exposure.");
        // Every language of the program has its CPIC and DPWG tables.
        for lang in dna_core::LANGUAGES.iter().filter(|l| **l != "en") {
            assert_ne!(one(lang, "cpic", "Typical myopathy risk and statin exposure."), "Typical myopathy risk and statin exposure.", "{lang}");
            assert_ne!(one(lang, "dpwg", "[texto de la KNMP retirado]"), "[texto de la KNMP retirado]", "{lang}");
        }
        assert_eq!(one("es", "unknown", "Warfarin"), "Warfarin");
    }

    /// With real databases: the English originals a Spanish analysis keeps are the texts of an
    /// English analysis, and translating them gives the Spanish texts back. `DNA_DATA_DIR` (a
    /// folder with CPIC, ClinPGx and DPWG) and `DNA_FILE` (a raw file):
    /// `cargo test -p dna-health originals_are_the_english_analysis -- --ignored`.
    #[test]
    #[ignore]
    fn originals_are_the_english_analysis() {
        let store = dna_db::Store::new(std::env::var("DNA_DATA_DIR").expect("DNA_DATA_DIR")).unwrap();
        let parsed = dna_core::reader::read_path(std::path::Path::new(&std::env::var("DNA_FILE").expect("DNA_FILE"))).unwrap();
        let g = dna_core::Genome::from_parsed(parsed);
        // As analyse_drugs, without ClinVar (not needed here).
        struct Part {
            cpic: crate::cpic::CpicResult,
            clinpgx: crate::clinpgx::ClinPgxResult,
            dpwg: crate::dpwg::DpwgResult,
        }
        let run = |lang: &str| {
            let cpic = crate::cpic::analyse(&g, &store, lang);
            Part { clinpgx: crate::clinpgx::analyse(&g, &store, lang, &cpic.calls), dpwg: crate::dpwg::analyse(&g, &store, lang, &cpic.calls), cpic }
        };
        let (es, en) = (run("es"), run("en"));
        eprintln!("CPIC {} recommendations, ClinPGx {}, DPWG {}", es.cpic.recommendations.len(), es.clinpgx.findings.len(), es.dpwg.findings.len());
        let back = |kind: &str, en: &str| one("es", kind, en);
        let mut checked = 0;

        // CPIC: the recommendations in both, by their English medicine and population.
        assert_eq!(es.cpic.recommendations.len(), en.cpic.recommendations.len());
        for r in &es.cpic.recommendations {
            let o = r.en.clone().unwrap_or_else(|| crate::cpic::RecommendationEn { drug: r.drug.clone(), implications: r.implications.clone(), recommendation: r.recommendation.clone(), comments: r.comments.clone() });
            let e = en.cpic.recommendations.iter().find(|x| x.drug == o.drug && x.population == r.population && x.applies_to == r.applies_to).expect("same recommendation");
            assert_eq!((&e.implications, &e.recommendation, &e.comments), (&o.implications, &o.recommendation, &o.comments));
            assert_eq!(back("cpic", &o.recommendation), r.recommendation);
            assert_eq!(back("cpic", &o.drug), r.drug);
            checked += 1;
        }
        for (c, e) in es.cpic.calls.iter().zip(&en.cpic.calls) {
            let o = es.cpic.consultation_en.get(&c.gene).cloned().or(c.consultation.clone());
            assert_eq!(o, e.consultation, "{}", c.gene);
            if let Some(o) = o {
                assert_eq!(Some(back("cpic", &o)), c.consultation);
                checked += 1;
            }
        }
        assert!(en.cpic.consultation_en.is_empty() && en.cpic.recommendations.iter().all(|r| r.en.is_none()));

        // ClinPGx.
        for (f, e) in es.clinpgx.findings.iter().zip(&en.clinpgx.findings) {
            assert_eq!(f.id, e.id);
            assert_eq!(f.phenotypes_en.as_ref().unwrap_or(&f.phenotypes), &e.phenotypes);
            assert_eq!(f.drugs_en.as_ref().unwrap_or(&f.drugs), &e.drugs);
            for (t, te) in f.texts.iter().zip(&e.texts) {
                let o = t.text_en.clone().unwrap_or(t.text.clone());
                assert_eq!(o, te.text);
                assert_eq!(back("clinpgx", &o), t.text);
                checked += 1;
            }
        }

        // DPWG: in English too the texts are the program's summaries, with the originals kept.
        let originals = |f: &crate::dpwg::DpwgFinding| {
            f.en.clone().unwrap_or(crate::dpwg::DpwgEn {
                drugs: f.drug.split(", ").map(str::to_string).collect(),
                description: f.description.clone(),
                recommendation: f.recommendation.clone(),
                alt: f.alt.clone(),
                evidence: f.evidence.clone(),
                relevance: f.relevance.clone(),
            })
        };
        for f in &es.dpwg.findings {
            let o = originals(f);
            let e = en.dpwg.findings.iter().find(|x| x.guideline == f.guideline && x.label == f.label && originals(x).recommendation == o.recommendation).expect("same finding");
            assert_eq!(originals(e), o);
            assert_eq!(back("dpwg", &o.recommendation), f.recommendation);
            assert_eq!(one("en", "dpwg", &o.recommendation), e.recommendation);
            checked += 1;
        }
        let no_change = es.dpwg.no_change_en.clone().unwrap_or(es.dpwg.no_change.clone());
        let mut sorted = no_change.clone();
        sorted.sort();
        assert_eq!(sorted, en.dpwg.no_change);
        eprintln!("checked {checked} texts");
        assert!(checked > 0);
    }
}
