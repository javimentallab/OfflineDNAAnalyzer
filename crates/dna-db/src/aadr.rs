//! PROVISIONAL (branch of "Your traits in history"): the Allen Ancient DNA Resource (AADR),
//! 1240K data set. The "Ancient populations" section owns the real importer of this database;
//! this one exists only so the history section can be tried before both branches are joined,
//! and is meant to be replaced by it. `dna-history` reads it through its own trait
//! (`dna_history::ancient::AncientGenomes`), so only that adapter has to change.
//!
//! Files (Harvard Dataverse, doi:10.7910/DVN/FFIDCW): `.anno` (one row per genetic id: date,
//! place, group, assessment), `.ind` (order of the genotype rows), `.snp` (one row per SNP:
//! id, chromosome, genetic and physical GRCh37 position, the two alleles) and `.geno` in the
//! transposed packed format: a 48-byte header `TGENO <people> <snps> …`, then one row per
//! person of ⌈snps/4⌉ bytes, two bits per SNP (high bits first) = copies of the first allele
//! of `.snp` (3 = no data).
//!
//! The import keeps the samples and the SNP index in SQLite and the genotype file as is
//! (`aadr.geno` next to the database): the program only reads the few SNPs it needs.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

pub const HEADER: u64 = 48;

/// File name of the genotypes, next to `aadr.sqlite`.
pub fn geno_path(db: &Path) -> PathBuf {
    db.with_file_name("aadr.geno")
}

fn find(header: &[String], start: &str) -> Option<usize> {
    header.iter().position(|h| h.trim_matches('"').trim().starts_with(start))
}

fn number(s: &str) -> Option<f64> {
    s.trim().trim_matches('"').parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Read the `.geno` header: people and SNPs, and the length of each row.
pub fn geno_shape(path: &Path) -> Result<(u64, u64, u64), ImportError> {
    let mut f = File::open(path)?;
    let mut head = [0u8; HEADER as usize];
    f.read_exact(&mut head)?;
    let text = String::from_utf8_lossy(&head);
    let fields: Vec<&str> = text.trim_end_matches('\0').split_whitespace().collect();
    if fields.first() != Some(&"TGENO") || fields.len() < 3 {
        return Err(ImportError::Format("AADR genotypes (TGENO)"));
    }
    let people: u64 = fields[1].parse().map_err(|_| ImportError::Format("AADR genotypes (TGENO)"))?;
    let snps: u64 = fields[2].parse().map_err(|_| ImportError::Format("AADR genotypes (TGENO)"))?;
    let size = f.metadata()?.len();
    if people == 0 || size < HEADER {
        return Err(ImportError::Format("AADR genotypes (TGENO)"));
    }
    let rlen = (size - HEADER) / people;
    if rlen * 4 < snps || HEADER + rlen * people != size {
        return Err(ImportError::Format("AADR genotypes (TGENO)"));
    }
    Ok((people, snps, rlen))
}

/// Parts in catalogue order: annotation, individuals, SNPs, genotypes.
pub fn import(conn: &mut Connection, parts: &[PathBuf], db_dest: &Path, on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let [anno, ind, snp, geno] = parts else { return Err(ImportError::Format("AADR (four files)")) };
    let (people, snps, _) = geno_shape(geno)?;
    conn.execute_batch(
        "CREATE TABLE sample(idx INTEGER PRIMARY KEY, id TEXT NOT NULL, date_bp REAL, lat REAL, lon REAL, country TEXT, grp TEXT, pass INTEGER NOT NULL);
         CREATE TABLE snp(chrom INTEGER NOT NULL, pos INTEGER NOT NULL, idx INTEGER NOT NULL, a1 TEXT NOT NULL, a2 TEXT NOT NULL);",
    )?;
    // Annotation by genetic id.
    let mut rows = BufReader::new(File::open(anno)?).lines();
    let header: Vec<String> = rows.next().transpose()?.ok_or(ImportError::Format("AADR annotation"))?.split('\t').map(String::from).collect();
    let col = |s: &str| find(&header, s).ok_or(ImportError::Format("AADR annotation"));
    let (c_id, c_date, c_group, c_country, c_lat, c_lon) = (col("Genetic ID")?, col("Date mean in BP")?, col("Group ID")?, col("Political Entity")?, col("Lat")?, col("Long")?);
    let c_pass = header.iter().position(|h| h.trim_matches('"').trim() == "ASSESSMENT");
    let mut annot = std::collections::HashMap::new();
    for line in rows {
        let line = line?;
        let c: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| c.get(i).copied().unwrap_or("");
        let pass = c_pass.map(|i| {
            let a = get(i).to_ascii_uppercase();
            a.contains("PASS") && !a.contains("CRITICAL") && !a.contains("QUESTIONABLE")
        });
        annot.insert(get(c_id).to_string(), (number(get(c_date)), number(get(c_lat)), number(get(c_lon)), get(c_country).to_string(), get(c_group).to_string(), pass.unwrap_or(true)));
    }
    let tx = conn.transaction()?;
    {
        let mut st = tx.prepare("INSERT INTO sample VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)")?;
        let mut n = 0u64;
        for (i, line) in BufReader::new(File::open(ind)?).lines().enumerate() {
            let line = line?;
            let id = line.split_whitespace().next().unwrap_or("").to_string();
            if id.is_empty() {
                continue;
            }
            n += 1;
            match annot.get(&id) {
                Some((date, lat, lon, country, group, pass)) => st.execute(params![i as i64, id, date, lat, lon, country, group, *pass as i32])?,
                None => st.execute(params![i as i64, id, None::<f64>, None::<f64>, None::<f64>, "", "", 0])?,
            };
        }
        if n != people {
            return Err(ImportError::Format("AADR individuals (count differs from the genotypes)"));
        }
        let mut st = tx.prepare("INSERT INTO snp VALUES(?1, ?2, ?3, ?4, ?5)")?;
        let mut k = 0u64;
        for (j, line) in BufReader::new(File::open(snp)?).lines().enumerate() {
            let line = line?;
            let f: Vec<&str> = line.split_whitespace().collect();
            k += 1;
            if j % 100_000 == 0 {
                on_progress(j as u64);
                if cancelled() {
                    return Err(ImportError::Cancelled);
                }
            }
            if f.len() < 6 {
                continue;
            }
            let (Ok(chrom), Ok(pos)) = (f[1].parse::<u8>(), f[3].parse::<u32>()) else { continue };
            if !(1..=22).contains(&chrom) {
                continue;
            }
            st.execute(params![chrom, pos, j as i64, f[4], f[5]])?;
        }
        if k != snps {
            return Err(ImportError::Format("AADR SNPs (count differs from the genotypes)"));
        }
    }
    tx.execute_batch("CREATE INDEX snp_pos ON snp(chrom, pos);")?;
    tx.commit()?;
    // The genotypes stay as downloaded, next to the database.
    let dest = geno_path(db_dest);
    if dest.exists() {
        std::fs::remove_file(&dest)?;
    }
    if std::fs::rename(geno, &dest).is_err() {
        std::fs::copy(geno, &dest)?;
        std::fs::remove_file(geno)?;
    }
    Ok(people)
}

#[derive(Clone, Debug)]
pub struct SampleRow {
    /// Row in the genotype file.
    pub idx: u32,
    pub id: String,
    pub date_bp: Option<f64>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub country: String,
    pub group: String,
    /// Passed the AADR quality assessment.
    pub pass: bool,
}

/// What the AADR says at one SNP: its two alleles and, per row of the genotype file, the
/// copies of the first allele (None = no data).
#[derive(Clone, Debug)]
pub struct SnpCalls {
    pub a1: char,
    pub a2: char,
    pub copies: Vec<Option<u8>>,
}

pub struct Aadr {
    pub samples: Vec<SampleRow>,
    conn: Connection,
    geno: PathBuf,
    rows: u64,
    rlen: u64,
}

impl Aadr {
    /// The installed database, if any.
    pub fn open(store: &crate::Store) -> Option<Aadr> {
        let conn = store.open("aadr").ok().flatten()?;
        let geno = geno_path(&store.db_path("aadr"));
        Self::from_parts(conn, geno).ok()
    }

    pub fn from_parts(conn: Connection, geno: PathBuf) -> Result<Aadr, ImportError> {
        let (rows, _, rlen) = geno_shape(&geno)?;
        let samples = {
            let mut st = conn.prepare("SELECT idx, id, date_bp, lat, lon, country, grp, pass FROM sample ORDER BY idx")?;
            st.query_map([], |r| {
                Ok(SampleRow {
                    idx: r.get(0)?,
                    id: r.get(1)?,
                    date_bp: r.get(2)?,
                    lat: r.get(3)?,
                    lon: r.get(4)?,
                    country: r.get(5)?,
                    group: r.get(6)?,
                    pass: r.get::<_, i32>(7)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
        };
        Ok(Aadr { samples, conn, geno, rows, rlen })
    }

    /// Genotypes at GRCh37 positions (autosomes), for every row of the genotype file.
    pub fn calls(&self, sites: &[(u8, u32)]) -> Result<Vec<Option<SnpCalls>>, ImportError> {
        let mut st = self.conn.prepare("SELECT idx, a1, a2 FROM snp WHERE chrom = ?1 AND pos = ?2 LIMIT 1")?;
        let mut found: Vec<Option<(u64, char, char)>> = Vec::with_capacity(sites.len());
        for &(c, p) in sites {
            let r = st
                .query_row(params![c, p], |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
                .ok()
                .and_then(|(i, a, b)| Some((i, a.chars().next()?, b.chars().next()?)));
            found.push(r);
        }
        let f = File::open(&self.geno)?;
        let mut out: Vec<Option<SnpCalls>> = found.iter().map(|x| x.map(|(_, a1, a2)| SnpCalls { a1, a2, copies: Vec::with_capacity(self.rows as usize) })).collect();
        let mut byte = [0u8; 1];
        for row in 0..self.rows {
            for (k, x) in found.iter().enumerate() {
                let Some((j, _, _)) = x else { continue };
                read_at(&f, &mut byte, HEADER + row * self.rlen + j / 4)?;
                let v = (byte[0] >> (6 - 2 * (j % 4))) & 3;
                out[k].as_mut().unwrap().copies.push((v < 3).then_some(v));
            }
        }
        Ok(out)
    }
}

#[cfg(windows)]
fn read_at(f: &File, buf: &mut [u8], at: u64) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    let n = f.seek_read(buf, at)?;
    if n != buf.len() {
        return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
    }
    Ok(())
}

#[cfg(unix)]
fn read_at(f: &File, buf: &mut [u8], at: u64) -> std::io::Result<()> {
    use std::os::unix::fs::FileExt;
    f.read_exact_at(buf, at)
}

/// Write a small data set in the AADR formats (tests of this crate and of `dna-history`).
/// `people`: id, date BP, lat, lon, country, group, assessment. `snps`: id, chrom, pos, a1, a2.
/// `calls[person][snp]`: copies of a1, 3 = no data.
#[allow(clippy::type_complexity)]
pub fn write_test_set(dir: &Path, people: &[(&str, f64, f64, f64, &str, &str, &str)], snps: &[(&str, u8, u32, char, char)], calls: &[Vec<u8>]) -> std::io::Result<[PathBuf; 4]> {
    use std::io::Write;
    std::fs::create_dir_all(dir)?;
    let p = [dir.join("t.anno"), dir.join("t.ind"), dir.join("t.snp"), dir.join("t.geno")];
    let mut a = File::create(&p[0])?;
    writeln!(a, "Genetic ID\tOther\t\"Date mean in BP in years before 1950 CE\"\tGroup ID\tPolitical Entity\tLatitude\tLongitude\tASSESSMENT")?;
    let mut i = File::create(&p[1])?;
    for (id, bp, lat, lon, country, group, pass) in people {
        writeln!(a, "{id}\t..\t{bp}\t{group}\t{country}\t{lat}\t{lon}\t{pass}")?;
        writeln!(i, "{id} M {group}")?;
    }
    let mut s = File::create(&p[2])?;
    for (id, chrom, pos, a1, a2) in snps {
        writeln!(s, "{id} {chrom} 0.0 {pos} {a1} {a2}")?;
    }
    let rlen = snps.len().div_ceil(4);
    let mut g = File::create(&p[3])?;
    let mut head = format!("TGENO {} {} 0 0", people.len(), snps.len()).into_bytes();
    head.resize(HEADER as usize, 0);
    g.write_all(&head)?;
    for row in calls {
        let mut b = vec![0xFFu8; rlen];
        for (j, &v) in row.iter().enumerate() {
            b[j / 4] &= !(3 << (6 - 2 * (j % 4)));
            b[j / 4] |= v << (6 - 2 * (j % 4));
        }
        g.write_all(&b)?;
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_and_reads_a_small_set() {
        let dir = tempfile::tempdir().unwrap();
        let people = [
            ("A.AG", 7000.0, 43.0, -5.0, "Spain", "Spain_Meso", "PASS"),
            ("B.SG", 3500.0, 41.0, -3.0, "Spain", "Spain_BA", "Questionable"),
            ("C.AG", 0.0, 40.0, -4.0, "Spain", "Spain_modern", "PASS"),
        ];
        let snps = [("rs1", 1, 100, 'A', 'G'), ("rs2", 2, 200, 'C', 'T'), ("rsX", 23, 5, 'A', 'C'), ("rs3", 15, 28365618, 'A', 'G'), ("rs4", 2, 300, 'G', 'A')];
        let calls = [vec![0, 2, 3, 0, 1], vec![2, 3, 1, 2, 0], vec![1, 1, 1, 1, 2]];
        let parts = write_test_set(dir.path(), &people, &snps, &calls).unwrap();
        assert_eq!(geno_shape(&parts[3]).unwrap(), (3, 5, 2));
        let db = dir.path().join("aadr.sqlite");
        let mut conn = Connection::open(&db).unwrap();
        let n = import(&mut conn, &parts, &db, &mut |_| {}, &|| false).unwrap();
        assert_eq!(n, 3);
        drop(conn);
        let a = Aadr::from_parts(Connection::open(&db).unwrap(), geno_path(&db)).unwrap();
        assert_eq!(a.samples.len(), 3);
        assert!(a.samples[0].pass && !a.samples[1].pass);
        assert_eq!(a.samples[0].date_bp, Some(7000.0));
        let c = a.calls(&[(15, 28365618), (9, 1), (2, 300)]).unwrap();
        let first = c[0].as_ref().unwrap();
        assert_eq!((first.a1, first.a2), ('A', 'G'));
        assert_eq!(first.copies, vec![Some(0), Some(2), Some(1)]);
        assert!(c[1].is_none());
        assert_eq!(c[2].as_ref().unwrap().copies, vec![Some(1), Some(0), Some(2)]);
        // The X chromosome is not indexed.
        assert!(a.calls(&[(23, 5)]).unwrap()[0].is_none());
    }
}
