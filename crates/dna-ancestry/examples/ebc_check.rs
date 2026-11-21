//! Developer tool for the reference by country with the Estonian Biocentre people (base
//! `estonian_biocentre`): does it place people better than the AADR Human Origins set alone?
//!
//! cargo run --release -p dna-ancestry --example ebc_check -- <ebc dataset dir> <aadr_ho dataset dir> <data dir> <chip file> <people per group> <base:country:group>...
//!     Takes people of those groups (base `aadr` or `ebc`) out of both references and analyses
//!     each one as if it were a chip file: only the positions that `<chip file>` reads (its
//!     build needs the equivalences installed in <data dir>). For each one, the countries found
//!     by the AADR alone and by both together, and a summary per group: how often the person's
//!     own country comes first, and its mean share.
//! The dataset folders are only read (`<id>.dataset`, as the program installs them).
use dna_ancestry::{ebc, ho};
use dna_core::{Allele, Build, Chrom, Format, Genome, Genotype, Sex, Variant};
use dna_db::aadr_ho::{genotype, Ho};
use std::collections::{HashMap, HashSet};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ebc_data = Ho::open_dir(Path::new(&a[1])).expect("Estonian Biocentre dataset");
    let aadr = Ho::open_dir(Path::new(&a[2])).expect("AADR Human Origins dataset");
    let store = dna_db::Store::new(&a[3]).unwrap();
    let chip = Genome::open(Path::new(&a[4])).unwrap();
    let per_group: usize = a[5].parse().unwrap();
    let mask: HashMap<u8, HashSet<u32>> = dna_ancestry::genome_sites(&chip, &store).unwrap().into_iter().map(|(c, v)| (c, v.into_iter().map(|x| x.0).collect())).collect();
    eprintln!("Estonian Biocentre: {} people, {} positions; AADR: {} people", ebc_data.people.len(), ebc_data.sites.len(), aadr.people.len());

    // The people of each group, every k-th one.
    let mut tests: Vec<(String, bool, usize)> = Vec::new();
    for spec in &a[6..] {
        let f: Vec<&str> = spec.split(':').collect();
        let (is_ebc, data) = match f[0] {
            "ebc" => (true, &ebc_data),
            _ => (false, &aadr),
        };
        let members: Vec<usize> = (0..data.people.len()).filter(|&i| data.people[i].diploid && data.people[i].country == f[1] && f.get(2).is_none_or(|g| ho_glob(g, &data.people[i].group))).collect();
        let step = (members.len() / per_group.max(1)).max(1);
        for &i in members.iter().step_by(step).take(per_group) {
            tests.push((spec.clone(), is_ebc, i));
        }
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let mut exclude: HashSet<String> = tests.iter().map(|(_, e, i)| if *e { ebc_data.people[*i].individual_id.clone() } else { aadr.people[*i].individual_id.clone() }).collect();
    // A person published in both bases is taken out of both (also of the AADR alone).
    let dups = ebc::duplicate_pairs(&ebc_data, &aadr, threads).unwrap();
    let mut twice = 0;
    for (_, e, i) in &tests {
        if *e && let Some(&a) = dups.get(i) {
            exclude.insert(aadr.people[a].individual_id.clone());
            twice += 1;
        }
    }
    eprintln!("{} people taken out of the references ({} duplicates in all; {} test people also in the AADR)", exclude.len(), dups.len(), twice);
    let iso = |country: &str| ebc::table().iso_of(country).unwrap_or("??");
    let opts = ho::Options::default();
    // Per group: people, own country first (AADR, both), mean own share (AADR, both), positions.
    let mut summary: HashMap<String, [f64; 7]> = HashMap::new();
    for (spec, is_ebc, i) in &tests {
        let data = if *is_ebc { &ebc_data } else { &aadr };
        let p = &data.people[*i];
        let g = person_genome(data, *i, &mask);
        let sites = dna_ancestry::genome_sites(&g, &store).unwrap();
        let own = iso(&p.country);
        let t = std::time::Instant::now();
        let r1 = ho::analyse_dataset(&aadr, "test".into(), &sites, None, &exclude, threads, &opts).unwrap();
        let t1 = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        let r2 = ebc::analyse_dataset(&ebc_data, Some((&aadr, "test".into())), "test".into(), &sites, None, &exclude, threads, &opts).unwrap();
        let t2 = t.elapsed().as_secs_f64();
        let top = |r: &dna_ancestry::RefReport| {
            let mut cs = r.countries.clone().unwrap();
            cs.sort_by(|a, b| b.share.total_cmp(&a.share));
            let own_share = cs.iter().find(|c| c.code == own).map(|c| c.share).unwrap_or(0.0);
            let first = cs.first().map(|c| c.code == own).unwrap_or(false);
            let text = cs.iter().take(4).map(|c| format!("{} {:.0}%", c.code, 100.0 * c.share)).collect::<Vec<_>>().join(", ");
            (first, own_share, text)
        };
        let (f1, s1, x1) = top(&r1);
        let (f2, s2, x2) = top(&r2);
        println!("{spec:<34} {:<16} AADR {:>6} pos {:4.1}s | {x1:<40} || both {:>6} pos {:4.1}s | {x2}", p.individual_id, r1.sites, t1, r2.sites, t2);
        let e = summary.entry(spec.clone()).or_default();
        e[0] += 1.0;
        e[1] += f1 as u8 as f64;
        e[2] += f2 as u8 as f64;
        e[3] += s1;
        e[4] += s2;
        e[5] += r1.sites as f64;
        e[6] += r2.sites as f64;
        if let Some(j) = &r2.ebc {
            eprintln!("  both: {} AADR + {} Estonian Biocentre people, {} duplicates", j.aadr_people, j.ebc_people, j.duplicates);
        }
    }
    let mut keys: Vec<_> = summary.keys().cloned().collect();
    keys.sort();
    let mut total = [0f64; 7];
    for k in keys {
        let e = summary[&k];
        let n = e[0];
        println!(
            "== {k:<34} {n} people | own country first: AADR {} -> both {} | mean own share: AADR {:.0} % -> both {:.0} % | positions {:.0} -> {:.0}",
            e[1],
            e[2],
            100.0 * e[3] / n,
            100.0 * e[4] / n,
            e[5] / n,
            e[6] / n
        );
        for (t, x) in total.iter_mut().zip(e) {
            *t += x;
        }
    }
    let n = total[0];
    println!("== ALL {n} people | own country first: AADR {} ({:.0} %) -> both {} ({:.0} %) | mean own share {:.0} % -> {:.0} %", total[1], 100.0 * total[1] / n, total[2], 100.0 * total[2] / n, 100.0 * total[3] / n, 100.0 * total[4] / n);
}

fn ho_glob(pat: &str, s: &str) -> bool {
    dna_db::ebc::glob(pat, s)
}

/// A person of a dataset as a GRCh37 file reading only `mask` (chromosome -> positions).
fn person_genome(data: &Ho, i: usize, mask: &HashMap<u8, HashSet<u32>>) -> Genome {
    let idx: Vec<usize> = (0..data.sites.len()).filter(|&j| mask.get(&data.sites[j].chrom).is_some_and(|s| s.contains(&data.sites[j].pos))).collect();
    let code = |c: u8| [Allele::A, Allele::C, Allele::G, Allele::T][c as usize].clone();
    let mut v = Vec::new();
    data.rows(&idx, |j, row| {
        let s = data.sites[j];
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
