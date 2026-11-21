//! Development tool: genotypes a BAM/CRAM at the positions of a published VCF of the same
//! person (e.g. the Genome in a Bottle benchmark of NA12878) and at positions inside its
//! confident regions that the VCF does not list (the reference there), and compares.
//!
//! `truth_check <bam|cram> <truth.vcf> <confident.bed> <reference region sequence .txt> <chrom:start-end> [--ref ref.fa] [--known]`
//!
//! The region sequence is the reference of that region as one line of text (for example
//! from the UCSC API), so the expected genotype of the unlisted positions is known.
//! `--known` gives the genotyper the alleles of each position, as the databases do.

use dna_core::{Allele, Chrom, Genotype};
use dna_seq::{read_alignment, sniff, RunOptions, SiteSet};
use std::collections::HashMap;
use std::io::BufRead;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (file, vcf, bed, seqp, region) = (&a[0], &a[1], &a[2], &a[3], &a[4]);
    let reference = a.iter().position(|x| x == "--ref").map(|i| std::path::PathBuf::from(&a[i + 1]));
    let known = a.iter().any(|x| x == "--known");
    let (chrom_s, range) = region.split_once(':').unwrap();
    let (start, end) = range.split_once('-').unwrap();
    let (start, end): (u32, u32) = (start.parse().unwrap(), end.parse().unwrap());
    let chrom = Chrom::parse(chrom_s).unwrap();
    let refseq: Vec<u8> = std::fs::read(seqp).unwrap().into_iter().filter(|b| b.is_ascii_alphabetic()).map(|b| b.to_ascii_uppercase()).collect();
    let ref_at = |p: u32| refseq.get((p - start) as usize).copied();

    // Confident intervals of the region (BED is 0-based, half open).
    let mut conf: Vec<(u32, u32)> = Vec::new();
    for line in std::io::BufReader::new(std::fs::File::open(bed).unwrap()).lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 3 || Chrom::parse(f[0]) != Some(chrom) {
            continue;
        }
        let (s, e): (u32, u32) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        if e > start && s < end {
            conf.push((s + 1, e));
        }
    }
    let in_conf = |p: u32| conf.iter().any(|&(s, e)| p >= s && p <= e);
    // Truth SNVs.
    let mut truth: HashMap<u32, (u8, u8, u8, u8)> = HashMap::new(); // pos -> (ref, alt, a1, a2)
    let mut other_variant: Vec<u32> = Vec::new();
    for line in std::io::BufReader::new(std::fs::File::open(vcf).unwrap()).lines() {
        let line = line.unwrap();
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if Chrom::parse(f[0]) != Some(chrom) {
            continue;
        }
        let p: u32 = f[1].parse().unwrap();
        if p < start || p > end {
            continue;
        }
        let (r, alts) = (f[3], f[4]);
        let gt = f[9].split(':').next().unwrap();
        let idx: Vec<usize> = gt.split(['/', '|']).filter_map(|x| x.parse().ok()).collect();
        let alleles: Vec<&str> = std::iter::once(r).chain(alts.split(',')).collect();
        if r.len() == 1 && alts.split(',').all(|x| x.len() == 1) && idx.len() == 2 && in_conf(p) {
            let a1 = alleles[idx[0]].as_bytes()[0];
            let a2 = alleles[idx[1]].as_bytes()[0];
            let alt = alts.as_bytes()[0];
            truth.insert(p, (r.as_bytes()[0], alt, a1, a2));
        } else {
            // Indels and positions near them: left out of the reference sites.
            for q in p.saturating_sub(5)..=p + r.len() as u32 + 5 {
                other_variant.push(q);
            }
        }
    }
    let other: std::collections::HashSet<u32> = other_variant.into_iter().collect();
    // Unlisted confident positions, one every 37 bases: the reference genotype.
    let mut homref: Vec<u32> = Vec::new();
    let mut p = start;
    while p <= end {
        if in_conf(p) && !truth.contains_key(&p) && !other.contains(&p) && ref_at(p).is_some_and(|b| b"ACGT".contains(&b)) {
            homref.push(p);
        }
        p += 37;
    }
    let truth2 = truth.clone();
    let homref2 = homref.clone();
    let sites = move |_b| {
        let mut s = SiteSet::default();
        for (&p, &(r, alt, _, _)) in &truth2 {
            if known {
                s.add(chrom, p, Some(r), Some(alt), None);
            } else {
                s.add(chrom, p, None, None, None);
            }
        }
        for &p in &homref2 {
            s.add(chrom, p, None, None, None);
        }
        s.finish();
        s
    };
    let kind = sniff(std::path::Path::new(file)).unwrap().unwrap();
    let t0 = std::time::Instant::now();
    let g = read_alignment(std::path::Path::new(file), kind, reference.as_deref(), &sites, &RunOptions::default(), &|_, _| {}, &|| false).unwrap();
    let secs = t0.elapsed().as_secs_f64();
    let called: HashMap<u32, Genotype> = g.genome.variants.iter().filter(|v| v.chrom == chrom).map(|v| (v.pos, v.genotype.clone())).collect();
    let letters = |gt: &Genotype| -> Option<(u8, u8)> {
        match gt {
            Genotype::Diploid(a, b) => {
                let c = |x: &Allele| x.as_str().as_bytes()[0];
                let (x, y) = (c(a), c(b));
                Some(if x <= y { (x, y) } else { (y, x) })
            }
            _ => None,
        }
    };
    let stats = |name: &str, list: Vec<(u32, (u8, u8))>| {
        let (mut n, mut c, mut ok) = (0, 0, 0);
        let mut bad = Vec::new();
        for (p, want) in list {
            n += 1;
            if let Some(gt) = called.get(&p).and_then(letters) {
                c += 1;
                let w = if want.0 <= want.1 { want } else { (want.1, want.0) };
                if gt == w {
                    ok += 1;
                } else if bad.len() < 8 {
                    bad.push(format!("{p}: {}{} instead of {}{}", gt.0 as char, gt.1 as char, w.0 as char, w.1 as char));
                }
            }
        }
        println!(
            "{name}: {n} positions, {c} called ({:.1} %), {ok} right ({:.2} % of the called){}",
            100.0 * c as f64 / n.max(1) as f64,
            100.0 * ok as f64 / c.max(1) as f64,
            if bad.is_empty() { String::new() } else { format!("; wrong: {}", bad.join(", ")) }
        );
    };
    let mut het = Vec::new();
    let mut hom = Vec::new();
    for (&p, &(_, _, a1, a2)) in &truth {
        if a1 == a2 { hom.push((p, (a1, a2))) } else { het.push((p, (a1, a2))) }
    }
    stats("variants, heterozygous", het);
    stats("variants, homozygous alternative", hom);
    stats("reference (unlisted)", homref.iter().map(|&p| (p, (ref_at(p).unwrap(), ref_at(p).unwrap()))).collect());
    let cov = g.info.coverage.as_ref().unwrap();
    println!(
        "mean depth {:.1}, sex {:?}, build {:?}, {:.1} s, {} reads used",
        cov.mean_depth_autosomes, g.genome.sex, g.info.build, secs, cov.reads_used
    );
    // The mitochondria: differences from the rCRS.
    let mt: Vec<String> = g
        .genome
        .variants
        .iter()
        .filter(|v| v.chrom == Chrom::MT)
        .filter_map(|v| {
            let r = dna_seq::rcrs::base(v.pos)?;
            match &v.genotype {
                Genotype::Haploid(a) if a.as_str().as_bytes()[0] != r && r != b'N' => Some(format!("{}{}", v.pos, a.as_str())),
                Genotype::Diploid(a, b) => Some(format!("{}{}/{}", v.pos, a.as_str(), b.as_str())),
                _ => None,
            }
        })
        .collect();
    let mt_called = g.genome.variants.iter().filter(|v| v.chrom == Chrom::MT && v.genotype.is_called()).count();
    println!("mitochondria: {mt_called} positions called; differences: {}", mt.join(" "));
}
