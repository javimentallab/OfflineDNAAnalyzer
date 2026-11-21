//! Opening BAM and CRAM files: header, index, reference sequence and reading the reads of
//! a region (with the index) or of the whole file in order (without it).

use crate::pileup::{Op, Read};
use crate::SeqError;
use dna_core::{Build, Chrom};
use noodles_bam as bam;
use noodles_cram as cram;
use noodles_fasta as fasta;
use noodles_sam as sam;
use sam::alignment::record::cigar::op::Kind;
use serde::Serialize;
use std::fs::File;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum AlignKind {
    Bam,
    Cram,
}

/// What kind of sequencing file a path holds, from its first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SeqKind {
    Bam,
    Cram,
    /// A FASTA text (plain or gzip): a full mitochondrial sequence.
    Fasta,
}

/// Looks at the first bytes: `CRAM`, a BGZF block holding `BAM\1`, or a FASTA (`>`),
/// plain or gzip. `None` for anything else (the chip and VCF readers handle those).
pub fn sniff(path: &Path) -> io::Result<Option<SeqKind>> {
    let mut f = File::open(path)?;
    let mut head = [0u8; 4];
    let n = f.read(&mut head)?;
    if n == 4 && &head == b"CRAM" {
        return Ok(Some(SeqKind::Cram));
    }
    if n >= 2 && head[0] == 0x1f && head[1] == 0x8b {
        let mut d = flate2::read::MultiGzDecoder::new(File::open(path)?);
        let mut first = [0u8; 4];
        let mut got = 0;
        while got < 4 {
            match d.read(&mut first[got..])? {
                0 => break,
                k => got += k,
            }
        }
        if got == 4 && &first == b"BAM\x01" {
            return Ok(Some(SeqKind::Bam));
        }
        if got >= 1 && first[0] == b'>' {
            return Ok(Some(SeqKind::Fasta));
        }
        return Ok(None);
    }
    // Plain text FASTA (a BOM or blank lines first are allowed).
    let mut buf = [0u8; 64];
    let mut f = File::open(path)?;
    let n = f.read(&mut buf)?;
    let t = buf[..n].strip_prefix(b"\xef\xbb\xbf").unwrap_or(&buf[..n]);
    if t.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'>') {
        return Ok(Some(SeqKind::Fasta));
    }
    Ok(None)
}

/// One reference sequence of the header.
#[derive(Clone, Debug, Serialize)]
pub struct Contig {
    pub name: String,
    pub length: u64,
    /// The chromosome it is, for the main ones (`1`/`chr1` … `MT`/`chrM`); alternative
    /// contigs, decoys and unplaced pieces have none.
    #[serde(skip)]
    pub chrom: Option<Chrom>,
}

/// The build from the length of chromosome 1 (and the mitochondria's numbering).
pub fn build_from_contigs(contigs: &[Contig]) -> Build {
    let len = |c: Chrom| contigs.iter().find(|x| x.chrom == Some(c)).map(|x| x.length);
    match len(Chrom::autosome(1).unwrap()) {
        Some(249_250_621) => Build::GRCh37,
        Some(248_956_422) => Build::GRCh38,
        Some(247_249_719) => Build::GRCh36,
        _ => {
            // Without chromosome 1 (a file cut to some chromosomes): other lengths.
            match len(Chrom::X) {
                Some(155_270_560) => Build::GRCh37,
                Some(156_040_895) => Build::GRCh38,
                _ => match len(Chrom::autosome(22).unwrap()) {
                    Some(51_304_566) => Build::GRCh37,
                    Some(50_818_468) => Build::GRCh38,
                    _ => Build::Unknown,
                },
            }
        }
    }
}

enum Index {
    Bam(Arc<bam::Index>),
    Cram(Arc<cram::crai::Index>),
}

/// An opened BAM or CRAM, shared by the reading threads.
pub struct AlignmentFile {
    pub path: PathBuf,
    pub kind: AlignKind,
    pub header: Arc<sam::Header>,
    pub contigs: Vec<Contig>,
    index: Option<Index>,
    /// Reference sequences for CRAM (from the FASTA given, or none).
    repository: fasta::Repository,
    pub reference_path: Option<PathBuf>,
    /// Where the index was found.
    pub index_path: Option<PathBuf>,
    pub sorted: bool,
}

/// An error that says a CRAM needs the reference FASTA and none was given.
#[derive(Debug)]
pub(crate) struct NeedsReference;

impl std::fmt::Display for NeedsReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("this CRAM needs its reference sequence")
    }
}
impl std::error::Error for NeedsReference {}

/// Reference sequences from a FASTA, or none: asking for one then fails with
/// `NeedsReference` instead of stopping the program.
struct RefAdapter {
    inner: Option<fasta::repository::adapters::IndexedReader<fasta::io::BufReader<File>>>,
}

impl fasta::repository::Adapter for RefAdapter {
    fn get(&mut self, name: &[u8]) -> Option<io::Result<fasta::Record>> {
        match &mut self.inner {
            None => Some(Err(io::Error::other(NeedsReference))),
            Some(a) => match a.get(name) {
                Some(r) => Some(r.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("the reference FASTA has no {}: {e}", String::from_utf8_lossy(name))))),
                None => Some(Err(io::Error::new(io::ErrorKind::InvalidData, format!("the reference FASTA has no {}", String::from_utf8_lossy(name))))),
            },
        }
    }
}

/// True when the error comes from a CRAM needing its reference.
pub(crate) fn is_needs_reference(e: &io::Error) -> bool {
    let mut cur: Option<&(dyn std::error::Error + 'static)> = e.get_ref().map(|x| x as &(dyn std::error::Error + 'static));
    while let Some(x) = cur {
        if x.is::<NeedsReference>() {
            return true;
        }
        if let Some(ioe) = x.downcast_ref::<io::Error>()
            && let Some(inner) = ioe.get_ref()
        {
            cur = Some(inner as &(dyn std::error::Error + 'static));
            continue;
        }
        cur = x.source();
    }
    e.to_string().contains("needs its reference sequence")
}

/// Opens the reference FASTA: plain (with its `.fai`, or indexed now in memory) or
/// BGZF-compressed with its `.fai` and `.gzi`.
fn open_reference(path: &Path) -> Result<fasta::io::IndexedReader<fasta::io::BufReader<File>>, SeqError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let fai = path.with_added_extension("fai");
    if ext == "gz" || ext == "bgz" {
        if !fai.exists() || !path.with_added_extension("gzi").exists() {
            return Err(SeqError::ReferenceCompressed);
        }
        return fasta::io::indexed_reader::Builder::default().build_from_path(path).map_err(SeqError::Io);
    }
    if fai.exists() {
        return fasta::io::indexed_reader::Builder::default().build_from_path(path).map_err(SeqError::Io);
    }
    // No `.fai`: index it here, in memory (nothing is written next to the user's file).
    let mut indexer = fasta::io::Indexer::new(io::BufReader::with_capacity(1 << 20, File::open(path)?));
    let mut records = Vec::new();
    loop {
        match indexer.index_record() {
            Ok(Some(r)) => records.push(r),
            Ok(None) => break,
            Err(e) => return Err(SeqError::Io(io::Error::new(io::ErrorKind::InvalidData, format!("the reference FASTA: {e}")))),
        }
    }
    let index = fasta::fai::Index::from(records);
    fasta::io::indexed_reader::Builder::default().set_index(index).build_from_path(path).map_err(SeqError::Io)
}

fn find_index(path: &Path, exts: &[&str]) -> Option<PathBuf> {
    for e in exts {
        let a = path.with_added_extension(e);
        if a.exists() {
            return Some(a);
        }
        let b = path.with_extension(e);
        if b.exists() {
            return Some(b);
        }
    }
    None
}

impl AlignmentFile {
    pub fn open(path: &Path, kind: SeqKind, reference: Option<&Path>) -> Result<AlignmentFile, SeqError> {
        let (kind, header, index, index_path) = match kind {
            SeqKind::Bam => {
                let mut r = bam::io::Reader::new(File::open(path)?);
                let header = r.read_header()?;
                let ip = find_index(path, &["bai", "csi"]);
                let index = match &ip {
                    Some(p) if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("csi")) => {
                        Some(Index::Bam(Arc::new(bam::Index::Csi(noodles_csi::fs::read(p)?))))
                    }
                    Some(p) => Some(Index::Bam(Arc::new(bam::Index::Bai(bam::bai::fs::read(p)?)))),
                    None => None,
                };
                (AlignKind::Bam, header, index, ip)
            }
            SeqKind::Cram => {
                let mut r = cram::io::Reader::new(File::open(path)?);
                let header = r.read_header()?;
                let ip = find_index(path, &["crai"]);
                let index = match &ip {
                    Some(p) => Some(Index::Cram(Arc::new(cram::crai::fs::read(p)?))),
                    None => None,
                };
                (AlignKind::Cram, header, index, ip)
            }
            SeqKind::Fasta => return Err(SeqError::Io(io::Error::new(io::ErrorKind::InvalidInput, "not an alignment"))),
        };
        let contigs: Vec<Contig> = header
            .reference_sequences()
            .iter()
            .map(|(name, rs)| {
                let name = name.to_string();
                let chrom = main_chrom(&name);
                Contig { name, length: rs.length().get() as u64, chrom }
            })
            .collect();
        let sorted = sort_order(&header).is_none_or(|s| s == "coordinate");
        let repository = match reference {
            Some(p) => fasta::Repository::new(RefAdapter { inner: Some(fasta::repository::adapters::IndexedReader::new(open_reference(p)?)) }),
            None => fasta::Repository::new(RefAdapter { inner: None }),
        };
        Ok(AlignmentFile {
            path: path.to_path_buf(),
            kind,
            header: Arc::new(header),
            contigs,
            index,
            repository,
            reference_path: reference.map(Path::to_path_buf),
            index_path,
            sorted,
        })
    }

    pub fn is_indexed(&self) -> bool {
        self.index.is_some()
    }

    pub fn build(&self) -> Build {
        build_from_contigs(&self.contigs)
    }

    /// The contig of a chromosome in this file.
    pub fn contig(&self, chrom: Chrom) -> Option<(usize, &Contig)> {
        self.contigs.iter().enumerate().find(|(_, c)| c.chrom == Some(chrom))
    }

    /// Reference base at a 1-based position, when a reference FASTA was given.
    pub fn reference_base(&self, seq: &fasta::record::Sequence, pos: u32) -> Option<u8> {
        let p = noodles_core::Position::new(pos as usize)?;
        seq.get(p).map(|b| b.to_ascii_uppercase())
    }

    /// The whole reference sequence of a contig (CRAM with a FASTA only).
    pub fn reference_sequence(&self, contig: &str) -> Option<Arc<fasta::record::Sequence>> {
        self.reference_path.as_ref()?;
        self.repository.get(contig.as_bytes())?.ok()
    }

    /// Frees the reference sequences read so far (one chromosome is ~250 MB).
    pub fn forget_reference(&self) {
        self.repository.clear();
    }

    /// A reader of its own for one thread.
    pub fn reader(&self) -> Result<RegionReader, SeqError> {
        Ok(match self.kind {
            AlignKind::Bam => {
                let mut r = bam::io::Reader::new(File::open(&self.path)?);
                r.read_header()?;
                RegionReader::Bam(r, bam::Record::default())
            }
            AlignKind::Cram => {
                let mut r = cram::io::reader::Builder::default().set_reference_sequence_repository(self.repository.clone()).build_from_path(&self.path)?;
                r.read_header()?;
                RegionReader::Cram(r)
            }
        })
    }

    /// Reads that overlap `start..=end` of a contig (with the index).
    pub fn for_each_in(&self, rr: &mut RegionReader, contig: &str, start: u32, end: u32, f: &mut dyn FnMut(&Read) -> bool) -> Result<(), SeqError> {
        self.for_each_in_with(rr, contig, start, end, false, f)
    }

    /// The same, and with `keep_all` also the reads that are unmapped (placed next to their
    /// mate), secondary or supplementary: only duplicates and reads that failed the
    /// sequencer's checks are left out. For typing genes (HLA) whose reads align badly.
    pub fn for_each_in_with(&self, rr: &mut RegionReader, contig: &str, start: u32, end: u32, keep_all: bool, f: &mut dyn FnMut(&Read) -> bool) -> Result<(), SeqError> {
        let region = noodles_core::Region::new(
            contig,
            noodles_core::Position::new(start.max(1) as usize).unwrap()..=noodles_core::Position::new(end.max(start).max(1) as usize).unwrap(),
        );
        let mut read = Read::default();
        match (rr, &self.index) {
            (RegionReader::Bam(r, rec), Some(Index::Bam(ix))) => {
                let mut q = r.query(&self.header, ix.as_ref(), &region)?;
                while q.read_record(rec)? != 0 {
                    from_bam(rec, &mut read, keep_all)?;
                    if !f(&read) {
                        break;
                    }
                }
            }
            (RegionReader::Cram(r), Some(Index::Cram(ix))) => {
                let q = r.query(&self.header, ix.as_ref(), &region).map_err(map_cram)?;
                for rec in q.records() {
                    let rec = rec.map_err(map_cram)?;
                    from_buf(&rec, &mut read, keep_all);
                    if !f(&read) {
                        break;
                    }
                }
            }
            _ => return Err(SeqError::Io(io::Error::other("no index"))),
        }
        Ok(())
    }

    /// Every read of the file in order, with the contig index; `at` gets the share of the
    /// file read (0-1) from time to time.
    pub fn for_each_all(&self, f: &mut dyn FnMut(usize, &Read) -> bool, at: &mut dyn FnMut(f64)) -> Result<(), SeqError> {
        let size = std::fs::metadata(&self.path)?.len().max(1) as f64;
        let mut read = Read::default();
        let mut n = 0u64;
        match self.kind {
            AlignKind::Bam => {
                let workers = std::thread::available_parallelism().map(|n| n.get().min(8)).unwrap_or(2);
                let mt = noodles_bgzf::io::MultithreadedReader::with_worker_count(std::num::NonZero::new(workers).unwrap(), File::open(&self.path)?);
                let mut r = bam::io::Reader::from(mt);
                r.read_header()?;
                let mut rec = bam::Record::default();
                while r.read_record(&mut rec)? != 0 {
                    n += 1;
                    let Some(id) = rec.reference_sequence_id().transpose()? else { continue };
                    from_bam(&rec, &mut read, false)?;
                    if !f(id, &read) {
                        break;
                    }
                    if n % 100_000 == 0 {
                        at(r.get_ref().position() as f64 / size);
                    }
                }
            }
            AlignKind::Cram => {
                let mut r = cram::io::reader::Builder::default().set_reference_sequence_repository(self.repository.clone()).build_from_path(&self.path)?;
                r.read_header()?;
                let header = self.header.clone();
                let mut records = r.records(&header);
                for rec in records.by_ref() {
                    let rec = rec.map_err(map_cram)?;
                    n += 1;
                    let Some(id) = rec.reference_sequence_id() else { continue };
                    from_buf(&rec, &mut read, false);
                    if !f(id, &read) {
                        break;
                    }
                    if n % 100_000 == 0 {
                        at(f64::NAN);
                    }
                }
            }
        }
        Ok(())
    }

    /// Compressed bytes the index gives to each contig (a measure of how many reads it has),
    /// when the index says so.
    pub fn bytes_per_contig(&self) -> Option<Vec<u64>> {
        match &self.index {
            Some(Index::Cram(ix)) => {
                let mut v = vec![0u64; self.contigs.len()];
                for r in ix.iter() {
                    if let Some(id) = r.reference_sequence_id()
                        && id < v.len()
                    {
                        v[id] += r.slice_length();
                    }
                }
                Some(v)
            }
            _ => None,
        }
    }
}

fn map_cram(e: io::Error) -> SeqError {
    if is_needs_reference(&e) {
        SeqError::NeedsReference
    } else if e.to_string().contains("checksum mismatch") || e.to_string().contains("the reference FASTA has no") {
        SeqError::ReferenceMismatch(e.to_string())
    } else {
        SeqError::Io(e)
    }
}

pub(crate) fn map_io(e: SeqError) -> SeqError {
    match e {
        SeqError::Io(e) => map_cram(e),
        other => other,
    }
}

pub enum RegionReader {
    Bam(bam::io::Reader<noodles_bgzf::io::Reader<File>>, bam::Record),
    Cram(cram::io::Reader<File>),
}

/// `1`..`22`, `X`, `Y`, `MT` with or without `chr`; never the alternative contigs.
pub fn main_chrom(name: &str) -> Option<Chrom> {
    let n = name.strip_prefix("chr").or_else(|| name.strip_prefix("Chr")).unwrap_or(name);
    match n {
        "X" => Some(Chrom::X),
        "Y" => Some(Chrom::Y),
        "M" | "MT" => Some(Chrom::MT),
        _ => n.parse::<u8>().ok().filter(|k| (1..=22).contains(k)).and_then(Chrom::autosome),
    }
}

fn sort_order(header: &sam::Header) -> Option<String> {
    use sam::header::record::value::map::header::tag;
    let h = header.header()?;
    h.other_fields().get(&tag::SORT_ORDER).map(|v| v.to_string())
}

fn kind_op(k: Kind, n: u32) -> Op {
    match k {
        Kind::Match | Kind::SequenceMatch | Kind::SequenceMismatch => Op::Match(n),
        Kind::Insertion | Kind::SoftClip => Op::ReadOnly(n),
        Kind::Deletion | Kind::Skip => Op::RefOnly(n),
        Kind::HardClip | Kind::Pad => Op::Nothing,
    }
}

fn flags_skip(f: sam::alignment::record::Flags) -> bool {
    f.is_unmapped() || f.is_secondary() || f.is_supplementary() || f.is_qc_fail() || f.is_duplicate()
}

/// Unmapped, but not a secondary, supplementary, failing or duplicate record.
fn unmapped_only(f: sam::alignment::record::Flags) -> bool {
    f.is_unmapped() && !(f.is_secondary() || f.is_supplementary() || f.is_qc_fail() || f.is_duplicate())
}

fn flags_skip_kept(f: sam::alignment::record::Flags) -> bool {
    f.is_qc_fail() || f.is_duplicate()
}

fn from_bam(rec: &bam::Record, out: &mut Read, keep_all: bool) -> io::Result<()> {
    out.clear();
    let flags = rec.flags();
    out.skip = if keep_all { flags_skip_kept(flags) } else { flags_skip(flags) };
    if out.skip {
        if unmapped_only(flags) {
            out.unmapped = true;
            out.seq.extend(rec.sequence().iter());
            out.qual.extend_from_slice(rec.quality_scores().as_bytes());
        }
        return Ok(());
    }
    out.start = rec.alignment_start().transpose()?.map(|p| p.get() as u32).unwrap_or(0);
    out.mapq = rec.mapping_quality().map(|m| m.get()).unwrap_or(0);
    out.first_segment = flags.is_first_segment();
    if flags.is_segmented() && !flags.is_mate_unmapped() {
        let same = rec.mate_reference_sequence_id().transpose()? == rec.reference_sequence_id().transpose()?;
        if same {
            out.mate_start = rec.mate_alignment_start().transpose()?.map(|p| p.get() as u32);
        }
    }
    for op in rec.cigar().iter() {
        let op = op?;
        out.ops.push(kind_op(op.kind(), op.len() as u32));
    }
    out.seq.extend(rec.sequence().iter());
    out.qual.extend_from_slice(rec.quality_scores().as_bytes());
    Ok(())
}

fn from_buf(rec: &sam::alignment::RecordBuf, out: &mut Read, keep_all: bool) {
    out.clear();
    let flags = rec.flags();
    out.skip = if keep_all { flags_skip_kept(flags) } else { flags_skip(flags) };
    if out.skip {
        if unmapped_only(flags) {
            out.unmapped = true;
            out.seq.extend_from_slice(rec.sequence().as_ref());
            out.qual.extend_from_slice(rec.quality_scores().as_ref());
        }
        return;
    }
    out.start = rec.alignment_start().map(|p| p.get() as u32).unwrap_or(0);
    out.mapq = rec.mapping_quality().map(|m| m.get()).unwrap_or(0);
    out.first_segment = flags.is_first_segment();
    if flags.is_segmented() && !flags.is_mate_unmapped() && rec.mate_reference_sequence_id() == rec.reference_sequence_id() {
        out.mate_start = rec.mate_alignment_start().map(|p| p.get() as u32);
    }
    for op in rec.cigar().as_ref() {
        out.ops.push(kind_op(op.kind(), op.len() as u32));
    }
    out.seq.extend_from_slice(rec.sequence().as_ref());
    out.qual.extend_from_slice(rec.quality_scores().as_ref());
}
