//! Development tool: cuts a region out of a public BAM or CRAM on the web (with its index,
//! by HTTP ranges through `curl`) and writes it as a small local BAM (and CRAM, when a
//! reference is given) with its index, to test the genotyper on real reads.
//!
//! `fetch_region <url of .bam/.cram> <out prefix> <region, e.g. chr1:1000000-2500000> [more regions…] [--ref ref.fa]`
//!
//! The regions are written in the order given (they must be in the file's order).

use noodles_bam as bam;
use noodles_cram as cram;
use noodles_fasta as fasta;
use noodles_sam as sam;
use sam::alignment::io::Write as _;
use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};
use std::process::Command;

const BLOCK: u64 = 1 << 20;

/// A web file read by ranges of 1 MB, kept in memory once fetched.
struct HttpFile {
    url: String,
    len: u64,
    pos: u64,
    cache: HashMap<u64, Vec<u8>>,
    fetched: u64,
}

impl HttpFile {
    fn open(url: &str) -> HttpFile {
        let out = Command::new("curl").args(["-sI", "-m", "60", url]).output().expect("curl");
        let head = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
        let len = head
            .lines()
            .filter_map(|l| l.strip_prefix("content-length:"))
            .next_back()
            .and_then(|v| v.trim().parse().ok())
            .expect("content-length");
        HttpFile { url: url.into(), len, pos: 0, cache: HashMap::new(), fetched: 0 }
    }

    fn block(&mut self, b: u64) -> io::Result<&Vec<u8>> {
        if !self.cache.contains_key(&b) {
            let start = b * BLOCK;
            let end = (start + BLOCK).min(self.len) - 1;
            let mut tries = 0;
            let data = loop {
                let out = Command::new("curl").args(["-s", "-m", "120", "-r", &format!("{start}-{end}"), &self.url]).output()?;
                if out.stdout.len() as u64 == end - start + 1 {
                    break out.stdout;
                }
                tries += 1;
                if tries > 4 {
                    return Err(io::Error::other(format!("short read at {start}")));
                }
            };
            self.fetched += data.len() as u64;
            self.cache.insert(b, data);
        }
        Ok(&self.cache[&b])
    }
}

impl Read for HttpFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len {
            return Ok(0);
        }
        let b = self.pos / BLOCK;
        let off = (self.pos % BLOCK) as usize;
        let data = self.block(b)?;
        let n = buf.len().min(data.len() - off);
        buf[..n].copy_from_slice(&data[off..off + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for HttpFile {
    fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
        self.pos = match p {
            SeekFrom::Start(x) => x,
            SeekFrom::End(x) => (self.len as i64 + x) as u64,
            SeekFrom::Current(x) => (self.pos as i64 + x) as u64,
        };
        Ok(self.pos)
    }
}

/// The regions are written in order: the cut file is sorted by position even when the source
/// header says otherwise (some aligners write `SO:unsorted`), and indexing needs it said.
fn coordinate_sorted(mut header: sam::Header) -> sam::Header {
    use sam::header::record::value::map::header::tag;
    if let Some(h) = header.header_mut() {
        h.other_fields_mut().insert(tag::SORT_ORDER, "coordinate".into());
    }
    header
}

fn fetch_all(url: &str) -> Vec<u8> {
    let want = HttpFile::open(url).len as usize;
    for _ in 0..8 {
        let out = Command::new("curl").args(["-s", "-m", "300", "--retry", "3", url]).output().expect("curl").stdout;
        if out.len() == want {
            return out;
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    panic!("could not fetch {url}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let url = &args[0];
    let out = std::path::PathBuf::from(&args[1]);
    let mut regions = Vec::new();
    let mut reference: Option<String> = None;
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--ref" {
            reference = Some(args[i + 1].clone());
            i += 2;
        } else {
            regions.push(args[i].parse::<noodles_core::Region>().expect("region"));
            i += 1;
        }
    }
    let t0 = std::time::Instant::now();
    let bam_out = out.with_extension("bam");
    if url.ends_with(".cram") {
        let crai = cram::crai::io::Reader::new(&fetch_all(&format!("{url}.crai"))[..]).read_index().expect("crai");
        let repo = match &reference {
            Some(r) => fasta::Repository::new(fasta::repository::adapters::IndexedReader::new(
                fasta::io::indexed_reader::Builder::default().build_from_path(r).expect("reference with .fai"),
            )),
            None => fasta::Repository::default(),
        };
        let mut r = cram::io::reader::Builder::default().set_reference_sequence_repository(repo.clone()).build_from_reader(HttpFile::open(url));
        let header = coordinate_sorted(r.read_header().expect("header"));
        let mut w = bam::io::Writer::new(std::fs::File::create(&bam_out).unwrap());
        w.write_header(&header).unwrap();
        let cram_out = out.with_extension("cram");
        let mut cw = cram::io::writer::Builder::default().set_reference_sequence_repository(repo.clone()).build_from_path(&cram_out).unwrap();
        cw.write_header(&header).unwrap();
        let mut n = 0u64;
        for region in &regions {
            let q = r.query(&header, &crai, region).expect("query");
            for rec in q.records() {
                let rec = rec.expect("record");
                w.write_alignment_record(&header, &rec).unwrap();
                cw.write_alignment_record(&header, &rec).unwrap();
                n += 1;
            }
            eprintln!("{region}: {n} reads so far, {:.1} MB fetched", r.get_ref().fetched as f64 / 1e6);
        }
        w.try_finish().unwrap();
        drop(w);
        let bam::Index::Bai(ix) = bam::fs::index(&bam_out).expect("index") else { panic!() };
        bam::bai::fs::write(bam_out.with_added_extension("bai"), &ix).unwrap();
        cw.try_finish(&header).unwrap();
        drop(cw);
        // The CRAM copy is only a test file: a failure to index it must not lose the BAM.
        let _ = std::panic::catch_unwind(|| {
            let ix = cram::fs::index(&cram_out).expect("crai");
            cram::crai::fs::write(cram_out.with_added_extension("crai"), &ix).unwrap();
        });
    } else {
        let bai = bam::bai::io::Reader::new(&fetch_all(&format!("{url}.bai"))[..]).read_index().expect("bai");
        let mut r = bam::io::Reader::new(HttpFile::open(url));
        let header = coordinate_sorted(r.read_header().expect("header"));
        let mut w = bam::io::Writer::new(std::fs::File::create(&bam_out).unwrap());
        w.write_header(&header).unwrap();
        let mut n = 0u64;
        for region in &regions {
            let q = r.query(&header, &bai, region).expect("query");
            for rec in q.records() {
                let rec = rec.expect("record");
                w.write_alignment_record(&header, &rec).unwrap();
                n += 1;
            }
            eprintln!("{region}: {n} reads so far, {:.1} MB fetched", r.get_ref().get_ref().fetched as f64 / 1e6);
        }
        w.try_finish().unwrap();
    }
    if !bam_out.with_added_extension("bai").exists() {
        let bam::Index::Bai(ix) = bam::fs::index(&bam_out).expect("index") else { panic!() };
        bam::bai::fs::write(bam_out.with_added_extension("bai"), &ix).unwrap();
    }
    eprintln!("done in {:.0} s", t0.elapsed().as_secs_f64());
}
