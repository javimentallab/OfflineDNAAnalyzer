//! Developer tool: a SYNTHETIC relative of a public test genome, to test the kinship tab
//! (there is no public relative of the CC0 sample). The test genome is split at random into
//! two pseudo-haplotypes; the ancestors and the other founders are random haplotypes of
//! the 1000 Genomes panel; crossovers follow the genetic map (Poisson, sex-averaged).
//! cargo run --release -p dna-extras --example make_relative -- <data dir> <dna file> <relationship> <seed> <out file>
//! relationship: child | sibling | half_sibling | first_cousin | second_cousin | unrelated
use dna_core::{Build, Genome, Genotype};
use dna_db::genetic_map::GeneticMap;
use dna_db::panel::{bit, Panel};
use std::collections::HashMap;
use std::io::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn poisson(&mut self, mean: f64) -> usize {
        let l = (-mean).exp();
        let (mut k, mut p) = (0, 1.0);
        loop {
            p *= self.unit();
            if p <= l {
                return k;
            }
            k += 1;
        }
    }
}

type Hap = Vec<u8>;

struct World {
    /// Per site: chromosome, cM.
    sites: Vec<(u8, f64)>,
    /// Chromosome ranges in `sites`.
    chroms: Vec<(usize, usize)>,
    /// Panel alleles of the founders, per site (None = not in the panel).
    panel: Vec<Option<Vec<u8>>>,
    fallback: Hap,
    next_founder: usize,
    n_founders: usize,
}

impl World {
    fn founder(&mut self) -> Hap {
        let f = self.next_founder % self.n_founders;
        self.next_founder += 1;
        (0..self.sites.len()).map(|i| self.panel[i].as_ref().map(|p| p[f]).unwrap_or(self.fallback[i])).collect()
    }

    /// Crossover points (in cM) of one meiosis on a chromosome of length `len`.
    fn crossovers(rng: &mut Rng, len: f64) -> Vec<f64> {
        let n = rng.poisson(len / 100.0);
        let mut v: Vec<f64> = (0..n).map(|_| rng.unit() * len).collect();
        v.sort_by(f64::total_cmp);
        v
    }

    /// For each site, which of the two haplotypes is transmitted (false = first).
    fn pattern(&self, rng: &mut Rng) -> Vec<bool> {
        let mut out = vec![false; self.sites.len()];
        for &(s, e) in &self.chroms {
            let len = self.sites[e - 1].1;
            let xs = Self::crossovers(rng, len);
            let mut which = rng.unit() < 0.5;
            let mut k = 0;
            for i in s..e {
                while k < xs.len() && xs[k] <= self.sites[i].1 {
                    which = !which;
                    k += 1;
                }
                out[i] = which;
            }
        }
        out
    }

    fn meiosis(&self, rng: &mut Rng, p: &(Hap, Hap)) -> Hap {
        self.pattern(rng).iter().enumerate().map(|(i, &w)| if w { p.1[i] } else { p.0[i] }).collect()
    }

    /// A parent of whoever received `child`: that haplotype is a mosaic of the parent's two.
    fn parent_of(&mut self, rng: &mut Rng, child: &Hap) -> (Hap, Hap) {
        let pat = self.pattern(rng);
        let (mut a, mut b) = (self.founder(), self.founder());
        for (i, &w) in pat.iter().enumerate() {
            if w {
                b[i] = child[i];
            } else {
                a[i] = child[i];
            }
        }
        (a, b)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let g = Genome::open(std::path::Path::new(&a[2])).unwrap();
    let rel = a[3].as_str();
    let mut rng = Rng(a[4].parse::<u64>().unwrap().wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let map = GeneticMap::from_store(&store);
    let placed: Vec<(u8, u32, usize)> = if g.build == Build::GRCh37 {
        g.variants.iter().enumerate().map(|(i, v)| (v.chrom.index(), v.pos, i)).collect()
    } else {
        dna_health::extra::sites_on(&g, &store, Build::GRCh37)
    };
    // Autosomal diploid single-base calls only.
    let mut sites: Vec<(u8, u32, usize)> = placed
        .into_iter()
        .filter(|(c, _, i)| (1..=22).contains(c) && matches!(&g.variants[*i].genotype, Genotype::Diploid(x, y) if x.is_single_base() && y.is_single_base()))
        .collect();
    sites.sort();
    sites.dedup_by_key(|s| (s.0, s.1));
    let code = |x: &dna_core::Allele| dna_extras::place::code(x).unwrap();
    let mut h1 = Vec::new();
    let mut h2 = Vec::new();
    for &(_, _, i) in &sites {
        if let Genotype::Diploid(x, y) = &g.variants[i].genotype {
            let (x, y) = (code(x), code(y));
            if rng.unit() < 0.5 {
                h1.push(x);
                h2.push(y);
            } else {
                h1.push(y);
                h2.push(x);
            }
        }
    }
    // Founders from the panel.
    let n_founders = 200;
    let dir = store.panel_dir("imputation_panel");
    let mut panel_alleles: Vec<Option<Vec<u8>>> = vec![None; sites.len()];
    let mut chroms = Vec::new();
    let mut i = 0;
    while i < sites.len() {
        let c = sites[i].0;
        let j = i + sites[i..].partition_point(|s| s.0 == c);
        chroms.push((i, j));
        if let Ok(mut p) = Panel::open(&dir, c) {
            let haps: Vec<usize> = (0..n_founders).map(|_| (rng.next() % p.n_haps as u64) as usize).collect();
            let idx: HashMap<u32, usize> = p.sites.iter().enumerate().map(|(k, s)| (s.pos, k)).collect();
            for k in i..j {
                let Some(&si) = idx.get(&sites[k].1) else { continue };
                let s = p.sites[si];
                let (r, alt) = (s.reference, s.alt);
                // Keep the strand of the test file.
                let flip = !(h1[k] == r || h1[k] == alt) && 3 - r != alt;
                if !(h1[k] == r || h1[k] == alt || flip) {
                    continue;
                }
                let bits = p.site_bits(si).unwrap().to_vec();
                panel_alleles[k] = Some(
                    haps.iter()
                        .map(|&h| {
                            let x = if bit(&bits, h) { alt } else { r };
                            if flip { 3 - x } else { x }
                        })
                        .collect(),
                );
            }
        }
        i = j;
    }
    eprintln!("{} sites, {} in the panel", sites.len(), panel_alleles.iter().filter(|x| x.is_some()).count());
    let mut w = World {
        sites: sites.iter().map(|&(c, p, _)| (c, map.cm(c, p))).collect(),
        chroms,
        panel: panel_alleles,
        fallback: h1.clone(),
        next_founder: 0,
        n_founders,
    };
    let me = (h1.clone(), h2.clone());
    let person: (Hap, Hap) = match rel {
        "child" => (w.meiosis(&mut rng, &me), w.founder()),
        "sibling" | "half_sibling" => {
            let father = w.parent_of(&mut rng, &h1);
            let mother = w.parent_of(&mut rng, &h2);
            let other = if rel == "sibling" { w.meiosis(&mut rng, &mother) } else { w.founder() };
            (w.meiosis(&mut rng, &father), other)
        }
        "first_cousin" | "second_cousin" => {
            let father = w.parent_of(&mut rng, &h1);
            let mut gp = (w.parent_of(&mut rng, &father.0), w.parent_of(&mut rng, &father.1));
            if rel == "second_cousin" {
                // One generation further up, through the grandfather.
                let g = gp.0.clone();
                gp = (w.parent_of(&mut rng, &g.0), w.parent_of(&mut rng, &g.1));
            }
            // A sibling of the ancestor on the line, then down to the cousin.
            let mut line = (w.meiosis(&mut rng, &gp.0), w.meiosis(&mut rng, &gp.1));
            let steps = if rel == "second_cousin" { 2 } else { 1 };
            for _ in 0..steps {
                line = (w.meiosis(&mut rng, &line), w.founder());
            }
            line
        }
        _ => (w.founder(), w.founder()),
    };
    let base = |c: u8| ["A", "C", "G", "T"][c as usize];
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap());
    writeln!(out, "# SYNTHETIC relative ({rel}) of a public CC0 test genome, made by OfflineDNAAnalyzer for tests.").unwrap();
    writeln!(out, "# We are using reference human assembly build {}.", if g.build == Build::GRCh36 { "36" } else { "37" }).unwrap();
    writeln!(out, "# rsid\tchromosome\tposition\tgenotype").unwrap();
    let mut errors = 0;
    for (k, &(_, _, i)) in sites.iter().enumerate() {
        let v = &g.variants[i];
        let (mut x, mut y) = (person.0[k], person.1[k]);
        // Reading errors: one call in two thousand.
        if rng.unit() < 0.0005 {
            if rng.unit() < 0.5 { x = y } else { y = x }
            errors += 1;
        }
        let id = v.rsid.map(|r| format!("rs{r}")).unwrap_or_else(|| format!("i{k}"));
        writeln!(out, "{id}\t{}\t{}\t{}{}", v.chrom, v.pos, base(x), base(y)).unwrap();
    }
    eprintln!("written {} genotypes ({errors} with a reading error)", sites.len());
}
