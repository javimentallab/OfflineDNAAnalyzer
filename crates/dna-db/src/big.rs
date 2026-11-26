//! Importers for the very large sources. Each keeps only what the analyses use and
//! writes a compact positional table (see `postable`).

use crate::bgzf::for_each_line;
use crate::import::ImportError;
use crate::postable::{base_code, Writer};
use dna_core::Chrom;
use std::path::Path;

/// Population columns kept from 1000 Genomes: all, East Asia, Americas, Africa, Europe, South Asia.
pub const KG_POPS: [&str; 6] = ["AF", "EAS_AF", "AMR_AF", "AFR_AF", "EUR_AF", "SAS_AF"];
/// Population columns kept from gnomAD exomes.
pub const GNOMAD_POPS: [&str; 8] = ["AF", "AF_afr", "AF_amr", "AF_asj", "AF_eas", "AF_fin", "AF_nfe", "AF_sas"];

/// Variants rarer than this are not kept from 1000 Genomes (2,504 people: below this a
/// frequency means little). Absent means "rare".
const KG_MIN_AF: f64 = 0.0005;
/// CADD PHRED threshold: 20 = the 1 % most damaging of all possible changes.
pub const CADD_MIN_PHRED: f32 = 20.0;

type Progress<'a> = &'a mut dyn FnMut(u64);
type Cancel<'a> = &'a dyn Fn() -> bool;

fn info_get<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    info.split(';').find_map(|f| f.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
}

/// Read every line of `src`. Comment and empty lines only go to `header`, which says
/// whether one of them is the line that proves the format (`what`); every data line goes to
/// `row`. Cancellation is checked every `every` data lines, and the first error of `row`
/// stops the reading.
fn scan(
    src: &Path,
    progress: Progress,
    cancel: Cancel,
    every: u64,
    what: &'static str,
    header: impl Fn(&str) -> bool,
    mut row: impl FnMut(&str) -> std::io::Result<()>,
) -> Result<(), ImportError> {
    let mut seen = false;
    let mut err: Option<std::io::Error> = None;
    let mut n = 0u64;
    let mut stopped = false;
    for_each_line(src, progress, &mut |line| {
        if line.starts_with('#') || line.is_empty() {
            seen |= header(line);
            return true;
        }
        n += 1;
        if n.is_multiple_of(every) && cancel() {
            stopped = true;
            return false;
        }
        if let Err(e) = row(line) {
            err = Some(e);
            return false;
        }
        true
    })?;
    if let Some(e) = err {
        return Err(e.into());
    }
    if stopped {
        return Err(ImportError::Cancelled);
    }
    if seen { Ok(()) } else { Err(ImportError::Format(what)) }
}

/// 1000 Genomes phase 3 sites VCF: single-base changes with frequency per continent, and
/// the rsid (used to place files on other builds).
pub fn thousand_genomes(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, KG_POPS.len(), 10)?;
    scan(src, progress, cancel, 1_000_000, "1000 Genomes", |l| l.starts_with("#CHROM"), |line| {
        let c: Vec<&str> = line.splitn(9, '\t').collect();
        if c.len() < 8 || c[6] != "PASS" {
            return Ok(());
        }
        let (Some(chrom), Ok(pos), Some(r)) = (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[3])) else { return Ok(()) };
        let rsid = c[2].strip_prefix("rs").unwrap_or("");
        let pops: Vec<Vec<f64>> = KG_POPS
            .iter()
            .map(|k| info_get(c[7], k).unwrap_or("").split(',').map(|x| x.parse().unwrap_or(f64::NAN)).collect())
            .collect();
        for (i, alt) in c[4].split(',').enumerate() {
            let Some(a) = base_code(alt) else { continue };
            let af = pops[0].get(i).copied().unwrap_or(0.0);
            // Written this way so that a missing frequency (NaN) is left out too.
            #[allow(clippy::neg_cmp_op_on_partial_ord)]
            if !(af >= KG_MIN_AF) {
                continue;
            }
            let vals: Vec<f32> = pops.iter().map(|p| p.get(i).copied().unwrap_or(f64::NAN) as f32).collect();
            w.push(chrom.index(), pos, r, a, &vals, rsid)?;
        }
        Ok(())
    })?;
    Ok(w.finish()?)
}

/// gnomAD exomes sites VCF: single-base changes that pass the filters, with frequency
/// overall and per population.
pub fn gnomad_exomes(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, GNOMAD_POPS.len(), 10)?;
    scan(src, progress, cancel, 1_000_000, "gnomAD", |l| l.starts_with("#CHROM"), |line| {
        let c: Vec<&str> = line.splitn(9, '\t').collect();
        if c.len() < 8 || c[6] != "PASS" {
            return Ok(());
        }
        let (Some(chrom), Ok(pos), Some(r), Some(a)) = (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[3]), base_code(c[4])) else {
            return Ok(());
        };
        // The INFO field is long (annotations); stop reading it once every value is found.
        let mut vals = [f32::NAN; GNOMAD_POPS.len()];
        let mut found = 0;
        for f in c[7].split(';') {
            if let Some((k, v)) = f.split_once('=')
                && let Some(i) = GNOMAD_POPS.iter().position(|p| *p == k)
            {
                vals[i] = v.parse().unwrap_or(f32::NAN);
                found += 1;
                if found == GNOMAD_POPS.len() {
                    break;
                }
            }
        }
        // Written this way so that a missing frequency (NaN) is left out too.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(vals[0] > 0.0) {
            return Ok(());
        }
        let rsid = c[2].strip_prefix("rs").unwrap_or("");
        w.push(chrom.index(), pos, r, a, &vals, rsid)
    })?;
    Ok(w.finish()?)
}

/// AlphaMissense: only the changes it classes as likely pathogenic, with the score and
/// the protein change.
pub fn alphamissense(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, 1, 24)?;
    scan(src, progress, cancel, 1_000_000, "AlphaMissense", |l| l.starts_with("#CHROM"), |line| {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 10 || !matches!(c[9], "pathogenic" | "likely_pathogenic") {
            return Ok(());
        }
        let (Some(chrom), Ok(pos), Some(r), Some(a), Ok(score)) =
            (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[2]), base_code(c[3]), c[8].parse::<f32>())
        else {
            return Ok(());
        };
        let text = format!("{}:{}", c[5], c[7]);
        w.push(chrom.index(), pos, r, a, &[score], &text)
    })?;
    Ok(w.finish()?)
}

/// CADD: every possible single-base change scored; only PHRED 20 or more is kept.
pub fn cadd(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, 1, 0)?;
    let header = |l: &str| l.starts_with("#Chrom") || l.starts_with("## CADD") || l.starts_with("##CADD");
    scan(src, progress, cancel, 10_000_000, "CADD", header, |line| {
        // Chrom, Pos, Ref, Alt, RawScore, PHRED: PHRED is the last field.
        let Some(tab) = line.rfind('\t') else { return Ok(()) };
        let Ok(phred) = line[tab + 1..].parse::<f32>() else { return Ok(()) };
        if phred < CADD_MIN_PHRED {
            return Ok(());
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 6 {
            return Ok(());
        }
        let (Some(chrom), Ok(pos), Some(r), Some(a)) = (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[2]), base_code(c[3])) else {
            return Ok(());
        };
        w.push(chrom.index(), pos, r, a, &[phred], "")
    })?;
    Ok(w.finish()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn gz(path: &Path, text: &str) {
        let mut e = flate2::write::GzEncoder::new(std::fs::File::create(path).unwrap(), flate2::Compression::fast());
        e.write_all(text.as_bytes()).unwrap();
        e.finish().unwrap();
    }

    #[test]
    fn thousand_genomes_keeps_common_snvs() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("kg.vcf.gz");
        gz(
            &src,
            "##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n\
             1\t100\trs1\tA\tG,T\t.\tPASS\tAC=1;AF=0.1,0.0001;EAS_AF=0.2,0;AMR_AF=0.1,0;AFR_AF=0,0;EUR_AF=0.3,0;SAS_AF=0.1,0\n\
             1\t200\trs2\tC\tT\t.\tLowQual\tAF=0.5\n\
             1\t300\trs3\tC\tCT\t.\tPASS\tAF=0.5\n\
             2\t50\trs4\tG\tA\t.\tPASS\tAC=3\n",
        );
        let dest = dir.path().join("kg.pt");
        assert_eq!(thousand_genomes(&src, &dest, &mut |_| {}, &|| false).unwrap(), 1);
        let got = crate::postable::Reader::open(&dest).unwrap().lookup(&[(1, 100)]).unwrap();
        assert_eq!((got[0].alt, got[0].text.as_str()), (2, "1"));
        assert_eq!(got[0].values[..2], [0.1, 0.2]);
        // Cancelling is only asked every million lines.
        assert_eq!(thousand_genomes(&src, &dest, &mut |_| {}, &|| true).unwrap(), 1);
        // Without the header line it is not the file.
        let bad = dir.path().join("bad.vcf.gz");
        gz(&bad, "1\t100\trs1\tA\tG\t.\tPASS\tAF=0.1\n");
        assert!(matches!(thousand_genomes(&bad, &dest, &mut |_| {}, &|| false), Err(ImportError::Format(_))));
    }

    #[test]
    fn cadd_keeps_high_scores() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("cadd.tsv.gz");
        gz(&src, "## CADD GRCh37-v1.7\n#Chrom\tPos\tRef\tAlt\tRawScore\tPHRED\n1\t10\tA\tC\t1.0\t25.0\n1\t10\tA\tG\t0.1\t3.0\n");
        let dest = dir.path().join("cadd.pt");
        assert_eq!(cadd(&src, &dest, &mut |_| {}, &|| false).unwrap(), 1);
    }
}
