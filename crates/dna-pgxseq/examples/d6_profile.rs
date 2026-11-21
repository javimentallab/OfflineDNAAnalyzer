//! Development tool: depth along chr22:42,120,000-42,150,000 (GRCh38) in 1 kb pieces, as copies
//! (2 = the depth of the stretches around), to see where a deletion or a duplication shows.
//! `d6_profile <bam>...`
use dna_pgxseq::walk;
use dna_seq::{AlignmentFile, SeqKind};
use std::path::Path;

fn main() {
    for p in std::env::args().skip(1) {
        let f = AlignmentFile::open(Path::new(&p), SeqKind::Bam, None).unwrap();
        let mut rr = f.reader().unwrap();
        let (lo, hi) = (42_030_000u32, 42_260_000u32);
        let piece = 1000u32;
        let n = ((hi - lo) / piece) as usize;
        let mut sums = vec![0u64; n];
        let (mut b, mut i) = (vec![], vec![]);
        f.for_each_in(&mut rr, "chr22", lo, hi, &mut |r| {
            if walk(r, &mut b, &mut i).is_some() {
                for x in b.iter() {
                    if x.pos >= lo {
                        let k = ((x.pos - lo) / piece) as usize;
                        if k < n {
                            sums[k] += 1;
                        }
                    }
                }
            }
            true
        })
        .unwrap();
        let mut base: Vec<f64> = (0..90).map(|k| sums[k] as f64 / piece as f64).collect();
        let b0 = dna_pgxseq::median(&mut base);
        let name = Path::new(&p).file_stem().unwrap().to_string_lossy().to_string();
        let row: Vec<String> = (96..132).map(|k| format!("{:.1}", 2.0 * sums[k] as f64 / piece as f64 / b0)).collect();
        println!("{name}\t{}", row.join(" "));
    }
}
