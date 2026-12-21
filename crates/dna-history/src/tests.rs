use crate::ancient::{self, AncientGenomes, AncientSample, Layout, SiteCalls, WORLD};
use crate::{analyse_with, Reliability};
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

fn sample(id: &str, bp: f64, country: &str, lat: f64, lon: f64) -> AncientSample {
    AncientSample { id: id.into(), date_bp: bp, lat: Some(lat), lon: Some(lon), country: country.into(), group: format!("{country}_{bp}"), snps: 500_000, diploid: id.ends_with(".DG") }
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
    fn calls(&self, sites: &[(u8, u32)]) -> Result<Vec<Option<SiteCalls>>, String> {
        Ok(sites.iter().map(|&s| (s == (2, 136608646)).then(|| SiteCalls { allele1: 'G', allele2: 'A', copies: self.lct.clone() })).collect())
    }
}

/// An AADR that cannot be read: every variant says so, not "not in the AADR".
#[test]
fn an_aadr_that_cannot_be_read() {
    struct Broken(Vec<AncientSample>);
    impl AncientGenomes for Broken {
        fn samples(&self) -> &[AncientSample] {
            &self.0
        }
        fn calls(&self, _: &[(u8, u32)]) -> Result<Vec<Option<SiteCalls>>, String> {
            Err("damaged".into())
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let store = dna_db::Store::new(dir.path()).unwrap();
    let g = Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Unknown, vec![v(4988235, 2, 136608646, "AG", false)]);
    let r = analyse_with(&g, &store, "es", &Broken(vec![]));
    let a = r.variants[0].aadr.as_ref().unwrap();
    assert!(a.error && !a.found);
    assert!(a.regions.iter().all(|x| x.reasons.contains(&"aadr_read_error".to_string()) && !x.reasons.contains(&"not_in_aadr".to_string())));
}

fn fake() -> Fake {
    // Copies of G (the first allele): 2 = no persistence allele, 0 = two copies of A.
    let samples = vec![
        sample("N1.AG", 7200.0, "Spain", 40.0, -4.0),    // 5250 BC: 10,000-7,000 years ago
        sample("N2.AG", 7100.0, "Portugal", 40.0, -8.0), // 5150 BC
        sample("B1.AG", 3800.0, "Spain", 40.0, -3.0),    // 1850 BC: 4,000-3,000 years ago
        sample("B1.SG", 3800.0, "Spain", 40.0, -3.0),    // the same person again
        sample("R1.AG", 1800.0, "Spain", 40.0, -5.0),    // 150 AD: 2,000-1,000 years ago
        sample("R2.AG", 1800.0, "Spain", 40.0, -5.0),
        sample("M1.AG", 700.0, "Spain", 40.0, -4.0),     // 1250 AD, no data
        sample("X1.AG", 3000.0, "Germany", 50.0, 10.0),  // 1050 BC
        sample("Z1.AG", 3000.0, "China", 35.0, 110.0),   // 1050 BC, East Asia
        sample("A1.AG", 2000.0, "Atlantis", 0.0, 0.0),   // a place of no region
        sample("P1.AG", 0.0, "Spain", 40.0, -4.0),       // present-day
    ];
    let lct = vec![Some(2), Some(2), Some(1), Some(0), Some(2), Some(0), None, Some(1), Some(0), Some(0), Some(0)];
    Fake { samples, lct }
}

#[test]
fn frequencies_by_region_and_period() {
    let f = fake();
    let calls = f.calls(&[(2, 136608646)]).unwrap().pop().unwrap().unwrap();
    let layout = Layout::new(&f.samples);
    let r = ancient::frequencies(&layout, &f.samples, &calls, 'A', false);
    assert!(r.found);
    let cell = |reg: &str, ep: &str| r.cells.iter().find(|c| c.region == reg && c.epoch == ep);
    assert_eq!(cell("iberia", "ago_7000").unwrap().freq, 0.0);
    assert_eq!(cell("iberia", "ago_7000").unwrap().n, 2);
    // The person listed twice counts once (the first one).
    assert_eq!(cell("iberia", "ago_3000").unwrap().n, 1);
    assert_eq!(cell("iberia", "ago_3000").unwrap().freq, 0.5);
    assert_eq!(cell("iberia", "ago_1000").unwrap().freq, 0.5);
    assert!(cell("iberia", "ago_500").is_none());
    assert_eq!(cell("west_central_europe", "ago_3000").unwrap().freq, 0.5);
    assert_eq!(cell("east_asia", "ago_3000").unwrap().freq, 1.0);
    // The whole world adds up every region of the period.
    let w = cell(WORLD, "ago_3000").unwrap();
    assert_eq!(w.n, 3);
    assert!((w.freq - 2.0 / 3.0).abs() < 1e-9);
    assert_eq!(r.total_n, 7);
    // Every region and the world are summarised, also those without data.
    assert_eq!(r.regions.len(), ancient::region_ids().len() + 1);
    let iberia = r.region("iberia").unwrap();
    assert_eq!(iberia.n, 5);
    let first = iberia.first.as_ref().unwrap();
    assert_eq!((first.id.as_str(), first.year), ("B1.AG", -1850));
    assert_eq!(iberia.common_from, None, "no period with 5 people");
    assert_eq!(r.region(WORLD).unwrap().first.as_ref().unwrap().id, "B1.AG");
    assert_eq!(r.region("east_asia").unwrap().first.as_ref().unwrap().id, "Z1.AG");
    // A single oldest carrier is not confirmed: in Iberia, B1 (1850 BC) and R2 (150 AD) are
    // too far apart; X1 (Germany) and Z1 (China) are of other regions, which do not confirm
    // each other in the whole world either.
    assert_eq!((iberia.carriers, iberia.first_confirmed.is_none(), iberia.first_carriers), (2, true, 0));
    let w = r.region(WORLD).unwrap();
    assert_eq!((w.first_confirmed.is_none(), w.first_carriers, w.carriers), (true, 0, 4));
    assert_eq!(r.region("east_asia").unwrap().first_confirmed.as_ref().map(|c| c.id.as_str()), None);
    let oceania = r.region("oceania").unwrap();
    assert_eq!((oceania.n, oceania.reliability, oceania.reasons[0].as_str()), (0, Reliability::Poor, "region_none"));
    // Same allele asked on the other strand.
    let other = ancient::frequencies(&layout, &f.samples, &calls, 'T', false);
    assert_eq!(other.cells.len(), r.cells.len());
    // The globe: the points name places of the layout, with the people with data there.
    for p in &r.points {
        assert!((p.0 as usize) < layout.places.len());
    }
    let china = layout.places.iter().position(|p| p.region == "east_asia").unwrap() as u32;
    let pt = r.points.iter().find(|p| p.0 == china).unwrap();
    assert_eq!((pt.1, pt.2), (1, 1.0));
    assert!(layout.places.iter().all(|p| p.region != "iberia" || p.epoch != "ago_0"), "present-day people are not places");
}

#[test]
fn first_carrier_needs_another_one_within_the_window() {
    let c = |id: &str, group: &str, year: i32| ancient::Carrier { id: id.into(), group: group.into(), country: "c".into(), year, copies: 1, snps: Some(100_000) };
    // Alone at -6000; two relatives of the same site at -4000; then two groups within 1000
    // years of -2900.
    let mut list = vec![c("late", "h", -2100), c("old", "a", -6000), c("r1", "s", -4000), c("r2", "s", -3990), c("b", "g", -2900), c("c", "h", -1500)];
    let (first, n) = ancient::confirm(&mut list);
    assert_eq!((first.unwrap().id.as_str(), n), ("b", 2));
    let mut alone = vec![c("x", "g", -100)];
    let (none, zero) = ancient::confirm(&mut alone);
    assert!(none.is_none() && zero == 0);
    // People with few positions read do not count.
    let mut f = fake();
    f.samples.push(sample("B2.AG", 3500.0, "Spain", 41.0, -3.0)); // 1550 BC
    f.lct.push(Some(1));
    let calls = f.calls(&[(2, 136608646)]).unwrap().pop().unwrap().unwrap();
    let r = ancient::frequencies(&Layout::new(&f.samples), &f.samples, &calls, 'A', false);
    let ib = r.region("iberia").unwrap();
    assert_eq!((ib.first_confirmed.as_ref().unwrap().id.as_str(), ib.first_carriers, ib.carriers), ("B1.AG", 2, 3));
    // The whole world takes the oldest confirmed of the regions.
    assert_eq!(r.region(WORLD).unwrap().first_confirmed.as_ref().unwrap().id, "B1.AG");
    for s in f.samples.iter_mut().filter(|s| s.id == "B2.AG") {
        s.snps = 5_000;
    }
    let r = ancient::frequencies(&Layout::new(&f.samples), &f.samples, &calls, 'A', false);
    assert!(r.region("iberia").unwrap().first_confirmed.is_none());
}

#[test]
fn wilson_interval() {
    let (lo, hi) = ancient::wilson(0.5, 10.0);
    assert!((lo - 0.2366).abs() < 1e-3 && (hi - 0.7634).abs() < 1e-3);
    assert_eq!(ancient::wilson(0.0, 0.0), (0.0, 1.0));
}

#[test]
fn equal_periods_for_the_whole_world() {
    assert_eq!(ancient::epoch_of(-9000.0), Some("ago_10000"));
    assert_eq!(ancient::epoch_of(-6000.0), Some("ago_7000"));
    assert_eq!(ancient::epoch_of(-2500.0), Some("ago_4000"));
    assert_eq!(ancient::epoch_of(-0.5), Some("ago_2000"));
    assert_eq!(ancient::epoch_of(800.0), Some("ago_1000"));
    assert_eq!(ancient::epoch_of(1700.0), Some("ago_0"));
    assert_eq!(ancient::epoch_of(1950.0), None);
    // The bands follow each other without gaps, in calendar years and in years ago.
    for w in ancient::EPOCHS.windows(2) {
        assert_eq!(w[0].2, w[1].1);
        assert_eq!(w[1].3, Some(w[0].4));
    }
    assert_eq!(ancient::region_ids().len(), 21);
}

#[test]
fn whole_analysis_with_a_fake_aadr() {
    let dir = tempfile::tempdir().unwrap();
    let store = dna_db::Store::new(dir.path()).unwrap();
    // Lactase AG read; light skin of SLC45A2 GG deduced by imputation; light skin of SLC24A5 on
    // the other strand (TT = AA). (The HERC2 blue-eyes variant used here before was removed for
    // patent EP2195448.)
    let g = Genome::from_variants(
        Format::TwentyThreeAndMe,
        Build::GRCh37,
        Sex::Unknown,
        vec![v(4988235, 2, 136608646, "AG", false), v(16891982, 5, 33951693, "GG", true), v(1426654, 15, 48426484, "TT", false)],
    );
    let r = analyse_with(&g, &store, "es", &fake());
    assert_eq!(r.format, crate::REPORT_FORMAT);
    assert_eq!(r.variants.len(), 3);
    let lct = r.variants.iter().find(|x| x.id == "lct_lactase").unwrap();
    assert_eq!((lct.copies, lct.genotype.as_str()), (1, "AG"));
    assert!(lct.title.contains("lactasa"));
    assert_eq!(lct.study_reliability, Reliability::Good);
    let iberia = lct.arrivals.iter().find(|a| a.region == "iberia").unwrap();
    assert_eq!((iberia.people.as_str(), iberia.year), ("steppe", Some(-2500)));
    assert!(iberia.references.iter().any(|x| x.url == "https://doi.org/10.1126/science.aav4040"));
    let a = lct.aadr.as_ref().unwrap();
    assert!(a.found && a.region("iberia").unwrap().n == 5);
    assert_eq!(a.region("iberia").unwrap().reliability, Reliability::Poor);
    assert!(lct.today.is_none(), "no present-day base installed");
    let deduced = r.variants.iter().find(|x| x.id == "slc45a2_skin").unwrap();
    assert!(deduced.imputed && deduced.copies == 2);
    // Fair evidence, one step lower for being deduced.
    assert_eq!(deduced.study_reliability, Reliability::Poor);
    let ea = deduced.aadr.as_ref().unwrap();
    assert!(!ea.found);
    // Not in the AADR, and deduced: every region says so.
    assert!(ea.regions.iter().all(|x| x.reliability == Reliability::Poor && x.reasons == ["not_in_aadr", "imputed"]));
    let skin = r.variants.iter().find(|x| x.id == "slc24a5_skin").unwrap();
    assert_eq!((skin.copies, skin.genotype.as_str()), (2, "AA"));
    assert_eq!(r.unread.len(), crate::variants::table().len() - 3);
    // The gene and rsID of each one not read, in the same order, for the line above the tabs.
    assert_eq!(r.unread_snps.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), r.unread);
    let irf4 = r.unread_snps.iter().find(|s| s.id == "irf4_pigment").unwrap();
    assert_eq!((irf4.gene.as_str(), irf4.rsid), ("IRF4", 12203592));
    assert_eq!(r.regions.len(), 21);
    assert_eq!(r.epochs.len(), ancient::EPOCHS.len());
    assert_eq!((r.epochs[0].start, r.epochs[0].older, r.epochs[0].younger), (None, None, 10000));
    assert!(!r.places.is_empty());
    assert_eq!(r.bases_used[0].id, "history_table");
    // The report goes to the interface as JSON; the globe points are short arrays.
    let json = serde_json::to_string(&r).unwrap();
    assert!(json.contains("\"trait\":"));
    assert!(json.contains("\"points\":[["));
}

#[test]
fn no_herc2_eye_colour() {
    // Removed for patent EP2195448 (iris colour from HERC2); it can come back after 20-Aug-2027.
    assert!(crate::variants::table().iter().all(|v| v.id != "herc2_eyes" && v.snp.rsid != 12913832));
}

#[test]
fn reliability_of_a_region() {
    assert_eq!(ancient::judge(false, 0, 0, false).0, Reliability::Poor);
    assert_eq!(ancient::judge(true, 300, 6, false).0, Reliability::Good);
    assert_eq!(ancient::judge(true, 300, 6, true).0, Reliability::Fair);
    assert_eq!(ancient::judge(true, 300, 3, false).0, Reliability::Fair);
    assert_eq!(ancient::judge(true, 40, 2, false).0, Reliability::Fair);
    assert_eq!(ancient::judge(true, 12, 2, false), (Reliability::Poor, vec!["region_small".to_string()]));
    assert_eq!(ancient::judge(true, 0, 0, false).1, ["region_none"]);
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
        // Archaic humans are left out.
        ("G.DG", "G", 53950, "France_GrotteMandrin_Neanderthal", "PASS", 900_000),
        ("H.DG", "H", 63900, "Russia_Denisova", "PASS", 900_000),
    ];
    let snps = [("rs1", 1, 100, 'A', 'C'), ("rs4988235", 2, 136608646, 'G', 'A'), ("rs3", 23, 10, 'A', 'G')];
    let calls = [vec![0, 2, 3], vec![1, 0, 3], vec![1, 2, 3], vec![1, 0, 3], vec![1, 2, 3], vec![1, 0, 3], vec![1, 1, 3], vec![1, 0, 3], vec![1, 0, 3]];
    let parts = aadr_release(dir.path(), &people, &snps, &calls);
    let src = dna_db::catalog::source("aadr").unwrap();
    dna_db::import::import(&store, src, &parts, "v66.p1", &mut |_| {}, &|| false).unwrap();
    let a = crate::aadr::AadrGenomes::open(&store).unwrap().unwrap();
    // Questionable and critical people are left out; B counts once, with its .SG record.
    let ids: Vec<&str> = a.samples().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["A.AG", "B.SG", "D.AG", "F.DG"]);
    assert_eq!(a.samples()[0].date_bp, 7000.0);
    assert_eq!(a.samples()[3].date_bp, 0.0);
    let c = a.calls(&[(2, 136608646), (9, 1), (23, 10)]).unwrap();
    let lct = c[0].as_ref().unwrap();
    assert_eq!((lct.allele1, lct.allele2), ('G', 'A'));
    assert_eq!(lct.copies, vec![Some(2), Some(2), Some(2), Some(1)]);
    assert!(c[1].is_none(), "not in the AADR");
    assert!(c[2].is_none(), "only autosomes");
    // Present-day people are left out of the frequencies: three ancient people with G G.
    let f = ancient::frequencies(&Layout::new(a.samples()), a.samples(), lct, 'A', false);
    assert_eq!(f.total_n, 3);
    assert!(f.cells.iter().all(|cell| cell.freq == 0.0));
    // Not installed: None.
    let empty = dna_db::Store::new(dir.path().join("empty")).unwrap();
    assert!(crate::aadr::AadrGenomes::open(&empty).unwrap().is_none());
}
