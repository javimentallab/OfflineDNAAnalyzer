//! "Your traits in history": for well-studied variants with a visible effect (eye and skin
//! colour, lactase, diet, immunity), what you carry, where and when each allele appeared and
//! spread according to the articles (`data/variants.tsv`, texts and `data/arrivals.tsv`), how
//! common it was in each world region and period in the ancient genomes of the AADR, and how
//! common it is in each region today (1000 Genomes, HGDP, SGDP). Positions are read on the
//! file's own build (by rsid first).
//!
//! The report holds every region of `dna_core::world` and the whole world: the interface picks
//! the reference region (from the Ancestry result, changeable) without analysing again.

pub mod aadr;
pub mod ancient;
pub mod today;
pub mod variants;
#[cfg(test)]
mod tests;

pub use dna_health::classic::Reliability;
use ancient::{AncientGenomes, AncientResult, Layout};
use dna_core::{Build, Genome};
use dna_db::Store;
use dna_health::BaseUse;
use serde::Serialize;
use std::collections::BTreeMap;
use today::Today;

/// Date of the embedded tables (variants, texts, arrivals, present-day populations).
pub const TABLES_VERSION: &str = "2026-11-18";

/// Layout of the report: 2 = world regions and equal periods (the reports saved before have no
/// `format` and were centred on the Iberian Peninsula).
pub const REPORT_FORMAT: u32 = 2;

#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    #[error("the ancient genomes (AADR) are not installed")]
    MissingAadr,
    #[error("{0}")]
    Aadr(#[from] dna_db::aadr::AadrError),
}

#[derive(Clone, Debug, Serialize)]
pub struct Reference {
    pub label: String,
    pub url: String,
}

/// Who brought the allele to a region, and when, according to the articles.
#[derive(Clone, Debug, Serialize)]
pub struct Arrival {
    pub region: String,
    /// hunter_gatherers, farmers or steppe.
    pub people: String,
    /// Calendar year (negative = BC), None when the articles do not date it.
    pub year: Option<i32>,
    pub references: Vec<Reference>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VariantResult {
    pub id: String,
    pub rsid: u32,
    pub gene: String,
    pub chrom: u8,
    pub pos37: u32,
    pub reference: String,
    pub alt: String,
    /// The allele whose history is told.
    pub allele: String,
    pub category: String,
    /// Your genotype (plus strand), copies of the allele, deduced by imputation.
    pub genotype: String,
    pub copies: u8,
    pub imputed: bool,
    /// Not listed in a VCF of differences: taken as the reference, not read.
    pub assumed_reference: bool,
    pub title: String,
    #[serde(rename = "trait")]
    pub trait_text: String,
    pub history: String,
    pub note: String,
    /// The texts are the English ones: this language has none yet.
    pub untranslated: bool,
    /// Articles tab: how well the articles date where and when the allele appeared and spread,
    /// and that after your file.
    pub evidence: Reliability,
    pub study_reliability: Reliability,
    pub study_reasons: Vec<String>,
    pub references: Vec<Reference>,
    /// Regions where an article says who brought it and when.
    pub arrivals: Vec<Arrival>,
    /// AADR tab: frequencies by region and period, and how far each region can be trusted
    /// (None when the AADR is not installed).
    pub aadr: Option<AncientResult>,
    /// 1000 Genomes, HGDP and SGDP tabs.
    pub today: Option<Today>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Epoch {
    pub id: String,
    /// Calendar years (negative = BC); None = open.
    pub start: Option<i32>,
    pub end: Option<i32>,
    /// The same limits in years before present: older (None = open) and younger (0 = today).
    pub older: Option<u32>,
    pub younger: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct People {
    pub id: String,
    /// Where they came from: longitude, latitude.
    pub from: [f64; 2],
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneLoc {
    pub symbol: String,
    pub chrom: u8,
    pub start: u32,
    pub end: u32,
    /// Ids of the variants of the section in this gene.
    pub variants: Vec<String>,
}

/// A variant of the table that the file does not read: which, in what gene and at what rsID
/// (said above the tabs, which leave it out).
#[derive(Clone, Debug, Serialize)]
pub struct UnreadSnp {
    pub id: String,
    pub gene: String,
    pub rsid: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct HistoryReport {
    /// [`REPORT_FORMAT`].
    pub format: u32,
    pub chip: bool,
    pub build: Build,
    /// Positions deduced by imputation in the analysed genome (0 = normal analysis).
    pub imputed_positions: u64,
    /// Ancient people with quality data in the AADR (before choosing regions and periods).
    pub aadr_samples: u32,
    /// The regions of `dna_core::world`, in order.
    pub regions: Vec<String>,
    pub epochs: Vec<Epoch>,
    pub peoples: Vec<People>,
    /// Places of the globe, shared by every variant (`points` of each variant point here).
    pub places: Vec<ancient::Place>,
    pub variants: Vec<VariantResult>,
    /// Variants of the table that the file does not read.
    pub unread: Vec<String>,
    pub unread_titles: Vec<String>,
    /// The gene and rsID of each of `unread`, in the same order (absent in reports saved
    /// before 2-dic).
    pub unread_snps: Vec<UnreadSnp>,
    pub thousand_genomes_installed: bool,
    pub panel_installed: bool,
    pub hgdp_installed: bool,
    pub sgdp_installed: bool,
    pub genes: Vec<GeneLoc>,
    pub genes_installed: bool,
    pub bases_used: Vec<BaseUse>,
}

/// GRCh37 positions the imputation should keep even when it deduces the reference genotype.
pub fn imputation_sites() -> Vec<(u8, u32)> {
    variants::table().iter().map(|v| (v.snp.chrom, v.snp.pos37)).collect()
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<HistoryReport, HistoryError> {
    // The same AADR as "Ancient populations" (see `aadr`).
    let aadr = aadr::AadrGenomes::open(store)?.ok_or(HistoryError::MissingAadr)?;
    Ok(analyse_with(g, store, lang, &aadr))
}

fn refs(list: &[(String, String)]) -> Vec<Reference> {
    list.iter().map(|(label, doi)| Reference { label: label.clone(), url: format!("https://doi.org/{doi}") }).collect()
}

/// The continents of the 1000 Genomes sites table for one variant.
fn continents(recs: &[dna_db::postable::Record], v: &variants::VariantDef) -> Option<Vec<(String, f64)>> {
    let ref_code = dna_db::postable::base_code(&v.snp.reference.to_string())?;
    let at: Vec<_> = recs.iter().filter(|r| r.chrom == v.snp.chrom && r.pos == v.snp.pos37 && r.reference == ref_code).collect();
    if at.is_empty() {
        return None;
    }
    let allele = dna_db::postable::base_code(&v.allele.to_string())?;
    // A continent without a figure in 1000 Genomes is left out (not 0, not NaN), as in the
    // Neanderthal section.
    Some(
        dna_db::big::KG_POPS
            .iter()
            .enumerate()
            .filter_map(|(k, p)| {
                let label = p.trim_end_matches("_AF").trim_end_matches("AF");
                let label = if label.is_empty() { "ALL" } else { label };
                let value = |r: &&dna_db::postable::Record| Some(r.values.get(k).copied()? as f64).filter(|x| x.is_finite());
                let f = if allele == ref_code {
                    1.0 - at.iter().map(value).sum::<Option<f64>>()?
                } else {
                    match at.iter().find(|r| r.alt == allele) {
                        Some(r) => value(r)?,
                        None => 0.0,
                    }
                };
                Some((label.to_string(), f.clamp(0.0, 1.0)))
            })
            .collect(),
    )
}

pub fn analyse_with(g: &Genome, store: &Store, lang: &str, aadr: &dyn AncientGenomes) -> HistoryReport {
    let table = variants::table();
    // What the file says of each variant.
    let mut read = Vec::new();
    let mut unread = Vec::new();
    let mut unread_titles = Vec::new();
    let mut unread_snps = Vec::new();
    for v in table {
        match dna_traits::snp::read(g, &v.snp) {
            Some(c) if c.genotype.chars().count() == 2 => read.push((v, c)),
            _ => {
                unread.push(v.id.clone());
                unread_titles.push(variants::text_of(lang, &v.id).0[0].clone());
                unread_snps.push(UnreadSnp { id: v.id.clone(), gene: v.snp.gene.to_string(), rsid: v.snp.rsid });
            }
        }
    }
    // The AADR at those positions.
    let sites: Vec<(u8, u32)> = read.iter().map(|(v, _)| (v.snp.chrom, v.snp.pos37)).collect();
    // A data set that cannot be read says nothing of any position (not "not in the AADR").
    let calls = aadr.calls(&sites).ok();
    let samples = aadr.samples();
    let layout = Layout::new(samples);
    // Today: 1000 Genomes sites, and the populations of 1000 Genomes, HGDP and SGDP.
    let kg = store.table(today::SITES).ok().flatten().and_then(|t| {
        let mut w = sites.clone();
        w.sort();
        w.dedup();
        t.lookup(&w).ok()
    });
    let sources = today::Sources::read(store, &read.iter().map(|(v, _)| *v).collect::<Vec<_>>());

    let mut out = Vec::new();
    for (i, (v, c)) in read.iter().enumerate() {
        let copies = c.genotype.chars().filter(|x| *x == v.allele).count() as u8;
        let ([title, trait_text, history, note], untranslated) = variants::text_of(lang, &v.id);
        let mut study_reasons = vec![format!("evidence_{}", key(v.evidence))];
        let mut study_reliability = v.evidence;
        if c.imputed {
            study_reasons.push("imputed".into());
            study_reliability = study_reliability.lower();
        }
        let a = match calls.as_ref().map(|c| &c[i]) {
            Some(Some(sc)) => ancient::frequencies(&layout, samples, sc, v.allele, c.imputed),
            Some(None) => ancient::not_found(c.imputed),
            None => ancient::read_failed(c.imputed),
        };
        let today = sources.today(&v.id, kg.as_ref().and_then(|recs| continents(recs, v)));
        out.push(VariantResult {
            id: v.id.clone(),
            rsid: v.snp.rsid,
            gene: v.snp.gene.to_string(),
            chrom: v.snp.chrom,
            pos37: v.snp.pos37,
            reference: v.snp.reference.to_string(),
            alt: v.snp.alt.to_string(),
            allele: v.allele.to_string(),
            category: v.category.clone(),
            genotype: c.genotype.clone(),
            copies,
            imputed: c.imputed,
            assumed_reference: c.assumed_reference,
            title,
            trait_text,
            history,
            note,
            untranslated,
            evidence: v.evidence,
            study_reliability,
            study_reasons,
            references: refs(&v.references),
            arrivals: v.arrivals.iter().map(|a| Arrival { region: a.region.clone(), people: a.people.clone(), year: a.year, references: refs(&a.references) }).collect(),
            aadr: Some(a),
            today,
        });
    }
    // Carried first, then by table order.
    out.sort_by_key(|v| (v.copies == 0, table.iter().position(|t| t.id == v.id)));

    let genes_db = store.open("genes_grch37").ok().flatten().and_then(|c| dna_db::genes::GeneIndex::load(&c).ok());
    let mut genes: BTreeMap<String, GeneLoc> = BTreeMap::new();
    if let Some(idx) = &genes_db {
        for v in &out {
            if let Some((chrom, start, end)) = idx.locate(&v.gene) {
                genes.entry(v.gene.clone()).or_insert(GeneLoc { symbol: v.gene.clone(), chrom, start, end, variants: vec![] }).variants.push(v.id.clone());
            }
        }
    }

    let mut bases_used = vec![BaseUse { id: "history_table".into(), version: TABLES_VERSION.into() }];
    let mut optional = vec!["aadr", today::SITES, "hgdp", "sgdp", "genes_grch37"];
    if store.is_current("imputation_panel") || g.imputed_count() > 0 {
        optional.push("imputation_panel");
    }
    for id in optional {
        if store.is_current(id) {
            bases_used.push(BaseUse { version: store.installed(id).map(|i| i.version).unwrap_or_default(), id: id.into() });
        }
    }
    HistoryReport {
        format: REPORT_FORMAT,
        chip: g.format.is_chip(),
        build: g.build,
        imputed_positions: g.imputed_count() as u64,
        aadr_samples: samples.len() as u32,
        regions: ancient::region_ids().into_iter().map(String::from).collect(),
        epochs: ancient::EPOCHS
            .iter()
            .map(|(id, a, b, older, younger)| Epoch { id: id.to_string(), start: (*a != i32::MIN).then_some(*a), end: (*b != 1950).then_some(*b), older: *older, younger: *younger })
            .collect(),
        peoples: variants::PEOPLES.iter().map(|(id, from)| People { id: id.to_string(), from: *from }).collect(),
        places: layout.places,
        variants: out,
        unread,
        unread_titles,
        unread_snps,
        thousand_genomes_installed: kg.is_some(),
        panel_installed: store.is_current("imputation_panel"),
        hgdp_installed: store.is_current("hgdp"),
        sgdp_installed: store.is_current("sgdp"),
        genes: genes.into_values().collect(),
        genes_installed: genes_db.is_some(),
        bases_used,
    }
}

fn key(r: Reliability) -> &'static str {
    match r {
        Reliability::Good => "good",
        Reliability::Fair => "fair",
        Reliability::Poor => "poor",
    }
}
