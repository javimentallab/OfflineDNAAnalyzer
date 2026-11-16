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

fn check(seen: bool, what: &'static str) -> Result<(), ImportError> {
    if seen { Ok(()) } else { Err(ImportError::Format(what)) }
}

/// 1000 Genomes phase 3 sites VCF: single-base changes with frequency per continent, and
/// the rsid (used to place files on other builds).
pub fn thousand_genomes(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, KG_POPS.len(), 10)?;
    let mut seen = false;
    let mut err: Option<std::io::Error> = None;
    let mut n = 0u64;
    let mut stopped = false;
    for_each_line(src, progress, &mut |line| {
        if line.starts_with('#') || line.is_empty() {
            seen |= line.starts_with("#CHROM");
            return true;
        }
        n += 1;
        if n % 1_000_000 == 0 && cancel() {
            stopped = true;
            return false;
        }
        let c: Vec<&str> = line.splitn(9, '\t').collect();
        if c.len() < 8 || c[6] != "PASS" {
            return true;
        }
        let (Some(chrom), Ok(pos), Some(r)) = (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[3])) else { return true };
        let rsid = c[2].strip_prefix("rs").unwrap_or("");
        let pops: Vec<Vec<f64>> = KG_POPS
            .iter()
            .map(|k| info_get(c[7], k).unwrap_or("").split(',').map(|x| x.parse().unwrap_or(f64::NAN)).collect())
            .collect();
        for (i, alt) in c[4].split(',').enumerate() {
            let Some(a) = base_code(alt) else { continue };
            let af = pops[0].get(i).copied().unwrap_or(0.0);
            if !(af >= KG_MIN_AF) {
                continue;
            }
            let vals: Vec<f32> = pops.iter().map(|p| p.get(i).copied().unwrap_or(f64::NAN) as f32).collect();
            if let Err(e) = w.push(chrom.index(), pos, r, a, &vals, rsid) {
                err = Some(e);
                return false;
            }
        }
        true
    })?;
    if let Some(e) = err {
        return Err(e.into());
    }
    if stopped {
        return Err(ImportError::Cancelled);
    }
    check(seen, "1000 Genomes")?;
    Ok(w.finish()?)
}

/// gnomAD exomes sites VCF: single-base changes that pass the filters, with frequency
/// overall and per population.
pub fn gnomad_exomes(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, GNOMAD_POPS.len(), 10)?;
    let mut seen = false;
    let mut err: Option<std::io::Error> = None;
    let mut n = 0u64;
    let mut stopped = false;
    for_each_line(src, progress, &mut |line| {
        if line.starts_with('#') || line.is_empty() {
            seen |= line.starts_with("#CHROM");
            return true;
        }
        n += 1;
        if n % 1_000_000 == 0 && cancel() {
            stopped = true;
            return false;
        }
        let c: Vec<&str> = line.splitn(9, '\t').collect();
        if c.len() < 8 || c[6] != "PASS" {
            return true;
        }
        let (Some(chrom), Ok(pos), Some(r), Some(a)) = (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[3]), base_code(c[4])) else {
            return true;
        };
        // The INFO field is long (annotations); stop reading it once every value is found.
        let mut vals = [f32::NAN; GNOMAD_POPS.len()];
        let mut found = 0;
        for f in c[7].split(';') {
            if let Some((k, v)) = f.split_once('=') {
                if let Some(i) = GNOMAD_POPS.iter().position(|p| *p == k) {
                    vals[i] = v.parse().unwrap_or(f32::NAN);
                    found += 1;
                    if found == GNOMAD_POPS.len() {
                        break;
                    }
                }
            }
        }
        if !(vals[0] > 0.0) {
            return true;
        }
        let rsid = c[2].strip_prefix("rs").unwrap_or("");
        if let Err(e) = w.push(chrom.index(), pos, r, a, &vals, rsid) {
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
    check(seen, "gnomAD")?;
    Ok(w.finish()?)
}

/// AlphaMissense: only the changes it classes as likely pathogenic, with the score and
/// the protein change.
pub fn alphamissense(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, 1, 24)?;
    let mut seen = false;
    let mut err: Option<std::io::Error> = None;
    let mut n = 0u64;
    let mut stopped = false;
    for_each_line(src, progress, &mut |line| {
        if line.starts_with('#') || line.is_empty() {
            seen |= line.starts_with("#CHROM");
            return true;
        }
        n += 1;
        if n % 1_000_000 == 0 && cancel() {
            stopped = true;
            return false;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 10 || !matches!(c[9], "pathogenic" | "likely_pathogenic") {
            return true;
        }
        let (Some(chrom), Ok(pos), Some(r), Some(a), Ok(score)) =
            (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[2]), base_code(c[3]), c[8].parse::<f32>())
        else {
            return true;
        };
        let text = format!("{}:{}", c[5], c[7]);
        if let Err(e) = w.push(chrom.index(), pos, r, a, &[score], &text) {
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
    check(seen, "AlphaMissense")?;
    Ok(w.finish()?)
}

/// CADD: every possible single-base change scored; only PHRED 20 or more is kept.
pub fn cadd(src: &Path, dest: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let mut w = Writer::new(dest, 1, 0)?;
    let mut seen = false;
    let mut err: Option<std::io::Error> = None;
    let mut n = 0u64;
    let mut stopped = false;
    for_each_line(src, progress, &mut |line| {
        if line.starts_with('#') || line.is_empty() {
            seen |= line.starts_with("#Chrom") || line.starts_with("## CADD") || line.starts_with("##CADD");
            return true;
        }
        n += 1;
        if n % 10_000_000 == 0 && cancel() {
            stopped = true;
            return false;
        }
        // Chrom, Pos, Ref, Alt, RawScore, PHRED: PHRED is the last field.
        let Some(tab) = line.rfind('\t') else { return true };
        let Ok(phred) = line[tab + 1..].parse::<f32>() else { return true };
        if phred < CADD_MIN_PHRED {
            return true;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 6 {
            return true;
        }
        let (Some(chrom), Ok(pos), Some(r), Some(a)) = (Chrom::parse(c[0]), c[1].parse::<u32>(), base_code(c[2]), base_code(c[3])) else {
            return true;
        };
        if let Err(e) = w.push(chrom.index(), pos, r, a, &[phred], "") {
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
    check(seen, "CADD")?;
    Ok(w.finish()?)
}
