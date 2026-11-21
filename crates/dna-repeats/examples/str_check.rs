//! Development tool: measures the repeats of a short-read BAM/CRAM and compares them with the
//! same person's long reads (PacBio HiFi, which hold every repeat of normal size whole), or
//! with a table of published sizes.
//!
//! `str_check <short reads .bam/.cram> <truth: long reads .bam | sizes.tsv> <male|female> [--ref ref.fa]`
//!
//! `sizes.tsv`: `locus_id<TAB>copies,copies` per line (published sizes).
//! Prints one line per locus and the concordance by reliability.

use dna_core::Sex;
use dna_repeats::{analyse, RepeatResult};
use dna_seq::{sniff, AlignmentFile};
use std::collections::HashMap;
use std::path::PathBuf;

fn open(p: &str, reference: Option<&PathBuf>) -> AlignmentFile {
    let path = PathBuf::from(p);
    let kind = sniff(&path).unwrap().expect("BAM or CRAM");
    AlignmentFile::open(&path, kind, reference.map(|r| r.as_path())).unwrap()
}

fn sizes(r: &RepeatResult) -> Vec<u32> {
    let mut v: Vec<u32> = r.alleles.iter().map(|a| a.copies).collect();
    v.sort_unstable();
    v
}

fn show(r: &RepeatResult) -> String {
    r.alleles
        .iter()
        .map(|a| match a.high {
            Some(h) if h != a.low || a.low != a.copies => format!("{}({}-{})", a.copies, a.low, h),
            Some(_) => a.copies.to_string(),
            None => format!("{}(>={})", a.copies, a.low),
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "--anchors" {
        // The anchors of every locus and the longest repeat a 150-base read can span.
        for l in &dna_repeats::catalog::catalog().loci {
            let b = &l.builds[&a[1]];
            let s = dna_repeats::reads::LocusSeq::new(&l.motif, &b.left, &b.repeat, &b.right);
            let o = s.spanning_overhead();
            println!("{}\tgaps {}+{}\tref {} bp\tspannable with 150: {} bp = {} units", l.id, s.left_gap, s.right_gap, s.ref_len, 150usize.saturating_sub(o), 150usize.saturating_sub(o) / l.motif_len());
        }
        return;
    }
    if a[0] == "--debug" {
        // `--debug <locus id> <bam> <grch37|grch38>`: what each read of the locus says.
        let l = dna_repeats::catalog::catalog().loci.iter().find(|l| l.id == a[1]).unwrap();
        let b = &l.builds[&a[3]];
        let s = dna_repeats::reads::LocusSeq::new(&l.motif, &b.left, &b.repeat, &b.right);
        println!("anchors {} (gap {}) {} (gap {})", String::from_utf8_lossy(&s.left_anchor), s.left_gap, String::from_utf8_lossy(&s.right_anchor), s.right_gap);
        let f = open(&a[2], None);
        let chrom = dna_core::Chrom::parse(&b.chrom).unwrap();
        let name = f.contig(chrom).unwrap().1.name.clone();
        let mut rr = f.reader().unwrap();
        f.for_each_in(&mut rr, &name, b.start - 200, b.end + 200, &mut |r| {
            if !r.skip || r.unmapped {
                let e = s.classify(&r.seq, r.unmapped);
                println!("{:?}\tmapq {}\t{}", e, r.mapq, String::from_utf8_lossy(&r.seq));
            }
            true
        })
        .unwrap();
        return;
    }
    let reference = a.iter().position(|x| x == "--ref").map(|i| PathBuf::from(&a[i + 1]));
    let sex = if a[2] == "male" { Sex::Male } else { Sex::Female };
    let short = analyse(&open(&a[0], reference.as_ref()), sex, &|_, _| {}, &|| false).unwrap();
    let truth: HashMap<String, (Vec<u32>, String)> = if a[1].ends_with(".tsv") {
        std::fs::read_to_string(&a[1])
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .map(|l| {
                let (id, v) = l.split_once('\t').unwrap();
                let mut s: Vec<u32> = v.split(',').map(|x| x.trim().parse().unwrap()).collect();
                s.sort_unstable();
                (id.to_string(), (s, "published".to_string()))
            })
            .collect()
    } else {
        let t = analyse(&open(&a[1], None), sex, &|_, _| {}, &|| false).unwrap();
        t.results.iter().filter(|r| r.reliability != "poor" && r.alleles.iter().all(|x| x.high.is_some())).map(|r| (r.id.clone(), (sizes(r), show(r)))).collect()
    };
    // Concordance by reliability: loci, alleles exact, alleles within one copy.
    let mut tally: HashMap<&str, (u32, u32, u32, u32)> = HashMap::new();
    println!("locus\treliability\tdepth\tspan/flank/irr\tshort_reads\ttruth\texact\twithin1\treasons");
    for r in &short.results {
        let Some((t, tshow)) = truth.get(&r.id) else {
            println!("{}\t{}\t{:.0}\t{}/{}/{}\t{}\t(no truth)\t\t\t{}", r.id, r.reliability, r.depth, r.spanning, r.flanking, r.in_repeat, show(r), r.reasons.join(","));
            continue;
        };
        let s = sizes(r);
        let (mut exact, mut near) = (0, 0);
        if s.len() == t.len() {
            for (x, y) in s.iter().zip(t) {
                exact += (x == y) as u32;
                near += (x.abs_diff(*y) <= 1) as u32;
            }
        }
        let e = tally.entry(match r.reliability.as_str() {
            "good" => "good",
            "fair" => "fair",
            _ => "poor",
        }).or_default();
        e.0 += 1;
        e.1 += t.len() as u32;
        e.2 += exact;
        e.3 += near;
        println!(
            "{}\t{}\t{:.0}\t{}/{}/{}\t{}\t{}\t{}/{}\t{}/{}\t{}",
            r.id, r.reliability, r.depth, r.spanning, r.flanking, r.in_repeat, show(r), tshow, exact, t.len(), near, t.len(), r.reasons.join(",")
        );
    }
    for n in &short.not_read {
        println!("{}\tnot read: {}", n.id, n.reason);
    }
    for level in ["good", "fair", "poor"] {
        if let Some((loci, alleles, exact, near)) = tally.get(level) {
            println!(
                "# {level}: {loci} loci, {alleles} alleles, exact {exact} ({:.1} %), within one copy {near} ({:.1} %)",
                100.0 * *exact as f64 / *alleles as f64,
                100.0 * *near as f64 / *alleles as f64
            );
        }
    }
}
