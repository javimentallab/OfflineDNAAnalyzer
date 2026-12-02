//! Health section: known disease variants (ClinVar), inheritance (ClinGen), the ACMG SF
//! genes and the classic markers. Not a diagnosis: every result tells how far it can be
//! trusted and the interface asks to confirm anything relevant with a clinical test.

pub mod acmg;
pub mod actionability;
pub mod abo;
pub mod archaic;
pub mod classic;
pub mod defences;
pub mod clinpgx;
pub mod cpic;
pub mod dpwg;
pub mod drugs;
pub mod extra;
pub mod findings;
pub mod gencc;
pub mod genes;
pub mod names;
pub mod disease_refs;
pub mod disease_variants;
pub mod medline;
pub mod medline_lead;
pub mod organ_activity;
pub mod phenotypes;
pub mod fda;
pub mod pgx_seq;
pub mod seq_sites;
pub mod rsid_sites;
mod bche;
mod nat2;

use classic::ClassicResult;
use dna_core::{Build, Genome};
use dna_db::{catalog::ACMG_SF_V3_3, Store};
use findings::{ClinVarRow, Coverage, Curation, Finding, Inheritance, MatchOptions};
use names::Namer;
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
    /// A VCF that lists only differences (`Genome::sparse`): a position that is not there is
    /// probably the reference, but cannot be told from a position not read.
    pub sparse: bool,
    /// What a position the file does not list means: taken as the reference (a gVCF, a whole
    /// genome) or not tested (ariants_only).
    pub listing: dna_core::Listing,
    pub findings: Vec<Finding>,
    pub classic: Vec<ClassicResult>,
    pub coverage: Coverage,
    /// Which databases took part, so the interface can say what each one adds.
    pub bases_used: Vec<BaseUse>,
    /// Orphanet exists for the interface language but is not installed.
    pub orphanet_available: Option<String>,
    /// AlphaMissense and CADD findings outside ClinVar.
    pub predictions: Vec<extra::Prediction>,
    pub alphamissense: extra::PredictionSummary,
    pub cadd: extra::PredictionSummary,
    /// Positions deduced by imputation in the analysed genome (0 = normal analysis).
    pub imputed_positions: u64,
    /// Every gene in the results, with what each database says about it.
    pub genes: Vec<genes::GeneInfo>,
    /// GenCC: what many curation groups say about each gene of the results.
    pub gencc: gencc::GenccSection,
    /// ClinGen Actionability: what can be done medically, for each gene of the results.
    pub actionability: actionability::ActionabilitySection,
    /// The ACMG SF v3.3 genes.
    pub acmg_genes: Vec<&'static str>,
    /// The genes of your results that count for ACMG SF (in its recessive genes, only two
    /// copies), for the page's filter.
    pub acmg_in_results: Vec<String>,
    /// MedlinePlus Genetics about the genes of the results (None: not installed).
    pub medlineplus: Option<Vec<medline::MedlineGene>>,
    /// HPO signs and symptoms of the diseases of the results (None: not installed).
    pub hpo: Option<phenotypes::HpoReport>,
    /// Variants inherited from Neanderthals or Denisovans with a studied effect on health
    /// (tab «Archaic variants»).
    pub archaic: archaic::ArchaicSection,
    /// Variants of the host that make the person more resistant or more vulnerable to particular
    /// infections (tab «Defences against infections»).
    pub defences: defences::DefencesSection,
    /// GTEx: your variants that make a gene work more or less in some organ (tab «Activity by
    /// organ»).
    pub organ_activity: organ_activity::OrganSection,
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

/// The ClinVar database that fits the file's build, or the other one (by rsid).
pub(crate) fn pick_clinvar(store: &Store, build: Build) -> Option<(&'static str, Build)> {
    let order: [(&str, Build); 2] = if build == Build::GRCh38 {
        [("clinvar_grch38", Build::GRCh38), ("clinvar_grch37", Build::GRCh37)]
    } else {
        [("clinvar_grch37", Build::GRCh37), ("clinvar_grch38", Build::GRCh38)]
    };
    order.into_iter().find(|(id, _)| store.is_current(id))
}

pub(crate) fn load_inheritance(store: &Store) -> rusqlite::Result<Inheritance> {
    let mut by_gene: HashMap<String, Vec<String>> = HashMap::new();
    let mut curations: HashMap<String, Vec<Curation>> = HashMap::new();
    if let Some(c) = store.open("clingen_validity")? {
        let mut st = c.prepare("SELECT gene, disease, mondo, moi, classification, report FROM gene_validity")?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                r.get::<_, Option<String>>(5)?.unwrap_or_default(),
            ))
        })?;
        for row in rows {
            let (gene, disease, mondo, moi, classification, report) = row?;
            if matches!(classification.as_str(), "Definitive" | "Strong" | "Moderate") {
                let v = by_gene.entry(gene.clone()).or_default();
                if !v.contains(&moi) {
                    v.push(moi.clone());
                }
            }
            curations.entry(gene).or_default().push(Curation { disease, mondo, moi, classification, report });
        }
    }
    // Genes ClinGen has not curated: the inheritance of GenCC's reliable pairs.
    gencc::add_inheritance(store, &curations, &mut by_gene)?;
    for v in curations.values_mut() {
        v.sort_by_key(|c| classification_rank(&c.classification));
    }
    Ok(Inheritance { by_gene, curations })
}

/// Strongest first: ClinGen's levels and GenCC's (`Supportive`, `Animal Model Only`, and
/// `Disputed Evidence` / `Refuted Evidence` as GenCC writes them).
pub(crate) fn classification_rank(c: &str) -> u8 {
    match c.strip_suffix(" Evidence").unwrap_or(c) {
        "Definitive" => 0,
        "Strong" => 1,
        "Moderate" => 2,
        "Supportive" => 3,
        "Limited" => 4,
        "Disputed" => 5,
        "Refuted" => 6,
        "Animal Model Only" => 7,
        "No Known Disease Relationship" => 8,
        _ => 9,
    }
}

/// `lang` is the interface language, for disease names.
pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<HealthReport, HealthError> {
    let (id, db_build) = pick_clinvar(store, g.build).ok_or(HealthError::MissingClinVar)?;
    let conn = store.open(id)?.ok_or(HealthError::MissingClinVar)?;
    let inh = load_inheritance(store)?;
    let orpha_id = format!("orphanet_{lang}");
    let orpha_exists = dna_db::catalog::source(&orpha_id).is_some();
    let namer = Namer::new(lang, if orpha_exists { store.open(&orpha_id)? } else { None });
    let acmg: HashSet<&'static str> = ACMG_SF_V3_3.iter().copied().collect();
    let skip: HashSet<u32> = classic::classic_rsids().into_iter().collect();
    let to_db = findings::ToDbBuild::load(store, g.build, db_build);
    let opt = MatchOptions { drugs: false, db_build, acmg: &acmg, skip_rsids: &skip, to_db: to_db.as_ref() };
    let rows = load_clinvar_rows(&conn, store, db_build)?;
    let (findings, coverage) = findings::match_rows(g, rows.into_iter(), &inh, &namer, &opt);
    health_rest(g, store, lang, id, db_build, &conn, inh, namer, findings, coverage, orpha_id, orpha_exists)
}

/// Every ClinVar row of the database, with frequencies from gnomAD or 1000 Genomes when
/// they are installed (GRCh37).
pub(crate) fn load_clinvar_rows(conn: &rusqlite::Connection, store: &Store, db_build: Build) -> rusqlite::Result<Vec<ClinVarRow>> {
    let mut st = conn.prepare(
        "SELECT chrom, pos, ref, alt, rsid, vid, sig, stars, revstat, conditions, condition_ids, genes, consequence, af, lifted_from FROM variant",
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
                condition_ids: r.get::<_, Option<String>>(10)?.unwrap_or_default(),
                genes: r.get::<_, Option<String>>(11)?.unwrap_or_default(),
                consequence: r.get::<_, Option<String>>(12)?.unwrap_or_default(),
                af: r.get(13)?,
                af_source: None,
                lifted_from: r.get(14)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    // Better frequencies from gnomAD or 1000 Genomes (both on GRCh37; a GRCh38 ClinVar is
    // looked up there through the UCSC chain).
    let mut rows: Vec<ClinVarRow> = rows;
    extra::set_clinvar_frequencies(store, db_build, rows.iter_mut().collect());
    Ok(rows)
}

#[allow(clippy::too_many_arguments)]
fn health_rest(
    g: &Genome,
    store: &Store,
    lang: &str,
    id: &'static str,
    db_build: Build,
    conn: &rusqlite::Connection,
    inh: Inheritance,
    namer: Namer,
    mut findings: Vec<Finding>,
    coverage: Coverage,
    orpha_id: String,
    orpha_exists: bool,
) -> Result<HealthReport, HealthError> {
    // The ACMG SF tag: carriers of one copy in its recessive genes do not count.
    acmg::tag_findings(&mut findings);
    // AlphaMissense and CADD scores for the ClinVar findings.
    let mut wanted: Vec<(u8, u32)> = findings
        .iter()
        .filter_map(|f| dna_core::Chrom::parse(&f.chrom).map(|c| (c.index(), f.pos)))
        .collect();
    wanted.sort();
    wanted.dedup();
    let suffix = if db_build == Build::GRCh38 { "grch38" } else { "grch37" };
    let score = |id: String| -> HashMap<(u8, u32, u8), f32> {
        match store.table(&id) {
            Ok(Some(t)) => t.lookup(&wanted).unwrap_or_default().into_iter().map(|r| ((r.chrom, r.pos, r.alt), r.values[0])).collect(),
            _ => HashMap::new(),
        }
    };
    let am = score(format!("alphamissense_{suffix}"));
    let cadd = score(format!("cadd_{suffix}"));
    for f in &mut findings {
        if let (Some(c), Some(a)) = (dna_core::Chrom::parse(&f.chrom), dna_db::postable::base_code(&f.alternate)) {
            f.alphamissense = am.get(&(c.index(), f.pos, a)).copied();
            f.cadd = cadd.get(&(c.index(), f.pos, a)).copied();
        }
    }
    let clinvar_seen: std::collections::HashSet<(String, u32, String)> =
        findings.iter().map(|f| (f.chrom.clone(), f.pos, f.alternate.clone())).collect();
    let preds = extra::predictions(g, store, &inh, &namer, &clinvar_seen, &|_, moi, z| {
        findings::interpret(findings::Category::Pathogenic, moi, z)
    });
    let to37 = findings::ToDbBuild::load(store, g.build, Build::GRCh37);
    let mut classic = classic::analyse(g, to37.as_ref());
    for c in &mut classic {
        for o in &c.observed {
            let Some(allele) = classic::interest_allele(o.rsid) else { continue };
            // Prefer the entry whose alternate allele is the one of interest, then the best reviewed.
            let row = conn
                .query_row(
                    "SELECT vid, stars, af, chrom, pos, ref, alt FROM variant WHERE rsid=?1
                     ORDER BY (alt = ?2) DESC, stars DESC LIMIT 1",
                    rusqlite::params![o.rsid, allele],
                    |r| {
                        let af: Option<f64> = r.get(2)?;
                        let reference: String = r.get(5)?;
                        let alternate: String = r.get(6)?;
                        let allele_frequency = if alternate == allele {
                            af
                        } else if reference == allele {
                            af.map(|f| 1.0 - f)
                        } else {
                            None
                        };
                        Ok(classic::ClinVarRef {
                            rsid: o.rsid,
                            variation_id: r.get(0)?,
                            stars: r.get::<_, i64>(1)? as u8,
                            allele_frequency,
                            chrom: chrom_name(r.get(3)?),
                            pos: r.get(4)?,
                            allele: allele.to_string(),
                        })
                    },
                )
                .ok();
            if let Some(r) = row {
                c.clinvar.push(r);
            }
        }
        // The level: ClinVar's stars of its variants (the fewest), lowered by the reading.
        let stars = c.clinvar.iter().map(|r| disease_refs::stars_level(r.stars)).reduce(disease_refs::worse);
        c.reliability = stars.map(|s| disease_refs::worse(s, c.reading));
        c.source_level = stars.filter(|s| Some(*s) != c.reliability);
    }
    let mut bases_used = vec![BaseUse { id: id.to_string(), version: store.installed(id).map(|i| i.version).unwrap_or_default() }];
    let extras = [
        "clingen_validity".to_string(),
        orpha_id.clone(),
        "thousand_genomes".to_string(),
        "gnomad_exomes".to_string(),
        format!("alphamissense_{suffix}"),
        format!("cadd_{suffix}"),
        format!("genes_{suffix}"),
        gencc::ID.to_string(),
        actionability::ID.to_string(),
    ];
    let mut extras = extras.to_vec();
    extras.extend(["medlineplus_genetics".to_string(), "hpo".into(), format!("hpo_{}", lang.split('-').next().unwrap_or(lang))]);
    extras.push(organ_activity::ID.into());
    if g.imputed_count() > 0 {
        extras.push("imputation_panel".into());
    }
    match g.build {
        Build::GRCh36 => extras.push("liftover_grch36".into()),
        // Also with ClinVar GRCh38: the frequencies of gnomAD and 1000 Genomes are on GRCh37.
        Build::GRCh38 => extras.push("liftover_grch38".into()),
        _ => {}
    }
    for extra in extras.iter().map(String::as_str) {
        if store.is_current(extra) {
            bases_used.push(BaseUse {
                id: extra.to_string(),
                version: store.installed(extra).map(|i| i.version).unwrap_or_default(),
            });
        }
    }
    let orphanet_available = (orpha_exists && !namer.has_official()).then(|| orpha_id.clone());
    let gene_list = genes::gene_infos(store, suffix, &findings, &preds.items, &classic, &inh, &namer);
    // GenCC and ClinGen Actionability: about the genes of the results.
    let symbols: Vec<String> = gene_list.iter().map(|g| g.symbol.clone()).collect();
    let gencc = gencc::section(store, &symbols, &inh, &namer)?;
    let result_diseases = actionability::result_diseases(conn, &findings, &preds.items, &classic, &inh, &gencc);
    let actionability = actionability::section(store, &symbols, &result_diseases, &namer)?;
    let acmg_in_results = acmg::genes_in_results(&findings, &preds.items, &classic);
    let (medlineplus, hpo) = disease_refs::annotate(store, lang, &orpha_id, &findings, &preds.items, &gene_list);
    Ok(HealthReport {
        clinvar_source: id.to_string(),
        clinvar_version: store.installed(id).map(|i| i.version).unwrap_or_default(),
        clingen_version: store.installed("clingen_validity").map(|i| i.version),
        matched_by_rsid: g.build != db_build,
        chip: g.format.is_chip(),
        sparse: g.sparse,
        listing: g.listing,
        findings,
        classic,
        coverage,
        bases_used,
        orphanet_available,
        predictions: preds.items,
        alphamissense: preds.alphamissense,
        cadd: preds.cadd,
        imputed_positions: g.imputed_count() as u64,
        genes: gene_list,
        gencc,
        actionability,
        acmg_genes: ACMG_SF_V3_3.to_vec(),
        acmg_in_results,
        medlineplus,
        hpo,
        archaic: archaic::section(g, store, lang),
        defences: defences::section(g, conn, to37.as_ref(), lang),
        organ_activity: organ_activity::section(g, store),
    })
}

fn chrom_name(n: u8) -> String {
    match n {
        23 => "X".into(),
        24 => "Y".into(),
        25 => "MT".into(),
        n => n.to_string(),
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_gencc;
