//! Developer tool for the reference by country (AADR Human Origins, base `aadr_ho`).
//!
//! cargo run --release -p dna-ancestry --example ho_check -- model <data dir>
//!     Components with their people, groups left out and countries with too few people.
//! cargo run --release -p dna-ancestry --example ho_check -- holdout <data dir> <chip file> <people per group> <country:group[:locality]>...
//!     Takes people of those groups out of the reference and analyses each one as if it were a
//!     chip file: only the positions that `<chip file>` reads (a 23andMe-style file; its build
//!     needs the equivalences installed in <data dir>). Prints the countries found for each one
//!     and a summary per group.
use dna_ancestry::ho;
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};
use dna_db::aadr_ho::{genotype, Ho};
use std::collections::{HashMap, HashSet};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[2]).unwrap();
    let ho_data = Ho::open(&store, "aadr_ho").unwrap().expect("aadr_ho installed");
    match a[1].as_str() {
        "model" => model(&ho_data),
        "holdout" => holdout(&store, &ho_data, &a[3], a[4].parse().unwrap(), &a[5..]),
        _ => panic!("model or holdout"),
    }
}

fn model(ho_data: &Ho) {
    let m = ho::model(&ho_data.people, &HashSet::new());
    let mut n = vec![0u32; m.comps.len()];
    for u in &m.units {
        n[u.comp] += u.samples;
    }
    for (d, k) in m.comps.iter().zip(&n) {
        let groups: Vec<String> = m.units.iter().filter(|u| m.comps[u.comp].code == d.code).map(|u| format!("{} {}", u.group, u.samples)).collect();
        println!("{:<18} {:<12} {:>5}  {}", d.code, d.continent, k, groups.join(", "));
    }
    println!("{} components, {} units, {} people", m.comps.len(), m.units.len(), n.iter().sum::<u32>());
    println!("few: {:?}", m.few);
    let mut out: HashMap<(String, String), u32> = HashMap::new();
    for (p, u) in ho_data.people.iter().zip(&m.unit_of) {
        if u.is_none() {
            *out.entry((p.country.clone(), p.group.clone())).or_default() += 1;
        }
    }
    let mut out: Vec<_> = out.into_iter().collect();
    out.sort();
    println!("not used: {out:?}");
}

/// A person of the dataset as a GRCh37 file reading only `mask` (chromosome -> positions).
fn person_genome(ho_data: &Ho, i: usize, mask: &HashMap<u8, HashSet<u32>>) -> Genome {
    let idx: Vec<usize> = (0..ho_data.sites.len()).filter(|&j| mask.get(&ho_data.sites[j].chrom).is_some_and(|s| s.contains(&ho_data.sites[j].pos))).collect();
    let code = |c: u8| [Allele::A, Allele::C, Allele::G, Allele::T][c as usize].clone();
    let mut v = Vec::new();
    ho_data
        .rows(&idx, |j, row| {
            let s = ho_data.sites[j];
            let (r, x) = (code(s.reference), code(s.alt));
            let gt = match genotype(row, i) {
                0 => Genotype::Diploid(r.clone(), r),
                1 => Genotype::Diploid(r, x),
                2 => Genotype::Diploid(x.clone(), x),
                _ => return,
            };
            v.push(Variant { chrom: Chrom::autosome(s.chrom).unwrap(), pos: s.pos, rsid: None, reference: None, genotype: gt, imputed: None });
        })
        .unwrap();
    Genome::from_variants(Format::TwentyThreeAndMe, Build::GRCh37, Sex::Unknown, v)
}

fn holdout(store: &dna_db::Store, ho_data: &Ho, chip: &str, per_group: usize, specs: &[String]) {
    let chip = Genome::open(std::path::Path::new(chip)).unwrap();
    let mut mask: HashMap<u8, HashSet<u32>> = dna_ancestry::genome_sites(&chip, store).unwrap().into_iter().map(|(c, v)| (c, v.into_iter().map(|x| x.0).collect())).collect();
    // HO_SITES=<EIGENSTRAT .snp>: only the positions of that list (e.g. the "compatibility" set).
    if let Ok(path) = std::env::var("HO_SITES") {
        let keep: HashSet<(u8, u32)> = std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .filter_map(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                Some((f.get(1)?.parse().ok()?, f.get(3)?.parse().ok()?))
            })
            .collect();
        for (c, s) in mask.iter_mut() {
            s.retain(|p| keep.contains(&(*c, *p)));
        }
    }
    // The people of each group, every k-th one, diploid only.
    let mut tests: Vec<(String, usize)> = Vec::new();
    for spec in specs {
        let f: Vec<&str> = spec.split(':').collect();
        let members: Vec<usize> = (0..ho_data.people.len())
            .filter(|&i| {
                let p = &ho_data.people[i];
                p.diploid && p.country == f[0] && p.group == f[1] && f.get(2).is_none_or(|l| p.locality.to_ascii_lowercase().contains(&l.to_ascii_lowercase()))
            })
            .collect();
        let step = (members.len() / per_group.max(1)).max(1);
        for &i in members.iter().step_by(step).take(per_group) {
            tests.push((spec.clone(), i));
        }
    }
    let exclude: HashSet<String> = tests.iter().map(|(_, i)| ho_data.people[*i].individual_id.clone()).collect();
    eprintln!("{} people taken out of the reference", exclude.len());
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let iso = |country: &str| ho::table_iso(country).unwrap_or("??");
    let mut opts = ho::Options::default();
    if let Ok(x) = std::env::var("HO_SPACING") {
        opts.spacing = x.parse().unwrap();
    }
    let mut summary: HashMap<String, (usize, usize, f64, f64)> = HashMap::new();
    let mut e_closest: HashMap<String, usize> = HashMap::new();
    for (spec, i) in &tests {
        let p = &ho_data.people[*i];
        let g = person_genome(ho_data, *i, &mask);
        let sites = dna_ancestry::genome_sites(&g, store).unwrap();
        let t = std::time::Instant::now();
        let r = ho::analyse_dataset(ho_data, "test".into(), &sites, None, &exclude, threads, &opts).unwrap();
        let mut cs = r.countries.clone().unwrap();
        cs.sort_by(|a, b| b.share.total_cmp(&a.share));
        let mut comps: Vec<_> = r.components.iter().filter(|c| c.share >= 0.02).collect();
        comps.sort_by(|a, b| b.share.total_cmp(&a.share));
        let own = iso(&p.country);
        let own_share = cs.iter().find(|c| c.code == own).map(|c| c.share).unwrap_or(0.0);
        println!(
            "{spec:<28} {:<14} {:>6} sites {:4.1}s | {} | {} | closest: {}",
            p.individual_id,
            r.sites,
            t.elapsed().as_secs_f64(),
            cs.iter().take(5).map(|c| format!("{} {:.0}% ({:.0}-{:.0})", c.code, 100.0 * c.share, 100.0 * c.low, 100.0 * c.high)).collect::<Vec<_>>().join(", "),
            comps.iter().take(5).map(|c| format!("{} {:.0}%", c.code, 100.0 * c.share)).collect::<Vec<_>>().join(", "),
            r.populations.iter().take(3).map(|x| format!("{} ({:.1})", x.code, x.distance)).collect::<Vec<_>>().join(", ")
        );
        let closest_own = r.populations.first().and_then(|x| x.country.clone()).as_deref() == Some(own);
        e_closest.entry(spec.clone()).or_insert(0usize);
        *e_closest.get_mut(spec).unwrap() += closest_own as usize;
        let e = summary.entry(spec.clone()).or_default();
        e.0 += 1;
        e.1 += (cs[0].code == own) as usize;
        e.2 += own_share;
        e.3 += cs[0].share;
    }
    let mut keys: Vec<_> = summary.keys().cloned().collect();
    keys.sort();
    for k in keys {
        let (n, top, own, first) = summary[&k];
        println!(
            "== {k:<28} {n} people: own country first in {top}; mean share of own country {:.0} %; mean share of the first {:.0} %; closest population of own country in {}",
            100.0 * own / n as f64,
            100.0 * first / n as f64,
            e_closest[&k]
        );
    }
}
