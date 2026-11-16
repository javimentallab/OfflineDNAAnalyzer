//! Classic markers, read straight from the genotype. Every allele below was checked on
//! 16-nov-2026 against ClinVar (GRCh37 VCF) or dbSNP, plus strand of GRCh37.
//! The texts that explain each result live in the interface translations, keyed by `id`
//! and `result`.

use dna_core::{Allele, Genome, Genotype};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reliability {
    /// Common variant on a well-reviewed position: chips read it well.
    Good,
    /// Read with some doubt (tag SNP, chip indel, strand).
    Fair,
    /// Do not rely on it without a clinical test.
    Poor,
}

#[derive(Clone, Debug, Serialize)]
pub struct Observed {
    pub rsid: u32,
    pub genotype: String,
}

/// The ClinVar entry of a marker, to show it like any other finding.
#[derive(Clone, Debug, Serialize)]
pub struct ClinVarRef {
    pub rsid: u32,
    pub variation_id: Option<i64>,
    pub stars: u8,
    /// Frequency of the allele of interest (not of ClinVar's alternate allele).
    pub allele_frequency: Option<f64>,
    pub chrom: String,
    pub pos: u32,
    /// The allele the marker looks for (`T` for factor V Leiden, `D` for the O deletion).
    pub allele: String,
}

/// Allele of interest of each marker rsid, plus strand.
pub fn interest_allele(rsid: u32) -> Option<&'static str> {
    match rsid {
        429358 => Some("C"),
        7412 => Some("T"),
        8176719 => Some("D"),
        505922 => Some("T"),
        8176746 => Some("T"),
        _ => SIMPLE.iter().find(|s| s.rsid == rsid).map(|s| s.allele.as_str()),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ClassicResult {
    /// `apoe`, `f5_leiden`, ...
    pub id: &'static str,
    pub gene: &'static str,
    /// Translation key of the result: `e3_e4`, `normal`, `heterozygous`...
    pub result: String,
    /// Copies of the variant of interest, when that makes sense.
    pub copies: Option<u8>,
    pub reliability: Reliability,
    /// What was read in the file, to show it.
    pub observed: Vec<Observed>,
    /// rsids of the markers that were not in the file.
    pub missing: Vec<u32>,
    /// Filled in by `analyse` when ClinVar has the marker.
    pub clinvar: Vec<ClinVarRef>,
}

/// Simple one-SNP markers: id, gene, rsid, allele of interest, result for 0/1/2 copies.
struct Simple {
    id: &'static str,
    gene: &'static str,
    rsid: u32,
    allele: Allele,
}

const SIMPLE: &[Simple] = &[
    Simple { id: "f5_leiden", gene: "F5", rsid: 6025, allele: Allele::T },
    Simple { id: "f2_g20210a", gene: "F2", rsid: 1799963, allele: Allele::A },
    Simple { id: "hfe_c282y", gene: "HFE", rsid: 1800562, allele: Allele::A },
    Simple { id: "hfe_h63d", gene: "HFE", rsid: 1799945, allele: Allele::G },
    Simple { id: "serpina1_z", gene: "SERPINA1", rsid: 28929474, allele: Allele::T },
    Simple { id: "serpina1_s", gene: "SERPINA1", rsid: 17580, allele: Allele::A },
    Simple { id: "g6pd_a_minus", gene: "G6PD", rsid: 1050828, allele: Allele::T },
    Simple { id: "g6pd_mediterranean", gene: "G6PD", rsid: 5030868, allele: Allele::A },
    Simple { id: "bche_atypical", gene: "BCHE", rsid: 1799807, allele: Allele::C },
    Simple { id: "bche_k", gene: "BCHE", rsid: 1803274, allele: Allele::T },
    // Lactase persistence: A = keeps digesting lactose as an adult (European variant).
    Simple { id: "lactase", gene: "MCM6/LCT", rsid: 4988235, allele: Allele::A },
    // Coeliac disease tag SNPs (Monsuur et al. 2008): T tags HLA-DQ2.5, C tags HLA-DQ8.
    Simple { id: "hla_dq2_5", gene: "HLA-DQA1/DQB1", rsid: 2187668, allele: Allele::T },
    Simple { id: "hla_dq8", gene: "HLA-DQB1", rsid: 7454108, allele: Allele::C },
];

/// Every rsid used here, so the generic ClinVar list does not repeat them.
pub fn classic_rsids() -> Vec<u32> {
    let mut v: Vec<u32> = SIMPLE.iter().map(|s| s.rsid).collect();
    v.extend([429358, 7412, 8176719, 8176746, 505922]);
    v
}

fn observed(g: &Genome, rs: u32) -> Option<&Genotype> {
    g.by_rsid(rs).map(|v| &v.genotype).filter(|gt| gt.is_called())
}

/// Copies of `allele`. Vendors report on the plus strand, as the table above.
fn copies(gt: &Genotype, allele: &Allele) -> u8 {
    gt.alleles().iter().filter(|a| **a == allele).count() as u8
}

pub fn analyse(g: &Genome) -> Vec<ClassicResult> {
    let mut out = Vec::new();
    out.push(apoe(g));
    for s in SIMPLE {
        let mut r = ClassicResult {
            id: s.id,
            gene: s.gene,
            result: "not_tested".into(),
            copies: None,
            reliability: Reliability::Good,
            observed: vec![],
            missing: vec![],
            clinvar: vec![],
        };
        match observed(g, s.rsid) {
            None => r.missing.push(s.rsid),
            Some(gt) => {
                let n = copies(gt, &s.allele);
                r.observed.push(Observed { rsid: s.rsid, genotype: gt.display() });
                r.copies = Some(n);
                r.result = match (gt, n) {
                    (Genotype::Haploid(_), 1) => "hemizygous",
                    (_, 0) => "none",
                    (_, 1) => "heterozygous",
                    _ => "homozygous",
                }
                .into();
                if s.id.starts_with("hla_") {
                    r.reliability = Reliability::Fair;
                }
            }
        }
        out.push(r);
    }
    out.push(abo(g));
    out
}

fn apoe(g: &Genome) -> ClassicResult {
    let mut r = ClassicResult {
        id: "apoe",
        gene: "APOE",
        result: "not_tested".into(),
        copies: None,
        reliability: Reliability::Good,
        observed: vec![],
        missing: vec![],
        clinvar: vec![],
    };
    let a = observed(g, 429358);
    let b = observed(g, 7412);
    for (rs, gt) in [(429358, a), (7412, b)] {
        match gt {
            Some(gt) => r.observed.push(Observed { rsid: rs, genotype: gt.display() }),
            None => r.missing.push(rs),
        }
    }
    let (Some(a), Some(b)) = (a, b) else { return r };
    // ε4 carries C at rs429358; ε2 carries T at rs7412; ε3 has neither.
    let n4 = copies(a, &Allele::C);
    let n2 = copies(b, &Allele::T);
    if n4 + n2 > 2 {
        r.result = "unreadable".into();
        r.reliability = Reliability::Poor;
        return r;
    }
    let mut alleles = vec![];
    alleles.extend(std::iter::repeat_n("e2", n2 as usize));
    alleles.extend(std::iter::repeat_n("e3", (2 - n2 - n4) as usize));
    alleles.extend(std::iter::repeat_n("e4", n4 as usize));
    r.result = alleles.join("_");
    r.copies = Some(n4);
    if n2 == 1 && n4 == 1 {
        // ε2/ε4 and the very rare ε1/ε3 look the same without phase.
        r.reliability = Reliability::Fair;
    }
    r
}

/// ABO estimate. The GRCh37 reference carries the O allele at rs8176719 (a one-base
/// deletion); chips call it D (O) / I (not O). rs505922 T is a tag for O when the
/// deletion was not genotyped. rs8176746 T marks B.
fn abo(g: &Genome) -> ClassicResult {
    let mut r = ClassicResult {
        id: "abo",
        gene: "ABO",
        result: "not_tested".into(),
        copies: None,
        reliability: Reliability::Fair,
        observed: vec![],
        missing: vec![],
        clinvar: vec![],
    };
    let del = observed(g, 8176719);
    let tag = observed(g, 505922);
    let b = observed(g, 8176746);
    for (rs, gt) in [(8176719, del), (505922, tag), (8176746, b)] {
        match gt {
            Some(gt) => r.observed.push(Observed { rsid: rs, genotype: gt.display() }),
            None => r.missing.push(rs),
        }
    }
    let n_o = if let Some(d) = del {
        let alle = d.alleles();
        let vcf_ref = g.by_rsid(8176719).and_then(|v| v.reference.clone());
        if alle.iter().all(|a| a.is_chip_indel()) {
            alle.iter().filter(|a| ***a == Allele::Del).count() as u8
        } else if let Some(reference) = vcf_ref {
            // VCF: the reference sequence is the O allele.
            alle.iter().filter(|a| a.matches_seq(&reference)).count() as u8
        } else {
            // A base call at an indel position cannot be read.
            r.reliability = Reliability::Poor;
            return r;
        }
    } else if let Some(t) = tag {
        r.reliability = Reliability::Poor;
        copies(t, &Allele::T)
    } else {
        return r;
    };
    let non_o = 2u8.saturating_sub(n_o);
    let n_b = b.map(|b| copies(b, &Allele::T)).unwrap_or(0).min(non_o);
    let n_a = non_o - n_b;
    r.result = match (n_a, n_b) {
        (0, 0) => "o",
        (_, 0) => "a",
        (0, _) => "b",
        _ => "ab",
    }
    .into();
    if b.is_none() && non_o > 0 {
        r.result = "not_o".into();
    }
    r
}
