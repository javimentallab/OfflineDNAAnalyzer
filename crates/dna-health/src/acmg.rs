//! ACMG SF v3.3 in the Health section: which results count as findings in the list.
//!
//! In its recessive genes the list asks to report only two copies (two variants, or one in
//! both copies); a carrier of one copy is not an ACMG finding. In HFE, only p.C282Y in both
//! copies. Lee K. et al., Genetics in Medicine 2025;27(8):101454 (table 1).

use crate::classic::ClassicResult;
use crate::extra::Prediction;
use crate::findings::{Finding, Interpretation};
use dna_db::catalog::ACMG_SF_V3_3;
use std::collections::BTreeSet;

/// The recessive genes of the list: only two copies are reported.
pub const RECESSIVE: &[&str] = &["ATP7B", "BTD", "CASQ2", "CYP27A1", "GAA", "HFE", "MUTYH", "RPE65", "TRDN"];
/// HFE p.C282Y, the only HFE variant the list reports (in both copies).
const HFE_C282Y: u32 = 1800562;

fn in_list(g: &str) -> bool {
    ACMG_SF_V3_3.contains(&g)
}

/// Whether a result in `gene` counts for the list: any copy in its dominant and X-linked
/// genes; two copies, or two different variants, in its recessive ones.
pub fn counts(gene: &str, rsid: Option<u32>, copies: u8, interpretation: Interpretation) -> bool {
    if !in_list(gene) {
        return false;
    }
    if !RECESSIVE.contains(&gene) {
        return true;
    }
    if gene == "HFE" {
        return rsid == Some(HFE_C282Y) && copies >= 2;
    }
    copies >= 2 || matches!(interpretation, Interpretation::BothCopies | Interpretation::PossibleCompoundHeterozygous)
}

/// The `acmg` tag of the ClinVar findings: only disease variants (pathogenic, likely
/// pathogenic or with conflicting classifications) that count for the list.
pub fn tag_findings(findings: &mut [Finding]) {
    for f in findings {
        f.acmg = f.category.is_disease() && f.genes.iter().any(|g| counts(g, f.rsid.and_then(|r| u32::try_from(r).ok()), f.copies, f.interpretation));
    }
}

/// The genes of your results that count for the list: tagged ClinVar findings, predictions
/// and classic markers (HFE p.C282Y in both copies).
pub fn genes_in_results(findings: &[Finding], predictions: &[Prediction], classic: &[ClassicResult]) -> Vec<String> {
    let mut s: BTreeSet<String> = BTreeSet::new();
    for f in findings.iter().filter(|f| f.acmg) {
        s.extend(f.genes.iter().filter(|g| in_list(g)).cloned());
    }
    for p in predictions {
        s.extend(p.genes.iter().filter(|g| counts(g, p.rsid, p.copies, p.interpretation)).cloned());
    }
    for c in classic {
        for g in c.gene.split('/') {
            let rsid = c.observed.first().map(|o| o.rsid);
            if counts(g, rsid, c.copies.unwrap_or(0), Interpretation::Informational) {
                s.insert(g.to_string());
            }
        }
    }
    s.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Interpretation::*;

    #[test]
    fn recessive_genes_need_two_copies() {
        assert!(counts("BRCA1", None, 1, AtRisk));
        assert!(counts("GLA", None, 1, AtRisk));
        assert!(!counts("CFTR", None, 2, BothCopies));
        assert!(!counts("MUTYH", Some(1), 1, Carrier));
        assert!(counts("MUTYH", Some(1), 1, PossibleCompoundHeterozygous));
        assert!(counts("MUTYH", Some(1), 2, BothCopies));
        // HFE: only p.C282Y in both copies.
        assert!(!counts("HFE", Some(1799945), 2, BothCopies));
        assert!(!counts("HFE", Some(HFE_C282Y), 1, Carrier));
        assert!(counts("HFE", Some(HFE_C282Y), 2, BothCopies));
        for g in RECESSIVE {
            assert!(ACMG_SF_V3_3.contains(g), "{g}");
        }
    }
}
