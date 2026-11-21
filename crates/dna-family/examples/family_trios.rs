//! Developer tool: "Family and partner" on the public trios of 1000 Genomes (see
//! tools/family/make_testdata.py).
//!
//! - Real trios (CEU NA12878, YRI NA19240): separation of the two copies, duo against trio,
//!   relationships.
//! - A SYNTHETIC sibling of NA12878: the haplotypes of her real parents are taken from the
//!   trio, and the sibling receives a mosaic of them (crossovers about one per 100 cM). The
//!   true origin of each of its alleles is known: accuracy of the separation and of the side
//!   of the family of the segments it shares with NA12878.
//! - SYNTHETIC carriers: known recessive variants planted in memory in NA12878, her parents
//!   and NA19239 (as partner), for the carrier comparison and the origin of the variants.
//!
//! cargo run --release -p dna-family --example family_trios -- <data dir> <testdata/public/family>
use dna_core::{Allele, Chrom, Genome, Genotype, Sex};
use dna_db::genetic_map::GeneticMap;
use dna_family::shared::Side;
use dna_family::{analyse, Member, Role};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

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
}

fn open(dir: &Path, name: &str) -> Genome {
    Genome::open(&dir.join(format!("{name}.txt"))).unwrap()
}

fn letter(a: &Allele) -> Option<char> {
    match a {
        Allele::A => Some('A'),
        Allele::C => Some('C'),
        Allele::G => Some('G'),
        Allele::T => Some('T'),
        _ => None,
    }
}

fn pair(g: &Genome, c: Chrom, pos: u32) -> Option<(char, char)> {
    match &g.at(c, pos).first()?.genotype {
        Genotype::Diploid(x, y) => Some((letter(x)?, letter(y)?)),
        _ => None,
    }
}

/// The two haplotypes of a parent: the one passed to `child` (from the trio) and the other.
/// Where the trio cannot tell, at random.
fn haplotypes(parent: &Genome, child_side: &HashMap<(String, u32), char>, rng: &mut Rng) -> HashMap<(String, u32), (char, char)> {
    let mut out = HashMap::new();
    for v in parent.variants.iter().filter(|v| v.chrom.index() <= 22) {
        let Some((x, y)) = pair(parent, v.chrom, v.pos) else { continue };
        let key = (v.chrom.to_string(), v.pos);
        let h = match child_side.get(&key) {
            Some(&t) if t == x => (x, y),
            Some(&t) if t == y => (y, x),
            _ => {
                if rng.unit() < 0.5 { (x, y) } else { (y, x) }
            }
        };
        out.insert(key, h);
    }
    out
}

struct Synthetic {
    path: std::path::PathBuf,
    /// Per position: (paternal, maternal, took the father's haplotype passed to NA12878,
    /// took the mother's).
    truth: HashMap<(String, u32), (char, char, bool, bool)>,
}

fn sibling(dir: &Path, f: &Genome, hf: &HashMap<(String, u32), (char, char)>, hm: &HashMap<(String, u32), (char, char)>, map: &GeneticMap, seed: u64) -> Synthetic {
    let mut rng = Rng(seed | 1);
    let path = dir.join("SYN_sibling.txt");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    writeln!(out, "# SYNTHETIC sibling of NA12878 from the haplotypes of NA12891 and NA12892 (public), made by OfflineDNAAnalyzer for tests.").unwrap();
    writeln!(out, "# We are using reference human assembly build 37.").unwrap();
    let mut truth = HashMap::new();
    let gap = |rng: &mut Rng| -100.0 * (1.0 - rng.unit()).ln();
    let (mut tf, mut tm, mut nf, mut nm) = (false, false, 0.0, 0.0);
    let mut chrom = None;
    for v in f.variants.iter().filter(|v| v.chrom.index() <= 22) {
        let key = (v.chrom.to_string(), v.pos);
        let (Some(&(f_t, f_u)), Some(&(m_t, m_u))) = (hf.get(&key), hm.get(&key)) else { continue };
        let c = v.chrom.index();
        let at = map.cm(c, v.pos);
        if chrom != Some(c) {
            chrom = Some(c);
            tf = rng.unit() < 0.5;
            tm = rng.unit() < 0.5;
            nf = at + gap(&mut rng);
            nm = at + gap(&mut rng);
        }
        while at > nf {
            tf = !tf;
            nf += gap(&mut rng);
        }
        while at > nm {
            tm = !tm;
            nm += gap(&mut rng);
        }
        let p = if tf { f_t } else { f_u };
        let q = if tm { m_t } else { m_u };
        let id = v.rsid.map(|r| format!("rs{r}")).unwrap_or_else(|| format!("i{}", v.pos));
        writeln!(out, "{id}\t{}\t{}\t{p}{q}", v.chrom, v.pos).unwrap();
        truth.insert(key, (p, q, tf, tm));
    }
    Synthetic { path, truth }
}

/// Plant a genotype (in memory).
fn plant(g: &mut Genome, chrom: Chrom, pos: u32, a: Allele, b: Allele) {
    let v = g.variants.iter_mut().find(|v| v.chrom == chrom && v.pos == pos).expect("position in the file");
    v.genotype = Genotype::Diploid(a, b);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let dir = Path::new(&a[2]);
    let map = GeneticMap::from_store(&store);
    let lang = "es";
    for (child, father, mother, label) in [("NA12878", "NA12891", "NA12892", "CEU"), ("NA19240", "NA19239", "NA19238", "YRI")] {
        let (c, mut f, m) = (open(dir, child), open(dir, father), open(dir, mother));
        // The test files have no Y: the fathers' sex is set by hand.
        f.sex = Sex::Male;
        println!("== {label}: {child} ({:?}) with {father} (father) and {mother} (mother, {:?})", c.sex, m.sex);
        let t0 = std::time::Instant::now();
        let others = [Member { id: 1, label: father.into(), role: Role::Father, genome: &f }, Member { id: 2, label: mother.into(), role: Role::Mother, genome: &m }];
        let r = analyse(&c, None, &others, &store, lang);
        let ph = r.phase.as_ref().unwrap();
        println!(
            "trio: het {} separated {} ({:.1} %), inconsistent {} of {} ({:.3} %), {:?} {:?}, {:.1} s",
            ph.het,
            ph.phased,
            100.0 * ph.phased as f64 / ph.het.max(1) as f64,
            ph.inconsistent,
            ph.compared,
            100.0 * ph.inconsistent as f64 / ph.compared.max(1) as f64,
            ph.reliability,
            ph.reasons,
            t0.elapsed().as_secs_f64()
        );
        for x in &ph.chroms {
            println!("  chr{}: het {} separated {} inconsistent {} {:?} {:?}", x.chrom, x.het, x.phased, x.inconsistent, x.reliability, x.reasons);
        }
        for p in &r.pairs {
            if let Some(k) = &p.kinship {
                println!("  pair {}-{}: {:?} kinship {:.3} ibs0 {:.4} total {:.0} cM ({} seg) {:?}", p.a, p.b, k.relationship, k.kinship, k.ibs0, k.total_cm, k.count, k.reliability);
            }
        }
        let duo = analyse(&c, None, &others[..1], &store, lang);
        let dph = duo.phase.unwrap();
        println!("duo (father only): separated {} ({:.1} % of het), {:?}", dph.phased, 100.0 * dph.phased as f64 / dph.het.max(1) as f64, dph.reliability);
        let trio_t = dna_family::phased_table(&c, Some(&f), Some(&m), &store);
        let duo_t = dna_family::phased_table(&c, Some(&f), None, &store);
        let trio_map: HashMap<(String, u32), (char, char)> = trio_t.iter().map(|(c, p, x, y)| ((c.clone(), *p), (*x, *y))).collect();
        let (mut both, mut agree) = (0u64, 0u64);
        for (c2, p, x, y) in duo_t.iter().filter(|r| r.2 != r.3) {
            if let Some(&t) = trio_map.get(&(c2.clone(), *p)) {
                both += 1;
                agree += (t == (*x, *y)) as u64;
            }
        }
        println!("duo against trio: {agree} / {both} agree ({:.3} %)", 100.0 * agree as f64 / both.max(1) as f64);
        // A file that is not the parent: NA19239 marked as NA12878's father.
        if label == "CEU" {
            let wrong = open(dir, "NA19239");
            let r = analyse(&c, None, &[Member { id: 1, label: "NA19239".into(), role: Role::Father, genome: &wrong }], &store, lang);
            let ph = r.phase.unwrap();
            println!("wrong father: inconsistent {:.2} %, confirmed {:?}, {:?} {:?}", 100.0 * ph.inconsistent as f64 / ph.compared.max(1) as f64, ph.parents_confirmed, ph.reliability, ph.reasons);
        }
        if label != "CEU" {
            continue;
        }

        // ---- Synthetic sibling of NA12878 ----
        let mut rng = Rng(777);
        let pat: HashMap<(String, u32), char> = trio_t.iter().map(|(c2, p, x, _)| ((c2.clone(), *p), *x)).collect();
        let mat: HashMap<(String, u32), char> = trio_t.iter().map(|(c2, p, _, y)| ((c2.clone(), *p), *y)).collect();
        let hf = haplotypes(&f, &pat, &mut rng);
        let hm = haplotypes(&m, &mat, &mut rng);
        let syn = sibling(dir, &f, &hf, &hm, &map, 12345);
        let s = Genome::open(&syn.path).unwrap();
        let table = dna_family::phased_table(&s, Some(&f), Some(&m), &store);
        let (mut het, mut right) = (0u64, 0u64);
        for (c2, p, x, y) in table.iter().filter(|r| r.2 != r.3) {
            het += 1;
            right += syn.truth.get(&(c2.clone(), *p)).is_some_and(|t| (t.0, t.1) == (*x, *y)) as u64;
        }
        let truth_het = syn.truth.values().filter(|t| t.0 != t.1).count();
        println!(
            "synthetic sibling: heterozygous {truth_het}, separated {het} ({:.1} %), right {right} ({:.4} %)",
            100.0 * het as f64 / truth_het.max(1) as f64,
            100.0 * right as f64 / het.max(1) as f64
        );
        let others = [
            Member { id: 1, label: father.into(), role: Role::Father, genome: &f },
            Member { id: 2, label: mother.into(), role: Role::Mother, genome: &m },
            Member { id: 3, label: child.into(), role: Role::Sibling, genome: &c },
        ];
        let r = analyse(&s, None, &others, &store, lang);
        for p in &r.pairs {
            if let Some(k) = &p.kinship {
                println!("  pair {}-{}: {:?} kinship {:.3} total {:.0} cM full {:.0} cM {:?}", p.a, p.b, k.relationship, k.kinship, k.total_cm, k.full_cm, k.reliability);
            }
        }
        // Sides against the truth: at each position of a predicted stretch, what the sibling
        // really shares with NA12878.
        let truth_side = |t: &(char, char, bool, bool)| match (t.2, t.3) {
            (true, true) => Side::Both,
            (true, false) => Side::Paternal,
            (false, true) => Side::Maternal,
            _ => Side::Unknown,
        };
        let mut sorted: Vec<(&(String, u32), &(char, char, bool, bool))> = syn.truth.iter().collect();
        sorted.sort_by_key(|(k, _)| (k.0.parse::<u8>().unwrap_or(99), k.1));
        let (mut predicted, mut correct) = (0u64, 0u64);
        let mut by: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
        for x in &r.sides {
            let e = by.entry(format!("{:?}", x.side)).or_default();
            e.0 += 1;
            e.1 += x.length_cm;
            if x.side == Side::Unknown {
                continue;
            }
            for (k, t) in sorted.iter().filter(|(k, _)| k.0 == x.chrom && k.1 >= x.start && k.1 <= x.end) {
                let _ = k;
                predicted += 1;
                correct += (truth_side(t) == x.side) as u64;
            }
        }
        let shared_truth = sorted.iter().filter(|(_, t)| t.2 || t.3).count();
        println!("  sides with NA12878 (count, cM): {by:?}");
        println!(
            "  sides right at {correct} of {predicted} positions ({:.2} %); positions really shared through some side: {shared_truth} of {}",
            100.0 * correct as f64 / predicted.max(1) as f64,
            sorted.len()
        );
        println!("  triangles: {}", r.triangles.len());
        for x in r.triangles.iter().take(4) {
            println!("    {:?} chr{} {}-{} {:.1} cM {:?} {:?}", x.people, x.chrom, x.start, x.end, x.length_cm, x.reliability, x.reasons);
        }

        // ---- Synthetic carriers ----
        let c17 = Chrom::autosome(17).unwrap();
        let c21 = Chrom::autosome(21).unwrap();
        let mut you = open(dir, "NA12878");
        let mut dad = open(dir, "NA12891");
        dad.sex = Sex::Male;
        let mut mum = open(dir, "NA12892");
        let mut partner = open(dir, "NA19239");
        partner.sex = Sex::Male;
        // ASPA (Canavan, AR): you, your father and your partner, one copy each.
        for g in [&mut you, &mut dad, &mut partner] {
            plant(g, c17, 3402354, Allele::C, Allele::A);
        }
        // CBS (homocystinuria, AR): you and your partner; not your parents (a reading error).
        for g in [&mut you, &mut partner] {
            plant(g, c21, 44483184, Allele::A, Allele::G);
        }
        // G6PD (X-linked): you and your mother, one copy.
        for g in [&mut you, &mut mum] {
            plant(g, Chrom::X, 153760472, Allele::C, Allele::T);
        }
        let others = [
            Member { id: 1, label: "NA19239".into(), role: Role::Partner, genome: &partner },
            Member { id: 2, label: "NA12891".into(), role: Role::Father, genome: &dad },
            Member { id: 3, label: "NA12892".into(), role: Role::Mother, genome: &mum },
        ];
        let t0 = std::time::Instant::now();
        let r = analyse(&you, None, &others, &store, lang);
        println!("== synthetic carriers: NA12878 + NA19239 as partner ({:.1} s), clinvar missing {}", t0.elapsed().as_secs_f64(), r.clinvar_missing);
        for cr in &r.carriers {
            println!("  read: you {} partner {} of {}; only you {:?}, only partner {:?}", cr.tested_you, cr.tested_partner, cr.pathogenic_total, cr.only_you, cr.only_partner);
            for g in &cr.genes {
                println!("  {} {:?} {:?}/{:?} risk {:?} {:?} {:?}", g.gene, g.mode, g.you_dose, g.partner_dose, g.risk, g.reliability, g.reasons);
            }
        }
        for o in &r.phase.as_ref().unwrap().origins {
            println!("  origin {:?} {}:{} {} father {:?} mother {:?} -> {:?} {:?} {:?}", o.genes, o.chrom, o.pos, o.genotype, o.father_genotype, o.mother_genotype, o.origin, o.reliability, o.reasons);
        }
        let json = serde_json::to_string(&r).unwrap();
        println!("  report as JSON: {} KB", json.len() / 1024);
    }
}
