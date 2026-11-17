//! Developer tool: checks a population reference (HGDP or SGDP) against 1000 Genomes on one
//! chromosome: the allele frequency of a population of the reference and of a 1000 Genomes
//! population at the positions both have, with the same two alleles. A high correlation
//! means positions (moved to GRCh37) and alleles were read right.
//! cargo run --release -p dna-ancestry --example check_reference -- <data dir> <hgdp|sgdp> <chrom> <population> <1000 Genomes population>
use dna_db::{ancref, panel};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let chrom: u8 = a[3].parse().unwrap();
    let dir = store.panel_dir(&a[2]);
    let meta = ancref::read_meta(&dir).unwrap();
    let p = meta.pops.iter().position(|x| x.code == a[4]).expect("population of the reference");
    let mut r = ancref::Reader::open(&dir, chrom).unwrap();
    let people = dna_ancestry::refs::kg_people();
    let mut pan = panel::Panel::open(&store.panel_dir("imputation_panel"), chrom).unwrap();
    let (mut x, mut y) = (Vec::new(), Vec::new());
    let (mut same, mut swapped, mut other) = (0, 0, 0);
    for i in 0..r.sites.len() {
        let s = r.sites[i];
        let k = pan.sites.partition_point(|q| q.pos < s.pos);
        let Some(q) = pan.sites.get(k).copied() else { continue };
        if q.pos != s.pos {
            continue;
        }
        let flip = if (q.reference, q.alt) == (s.reference, s.alt) {
            same += 1;
            false
        } else if (q.reference, q.alt) == (s.alt, s.reference) {
            swapped += 1;
            true
        } else {
            other += 1;
            continue;
        };
        let (alt, called) = r.counts(i).unwrap();
        let n = called.map(|c| c[p] as f64).unwrap_or(2.0 * meta.pops[p].samples as f64);
        if n < 4.0 {
            continue;
        }
        let f_ref = alt[p] as f64 / n;
        let bits = pan.site_bits(k).unwrap();
        let (mut c, mut t) = (0.0, 0.0);
        for (h, pop) in people.iter().enumerate() {
            if *pop == a[5] {
                c += (panel::bit(bits, 2 * h) as u8 + panel::bit(bits, 2 * h + 1) as u8) as f64;
                t += 2.0;
            }
        }
        let f_kg = c / t;
        x.push(f_ref);
        y.push(if flip { 1.0 - f_kg } else { f_kg });
    }
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let cov: f64 = x.iter().zip(&y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let vx: f64 = x.iter().map(|a| (a - mx).powi(2)).sum();
    let vy: f64 = y.iter().map(|b| (b - my).powi(2)).sum();
    println!("{} shared positions (same alleles {same}, swapped {swapped}, others {other}); correlation {:.3}", x.len(), cov / (vx * vy).sqrt());
}
