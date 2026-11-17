use crate::ancient::{self, AncientGenomes, AncientSample, SiteCalls};
use crate::{analyse_with, judge_aadr, Reliability};
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};

fn al(c: char) -> Allele {
    Allele::from_base(c as u8).unwrap()
}

fn v(rsid: u32, chrom: u8, pos: u32, gt: &str, imputed: bool) -> Variant {
    let c: Vec<char> = gt.chars().collect();
    let mut x = Variant { chrom: Chrom::autosome(chrom).unwrap(), pos, rsid: Some(rsid), reference: None, genotype: Genotype::Diploid(al(c[0]), al(c[1])), imputed: None };
    if imputed {
        x.imputed = Some(0.95);
    }
    x
}

fn sample(id: &str, bp: f64, country: &str, lon: f64) -> AncientSample {
    AncientSample { id: id.into(), date_bp: bp, lat: Some(40.0), lon: Some(lon), country: country.into(), group: format!("{country}_{bp}") }
}

/// A small set of ancient people with fixed genotypes at the lactase SNP.
struct Fake {
    samples: Vec<AncientSample>,
    lct: Vec<Option<u8>>,
}

impl AncientGenomes for Fake {
    fn samples(&self) -> &[AncientSample] {
        &self.samples
    }
    fn calls(&self, sites: &[(u8, u32)]) -> Vec<Option<SiteCalls>> {
        sites.iter().map(|&s| (s == (2, 136608646)).then(|| SiteCalls { allele1: 'G', allele2: 'A', copies: self.lct.clone() })).collect()
    }
}

fn fake() -> Fake {
    // Copies of G (the first allele): 2 = no persistence allele, 0 = two copies of A.
    let samples = vec![
        sample("N1.AG", 7000.0, "Spain", -4.0), // Neolithic
        sample("N2.AG", 6500.0, "Portugal", -8.0),
        sample("B1.AG", 3800.0, "Spain", -3.0),  // Bronze Age (1850 BC)
        sample("B1.SG", 3800.0, "Spain", -3.0),  // the same person again
        sample("R1.AG", 1800.0, "Spain", -5.0),  // Roman (150 AD)
        sample("R2.AG", 1800.0, "Spain", -5.0),
        sample("M1.AG", 700.0, "Spain", -4.0),   // medieval
        sample("X1.AG", 3000.0, "Germany", 10.0),
        sample("Z1.AG", 3000.0, "China", 110.0), // outside the regions
        sample("P1.AG", 0.0, "Spain", -4.0),     // present-day
    ];
    let lct = vec![Some(2), Some(2), Some(1), Some(0), Some(2), Some(0), None, Some(1), Some(0), Some(0)];
    Fake { samples, lct }
}

#[test]
fn frequencies_by_region_and_period() {
    let f = fake();
    let calls = f.calls(&[(2, 136608646)]).pop().unwrap().unwrap();
    let r = ancient::frequencies(&f.samples, &calls, 'A');
    assert!(r.found);
    let cell = |reg: &str, ep: &str| r.cells.iter().find(|c| c.region == reg && c.epoch == ep);
    assert_eq!(cell("iberia", "neolithic").unwrap().freq, 0.0);
    assert_eq!(cell("iberia", "neolithic").unwrap().n, 2);
    // The person listed twice counts once (the first one).
    assert_eq!(cell("iberia", "bronze").unwrap().n, 1);
    assert_eq!(cell("iberia", "bronze").unwrap().freq, 0.5);
    assert_eq!(cell("iberia", "roman").unwrap().freq, 0.5);
    assert!(cell("iberia", "medieval").is_none());
    assert_eq!(cell("west_europe", "bronze").unwrap().freq, 0.5);
    assert_eq!(r.iberia_n, 5);
    assert_eq!(r.total_n, 6);
    let first = r.first_iberia.unwrap();
    assert_eq!((first.id.as_str(), first.year), ("B1.AG", -1850));
    assert_eq!(r.first_any.unwrap().id, "B1.AG");
    // Same allele asked on the other strand.
    let other = ancient::frequencies(&f.samples, &calls, 'T');
    assert_eq!(other.cells.len(), r.cells.len());
    assert!(r.places.iter().all(|p| !p.epoch.is_empty()));
}

#[test]
fn wilson_interval() {
    let (lo, hi) = ancient::wilson(0.5, 10.0);
    assert!((lo - 0.2366).abs() < 1e-3 && (hi - 0.7634).abs() < 1e-3);
    assert_eq!(ancient::wilson(0.0, 0.0), (0.0, 1.0));
}

#[test]
fn regions_and_periods() {
    assert_eq!(ancient::region_of("Spain", Some(-3.0)), Some("iberia"));
    assert_eq!(ancient::region_of("Russia", Some(50.0)), Some("steppe"));
    assert_eq!(ancient::region_of("Russia", Some(100.0)), None);
    assert_eq!(ancient::region_of("Canary Islands", Some(-15.0)), Some("north_africa"));
    assert_eq!(ancient::epoch_of(-6000.0), Some("hunter_gatherers"));
    assert_eq!(ancient::epoch_of(-2500.0), Some("chalcolithic"));
    assert_eq!(ancient::epoch_of(800.0), Some("medieval"));
    assert_eq!(ancient::region_ids()[0], "iberia");
}

#[test]
fn whole_analysis_with_a_fake_aadr() {
    let dir = tempfile::tempdir().unwrap();
    let store = dna_db::Store::new(dir.path()).unwrap();
    // Lactase AG read; blue eyes GG deduced by imputation; light skin on the other strand (TT = AA).
    let g = Genome::from_variants(
        Format::TwentyThreeAndMe,
        Build::GRCh37,
        Sex::Unknown,
        vec![v(4988235, 2, 136608646, "AG", false), v(12913832, 15, 28365618, "GG", true), v(1426654, 15, 48426484, "TT", false)],
    );
    let r = analyse_with(&g, &store, "es", &fake());
    assert_eq!(r.variants.len(), 3);
    let lct = r.variants.iter().find(|x| x.id == "lct_lactase").unwrap();
    assert_eq!((lct.copies, lct.genotype.as_str()), (1, "AG"));
    assert!(lct.title.contains("lactasa"));
    assert_eq!(lct.study_reliability, Reliability::Good);
    assert_eq!(lct.peoples, vec!["steppe".to_string()]);
    assert!(lct.references.iter().any(|x| x.url == "https://doi.org/10.1126/science.aav4040"));
    let a = lct.aadr.as_ref().unwrap();
    assert!(a.found && a.iberia_n == 5);
    assert_eq!(lct.aadr_reliability, Reliability::Poor);
    let eyes = r.variants.iter().find(|x| x.id == "herc2_eyes").unwrap();
    assert!(eyes.imputed && eyes.copies == 2);
    assert_eq!(eyes.study_reliability, Reliability::Fair);
    assert!(!eyes.aadr.as_ref().unwrap().found);
    let skin = r.variants.iter().find(|x| x.id == "slc24a5_skin").unwrap();
    assert_eq!((skin.copies, skin.genotype.as_str()), (2, "AA"));
    assert_eq!(r.unread.len(), crate::variants::table().len() - 3);
    assert_eq!(r.regions[0], "iberia");
    assert_eq!(r.bases_used[0].id, "history_table");
    // The report goes to the interface as JSON.
    let json = serde_json::to_string(&r).unwrap();
    assert!(json.contains("\"trait\":"));
}

#[test]
fn reliability_of_the_curve() {
    let mut a = ancient::not_found();
    assert_eq!(judge_aadr(&a, false).0, Reliability::Poor);
    a.found = true;
    a.iberia_n = 300;
    a.iberia_epochs = 6;
    assert_eq!(judge_aadr(&a, false).0, Reliability::Good);
    assert_eq!(judge_aadr(&a, true).0, Reliability::Fair);
    a.iberia_n = 40;
    assert_eq!(judge_aadr(&a, false).0, Reliability::Fair);
}

/// A release in the AADR formats (annotation, people, positions, TGENO genotypes), imported
/// with the importer of "Ancient populations". `people`: genetic id, master id, date BP,
/// group, assessment, positions with data. `calls[person][snp]`: copies of allele 1, 3 = none.
#[allow(clippy::type_complexity)]
fn aadr_release(dir: &std::path::Path, people: &[(&str, &str, u32, &str, &str, u32)], snps: &[(&str, u8, u32, char, char)], calls: &[Vec<u8>]) -> Vec<std::path::PathBuf> {
    let mut anno = String::from(
        "Genetic ID\tMaster ID\t\"Date mean in BP in years before 1950 CE [OxCal mu]\"\tGroup ID\tLocality\tPolitical Entity\tLatitude\tLongitude\tData type\tSNPs hit on autosomal targets (Computed using easystats on 1240k snpset)\tASSESSMENT\n",
    );
    let mut ind = String::new();
    for (gid, master, bp, group, assessment, n) in people {
        let dt = if gid.ends_with(".DG") { "Shotgun.diploid" } else { "1240k" };
        anno.push_str(&format!("{gid}\t{master}\t{bp}\t{group}\t..\tSpain\t40.0\t-4.0\t{dt}\t{n}\t{assessment}\n"));
        ind.push_str(&format!("{gid} M {group}\n"));
    }
    let snp: String = snps.iter().map(|(id, c, p, a1, a2)| format!("{id} {c} 0.0 {p} {a1} {a2}\n")).collect();
    let rlen = snps.len().div_ceil(4);
    let mut geno = format!("TGENO {} {} 0 0", people.len(), snps.len()).into_bytes();
    geno.resize(48, 0);
    for row in calls {
        let mut b = vec![0xFFu8; rlen];
        for (j, &v) in row.iter().enumerate() {
            b[j >> 2] &= !(3 << (6 - 2 * (j & 3)));
            b[j >> 2] |= v << (6 - 2 * (j & 3));
        }
        geno.extend(b);
    }
    let paths: Vec<_> = ["anno", "ind", "snp", "geno"].iter().map(|n| dir.join(format!("r.{n}"))).collect();
    std::fs::write(&paths[0], anno).unwrap();
    std::fs::write(&paths[1], ind).unwrap();
    std::fs::write(&paths[2], snp).unwrap();
    std::fs::write(&paths[3], geno).unwrap();
    paths
}

#[test]
fn reader_over_the_shared_aadr() {
    let dir = tempfile::tempdir().unwrap();
    let store = dna_db::Store::new(dir.path().join("data")).unwrap();
    let people = [
        ("A.AG", "A", 7000, "Spain_N", "PASS", 400_000),
        // The same person twice: the record with more positions counts.
        ("B.AG", "B", 3500, "Spain_BA", "PASS", 300_000),
        ("B.SG", "B", 3500, "Spain_BA", "PASS", 900_000),
        ("C.AG", "C", 2000, "Spain_IA", "QUESTIONABLE", 500_000),
        ("D.AG", "D", 1500, "Spain_Roman", "PROVISIONAL_PASS", 500_000),
        ("E.AG", "E", 1200, "Spain_Visigoth", "CRITICAL", 500_000),
        ("F.DG", "F", 0, "Spain_IBS", "PASS", 1_100_000),
    ];
    let snps = [("rs1", 1, 100, 'A', 'C'), ("rs4988235", 2, 136608646, 'G', 'A'), ("rs3", 23, 10, 'A', 'G')];
    let calls = [vec![0, 2, 3], vec![1, 0, 3], vec![1, 2, 3], vec![1, 0, 3], vec![1, 2, 3], vec![1, 0, 3], vec![1, 1, 3]];
    let parts = aadr_release(dir.path(), &people, &snps, &calls);
    let src = dna_db::catalog::source("aadr").unwrap();
    dna_db::import::import(&store, src, &parts, "v66.p1", &mut |_| {}, &|| false).unwrap();
    let a = crate::aadr::AadrGenomes::open(&store).unwrap().unwrap();
    // Questionable and critical people are left out; B counts once, with its .SG record.
    let ids: Vec<&str> = a.samples().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["A.AG", "B.SG", "D.AG", "F.DG"]);
    assert_eq!(a.samples()[0].date_bp, 7000.0);
    assert_eq!(a.samples()[3].date_bp, 0.0);
    let c = a.calls(&[(2, 136608646), (9, 1), (23, 10)]);
    let lct = c[0].as_ref().unwrap();
    assert_eq!((lct.allele1, lct.allele2), ('G', 'A'));
    assert_eq!(lct.copies, vec![Some(2), Some(2), Some(2), Some(1)]);
    assert!(c[1].is_none(), "not in the AADR");
    assert!(c[2].is_none(), "only autosomes");
    // Present-day people are left out of the frequencies: three ancient people with G G.
    let f = ancient::frequencies(a.samples(), lct, 'A');
    assert_eq!(f.total_n, 3);
    assert!(f.cells.iter().all(|cell| cell.freq == 0.0));
    // Not installed: None.
    let empty = dna_db::Store::new(dir.path().join("empty")).unwrap();
    assert!(crate::aadr::AadrGenomes::open(&empty).unwrap().is_none());
}
