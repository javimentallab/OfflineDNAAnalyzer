use super::*;
use dna_core::{Allele, Chrom, Format, Genotype, Variant};
use flate2::{write::GzEncoder, Compression};
use std::io::Write;
use std::path::{Path, PathBuf};

fn gz(path: &Path, text: &str) {
    let mut e = GzEncoder::new(std::fs::File::create(path).unwrap(), Compression::fast());
    e.write_all(text.as_bytes()).unwrap();
    e.finish().unwrap();
}

/// Far apart sites for the ancestry proportions: as many as the analysis needs to estimate them.
fn ancestry_sites() -> Vec<u32> {
    (0..3_000).map(|i| 100_000 + i * 50_000).collect()
}

/// Your copies at the ancestry sites: none, like the Europeans of the panel.
fn european(mut v: Vec<(u32, Allele, Allele, Option<f32>)>) -> Vec<(u32, Allele, Allele, Option<f32>)> {
    v.extend(ancestry_sites().into_iter().map(|p| (p, Allele::C, Allele::C, None)));
    v
}

/// A store with a 4-person panel (chromosome 1) and one score, PGS000004.
fn store(dir: &Path) -> Store {
    let store = Store::new(dir.join("data")).unwrap();
    // Panel: people P1-P4 (EUR, EUR, AFR, AFR). Sites 100 A>G, 200 C>T, 300 A>T, and four
    // far apart (C>T, only in the Africans) for the ancestry proportions.
    let vcf = dir.join("chr1.vcf.gz");
    let mut text = String::from(
        "##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tP1\tP2\tP3\tP4\n\
1\t100\t.\tA\tG\t100\tPASS\tAF=0.5\tGT\t0|0\t0|1\t1|1\t1|1\n\
1\t200\t.\tC\tT\t100\tPASS\tAF=0.25\tGT\t0|0\t0|0\t0|1\t1|0\n\
1\t300\t.\tA\tT\t100\tPASS\tAF=0.5\tGT\t1|1\t0|1\t0|0\t0|1\n",
    );
    for pos in ancestry_sites() {
        text.push_str(&format!("1\t{pos}\t.\tC\tT\t100\tPASS\tAF=0.5\tGT\t0|0\t0|0\t1|1\t1|1\n"));
    }
    gz(&vcf, &text);
    let src = dna_db::catalog::source("imputation_panel").unwrap();
    dna_db::import::import(&store, src, &[vcf], "test", &mut |_| {}, &|| false).unwrap();

    let files: Vec<(&str, String)> = vec![
        (
            "scores.csv",
            "Polygenic Score (PGS) ID,PGS Name,Reported Trait,PGS Development Method,Number of Variants,PGS Publication (PGP) ID,Ancestry Distribution (%) - Source of Variant Associations (GWAS),Ancestry Distribution (%) - Score Development/Training,Ancestry Distribution (%) - PGS Evaluation,License/Terms of Use\n\
PGS000004,PRS313_BC,Breast cancer,Hard-Thresholding Stepwise Forward Regression,5,PGP000002,European:100,,European:100,\"PGS obtained from the Catalog should be cited appropriately, and used...\"\n"
                .into(),
        ),
        (
            "perf.csv",
            "PGS Performance Metric (PPM) ID,Evaluated Score,PGS Sample Set (PSS),PGS Publication (PGP) ID,Odds Ratio (OR),Area Under the Receiver-Operating Characteristic Curve (AUROC),Other Metric(s)\n\
PPM1,PGS000004,PSS1,PGP000099,\"1.61 [1.57,1.65]\",0.63,R² = 0.1\n"
                .into(),
        ),
        (
            "eval.csv",
            "PGS Sample Set (PSS),Polygenic Score (PGS) ID,Number of Individuals,Number of Cases,Broad Ancestry Category\nPSS1,PGS000004,1000,400.0,European\n".into(),
        ),
        ("samples.panel", "sample\tpop\tsuper_pop\tgender\nP1\tGBR\tEUR\tfemale\nP2\tIBS\tEUR\tmale\nP3\tYRI\tAFR\tfemale\nP4\tYRI\tAFR\tmale\n".into()),
    ];
    let mut parts: Vec<PathBuf> = Vec::new();
    for (name, text) in files {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        parts.push(p);
    }
    let score = dir.join("PGS000004.txt.gz");
    gz(
        &score,
        "#pgs_id=PGS000004\n#citation=Mavaddat N et al. Am J Hum Genet (2018)\n\
chr_name\tchr_position\teffect_allele\tother_allele\teffect_weight\thm_chr\thm_pos\n\
1\t100\tG\tA\t1.0\t1\t100\n\
1\t200\tC\tT\t0.5\t1\t200\n\
1\t300\tA\tT\t2.0\t1\t300\n\
1\t400\tA\tG\t3.0\t1\t400\n\
1\t500\tAT\tA\t3.0\t1\t500\n",
    );
    parts.push(score);
    let src = dna_db::catalog::source("pgs_catalog").unwrap();
    dna_db::import::import(&store, src, &parts, "test", &mut |_| {}, &|| false).unwrap();
    store
}

fn genome(sex: Sex, variants: &[(u32, Allele, Allele, Option<f32>)]) -> Genome {
    let v = variants
        .iter()
        .map(|(pos, a, b, imp)| Variant { chrom: Chrom::autosome(1).unwrap(), pos: *pos, rsid: None, reference: None, genotype: Genotype::Diploid(a.clone(), b.clone()), imputed: *imp })
        .collect();
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, sex, v)
}

#[test]
fn score_against_the_reference_people() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // You: 100 AG (one G), 200 read on the other strand as GG = CC (two effect alleles C).
    let g = genome(Sex::Female, &european(vec![(100, Allele::A, Allele::G, None), (200, Allele::G, Allele::G, None)]));
    let r = analyse(&g, &store, "es").unwrap();
    assert_eq!(r.scores.len(), 1);
    let s = &r.scores[0];
    assert_eq!(s.trait_key, "breast_cancer");
    assert_eq!(s.trait_name.local.as_deref(), Some("Cáncer de mama"));
    assert_eq!((s.variants, s.usable, s.in_panel, s.read, s.deduced), (5, 4, 3, 2, 0));
    // Your partial score: G at 100 (+1) and C at 200 (effect C = reference: -0.5 per T, you have none) = 1.
    // Reference partial scores (100 and 200 only): P1 0, P2 1, P3 2 - 0.5 = 1.5, P4 2 - 0.5 = 1.5.
    let eur = s.by_population.iter().find(|p| p.code == "EUR").unwrap();
    assert_eq!(eur.samples, 2);
    assert!((eur.percentile - 75.0).abs() < 1e-9, "{}", eur.percentile);
    let afr = s.by_population.iter().find(|p| p.code == "AFR").unwrap();
    // Both have 1.5: no spread, nothing to compare with.
    assert_eq!((afr.percentile, afr.density.len()), (50.0, 0));
    assert_eq!(s.evaluations.len(), 1);
    assert_eq!(s.evaluations[0].metrics.iter().map(|m| m.kind).collect::<Vec<_>>(), vec!["or", "auc", "r2"]);
    assert_eq!(s.evaluations[0].metrics[0].low, Some(1.57));
    assert!(s.evaluations[0].independent);
    assert!(s.licence_default);
    // Three of the five variants are in the panel: doubtful. (With two people per
    // population the agreement is always perfect.)
    assert_eq!(s.reliability, Reliability::Fair);
    assert_eq!(s.reasons.iter().map(|x| x.code).collect::<Vec<_>>(), vec!["panel_partial"]);
    // Ancestry: position 100 and the far apart ones (200 and 300 are too close to 100); no
    // African allele at those: European, not mixed, and the percentile is Europe's.
    assert_eq!(r.ancestry.sites, 1 + ancestry_sites().len() as u64);
    assert_eq!(r.closest, "EUR");
    assert!(!r.ancestry.mixed);
    assert!(r.ancestry.components[0].share > 0.95, "{:?}", r.ancestry.components);
    assert_eq!(r.ancestry.components.iter().find(|c| c.code == "AMR").unwrap().share, 0.0, "no Latin Americans in this panel");
    assert!((s.percentile - eur.percentile).abs() < 2.0, "{} vs {}", s.percentile, eur.percentile);
    assert!(s.dev_share > 95.0 && s.unrepresented < 0.05);
}

/// A handful of ancestry positions do not estimate proportions: not estimated, as Europeans.
#[test]
fn few_ancestry_positions_are_not_an_estimate() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let mut v = vec![(100, Allele::A, Allele::G, None)];
    v.extend(ancestry_sites().into_iter().take(10).map(|p| (p, Allele::T, Allele::T, None)));
    let r = analyse(&genome(Sex::Female, &v), &store, "es").unwrap();
    assert!(!r.ancestry.estimated && r.ancestry.sites < 20);
    assert_eq!(r.closest, "EUR");
}

#[test]
fn a_mixed_file() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // One copy of the African allele at every far apart site: half and half.
    let mut v = vec![(100, Allele::A, Allele::G, None), (200, Allele::G, Allele::G, None)];
    v.extend(ancestry_sites().into_iter().map(|p| (p, Allele::C, Allele::T, None)));
    let r = analyse(&genome(Sex::Female, &v), &store, "es").unwrap();
    assert!(r.ancestry.mixed, "{:?}", r.ancestry.components);
    let share = |c: &str| r.ancestry.components.iter().find(|x| x.code == c).unwrap().share;
    assert!((share("EUR") - 0.5).abs() < 0.15 && (share("AFR") - 0.5).abs() < 0.15, "{:?}", r.ancestry.components);
    // A score developed only in Europeans: about half of you is not represented.
    let s = &r.scores[0];
    assert!(s.reasons.iter().any(|x| x.code == "ancestry_partial"), "{:?}", s.reasons);
    assert!((s.unrepresented - share("AFR")).abs() < 1e-9);
}

#[test]
fn deduced_positions_and_sex() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // All three panel positions, one deduced; a man for a breast cancer score.
    let g = genome(
        Sex::Male,
        &european(vec![(100, Allele::G, Allele::G, None), (200, Allele::C, Allele::T, None), (300, Allele::A, Allele::A, Some(0.95))]),
    );
    let r = analyse(&g, &store, "en").unwrap();
    let s = &r.scores[0];
    assert_eq!((s.read, s.deduced), (2, 1));
    assert!(s.trait_name.local.is_none());
    assert!((s.agreement - 1.0).abs() < 1e-9, "all panel variants read: same as the whole score");
    assert!(s.reasons.iter().any(|x| x.code == "sex_mismatch"));
    assert_eq!(s.reliability, Reliability::Poor);
}

#[test]
fn positions_for_the_imputation() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let p = score_positions(&store).unwrap();
    assert_eq!(p.on(1), &[100, 200, 300, 400]);
}

/// Deterministic pseudo-random numbers in [0, 1) (xorshift).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Copies of the alternative allele, each from a component drawn with `q`.
    fn genotype(&mut self, f: &[f64; admix::K], q: &[f64; admix::K]) -> u8 {
        (0..2)
            .map(|_| {
                let mut u = self.next();
                let k = (0..admix::K).find(|&k| {
                    u -= q[k];
                    u < 0.0
                });
                (self.next() < f[k.unwrap_or(admix::K - 1)]) as u8
            })
            .sum()
    }
}

/// Five components with frequencies drawn at random; `n` sites on 22 chromosomes.
fn simulated(rng: &mut Rng, n: usize) -> (Vec<[f64; admix::K]>, Vec<u8>) {
    let f: Vec<[f64; admix::K]> = (0..n).map(|_| std::array::from_fn(|_| 0.05 + 0.9 * rng.next())).collect();
    let chrom = (0..n).map(|j| (1 + j * 22 / n) as u8).collect();
    (f, chrom)
}

#[test]
fn admixture_recovers_known_proportions() {
    let mut rng = Rng(42);
    let (f, chrom) = simulated(&mut rng, 6000);
    let sites = admix::Sites { chrom, ..Default::default() };
    let blocks = sites.blocks();
    assert_eq!(blocks.len(), 22);
    let present = [true; admix::K];
    for q in [[0.46, 0.0, 0.0, 0.0, 0.54], [0.2, 0.8, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, 0.0]] {
        let g: Vec<u8> = f.iter().map(|fj| rng.genotype(fj, &q)).collect();
        let e = admix::estimate(&f, &present, &g, &blocks, 4);
        for k in 0..admix::K {
            assert!((e.q[k] - q[k]).abs() < 0.03, "{q:?} -> {:?}", e.q);
            // The interval covers the truth, and is not absurdly wide.
            assert!(e.se[k] < 0.03, "{:?}", e.se);
        }
        assert!((e.q.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    }
    // A component without reference people stays at 0.
    let g: Vec<u8> = f.iter().map(|fj| rng.genotype(fj, &[0.5, 0.5, 0.0, 0.0, 0.0])).collect();
    let q = admix::proportions(&f, &[true, true, false, true, true], &g, &blocks);
    assert_eq!(q[admix::AMR], 0.0);
}

#[test]
fn native_american_component_from_mixed_people() {
    // Hidden fifth component; 120 "Latin Americans" mixing it with the first two.
    let mut rng = Rng(7);
    let (truth, chrom) = simulated(&mut rng, 3000);
    let people: Vec<[f64; admix::K]> = (0..120)
        .map(|_| {
            let nat = 0.1 + 0.85 * rng.next();
            let eur = (1.0 - nat) * (0.6 + 0.4 * rng.next());
            [eur, 1.0 - nat - eur, nat, 0.0, 0.0]
        })
        .collect();
    // Reference counts of 200 unmixed people per fixed group, drawn from the truth.
    let sizes = [200, 200, 120, 200, 200];
    let mut alt = Vec::new();
    let mut amr = Vec::new();
    for fj in &truth {
        let mut a = [0u32; admix::K];
        for k in [admix::EUR, admix::AFR, admix::EAS, admix::SAS] {
            let mut one = [0.0; admix::K];
            one[k] = 1.0;
            a[k] = (0..sizes[k]).map(|_| rng.genotype(fj, &one) as u32).sum();
        }
        for q in &people {
            let x = rng.genotype(fj, q);
            a[admix::AMR] += x as u32;
            amr.push(x);
        }
        alt.push(a);
    }
    let sites = admix::Sites { chrom, you: vec![0; truth.len()], alt, amr };
    let r = admix::reference(&sites, &sizes, people.len(), 4);
    let err: f64 = r.amr_q.iter().zip(&people).map(|(a, b)| (a[admix::AMR] - b[admix::AMR]).abs()).sum::<f64>() / people.len() as f64;
    assert!(err < 0.05, "mean error of the Native American share {err}");
    let ferr: f64 = r.f.iter().zip(&truth).map(|(a, b)| (a[admix::AMR] - b[admix::AMR]).abs()).sum::<f64>() / truth.len() as f64;
    assert!(ferr < 0.08, "mean error of its frequencies {ferr}");
}

#[test]
fn blended_reference() {
    // Two populations of 400 with scores ~N(0, 1) and ~N(2, 1); no Latin Americans.
    let mut rng = Rng(3);
    let normal = |rng: &mut Rng| (-2.0 * rng.next().max(1e-12).ln()).sqrt() * (2.0 * std::f64::consts::PI * rng.next()).cos();
    let has: Vec<f64> = (0..800).map(|i| normal(&mut rng) + if i < 400 { 0.0 } else { 2.0 }).collect();
    let members: Vec<Vec<usize>> = vec![(0..400).collect(), vec![], vec![], vec![], (400..800).collect()];
    let one = blend(&[1.0, 0.0, 0.0, 0.0, 0.0], &members, &[], &has, &has, 0.0);
    let alone = pop_score("EUR", &members[0], &has, &has, 0.0);
    assert!((one.percentile - alone.percentile).abs() < 1e-9 && (one.z - alone.z).abs() < 1e-9, "100 % = that population");
    // Half and half: a score at the midpoint is near the middle of the blend.
    let half = blend(&[0.5, 0.0, 0.0, 0.0, 0.5], &members, &[], &has, &has, 1.0);
    assert!((half.percentile - 50.0).abs() < 6.0, "{}", half.percentile);
    assert!(half.z.abs() < 0.15, "{}", half.z);
    assert!((half.agreement - 1.0).abs() < 1e-9);
    assert!(half.shift.abs() < 1e-9, "the same score: the percentile does not move");
    assert_eq!(half.density.len(), 81);
}

/// The percentile margin: none when the order of the reference people is kept, whatever the
/// scale; with ties sharing their place; large when a missing variant reorders them.
#[test]
fn percentile_margin() {
    let whole: Vec<f64> = (0..100).map(|i| i as f64).collect();
    let scaled: Vec<f64> = whole.iter().map(|x| 3.0 * x - 7.0).collect();
    assert_eq!(percentile_shift(&scaled, &whole), 0.0);
    assert_eq!(ranks(&[1.0, 1.0, 2.0, 0.0]), vec![50.0, 50.0, 87.5, 12.5]);
    // Two clusters (one gene) read, a variant inside each cluster missing: nobody leaves
    // their cluster, but inside it the order is lost.
    let whole: Vec<f64> = (0..100).map(|i| if i < 50 { 0.0 } else { 10.0 } + (i % 50) as f64 * 0.01).collect();
    let part: Vec<f64> = (0..100).map(|i| if i < 50 { 0.0 } else { 10.0 } + ((i * 37) % 50) as f64 * 0.01).collect();
    assert!(correlation(&part, &whole) > 0.99);
    assert!(percentile_shift(&part, &whole) > 20.0, "{}", percentile_shift(&part, &whole));
}

/// A GWAS "multi-ancestry (including European)": for an East Asian person, not missing, only
/// unknown; plain European: missing.
#[test]
fn multi_ancestry_is_not_only_european() {
    let eas = [0.0, 0.0, 0.0, 1.0, 0.0];
    let multi = parse_shares("Multi-ancestry (including European):100");
    assert_eq!(crate::represented(&eas, &multi, &[]), (0.0, 1.0));
    let european = parse_shares("European:100");
    assert_eq!(crate::represented(&eas, &european, &[]), (1.0, 0.0));
    let eur = [1.0, 0.0, 0.0, 0.0, 0.0];
    assert_eq!(crate::represented(&eur, &multi, &[]), (0.0, 0.0));
}

#[test]
fn alleles_and_shares() {
    // Effect G, other A at an A>G site: +1; effect A: -1; other strand C/T: +1 for C... no, G>A.
    assert_eq!(orientation(2, 0, 0, 2), Some(1.0));
    assert_eq!(orientation(0, 2, 0, 2), Some(-1.0));
    assert_eq!(orientation(1, 3, 0, 2), Some(1.0), "C/T is G/A on the other strand");
    assert_eq!(orientation(3, 0, 0, 3), Some(1.0), "A/T: taken as written");
    assert_eq!(orientation(0, 1, 0, 2), None);
    assert_eq!(orientation(NOT_SNV, 0, 0, 2), None);
    let s = parse_shares("European:80.5|East Asian:17.1|African American or Afro-Caribbean:1.3|Sub-Saharan African:1.1");
    assert_eq!(s[0].code, "eur");
    assert!((s.iter().find(|x| x.code == "afr").unwrap().pct - 2.4).abs() < 1e-9);
    assert_eq!(ancestry_code("Multi-ancestry (including European)"), "mae");
    assert_eq!(ancestry_code("Greater Middle Eastern (Middle Eastern, North African or Persian)"), "gme");
    assert_eq!(parse_value("0.6573"), Some((0.6573, None, None)));
    assert_eq!(other_metrics("Partial Correlation (partial-r) = 0.13 [0.11,0.14]")[0].kind, "partial_r");
}
