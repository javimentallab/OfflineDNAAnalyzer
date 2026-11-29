//! End to end: a small BAM written here (GRCh38 lengths), genotyped with and without index.

use crate::*;
use dna_core::{Allele, Chrom, Genotype};
use noodles_bam as bam;
use noodles_sam as sam;
use sam::alignment::record::cigar::op::{Kind, Op};
use sam::alignment::record::{Flags, MappingQuality};
use sam::alignment::record_buf::{Cigar, QualityScores, Sequence};
use sam::alignment::io::Write as _;
use sam::alignment::RecordBuf;
use sam::header::record::value::map::{Map, ReferenceSequence};
use std::num::NonZeroUsize;
use std::path::Path;

/// The last one, a contig without any position asked: a file without an index must still be
/// read as sorted.
const CONTIGS: &[(&str, usize)] = &[("chr1", 248_956_422), ("chr2", 242_193_529), ("chrX", 156_040_895), ("chrY", 57_227_415), ("chrM", 16_569), ("chrUn_KI270302v1", 2_274)];

fn header(mt_len: usize) -> sam::Header {
    use sam::header::record::value::map::header::{sort_order::COORDINATE, tag::SORT_ORDER};
    let hd = Map::<sam::header::record::value::map::Header>::builder().insert(SORT_ORDER, COORDINATE).build().unwrap();
    let mut b = sam::Header::builder().set_header(hd);
    for (n, l) in CONTIGS {
        let l = if *n == "chrM" { mt_len } else { *l };
        b = b.add_reference_sequence(*n, Map::<ReferenceSequence>::new(NonZeroUsize::new(l).unwrap()));
    }
    b.build()
}

/// A read of `len` bases starting at `start`, all `base` except at `snp` (1-based) where it
/// has `alt`.
fn read(contig: usize, start: usize, len: usize, base: u8, snp: Option<(usize, u8)>) -> RecordBuf {
    let mut seq = vec![base; len];
    if let Some((p, a)) = snp
        && p >= start
        && p < start + len
    {
        seq[p - start] = a;
    }
    RecordBuf::builder()
        .set_flags(Flags::empty())
        .set_reference_sequence_id(contig)
        .set_alignment_start(noodles_core::Position::new(start).unwrap())
        .set_mapping_quality(MappingQuality::new(60).unwrap())
        .set_cigar(Cigar::from(vec![Op::new(Kind::Match, len)]))
        .set_sequence(Sequence::from(seq))
        .set_quality_scores(QualityScores::from(vec![30u8; len]))
        .build()
}

/// chr1: 20 reads over 1000-1100 (half with G at 1050: heterozygous), 20 over 5000-5100
/// all C (homozygous), 2 over 9000 (too few). chrX and chrY at half the depth
/// (a man). chrM: 30 reads with 73G.
fn write_bam(path: &Path, with_index: bool) {
    write_bam_mt(path, with_index, 16_569);
}

/// The same BAM with a `chrM` of `mt_len` bases in the header.
fn write_bam_mt(path: &Path, with_index: bool, mt_len: usize) {
    let h = header(mt_len);
    let mut recs = Vec::new();
    for k in 0..20 {
        recs.push(read(0, 1000 + k, 100, b'A', (k % 2 == 0).then_some((1050, b'G'))));
    }
    for k in 0..20 {
        recs.push(read(0, 5000 + k, 100, b'C', None));
    }
    for k in 0..2 {
        recs.push(read(0, 9000 + k, 100, b'T', None));
    }
    // chr2 so the autosomes have depth everywhere they are asked.
    for k in 0..20 {
        recs.push(read(1, 3000 + k, 100, b'G', None));
    }
    for k in 0..8 {
        recs.push(read(2, 3_000_000 + k, 300, b'T', None));
    }
    for k in 0..8 {
        recs.push(read(3, 3_000_000 + k, 300, b'A', Some((3_000_050, b'C'))));
    }
    for k in 0..30 {
        recs.push(read(4, 1 + k, 150, b'A', None));
    }
    for k in 0..3 {
        recs.push(read(5, 100 + k, 100, b'A', None));
    }
    let mut w = bam::io::Writer::new(std::fs::File::create(path).unwrap());
    w.write_header(&h).unwrap();
    for r in &recs {
        w.write_alignment_record(&h, r).unwrap();
    }
    w.try_finish().unwrap();
    drop(w);
    if with_index {
        let bam::Index::Bai(ix) = bam::fs::index(path).unwrap() else { panic!("not a BAI") };
        bam::bai::fs::write(path.with_added_extension("bai"), &ix).unwrap();
    }
}

fn sites(_: dna_core::Build) -> SiteSet {
    let mut s = SiteSet::default();
    let c1 = Chrom::autosome(1).unwrap();
    s.add(c1, 1050, Some(b'A'), Some(b'G'), Some(123));
    s.add(c1, 5050, None, None, None);
    s.add(c1, 9050, None, None, None);
    s.add(c1, 50_000_000, None, None, None);
    s.add(Chrom::autosome(2).unwrap(), 3050, None, None, None);
    for p in 3_000_010..3_000_210 {
        s.add(Chrom::X, p, None, None, None);
    }
    for p in 3_000_010..3_000_050 {
        s.add(Chrom::Y, p, None, None, None);
    }
    s.add(Chrom::Y, 3_000_050, Some(b'A'), Some(b'C'), None);
    s.finish();
    s
}

fn run(path: &Path) -> SeqGenome {
    let o = RunOptions { threads: 2, ..Default::default() };
    read_alignment(path, SeqKind::Bam, None, &sites, &o, &|_, _| {}, &|| false).unwrap()
}

fn check(g: &SeqGenome) {
    let c1 = Chrom::autosome(1).unwrap();
    let at = |c: Chrom, p: u32| g.genome.at(c, p).first().map(|v| v.genotype.clone());
    assert_eq!(at(c1, 1050), Some(Genotype::Diploid(Allele::A, Allele::G)));
    assert_eq!(g.genome.at(c1, 1050)[0].rsid, Some(123));
    assert_eq!(at(c1, 5050), Some(Genotype::Diploid(Allele::C, Allele::C)));
    assert_eq!(at(c1, 9050), Some(Genotype::NoCall));
    assert_eq!(at(c1, 50_000_000), None);
    assert_eq!(at(Chrom::X, 3_000_050), Some(Genotype::Haploid(Allele::T)));
    assert_eq!(at(Chrom::Y, 3_000_050), Some(Genotype::Haploid(Allele::C)));
    // The whole mitochondria: 73 is A here (the rCRS has A).
    assert_eq!(at(Chrom::MT, 73), Some(Genotype::Haploid(Allele::A)));
    assert_eq!(g.genome.sex, dna_core::Sex::Male);
    assert_eq!(g.genome.format, dna_core::Format::Bam);
    assert_eq!(g.info.build, dna_core::Build::GRCh38);
    assert!(g.info.warnings.contains(&"partial".to_string()));
}

#[test]
fn bam_with_and_without_index() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.bam");
    write_bam(&a, true);
    assert_eq!(sniff(&a).unwrap(), Some(SeqKind::Bam));
    let g = run(&a);
    assert!(g.info.indexed);
    check(&g);
    let b = dir.path().join("b.bam");
    write_bam(&b, false);
    let g2 = run(&b);
    assert!(!g2.info.indexed && g2.info.warnings.contains(&"no_index".to_string()));
    check(&g2);
}

/// The numbering of the mitochondria in "Your file" is the one every section reads
/// (`dna_core::mt::decide`): a `chrM` of 16,571 bases is hg19's (the Yoruba sequence, with the
/// warning); one of another length is not the Yoruba sequence for that (before, any length but
/// 16,569 was "yoruba"): here, with nothing read past 302, the build's (rCRS).
#[test]
fn mt_numbering_is_the_decided_one() {
    let dir = tempfile::tempdir().unwrap();
    let yoruba = |w: &[String]| w.contains(&"mt_yoruba".to_string());
    let a = dir.path().join("a.bam");
    write_bam_mt(&a, true, 16_569);
    let g = run(&a);
    assert_eq!((g.info.mt_numbering.as_deref(), yoruba(&g.info.warnings)), (Some("rcrs"), false));
    let b = dir.path().join("b.bam");
    write_bam_mt(&b, true, 16_571);
    let g = run(&b);
    assert_eq!((g.info.mt_numbering.as_deref(), yoruba(&g.info.warnings)), (Some("yoruba"), true));
    assert_eq!(g.genome.mt.numbering, Some(dna_core::mt::Numbering::Yoruba));
    let c = dir.path().join("c.bam");
    write_bam_mt(&c, true, 16_570);
    let g = run(&c);
    assert_eq!((g.info.mt_numbering.as_deref(), yoruba(&g.info.warnings)), (Some("rcrs"), false));
    assert!(!g.info.warnings.contains(&"mt_doubtful".to_string()));
}

#[test]
fn cancel_stops() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.bam");
    write_bam(&a, true);
    let o = RunOptions { threads: 1, ..Default::default() };
    let r = read_alignment(&a, SeqKind::Bam, None, &sites, &o, &|_, _| {}, &|| true);
    assert!(matches!(r, Err(SeqError::Cancelled)));
}

#[test]
fn mt_fasta_file() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("mt.fasta");
    let mut q = rcrs::RCRS.as_bytes().to_vec();
    q[72] = b'G';
    let text = format!(">sample\n{}\n", String::from_utf8(q).unwrap());
    std::fs::write(&p, text).unwrap();
    assert_eq!(sniff(&p).unwrap(), Some(SeqKind::Fasta));
    let g = read_mt_fasta(&p).unwrap();
    assert_eq!(g.genome.format, dna_core::Format::MtFasta);
    assert_eq!(g.genome.at(Chrom::MT, 73)[0].genotype, Genotype::Haploid(Allele::G));
    assert_eq!(g.info.mt.as_ref().unwrap().differences, vec!["73G".to_string()]);
}

#[test]
fn sniff_leaves_chips_alone() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("chip.txt");
    std::fs::write(&p, "# rsid\tchromosome\tposition\tgenotype\nrs1\t1\t100\tAA\n").unwrap();
    assert_eq!(sniff(&p).unwrap(), None);
}
