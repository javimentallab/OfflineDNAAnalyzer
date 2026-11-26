//! A small simulated AADR: populations drifted from a common ancestor, ancient people drawn
//! from them, and a file drawn from one of them. The groups of the European model (its
//! sources and outgroups) are simulated under their AADR labels, so the model can be fitted.
use super::*;
use dna_core::{Allele, Build, Chrom, Format, Genotype, Sex, Variant};
use std::path::{Path, PathBuf};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Allele frequency drifted from `x`.
    fn drift(&mut self, x: f64, d: f64) -> f64 {
        let z = (self.next() + self.next() + self.next() - 1.5) * 2.0;
        (x + z * d * (x * (1.0 - x)).sqrt()).clamp(0.01, 0.99)
    }
}

const SNPS: usize = 100_000;
const TRUTH: [f64; 3] = [0.3, 0.4, 0.3];

/// Group, number of people, diploid, population, date, country.
struct Group {
    label: &'static str,
    people: usize,
    date: u32,
    country: &'static str,
    pop: Pop,
}

#[derive(Clone, Copy)]
enum Pop {
    /// Proxy of one of the three true sources.
    Source(usize),
    /// Outgroup: drifted from the root (`None`) or from one source lineage.
    Right(Option<usize>),
    /// The mixture of the three true sources (the people most like the file).
    Mixed,
    /// Present-day people descended from the mixture.
    MixedToday,
    /// Unrelated Europeans.
    Other,
    OtherToday,
}

fn groups() -> Vec<Group> {
    let europe = models::model("europe").unwrap();
    let mut out: Vec<Group> = Vec::new();
    for (j, s) in europe.sources.iter().enumerate() {
        out.push(Group { label: s.labels[0], people: 6, date: 8000, country: "Spain", pop: Pop::Source(j) });
    }
    for (i, r) in europe.right.iter().enumerate() {
        let lineage = if i == 0 { None } else { Some((i - 1) % 3) };
        let date = if i % 2 == 0 { 0 } else { 30_000 };
        out.push(Group { label: r.labels[0], people: 5, date, country: "Russia", pop: Pop::Right(lineage) });
    }
    out.push(Group { label: "Spain_BA", people: 4, date: 3600, country: "Spain", pop: Pop::Mixed });
    out.push(Group { label: "Italy_Lazio_ImperialRoman", people: 4, date: 1800, country: "Italy", pop: Pop::Other });
    out.push(Group { label: "CEU", people: 12, date: 0, country: "USA", pop: Pop::OtherToday });
    out.push(Group { label: "IBS", people: 12, date: 0, country: "Spain", pop: Pop::MixedToday });
    out
}

/// Allele frequencies of every group, and of the mixture the file is drawn from.
fn frequencies(gs: &[Group], r: &mut Lcg) -> (Vec<Vec<f64>>, Vec<f64>) {
    let mut out = vec![Vec::with_capacity(SNPS); gs.len()];
    let mut mixed = Vec::with_capacity(SNPS);
    for _ in 0..SNPS {
        let root = 0.05 + 0.9 * r.next();
        let lineage: [f64; 3] = std::array::from_fn(|_| r.drift(root, 0.25));
        let truth: [f64; 3] = std::array::from_fn(|j| r.drift(lineage[j], 0.12));
        let mix = r.drift((0..3).map(|j| TRUTH[j] * truth[j]).sum(), 0.05);
        mixed.push(mix);
        let other = r.drift(root, 0.3);
        for (g, f) in gs.iter().zip(out.iter_mut()) {
            f.push(match g.pop {
                Pop::Source(j) => r.drift(truth[j], 0.15),
                Pop::Right(None) => r.drift(root, 0.5),
                Pop::Right(Some(l)) => r.drift(lineage[l], 0.2),
                Pop::Mixed => r.drift(mix, 0.05),
                Pop::MixedToday => r.drift(mix, 0.08),
                Pop::Other => other,
                Pop::OtherToday => r.drift(other, 0.1),
            });
        }
    }
    (out, mixed)
}

fn write_release(dir: &Path, gs: &[Group], freqs: &[Vec<f64>], r: &mut Lcg) -> Vec<PathBuf> {
    let mut anno = String::from(
        "Genetic ID\tIndividual ID\tDate mean in BP in years before 1950 CE\tGroup ID\tLocality\tPolitical Entity\tLatitude\tLongitude\tData type\tSNPs hit on autosomal targets (1240k snpset)\tASSESSMENT\n",
    );
    let mut ind = String::new();
    let rl = SNPS.div_ceil(4);
    let mut records: Vec<u8> = Vec::new();
    let mut n = 0;
    for (g, f) in gs.iter().zip(freqs) {
        let diploid = g.date == 0;
        // A model group that is one person ("@ElMiron") is that person in a group of their own.
        let (label, single) = match g.label.strip_prefix('@') {
            Some(id) => (format!("{id}_Group"), Some(id)),
            None => (g.label.to_string(), None),
        };
        for i in 0..if single.is_some() { 1 } else { g.people } {
            let id = single.map(String::from).unwrap_or_else(|| format!("{label}{i}"));
            let suffix = if diploid { "DG" } else { "AG" };
            let (lat, lon) = if g.country == "Spain" { (40.0, -3.0) } else if g.country == "Italy" { (41.9, 12.5) } else { (55.0, 37.0) };
            anno.push_str(&format!(
                "{id}.{suffix}\t{id}\t{}\t{label}\tSomewhere\t{}\t{lat}\t{lon}\t{}\t{SNPS}\tPass\n",
                g.date,
                g.country,
                if diploid { "Shotgun.diploid" } else { "1240k" }
            ));
            ind.push_str(&format!("{id}.{suffix} U {label}\n"));
            let mut rec = vec![0u8; rl];
            for (j, &p) in f.iter().enumerate() {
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
        snp.push_str(&format!("rs{} {} 0.0 {} A G\n", j + 1, 1 + j / 5000, 1000 + (j % 5000) * 1000));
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

fn genome_from(freqs: &[f64], r: &mut Lcg) -> Genome {
    let base = |b: bool| if b { Allele::A } else { Allele::G };
    let variants = freqs
        .iter()
        .enumerate()
        .map(|(j, &p)| Variant {
            chrom: Chrom::autosome(1 + (j / 5000) as u8).unwrap(),
            pos: 1000 + (j % 5000) as u32 * 1000,
            rsid: Some(j as u32 + 1),
            reference: None,
            genotype: Genotype::Diploid(base(r.next() < p), base(r.next() < p)),
            imputed: None,
        })
        .collect();
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Unknown, variants)
}

#[test]
fn closest_people_and_models() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("data")).unwrap();
    let mut r = Lcg(7);
    let gs = groups();
    let (freqs, mixed) = frequencies(&gs, &mut r);
    let parts = write_release(dir.path(), &gs, &freqs, &mut r);
    dna_db::import::import(&store, dna_db::catalog::source(AADR).unwrap(), &parts, "v1", &mut |_| {}, &|| false).unwrap();
    let g = genome_from(&mixed, &mut r);
    let rep = analyse(&g, &store, &|| false).unwrap();

    // Every model is listed; the European one is fitted: about 30 / 40 / 30, and it fits.
    assert_eq!(rep.models.len(), models::MODELS.len());
    let m = rep.models.iter().find(|m| m.id == "europe").unwrap();
    let share: Vec<f64> = m.parts.iter().map(|p| p.share).collect();
    for (s, t) in share.iter().zip(TRUTH) {
        assert!((s - t).abs() < 0.12, "{share:?} {:?}", m.parts);
    }
    assert!(m.p_value.unwrap() > 0.001, "{m:?}");
    assert_eq!(m.sources.iter().map(|s| s.people).collect::<Vec<_>>(), vec![6, 6, 6]);
    assert_eq!(m.right.len(), models::model("europe").unwrap().right.len());
    assert!(m.right.contains(&"ElMiron (ElMiron_Group)".to_string()), "{:?}", m.right);
    assert!(m.snps > 20_000 && m.blocks >= 10);
    // The models of other regions have no sources in this small AADR.
    for other in rep.models.iter().filter(|m| m.id != "europe") {
        assert!(other.parts.is_empty() && other.reasons == ["missing_sources"], "{other:?}");
    }

    // The group drawn from the same population is the most alike; the unrelated one, not.
    assert_eq!(rep.groups[0].group_id, "Spain_BA");
    assert_eq!(rep.groups[0].period, "bronze_age");
    assert_eq!(rep.groups[0].country_code.as_deref(), Some("ES"));
    assert_eq!(rep.groups[0].region.as_deref(), Some("iberia"));
    let roman = rep.groups.iter().find(|g| g.group_id == "Italy_Lazio_ImperialRoman").unwrap();
    assert!(roman.distance > rep.groups[0].distance);
    assert_eq!(roman.region.as_deref(), Some("italy"));
    assert_eq!(rep.individuals[0].group_id, "Spain_BA");
    assert!(rep.individuals.iter().all(|p| p.date_bp > 0), "present-day people are not compared");
    let today: usize = gs.iter().filter(|g| g.date == 0).map(|g| if g.label.starts_with('@') { 1 } else { g.people }).sum();
    assert_eq!(rep.coverage.present_day_skipped as usize, today);
    assert!(rep.individuals[0].snps > 10_000 && rep.coverage.snps_compared > 10_000);
    assert_eq!(rep.bases_used[0].id, "aadr");
    // Apartada la persona más cercana (como hacen las herramientas de desarrollo): fuera de la
    // lista y del centro y el recuento de su grupo.
    let first = rep.individuals[0].individual_id.clone();
    let spain = rep.groups.iter().find(|x| x.group_id == "Spain_BA").unwrap().people;
    let out = analyse_excluding(&g, &store, Some(&first), &|| false).unwrap();
    assert!(out.individuals.iter().all(|p| p.individual_id != first), "{first} sigue en la lista");
    assert_eq!(out.coverage.people, rep.coverage.people - 1);
    assert_eq!(out.groups.iter().find(|x| x.group_id == "Spain_BA").unwrap().people, spain - 1);

    // The peoples of history: every part of the world is listed; this small AADR has none of
    // their groups.
    let peoples = rep.peoples.as_ref().unwrap();
    assert_eq!(peoples.fits.len(), peoples::AREAS.len());
    assert!(peoples.fits.iter().all(|f| f.parts.is_empty() && f.reasons == ["missing_sources"]));
    assert!(peoples.peoples.iter().all(|p| p.used == 0 && p.area.is_empty()));

    // The world models: no people of history here, so no world mixture of them. The world
    // model of ancient sources has the sources of the bag this small AADR has (those of the
    // European model, and two more groups that it uses as outgroups and CEU), and fits.
    assert_eq!(peoples.world.as_ref().unwrap().reasons, ["missing_sources"]);
    let w = rep.world.as_ref().expect("the world model");
    assert_eq!(w.model.id, "world");
    // None of the Iron Age and Roman sources is in this AADR: the first round decides.
    assert_eq!(w.stage, 1);
    assert!(w.late.is_empty());
    assert_eq!(w.pool[..3], ["whg", "anatolia_n", "steppe"]);
    assert_eq!(w.missing.len() + w.pool.len(), 25 + world_model::EXTRA.len());
    assert!(w.papers.iter().any(|p| p.key == "whg" && p.model == "europe") && w.papers.iter().any(|p| p.key == "whg" && p.model == "europe_north_africa"));
    assert!(!w.model.parts.is_empty() && w.model.p_value.unwrap() >= peoples::FITS, "{w:?}");
    assert!(w.model.snps > 20_000 && w.tried > 0, "{w:?}");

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
    // Only the AADR's assessment sets the level: positions read are reasons, not levels.
    assert_eq!(judge_person(60_000, "Pass", you).0, Reliability::Good);
    assert_eq!(judge_person(10_000, "Pass", you).0, Reliability::Good);
    assert!(judge_person(10_000, "Pass", you).1.contains(&"few_snps".to_string()));
    assert_eq!(judge_person(400_000, "Pass", 5_000).0, Reliability::Good);
    assert!(judge_person(400_000, "Pass", 5_000).1.contains(&"you_few_snps".to_string()));
    // Placed among the components only from more than four positions per component.
    assert!(!placed(&dna_db::aadr_pca::Coords { positions: 80, pc: [0.0; dna_db::aadr_pca::K] }));
    assert!(placed(&dna_db::aadr_pca::Coords { positions: 81, pc: [0.0; dna_db::aadr_pca::K] }));
    // A group: the most common assessment; on a tie, the worse one.
    assert_eq!(judge_group(400_000, 2, you, &["Pass", "Questionable"]).0, Reliability::Fair);
    assert_eq!(judge_group(400_000, 2, you, &["Questionable", "CRITICAL"]).0, Reliability::Poor);
    assert_eq!(judge_group(400_000, 3, you, &["Pass", "Pass", "Questionable"]).0, Reliability::Good);
    // Models: the fit, the precision of the shares, the positions and the imputation.
    assert_eq!(judge_model(200_000, 0, &[0.01, 0.03, 0.02], 0.4, false).0, Reliability::Good);
    assert_eq!(judge_model(200_000, 0, &[0.01, 0.03, 0.02], 0.02, false).0, Reliability::Fair);
    assert_eq!(judge_model(200_000, 0, &[0.01, 0.03, 0.02], 0.001, false).0, Reliability::Poor);
    // Only the fit sets the level: precision, positions and imputation are reasons.
    assert_eq!(judge_model(200_000, 0, &[0.01, 0.15, 0.02], 0.4, false).0, Reliability::Good);
    assert!(judge_model(200_000, 0, &[0.01, 0.15, 0.02], 0.4, false).1.contains(&"very_imprecise".to_string()));
    assert_eq!(judge_model(5_000, 150_000, &[0.01, 0.03, 0.02], 0.4, false).0, Reliability::Good);
    assert!(judge_model(200_000, 0, &[0.01, 0.03], 0.4, true).1.contains(&"dropped_source".to_string()));
}

fn fit_of(id: &str, parts: &[(&str, f64, bool)], reliability: Reliability) -> ModelFit {
    ModelFit {
        id: id.into(),
        regions: vec![],
        paper: String::new(),
        doi: String::new(),
        parts: parts.iter().map(|(k, s, d)| Component { key: k.to_string(), share: *s, se: Some(0.01), dropped: *d }).collect(),
        sources: vec![],
        right: vec![],
        snps: 100_000,
        snps_imputed: 0,
        blocks: 400,
        chisq: Some(1.0),
        dof: 3,
        p_value: Some(0.5),
        reliability,
        reasons: vec!["fits".into()],
        doubtful: vec![],
        proposable: None,
    }
}

#[test]
fn the_americas_model_needs_an_indigenous_share() {
    // Europeans and Africans fit it with its European and West African sources alone: it is
    // not meant for them, whatever its p-value.
    let mut m = fit_of("americas", &[("caribbean_ceramic", 0.0, true), ("ceu", 0.96, false), ("yri", 0.04, false)], Reliability::Good);
    apply_rules(&mut m);
    assert_eq!((m.proposable, m.reliability), (Some(false), Reliability::Poor));
    assert_eq!(m.reasons[0], "no_indigenous");
    // With an Indigenous share the model counts; its Caribbean source is said to be
    // approximate, and the level stays that of the fit.
    let mut m = fit_of("americas", &[("caribbean_ceramic", 0.17, false), ("ceu", 0.64, false), ("yri", 0.19, false)], Reliability::Good);
    apply_rules(&mut m);
    assert_eq!((m.proposable, m.reliability), (None, Reliability::Good));
    assert_eq!(m.doubtful, vec!["caribbean_ceramic".to_string()]);
    assert_eq!(m.reasons[0], "doubtful_source");
    // Other models are not touched.
    let mut m = fit_of("europe", &[("whg", 0.1, false)], Reliability::Good);
    apply_rules(&mut m);
    assert_eq!((m.proposable, m.reliability), (None, Reliability::Good));
    assert!(m.doubtful.is_empty());
}

#[test]
fn the_iberian_model_adds_north_africa_to_the_european_one() {
    let e = models::model("europe").unwrap();
    let n = models::model("europe_north_africa").unwrap();
    assert_eq!(n.sources.len(), e.sources.len() + 1);
    assert_eq!(n.sources[..3].iter().map(|s| s.key).collect::<Vec<_>>(), e.sources.iter().map(|s| s.key).collect::<Vec<_>>());
    assert_eq!(n.sources[3].labels, &["Morocco_Iberomaurusian"]);
    assert_eq!(n.doi, "10.1126/science.aav4040");
    assert!(n.regions.contains(&"iberia") && n.regions.contains(&"italy"));
    assert!(!e.regions.contains(&"iberia") && !e.regions.contains(&"italy"));
}

/// The peoples of history on the real AADR (opened read-only) and a public genome: run with
/// `DNA_AADR_DIR=<folder aadr.dataset> DNA_SAMPLE=<file> cargo test -p dna-ancient --release
/// -- --ignored --nocapture peoples_on_the_real_aadr`.
#[test]
#[ignore]
fn peoples_on_the_real_aadr() {
    let dir = std::env::var("DNA_AADR_DIR").expect("DNA_AADR_DIR");
    let file = std::env::var("DNA_SAMPLE").expect("DNA_SAMPLE");
    let aadr = Aadr::open_dir(Path::new(&dir)).unwrap();
    let g = Genome::open(Path::new(&file)).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::new(tmp.path().join("data")).unwrap();
    // A file on build 36 needs the chain to 37 (DNA_CHAIN36: UCSC hg18ToHg19.over.chain.gz),
    // imported into a temporary folder.
    if let Ok(chain) = std::env::var("DNA_CHAIN36") {
        let src = dna_db::catalog::source("liftover_grch36").unwrap();
        // The import deletes what it imports: a copy.
        let copy = tmp.path().join("chain.gz");
        std::fs::copy(chain, &copy).unwrap();
        dna_db::import::import(&store, src, &[copy], "test", &mut |_| {}, &|| false).unwrap();
    }
    let calls = Calls::new(&g, &aadr, &store).unwrap();
    let t0 = std::time::Instant::now();
    let counted = count(&aadr, &calls, None, &|| false).unwrap();
    let t1 = t0.elapsed();
    let models = fit_models(&aadr, &calls, &counted);
    let t2 = t0.elapsed();
    let rep = fit_peoples(&aadr, &calls, &counted, &|| false);
    let t3 = t0.elapsed();
    eprintln!("positions {}; reading {:.1} s, models {:.1} s, peoples {:.1} s", calls.list.len(), t1.as_secs_f64(), (t2 - t1).as_secs_f64(), (t3 - t2).as_secs_f64());
    for m in models.iter().filter(|m| !m.parts.is_empty()) {
        eprintln!("model {}: p {:?} {:?}", m.id, m.p_value, m.parts.iter().map(|p| format!("{} {:.2}", p.key, p.share)).collect::<Vec<_>>());
    }
    for p in &rep.peoples {
        eprintln!("people {:<18} {:>4} people, {:>2} used, {} groups, zone {} points", p.key, p.people, p.used, p.groups.len(), p.area.len());
    }
    for f in &rep.fits {
        let parts: Vec<String> = f.parts.iter().map(|p| format!("{} {:.0}±{:.0}", p.key, p.share * 100.0, p.se.unwrap_or(f64::NAN) * 100.0)).collect();
        eprintln!(
            "{:<20} p={:<10.4} {:?} tried {} fitting {} snps {} level {:?} {:?} missing {:?}",
            f.id,
            f.p_value.unwrap_or(f64::NAN),
            parts,
            f.tried,
            f.fitting,
            f.snps,
            f.reliability,
            f.reasons,
            f.missing
        );
        for a in &f.alternatives {
            eprintln!("      also p={:.3} {:?}", a.p_value, a.parts.iter().map(|p| format!("{} {:.0}", p.key, p.share * 100.0)).collect::<Vec<_>>());
        }
    }
    assert_eq!(rep.fits.len(), peoples::AREAS.len());
}

/// The peoples of history of AADR people (present-day people of 1000 Genomes, or ancient),
/// each left out of every group: `DNA_AADR_DIR=… DNA_PEOPLE=HG01785,HG00124 cargo test -p
/// dna-ancient --release -- --ignored --nocapture peoples_of_aadr_people`. With `DNA_SAMPLE`,
/// only the positions that file reads (as a chip would).
#[test]
#[ignore]
fn peoples_of_aadr_people() {
    let aadr = Aadr::open_dir(Path::new(&std::env::var("DNA_AADR_DIR").expect("DNA_AADR_DIR"))).unwrap();
    let mask: Option<std::collections::HashSet<u32>> = std::env::var("DNA_SAMPLE").ok().map(|f| {
        let g = Genome::open(Path::new(&f)).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("data")).unwrap();
        if let Ok(chain) = std::env::var("DNA_CHAIN36") {
            let copy = tmp.path().join("chain.gz");
            std::fs::copy(chain, &copy).unwrap();
            dna_db::import::import(&store, dna_db::catalog::source("liftover_grch36").unwrap(), &[copy], "test", &mut |_| {}, &|| false).unwrap();
        }
        Calls::new(&g, &aadr, &store).unwrap().list.iter().map(|c| c.snp).collect()
    });
    let only = std::env::var("DNA_AREAS").ok();
    for id in std::env::var("DNA_PEOPLE").expect("DNA_PEOPLE").split(',') {
        let s = aadr.samples.iter().find(|s| s.best && s.individual_id == id).unwrap_or_else(|| panic!("{id}"));
        let rec = std::sync::Mutex::new(Vec::new());
        aadr.scan(&[s.idx], 1, &|_, r| *rec.lock().unwrap() = r.to_vec(), &|| false).unwrap();
        let rec = rec.into_inner().unwrap();
        let mut calls = Calls::default();
        for (j, snp) in aadr.snps.iter().enumerate() {
            let v = dna_db::aadr::genotype(&rec, j);
            if v == 3 || !(1..=22).contains(&snp.chrom) || calls::ambiguous(snp.a1, snp.a2) || mask.as_ref().is_some_and(|m| !m.contains(&(j as u32))) {
                continue;
            }
            calls.list.push(calls::Call { snp: j as u32, copies: v, imputed: false });
        }
        let counted = count(&aadr, &calls, Some(id), &|| false).unwrap();
        let rep = fit_peoples(&aadr, &calls, &counted, &|| false);
        eprintln!("== {id} ({}) {} positions", s.group_id, calls.list.len());
        for f in rep.fits.iter().filter(|f| only.as_deref().is_none_or(|o| o.split(',').any(|a| a == f.id))) {
            let parts: Vec<String> = f.parts.iter().map(|p| format!("{} {:.0}±{:.0}", p.key, p.share * 100.0, p.se.unwrap_or(f64::NAN) * 100.0)).collect();
            eprintln!("  {:<20} p={:<10.3e} {:?} fitting {} {:?}", f.id, f.p_value.unwrap_or(f64::NAN), parts, f.fitting, f.reliability);
        }
    }
}
