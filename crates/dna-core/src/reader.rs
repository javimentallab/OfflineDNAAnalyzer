//! Readers for raw DNA files.
//!
//! The file is only read from disk; nothing about it leaves the computer.

use crate::model::*;
use flate2::read::MultiGzDecoder;
use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("cannot open the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot read the zip archive: {0}")]
    Zip(String),
    #[error("the archive has no DNA file inside")]
    EmptyArchive,
    #[error("unrecognised file format")]
    UnknownFormat,
    #[error("the file has no genotypes")]
    NoGenotypes,
}

/// Lines that could not be understood are counted, not fatal.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct ReadReport {
    pub lines: u64,
    pub skipped: u64,
    pub multi_sample_vcf: bool,
    pub header_build: Option<Build>,
    /// gVCF reference blocks (`END=`), skipped: the file lists every position it covers.
    pub reference_blocks: u64,
    /// VCF records whose FILTER is not `PASS` (or `.`): read as no call.
    #[serde(default)]
    pub filtered: u64,
    /// What the file says of its mitochondrial contig (length in the VCF header, name), to
    /// tell its numbering (`dna_core::mt::decide`).
    #[serde(skip)]
    pub mt_contig: crate::mt::Clues,
    /// Mitochondrial chip lines read as no call because the probe never gives the base of its
    /// position (`dna_core::mt::MISREAD_PROBES`).
    #[serde(default)]
    pub mt_misread: u64,
}

pub struct Parsed {
    pub format: Format,
    pub variants: Vec<Variant>,
    pub report: ReadReport,
    /// Comment lines (vendor header). Kept only to detect the build; never shown or stored.
    pub header: Vec<String>,
    /// gVCF reference blocks called `0/0`: chromosome, first and last position, sorted and
    /// joined when they touch.
    pub blocks: Vec<(Chrom, u32, u32)>,
    /// Stretches a record says something about beyond its first base without spelling it
    /// (a structural variant: `<DEL>`, `<DUP>`… with `END=`), sorted and joined: never the
    /// reference.
    pub spans: Vec<(Chrom, u32, u32)>,
}

/// Open a file from disk, unpacking `.gz` and `.zip` transparently.
pub fn read_path(path: &Path) -> Result<Parsed, ReadError> {
    let mut f = File::open(path)?;
    let mut magic = [0u8; 4];
    let n = f.read(&mut magic)?;
    drop(f);
    let f = File::open(path)?;
    if n >= 2 && magic[0] == 0x1f && magic[1] == 0x8b {
        return read_text(BufReader::new(MultiGzDecoder::new(f)));
    }
    if n >= 4 && &magic == b"PK\x03\x04" {
        return read_zip(f);
    }
    read_text(BufReader::new(f))
}

fn read_zip(f: File) -> Result<Parsed, ReadError> {
    let mut zip = zip::ZipArchive::new(f).map_err(|e| ReadError::Zip(e.to_string()))?;
    // Pick the largest regular file that is not macOS metadata.
    let mut best: Option<(usize, u64)> = None;
    for i in 0..zip.len() {
        let e = zip.by_index(i).map_err(|e| ReadError::Zip(e.to_string()))?;
        let name = e.name().map(|n| n.to_string()).unwrap_or_default();
        if e.is_dir() || name.starts_with("__MACOSX") || name.contains("/._") || name.starts_with("._") {
            continue;
        }
        if best.is_none_or(|(_, s)| e.size() > s) {
            best = Some((i, e.size()));
        }
    }
    let (i, _) = best.ok_or(ReadError::EmptyArchive)?;
    let mut e = zip.by_index(i).map_err(|e| ReadError::Zip(e.to_string()))?;
    let mut buf = Vec::with_capacity(e.size() as usize);
    e.read_to_end(&mut buf)?;
    if buf.len() >= 2 && buf[0] == 0x1f && buf[1] == 0x8b {
        return read_text(BufReader::new(MultiGzDecoder::new(Cursor::new(buf))));
    }
    read_text(BufReader::new(Cursor::new(buf)))
}

/// Read already decompressed text.
pub fn read_text<R: BufRead>(mut r: R) -> Result<Parsed, ReadError> {
    let mut header = Vec::new();
    let mut first_data: Option<String> = None;
    let mut line = String::new();
    // Collect the comment block and the first non-comment line to sniff the format.
    loop {
        line.clear();
        let n = r.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let t = line.trim_end_matches(['\r', '\n']).trim_start_matches('\u{feff}');
        if t.is_empty() {
            continue;
        }
        if t.starts_with('#') {
            header.push(t.to_string());
            continue;
        }
        first_data = Some(t.to_string());
        break;
    }
    let first = first_data.ok_or(ReadError::NoGenotypes)?;
    let format = sniff(&header, &first)?;
    let mut report = ReadReport { header_build: build_from_header(&header), mt_contig: mt_contig_from_header(&header), ..Default::default() };
    let mut variants = Vec::with_capacity(700_000);
    let mut blocks = Vec::new();
    let mut spans = Vec::new();

    if format == Format::Vcf {
        let vcf = VcfColumns::from_header(&header);
        report.multi_sample_vcf = vcf.samples > 1;
        handle_vcf_line(&first, &mut variants, &mut report, &mut blocks, &mut spans);
        loop {
            line.clear();
            if r.read_line(&mut line)? == 0 {
                break;
            }
            let t = line.trim_end_matches(['\r', '\n']);
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            handle_vcf_line(t, &mut variants, &mut report, &mut blocks, &mut spans);
        }
    } else {
        // The first data line may be a column header ("rsid", "RSID", ...).
        if !is_column_header(&first) {
            handle_chip_line(format, &first, &mut variants, &mut report);
        }
        loop {
            line.clear();
            if r.read_line(&mut line)? == 0 {
                break;
            }
            let t = line.trim_end_matches(['\r', '\n']);
            if t.is_empty() || t.starts_with('#') || is_column_header(t) {
                continue;
            }
            handle_chip_line(format, t, &mut variants, &mut report);
        }
    }
    if variants.is_empty() {
        return Err(ReadError::NoGenotypes);
    }
    variants.sort_by_key(|v| (v.chrom, v.pos));
    Ok(Parsed { format, variants, report, header, blocks: join_blocks(blocks), spans: join_blocks(spans) })
}

/// Blocks sorted, the ones that touch or overlap joined.
pub(crate) fn join_blocks(mut blocks: Vec<(Chrom, u32, u32)>) -> Vec<(Chrom, u32, u32)> {
    blocks.sort();
    let mut out: Vec<(Chrom, u32, u32)> = Vec::with_capacity(blocks.len() / 4 + 1);
    for b in blocks {
        match out.last_mut() {
            Some(l) if l.0 == b.0 && b.1 <= l.2.saturating_add(1) => l.2 = l.2.max(b.2),
            _ => out.push(b),
        }
    }
    out.shrink_to_fit();
    out
}

/// A line of column names (`rsid`, `SNP Name`, `marker`…), not a marker whose name starts so
/// (`SNP_A-1234`, `marker_12`): those have a position in the third column.
fn is_column_header(line: &str) -> bool {
    let l = line.trim_start_matches('"').to_ascii_lowercase();
    let named = l.starts_with("rsid") || l.starts_with("snp") || l.starts_with("name\t") || l.starts_with("marker");
    named && split_cols(line).get(2).is_none_or(|p| p.parse::<u32>().is_err())
}

fn sniff(header: &[String], first: &str) -> Result<Format, ReadError> {
    let joined = header.join("\n").to_ascii_lowercase();
    if header.iter().any(|h| h.starts_with("##fileformat=VCF")) {
        return Ok(Format::Vcf);
    }
    if joined.contains("23andme") {
        return Ok(Format::TwentyThreeAndMe);
    }
    if joined.contains("ancestrydna") || joined.contains("ancestry.com") {
        return Ok(Format::AncestryDna);
    }
    if joined.contains("myheritage") {
        return Ok(Format::MyHeritage);
    }
    if joined.contains("living dna") || joined.contains("livingdna") {
        return Ok(Format::LivingDna);
    }
    if joined.contains("family tree dna") || joined.contains("familytreedna") || joined.contains("ftdna") {
        return Ok(Format::FamilyTreeDna);
    }
    let cols = split_cols(first);
    let lower = first.to_ascii_lowercase();
    if lower.starts_with("\"rsid\",\"chromosome\",\"position\",\"result\"")
        || lower.starts_with("rsid,chromosome,position,result")
    {
        // MyHeritage and FTDNA share this layout; FTDNA files have no comment block.
        return Ok(if header.is_empty() { Format::FamilyTreeDna } else { Format::MyHeritage });
    }
    if lower.starts_with("rsid\tchromosome\tposition\tallele1\tallele2") {
        return Ok(Format::AncestryDna);
    }
    if cols.len() == 4 || cols.len() == 5 {
        return Ok(Format::Generic);
    }
    Err(ReadError::UnknownFormat)
}

fn split_cols(line: &str) -> Vec<&str> {
    let sep = if line.contains('\t') { '\t' } else { ',' };
    line.split(sep).map(|c| c.trim().trim_matches('"').trim()).collect()
}

fn build_from_header(header: &[String]) -> Option<Build> {
    let mut found = None;
    for h in header {
        let l = h.to_ascii_lowercase();
        if let Some(len) = l.strip_prefix("##contig=<id=chr1,").or_else(|| l.strip_prefix("##contig=<id=1,")) {
            if len.contains("length=249250621") {
                return Some(Build::GRCh37);
            }
            if len.contains("length=248956422") {
                return Some(Build::GRCh38);
            }
        }
        let b = if l.contains("grch38") || l.contains("hg38") || l.contains("build 38") || l.contains("build=38") {
            Some(Build::GRCh38)
        } else if l.contains("grch37") || l.contains("hg19") || l.contains("build 37") || has_token(&l, "b37") || l.contains("build=37") {
            Some(Build::GRCh37)
        } else if l.contains("build 36") || l.contains("hg18") || l.contains("ncbi36") {
            Some(Build::GRCh36)
        } else {
            None
        };
        if found.is_none() {
            found = b;
        }
    }
    found
}

/// The mitochondrial contig of a VCF header (`##contig=<ID=chrM,length=16571>`): its name and
/// length.
fn mt_contig_from_header(header: &[String]) -> crate::mt::Clues {
    for h in header {
        let Some(fields) = h.strip_prefix("##contig=<").and_then(|f| f.strip_suffix('>')) else { continue };
        let field = |k: &str| fields.split(',').find_map(|f| f.split_once('=').filter(|(a, _)| a.trim().eq_ignore_ascii_case(k)).map(|(_, b)| b.trim()));
        let Some(id) = field("ID").filter(|id| Chrom::parse(id) == Some(Chrom::MT)) else { continue };
        return crate::mt::Clues { length: field("length").and_then(|l| l.parse().ok()), name: Some(id.to_string()) };
    }
    crate::mt::Clues::default()
}

/// The name a file gives the mitochondria, from its first mitochondrial record when the header
/// does not say it.
fn note_mt_name(rep: &mut ReadReport, chrom: Chrom, written: &str) {
    if chrom == Chrom::MT && rep.mt_contig.name.is_none() {
        rep.mt_contig.name = Some(written.trim().to_string());
    }
}

/// Whether `word` is in `line` on its own (`b37`, `/ref/b37/`, `b37.fasta`), not inside another
/// word or number (`ab37f`, `rs1b37`).
fn has_token(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(i, _)| {
        let before = line[..i].chars().next_back();
        let after = line[i + word.len()..].chars().next();
        before.is_none_or(|c| !c.is_ascii_alphanumeric()) && after.is_none_or(|c| !c.is_ascii_alphanumeric())
    })
}

/// Chip genotype text: `AG`, `A`, `--`, `00`, `DI`, `II`...
pub fn parse_chip_genotype(s: &str) -> Option<Genotype> {
    let b = s.trim().as_bytes();
    match b.len() {
        0 => Some(Genotype::NoCall),
        1 => match b[0] {
            b'-' | b'0' | b'.' | b'?' | b'N' | b'n' => Some(Genotype::NoCall),
            c => Allele::from_base(c).map(Genotype::Haploid),
        },
        2 => {
            let nc = |c: u8| matches!(c, b'-' | b'0' | b'.' | b'?' | b'N' | b'n');
            if nc(b[0]) || nc(b[1]) {
                return Some(Genotype::NoCall);
            }
            Some(Genotype::Diploid(Allele::from_base(b[0])?, Allele::from_base(b[1])?))
        }
        _ => None,
    }
}

fn handle_chip_line(format: Format, line: &str, out: &mut Vec<Variant>, rep: &mut ReadReport) {
    rep.lines += 1;
    let cols = split_cols(line);
    let parsed = (|| {
        let rsid = parse_rsid(cols.first()?);
        let chrom = Chrom::parse(cols.get(1)?)?;
        let pos: u32 = cols.get(2)?.parse().ok()?;
        let gt = if cols.len() >= 5 || format == Format::AncestryDna {
            // Two allele columns.
            let joined = format!("{}{}", cols.get(3)?, cols.get(4)?);
            parse_chip_genotype(&joined)?
        } else {
            parse_chip_genotype(cols.get(3)?)?
        };
        Some(Variant { chrom, pos, rsid, reference: None, genotype: gt, imputed: None })
    })();
    match parsed {
        Some(mut v) => {
            note_mt_name(rep, v.chrom, cols.get(1).copied().unwrap_or_default());
            if v.chrom == Chrom::MT && cols.first().is_some_and(|n| crate::mt::misread_probe(n)) {
                // The line never says what its position has (fault 20): not read.
                v.genotype = Genotype::NoCall;
                rep.mt_misread += 1;
            }
            out.push(v)
        }
        None => rep.skipped += 1,
    }
}

struct VcfColumns {
    samples: usize,
}

impl VcfColumns {
    fn from_header(header: &[String]) -> Self {
        let samples = header
            .iter()
            .find(|h| h.starts_with("#CHROM"))
            .map(|h| h.split('\t').count().saturating_sub(9))
            .unwrap_or(1);
        VcfColumns { samples }
    }
}

fn handle_vcf_line(line: &str, out: &mut Vec<Variant>, rep: &mut ReadReport, blocks: &mut Vec<(Chrom, u32, u32)>, spans: &mut Vec<(Chrom, u32, u32)>) {
    rep.lines += 1;
    let mut cols = line.split('\t');
    let mut block = false;
    let mut called_block: Option<(Chrom, u32, u32)> = None;
    let mut span: Option<(Chrom, u32, u32)> = None;
    let mut filtered = false;
    let parsed = (|| {
        let chrom = Chrom::parse(cols.next()?)?;
        let pos: u32 = cols.next()?.parse().ok()?;
        let id = cols.next()?;
        let reference = cols.next()?;
        let alt = cols.next()?;
        let _qual = cols.next()?;
        let filter = cols.next()?;
        let info = cols.next()?;
        let format = cols.next()?;
        let sample = cols.next()?;
        // A call that failed the caller's filters (`LowQual`, `VQSRTranche…`) is not a call.
        filtered = !(filter == "PASS" || filter == "." || filter.is_empty());
        let end = info.split(';').find_map(|f| f.strip_prefix("END=")).and_then(|e| e.parse::<u32>().ok());
        // gVCF reference blocks span many positions: kept as stretches read as the reference
        // when the block is called `0/0` (a `./.` block was not read).
        if (alt == "." || alt == "<NON_REF>" || alt == "<*>") && info.split(';').any(|f| f.starts_with("END=")) {
            block = true;
            let gt = format.split(':').position(|f| f == "GT").and_then(|i| sample.split(':').nth(i));
            let reference = gt.is_some_and(|t| !t.is_empty() && t.split(['/', '|']).all(|a| a == "0"));
            if let (Some(end), true, false) = (end, reference, filtered)
                && end >= pos
            {
                called_block = Some((chrom, pos, end));
            }
            return Some(None);
        }
        // A structural variant says something of the whole stretch up to its END.
        if let Some(end) = end
            && end > pos
            && alt.split(',').any(|a| a.starts_with('<'))
        {
            span = Some((chrom, pos, end));
        }
        let gt_idx = format.split(':').position(|f| f == "GT")?;
        let gt_text = sample.split(':').nth(gt_idx)?;
        let mut alleles: Vec<&str> = vec![reference];
        if alt != "." {
            alleles.extend(alt.split(','));
        }
        let idx: Vec<&str> = gt_text.split(['/', '|']).collect();
        let to_allele = |s: &str| -> Option<Option<Allele>> {
            if s == "." {
                return Some(None);
            }
            let i: usize = s.parse().ok()?;
            let seq = alleles.get(i)?;
            if seq.starts_with('<') || *seq == "*" {
                return Some(None);
            }
            Some(Some(Allele::from_seq(seq)))
        };
        let genotype = match idx.as_slice() {
            [a] => match to_allele(a)? {
                Some(a) => Genotype::Haploid(a),
                None => Genotype::NoCall,
            },
            [a, b] => match (to_allele(a)?, to_allele(b)?) {
                (Some(a), Some(b)) => Genotype::Diploid(a, b),
                _ => Genotype::NoCall,
            },
            _ => return None,
        };
        let rsid = id.split(';').find_map(parse_rsid);
        Some(Some(Variant {
            chrom,
            pos,
            rsid,
            reference: Some(reference.to_ascii_uppercase().into_boxed_str()),
            genotype: if filtered { Genotype::NoCall } else { genotype },
            imputed: None,
        }))
    })();
    if block {
        rep.reference_blocks += 1;
    } else if filtered && matches!(parsed, Some(Some(_))) {
        rep.filtered += 1;
    }
    if let Some(b) = called_block {
        blocks.push(b);
    }
    if let Some(s) = span {
        spans.push(s);
    }
    match parsed {
        Some(Some(v)) => {
            note_mt_name(rep, v.chrom, line.split('\t').next().unwrap_or_default());
            out.push(v)
        }
        Some(None) => {}
        None => rep.skipped += 1,
    }
}
