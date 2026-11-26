//! Importers of the present-day population references (see `ancref`):
//! - HGDP: the 929 genomes of the Human Genome Diversity Project sequenced by Bergström et
//!   al. (Science 2020), statistically phased, on GRCh38, moved to GRCh37 with the UCSC chain.
//! - SGDP: the Simons Genome Diversity Project (Mallick et al., Nature 2016) variant set of
//!   the Reich lab in PLINK format, on GRCh37; only the 279 genomes released as fully public.

use crate::ancref::{Collector, PopInfo, RefMeta};
use crate::import::ImportError;
use crate::postable::base_code;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

type Progress<'a> = &'a mut dyn FnMut(u64);
/// Sample name -> population, region, latitude, longitude.
type SampleInfo = HashMap<String, (String, String, f64, f64)>;
type Cancel<'a> = &'a dyn Fn() -> bool;

/// Mean of the valid coordinates, or None.
fn mean(v: &[f64]) -> Option<f64> {
    let ok: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    (!ok.is_empty()).then(|| ok.iter().sum::<f64>() / ok.len() as f64)
}

/// Populations in order of first appearance among the samples used, with each sample's
/// population index.
struct Groups {
    pops: Vec<PopInfo>,
    of_sample: Vec<Option<usize>>,
}

/// `samples`: the samples in data order; `info`: sample -> (population, region, lat, lon).
fn groups(samples: &[String], info: &SampleInfo) -> Groups {
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut pops: Vec<PopInfo> = Vec::new();
    let mut coords: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
    let mut of_sample = Vec::with_capacity(samples.len());
    for s in samples {
        let Some((pop, region, lat, lon)) = info.get(s) else {
            of_sample.push(None);
            continue;
        };
        let i = *index.entry(pop.clone()).or_insert_with(|| {
            pops.push(PopInfo { code: pop.clone(), region: region.clone(), lat: None, lon: None, samples: 0 });
            coords.push((Vec::new(), Vec::new()));
            pops.len() - 1
        });
        pops[i].samples += 1;
        coords[i].0.push(*lat);
        coords[i].1.push(*lon);
        of_sample.push(Some(i));
    }
    for (p, (la, lo)) in pops.iter_mut().zip(&coords) {
        p.lat = mean(la);
        p.lon = mean(lo);
    }
    Groups { pops, of_sample }
}

/// Saturating u8 counts (a population of more than 127 people would overflow).
fn to_u8(v: &[u32]) -> Vec<u8> {
    v.iter().map(|&x| x.min(255) as u8).collect()
}

/// HGDP metadata: sample, ..., population (6th column), latitude, longitude, region.
fn hgdp_metadata(path: &Path) -> Result<SampleInfo, ImportError> {
    let text = String::from_utf8_lossy(&std::fs::read(path)?).to_string();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let col = |name: &str| head.iter().position(|h| *h == name);
    let (Some(cs), Some(cp), Some(cla), Some(clo), Some(cr)) = (col("sample"), col("population"), col("latitude"), col("longitude"), col("region")) else {
        return Err(ImportError::Format("the HGDP sample list"));
    };
    let mut out = HashMap::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() <= cs.max(cp).max(cla).max(clo).max(cr) {
            continue;
        }
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(f64::NAN);
        out.insert(f[cs].to_string(), (f[cp].to_string(), f[cr].to_string(), num(f[cla]), num(f[clo])));
    }
    if out.is_empty() {
        return Err(ImportError::Format("the HGDP sample list"));
    }
    Ok(out)
}

/// HGDP: `parts` = [genotypes VCF (GRCh38), sample metadata, hg38ToHg19 chain]. Returns the
/// sites kept.
pub fn hgdp(parts: &[PathBuf], dir: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let [vcf, meta, chain] = parts else { return Err(ImportError::Format("the HGDP download")) };
    let info = hgdp_metadata(meta)?;
    let mut conn = rusqlite::Connection::open_in_memory()?;
    crate::liftover::import_chain(&mut conn, chain)?;
    let lift = crate::liftover::Liftover::load(&conn)?;
    drop(conn);
    let mut g: Option<Groups> = None;
    let mut col: Option<Collector> = None;
    let mut err: Option<ImportError> = None;
    let mut stopped = false;
    let mut lines = 0u64;
    let (mut alt, mut called) = (Vec::<u32>::new(), Vec::<u32>::new());
    crate::bgzf::for_each_line(vcf, progress, &mut |line| {
        if line.starts_with("##") || line.is_empty() {
            return true;
        }
        if let Some(h) = line.strip_prefix('#') {
            let samples: Vec<String> = h.split('\t').skip(9).map(str::to_string).collect();
            let gr = groups(&samples, &info);
            match Collector::new(dir, gr.pops.len(), true) {
                Ok(c) => col = Some(c),
                Err(e) => {
                    err = Some(e.into());
                    return false;
                }
            }
            alt = vec![0; gr.pops.len()];
            called = vec![0; gr.pops.len()];
            g = Some(gr);
            return true;
        }
        lines += 1;
        if lines.is_multiple_of(200_000) && cancel() {
            stopped = true;
            return false;
        }
        let (Some(gr), Some(c)) = (g.as_ref(), col.as_mut()) else { return true };
        let mut cols = line.splitn(10, '\t');
        let (Some(ch), Some(p), Some(_), Some(r), Some(a), Some(_), Some(filter), Some(_), Some(_), Some(gts)) =
            (cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next())
        else {
            return true;
        };
        let (Some(rc), Some(ac)) = (base_code(r), base_code(a)) else { return true };
        if filter != "PASS" && filter != "." {
            return true;
        }
        let (Some(chrom), Ok(pos)) = (dna_core::Chrom::parse(ch), p.parse::<u32>()) else { return true };
        let Some((c37, p37)) = lift.map(chrom.index(), pos) else { return true };
        // Genotypes are usually three characters each ("0|1", "./."), separated by tabs: read
        // them by place. Otherwise (a lone ".", more fields than GT) one by one.
        let b = gts.as_bytes();
        let n = gr.of_sample.len();
        let fixed = b.len() + 1 == 4 * n;
        let mut each: Vec<[u8; 2]> = Vec::new();
        if !fixed {
            each.extend(gts.split('\t').map(|g| match g.split(':').next().unwrap_or("").as_bytes() {
                [a] => [*a, b'.'],
                [a, _, c, ..] => [*a, *c],
                _ => [b'.', b'.'],
            }));
            if each.len() != n {
                return true;
            }
        }
        alt.iter_mut().for_each(|x| *x = 0);
        called.iter_mut().for_each(|x| *x = 0);
        let mut tot_called = 0u32;
        for (i, grp) in gr.of_sample.iter().enumerate() {
            let Some(k) = grp else { continue };
            let pair = if fixed { [b[4 * i], b[4 * i + 2]] } else { each[i] };
            for &x in pair.iter() {
                match x {
                    b'0' => {
                        called[*k] += 1;
                        tot_called += 1;
                    }
                    b'1' => {
                        called[*k] += 1;
                        alt[*k] += 1;
                        tot_called += 1;
                    }
                    _ => {}
                }
            }
        }
        if let Err(e) = c.push(c37, p37, rc, ac, &to_u8(&alt), &to_u8(&called), tot_called) {
            err = Some(e.into());
            return false;
        }
        true
    })?;
    if let Some(e) = err {
        return Err(e);
    }
    if stopped {
        return Err(ImportError::Cancelled);
    }
    let (Some(g), Some(c)) = (g, col) else { return Err(ImportError::Format("HGDP genotypes")) };
    let kept = c.finish()?;
    if kept == 0 {
        return Err(ImportError::Format("HGDP genotypes"));
    }
    crate::ancref::write_meta(dir, &RefMeta { pops: g.pops })?;
    Ok(kept)
}

/// SGDP metadata (Latin-1 text): only the samples of category X (fully public), under every
/// name they are known by.
fn sgdp_metadata(path: &Path) -> Result<SampleInfo, ImportError> {
    let bytes = std::fs::read(path)?;
    let text: String = bytes.iter().map(|&b| b as char).collect();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let col = |name: &str| head.iter().position(|h| h.trim_start_matches('#') == name);
    let (Some(cpop), Some(creg), Some(clat), Some(clon)) = (col("Population_ID"), col("Region"), col("Latitude"), col("Longitude")) else {
        return Err(ImportError::Format("the SGDP sample list"));
    };
    let ids: Vec<usize> = ["Illumina_ID", "Sample_ID", "Sample_ID(Aliases)", "SGDP_ID"].iter().filter_map(|n| col(n)).collect();
    let cat = head.len() - 1;
    let mut out = HashMap::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < head.len() || f[cat].trim() != "X" {
            continue;
        }
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(f64::NAN);
        let v = (f[cpop].to_string(), f[creg].to_string(), num(f[clat]), num(f[clon]));
        for &i in &ids {
            for name in f[i].split([',', ';']).map(str::trim).filter(|s| !s.is_empty()) {
                out.insert(name.to_string(), v.clone());
            }
        }
    }
    if out.is_empty() {
        return Err(ImportError::Format("the SGDP sample list"));
    }
    Ok(out)
}

/// SGDP: `parts` = [PLINK .bed, .bim inside a zip, .fam, sample metadata].
pub fn sgdp(parts: &[PathBuf], dir: &Path, progress: Progress, cancel: Cancel) -> Result<u64, ImportError> {
    let [bed, bim_zip, fam, meta] = parts else { return Err(ImportError::Format("the SGDP download")) };
    let info = sgdp_metadata(meta)?;
    let samples: Vec<String> = std::fs::read_to_string(fam)?
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1).map(str::to_string))
        .collect();
    let g = groups(&samples, &info);
    if g.pops.is_empty() {
        return Err(ImportError::Format("the SGDP samples"));
    }
    let n = samples.len();
    let per = n.div_ceil(4);
    let mut bed = BufReader::with_capacity(1 << 22, std::fs::File::open(bed)?);
    let mut magic = [0u8; 3];
    bed.read_exact(&mut magic)?;
    if magic != [0x6c, 0x1b, 0x01] {
        return Err(ImportError::Format("an SGDP PLINK .bed file (variant-major)"));
    }
    let mut zip = zip::ZipArchive::new(std::fs::File::open(bim_zip)?).map_err(|_| ImportError::Format("the SGDP .bim archive"))?;
    let entry = zip.by_index(0).map_err(|_| ImportError::Format("the SGDP .bim archive"))?;
    let bim = BufReader::with_capacity(1 << 20, entry);
    let mut col = Collector::new(dir, g.pops.len(), true)?;
    let mut rec = vec![0u8; per];
    let (mut alt, mut called) = (vec![0u32; g.pops.len()], vec![0u32; g.pops.len()]);
    let mut done = 0u64;
    for line in bim.lines() {
        let line = line?;
        bed.read_exact(&mut rec)?;
        done += 1;
        if done.is_multiple_of(500_000) {
            progress(done * per as u64);
            if cancel() {
                return Err(ImportError::Cancelled);
            }
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 6 {
            continue;
        }
        let (Some(chrom), Ok(pos)) = (dna_core::Chrom::parse(f[0]), f[3].parse::<u32>()) else { continue };
        // The first allele (a1) is the one counted by the .bed codes: 00 = two copies of a1.
        let (Some(a1), Some(a2)) = (base_code(f[4]), base_code(f[5])) else { continue };
        alt.iter_mut().for_each(|x| *x = 0);
        called.iter_mut().for_each(|x| *x = 0);
        let mut tot = 0u32;
        for (i, grp) in g.of_sample.iter().enumerate() {
            let Some(k) = grp else { continue };
            let code = (rec[i / 4] >> (2 * (i % 4))) & 0b11;
            let copies = match code {
                0b00 => 2,
                0b10 => 1,
                0b11 => 0,
                _ => continue,
            };
            alt[*k] += copies;
            called[*k] += 2;
            tot += 2;
        }
        col.push(chrom.index(), pos, a2, a1, &to_u8(&alt), &to_u8(&called), tot)?;
    }
    let kept = col.finish()?;
    if kept == 0 {
        return Err(ImportError::Format("SGDP genotypes"));
    }
    crate::ancref::write_meta(dir, &RefMeta { pops: g.pops })?;
    Ok(kept)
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
    fn hgdp_counts_per_population_on_grch37() {
        let dir = tempfile::tempdir().unwrap();
        let vcf = dir.path().join("h.vcf.gz");
        let mut t = String::from("##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS1\tS2\tS3\tS4\n");
        // Common A/G: kept. Moved +100 by the chain. Missing genotype in S4.
        t.push_str("chr1\t1005\t.\tA\tG\t.\tPASS\t.\tGT\t0|1\t1|1\t0|0\t./.\n");
        // Outside the chain: dropped. Multi-allelic: dropped. Rare: dropped.
        t.push_str("chr1\t5000\t.\tA\tG\t.\tPASS\t.\tGT\t0|1\t1|1\t0|0\t0|0\n");
        t.push_str("chr1\t1006\t.\tA\tG,T\t.\tPASS\t.\tGT\t0|1\t1|1\t0|0\t0|0\n");
        t.push_str("chr1\t1007\t.\tC\tT\t.\tPASS\t.\tGT\t0|0\t0|0\t0|0\t0|0\n");
        gz(&vcf, &t);
        let meta = dir.path().join("m.txt");
        std::fs::write(&meta, "sample\tlibrary\tx\tsource\tlt\tpopulation\tlatitude\tlongitude\tregion\nS1\t.\t.\t.\t.\tBasque\t43\t0\tEUROPE\nS2\t.\t.\t.\t.\tBasque\t43\t0\tEUROPE\nS3\t.\t.\t.\t.\tYoruba\t8\t5\tAFRICA\nS4\t.\t.\t.\t.\tYoruba\t8\t5\tAFRICA\n").unwrap();
        let chain = dir.path().join("c.chain.gz");
        gz(&chain, "chain 1 chr1 100000 + 999 2000 chr1 100000 + 1099 2100 1\n1001\n\n");
        let out = dir.path().join("ref");
        let kept = hgdp(&[vcf, meta, chain], &out, &mut |_| {}, &|| false).unwrap();
        assert_eq!(kept, 1);
        let m = crate::ancref::read_meta(&out).unwrap();
        assert_eq!(m.pops.iter().map(|p| (p.code.as_str(), p.samples)).collect::<Vec<_>>(), vec![("Basque", 2), ("Yoruba", 2)]);
        let mut r = crate::ancref::Reader::open(&out, 1).unwrap();
        assert_eq!(r.sites[0].pos, 1105);
        let (alt, called) = r.counts(0).unwrap();
        assert_eq!(alt, &[3, 0]);
        assert_eq!(called, Some(&[4u8, 2][..]));
    }

    #[test]
    fn hgdp_genotypes_of_other_widths() {
        let dir = tempfile::tempdir().unwrap();
        let vcf = dir.path().join("h.vcf.gz");
        let mut t = String::from("##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS1\tS2\tS3\tS4\n");
        // A lone "." in S2; more fields than the genotype.
        t.push_str("chr1\t1005\t.\tA\tG\t.\tPASS\t.\tGT\t0|1\t.\t0|0\t1|1\n");
        t.push_str("chr1\t1010\t.\tC\tT\t.\tPASS\t.\tGT:DP\t1|1:30\t0|0:30\t0|1:30\t0|0:30\n");
        gz(&vcf, &t);
        let meta = dir.path().join("m.txt");
        std::fs::write(&meta, "sample\tlibrary\tx\tsource\tlt\tpopulation\tlatitude\tlongitude\tregion\nS1\t.\t.\t.\t.\tBasque\t43\t0\tEUROPE\nS2\t.\t.\t.\t.\tBasque\t43\t0\tEUROPE\nS3\t.\t.\t.\t.\tYoruba\t8\t5\tAFRICA\nS4\t.\t.\t.\t.\tYoruba\t8\t5\tAFRICA\n").unwrap();
        let chain = dir.path().join("c.chain.gz");
        gz(&chain, "chain 1 chr1 100000 + 999 2000 chr1 100000 + 1099 2100 1\n1001\n\n");
        let out = dir.path().join("ref");
        assert_eq!(hgdp(&[vcf, meta, chain], &out, &mut |_| {}, &|| false).unwrap(), 2);
        let mut r = crate::ancref::Reader::open(&out, 1).unwrap();
        let (alt, called) = r.counts(0).unwrap();
        assert_eq!((alt.to_vec(), called.map(<[u8]>::to_vec)), (vec![1, 2], Some(vec![2, 4])));
        let (alt, called) = r.counts(1).unwrap();
        assert_eq!((alt.to_vec(), called.map(<[u8]>::to_vec)), (vec![2, 1], Some(vec![4, 4])));
    }

    #[test]
    fn sgdp_reads_plink_and_keeps_public_samples() {
        let dir = tempfile::tempdir().unwrap();
        let fam = dir.path().join("x.fam");
        std::fs::write(&fam, "Basque B1 0 0 1 1\nBasque B2 0 0 1 1\nSpanish S1 0 0 1 1\nSecret Z1 0 0 1 1\n").unwrap();
        let meta = dir.path().join("m.txt");
        std::fs::write(
            &meta,
            "#Sequencing_Panel\tIllumina_ID\tSample_ID\tSample_ID(Aliases)\tSGDP_ID\tPopulation_ID\tRegion\tCountry\tTown\tContributor\tGender\tLatitude\tLongitude\tDNA_Source\tEmbargo\t\"SGDP-lite category: X=FullyPublic\"\n\
             B\tx\tB1\tB1\tS_B1\tBasque\tWestEurasia\tFrance\t.\t.\tM\t43\t0\tx\tFullyPublic\tX\n\
             B\tx\tB2\tB2\tS_B2\tBasque\tWestEurasia\tFrance\t.\t.\tM\t43\t0\tx\tFullyPublic\tX\n\
             B\tx\tS1\tS1\tS_S1\tSpanish\tWestEurasia\tSpain\t.\t.\tM\t40\t-4\tx\tFullyPublic\tX\n\
             B\tx\tZ1\tZ1\tS_Z1\tSecret\tWestEurasia\tX\t.\t.\tM\t1\t1\tx\tSignedLetter\tY\n",
        )
        .unwrap();
        let bim_zip = dir.path().join("x.bim.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&bim_zip).unwrap());
            z.start_file("x.bim", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"1\trs1\t0\t100\tG\tA\n1\trs2\t0\t200\tT\tA\n").unwrap();
            z.finish().unwrap();
        }
        let bed = dir.path().join("x.bed");
        // Samples B1 B2 S1 Z1, two bits each (first sample in the low bits).
        // Site 1: B1 00 (2 G), B2 10 (1 G), S1 01 (missing), Z1 00 -> byte 0b00_01_10_00.
        // Site 2: A/T, dropped.
        std::fs::write(&bed, [0x6c, 0x1b, 0x01, 0b0001_1000, 0b0000_0000]).unwrap();
        let out = dir.path().join("ref");
        let kept = sgdp(&[bed, bim_zip, fam, meta], &out, &mut |_| {}, &|| false).unwrap();
        assert_eq!(kept, 1);
        let m = crate::ancref::read_meta(&out).unwrap();
        assert_eq!(m.pops.iter().map(|p| p.code.as_str()).collect::<Vec<_>>(), vec!["Basque", "Spanish"]);
        let mut r = crate::ancref::Reader::open(&out, 1).unwrap();
        // Reference = a2 (A, 0), alt = a1 (G, 2).
        assert_eq!((r.sites[0].reference, r.sites[0].alt), (0, 2));
        let (alt, called) = r.counts(0).unwrap();
        assert_eq!(alt, &[3, 0]);
        assert_eq!(called, Some(&[4u8, 0][..]));
    }
}
