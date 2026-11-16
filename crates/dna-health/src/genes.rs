//! Per gene: what each database says about the genes found in the results, so every
//! database can have its own tab and a gene can be followed across all of them.

use crate::classic::ClassicResult;
use crate::extra::Prediction;
use crate::findings::{Finding, GeneDisease, Inheritance};
use crate::names::Namer;
use dna_db::postable::base_code;
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Serialize)]
pub struct OrphaDisease {
    pub code: String,
    pub name: String,
}

/// One of your variants in the gene, with its population frequencies.
#[derive(Clone, Debug, Serialize)]
pub struct GeneVariant {
    pub chrom: String,
    pub pos: u32,
    pub rsid: Option<i64>,
    pub reference: String,
    pub alternate: String,
    pub genotype: String,
    /// Which tab it comes from: `clinvar`, `alphamissense`, `cadd`, `classic`.
    pub from: String,
    /// 1000 Genomes: all, East Asia, Americas, Africa, Europe, South Asia.
    pub kg: Option<Vec<f32>>,
    /// gnomAD exomes: all, African, American, Ashkenazi, East Asian, Finnish, European, South Asian.
    pub gnomad: Option<Vec<f32>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneInfo {
    pub symbol: String,
    /// Chromosome, start and end (RefSeq genes).
    pub location: Option<(String, u32, u32)>,
    pub clingen: Vec<GeneDisease>,
    pub orphanet: Vec<OrphaDisease>,
    pub variants: Vec<GeneVariant>,
}

fn chrom_name(n: u8) -> String {
    match n {
        23 => "X".into(),
        24 => "Y".into(),
        25 => "MT".into(),
        n => n.to_string(),
    }
}

fn entry<'a>(genes: &'a mut BTreeMap<String, GeneInfo>, g: &str) -> &'a mut GeneInfo {
    genes.entry(g.to_string()).or_insert_with(|| GeneInfo {
        symbol: g.to_string(),
        location: None,
        clingen: vec![],
        orphanet: vec![],
        variants: vec![],
    })
}

fn add_orpha(gi: &mut GeneInfo, code: Option<&String>, name: Option<&String>) {
    if let (Some(c), Some(n)) = (code, name) {
        if !gi.orphanet.iter().any(|o| &o.code == c) {
            gi.orphanet.push(OrphaDisease { code: c.clone(), name: n.clone() });
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn gene_infos(
    store: &Store,
    suffix: &str,
    findings: &[Finding],
    predictions: &[Prediction],
    classic: &[ClassicResult],
    inh: &Inheritance,
    namer: &Namer,
) -> Vec<GeneInfo> {
    let mut genes: BTreeMap<String, GeneInfo> = BTreeMap::new();
    for f in findings {
        for g in &f.genes {
            let gi = entry(&mut genes, g);
            gi.variants.push(GeneVariant {
                chrom: f.chrom.clone(),
                pos: f.pos,
                rsid: f.rsid,
                reference: f.reference.clone(),
                alternate: f.alternate.clone(),
                genotype: f.genotype.clone(),
                from: "clinvar".into(),
                kg: None,
                gnomad: None,
            });
            for c in &f.conditions {
                add_orpha(gi, c.orpha_code.as_ref(), c.local.as_ref().or(Some(&c.en)));
            }
        }
    }
    for p in predictions {
        for g in &p.genes {
            let gi = entry(&mut genes, g);
            let from = match p.source {
                crate::extra::Predictor::AlphaMissense => "alphamissense",
                crate::extra::Predictor::Cadd => "cadd",
            };
            gi.variants.push(GeneVariant {
                chrom: p.chrom.clone(),
                pos: p.pos,
                rsid: p.rsid.map(|r| r as i64),
                reference: p.reference.clone(),
                alternate: p.alternate.clone(),
                genotype: p.genotype.clone(),
                from: from.into(),
                kg: None,
                gnomad: None,
            });
        }
    }
    for c in classic {
        for g in c.gene.split('/') {
            let gi = entry(&mut genes, g);
            for cv in &c.clinvar {
                let genotype = c.observed.iter().find(|o| o.rsid == cv.rsid).map(|o| o.genotype.clone()).unwrap_or_default();
                gi.variants.push(GeneVariant {
                    chrom: cv.chrom.clone(),
                    pos: cv.pos,
                    rsid: Some(cv.rsid as i64),
                    reference: String::new(),
                    alternate: cv.allele.clone(),
                    genotype,
                    from: "classic".into(),
                    kg: None,
                    gnomad: None,
                });
            }
        }
    }
    // ClinGen, and the Orphanet names of its diseases.
    for gi in genes.values_mut() {
        for c in inh.curations.get(&gi.symbol).into_iter().flatten() {
            let disease = namer.name(&c.disease, &c.mondo);
            if let Some(code) = &disease.orpha_code {
                let name = disease.local.clone().unwrap_or(disease.en.clone());
                if !gi.orphanet.iter().any(|o| &o.code == code) {
                    gi.orphanet.push(OrphaDisease { code: code.clone(), name });
                }
            }
            gi.clingen.push(GeneDisease {
                gene: gi.symbol.clone(),
                disease,
                moi: c.moi.clone(),
                classification: c.classification.clone(),
                report: c.report.clone(),
            });
        }
    }
    // Where each gene is.
    if let Some(conn) = store.open(&format!("genes_{suffix}")).ok().flatten() {
        if let Ok(idx) = dna_db::genes::GeneIndex::load(&conn) {
            for gi in genes.values_mut() {
                gi.location = idx.locate(&gi.symbol).map(|(c, s, e)| (chrom_name(c), s, e));
            }
        }
    }
    // Population frequencies of every variant listed (GRCh37 tables).
    if suffix == "grch37" {
        let mut wanted: Vec<(u8, u32)> = genes
            .values()
            .flat_map(|g| g.variants.iter())
            .filter_map(|v| dna_core::Chrom::parse(&v.chrom).map(|c| (c.index(), v.pos)))
            .collect();
        wanted.sort();
        wanted.dedup();
        let table = |id: &str| -> HashMap<(u8, u32, u8), Vec<f32>> {
            match store.table(id) {
                Ok(Some(t)) => t.lookup(&wanted).unwrap_or_default().into_iter().map(|r| ((r.chrom, r.pos, r.alt), r.values)).collect(),
                _ => HashMap::new(),
            }
        };
        let kg = table("thousand_genomes");
        let gn = table("gnomad_exomes");
        for gi in genes.values_mut() {
            for v in &mut gi.variants {
                if let (Some(c), Some(a)) = (dna_core::Chrom::parse(&v.chrom), base_code(&v.alternate)) {
                    v.kg = kg.get(&(c.index(), v.pos, a)).cloned();
                    v.gnomad = gn.get(&(c.index(), v.pos, a)).cloned();
                }
            }
        }
    }
    for gi in genes.values_mut() {
        gi.variants.sort_by(|a, b| (a.pos, &a.alternate, &a.from).cmp(&(b.pos, &b.alternate, &b.from)));
        gi.variants.dedup_by(|a, b| a.pos == b.pos && a.alternate == b.alternate && a.from == b.from);
    }
    genes.into_values().collect()
}
