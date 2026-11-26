//! Archaic ancestry sources (Neanderthal and Denisovan section).
//!
//! * Sprime (Browning et al. 2018, Cell): segments of archaic origin found in the 1000
//!   Genomes non-African populations and in Papuans, with every putatively archaic allele
//!   and whether the Altai Neanderthal and Denisovan genomes carry it. One `.tar.gz` per
//!   population, each with one tab-separated file per chromosome.
//! * High-coverage archaic genomes of the MPI for Evolutionary Anthropology (Vindija 33.19,
//!   Denisova 3): one VCF per chromosome with every callable position (tens of GB). Only
//!   the positions where the archaic genome differs from the reference and the stretches
//!   it can call are kept.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

/// Sprime populations, in the order of the catalogue parts. A site's `pops` column is a
/// bit mask over this list.
pub const SPRIME_POPS: [&str; 20] = [
    "CEU", "GBR", "FIN", "IBS", "TSI", "CHB", "CHS", "CDX", "JPT", "KHV", "BEB", "GIH", "ITU", "PJL", "STU", "MXL", "PUR", "CLM", "PEL", "Papuans",
];

/// Match codes of the archaic genomes in the Sprime files.
pub const NOTCOMP: u8 = 0;
pub const MATCH: u8 = 1;
pub const MISMATCH: u8 = 2;

fn match_code(s: &str) -> u8 {
    match s {
        "match" => MATCH,
        "mismatch" => MISMATCH,
        _ => NOTCOMP,
    }
}

/// Files of a `.tar.gz`, in order: name and contents. A tar is 512-byte headers followed
/// by the data padded to 512 bytes; only regular files are returned.
pub fn tar_gz_entries(path: &Path, on_entry: &mut dyn FnMut(&str, &[u8]) -> Result<(), ImportError>) -> Result<(), ImportError> {
    let mut r = flate2::read::MultiGzDecoder::new(std::io::BufReader::with_capacity(1 << 20, std::fs::File::open(path)?));
    let mut header = [0u8; 512];
    let mut seen = false;
    loop {
        if r.read_exact(&mut header).is_err() {
            break;
        }
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let name_end = header[..100].iter().position(|&b| b == 0).unwrap_or(100);
        let name = String::from_utf8_lossy(&header[..name_end]).to_string();
        let size_text = String::from_utf8_lossy(&header[124..136]).trim_matches(|c: char| c == '\0' || c == ' ').to_string();
        let size = u64::from_str_radix(&size_text, 8).map_err(|_| ImportError::Format("tar archive"))? as usize;
        let mut data = vec![0u8; size];
        r.read_exact(&mut data)?;
        let pad = (512 - size % 512) % 512;
        if pad > 0 {
            let mut skip = vec![0u8; pad];
            r.read_exact(&mut skip)?;
        }
        // '0' or NUL = regular file.
        if header[156] == b'0' || header[156] == 0 {
            seen = true;
            on_entry(&name, &data)?;
        }
    }
    if !seen {
        return Err(ImportError::Format("tar archive"));
    }
    Ok(())
}

#[derive(Default)]
struct Segment {
    pop: u8,
    chrom: u8,
    start: u32,
    end: u32,
    sites: u32,
    score: u32,
    n: [u32; 3],
    d: [u32; 3],
}

struct Site {
    reference: String,
    alt: String,
    allele: String,
    nmatch: u8,
    dmatch: u8,
    pops: u32,
    /// Index of the best-scoring segment that holds it.
    segment: usize,
    rsid: Option<i64>,
}

/// Import the Sprime results (one `.tar.gz` per population).
pub fn import_sprime(conn: &mut Connection, parts: &[std::path::PathBuf], on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE segment(id INTEGER PRIMARY KEY, pop TEXT NOT NULL, chrom INTEGER NOT NULL, start INTEGER NOT NULL,
            end INTEGER NOT NULL, sites INTEGER NOT NULL, score INTEGER NOT NULL, nmatch INTEGER NOT NULL, nmismatch INTEGER NOT NULL,
            dmatch INTEGER NOT NULL, dmismatch INTEGER NOT NULL);
         CREATE TABLE site(chrom INTEGER NOT NULL, pos INTEGER NOT NULL, ref TEXT NOT NULL, alt TEXT NOT NULL, allele TEXT NOT NULL,
            nmatch INTEGER NOT NULL, dmatch INTEGER NOT NULL, pops INTEGER NOT NULL, segment INTEGER NOT NULL, rsid INTEGER,
            PRIMARY KEY(chrom, pos, allele)) WITHOUT ROWID;",
    )?;
    let mut segments: Vec<Segment> = Vec::new();
    let mut seg_index: HashMap<(u8, u8, u32), usize> = HashMap::new();
    let mut sites: HashMap<(u8, u32, String), Site> = HashMap::new();
    for (i, part) in parts.iter().enumerate() {
        if cancelled() {
            return Err(ImportError::Cancelled);
        }
        tar_gz_entries(part, &mut |name, data| {
            // `mendeley_data/IBS.chr1.ND_match`
            let file = name.rsplit('/').next().unwrap_or(name);
            if !file.ends_with(".ND_match") {
                return Ok(());
            }
            let pop_name = file.split('.').next().unwrap_or("");
            let Some(pop) = SPRIME_POPS.iter().position(|p| *p == pop_name) else { return Ok(()) };
            let text = std::str::from_utf8(data).map_err(|_| ImportError::Format("Sprime"))?;
            for line in text.lines() {
                let c: Vec<&str> = line.split('\t').collect();
                if c.len() < 10 || c[0] == "CHROM" {
                    continue;
                }
                let (Some(chrom), Ok(pos), Ok(seg), Ok(score)) = (dna_core::Chrom::parse(c[0]), c[1].parse::<u32>(), c[5].parse::<u32>(), c[7].parse::<u32>()) else {
                    continue;
                };
                let chrom = chrom.index();
                let allele = match c[6] {
                    "0" => c[3],
                    "1" => c[4],
                    _ => continue,
                };
                let (nm, dm) = (match_code(c[8]), match_code(c[9]));
                let si = *seg_index.entry((pop as u8, chrom, seg)).or_insert_with(|| {
                    segments.push(Segment { pop: pop as u8, chrom, start: pos, end: pos, score, ..Default::default() });
                    segments.len() - 1
                });
                let s = &mut segments[si];
                s.start = s.start.min(pos);
                s.end = s.end.max(pos);
                s.sites += 1;
                s.n[nm as usize] += 1;
                s.d[dm as usize] += 1;
                let rsid = c[2].strip_prefix("rs").and_then(|x| x.parse::<i64>().ok());
                let site = sites.entry((chrom, pos, allele.to_string())).or_insert_with(|| Site {
                    reference: c[3].to_string(),
                    alt: c[4].to_string(),
                    allele: allele.to_string(),
                    nmatch: nm,
                    dmatch: dm,
                    pops: 0,
                    segment: si,
                    rsid,
                });
                site.pops |= 1 << pop;
                if site.nmatch == NOTCOMP {
                    site.nmatch = nm;
                }
                if site.dmatch == NOTCOMP {
                    site.dmatch = dm;
                }
                if site.rsid.is_none() {
                    site.rsid = rsid;
                }
                if score > segments[site.segment].score {
                    site.segment = si;
                }
            }
            Ok(())
        })?;
        on_progress(i as u64 + 1);
    }
    if sites.is_empty() {
        return Err(ImportError::Format("Sprime"));
    }
    let tx = conn.transaction()?;
    {
        let mut ins = tx.prepare("INSERT INTO segment VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)")?;
        for (i, s) in segments.iter().enumerate() {
            ins.execute(params![
                i as i64,
                SPRIME_POPS[s.pop as usize],
                s.chrom,
                s.start,
                s.end,
                s.sites,
                s.score,
                s.n[MATCH as usize],
                s.n[MISMATCH as usize],
                s.d[MATCH as usize],
                s.d[MISMATCH as usize]
            ])?;
        }
        let mut ins = tx.prepare("INSERT INTO site VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)")?;
        for ((chrom, pos, _), s) in &sites {
            ins.execute(params![chrom, pos, s.reference, s.alt, s.allele, s.nmatch, s.dmatch, s.pops, s.segment as i64, s.rsid])?;
        }
    }
    tx.commit()?;
    Ok(sites.len() as u64)
}

/// Genotype quality below this is not used (the stretch it is in is cut there).
pub const MIN_GQ: f32 = 20.0;

/// Import an archaic genome: one VCF per chromosome with every callable position.
/// Keeps the non-reference single-base genotypes and the callable stretches.
pub fn import_archaic_genome(conn: &mut Connection, parts: &[std::path::PathBuf], on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE variant(chrom INTEGER NOT NULL, pos INTEGER NOT NULL, ref TEXT NOT NULL, alt TEXT NOT NULL, copies INTEGER NOT NULL,
            PRIMARY KEY(chrom, pos)) WITHOUT ROWID;
         CREATE TABLE callable(chrom INTEGER NOT NULL, start INTEGER NOT NULL, end INTEGER NOT NULL, PRIMARY KEY(chrom, start)) WITHOUT ROWID;",
    )?;
    let mut total = 0u64;
    for (i, part) in parts.iter().enumerate() {
        let tx = conn.transaction()?;
        {
            let mut ins_v = tx.prepare("INSERT OR IGNORE INTO variant VALUES(?1,?2,?3,?4,?5)")?;
            let mut ins_c = tx.prepare("INSERT OR IGNORE INTO callable VALUES(?1,?2,?3)")?;
            let mut run: Option<(u8, u32, u32)> = None;
            let mut seen = false;
            let mut err: Option<ImportError> = None;
            let mut lines = 0u64;
            let mut stopped = false;
            crate::bgzf::for_each_line(part, &mut |_| {}, &mut |line| {
                if line.starts_with('#') || line.is_empty() {
                    seen |= line.starts_with("#CHROM");
                    return true;
                }
                lines += 1;
                if lines.is_multiple_of(1_000_000) && cancelled() {
                    stopped = true;
                    return false;
                }
                let mut c = line.splitn(11, '\t');
                let (Some(ch), Some(p), Some(_), Some(r), Some(a), Some(_), Some(_), Some(_), Some(fmt), Some(sample)) =
                    (c.next(), c.next(), c.next(), c.next(), c.next(), c.next(), c.next(), c.next(), c.next(), c.next())
                else {
                    return true;
                };
                let (Some(chrom), Ok(pos)) = (dna_core::Chrom::parse(ch), p.parse::<u32>()) else { return true };
                let chrom = chrom.index();
                let keys: Vec<&str> = fmt.split(':').collect();
                let vals: Vec<&str> = sample.split(':').collect();
                let get = |k: &str| keys.iter().position(|x| *x == k).and_then(|i| vals.get(i).copied());
                let gq: f32 = get("GQ").and_then(|x| x.parse().ok()).unwrap_or(0.0);
                let gt = get("GT").unwrap_or("./.");
                let good = gq >= MIN_GQ && !gt.contains('.') && r.len() == 1;
                // Callable stretches: consecutive good positions.
                let mut flush = |run: &mut Option<(u8, u32, u32)>| -> rusqlite::Result<()> {
                    if let Some((c0, s, e)) = run.take() {
                        ins_c.execute(params![c0, s, e])?;
                    }
                    Ok(())
                };
                if good {
                    match &mut run {
                        Some((c0, _, e)) if *c0 == chrom && *e + 1 == pos => *e = pos,
                        _ => {
                            if let Err(e) = flush(&mut run) {
                                err = Some(e.into());
                                return false;
                            }
                            run = Some((chrom, pos, pos));
                        }
                    }
                } else if let Err(e) = flush(&mut run) {
                    err = Some(e.into());
                    return false;
                }
                if good && a != "." && a.len() == 1 {
                    let copies = match gt {
                        "0/1" | "1/0" | "0|1" | "1|0" => 1,
                        "1/1" | "1|1" => 2,
                        _ => 0,
                    };
                    if copies > 0 {
                        // A position given twice is kept once: count what went in.
                        match ins_v.execute(params![chrom, pos, r, a, copies]) {
                            Ok(n) => total += n as u64,
                            Err(e) => {
                                err = Some(e.into());
                                return false;
                            }
                        }
                    }
                }
                true
            })?;
            if let Some((c0, s, e)) = run.take() {
                ins_c.execute(params![c0, s, e])?;
            }
            if let Some(e) = err {
                return Err(e);
            }
            if stopped {
                return Err(ImportError::Cancelled);
            }
            if !seen {
                return Err(ImportError::Format("archaic genome VCF"));
            }
        }
        tx.commit()?;
        on_progress(i as u64 + 1);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tar_gz(path: &Path, files: &[(&str, &str)]) {
        let mut raw = Vec::new();
        for (name, body) in files {
            let mut h = [0u8; 512];
            h[..name.len()].copy_from_slice(name.as_bytes());
            let size = format!("{:011o}\0", body.len());
            h[124..136].copy_from_slice(size.as_bytes());
            h[156] = b'0';
            raw.extend_from_slice(&h);
            raw.extend_from_slice(body.as_bytes());
            raw.extend(std::iter::repeat_n(0u8, (512 - body.len() % 512) % 512));
        }
        raw.extend(std::iter::repeat_n(0u8, 1024));
        let mut e = flate2::write::GzEncoder::new(std::fs::File::create(path).unwrap(), flate2::Compression::fast());
        e.write_all(&raw).unwrap();
        e.finish().unwrap();
    }

    #[test]
    fn sprime_two_populations() {
        let dir = tempfile::tempdir().unwrap();
        let head = "CHROM\tPOS\tID\tREF\tALT\tSEGMENT\tALLELE\tSCORE\tNMATCH\tDMATCH\n";
        let ibs = format!("{head}3\t100\trs1\tA\tG\t7\t1\t200000\tmatch\tmismatch\n3\t300\trs2\tC\tT\t7\t0\t200000\tnotcomp\tmatch\n");
        let chb = format!("{head}3\t100\trs1\tA\tG\t2\t1\t300000\tmatch\tmismatch\n3\t900\t3_900\tC\tT\t2\t1\t300000\tmismatch\tmismatch\n");
        let a = dir.path().join("a.tar.gz");
        let b = dir.path().join("b.tar.gz");
        tar_gz(&a, &[("mendeley_data/IBS.chr3.ND_match", &ibs)]);
        tar_gz(&b, &[("mendeley_data/CHB.chr3.ND_match", &chb)]);
        let mut c = Connection::open_in_memory().unwrap();
        assert_eq!(import_sprime(&mut c, &[a, b], &mut |_| {}, &|| false).unwrap(), 3);
        let (pops, seg, allele): (u32, i64, String) =
            c.query_row("SELECT pops, segment, allele FROM site WHERE pos=100", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
        assert_eq!(pops, (1 << 3) | (1 << 5), "IBS and CHB");
        assert_eq!(allele, "G");
        let best: String = c.query_row("SELECT pop FROM segment WHERE id=?1", [seg], |r| r.get(0)).unwrap();
        assert_eq!(best, "CHB", "the higher score wins");
        let allele: String = c.query_row("SELECT allele FROM site WHERE pos=300", [], |r| r.get(0)).unwrap();
        assert_eq!(allele, "C", "archaic allele 0 = the reference");
        let (start, end, n): (u32, u32, u32) = c.query_row("SELECT start, end, nmatch FROM segment WHERE pop='IBS'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
        assert_eq!((start, end, n), (100, 300, 1));
    }

    #[test]
    fn archaic_genome_variants_and_callable() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("chr22.vcf.gz");
        let vcf = "##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tX\n\
22\t10\t.\tC\t.\t50\t.\t.\tGT:DP:GQ\t0/0:20:50\n\
22\t11\t.\tA\tG\t50\t.\t.\tGT:DP:GQ\t1/1:20:50\n\
22\t12\t.\tT\tC\t50\t.\t.\tGT:DP:GQ\t0/1:20:5\n\
22\t13\t.\tT\tC\t50\t.\t.\tGT:DP:GQ\t0/1:20:60\n\
22\t13\t.\tT\tA\t50\t.\t.\tGT:DP:GQ\t0/1:20:60\n\
22\t20\t.\tG\t.\t50\t.\t.\tGT:DP:GQ\t0/0:20:60\n";
        let mut e = flate2::write::GzEncoder::new(std::fs::File::create(&p).unwrap(), flate2::Compression::fast());
        e.write_all(vcf.as_bytes()).unwrap();
        e.finish().unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        assert_eq!(import_archaic_genome(&mut c, &[p], &mut |_| {}, &|| false).unwrap(), 2, "low quality site dropped, position 13 counted once");
        let runs: Vec<(u32, u32)> = c.prepare("SELECT start, end FROM callable ORDER BY start").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(|x| x.unwrap()).collect();
        assert_eq!(runs, vec![(10, 11), (13, 13), (20, 20)]);
    }
}
