//! BCHE (butyrylcholinesterase, plasma cholinesterase): sensitivity to succinylcholine and
//! mivacurium from the common variants a chip reads. CPIC has no allele table for this gene;
//! the program reads a short panel of published variants.
//!
//! BCHE is on the minus strand of chromosome 3: the coding bases (`c.293A>G`) are the
//! complement of the bases of the file (`T>C`). Positions and alleles were checked in dbSNP
//! (NCBI Variation API) and Ensembl (REST and VEP, MANE transcript NM_000055.4,
//! ENST00000264381). None of the pairs is A/T or C/G, so the strand of the file is always
//! decidable. Protein changes are given with the numbering of the mature enzyme, as the
//! literature does (28 residues of signal peptide less than HGVS).
//!
//! | rsID        | GRCh38 (NC_000003.12) | GRCh37 (NC_000003.11) | file ref > alt | coding   | protein (HGVS)  | name |
//! | rs1799807   | 165830741             | 165548529             | T > C          | c.293A>G | p.Asp98Gly (D70G)   | A, "atypical" |
//! | rs1803274   | 165773492             | 165491280             | C > T          | c.1699G>A| p.Ala567Thr (A539T) | K |
//! | rs28933389  | 165830222             | 165548010             | G > A          | c.812C>T | p.Thr271Met (T243M) | F-1, fluoride-resistant |
//! | rs28933390  | 165829781             | 165547569             | C > A          | c.1253G>T| p.Gly418Val (G390V) | F-2, fluoride-resistant |
//!
//! Sources of what each variant does:
//! * A (D70G): McGuire et al. 1989, PMID 2915989 (the mutation of the dibucaine-resistant
//!   atypical enzyme, 14 heterozygous and 6 homozygous people all concordant). Heterozygous
//!   (U/A): prolonged recovery from mivacurium, Østergaard et al. 2003, PMID 14616318.
//!   Homozygous: neuromuscular block "markedly prolonged", Østergaard et al. 2005,
//!   PMID 15915024. ClinVar VCV000013215: pathogenic/likely pathogenic.
//! * F-1 (T243M) and F-2 (G390V): Nogueira et al. 1992, PMID 1415224. A person heterozygous
//!   for a fluoride and the atypical allele "experiences about 30 min of apnea, rather
//!   than the usual 3-5 min" after succinylcholine.
//! * K (A539T): Bartels et al. 1992, PMID 1570838: about 30 % less activity, frequency 0.128
//!   (1 person in 63 homozygous), and in the same molecule as the atypical variant in 89 % of
//!   the atypical genes (so the phase between A and K does not change the reading). One copy
//!   prolongs succinylcholine at most 4 minutes, "small relative to the wide variability"
//!   (Bretlau et al. 2013, PMID 23400986): K alone does not make an intermediate metabolizer.
//!
//! Reviews: Lockridge 2015, PMID 25448037; Soliday et al. 2010, PMID 20879632.
//!
//! The groups follow the FDA table ("intermediate or poor metabolizers"): poor = two copies
//! of A, F-1 or F-2 in any combination; intermediate = one; normal = none. Rare silent
//! variants and the other variants of the gene are not on a chip: a normal result does not
//! exclude them.

use crate::classic::Reliability;
use crate::cpic::{read_location_flag, CallNote, CalledAllele, GeneCall, Location};
use dna_core::{Chrom, Genome};
use std::collections::HashSet;

struct Snp {
    rs: &'static str,
    /// GRCh38 position.
    pos: u32,
    /// On the plus strand.
    reference: u8,
    alt: u8,
    /// Name of the allele.
    name: &'static str,
}

const ATYPICAL: Snp = Snp { rs: "rs1799807", pos: 165830741, reference: b'T', alt: b'C', name: "A" };
const K: Snp = Snp { rs: "rs1803274", pos: 165773492, reference: b'C', alt: b'T', name: "K" };
const F1: Snp = Snp { rs: "rs28933389", pos: 165830222, reference: b'G', alt: b'A', name: "F-1" };
const F2: Snp = Snp { rs: "rs28933390", pos: 165829781, reference: b'C', alt: b'A', name: "F-2" };

/// Copies of the alternative allele, and whether it was deduced by imputation.
fn read(g: &Genome, lift: Option<&dna_db::liftover::Liftover>, s: &Snp) -> Option<(u8, bool)> {
    // The reference base is the same in GRCh37 and GRCh38 at these four positions (ClinVar of
    // both builds, checked on 26-nov-2026).
    let loc = Location { rsid: Some(s.rs.to_string()), chrom: Chrom::autosome(3), pos: s.pos, reference: Some(s.reference), reference_here: Some(s.reference) };
    let (bases, imputed) = read_location_flag(g, &loc, lift, &HashSet::from([s.alt]))?;
    Some((bases.iter().filter(|b| **b == s.alt).count() as u8, imputed))
}

pub(crate) fn call(g: &Genome, lift: Option<&dna_db::liftover::Liftover>) -> GeneCall {
    let snps = [&ATYPICAL, &F1, &F2, &K];
    let reads: Vec<Option<(u8, bool)>> = snps.iter().map(|s| read(g, lift, s)).collect();
    let positions_read = reads.iter().flatten().count() as u32;
    let missing: Vec<String> = snps.iter().zip(&reads).filter(|(_, r)| r.is_none()).map(|(s, _)| s.rs.to_string()).collect();
    let mut gene = GeneCall {
        gene: "BCHE".to_string(),
        diplotype: None,
        alleles: vec![],
        phenotype: None,
        activity_score: None,
        consultation: None,
        // CPIC no tiene tabla de alelos de BCHE ni, por tanto, fuerza de evidencia: sin nivel.
        reliability: None,
        source_level: None,
        reading: Reliability::Poor,
        notes: vec![CallNote::OwnPanel],
        positions_read,
        positions_total: snps.len() as u32,
        missing,
        lookup_value: None,
        lookup_values: vec![],
        alternatives: vec![],
    };
    if positions_read == 0 {
        gene.notes = vec![CallNote::NoPositionsRead];
        return gene;
    }
    // Without the atypical variant (the one that matters most) nothing can be said.
    let Some((a, _)) = reads[0] else {
        gene.notes.push(CallNote::MissingPositions);
        return gene;
    };
    let copies = |i: usize| reads[i].map(|r| r.0).unwrap_or(0);
    let (f1, f2, k) = (copies(1), copies(2), copies(3));
    let severe: u8 = a + f1 + f2;
    if severe > 2 {
        // Three or more alleles with an effect cannot sit on two copies of the gene.
        gene.notes.push(CallNote::Ambiguous);
        return gene;
    }
    // Names of the two copies: the alleles with an effect first, K on the copies that have one
    // (it is in the same molecule as A in 89 % of cases) and then on the others.
    let mut copy_names: Vec<String> = Vec::new();
    for (n, s) in [(a, &ATYPICAL), (f1, &F1), (f2, &F2)] {
        for _ in 0..n {
            copy_names.push(s.name.to_string());
        }
    }
    while copy_names.len() < 2 {
        copy_names.push("U".to_string());
    }
    for name in copy_names.iter_mut().take(k as usize) {
        name.push('K');
    }
    copy_names.sort_by_key(|n| (n.starts_with('U'), n.clone()));
    let function = |n: &str| match n.trim_end_matches('K') {
        "U" if n.ends_with('K') => "Slightly decreased function",
        "U" => "Normal function",
        _ => "Decreased function",
    };
    gene.alleles = copy_names.iter().map(|n| CalledAllele { name: n.clone(), function: function(n).to_string(), activity: None, also: vec![], evidence: None }).collect();
    gene.diplotype = Some(copy_names.join("/"));
    let phenotype = match severe {
        0 => "Normal Metabolizer",
        1 => "Intermediate Metabolizer",
        _ => "Poor Metabolizer",
    };
    gene.phenotype = Some(phenotype.to_string());
    // Lo que vale la lectura (no la evidencia de cada variante, que no clasifica ninguna base):
    // sin las variantes del fluoruro podrías llevar una sin saberlo; lo deducido, poco.
    let mut reading = Reliability::Good;
    if reads[1].is_none() || reads[2].is_none() {
        gene.notes.push(CallNote::MissingPositions);
        reading = Reliability::Fair;
    }
    if reads.iter().flatten().any(|r| r.1) {
        gene.notes.push(CallNote::Imputed);
        reading = Reliability::Poor;
    }
    gene.reading = reading;
    gene
}

#[cfg(test)]
mod tests {
    use super::*;
    use dna_core::reader::read_text;
    use std::io::Cursor;

    fn genome(body: &str) -> Genome {
        let text = format!("# This data file generated by 23andMe\n# build 38\n{body}");
        Genome::from_parsed(read_text(Cursor::new(text.into_bytes())).unwrap())
    }

    /// Genotypes of A, F-1, F-2 and K as the file gives them (plus strand).
    fn body(a: &str, f1: &str, f2: &str, k: &str) -> String {
        [(&ATYPICAL, a), (&F1, f1), (&F2, f2), (&K, k)].iter().map(|(s, g)| format!("{}\t3\t{}\t{}\n", s.rs, s.pos, g)).collect()
    }

    fn run(b: &str) -> GeneCall {
        call(&genome(b), None)
    }

    #[test]
    fn groups() {
        let c = run(&body("TT", "GG", "CC", "CC"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref(), c.reading), (Some("U/U"), Some("Normal Metabolizer"), Reliability::Good));
        // Sin tabla de CPIC no hay fuerza de evidencia: sin nivel.
        assert_eq!(c.reliability, None);
        // One atypical copy: intermediate.
        let c = run(&body("TC", "GG", "CC", "CC"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref(), c.reading), (Some("A/U"), Some("Intermediate Metabolizer"), Reliability::Good));
        // Two atypical copies: poor.
        let c = run(&body("CC", "GG", "CC", "CC"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref(), c.reading), (Some("A/A"), Some("Poor Metabolizer"), Reliability::Good));
        // Atypical and fluoride: poor (about 30 minutes of apnoea in Nogueira 1992).
        let c = run(&body("TC", "GA", "CC", "CC"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref()), (Some("A/F-1"), Some("Poor Metabolizer")));
        // Una variante del fluoruro sola: la lectura es buena (lo que pese su evidencia no lo
        // clasifica ninguna base, así que no baja nada).
        let c = run(&body("TT", "GG", "CA", "CC"));
        assert_eq!((c.phenotype.as_deref(), c.reading), (Some("Intermediate Metabolizer"), Reliability::Good));
    }

    #[test]
    fn k_does_not_change_the_group() {
        // K on its own, one or two copies: normal.
        let c = run(&body("TT", "GG", "CC", "CT"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref()), (Some("U/UK"), Some("Normal Metabolizer")));
        let c = run(&body("TT", "GG", "CC", "TT"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref()), (Some("UK/UK"), Some("Normal Metabolizer")));
        // K goes with the atypical copy first.
        let c = run(&body("TC", "GG", "CC", "CT"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref()), (Some("AK/U"), Some("Intermediate Metabolizer")));
        let c = run(&body("TC", "GG", "CC", "TT"));
        assert_eq!(c.diplotype.as_deref(), Some("AK/UK"));
    }

    #[test]
    fn strand_missing_and_unreadable() {
        // The file on the other strand: T/C as A/G, C/T as G/A.
        let c = run(&body("AG", "CC", "GG", "GA"));
        assert_eq!((c.diplotype.as_deref(), c.phenotype.as_deref()), (Some("AK/U"), Some("Intermediate Metabolizer")));
        // Fluoride variants not in the file: only a doubt.
        let c = run(&format!("{}\t3\t{}\tTC\n{}\t3\t{}\tCC\n", ATYPICAL.rs, ATYPICAL.pos, K.rs, K.pos));
        assert_eq!((c.phenotype.as_deref(), c.reading), (Some("Intermediate Metabolizer"), Reliability::Fair));
        assert_eq!(c.missing, vec!["rs28933389", "rs28933390"]);
        assert!(c.notes.contains(&CallNote::MissingPositions));
        // Without the atypical variant nothing is said.
        let c = run(&format!("{}\t3\t{}\tCC\n", K.rs, K.pos));
        assert_eq!((c.diplotype, c.reading, c.reliability), (None, Reliability::Poor, None));
        // Nothing at all.
        let c = run("rs1\t1\t10\tAA\n");
        assert_eq!(c.notes, vec![CallNote::NoPositionsRead]);
    }
}
