//! Checks the mitochondrial alignment on the 2,534 sequences of 1000 Genomes (Rodriguez-Flores
//! and Cerezo 2016), which come already aligned on the rCRS: each one is taken without its
//! gaps, aligned again here, and its substitutions and deletions compared with theirs.
//!
//! `cargo run --release -p dna-seq --example mt_check -- chrMT_sequences_2534.20160505.fasta.gz`

use dna_seq::mtfasta;
use std::collections::BTreeSet;
use std::io::BufRead;

fn main() {
    let path = std::env::args().nth(1).expect("FASTA path");
    let r = std::io::BufReader::new(flate2::read::MultiGzDecoder::new(std::fs::File::open(path).unwrap()));
    let rcrs = dna_seq::rcrs::RCRS.as_bytes();
    let mut seqs: Vec<(String, Vec<u8>)> = Vec::new();
    for line in r.lines() {
        let line = line.unwrap();
        if let Some(n) = line.strip_prefix('>') {
            seqs.push((n.trim().to_string(), Vec::new()));
        } else if let Some(l) = seqs.last_mut() {
            l.1.extend(line.trim().bytes().map(|b| b.to_ascii_uppercase()));
        }
    }
    let t0 = std::time::Instant::now();
    let (mut same, mut total) = (0, 0);
    let (mut subs_theirs, mut subs_found, mut subs_extra) = (0usize, 0usize, 0usize);
    let (mut del_theirs, mut del_found) = (0usize, 0usize);
    let mut shown = 0;
    for (name, aligned) in &seqs {
        total += 1;
        let theirs_sub: BTreeSet<String> = aligned
            .iter()
            .zip(rcrs)
            .enumerate()
            .filter(|(_, (c, r))| matches!(c, b'A' | b'C' | b'G' | b'T') && c != r && **r != b'N')
            .map(|(i, (c, _))| format!("{}{}", i + 1, *c as char))
            .collect();
        let theirs_del: BTreeSet<String> = aligned.iter().enumerate().filter(|(i, c)| **c == b'-' && *i != 3106).map(|(i, _)| format!("{}d", i + 1)).collect();
        let raw: Vec<u8> = aligned.iter().copied().filter(|&c| c != b'-').collect();
        let (_, sum) = match mtfasta::to_variants(name.clone(), &raw) {
            Ok(x) => x,
            Err(e) => {
                println!("{name}: {e}");
                continue;
            }
        };
        let mine_sub: BTreeSet<String> = sum.differences.iter().filter(|d| !d.contains('.') && !d.ends_with('d')).cloned().collect();
        let mine_del: BTreeSet<String> = sum.differences.iter().filter(|d| d.ends_with('d')).cloned().collect();
        subs_theirs += theirs_sub.len();
        subs_found += theirs_sub.intersection(&mine_sub).count();
        subs_extra += mine_sub.difference(&theirs_sub).count();
        del_theirs += theirs_del.len();
        del_found += theirs_del.intersection(&mine_del).count();
        if theirs_sub == mine_sub && theirs_del == mine_del {
            same += 1;
        } else if shown < 12 {
            shown += 1;
            let a: Vec<_> = theirs_sub.symmetric_difference(&mine_sub).collect();
            let b: Vec<_> = theirs_del.symmetric_difference(&mine_del).collect();
            println!("{name}: substitutions differing {a:?}, deletions differing {b:?}, insertions {:?}", sum.differences.iter().filter(|d| d.contains('.')).collect::<Vec<_>>());
        }
    }
    println!(
        "{same}/{total} identical; substitutions {subs_found}/{subs_theirs} found, {subs_extra} extra; deletions {del_found}/{del_theirs}; {:.1} s",
        t0.elapsed().as_secs_f64()
    );
}
