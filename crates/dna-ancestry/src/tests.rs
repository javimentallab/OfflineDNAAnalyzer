use super::*;
use dna_core::{Allele, Format, Variant};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

const POPS: [&str; 4] = ["Basque", "French", "Yoruba", "Han"];
const PEOPLE: u32 = 20;
const PER_CHROM: u32 = 300;

/// A store with an HGDP-like reference: four populations of 20 people, 300 sites on each
/// autosome every 25 kb (A>G); the frequencies of each population, for simulating a person.
fn store(dir: &Path) -> (Store, Vec<Vec<f64>>) {
    let store = Store::new(dir.join("data")).unwrap();
    let out = store.panel_dir("hgdp");
    let mut col = ancref::Collector::new(&out, POPS.len(), false).unwrap();
    let mut r = Lcg(3);
    let mut freqs = Vec::new();
    for chrom in 1..=22u8 {
        for i in 0..PER_CHROM {
            let base = 0.2 + 0.6 * r.next();
            // Europeans close to each other, Yoruba and Han further away.
            let f: Vec<f64> = [0.05, 0.05, 0.35, 0.35].iter().map(|d| (base + d * (r.next() * 2.0 - 1.0)).clamp(0.01, 0.99)).collect();
            let alt: Vec<u8> = f.iter().map(|x| (x * 2.0 * PEOPLE as f64).round() as u8).collect();
            assert!(col.push(chrom, 100_000 + i * 25_000, 0, 2, &alt, &[], 2 * PEOPLE * POPS.len() as u32).unwrap() || true);
            freqs.push(f);
        }
    }
    col.finish().unwrap();
    let pops = POPS.iter().map(|p| ancref::PopInfo { code: p.to_string(), region: "EUROPE".into(), lat: Some(43.0), lon: Some(0.0), samples: PEOPLE }).collect();
    ancref::write_meta(&out, &ancref::RefMeta { pops }).unwrap();
    store
        .mark_installed("hgdp", dna_db::Installed { version: "test".into(), installed_at: "today".into(), disk_bytes: 1, rows: 1, schema: dna_db::catalog::Importer::HgdpReference.schema() })
        .unwrap();
    (store, freqs)
}

/// Someone `mix` of each population (in POPS order), every site read.
fn person(freqs: &[Vec<f64>], mix: [f64; 4], seed: u64) -> Genome {
    let mut r = Lcg(seed);
    let mut v = Vec::new();
    let mut i = 0;
    for chrom in 1..=22u8 {
        for k in 0..PER_CHROM {
            let p: f64 = (0..4).map(|c| mix[c] * freqs[i][c]).sum();
            let a = if r.next() < p { Allele::G } else { Allele::A };
            let b = if r.next() < p { Allele::G } else { Allele::A };
            v.push(Variant { chrom: Chrom::autosome(chrom).unwrap(), pos: 100_000 + k * 25_000, rsid: None, reference: None, genotype: Genotype::Diploid(a, b), imputed: None });
            i += 1;
        }
    }
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Female, v)
}

#[test]
fn mixture_and_closest_population() {
    let dir = tempfile::tempdir().unwrap();
    let (store, freqs) = store(dir.path());
    let g = person(&freqs, [0.7, 0.0, 0.3, 0.0], 5);
    let r = analyse(&g, &store, "es").unwrap();
    assert_eq!(r.references.len(), 1);
    let h = &r.references[0];
    assert_eq!((h.id, h.tab), ("hgdp", "hgdp"));
    assert_eq!(h.sites, 22 * PER_CHROM as u64);
    assert_eq!(h.chromosomes, 22);
    let share = |c: &str| h.components.iter().find(|x| x.code == c).unwrap();
    let basque = share("hgdp_basque");
    let africa = share("hgdp_west_africa");
    assert!((basque.share + share("hgdp_west_europe").share - 0.7).abs() < 0.08, "{:?}", h.components);
    assert!((africa.share - 0.3).abs() < 0.06, "{}", africa.share);
    assert!(basque.low <= basque.share && basque.share <= basque.high);
    // Components with no population in this reference stay at zero.
    assert_eq!(share("hgdp_san").share, 0.0);
    assert_eq!(share("hgdp_san").reliability, Reliability::Poor);
    assert_eq!(africa.reliability, Reliability::Fair, "few sites in this test: {:?}", africa.reasons);
    // Closest: a European population; ranks start at 1 and distances grow.
    assert_eq!(h.populations[0].rank, 1);
    assert_eq!(h.populations[0].distance, 0.0);
    assert!(["Basque", "French"].contains(&h.populations[0].code.as_str()), "{:?}", h.populations[0].code);
    assert!(h.populations.windows(2).all(|w| w[0].distance <= w[1].distance));
    assert_eq!(h.populations.last().unwrap().code, "Han");
}

#[test]
fn a_cancelled_analysis_stops() {
    let dir = tempfile::tempdir().unwrap();
    let (store, freqs) = store(dir.path());
    let g = person(&freqs, [0.7, 0.0, 0.3, 0.0], 5);
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    assert!(matches!(analyse_cancellable(&g, &store, "es", None, &Cancel::new(flag.clone())), Err(AncestryError::Cancelled)));
    flag.store(false, Ordering::Relaxed);
    assert_eq!(analyse_cancellable(&g, &store, "es", None, &Cancel::new(flag)).unwrap().references.len(), 1);
}

#[test]
fn nothing_installed_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("data")).unwrap();
    let g = Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Female, vec![]);
    assert!(matches!(analyse(&g, &store, "es"), Err(AncestryError::NoReference)));
}

#[test]
fn deduced_positions_only_fill_gaps() {
    // Read at 0 and 50 kb; deduced at 10 kb (too close), 30 kb (free) and 35 kb (too close to 30).
    let user = vec![(0, 0, 2, false), (10_000, 0, 2, true), (30_000, 0, 2, true), (35_000, 0, 2, true), (50_000, 2, 2, false)];
    let sel = select(&user, SPACING, |_| true, |pos| Some((pos as usize / 1000, 0, 2)));
    assert_eq!(sel, vec![(0, 1, false), (30, 1, true), (50, 2, false)]);
    // Deduced positions where the imputation drops "same as the reference": never used
    // (35 kb would be the next candidate, but it is too close to the read 50 kb).
    let sel = select(&user, SPACING, |pos| pos != 30_000, |pos| Some((pos as usize / 1000, 0, 2)));
    assert_eq!(sel, vec![(0, 1, false), (50, 2, false)]);
}

/// A gVCF: the reference positions inside a block called `0/0` count as the reference, the
/// others not listed stay unread; a chip file never assumes anything.
#[test]
fn reference_blocks_fill_the_reference() {
    let text = "##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS\n\
1\t1000\t.\tA\t<NON_REF>\t.\t.\tEND=30000\tGT\t0/0\n\
1\t40000\t.\tA\tG\t50\tPASS\t.\tGT\t1/1\n";
    let mut g = Genome::from_parsed(dna_core::reader::read_text(std::io::Cursor::new(text.as_bytes().to_vec())).unwrap());
    g.build = Build::GRCh37;
    let a = dna_db::assumed::AssumedReference::grch37(&g).unwrap();
    let user = vec![(40_000, 2, 2, false)];
    let sites = [(5_000, 0), (40_000, 0), (60_000, 0)];
    let filled = with_reference(&user, 1, Some(&a), sites.into_iter());
    assert_eq!(filled.as_ref(), &[(5_000, 0, 0, false), (40_000, 2, 2, false)]);
    let sel = select(&filled, SPACING, |_| false, |pos| Some((pos as usize / 1000, 0, 2)));
    assert_eq!(sel, vec![(5, 0, false), (40, 2, false)]);
    assert_eq!(with_reference(&user, 1, None, sites.into_iter()).as_ref(), user.as_slice());
}

#[test]
fn reliability_of_a_component() {
    // Measured levels: 40 % with a narrow interval, 30 %, and under 30 %.
    assert_eq!(component_reliability(0.6, 0.02, 0.56, 100, 50_000, false, false).0, Reliability::Good);
    assert_eq!(component_reliability(0.4, 0.05, 0.30, 100, 50_000, false, false).0, Reliability::Good);
    assert_eq!(component_reliability(0.35, 0.03, 0.29, 100, 50_000, false, false), (Reliability::Fair, vec!["minor_share"]));
    assert_eq!(component_reliability(0.06, 0.01, 0.04, 100, 50_000, false, false).1, vec!["small_share"]);
    assert_eq!(component_reliability(0.5, 0.15, 0.2, 100, 50_000, false, false), (Reliability::Fair, vec!["wide_interval"]));
    assert_eq!(component_reliability(0.3, 0.1, 0.1, 100, 50_000, false, false).1, vec!["minor_share", "wide_interval"]);
    assert_eq!(component_reliability(0.05, 0.03, 0.0, 100, 50_000, false, false).1, vec!["small_share", "touches_zero"]);
    assert_eq!(component_reliability(0.01, 0.001, 0.008, 100, 50_000, false, false).0, Reliability::Poor);
    assert_eq!(component_reliability(0.6, 0.02, 0.56, 100, 1_000, false, false).0, Reliability::Poor);
    assert_eq!(component_reliability(0.6, 0.02, 0.56, 3, 50_000, false, false).0, Reliability::Fair);
    // By country (`fine`) a reliable component needs 50 %.
    assert_eq!(component_reliability(0.45, 0.04, 0.37, 100, 50_000, false, true), (Reliability::Fair, vec!["minor_share"]));
    assert_eq!(component_reliability(0.5, 0.05, 0.4, 100, 50_000, false, true).0, Reliability::Good);
}
