//! A small simulated AADR: populations drifted from a common ancestor, ancient people drawn
//! from them, and a file drawn from one of them.
use super::*;
use dna_core::{Allele, Build, Chrom, Genotype, Sex, Variant};
use std::path::{Path, PathBuf};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Group, number of people, diploid, population index, date.
const PEOPLE: &[(&str, usize, bool, usize, u32)] = &[
    ("Mbuti", 6, true, 0, 0),
    ("Spain_Mesolithic", 6, false, 1, 8000),
    ("Turkey_N", 6, false, 2, 8200),
    ("Russia_Samara_EBA_Yamnaya", 6, false, 3, 4900),
    ("Spain_BA", 4, false, 4, 3600),
    ("Italy_Lazio_ImperialRoman", 4, false, 5, 1800),
    ("CEU", 15, true, 6, 0),
    ("IBS", 15, true, 7, 0),
];
const SNPS: usize = 30_000;

fn write_release(dir: &Path, freqs: &[Vec<f64>], r: &mut Lcg) -> Vec<PathBuf> {
    let mut anno = String::from(
        "Genetic ID\tIndividual ID\tDate mean in BP in years before 1950 CE\tGroup ID\tLocality\tPolitical Entity\tLatitude\tLongitude\tData type\tSNPs hit on autosomal targets (1240k snpset)\tASSESSMENT\n",
    );
    let mut ind = String::new();
    let rl = SNPS.div_ceil(4);
    let mut records: Vec<u8> = Vec::new();
    let mut n = 0;
    for &(group, count, diploid, pop, date) in PEOPLE {
        for i in 0..count {
            let id = format!("{group}{i}");
            let suffix = if diploid { "DG" } else { "AG" };
            anno.push_str(&format!("{id}.{suffix}\t{id}\t{date}\t{group}\tSomewhere\tSpain\t40.0\t-3.0\t{}\t{SNPS}\tPass\n", if diploid { "Shotgun.diploid" } else { "1240k" }));
            ind.push_str(&format!("{id}.{suffix} U {group}\n"));
            let mut rec = vec![0u8; rl];
            for (j, &p) in freqs[pop].iter().enumerate() {
                let v: u8 = if r.next() < 0.1 {
                    3
                } else if diploid {
                    (r.next() < p) as u8 + (r.next() < p) as u8
                } else {
                    2 * (r.next() < p) as u8
                };
                rec[j >> 2] |= v << (6 - 2 * (j & 3));
            }
            records.extend(rec);
            n += 1;
        }
    }
    let mut snp = String::new();
    for j in 0..SNPS {
        snp.push_str(&format!("rs{} {} 0.0 {} A G\n", j + 1, 1 + j / 1500, 1000 + (j % 1500) * 1000));
    }
    let mut geno = format!("TGENO {n} {SNPS} 0 0").into_bytes();
    geno.resize(48, 0);
    geno.extend(records);
    let paths: Vec<PathBuf> = ["anno", "ind", "snp", "geno"].iter().map(|x| dir.join(format!("r.{x}"))).collect();
    std::fs::write(&paths[0], anno).unwrap();
    std::fs::write(&paths[1], ind).unwrap();
    std::fs::write(&paths[2], snp).unwrap();
    std::fs::write(&paths[3], geno).unwrap();
    paths
}

/// Populations: 0 = outgroup; 1-3 = the sources; 4 = a mixture of them (40 % farmer, 30 %
/// each of the others) with its own drift; 5 = unrelated to 4; 6 and 7 = today's people
/// (7 descends from 4).
fn populations(r: &mut Lcg) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::new(); 8];
    for _ in 0..SNPS {
        let anc = 0.1 + 0.8 * r.next();
        let drift = |r: &mut Lcg, x: f64, d: f64| (x + (r.next() - 0.5) * d).clamp(0.02, 0.98);
        let o = drift(r, anc, 0.5);
        let euro = drift(r, anc, 0.3);
        let s: [f64; 3] = std::array::from_fn(|_| drift(r, euro, 0.4));
        let mix = 0.3 * s[0] + 0.4 * s[1] + 0.3 * s[2];
        out[0].push(o);
        out[1].push(s[0]);
        out[2].push(s[1]);
        out[3].push(s[2]);
        let four = drift(r, mix, 0.3);
        out[4].push(four);
        out[5].push(drift(r, euro, 0.5));
        out[6].push(drift(r, euro, 0.2));
        out[7].push(drift(r, four, 0.1));
    }
    out
}

fn genome_from(freqs: &[f64], r: &mut Lcg) -> Genome {
    let base = |b: bool| if b { Allele::A } else { Allele::G };
    let variants = freqs
        .iter()
        .enumerate()
        .map(|(j, &p)| Variant {
            chrom: Chrom::autosome(1 + (j / 1500) as u8).unwrap(),
            pos: 1000 + (j % 1500) as u32 * 1000,
            rsid: Some(j as u32 + 1),
            reference: None,
            genotype: Genotype::Diploid(base(r.next() < p), base(r.next() < p)),
            imputed: None,
        })
        .collect();
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Unknown, variants)
}

#[test]
fn closest_people_and_components() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("data")).unwrap();
    let mut r = Lcg(7);
    let pops = populations(&mut r);
    let parts = write_release(dir.path(), &pops, &mut r);
    dna_db::import::import(&store, dna_db::catalog::source(AADR).unwrap(), &parts, "v1", &mut |_| {}, &|| false).unwrap();
    let g = genome_from(&pops[4], &mut r);
    let rep = analyse(&g, &store, &|| false).unwrap();

    // The model: about 30 / 40 / 30.
    let c = rep.components.as_ref().unwrap();
    let share: Vec<f64> = c.parts.iter().map(|p| p.share).collect();
    assert!((share[0] - 0.3).abs() < 0.08 && (share[1] - 0.4).abs() < 0.08 && (share[2] - 0.3).abs() < 0.08, "{share:?}");
    assert_eq!(c.sources.iter().map(|s| s.people).collect::<Vec<_>>(), vec![6, 6, 6]);

    // The group drawn from the same population is the most alike; the unrelated one, not.
    assert_eq!(rep.groups[0].group_id, "Spain_BA");
    assert_eq!(rep.groups[0].period, "bronze_age");
    assert_eq!(rep.groups[0].country_code.as_deref(), Some("ES"));
    let roman = rep.groups.iter().find(|g| g.group_id == "Italy_Lazio_ImperialRoman").unwrap();
    assert!(roman.distance > rep.groups[0].distance);
    assert_eq!(rep.individuals[0].group_id, "Spain_BA");
    assert!(rep.individuals.iter().all(|p| p.group_id != "Mbuti" && p.group_id != "IBS"), "present-day people are not compared");
    assert_eq!(rep.coverage.present_day_skipped, 36);
    assert!(rep.individuals[0].snps > 10_000 && rep.coverage.snps_compared > 10_000);
    assert_eq!(rep.bases_used[0].id, "aadr");

    // An imputation keeps both alleles at the AADR positions.
    assert_eq!(imputation_sites(&store).len(), SNPS);
}

#[test]
fn reliability_levels() {
    let you = 300_000;
    assert_eq!(judge_person(400_000, "Pass", you).0, Reliability::Good);
    assert_eq!(judge_person(400_000, "PROVISIONAL_PASS", you).0, Reliability::Fair);
    assert_eq!(judge_person(400_000, "Questionable", you).0, Reliability::Fair);
    assert_eq!(judge_person(400_000, "CRITICAL", you).0, Reliability::Poor);
    assert_eq!(judge_person(60_000, "Pass", you).0, Reliability::Fair);
    assert_eq!(judge_person(10_000, "Pass", you).0, Reliability::Poor);
    // Your file read on few positions lowers everything.
    assert_eq!(judge_person(400_000, "Pass", 50_000).0, Reliability::Fair);
    assert_eq!(judge_person(400_000, "Pass", 5_000).0, Reliability::Poor);
    assert_eq!(judge_components(200_000, 0, &[0.01, 0.02, 0.01]).0, Reliability::Good);
    assert_eq!(judge_components(200_000, 150_000, &[0.01, 0.02, 0.01]).0, Reliability::Fair);
    assert_eq!(judge_components(20_000, 0, &[0.05, 0.02, 0.01]).0, Reliability::Fair);
    assert_eq!(judge_components(5_000, 0, &[0.05, 0.02, 0.01]).0, Reliability::Poor);
}
