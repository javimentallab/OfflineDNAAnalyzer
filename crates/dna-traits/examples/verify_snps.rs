//! Developer tool: check the SNPs of the embedded tables against 1000 Genomes (GRCh37).
//! Input lines: `rsid <tab> chrom <tab> pos38 <tab> pos37` (either position may be 0).
//! cargo run -p dna-traits --example verify_snps -- <liftover_grch38.sqlite> <thousand_genomes.pt> <list.tsv>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let c = rusqlite::Connection::open(&a[1]).unwrap();
    let lift = dna_db::liftover::Liftover::load(&c).unwrap();
    let mut rows: Vec<(String, u8, u32, u32)> = Vec::new();
    for line in std::fs::read_to_string(&a[3]).unwrap().lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 4 {
            continue;
        }
        let chrom: u8 = f[1].parse().unwrap();
        let p38: u32 = f[2].parse().unwrap_or(0);
        let mut p37: u32 = f[3].parse().unwrap_or(0);
        if p37 == 0 && p38 > 0 {
            p37 = lift.map(chrom, p38).map(|x| x.1).unwrap_or(0);
        }
        rows.push((f[0].to_string(), chrom, p38, p37));
    }
    let mut wanted: Vec<(u8, u32)> = rows.iter().map(|r| (r.1, r.3)).collect();
    wanted.sort();
    wanted.dedup();
    let t = dna_db::postable::Reader::open(std::path::Path::new(&a[2])).unwrap();
    let recs = t.lookup(&wanted).unwrap();
    for (rs, chrom, p38, p37) in &rows {
        let hits: Vec<_> = recs.iter().filter(|r| r.chrom == *chrom && r.pos == *p37).collect();
        if hits.is_empty() {
            println!("{rs}\t{chrom}\t{p38}\t{p37}\t-\t-\t-\t-\t-");
        }
        for r in hits {
            println!(
                "{rs}\t{chrom}\t{p38}\t{p37}\t{}\t{}\tall={:.3}\teur={:.3}\teas={:.3}\tafr={:.3}\trs{}",
                dna_db::postable::code_base(r.reference),
                dna_db::postable::code_base(r.alt),
                r.values[0],
                r.values[4],
                r.values[1],
                r.values[3],
                r.text
            );
        }
    }
}
