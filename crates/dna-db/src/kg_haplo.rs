//! Haplogroups of the present-day people of 1000 Genomes (`kg_haplogroups`). The program no
//! longer uses them (the 1000 Genomes tab of Haplogroups was removed): only the test bench
//! reads them, as the truth for the mitochondria and the Y of those people
//! (`catalog::DEV_SOURCES`).
//!
//! - Y chromosome: the calls of Poznik et al. 2016 (Nature Genetics 48:593), one per man, with
//!   the most derived SNP observed. They are placed on the YFull tree by that SNP when they are
//!   read, so a newer YFull tree places them again without downloading anything.
//! - Mitochondria: the 2,534 full sequences revised by Rodriguez-Flores and Cerezo (2016),
//!   aligned on the rCRS. Only their differences from the rCRS are kept; the test bench
//!   classifies them with the program's PhyloTree classifier.
//! - The population of each person: the 1000 Genomes sample list (the same file the PGS
//!   Catalog base uses). People outside it (relatives left out of phase 3) are dropped.

use crate::catalog::{Importer, Kind, Source, VersionProbe};
use crate::import::{record, remove_downloads, replace_file, ImportError};
use crate::store::{Installed, Store};
use flate2::read::MultiGzDecoder;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

/// Y calls, mitochondrial sequences, the rCRS they are aligned on and the sample list. In
/// this order (`import`).
pub const PARTS: &[&str] = &[
    "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/supporting/chrY/1000Y.sample_level_haplogroup_calls.ver5.txt",
    "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/supporting/MT/chrMT_sequences_2534.20160505.fasta.gz",
    "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/supporting/MT/rCRS.fasta.gz",
    "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/integrated_call_samples_v3.20130502.ALL.panel",
];

pub const SOURCE: Source = Source {
    id: "kg_haplogroups",
    kind: Kind::Populations,
    used_in: &[],
    later_in: &[],
    name: "1000 Genomes haplogroups (present-day people)",
    publisher: "International Genome Sample Resource (Poznik et al. 2016; Rodriguez-Flores and Cerezo 2016)",
    url: PARTS[0],
    md5_url: None,
    homepage: "https://www.internationalgenome.org/",
    licence: "Free use, no restrictions",
    licence_note: None,
    approx_download_mb: 3,
    approx_disk_mb: 1,
    importer: Importer::KgHaplogroups,
    probe: VersionProbe::LastModified,
    required: false,
    build: None,
    language: None,
    parts: PARTS,
};

/// Length of the rCRS and of every aligned sequence.
pub const MT_LEN: usize = 16_569;

/// One line of the Y calls: sample, population, most derived SNP (`R1b-DF27` gives `DF27`),
/// high-level haplogroup (`R1b`) and the ISOGG 2014 name (`R1b1a2a1a2c1`).
pub fn parse_y_line(line: &str) -> Option<(String, String, String, String, String)> {
    let f: Vec<&str> = line.split_whitespace().collect();
    if f.len() < 6 || f[4] != "|" {
        return None;
    }
    let (_, snp) = f[2].split_once('-')?;
    if snp.is_empty() {
        return None;
    }
    Some((f[0].into(), f[1].into(), snp.into(), f[3].into(), f[5].into()))
}

/// The sequences of a FASTA file (several lines each), by name.
pub fn read_fasta(r: impl BufRead) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for line in r.lines() {
        let line = line?;
        let t = line.trim_end();
        if let Some(name) = t.strip_prefix('>') {
            out.push((name.split_whitespace().next().unwrap_or("").to_string(), Vec::with_capacity(MT_LEN)));
        } else if let Some(last) = out.last_mut() {
            last.1.extend_from_slice(t.as_bytes());
        }
    }
    Ok(out)
}

/// Differences of an aligned sequence from the rCRS: `73G 263G 523- 3107N`, where `-` is a
/// deletion and `N` a position that cannot be read (lower case, ambiguity codes).
pub fn mt_diffs(seq: &[u8], rcrs: &[u8]) -> String {
    let mut out = String::new();
    for (i, (&c, &r)) in seq.iter().zip(rcrs).enumerate() {
        let d = match c {
            b'A' | b'C' | b'G' | b'T' if c != r => c as char,
            b'A' | b'C' | b'G' | b'T' => continue,
            b'-' => '-',
            _ => 'N',
        };
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&(i + 1).to_string());
        out.push(d);
    }
    out
}

/// The differences written by `mt_diffs`, as (position, letter).
pub fn parse_diffs(s: &str) -> impl Iterator<Item = (u32, u8)> + '_ {
    s.split_whitespace().filter_map(|t| {
        let (num, letter) = t.split_at(t.len().checked_sub(1)?);
        Some((num.parse().ok()?, *letter.as_bytes().first()?))
    })
}

fn gz_reader(p: &Path) -> std::io::Result<BufReader<Box<dyn Read>>> {
    let mut head = [0u8; 2];
    let n = File::open(p)?.read(&mut head)?;
    let f = File::open(p)?;
    let r: Box<dyn Read> = if n == 2 && head == [0x1f, 0x8b] { Box::new(MultiGzDecoder::new(f)) } else { Box::new(f) };
    Ok(BufReader::with_capacity(1 << 20, r))
}

/// Build the base from the four downloaded parts (see `PARTS`).
pub fn import(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    if downloaded.len() != PARTS.len() {
        return Err(ImportError::Format("the 1000 Genomes haplogroup files"));
    }
    let final_path = store.db_path(s.id);
    let tmp = final_path.with_extension("sqlite.tmp");
    if tmp.exists() {
        std::fs::remove_file(&tmp)?;
    }
    let rows = match build(&tmp, downloaded, version, on_progress, cancelled) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    };
    replace_file(&tmp, &final_path)?;
    let info = record(store, s, version, std::fs::metadata(&final_path)?.len(), rows)?;
    remove_downloads(downloaded);
    Ok(info)
}

/// Population, super-population and sex of each sample.
type People = HashMap<String, (String, String, String)>;

/// The sample list: sample, population, super-population, sex. A sample listed twice keeps
/// its first line (the table has one row per sample).
fn read_people(r: impl BufRead) -> std::io::Result<(People, Vec<String>)> {
    let mut people: People = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for line in r.lines() {
        let line = line?;
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 3 || f[0] == "sample" || f[0].is_empty() || people.contains_key(f[0]) {
            continue;
        }
        order.push(f[0].to_string());
        people.insert(f[0].to_string(), (f[1].to_string(), f[2].to_string(), f.get(3).copied().unwrap_or("").to_string()));
    }
    Ok((people, order))
}

fn build(tmp: &Path, parts: &[PathBuf], version: &str, on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let (people, order) = read_people(gz_reader(&parts[3])?)?;
    if people.len() < 1000 {
        return Err(ImportError::Format("the 1000 Genomes sample list"));
    }
    let rcrs = read_fasta(gz_reader(&parts[2])?)?.into_iter().next().map(|(_, s)| s).unwrap_or_default();
    if rcrs.len() != MT_LEN {
        return Err(ImportError::Format("the rCRS"));
    }

    let mut conn = Connection::open(tmp)?;
    conn.execute_batch(
        "PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;
         CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
         CREATE TABLE person(sample TEXT PRIMARY KEY, pop TEXT NOT NULL, super_pop TEXT NOT NULL, sex TEXT NOT NULL);
         CREATE TABLE y_call(sample TEXT PRIMARY KEY, snp TEXT NOT NULL, major TEXT NOT NULL, isogg TEXT NOT NULL);
         CREATE TABLE mt_seq(sample TEXT PRIMARY KEY, diffs TEXT NOT NULL);",
    )?;
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    {
        let mut ins = tx.prepare("INSERT INTO person VALUES(?1, ?2, ?3, ?4)")?;
        for sm in &order {
            let (p, sp, sex) = &people[sm];
            ins.execute(params![sm, p, sp, sex])?;
        }
        let mut ins = tx.prepare("INSERT OR IGNORE INTO y_call VALUES(?1, ?2, ?3, ?4)")?;
        let mut y = 0u64;
        for line in gz_reader(&parts[0])?.lines() {
            let line = line?;
            let Some((sm, _pop, snp, major, isogg)) = parse_y_line(&line) else { continue };
            if people.contains_key(&sm) {
                y += ins.execute(params![sm, snp, major, isogg])? as u64;
            }
        }
        if y < 500 {
            return Err(ImportError::Format("the 1000 Genomes Y-chromosome calls"));
        }
        rows += y;
        on_progress(rows);
        let mut ins = tx.prepare("INSERT OR IGNORE INTO mt_seq VALUES(?1, ?2)")?;
        let mut mt = 0u64;
        for (name, seq) in read_fasta(gz_reader(&parts[1])?)? {
            if seq.len() != MT_LEN || !people.contains_key(&name) {
                continue;
            }
            mt += ins.execute(params![name, mt_diffs(&seq, &rcrs)])? as u64;
            if mt.is_multiple_of(250) {
                on_progress(rows + mt);
                if cancelled() {
                    return Err(ImportError::Cancelled);
                }
            }
        }
        if mt < 1000 {
            return Err(ImportError::Format("the 1000 Genomes mitochondrial sequences"));
        }
        rows += mt;
        tx.execute(
            "INSERT INTO meta VALUES('source', 'kg_haplogroups'), ('version', ?1), ('rcrs', ?2)",
            params![version, String::from_utf8_lossy(&rcrs).into_owned()],
        )?;
    }
    tx.commit()?;
    conn.execute_batch("ANALYZE;")?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_listed_twice_is_kept_once() {
        let text = "sample\tpop\tsuper_pop\tgender\nHG1\tGBR\tEUR\tmale\nHG2\tYRI\tAFR\tfemale\nHG1\tIBS\tEUR\tmale\n";
        let (people, order) = read_people(text.as_bytes()).unwrap();
        assert_eq!(order, vec!["HG1", "HG2"]);
        assert_eq!(people["HG1"].0, "GBR");
    }

    #[test]
    fn y_lines() {
        assert_eq!(
            parse_y_line("HG02982 GWD A0-L1073       A0     | A0a1"),
            Some(("HG02982".into(), "GWD".into(), "L1073".into(), "A0".into(), "A0a1".into()))
        );
        assert_eq!(parse_y_line("sample pop"), None);
    }

    #[test]
    fn differences_from_the_rcrs() {
        let r = b"ACGTNACGT";
        let s = b"ACGAN-cGM";
        let d = mt_diffs(s, r);
        assert_eq!(d, "4A 5N 6- 7N 9N");
        let back: Vec<(u32, u8)> = parse_diffs(&d).collect();
        assert_eq!(back, vec![(4, b'A'), (5, b'N'), (6, b'-'), (7, b'N'), (9, b'N')]);
        // A position that cannot be read stays unread, even where the rCRS has its `N` (3107).
        assert_eq!(mt_diffs(b"N", b"N"), "1N");
    }

    #[test]
    fn fasta_several_lines() {
        let f = ">a x\nAC\nGT\n>b\nTT\n";
        let v = read_fasta(f.as_bytes()).unwrap();
        assert_eq!(v, vec![("a".to_string(), b"ACGT".to_vec()), ("b".to_string(), b"TT".to_vec())]);
    }

    #[test]
    fn imports_small_files() {
        use flate2::{write::GzEncoder, Compression};
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let gz = |name: &str, text: &str| {
            let p = dir.path().join(name);
            let mut e = GzEncoder::new(File::create(&p).unwrap(), Compression::fast());
            e.write_all(text.as_bytes()).unwrap();
            e.finish().unwrap();
            p
        };
        let rcrs: String = "ACGT".repeat(MT_LEN / 4) + "A";
        let mut other = rcrs.clone().into_bytes();
        other[72] = b'G';
        let mut panel = String::from("sample\tpop\tsuper_pop\tgender\t\t\n");
        let mut ycalls = String::new();
        let mut fasta = String::new();
        for i in 0..1200 {
            let pop = if i % 2 == 0 { "GBR" } else { "YRI" };
            panel.push_str(&format!("S{i}\t{pop}\tX\t{}\n", if i % 3 == 0 { "female" } else { "male" }));
            if i % 3 != 0 {
                ycalls.push_str(&format!("S{i} {pop} R1b-M269       R1b    | R1b1a2\n"));
            }
            fasta.push_str(&format!(">S{i}\n{}\n", String::from_utf8_lossy(if i % 2 == 0 { &other } else { rcrs.as_bytes() })));
        }
        ycalls.push_str("NOT_IN_PANEL YRI E1b-P252 E1b | E1b1a\n");
        let ypath = dir.path().join("y.txt");
        std::fs::write(&ypath, ycalls).unwrap();
        let parts = vec![ypath, gz("mt.fa.gz", &fasta), gz("rcrs.fa.gz", &format!(">rCRS\n{rcrs}\n")), {
            let p = dir.path().join("panel.txt");
            std::fs::write(&p, panel).unwrap();
            p
        }];
        let info = import(&store, &SOURCE, &parts, "2016-01-14", &mut |_| {}, &|| false).unwrap();
        assert_eq!(info.rows, 800 + 1200);
        let c = store.open("kg_haplogroups").unwrap().unwrap();
        let d: String = c.query_row("SELECT diffs FROM mt_seq WHERE sample='S0'", [], |r| r.get(0)).unwrap();
        assert_eq!(d, "73G");
        let n: i64 = c.query_row("SELECT count(*) FROM y_call WHERE snp='M269'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 800);
    }
}
