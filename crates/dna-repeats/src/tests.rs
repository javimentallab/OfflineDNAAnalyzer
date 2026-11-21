use crate::catalog::{catalog, Range};
use crate::genotype::{self, poisson_interval, LocusReads, Source};
use crate::reads::{Evidence, LocusSeq, K};

fn locus(id: &str) -> &'static crate::catalog::Locus {
    catalog().loci.iter().find(|l| l.id == id).unwrap()
}

fn seq_of(id: &str) -> (LocusSeq, &'static crate::catalog::LocusBuild) {
    let l = locus(id);
    let b = &l.builds["grch38"];
    (LocusSeq::new(&l.motif, &b.left, &b.repeat, &b.right), b)
}

#[test]
fn catalogue_loads_with_its_builds_and_usable_anchors() {
    let c = catalog();
    assert!(c.loci.len() >= 30, "{}", c.loci.len());
    assert_eq!(c.source.licence, "CC BY 4.0");
    for l in &c.loci {
        assert!(l.pathogenic_min > l.benign_max, "{}", l.id);
        assert!(!l.range_refs.is_empty(), "{} has no source for its ranges", l.id);
        assert!(l.builds.contains_key("grch38"), "{}", l.id);
        for key in ["grch37", "grch38"] {
            let Some(b) = l.builds.get(key) else { continue };
            assert_eq!(b.left.len(), 150);
            assert_eq!(b.right.len(), 150);
            let s = LocusSeq::new(&l.motif, &b.left, &b.repeat, &b.right);
            assert!(s.left_gap + K < 150 && s.right_gap + K < 150, "{} {key}", l.id);
            // The reference itself is read as a spanning read of the reference length.
            let read = format!("{}{}{}", b.left, b.repeat, b.right);
            assert_eq!(s.classify(read.as_bytes(), false), Evidence::Spanning(b.repeat.len() as u32), "{} {key}", l.id);
        }
    }
}

#[test]
fn ranges_follow_the_catalogue() {
    let htt = locus("HD_HTT");
    assert_eq!(htt.range_of(19), Range::Normal);
    assert_eq!(htt.range_of(26), Range::Normal);
    assert_eq!(htt.range_of(27), Range::Intermediate);
    assert_eq!(htt.range_of(36), Range::Disease);
    assert!(htt.near_boundary(26) && htt.near_boundary(35) && !htt.near_boundary(20));
    let fmr1 = locus("FXS_FMR1");
    assert_eq!(fmr1.range_of(30), Range::Normal);
    assert_eq!(fmr1.range_of(50), Range::Intermediate);
    assert_eq!(fmr1.range_of(80), Range::Premutation);
    assert_eq!(fmr1.range_of(250), Range::Disease);
    let dmpk = locus("DM1_DMPK");
    assert_eq!(dmpk.range_of(40), Range::Premutation);
}

#[test]
fn reads_are_sorted_like_expansionhunter() {
    let (s, b) = seq_of("HD_HTT");
    let cag = |n: usize| "CAG".repeat(n);
    // Spanning: 40 copies with both sides.
    let read = format!("{}{}{}", &b.left[20..], cag(40), &b.right[..50]);
    assert_eq!(s.classify(read.as_bytes(), false), Evidence::Spanning(120));
    // Flanking: the left side and then repeat to the end of the read.
    let read = format!("{}{}", &b.left[10..], cag(30));
    assert_eq!(s.classify(read.as_bytes(), false), Evidence::Flanking(90));
    // From the right side.
    let read = format!("{}{}", cag(30), &b.right[..55]);
    assert_eq!(s.classify(read.as_bytes(), false), Evidence::Flanking(90));
    // All repeat, on either strand when the read was not placed.
    let read = cag(50);
    assert_eq!(s.classify(read.as_bytes(), false), Evidence::InRepeat);
    let rc = "CTG".repeat(50);
    assert_eq!(s.classify(rc.as_bytes(), true), Evidence::InRepeat);
    // A read that leaves the repeat for something else without the other anchor says nothing.
    let read = format!("{}{}{}", &b.left[10..], cag(10), "ATTGCATTGACCATGACTTAGGCA");
    assert_eq!(s.classify(read.as_bytes(), false), Evidence::Nothing);
    // Unrelated sequence.
    assert_eq!(s.classify(b"ACGTTGCAAGTCCGATAGGCTTACCGATGGCATTACGATCGATTGCAACGTAGCTAGCTAGG", true), Evidence::Nothing);
}

#[test]
fn short_alleles_from_spanning_reads() {
    let mut r = LocusReads { depth: 30.0, read_len: 150, ..Default::default() };
    r.spanning = [vec![57; 12], vec![66; 9], vec![60, 63]].concat();
    let c = genotype::call(&r, 3, 2, 60, 57, false);
    let copies: Vec<u32> = c.alleles.iter().map(|a| a.copies).collect();
    assert_eq!(copies, vec![19, 22]);
    assert!(c.alleles.iter().all(|a| a.source == Source::Spanning));
    // Homozygous.
    r.spanning = vec![57; 15];
    let c = genotype::call(&r, 3, 2, 60, 57, false);
    assert_eq!(c.alleles.iter().map(|a| a.copies).collect::<Vec<_>>(), vec![19, 19]);
    assert_eq!((c.alleles[0].low, c.alleles[0].high), (19, Some(19)));
    // Haploid.
    r.spanning = [vec![57; 10], vec![60]].concat();
    let c = genotype::call(&r, 3, 1, 60, 57, false);
    assert_eq!(c.alleles.len(), 1);
    assert_eq!(c.alleles[0].copies, 19);
}

#[test]
fn long_alleles_get_an_interval_and_are_never_good() {
    let l = locus("HD_HTT");
    let mut r = LocusReads { depth: 30.0, read_len: 150, ..Default::default() };
    r.spanning = vec![57; 12];
    r.flanking = vec![120, 125, 128, 126, 30, 40];
    r.in_repeat = 20;
    let c = genotype::call(&r, 3, 2, 60, 57, false);
    assert_eq!(c.alleles.len(), 2);
    assert_eq!(c.alleles[0].copies, 19);
    let long = &c.alleles[1];
    assert_eq!(long.source, Source::InRepeat);
    // λ = 15 / 150 = 0.1 reads per base: 20 reads → 150 + 200 = 350 bases ≈ 117 copies.
    assert!((110..=125).contains(&long.copies), "{}", long.copies);
    assert!(long.low < long.copies && long.high.unwrap() > long.copies);
    let (level, reasons) = crate::reliability(l, &r, &c, 28);
    assert_ne!(level, "good");
    assert!(reasons.contains(&"longer_than_reads".to_string()));
    // One flanking read only is not enough to say there is a long allele.
    r.flanking = vec![120];
    r.in_repeat = 0;
    let c = genotype::call(&r, 3, 2, 60, 57, false);
    assert!(c.alleles.iter().all(|a| a.source == Source::Spanning));
}

#[test]
fn reliability_by_depth_and_reads() {
    let l = locus("HD_HTT");
    let mut r = LocusReads { depth: 32.0, read_len: 150, ..Default::default() };
    r.spanning = [vec![57; 10], vec![63; 9]].concat();
    let c = genotype::call(&r, 3, 2, 60, 57, false);
    assert_eq!(crate::reliability(l, &r, &c, 28).0, "good");
    r.depth = 5.0;
    assert_eq!(crate::reliability(l, &r, &c, 28).0, "poor");
    // An allele next to a range boundary is never "good".
    r.depth = 32.0;
    r.spanning = [vec![57; 10], vec![78; 9]].concat(); // 26 copies: one more is intermediate
    let c = genotype::call(&r, 3, 2, 60, 57, false);
    let (level, reasons) = crate::reliability(l, &r, &c, 28);
    assert_eq!(level, "fair");
    assert!(reasons.contains(&"near_boundary".to_string()));
}

/// Reads of 150 bases sampled at random from two haplotypes of HTT with `a` and `b` CAG
/// copies (about 15 reads per base and haplotype... 30× in all), sorted as the analysis does.
fn simulate(a: usize, b: usize, seed: u64) -> LocusReads {
    let (s, locus) = seq_of("HD_HTT");
    let mut x = seed;
    let mut rnd = move || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as usize
    };
    let bases = b"ACGT";
    let outer_l: String = (0..600).map(|_| bases[rnd() % 4] as char).collect();
    let outer_r: String = (0..600).map(|_| bases[rnd() % 4] as char).collect();
    let mut r = LocusReads { depth: 30.0, read_len: 150, ..Default::default() };
    for n in [a, b] {
        let hap = format!("{outer_l}{}{}{}{outer_r}", locus.left, "CAG".repeat(n), locus.right);
        let h = hap.as_bytes();
        // 0.1 reads start per base: 15× per haplotype with 150-base reads.
        let starts = h.len() / 10;
        for _ in 0..starts {
            let st = rnd() % (h.len() - 150);
            match s.classify(&h[st..st + 150], false) {
                Evidence::Spanning(bp) => r.spanning.push(bp),
                Evidence::Flanking(bp) => r.flanking.push(bp),
                Evidence::InRepeat => r.in_repeat += 1,
                Evidence::Nothing => {}
            }
        }
    }
    r
}

#[test]
fn simulated_expansions_are_found_and_sized() {
    let l = locus("HD_HTT");
    // Both alleles short: measured.
    let ov = seq_of("HD_HTT").0.spanning_overhead();
    let c = genotype::call(&simulate(18, 30, 1), 3, 2, ov, 57, false);
    assert_eq!(c.alleles.iter().map(|a| a.copies).collect::<Vec<_>>(), vec![18, 30]);
    // Longer than a read (100 CAG = 300 bases; 300 CAG = 900 bases): found, sized with an
    // interval that holds the truth in most samples, and never "good".
    for (n, seed) in [(100usize, 2u64), (100, 3), (300, 4), (300, 5)] {
        let reads = simulate(19, n, seed);
        let c = genotype::call(&reads, 3, 2, ov, 57, false);
        assert_eq!(c.alleles[0].copies, 19, "{n}");
        let long = &c.alleles[1];
        assert_ne!(long.source, Source::Spanning, "{n}");
        let (lo, hi) = (long.low, long.high.unwrap());
        assert!(lo as f64 <= n as f64 * 1.1 && hi as f64 >= n as f64 * 0.9, "{n}: {} ({lo}-{hi})", long.copies);
        assert_ne!(crate::reliability(l, &reads, &c, 28).0, "good");
    }
}

#[test]
fn poisson_interval_is_sensible() {
    let (lo, hi) = poisson_interval(10);
    assert!((4.0..5.5).contains(&lo) && (17.5..19.5).contains(&hi), "{lo} {hi}");
    let (lo, hi) = poisson_interval(0);
    assert_eq!(lo, 0.0);
    assert!((3.0..4.2).contains(&hi), "{hi}");
}
