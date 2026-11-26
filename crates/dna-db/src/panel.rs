//! Imputation reference panel: the phased haplotypes of 1000 Genomes (5,008 haplotypes),
//! one file per chromosome. Only single-base variants with a frequency between 0.5 % and
//! 99.5 % are kept: rarer ones cannot be deduced reliably from a chip.
//!
//! File `chr<N>.panel`: `ODNAIP1\0`, u32 haplotypes, u32 sites, u32 sites per block, then
//! per site pos u32, ref u8, alt u8, alt frequency f32; then per block u64 offset and u32
//! length; then the blocks: deflate-compressed bitsets (one bit per haplotype, 1 = alt).

use crate::bgzf::for_each_line;
use crate::import::ImportError;
use crate::postable::base_code;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"ODNAIP1\0";
pub const BLOCK: usize = 1024;
const MIN_AF: f32 = 0.005;

#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub pos: u32,
    pub reference: u8,
    pub alt: u8,
    pub af: f32,
}

/// Import one chromosome VCF of phased genotypes into `dir/chr<N>.panel`.
pub fn import_chromosome(src: &Path, dir: &Path, progress: &mut dyn FnMut(u64), cancel: &dyn Fn() -> bool) -> Result<(u8, u64), ImportError> {
    let mut chrom: Option<u8> = None;
    let mut n_haps: Option<usize> = None;
    let mut sites: Vec<Site> = Vec::new();
    let mut block: Vec<u8> = Vec::new();
    let mut index: Vec<(u64, u32)> = Vec::new();
    let tmp = dir.join("panel.tmp");
    let mut body = BufWriter::with_capacity(1 << 20, File::create(&tmp)?);
    let mut offset = 0u64;
    let mut err: Option<ImportError> = None;
    let mut stopped = false;
    let mut lines = 0u64;
    let flush = |block: &mut Vec<u8>, body: &mut BufWriter<File>, offset: &mut u64, index: &mut Vec<(u64, u32)>| -> std::io::Result<()> {
        if block.is_empty() {
            return Ok(());
        }
        let mut e = DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
        e.write_all(block)?;
        let c = e.finish()?;
        body.write_all(&c)?;
        index.push((*offset, c.len() as u32));
        *offset += c.len() as u64;
        block.clear();
        Ok(())
    };
    for_each_line(src, progress, &mut |line| {
        if line.starts_with("##") || line.is_empty() {
            return true;
        }
        if let Some(h) = line.strip_prefix('#') {
            n_haps = Some(h.split('\t').count().saturating_sub(9) * 2);
            return true;
        }
        lines += 1;
        if lines.is_multiple_of(100_000) && cancel() {
            stopped = true;
            return false;
        }
        let Some(nh) = n_haps else { return true };
        // First eight columns, cheaply.
        let mut cols = line.splitn(10, '\t');
        let (Some(c), Some(p), Some(_id), Some(r), Some(a), Some(_q), Some(_f), Some(info), Some(_fmt), Some(gts)) = (
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
        ) else {
            return true;
        };
        let (Some(rc), Some(ac)) = (base_code(r), base_code(a)) else { return true };
        let af: f32 = info.split(';').find_map(|f| f.strip_prefix("AF=")).and_then(|v| v.parse().ok()).unwrap_or(0.0);
        if !(MIN_AF..=1.0 - MIN_AF).contains(&af) {
            return true;
        }
        let (Some(ch), Ok(pos)) = (dna_core::Chrom::parse(c), p.parse::<u32>()) else { return true };
        chrom.get_or_insert(ch.index());
        // Genotypes "a|b" separated by tabs; one bit per haplotype.
        let bytes = gts.as_bytes();
        let mut bits = vec![0u8; nh.div_ceil(8)];
        let mut h = 0usize;
        let mut i = 0usize;
        while i < bytes.len() && h < nh {
            let b = bytes[i];
            if b == b'1' {
                bits[h / 8] |= 1 << (h % 8);
                h += 1;
            } else if b == b'0' || b == b'.' {
                h += 1;
            }
            i += 1;
        }
        // A line with fewer genotypes than people (a cut or damaged file) would shift every
        // haplotype after it.
        if h < nh {
            err = Some(ImportError::Format("1000 Genomes genotypes"));
            return false;
        }
        sites.push(Site { pos, reference: rc, alt: ac, af });
        block.extend_from_slice(&bits);
        if sites.len().is_multiple_of(BLOCK)
            && let Err(e) = flush(&mut block, &mut body, &mut offset, &mut index)
        {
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
    flush(&mut block, &mut body, &mut offset, &mut index)?;
    body.flush()?;
    drop(body);
    let (Some(chrom), Some(nh)) = (chrom, n_haps) else { return Err(ImportError::Format("1000 Genomes genotypes")) };
    let out_path = dir.join(format!("chr{chrom}.panel"));
    let mut out = BufWriter::with_capacity(1 << 20, File::create(out_path.with_extension("tmp2"))?);
    out.write_all(MAGIC)?;
    out.write_all(&(nh as u32).to_le_bytes())?;
    out.write_all(&(sites.len() as u32).to_le_bytes())?;
    out.write_all(&(BLOCK as u32).to_le_bytes())?;
    for s in &sites {
        out.write_all(&s.pos.to_le_bytes())?;
        out.write_all(&[s.reference, s.alt])?;
        out.write_all(&s.af.to_le_bytes())?;
    }
    for (o, l) in &index {
        out.write_all(&o.to_le_bytes())?;
        out.write_all(&l.to_le_bytes())?;
    }
    std::io::copy(&mut File::open(&tmp)?, &mut out)?;
    out.flush()?;
    drop(out);
    std::fs::remove_file(&tmp)?;
    if out_path.exists() {
        std::fs::remove_file(&out_path)?;
    }
    std::fs::rename(out_path.with_extension("tmp2"), &out_path)?;
    Ok((chrom, sites.len() as u64))
}

pub struct Panel {
    pub chrom: u8,
    pub n_haps: usize,
    pub sites: Vec<Site>,
    index: Vec<(u64, u32)>,
    data_start: u64,
    file: File,
    cache: Option<(usize, Vec<u8>)>,
}

impl Panel {
    pub fn path(dir: &Path, chrom: u8) -> PathBuf {
        dir.join(format!("chr{chrom}.panel"))
    }

    pub fn open(dir: &Path, chrom: u8) -> std::io::Result<Panel> {
        let mut f = File::open(Self::path(dir, chrom))?;
        let mut head = [0u8; 20];
        f.read_exact(&mut head)?;
        if &head[..8] != MAGIC {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not a panel"));
        }
        let n_haps = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        let n_sites = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        let mut buf = vec![0u8; n_sites * 10];
        f.read_exact(&mut buf)?;
        let sites = buf
            .as_chunks::<10>().0.iter()
            .map(|c| Site {
                pos: u32::from_le_bytes(c[0..4].try_into().unwrap()),
                reference: c[4],
                alt: c[5],
                af: f32::from_le_bytes(c[6..10].try_into().unwrap()),
            })
            .collect();
        let n_blocks = n_sites.div_ceil(BLOCK);
        let mut ib = vec![0u8; n_blocks * 12];
        f.read_exact(&mut ib)?;
        let index = ib
            .as_chunks::<12>().0.iter()
            .map(|c| (u64::from_le_bytes(c[0..8].try_into().unwrap()), u32::from_le_bytes(c[8..12].try_into().unwrap())))
            .collect();
        let data_start = 20 + (n_sites * 10) as u64 + (n_blocks * 12) as u64;
        Ok(Panel { chrom, n_haps, sites, index, data_start, file: f, cache: None })
    }

    pub fn bytes_per_site(&self) -> usize {
        self.n_haps.div_ceil(8)
    }

    /// Haplotype bits of one site (1 = alt allele).
    pub fn site_bits(&mut self, site: usize) -> std::io::Result<&[u8]> {
        let b = site / BLOCK;
        if self.cache.as_ref().is_none_or(|(cb, _)| *cb != b) {
            let (off, len) = self.index[b];
            self.file.seek(SeekFrom::Start(self.data_start + off))?;
            let mut comp = vec![0u8; len as usize];
            self.file.read_exact(&mut comp)?;
            let mut out = Vec::with_capacity(BLOCK * self.bytes_per_site());
            DeflateDecoder::new(&comp[..]).read_to_end(&mut out)?;
            self.cache = Some((b, out));
        }
        let bps = self.bytes_per_site();
        let i = (site % BLOCK) * bps;
        Ok(&self.cache.as_ref().unwrap().1[i..i + bps])
    }
}

pub fn bit(bits: &[u8], h: usize) -> bool {
    bits[h / 8] >> (h % 8) & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("c.vcf.gz");
        let mut text = String::from("##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tA\tB\n");
        // Rare (dropped), common, multi-allelic (dropped), indel (dropped), common.
        text.push_str("22\t100\t.\tA\tG\t100\tPASS\tAF=0.001\tGT\t0|0\t0|0\n");
        text.push_str("22\t200\t.\tC\tT\t100\tPASS\tAF=0.5\tGT\t0|1\t1|1\n");
        text.push_str("22\t300\t.\tC\tT,G\t100\tPASS\tAF=0.2,0.3\tGT\t0|1\t1|2\n");
        text.push_str("22\t400\t.\tCA\tC\t100\tPASS\tAF=0.4\tGT\t0|1\t1|1\n");
        text.push_str("22\t500\t.\tG\tA\t100\tPASS\tAF=0.25\tGT\t1|0\t0|0\n");
        let mut e = flate2::write::GzEncoder::new(File::create(&src).unwrap(), flate2::Compression::fast());
        e.write_all(text.as_bytes()).unwrap();
        e.finish().unwrap();
        let (c, n) = import_chromosome(&src, dir.path(), &mut |_| {}, &|| false).unwrap();
        assert_eq!((c, n), (22, 2));
        let mut p = Panel::open(dir.path(), 22).unwrap();
        assert_eq!(p.n_haps, 4);
        assert_eq!(p.sites[0].pos, 200);
        let b0: Vec<bool> = (0..4).map(|h| bit(p.site_bits(0).unwrap(), h)).collect();
        assert_eq!(b0, vec![false, true, true, true]);
        let b1: Vec<bool> = (0..4).map(|h| bit(p.site_bits(1).unwrap(), h)).collect();
        assert_eq!(b1, vec![true, false, false, false]);
    }

    #[test]
    fn line_with_missing_genotypes_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("c.vcf.gz");
        let text = "##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tA\tB\n\
22\t200\t.\tC\tT\t100\tPASS\tAF=0.5\tGT\t0|1\t1|1\n\
22\t300\t.\tC\tT\t100\tPASS\tAF=0.5\tGT\t0|1\n";
        let mut e = flate2::write::GzEncoder::new(File::create(&src).unwrap(), flate2::Compression::fast());
        e.write_all(text.as_bytes()).unwrap();
        e.finish().unwrap();
        assert!(matches!(import_chromosome(&src, dir.path(), &mut |_| {}, &|| false), Err(ImportError::Format(_))));
    }
}
