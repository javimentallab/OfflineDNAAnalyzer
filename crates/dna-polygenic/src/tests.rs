use super::*;
use dna_core::{Format, Variant};
use flate2::{write::GzEncoder, Compression};
use std::io::Write;
use std::path::{Path, PathBuf};

fn gz(path: &Path, text: &str) {
    let mut e = GzEncoder::new(std::fs::File::create(path).unwrap(), Compression::fast());
    e.write_all(text.as_bytes()).unwrap();
    e.finish().unwrap();
}

/// A store with a 4-person panel (chromosome 1) and one score, PGS000004.
fn store(dir: &Path) -> Store {
    let store = Store::new(dir.join("data")).unwrap();
    // Panel: people P1-P4 (EUR, EUR, AFR, AFR). Sites 100 A>G, 200 C>T, 300 A>T.
    let vcf = dir.join("chr1.vcf.gz");
    gz(
        &vcf,
        "##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tP1\tP2\tP3\tP4\n\
1\t100\t.\tA\tG\t100\tPASS\tAF=0.5\tGT\t0|0\t0|1\t1|1\t1|1\n\
1\t200\t.\tC\tT\t100\tPASS\tAF=0.25\tGT\t0|0\t0|0\t0|1\t1|0\n\
1\t300\t.\tA\tT\t100\tPASS\tAF=0.5\tGT\t1|1\t0|1\t0|0\t0|1\n",
    );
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
    let g = genome(Sex::Female, &[(100, Allele::A, Allele::G, None), (200, Allele::G, Allele::G, None)]);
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
    // Population closest to AG / GG(=CC): EUR.
    assert_eq!(r.closest, "EUR");
    assert_eq!(r.ancestry_sites, 2);
}

#[test]
fn deduced_positions_and_sex() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // All three panel positions, one deduced; a man for a breast cancer score.
    let g = genome(
        Sex::Male,
        &[(100, Allele::G, Allele::G, None), (200, Allele::C, Allele::T, None), (300, Allele::A, Allele::A, Some(0.95))],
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
    assert_eq!(p[&1], vec![100, 200, 300, 400]);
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
