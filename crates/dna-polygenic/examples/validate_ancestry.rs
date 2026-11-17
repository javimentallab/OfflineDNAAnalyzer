//! Developer tool: check the ancestry proportions against 1000 Genomes people and the
//! published ones.
//!
//! cargo run --release -p dna-polygenic --example validate_ancestry -- <data dir> <dna file> [<dir with lai_global_*.txt>]
//!
//! The positions are those the program would use for `<dna file>` (a real chip), and every
//! panel person is analysed at them as if it were their file:
//! - Europe, Africa, East and South Asia: each person left out of their group's
//!   frequencies (leave-one-out).
//! - Latin Americans (MXL, PUR, CLM, PEL): 5-fold, the Native American component fitted
//!   each time without the fifth being checked.
//! - ASW and ACB: they are no reference for anything; analysed as they are.
//!
//! The published proportions (`lai_global_<POP>.txt`, local ancestry with RFMix by the
//! 1000 Genomes admixture working group; Martin et al., AJHG 2017) are on the 1000 Genomes
//! FTP: technical/working/20140818_ancestry_deconvolution/<POP>_phase3_ancestry_deconvolution.zip,
//! <POP>/PopPhased/lai_global_<POP>.txt.
use dna_db::panel::{bit, Panel};
use dna_polygenic::admix::{self, AFR, AMR, EAS, EUR, K, SAS};
use std::collections::HashMap;
use std::time::Instant;

const NAMES: [&str; K] = ["EUR", "AFR", "AMR", "EAS", "SAS"];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = dna_core::Genome::open(std::path::Path::new(&a[2])).unwrap();
    let published = a.get(3).map(|d| read_published(std::path::Path::new(d))).unwrap_or_default();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);

    let c = store.open("pgs_catalog").unwrap().unwrap();
    let samples: Vec<(String, String, String)> = {
        let mut st = c.prepare("SELECT sample, pop, super_pop FROM sample ORDER BY idx").unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect()
    };
    let group_of = dna_polygenic::reference_groups(&c).unwrap();
    let n = samples.len();
    let user = dna_polygenic::user_sites(&g, &store).unwrap();

    // Every person's copies at the program's positions for this file.
    let t = Instant::now();
    let panel_dir = store.panel_dir("imputation_panel");
    let mut chrom = Vec::new();
    let mut you = Vec::new();
    let mut all: Vec<u8> = Vec::new();
    for ch in 1..=22u8 {
        let Some(u) = user.get(&ch) else { continue };
        let mut panel = Panel::open(&panel_dir, ch).unwrap();
        for (k, gy) in dna_polygenic::ancestry_selection(&panel, u) {
            let bits = panel.site_bits(k).unwrap();
            all.extend((0..n).map(|h| bit(bits, 2 * h) as u8 + bit(bits, 2 * h + 1) as u8));
            chrom.push(ch);
            you.push(gy);
        }
    }
    let m = you.len();
    eprintln!("{m} positions read in {:.1}s", t.elapsed().as_secs_f64());
    let geno = |site: usize, person: usize| all[site * n + person];
    let members: Vec<Vec<usize>> = (0..K).map(|k| (0..n).filter(|&i| group_of[i] == Some(k)).collect()).collect();

    // Sites as the program builds them, with some reference people left out.
    let sites_without = |out: &[usize]| -> (admix::Sites, [u32; K]) {
        let mut alt = vec![[0u32; K]; m];
        let mut amr = Vec::new();
        let skip: std::collections::HashSet<usize> = out.iter().copied().collect();
        let mut sizes = [0u32; K];
        for (k, mem) in members.iter().enumerate() {
            sizes[k] = mem.iter().filter(|i| !skip.contains(i)).count() as u32;
        }
        for (j, a) in alt.iter_mut().enumerate() {
            for (k, mem) in members.iter().enumerate() {
                for &i in mem {
                    if skip.contains(&i) {
                        continue;
                    }
                    let x = geno(j, i);
                    a[k] += x as u32;
                    if k == AMR {
                        amr.push(x);
                    }
                }
            }
        }
        (admix::Sites { chrom: chrom.clone(), you: you.clone(), alt, amr }, sizes)
    };
    let present = [true; K];

    // The full reference, as the program fits it, and the file itself.
    let t = Instant::now();
    let (sites, sizes) = sites_without(&[]);
    let blocks = sites.blocks();
    let full = admix::reference(&sites, &sizes, members[AMR].len(), threads);
    eprintln!("reference fitted in {:.1}s ({} EM iterations)", t.elapsed().as_secs_f64(), full.iterations);
    let e = admix::estimate(&full.f, &present, &you, &blocks, threads);
    println!("FILE {}: {}", a[2], fmt_se(&e.q, &e.se));

    let mut q_of: HashMap<usize, [f64; K]> = HashMap::new();
    let person = |f: &[[f64; K]], i: usize| -> [f64; K] {
        let gi: Vec<u8> = (0..m).map(|j| geno(j, i)).collect();
        admix::proportions(f, &present, &gi, &blocks)
    };

    // Leave-one-out for the people of the four fixed groups.
    let t = Instant::now();
    let fixed: Vec<usize> = [EUR, AFR, EAS, SAS].iter().flat_map(|&k| members[k].clone()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found: Vec<(usize, [f64; K])> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let x = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        let Some(&i) = fixed.get(x) else { break };
                        let k = group_of[i].unwrap();
                        let sz = (members[k].len() - 1) as f64;
                        let mut f = full.f.clone();
                        for (j, fj) in f.iter_mut().enumerate() {
                            let alt = sites.alt[j][k] as f64 - geno(j, i) as f64;
                            fj[k] = ((alt + 0.5) / (2.0 * sz + 1.0)).clamp(1e-3, 1.0 - 1e-3);
                        }
                        out.push((i, person(&f, i)));
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    q_of.extend(found);
    eprintln!("leave-one-out of {} people in {:.1}s", fixed.len(), t.elapsed().as_secs_f64());

    // Latin Americans: 5-fold.
    let t = Instant::now();
    let amr_people = &members[AMR];
    for fold in 0..5 {
        let out: Vec<usize> = amr_people.iter().enumerate().filter(|(x, _)| x % 5 == fold).map(|(_, &i)| i).collect();
        let (s, sz) = sites_without(&out);
        let r = admix::reference(&s, &sz, sz[AMR] as usize, threads);
        for &i in &out {
            q_of.insert(i, person(&r.f, i));
        }
    }
    eprintln!("5-fold for {} Latin Americans in {:.1}s", amr_people.len(), t.elapsed().as_secs_f64());
    // ASW and ACB: no reference for anything.
    for i in (0..n).filter(|&i| group_of[i].is_none()) {
        q_of.insert(i, person(&full.f, i));
    }

    // How many would be labelled "mixed" with each threshold: reference people of the four
    // fixed groups (should be few) and people of the mixed populations (should be many).
    for th in [0.80, 0.85, 0.90, 0.95] {
        let count = |who: &dyn Fn(usize) -> bool| {
            let idx: Vec<usize> = (0..n).filter(|&i| who(i)).collect();
            let mixed = idx.iter().filter(|i| q_of[i].iter().all(|&x| x < th)).count();
            format!("{mixed}/{}", idx.len())
        };
        let pop = |i: usize| samples[i].1.as_str();
        println!(
            "threshold {:.0} %: mixed among Europe/Africa/East Asia {}, South Asia {}, ASW+ACB {}, Latin Americans {}",
            100.0 * th,
            count(&|i| matches!(group_of[i], Some(EUR) | Some(AFR) | Some(EAS))),
            count(&|i| group_of[i] == Some(SAS)),
            count(&|i| matches!(pop(i), "ASW" | "ACB")),
            count(&|i| group_of[i] == Some(AMR)),
        );
    }

    // Summary per population.
    let mut pops: Vec<&str> = samples.iter().map(|s| s.1.as_str()).collect();
    pops.sort_by_key(|p| (samples.iter().find(|s| s.1 == *p).map(|s| s.2.clone()), p.to_string()));
    pops.dedup();
    println!();
    println!("pop  sup   n   mean proportions (ours)                        mixed  own_min | published (AFR EUR NAT)   corr AFR/EUR/NAT      mean |diff|");
    for p in pops {
        let idx: Vec<usize> = (0..n).filter(|&i| samples[i].1 == p).collect();
        let qs: Vec<[f64; K]> = idx.iter().map(|i| q_of[i]).collect();
        let mean: [f64; K] = std::array::from_fn(|k| qs.iter().map(|q| q[k]).sum::<f64>() / qs.len() as f64);
        let mixed = qs.iter().filter(|q| q.iter().all(|&x| x < admix::MIXED_BELOW)).count();
        let own = group_of[idx[0]].map(|k| qs.iter().map(|q| q[k]).fold(1.0, f64::min));
        let mut line = format!(
            "{p:4} {:4} {:3}   {}   {:3}  {}",
            samples[idx[0]].2,
            idx.len(),
            fmt(&mean),
            mixed,
            own.map(|x| format!("{:5.1}", 100.0 * x)).unwrap_or_else(|| "    -".into())
        );
        // Ours as published: African, European and Native American (EAS and SAS left aside).
        let pairs: Vec<([f64; 3], [f64; 3])> = idx
            .iter()
            .filter_map(|i| published.get(&samples[*i].0).map(|pb| ([q_of[i][AFR], q_of[i][EUR], q_of[i][AMR]], *pb)))
            .collect();
        if pairs.len() >= 5 {
            let pm: [f64; 3] = std::array::from_fn(|k| pairs.iter().map(|x| x.1[k]).sum::<f64>() / pairs.len() as f64);
            let corr: [f64; 3] = std::array::from_fn(|k| pearson(&pairs.iter().map(|x| x.0[k]).collect::<Vec<_>>(), &pairs.iter().map(|x| x.1[k]).collect::<Vec<_>>()));
            let mad: [f64; 3] = std::array::from_fn(|k| pairs.iter().map(|x| (x.0[k] - x.1[k]).abs()).sum::<f64>() / pairs.len() as f64);
            line += &format!(
                " | {:5.1} {:5.1} {:5.1} (n={:3})  {:.2} {:.2} {:.2}   {:4.1} {:4.1} {:4.1}",
                100.0 * pm[0],
                100.0 * pm[1],
                100.0 * pm[2],
                pairs.len(),
                corr[0],
                corr[1],
                corr[2],
                100.0 * mad[0],
                100.0 * mad[1],
                100.0 * mad[2]
            );
        }
        println!("{line}");
    }
}

fn fmt(q: &[f64; K]) -> String {
    (0..K).map(|k| format!("{} {:5.1}", NAMES[k], 100.0 * q[k])).collect::<Vec<_>>().join("  ")
}

fn fmt_se(q: &[f64; K], se: &[f64; K]) -> String {
    (0..K).map(|k| format!("{} {:.1} ± {:.1} %", NAMES[k], 100.0 * q[k], 100.0 * se[k])).collect::<Vec<_>>().join(", ")
}

fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let va: f64 = a.iter().map(|x| (x - ma).powi(2)).sum();
    let vb: f64 = b.iter().map(|y| (y - mb).powi(2)).sum();
    if va == 0.0 || vb == 0.0 { f64::NAN } else { cov / (va * vb).sqrt() }
}

/// `lai_global_<POP>.txt`: ID, AFR, EUR, NAT, UNK (any file name containing lai_global).
fn read_published(dir: &std::path::Path) -> HashMap<String, [f64; 3]> {
    let mut out = HashMap::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        // Only the population-phased runs (the ones described in Martin et al. 2017).
        if !name.contains("lai_global") || name.contains("TrioPhased") {
            continue;
        }
        for line in std::fs::read_to_string(e.path()).unwrap().lines().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() >= 4 {
                let v = |i: usize| f[i].trim().parse::<f64>().unwrap_or(f64::NAN);
                // Renormalised without the unknown part.
                let (afr, eur, nat) = (v(1), v(2), v(3));
                let s = afr + eur + nat;
                out.insert(f[0].to_string(), [afr / s, eur / s, nat / s]);
            }
        }
    }
    out
}
