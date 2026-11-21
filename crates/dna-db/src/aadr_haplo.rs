//! The haplogroups of the ancient people of the Allen Ancient DNA Resource (AADR), for the
//! Haplogroups section: only the annotation file of the 1240K release (`.anno`, 13 MB), the
//! same file and version as the annotation part of the base `aadr`. Whoever only wants the
//! ancient people with their own lineage downloads 13 MB instead of the 7 GB of the whole
//! release, and the two bases do not depend on each other.
//!
//! AADR gives, for every record of an ancient person, the Y haplogroup called automatically
//! on the YFull tree 12.03 in "terminal mutation" notation (`R-L151`, `I-V6473`, or a letter
//! for the top branches: `CT`, `F`), the call made by hand when it differs (often in ISOGG
//! notation), and the mitochondrial haplogroup in PhyloTree Build 17 names (`K1a`,
//! `K1a+195` for K1a plus a mutation of its own) with the coverage of the mitochondria.
//! The names are matched with the trees when the section is analysed, not here: the YFull
//! tree is updated every month.
//!
//! # Table `person` (one row per AADR record of an ancient person, date > 0)
//!
//! `genetic_id` (with the AADR suffix of the data type), `individual_id` (several records may
//! belong to one person), `sex`, `date_bp` (mean date in years before 1950), `date_sd`,
//! `date_text`, `group_id`, `locality`, `country` (as AADR writes it, in English), `lat`,
//! `lon`, `assessment` (AADR quality: `Pass`, `PROVISIONAL_PASS`, `Questionable`,
//! `CRITICAL`…), `snps` (autosomal positions of the 1240K set with data), `y_terminal`,
//! `y_manual`, `mt`, `mt_coverage` (mean coverage of the mitochondria), `mt_match` (match
//! to the consensus, as AADR writes the interval: `[0.988,0.999]`), `publication`, `doi`.
//! Empty texts are `''` (AADR writes `..` and `n/a (female)`, `n/a (<2x)`…); empty numbers,
//! NULL. Records without any haplogroup are left out.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::path::Path;

/// One record as the importer keeps it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub genetic_id: String,
    pub individual_id: String,
    pub sex: String,
    pub date_bp: u32,
    pub date_sd: Option<u32>,
    pub date_text: String,
    pub group_id: String,
    pub locality: String,
    pub country: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub assessment: String,
    pub snps: u32,
    pub y_terminal: String,
    pub y_manual: String,
    pub mt: String,
    pub mt_coverage: Option<f64>,
    pub mt_match: String,
    pub publication: String,
    pub doi: String,
}

/// Columns of the `.anno` file, found by the start of their (long) header names, so a
/// release that adds or moves columns still imports. Only the genetic ID, the date and the
/// group are required.
struct Columns {
    genetic_id: usize,
    individual_id: Option<usize>,
    date_mean: usize,
    date_sd: Option<usize>,
    date_text: Option<usize>,
    group: usize,
    locality: Option<usize>,
    country: Option<usize>,
    lat: Option<usize>,
    lon: Option<usize>,
    snps: Option<usize>,
    sex: Option<usize>,
    assessment: Option<usize>,
    publication: Option<usize>,
    doi: Option<usize>,
    y_terminal: Option<usize>,
    y_manual: Option<usize>,
    mt: Option<usize>,
    mt_coverage: Option<usize>,
    mt_match: Option<usize>,
}

fn columns(header: &str) -> Result<Columns, ImportError> {
    let h: Vec<String> = header.split('\t').map(|x| x.trim().trim_matches('"').split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase()).collect();
    let find = |starts: &str| h.iter().position(|x| x.starts_with(starts));
    let need = |o: Option<usize>| o.ok_or(ImportError::Format("the AADR annotation file"));
    Ok(Columns {
        genetic_id: need(find("genetic id"))?,
        individual_id: find("individual id").or(find("master id")),
        date_mean: need(find("date mean in bp"))?,
        date_sd: find("date standard deviation"),
        date_text: find("full date"),
        group: need(find("group id"))?,
        locality: find("locality"),
        country: find("political entity"),
        lat: find("lat"),
        lon: find("long"),
        // "SNPs hit on autosomal targets (Computed using easystats on 1240k snpset)"; other
        // columns of the same name count other sets.
        snps: h.iter().position(|x| x.starts_with("snps hit on autosomal targets") && x.contains("1240k")).or(find("snps hit on autosomal targets")),
        sex: find("molecular sex"),
        assessment: h.iter().position(|x| x == "assessment"),
        publication: find("publication abbreviation").or(find("publication")),
        doi: find("doi"),
        y_terminal: find("y haplogroup in terminal mutation notation"),
        y_manual: find("y haplogroup manually called"),
        mt: find("mtdna haplogroup"),
        mt_coverage: find("mtdna coverage"),
        mt_match: find("mtdna match to consensus"),
    })
}

/// A field without quotes and spaces; AADR writes `..` for an empty one.
fn field<'a>(f: &[&'a str], i: Option<usize>) -> &'a str {
    match i.and_then(|i| f.get(i)).map(|x| x.trim().trim_matches('"').trim()) {
        Some("..") | None => "",
        Some(x) => x,
    }
}

/// A haplogroup field: `n/a (female)`, `n/a (sex unknown)`, `n/a (<2x)` and their misspelt
/// forms (`n/a..(sex.unknown)`) are empty too.
fn haplogroup<'a>(f: &[&'a str], i: Option<usize>) -> &'a str {
    let v = field(f, i);
    if v.len() >= 3 && v[..3].eq_ignore_ascii_case("n/a") { "" } else { v }
}

fn num<T: std::str::FromStr>(f: &[&str], i: Option<usize>) -> Option<T> {
    field(f, i).replace(',', "").parse().ok()
}

/// The records of ancient people with some haplogroup, from the text of the `.anno` file.
pub fn parse(text: &str) -> Result<Vec<Record>, ImportError> {
    let mut lines = text.lines();
    let cols = columns(lines.next().ok_or(ImportError::Format("the AADR annotation file"))?)?;
    if cols.y_terminal.is_none() && cols.mt.is_none() {
        return Err(ImportError::Format("the AADR annotation file (no haplogroup columns)"));
    }
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let gid = field(&f, Some(cols.genetic_id));
        if gid.is_empty() {
            continue;
        }
        // Present-day people (date 0) and undated records are left out.
        let Some(date_bp) = num::<f64>(&f, Some(cols.date_mean)).filter(|x| *x >= 0.5).map(|x| x.round() as u32) else { continue };
        let r = Record {
            genetic_id: gid.to_string(),
            individual_id: Some(field(&f, cols.individual_id)).filter(|x| !x.is_empty()).unwrap_or(gid).to_string(),
            sex: field(&f, cols.sex).to_string(),
            date_bp,
            date_sd: num::<f64>(&f, cols.date_sd).filter(|x| *x >= 0.0).map(|x| x.round() as u32),
            date_text: field(&f, cols.date_text).to_string(),
            group_id: field(&f, Some(cols.group)).to_string(),
            locality: field(&f, cols.locality).to_string(),
            country: field(&f, cols.country).to_string(),
            lat: num(&f, cols.lat),
            lon: num(&f, cols.lon),
            assessment: field(&f, cols.assessment).to_string(),
            snps: num(&f, cols.snps).unwrap_or(0),
            y_terminal: haplogroup(&f, cols.y_terminal).to_string(),
            y_manual: haplogroup(&f, cols.y_manual).to_string(),
            mt: haplogroup(&f, cols.mt).to_string(),
            mt_coverage: num(&f, cols.mt_coverage),
            mt_match: haplogroup(&f, cols.mt_match).to_string(),
            publication: field(&f, cols.publication).to_string(),
            doi: field(&f, cols.doi).to_string(),
        };
        if r.y_terminal.is_empty() && r.y_manual.is_empty() && r.mt.is_empty() {
            continue;
        }
        out.push(r);
    }
    if out.is_empty() {
        return Err(ImportError::Format("the AADR annotation file (no ancient people with a haplogroup)"));
    }
    Ok(out)
}

/// Import the `.anno` file into the table `person`.
pub fn import(conn: &mut Connection, path: &Path, cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let bytes = std::fs::read(path)?;
    let records = parse(&String::from_utf8_lossy(&bytes))?;
    drop(bytes);
    if cancelled() {
        return Err(ImportError::Cancelled);
    }
    conn.execute_batch(
        "CREATE TABLE person(genetic_id TEXT NOT NULL, individual_id TEXT NOT NULL, sex TEXT NOT NULL, date_bp INTEGER NOT NULL,
            date_sd INTEGER, date_text TEXT NOT NULL, group_id TEXT NOT NULL, locality TEXT NOT NULL, country TEXT NOT NULL,
            lat REAL, lon REAL, assessment TEXT NOT NULL, snps INTEGER NOT NULL, y_terminal TEXT NOT NULL, y_manual TEXT NOT NULL,
            mt TEXT NOT NULL, mt_coverage REAL, mt_match TEXT NOT NULL, publication TEXT NOT NULL, doi TEXT NOT NULL);",
    )?;
    let tx = conn.transaction()?;
    {
        let mut ins = tx.prepare("INSERT INTO person VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)")?;
        for r in &records {
            ins.execute(params![
                r.genetic_id,
                r.individual_id,
                r.sex,
                r.date_bp,
                r.date_sd,
                r.date_text,
                r.group_id,
                r.locality,
                r.country,
                r.lat,
                r.lon,
                r.assessment,
                r.snps,
                r.y_terminal,
                r.y_manual,
                r.mt,
                r.mt_coverage,
                r.mt_match,
                r.publication,
                r.doi
            ])?;
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX person_individual ON person(individual_id);")?;
    Ok(records.len() as u64)
}

/// Every record of the installed base.
pub fn load(conn: &Connection) -> rusqlite::Result<Vec<Record>> {
    let mut st = conn.prepare(
        "SELECT genetic_id, individual_id, sex, date_bp, date_sd, date_text, group_id, locality, country, lat, lon, assessment, snps,
                y_terminal, y_manual, mt, mt_coverage, mt_match, publication, doi FROM person ORDER BY rowid",
    )?;
    let rows = st.query_map([], |r| {
        Ok(Record {
            genetic_id: r.get(0)?,
            individual_id: r.get(1)?,
            sex: r.get(2)?,
            date_bp: r.get(3)?,
            date_sd: r.get(4)?,
            date_text: r.get(5)?,
            group_id: r.get(6)?,
            locality: r.get(7)?,
            country: r.get(8)?,
            lat: r.get(9)?,
            lon: r.get(10)?,
            assessment: r.get(11)?,
            snps: r.get(12)?,
            y_terminal: r.get(13)?,
            y_manual: r.get(14)?,
            mt: r.get(15)?,
            mt_coverage: r.get(16)?,
            mt_match: r.get(17)?,
            publication: r.get(18)?,
            doi: r.get(19)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Header and records shaped like the v66 annotation file (columns cut down, the long
    /// names kept).
    pub const ANNO: &str = "Genetic ID (suffices…)\tPersistent Genetic ID\tIndividual ID\tPublication abbreviation\tdoi for publication of this representation of the data\t\"Date mean in BP in years before 1950 CE [OxCal mu]\"\t\"Date standard deviation in BP\"\tFull Date One of two formats.\tGroup ID\tLocality\tPolitical Entity\tLatitude\tLongitude\tSNPs hit on autosomal targets (Computed using easystats on enhance 2M capture subset) \tSNPs hit on autosomal targets (Computed using easystats on 1240k snpset)\tMolecular Sex\tY haplogroup in terminal mutation notation automatically called based on Y-full 12.03 with the software described in Lazaridis et al. Science 2022\tY haplogroup  in ISOGG notation automatically called based on Yfull 12.03\tY haplogroup manually called if different from automatic\tmtDNA coverage (merged data)\tmtDNA haplogroup if >2x or published\t\"mtDNA match to consensus if >10x (merged data) [estimates…]\"\tASSESSMENT\n\
A1.AG\t1\tA1\tOlaldeScience2019\thttps://doi.org/10.1126/science.aav1444\t3500\t50\t1600-1500 calBCE\tSpain_BA\tLa Bastida\tSpain\t37.9\t-1.5\t900000\t650,000\tM\tR-Z195\tR1b1a1b1a1a2c1\t..\t120.5\tH1\t\"[0.988,0.999]\"\tPass\n\
A1.SG\t2\tA1\tOlaldeScience2019\t..\t3500\t50\t1600-1500 calBCE\tSpain_BA\tLa Bastida\tSpain\t37.9\t-1.5\t..\t40000\tM\tR-DF27\t..\t..\t8\tH1\tn/a (<10x)\tPass\n\
B2.AG\t3\tB2\tX2020\t..\t7200\t..\t5300-5200 calBCE\tGermany_LBK\t..\tGermany\t49\t9\t..\t15000\tF\tn/a (female)\tn/a (female)\tn/a (female)\t1.5\tK1a+195\tn/a (<10x)\tQuestionable\n\
C3.AG\t4\tC3\tX2020\t..\t0\t0\tpresent\tIBS\t..\tSpain\t40\t-3\t..\t1000000\tM\tR-M269\t..\t..\t..\tH\t..\tPass\n\
D4.AG\t5\tD4\tX2020\t..\t4000\t..\t..\tItaly_BA\t..\tItaly\t..\t..\t..\t3000\tU\tn/a..(sex.unknown)\tn/a (sex unknown)\tn/a (sex unknown)\t..\tn/a (<2x)\t..\tPass\n\
E5.AG\t6\tE5\tX2020\t..\t2000\t..\t..\tItaly_IA\t..\tItaly\t42\t12\t..\t50000\tM\tP-P226\t..\tR1a1a1a1d~\t..\t..\t..\tPROVISIONAL_PASS\n";

    #[test]
    fn parses_the_haplogroup_columns() {
        let r = parse(ANNO).unwrap();
        // The present-day person and the one without any haplogroup are left out.
        assert_eq!(r.iter().map(|x| x.genetic_id.as_str()).collect::<Vec<_>>(), ["A1.AG", "A1.SG", "B2.AG", "E5.AG"]);
        let a = &r[0];
        assert_eq!((a.individual_id.as_str(), a.date_bp, a.date_sd, a.snps), ("A1", 3500, Some(50), 650_000));
        assert_eq!((a.y_terminal.as_str(), a.y_manual.as_str(), a.mt.as_str()), ("R-Z195", "", "H1"));
        assert_eq!((a.mt_coverage, a.mt_match.as_str(), a.assessment.as_str()), (Some(120.5), "[0.988,0.999]", "Pass"));
        assert_eq!(a.doi, "https://doi.org/10.1126/science.aav1444");
        assert_eq!(r[1].mt_match, "", "n/a (<10x) is empty");
        let b = &r[2];
        assert_eq!((b.y_terminal.as_str(), b.mt.as_str(), b.mt_coverage), ("", "K1a+195", Some(1.5)));
        assert_eq!(b.date_sd, None);
        assert_eq!((r[3].y_terminal.as_str(), r[3].y_manual.as_str(), r[3].lat), ("P-P226", "R1a1a1a1d~", Some(42.0)));
    }

    #[test]
    fn imports_into_a_table() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::Store::new(dir.path().join("data")).unwrap();
        let p = dir.path().join("x.anno");
        std::fs::write(&p, ANNO).unwrap();
        let src = crate::catalog::source("aadr_haplogroups").unwrap();
        let info = crate::import::import(&store, src, &[p.clone()], "v66.p1", &mut |_| {}, &|| false).unwrap();
        assert_eq!(info.rows, 4);
        let c = store.open("aadr_haplogroups").unwrap().unwrap();
        let all = load(&c).unwrap();
        assert_eq!(all, parse(ANNO).unwrap());
        assert!(!p.exists(), "the download is removed once imported");
    }

    #[test]
    fn rejects_other_files() {
        assert!(parse("Genetic ID\tGroup ID\nA\tB\n").is_err());
        assert!(parse("").is_err());
    }
}
