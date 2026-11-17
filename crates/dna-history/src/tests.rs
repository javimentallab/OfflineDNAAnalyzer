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

#[test]
fn provisional_reader_over_aadr_files() {
    let dir = tempfile::tempdir().unwrap();
    let people = [
        ("A.AG", 7000.0, 43.0, -5.0, "Spain", "Spain_N", "PASS"),
        ("B.AG", 3500.0, 41.0, -3.0, "Spain", "Spain_BA", "QUESTIONABLE"),
        ("C.AG", 2000.0, 40.0, -4.0, "Spain", "Spain_IA", "PASS"),
    ];
    let snps = [("rs4988235", 2, 136608646, 'G', 'A')];
    let parts = dna_db::aadr::write_test_set(dir.path(), &people, &snps, &[vec![2], vec![0], vec![1]]).unwrap();
    let db = dir.path().join("aadr.sqlite");
    let mut conn = rusqlite_conn(&db);
    dna_db::aadr::import(&mut conn, &parts, &db, &mut |_| {}, &|| false).unwrap();
    drop(conn);
    let a = dna_db::aadr::Aadr::from_parts(rusqlite_conn(&db), dna_db::aadr::geno_path(&db)).unwrap();
    let p = crate::provisional::ProvisionalAadr::new(a);
    // The questionable person is left out, and the genotypes follow the samples kept.
    assert_eq!(p.samples().len(), 2);
    let c = p.calls(&[(2, 136608646)]).pop().unwrap().unwrap();
    assert_eq!(c.copies, vec![Some(2), Some(1)]);
}

fn rusqlite_conn(p: &std::path::Path) -> rusqlite::Connection {
    rusqlite::Connection::open(p).unwrap()
}
