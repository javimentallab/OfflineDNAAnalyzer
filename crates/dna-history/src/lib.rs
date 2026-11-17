//! "Your traits in history": for well-studied variants with a visible effect (eye and skin
//! colour, lactase, diet, immunity), what you carry, when and with which people each allele
//! reached the Iberian Peninsula according to the articles (`data/variants.tsv`), and how
//! common it was in each period and region in the ancient genomes of the AADR, next to its
//! frequency today (1000 Genomes). Positions are read on the file's own build (by rsid first).

pub mod aadr;
pub mod ancient;
pub mod variants;
#[cfg(test)]
mod tests;

pub use dna_health::classic::Reliability;
use ancient::{AncientGenomes, AncientResult};
use dna_core::{Build, Format, Genome};
use dna_db::Store;
use dna_health::BaseUse;
use serde::Serialize;
use std::collections::BTreeMap;

/// Date of the embedded tables (variants, texts, regions).
pub const TABLES_VERSION: &str = "2026-11-17";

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

/// Frequency of the allele today, from 1000 Genomes.
#[derive(Clone, Debug, Serialize)]
pub struct Today {
    /// 1000 Genomes sites: all, East Asia, Americas, Africa, Europe, South Asia.
    pub continents: Option<Vec<(String, f64)>>,
    /// Phased haplotypes (imputation panel): European populations of 1000 Genomes, with the
    /// number of people (IBS = Spain).
    pub populations: Option<Vec<(String, f64, u32)>>,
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
    pub title: String,
    #[serde(rename = "trait")]
    pub trait_text: String,
    pub history: String,
    pub note: String,
    /// The texts are the English ones: this language has none yet.
    pub untranslated: bool,
    /// Studies tab: how well the articles date the arrival, and that after your file.
    pub evidence: Reliability,
    pub study_reliability: Reliability,
    pub study_reasons: Vec<String>,
    pub peoples: Vec<String>,
    pub year: Option<i32>,
    pub references: Vec<Reference>,
    /// AADR tab: frequencies by period and region (None when the AADR is not installed).
    pub aadr: Option<AncientResult>,
    pub aadr_reliability: Reliability,
    pub aadr_reasons: Vec<String>,
    /// 1000 Genomes tab.
    pub today: Option<Today>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Epoch {
    pub id: String,
    /// Calendar years (negative = BC); None = open.
    pub start: Option<i32>,
    pub end: Option<i32>,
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

#[derive(Clone, Debug, Serialize)]
pub struct HistoryReport {
    pub chip: bool,
    pub build: Build,
    /// Positions deduced by imputation in the analysed genome (0 = normal analysis).
    pub imputed_positions: u64,
    /// Ancient people with quality data in the AADR (before choosing regions and periods).
    pub aadr_samples: u32,
    pub regions: Vec<String>,
    pub epochs: Vec<Epoch>,
    pub peoples: Vec<People>,
    pub variants: Vec<VariantResult>,
    /// Variants of the table that the file does not read.
    pub unread: Vec<String>,
    pub unread_titles: Vec<String>,
    pub thousand_genomes_installed: bool,
    pub panel_installed: bool,
    pub genes: Vec<GeneLoc>,
    pub genes_installed: bool,
    pub bases_used: Vec<BaseUse>,
}

/// GRCh37 positions the imputation should keep even when it deduces the reference genotype.
pub fn imputation_sites() -> Vec<(u8, u32)> {
    variants::table().iter().map(|v| (v.snp.chrom, v.snp.pos37)).collect()
}

fn lower(r: Reliability) -> Reliability {
    match r {
        Reliability::Good => Reliability::Fair,
        _ => Reliability::Poor,
    }
}

/// How far the curve of the peninsula can be trusted: people with data and periods covered.
pub fn judge_aadr(a: &AncientResult, imputed: bool) -> (Reliability, Vec<String>) {
    let mut reasons = Vec::new();
    let mut r = if !a.found {
        reasons.push("not_in_aadr".into());
        Reliability::Poor
    } else if a.iberia_n >= 100 && a.iberia_epochs >= 4 {
        reasons.push("iberia_large".into());
        Reliability::Good
    } else if a.iberia_n >= 30 {
        reasons.push("iberia_medium".into());
        Reliability::Fair
    } else {
        reasons.push("iberia_small".into());
        Reliability::Poor
    };
    if imputed {
        reasons.push("imputed".into());
        r = lower(r);
    }
    (r, reasons)
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<HistoryReport, HistoryError> {
    // The same AADR as "Ancient populations" (see `aadr`).
    let aadr = aadr::AadrGenomes::open(store)?.ok_or(HistoryError::MissingAadr)?;
    Ok(analyse_with(g, store, lang, &aadr))
}

pub fn analyse_with(g: &Genome, store: &Store, lang: &str, aadr: &dyn AncientGenomes) -> HistoryReport {
    let table = variants::table();
    // What the file says of each variant.
    let mut read = Vec::new();
    let mut unread = Vec::new();
    let mut unread_titles = Vec::new();
    for v in table {
        match dna_traits::snp::read(g, &v.snp) {
            Some(c) if c.genotype.chars().count() == 2 => read.push((v, c)),
            _ => {
                unread.push(v.id.clone());
                unread_titles.push(variants::text_of(lang, &v.id).0[0].clone());
            }
        }
    }
    // The AADR at those positions.
    let sites: Vec<(u8, u32)> = read.iter().map(|(v, _)| (v.snp.chrom, v.snp.pos37)).collect();
    let calls = aadr.calls(&sites);
    let samples = aadr.samples();
    // 1000 Genomes today.
    let kg = store.table("thousand_genomes").ok().flatten().and_then(|t| {
        let mut w = sites.clone();
        w.sort();
        w.dedup();
        t.lookup(&w).ok()
    });
    let panel = panel_frequencies(store, &read.iter().map(|(v, _)| *v).collect::<Vec<_>>());

    let mut out = Vec::new();
    for (i, (v, c)) in read.iter().enumerate() {
        let copies = c.genotype.chars().filter(|x| *x == v.allele).count() as u8;
        let ([title, trait_text, history, note], untranslated) = variants::text_of(lang, &v.id);
        let mut study_reasons = vec![format!("evidence_{}", key(v.evidence))];
        let mut study_reliability = v.evidence;
        if c.imputed {
            study_reasons.push("imputed".into());
            study_reliability = lower(study_reliability);
        }
        let a = match &calls[i] {
            Some(sc) => ancient::frequencies(samples, sc, v.allele),
            None => ancient::not_found(),
        };
        let (aadr_reliability, aadr_reasons) = judge_aadr(&a, c.imputed);
        let continents = kg.as_ref().and_then(|recs| {
            let ref_code = dna_db::postable::base_code(&v.snp.reference.to_string())?;
            let at: Vec<_> = recs.iter().filter(|r| r.chrom == v.snp.chrom && r.pos == v.snp.pos37 && r.reference == ref_code).collect();
            if at.is_empty() {
                return None;
            }
            let allele = dna_db::postable::base_code(&v.allele.to_string())?;
            Some(
                dna_db::big::KG_POPS
                    .iter()
                    .enumerate()
                    .map(|(k, p)| {
                        let label = p.trim_end_matches("_AF").trim_end_matches("AF");
                        let label = if label.is_empty() { "ALL" } else { label };
                        let f = if allele == ref_code {
                            1.0 - at.iter().map(|r| r.values[k] as f64).filter(|x| x.is_finite()).sum::<f64>()
                        } else {
                            at.iter().find(|r| r.alt == allele).map(|r| r.values[k] as f64).unwrap_or(0.0)
                        };
                        (label.to_string(), f.clamp(0.0, 1.0))
                    })
                    .collect(),
            )
        });
        let populations = panel.get(&v.id).cloned();
        let today = (continents.is_some() || populations.is_some()).then_some(Today { continents, populations });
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
            title,
            trait_text,
            history,
            note,
            untranslated,
            evidence: v.evidence,
            study_reliability,
            study_reasons,
            peoples: v.peoples.clone(),
            year: v.year,
            references: v.references.iter().map(|(label, doi)| Reference { label: label.clone(), url: format!("https://doi.org/{doi}") }).collect(),
            aadr: Some(a),
            aadr_reliability,
            aadr_reasons,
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
    let mut optional = vec!["aadr".to_string(), "thousand_genomes".to_string(), "genes_grch37".to_string()];
    if !panel.is_empty() || g.imputed_count() > 0 {
        optional.push("imputation_panel".into());
    }
    for id in optional {
        if store.is_current(&id) {
            bases_used.push(BaseUse { version: store.installed(&id).map(|i| i.version).unwrap_or_default(), id });
        }
    }
    HistoryReport {
        chip: g.format != Format::Vcf,
        build: g.build,
        imputed_positions: g.imputed_count() as u64,
        aadr_samples: samples.len() as u32,
        regions: ancient::region_ids().into_iter().map(String::from).collect(),
        epochs: ancient::EPOCHS
            .iter()
            .map(|(id, a, b)| Epoch { id: id.to_string(), start: (*a != i32::MIN).then_some(*a), end: (*b != 1950).then_some(*b) })
            .collect(),
        peoples: variants::PEOPLES.iter().map(|(id, from)| People { id: id.to_string(), from: *from }).collect(),
        variants: out,
        unread,
        unread_titles,
        thousand_genomes_installed: kg.is_some(),
        panel_installed: store.is_current("imputation_panel"),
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

/// Populations of 1000 Genomes shown for today (Spain first), from the phased haplotypes.
const PANEL_POPS: [&str; 5] = ["IBS", "TSI", "CEU", "GBR", "FIN"];

/// Frequency of each variant's allele in the European populations of the imputation panel.
fn panel_frequencies(store: &Store, list: &[&variants::VariantDef]) -> BTreeMap<String, Vec<(String, f64, u32)>> {
    let mut out = BTreeMap::new();
    if !store.is_current("imputation_panel") {
        return out;
    }
    let pops = dna_archaic::reference::sample_pops();
    let dir = store.panel_dir("imputation_panel");
    let mut by_chrom: BTreeMap<u8, Vec<&variants::VariantDef>> = BTreeMap::new();
    for v in list {
        by_chrom.entry(v.snp.chrom).or_default().push(v);
    }
    for (chrom, vs) in by_chrom {
        let Ok(mut panel) = dna_db::panel::Panel::open(&dir, chrom) else { continue };
        if panel.n_haps != pops.len() * 2 {
            return BTreeMap::new();
        }
        for v in vs {
            let (Some(r), Some(a)) = (dna_db::postable::base_code(&v.snp.reference.to_string()), dna_db::postable::base_code(&v.snp.alt.to_string())) else { continue };
            let from = panel.sites.partition_point(|s| s.pos < v.snp.pos37);
            let Some(j) = (from..panel.sites.len()).take_while(|&j| panel.sites[j].pos == v.snp.pos37).find(|&j| panel.sites[j].reference == r && panel.sites[j].alt == a) else { continue };
            let Ok(bits) = panel.site_bits(j) else { continue };
            let mut row = Vec::new();
            for p in PANEL_POPS {
                let (mut alt, mut haps) = (0u32, 0u32);
                for (s, pop) in pops.iter().enumerate() {
                    if *pop != p {
                        continue;
                    }
                    for h in [2 * s, 2 * s + 1] {
                        haps += 1;
                        alt += dna_db::panel::bit(bits, h) as u32;
                    }
                }
                if haps == 0 {
                    continue;
                }
                let f_alt = alt as f64 / haps as f64;
                let f = if v.allele == v.snp.alt { f_alt } else { 1.0 - f_alt };
                row.push((p.to_string(), f, haps / 2));
            }
            out.insert(v.id.clone(), row);
        }
    }
    out
}
