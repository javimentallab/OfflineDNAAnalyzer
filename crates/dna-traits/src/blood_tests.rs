use crate::blood::{self, BloodResult, IDS, PAIRS};
use crate::Reliability;
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};

fn al(c: char) -> Allele {
    match c {
        'D' => Allele::Del,
        'I' => Allele::Ins,
        c => Allele::from_base(c as u8).unwrap(),
    }
}

fn v(rsid: u32, chrom: u8, pos: u32, gt: &str) -> Variant {
    let c: Vec<char> = gt.chars().collect();
    Variant { chrom: Chrom::autosome(chrom).unwrap(), pos, rsid: Some(rsid), reference: None, genotype: Genotype::Diploid(al(c[0]), al(c[1])), imputed: None }
}

fn genome(vs: Vec<Variant>) -> Genome {
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Unknown, vs)
}

fn get<'a>(r: &'a [BloodResult], id: &str) -> &'a BloodResult {
    r.iter().find(|x| x.id == id).unwrap_or_else(|| panic!("{id} missing"))
}

#[test]
fn table_is_consistent() {
    for p in PAIRS {
        let alleles = [p.snp.reference, p.snp.alt];
        assert!(alleles.contains(&p.a.0) && alleles.contains(&p.b.0) && p.a.0 != p.b.0, "{}", p.id);
        assert!(IDS.contains(&p.id), "{}", p.id);
        assert!(p.notation.contains("{a}") && p.notation.contains("{b}"), "{}", p.id);
    }
    assert_eq!(IDS.len(), PAIRS.len() + 4);
}

#[test]
fn empty_file_reads_nothing() {
    let r = blood::analyse(&genome(vec![]));
    assert!(r.results.is_empty());
    assert_eq!(r.missing.len(), IDS.len());
}

#[test]
fn pairs_read_both_strands() {
    let g = genome(vec![
        v(8176058, 7, 142655008, "AG"),
        // Kidd on the other strand: CT is GA.
        v(1058396, 18, 43319519, "CT"),
        v(28399653, 19, 45315445, "GG"),
        v(609320, 1, 25717365, "GG"),
    ]);
    let r = blood::analyse(&g).results;
    let k = get(&r, "kel_k");
    assert_eq!((k.phenotype.as_str(), k.result, k.reliability), ("K+ k+", "both", Reliability::Good));
    assert_eq!(k.reads[0].copies, Some(1));
    let jk = get(&r, "jk");
    assert_eq!((jk.phenotype.as_str(), jk.result), ("Jk(a+b+)", "both"));
    let lu = get(&r, "lu");
    assert_eq!((lu.phenotype.as_str(), lu.result), ("Lu(a−b+)", "b_only"));
    let e = get(&r, "rh_e");
    assert_eq!((e.phenotype.as_str(), e.result, e.reliability), ("E+ e−", "a_only", Reliability::Fair));
}

#[test]
fn imputed_lowers_one_step() {
    let mut x = v(1058396, 18, 43319519, "GG");
    x.imputed = Some(0.97);
    let r = blood::analyse(&genome(vec![x])).results;
    let jk = get(&r, "jk");
    assert_eq!((jk.result, jk.reliability, jk.imputed), ("a_only", Reliability::Fair, true));
    assert!(jk.reasons.contains(&"deduced"));
}

#[test]
fn duffy_silencing_goes_to_fy_b() {
    let fy = |ab: &str, null: Option<&str>| {
        let mut vs = vec![v(12075, 1, 159175354, ab)];
        if let Some(n) = null {
            vs.push(v(2814778, 1, 159174683, n));
        }
        get(&blood::analyse(&genome(vs)).results, "fy").clone()
    };
    let a = fy("AG", Some("TC"));
    assert_eq!((a.phenotype.as_str(), a.reliability), ("Fy(a+b−)", Reliability::Good));
    let n = fy("AA", Some("CC"));
    assert_eq!((n.phenotype.as_str(), n.result), ("Fy(a−b−)", "null"));
    let u = fy("AG", None);
    assert_eq!((u.phenotype.as_str(), u.reliability), ("Fy(a+b+)", Reliability::Fair));
    assert!(u.reasons.contains(&"null_unread"));
    let only_a = fy("GG", None);
    assert_eq!((only_a.phenotype.as_str(), only_a.reliability), ("Fy(a+b−)", Reliability::Good));
    let rare = fy("GG", Some("TC"));
    assert_eq!((rare.phenotype.as_str(), rare.reliability), ("Fy(a+b−)", Reliability::Fair));
    assert!(rare.reasons.contains(&"null_on_a"));
}

#[test]
fn secretor_status() {
    let se = |null: &str, weak: Option<&str>| {
        let mut vs = vec![v(601338, 19, 49206674, null)];
        if let Some(w) = weak {
            vs.push(v(1047781, 19, 49206631, w));
        }
        get(&blood::analyse(&genome(vs)).results, "secretor").clone()
    };
    assert_eq!(se("AA", Some("AA")).result, "non_secretor");
    let s = se("GG", None);
    assert_eq!((s.result, s.reliability), ("secretor", Reliability::Good));
    assert!(s.reasons.contains(&"weak_unread"));
    let w = se("GA", Some("AT"));
    assert_eq!((w.result, w.reliability), ("weak_secretor", Reliability::Fair));
    assert_eq!(se("GG", Some("AT")).result, "secretor");
    assert_eq!(se("GG", Some("TT")).result, "weak_secretor");
}

#[test]
fn p1_is_dominant() {
    let p = |gt: &str| get(&blood::analyse(&genome(vec![v(5751348, 22, 43113793, gt)])).results, "p1").clone();
    assert_eq!((p("CA").result, p("CA").reliability), ("p1", Reliability::Fair));
    assert_eq!(p("AA").result, "p2");
}

#[test]
fn abo_is_the_calculation_of_health() {
    let abo = |vs: Vec<Variant>| {
        let g = genome(vs);
        let traits = blood::analyse(&g);
        let health = dna_health::abo::call(&g);
        let t = get(&traits.results, "abo").clone();
        assert_eq!((t.result, t.reliability), (health.result, health.reliability));
        t
    };
    let o = abo(vec![v(8176719, 9, 136132908, "DD"), v(8176746, 9, 136131322, "GG")]);
    assert_eq!((o.result, o.reliability), ("o", Reliability::Good));
    let b = abo(vec![v(8176719, 9, 136132908, "DI"), v(8176746, 9, 136131322, "GT")]);
    assert_eq!(b.result, "b");
    let ab = abo(vec![v(8176719, 9, 136132908, "II"), v(8176746, 9, 136131322, "GT")]);
    assert_eq!(ab.result, "ab");
    let a = abo(vec![v(8176719, 9, 136132908, "DI"), v(8176746, 9, 136131322, "GG"), v(41302905, 9, 136131316, "CC")]);
    assert_eq!((a.result, a.reliability), ("a", Reliability::Fair));
    // Only the tag: O from rs505922, poor.
    let tag = abo(vec![v(505922, 9, 136149229, "TT")]);
    assert_eq!((tag.result, tag.reliability), ("o", Reliability::Poor));
    // The O allele without the deletion (ABO*O.02) next to an O.01.
    let o2 = abo(vec![v(8176719, 9, 136132908, "DI"), v(41302905, 9, 136131316, "CT"), v(8176746, 9, 136131322, "GG")]);
    assert_eq!(o2.result, "o");
    assert!(o2.reasons.contains(&"o2"));
}

#[test]
fn sites_cover_every_position() {
    let s = blood::sites();
    assert!(s.contains(&(9, 136132908)) && s.contains(&(1, 159174683)) && s.contains(&(22, 43113793)));
    assert_eq!(s.len(), PAIRS.len() + 5 + dna_health::abo::MARKERS.len());
}

/// The public CC0 genome (Manu Sporny, 23andMe): `BLOOD_PUBLIC_GENOME=<path> cargo test -p
/// dna-traits public_genome -- --ignored --nocapture`.
#[test]
#[ignore]
fn public_genome() {
    let path = std::env::var("BLOOD_PUBLIC_GENOME").expect("BLOOD_PUBLIC_GENOME");
    let g = Genome::open(std::path::Path::new(&path)).unwrap();
    let r = blood::analyse(&g);
    for x in &r.results {
        let reads: Vec<String> = x.reads.iter().map(|u| format!("rs{} {} ({}×{})", u.rsid, u.genotype, u.copies.map(|c| c.to_string()).unwrap_or("?".into()), u.counted)).collect();
        println!("{:<9} {:<10} {:<12} {:?} {:?} {}", x.id, x.result, x.phenotype, x.reliability, x.reasons, reads.join(", "));
    }
    println!("missing: {:?}", r.missing);
    assert!(!r.results.is_empty());
}
