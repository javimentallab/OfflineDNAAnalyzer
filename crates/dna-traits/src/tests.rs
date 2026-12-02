use crate::hirisplex::{self, SITES};
use crate::{table, Reliability};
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

/// The 93 genotypes of 1000 Genomes with the probabilities the web tool gave for them
/// (Maróti et al. 2026, CC BY 4.0).
struct Case {
    sample: String,
    /// Copies of the web tool's counted allele, by rsid.
    copies: Vec<(u32, u8)>,
    /// PBlueEye … PDarktoBlackSkin, in the file's order.
    web: Vec<f64>,
    eye: String,
    hair: String,
    skin: String,
}

fn cases() -> Vec<Case> {
    let text = include_str!("../testdata/hirisplex_s_cases_1kg.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let rsids: Vec<u32> = header[2..43].iter().map(|h| h.trim_start_matches("rs").split('_').next().unwrap().parse().unwrap()).collect();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Case {
                sample: f[0].to_string(),
                copies: rsids.iter().zip(&f[2..43]).map(|(r, x)| (*r, x.parse().unwrap())).collect(),
                web: f[43..57].iter().map(|x| x.parse().unwrap()).collect(),
                eye: f[57].to_string(),
                hair: f[58].to_string(),
                skin: f[59].to_string(),
            }
        })
        .collect()
}

/// The labels of the published classification, as the ids of the program.
fn label(s: &str) -> String {
    s.to_lowercase().replace("dark-black", "dark_black").replace(['/', '-'], "_")
}

const TOLERANCE: f64 = 1e-9;

#[test]
fn reproduces_the_93_cases_of_the_web_tool() {
    let cases = cases();
    assert_eq!(cases.len(), 93);
    let mut worst = 0.0f64;
    let mut guide_exceptions = 0;
    for c in &cases {
        let copies = |rs: u32| f64::from(c.copies.iter().find(|x| x.0 == rs).unwrap().1);
        // None of these 93 carries rs201326893_A, so the provisional coefficient never acts.
        assert_eq!(copies(hirisplex::PROVISIONAL), 0.0);
        let mut ours = Vec::new();
        for m in ["eye", "hair", "shade", "skin"] {
            ours.extend(hirisplex::probabilities_from_copies(m, &copies));
        }
        assert_eq!(ours.len(), c.web.len());
        for ((cat, p), w) in ours.iter().zip(&c.web) {
            worst = worst.max((p - w).abs());
            assert!((p - w).abs() < TOLERANCE, "{} {cat}: {p} vs web {w}", c.sample);
        }
        // The readings of the prediction guides, as published with the same rows.
        let eye = &ours[0..3];
        let hair = &ours[3..7];
        let light = ours[7].1;
        let skin = &ours[9..14];
        assert_eq!(hirisplex::eye_conclusion(eye), label(&c.eye), "{}", c.sample);
        assert_eq!(hirisplex::hair_conclusion(hair, light), label(&c.hair), "{}", c.sample);
        let ours_skin = hirisplex::skin_conclusion(skin);
        if ours_skin != label(&c.skin) {
            // Table 2 of Chaitanya 2018: intermediate above 0.9 with dark to black second
            // reads "dark". The published tool compares a probability with the index there and
            // says "intermediate"; the program follows the table.
            let mut sorted: Vec<&(&str, f64)> = skin.iter().collect();
            sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
            assert!(sorted[0].0 == "intermediate" && sorted[0].1 > 0.9 && sorted[1].0 == "dark_black" && ours_skin == "dark", "{}: {ours_skin} vs {}", c.sample, c.skin);
            guide_exceptions += 1;
        }
    }
    eprintln!("largest difference with the web tool: {worst:e}; skin readings that follow table 2 instead: {guide_exceptions}");
    assert!(guide_exceptions <= 2);
}

/// A VCF with the genotypes of a case, written on the plus strand, so the reading of the file
/// (strand of each counted allele, the N29insA insertion) is tested too.
fn case_genome(c: &Case) -> Genome {
    let vs = SITES
        .iter()
        .map(|s| {
            let n = c.copies.iter().find(|x| x.0 == s.rsid).unwrap().1;
            let genotype = if s.is_insertion() {
                let ins = || Allele::Seq("CA".into());
                match n {
                    0 => Genotype::Diploid(Allele::C, Allele::C),
                    1 => Genotype::Diploid(Allele::C, ins()),
                    _ => Genotype::Diploid(ins(), ins()),
                }
            } else {
                let counted = s.counted();
                let other = if counted == s.reference { s.alt } else { s.reference };
                let pick = |i: u8| al(if i < n { counted } else { other });
                Genotype::Diploid(pick(0), pick(1))
            };
            Variant { chrom: Chrom::autosome(s.chrom).unwrap(), pos: s.pos37, rsid: (!s.is_insertion()).then_some(s.rsid), reference: None, genotype, imputed: None }
        })
        .collect();
    Genome::from_variants(Format::Vcf, Build::GRCh37, Sex::Unknown, vs)
}

#[test]
fn reads_the_93_cases_from_a_file() {
    for c in cases() {
        let r = hirisplex::analyse(&case_genome(&c));
        assert!(r.blocked.is_empty(), "{}: {:?}", c.sample, r.blocked);
        let (eye, hair, skin) = (r.eye.unwrap(), r.hair.unwrap(), r.skin.unwrap());
        let ours: Vec<f64> = eye
            .probabilities
            .iter()
            .chain(&hair.probabilities)
            .chain(hair.shade.as_ref().unwrap())
            .chain(&skin.probabilities)
            .map(|x| x.1)
            .collect();
        for (p, w) in ours.iter().zip(&c.web) {
            assert!((p - w).abs() < TOLERANCE, "{}: {p} vs web {w}", c.sample);
        }
        assert_eq!(hair.conclusion, label(&c.hair));
        assert_eq!(skin.total, 36);
        assert_eq!(hair.total, 22);
        assert_eq!(eye.total, 6);
        assert!(!hair.reasons.contains(&"rare_assumed"));
    }
}

#[test]
fn every_site_is_consistent() {
    assert_eq!(SITES.len(), 41);
    for s in SITES.iter().filter(|s| !s.is_insertion()) {
        let c = s.counted();
        assert!(c == s.reference || c == s.alt, "rs{}", s.rsid);
    }
    let n = |id: &str| hirisplex::model(id).predictors.len();
    assert_eq!((n("eye"), n("hair"), n("shade"), n("skin")), (6, 22, 20, 36));
    // The categories add up to one.
    let p = hirisplex::probabilities_from_copies("skin", &|_| 1.0);
    assert!((p.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-12);
}

/// The six SNPs of the eye model, as plus-strand genotypes, with the given HERC2 genotype.
fn eye_variants(herc2: &str) -> Vec<Variant> {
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
    let blue = hirisplex::analyse(&genome(eye_variants("GG"))).eye.unwrap();
    assert_eq!(blue.predicted, "blue");
    assert!(blue.probability > 0.8, "{blue:?}");
    assert_eq!(blue.reliability, Reliability::Good);
    let brown = hirisplex::analyse(&genome(eye_variants("AA"))).eye.unwrap();
    assert_eq!(brown.predicted, "brown");
    assert!(brown.probability > 0.9);
}

#[test]
fn a_missing_common_snp_blocks_the_model() {
    let mut vs = eye_variants("GG");
    vs.remove(2);
    let r = hirisplex::analyse(&genome(vs));
    assert!(r.eye.is_none());
    let b = r.blocked.iter().find(|b| b.model == "eye").unwrap();
    assert_eq!(b.missing, vec![12896399]);
}

/// Every common SNP of every model, with the most common European genotype.
fn european_variants() -> Vec<Variant> {
    SITES
        .iter()
        .filter(|s| !s.rare)
        .map(|s| {
            let a = if s.eur_alt >= 0.5 { s.alt } else { s.reference };
            v(s.rsid, s.chrom, s.pos37, &format!("{a}{a}"))
        })
        .collect()
}

#[test]
fn rare_mc1r_variants_missing_are_taken_as_absent() {
    let r = hirisplex::analyse(&genome(european_variants()));
    assert!(r.blocked.is_empty(), "{:?}", r.blocked);
    let hair = r.hair.unwrap();
    assert!(hair.reasons.contains(&"rare_assumed"));
    let assumed: Vec<u32> = hair.snps.iter().filter(|u| u.rare_assumed).map(|u| u.rsid).collect();
    assert_eq!(assumed.len(), 6, "{assumed:?}");
    assert!(r.skin.is_some());
}

/// The level is only the model's probability (decided by the author, 25-nov).
fn by_probability(p: f64) -> Reliability {
    if p >= 0.7 {
        Reliability::Good
    } else if p >= 0.5 {
        Reliability::Fair
    } else {
        Reliability::Poor
    }
}

#[test]
fn the_provisional_coefficient_is_a_reason_not_a_level() {
    let mut vs = european_variants();
    vs.push(v(201326893, 16, 89986122, "CA"));
    let hair = hirisplex::analyse(&genome(vs)).hair.unwrap();
    assert!(hair.reasons.contains(&"provisional"));
    assert_eq!(hair.reliability, by_probability(hair.probability));
}

#[test]
fn deduced_snps_are_reasons_not_levels() {
    let mut vs = eye_variants("GG");
    vs[1].imputed = Some(0.97);
    vs[1].rsid = None;
    let eye = hirisplex::analyse(&genome(vs)).eye.unwrap();
    assert_eq!(eye.deduced, 1);
    assert!(eye.reasons.contains(&"deduced"));
    assert_eq!(eye.reliability, by_probability(eye.probability));
    let mut vs = eye_variants("GG");
    for x in vs.iter_mut().skip(3) {
        x.imputed = Some(0.97);
    }
    let eye = hirisplex::analyse(&genome(vs)).eye.unwrap();
    assert!(eye.reasons.contains(&"many_deduced"));
    assert_eq!(eye.reliability, by_probability(eye.probability));
}

#[test]
fn red_hair_from_two_mc1r_variants() {
    let mut vs = european_variants();
    vs.retain(|x| x.rsid != Some(1805007) && x.rsid != Some(1805008));
    vs.push(v(1805007, 16, 89986117, "CT"));
    vs.push(v(1805008, 16, 89986144, "CT"));
    let hair = hirisplex::analyse(&genome(vs)).hair.unwrap();
    assert_eq!(hair.predicted, "red", "{:?}", hair.probabilities);
    assert_eq!(hair.conclusion, "red");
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
    // Each trait not read keeps its gene and rsID, in the same order, for the line above its tab.
    let snps = crate::missing_snps(&missing);
    assert_eq!(snps.iter().map(|s| s.id).collect::<Vec<_>>(), missing);
    let earwax = snps.iter().find(|s| s.id == "earwax_abcc11").unwrap();
    assert_eq!((earwax.gene, earwax.rsid), ("ABCC11", 17822931));
}

/// A VCF of the differences of a whole genome: a position not listed is the reference. The
/// genome has some variant near every position of the traits, as a real one has.
#[test]
fn sparse_vcf_absent_means_reference() {
    let mut vs = vec![v(12913832, 15, 28365618, "GG")];
    let mut sites: Vec<(u8, u32)> = table::TRAITS.iter().map(|t| (t.snp.chrom, t.snp.pos37)).collect();
    sites.extend(SITES.iter().map(|s| (s.chrom, s.pos37)));
    for (n, (chrom, pos)) in sites.into_iter().enumerate() {
        if let Some(c) = Chrom::autosome(chrom) {
            for p in [pos - 3_000, pos + 3_000] {
                vs.push(Variant { chrom: c, pos: p, rsid: Some(900_000_000 + n as u32 * 2 + u32::from(p > pos)), reference: Some("A".into()), genotype: Genotype::Diploid(al('A'), al('G')), imputed: None });
            }
        }
    }
    let mut g = Genome::from_variants(Format::Vcf, Build::GRCh37, Sex::Unknown, vs);
    // Nothing says it is a whole genome: what it does not list is not tested.
    assert_eq!(g.listing, dna_core::Listing::VariantsOnly);
    let (r, missing) = table::analyse(&g);
    assert!(r.iter().all(|t| t.id != "lactase_lct"));
    assert!(missing.contains(&"lactase_lct"));
    assert!(hirisplex::analyse(&g).skin.is_none());
    // Known to be a whole genome (millions of variants in a real file).
    g.listing = dna_core::Listing::WholeGenome;
    let (r, _) = table::analyse(&g);
    let lct = r.iter().find(|t| t.id == "lactase_lct").unwrap();
    assert!(lct.assumed_reference);
    assert_eq!(lct.genotype, "GG");
    // HIrisPlex-S too: every model is computed, with the reference where the VCF says nothing.
    let p = hirisplex::analyse(&g);
    assert!(p.blocked.is_empty());
    assert!(p.skin.unwrap().reasons.contains(&"assumed_reference"));
}

/// A VCF made from a chip lists its `0/0` positions too: one it lacks is unknown.
#[test]
fn vcf_from_a_chip_absent_is_unknown() {
    let mut g = Genome::from_variants(Format::Vcf, Build::GRCh37, Sex::Unknown, vec![v(12913832, 15, 28365618, "GG")]);
    g.sparse = false;
    let (r, missing) = table::analyse(&g);
    assert!(r.iter().all(|t| t.id != "lactase_lct"));
    assert!(missing.contains(&"lactase_lct"));
    let p = hirisplex::analyse(&g);
    assert!(p.skin.is_none());
}

#[test]
fn every_table_snp_is_consistent() {
    for t in table::TRAITS {
        assert!(t.effect == t.snp.reference || t.effect == t.snp.alt, "{}", t.id);
        assert!(!t.refs.is_empty(), "{}", t.id);
    }
    let wl = crate::gwas::whitelist();
    let es = crate::gwas::local_names("es");
    for g in wl.values() {
        assert!(es.contains_key(g.id), "no Spanish name for {}", g.id);
    }
}
