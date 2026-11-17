use crate::{pigment, table, Reliability};
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};

fn al(c: char) -> Allele {
    Allele::from_base(c as u8).unwrap()
}

fn v(rsid: u32, chrom: u8, pos: u32, gt: &str) -> Variant {
    let c: Vec<char> = gt.chars().collect();
    Variant { chrom: Chrom::autosome(chrom).unwrap(), pos, rsid: Some(rsid), reference: None, genotype: Genotype::Diploid(al(c[0]), al(c[1])), imputed: None }
}

fn genome(vs: Vec<Variant>) -> Genome {
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Unknown, vs)
}

/// Every IrisPlex SNP, with the given HERC2 genotype and the most common European genotype
/// elsewhere.
fn eye_genome(herc2: &str) -> Vec<Variant> {
    vec![
        v(12913832, 15, 28365618, herc2),
        v(1800407, 15, 28230318, "CC"),
        v(12896399, 14, 92773663, "GT"),
        v(16891982, 5, 33951693, "GG"),
        v(1393350, 11, 89011046, "GG"),
        v(12203592, 6, 396321, "CC"),
    ]
}

#[test]
fn blue_and_brown_eyes() {
    let blue = pigment::eye(&genome(eye_genome("GG"))).unwrap();
    assert_eq!(blue.predicted, "blue");
    assert!(blue.probability > 0.8, "{blue:?}");
    assert_eq!(blue.reliability, Reliability::Good);
    let sum: f64 = blue.probabilities.iter().map(|p| p.1).sum();
    assert!((sum - 1.0).abs() < 1e-9);
    let brown = pigment::eye(&genome(eye_genome("AA"))).unwrap();
    assert_eq!(brown.predicted, "brown");
    assert!(brown.probability > 0.9);
}

#[test]
fn no_eye_colour_without_herc2() {
    let mut vs = eye_genome("GG");
    vs.remove(0);
    assert!(pigment::eye(&genome(vs)).is_none());
}

#[test]
fn missing_snps_lower_the_reliability() {
    let mut vs = eye_genome("GG");
    vs.truncate(3);
    let p = pigment::eye(&genome(vs)).unwrap();
    assert!(p.reasons.contains(&"missing"));
    assert_ne!(p.reliability, Reliability::Good);
    assert!(p.snps.iter().any(|u| u.expected.is_some()));
}

#[test]
fn two_mc1r_r_variants_give_red_hair() {
    let mut vs = eye_genome("GG");
    vs.push(v(1805007, 16, 89986117, "CT"));
    vs.push(v(1805008, 16, 89986144, "CT"));
    let h = pigment::hair(&genome(vs)).unwrap();
    assert_eq!(h.predicted, "red", "{:?}", h.probabilities);
    let r = h.snps.iter().filter(|u| u.group == Some("R") && u.copies == Some(1)).count();
    assert_eq!(r, 2);
}

#[test]
fn other_strand_is_read_when_not_ambiguous() {
    // rs17822931 C/T reported on the minus strand as G/A.
    let g = genome(vec![v(17822931, 16, 48258198, "AA")]);
    let (r, _) = table::analyse(&g);
    let e = r.iter().find(|t| t.id == "earwax_abcc11").unwrap();
    assert_eq!(e.genotype, "TT");
    assert_eq!(e.copies, 2);
    assert_eq!(e.reliability, Reliability::Good);
}

#[test]
fn deduced_genotypes_lose_one_level() {
    let mut x = v(17822931, 16, 48258198, "CT");
    x.rsid = None;
    x.imputed = Some(0.95);
    let (r, _) = table::analyse(&genome(vec![x]));
    let e = r.iter().find(|t| t.id == "earwax_abcc11").unwrap();
    assert!(e.imputed);
    assert_eq!(e.reliability, Reliability::Fair);
}

#[test]
fn unfit_alleles_are_not_read() {
    // A/T at a C/T site: neither strand fits.
    let (r, missing) = table::analyse(&genome(vec![v(17822931, 16, 48258198, "AT")]));
    assert!(r.iter().all(|t| t.id != "earwax_abcc11"));
    assert!(missing.contains(&"earwax_abcc11"));
}

#[test]
fn sparse_vcf_absent_means_reference() {
    let g = Genome::from_variants(Format::Vcf, Build::GRCh37, Sex::Unknown, vec![v(12913832, 15, 28365618, "GG")]);
    let (r, _) = table::analyse(&g);
    let lct = r.iter().find(|t| t.id == "lactase_lct").unwrap();
    assert!(lct.assumed_reference);
    assert_eq!(lct.genotype, "GG");
}

#[test]
fn every_table_snp_is_consistent() {
    for t in table::TRAITS {
        assert!(t.effect == t.snp.reference || t.effect == t.snp.alt, "{}", t.id);
        assert!(!t.refs.is_empty(), "{}", t.id);
    }
    assert_eq!(pigment::HIRISPLEX_S.len(), 40);
    let wl = crate::gwas::whitelist();
    let es = crate::gwas::local_names("es");
    for g in wl.values() {
        assert!(es.contains_key(g.id), "no Spanish name for {}", g.id);
    }
}
