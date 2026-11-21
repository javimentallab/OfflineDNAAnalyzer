//! The present-day people of the data sets the Estonian Biocentre (Institute of Genomics,
//! University of Tartu) publishes at <https://evolbio.ut.ee/>: about 2,100 people of some 200
//! populations, genotyped on Illumina arrays (610K to 1M) and given on GRCh37, in PLINK files,
//! one set per paper. They are many of the peoples the AADR Human Origins set lacks or has few
//! of (Portugal, Germany, Sweden, Slovakia, Slovenia, the Balkans, Greece by region, the
//! peoples of Russia, the Caucasus, Central Asia, Afghanistan, India, Southeast Asia,
//! Greenland). The Ancestry section adds them to the reference by country (`dna-ancestry`,
//! module `ebc`).
//!
//! # Who is kept
//!
//! The files name each person only by a sample id (`Portugal12`, `GreeceKos4`, `100218`…).
//! The table `data/ebc_samples.tsv` says who each one is, from those ids and the sample lists
//! the papers publish: their population, country and place. People the table does not name
//! are left out (ancient people, populations the papers do not identify). A person in two
//! sets (the same id, or the same genotypes under another id) is kept once, with the set that
//! read most of their genome.
//!
//! # Files (folder `<id>.dataset`)
//!
//! The same three files as the AADR Human Origins set (`aadr_ho`), so that both are read the
//! same way: `people.tsv`, `sites.bin`, `genotypes.bin` (see `aadr_ho`). Every person is
//! diploid; the genetic id is `<set>:<sample id>` and the publication, the paper of its set.
//!
//! Positions kept: autosomal, both alleles A/C/G/T and not A/T or C/G (the sets have none),
//! with the same two alleles in every set that reads them, read by the sets of at least
//! `MIN_COVERAGE` of the people kept, and both alleles common (`aadr_ho::MIN_MAF`) among them.

use crate::aadr_ho::{self, Person};
use crate::catalog::{Importer, Kind, Section, Source, VersionProbe};
use crate::import::{today, ImportError};
use crate::store::{Installed, Store};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// One PLINK data set of the Estonian Biocentre.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    /// Name used by the table of samples.
    pub name: &'static str,
    /// Folder and file stem on evolbio.ut.ee.
    pub folder: &'static str,
    pub stem: &'static str,
    /// Paper to cite.
    pub paper: &'static str,
}

/// The data sets with present-day people, in the order of `PARTS`. Left out: the sets of
/// ancient people (Saag 2019 and 2021, Järve 2019, Saupe 2021, Aneli 2025…), those whose
/// people the program cannot name (Eichstaedt 2017) and two sets of one and four people
/// already in others (Pathak 2018 v1.1, Tambets 2018 650K).
pub const SETS: &[Set] = &[
    Set { name: "Ongaro_2019", folder: "Ongaro_2019", stem: "Ongaro_2019", paper: "Ongaro et al. 2019" },
    Set { name: "Tamm_2019", folder: "Tamm_2019", stem: "Tamm_2019", paper: "Tamm et al. 2019" },
    Set { name: "Tatte_2019", folder: "Tatte_2019", stem: "Tatte_2019", paper: "Tätte et al. 2019" },
    Set { name: "Tambets_et_al_2018_1M", folder: "Tambets2018", stem: "Tambets_et_al_2018_1M", paper: "Tambets et al. 2018" },
    Set { name: "Tambets_et_al_2018_610k", folder: "Tambets2018", stem: "Tambets_et_al_2018_610k", paper: "Tambets et al. 2018" },
    Set { name: "Tambets_et_al_2018_660k", folder: "Tambets2018", stem: "Tambets_et_al_2018_660k", paper: "Tambets et al. 2018" },
    Set { name: "Pathak_v1.0", folder: "Pathak2018", stem: "Pathak_v1.0", paper: "Pathak et al. 2018" },
    Set { name: "Parsi_data", folder: "parsi", stem: "Parsi_data", paper: "Chaubey et al. 2017" },
    Set { name: "SEA_730K", folder: "SEA", stem: "SEA_730K", paper: "Estonian Biocentre, Southeast Asia" },
    Set { name: "slavic_nomiss", folder: "slavic", stem: "slavic_nomiss", paper: "Kushniarevich et al. 2015" },
    Set { name: "america_public_nomiss", folder: "america", stem: "america_public_nomiss", paper: "Raghavan et al. 2015" },
    Set { name: "turkic", folder: "turkic", stem: "turkic", paper: "Yunusbayev et al. 2015" },
    Set { name: "arctic", folder: "arctic", stem: "arctic", paper: "Raghavan et al. 2014 (Science)" },
    Set { name: "balkan_geno003", folder: "balkan", stem: "balkan_geno003", paper: "Kovacevic et al. 2014" },
    Set { name: "new_data_in_paper", folder: "khazar", stem: "new_data_in_paper", paper: "Behar et al. 2013" },
    Set { name: "malta_new_data", folder: "malta", stem: "malta_new_data", paper: "Raghavan et al. 2014 (Nature)" },
    Set { name: "jew", folder: "jew", stem: "jew_paper_data_dbSNP-b131_pos-b37_1KG_strand", paper: "Behar et al. 2010" },
    Set { name: "india", folder: "india", stem: "india_paper_data_dbSNP-b131_pos-b37_1KG_strand", paper: "Metspalu et al. 2011" },
    Set { name: "munda", folder: "munda", stem: "munda_paper_data_dbSNP-b131_pos-b37_1KG_strand", paper: "Chaubey et al. 2011" },
    Set { name: "caucasus", folder: "caucasus", stem: "caucasus_paper_data_dbSNP-b131_pos-b37_1KG_strand", paper: "Yunusbayev et al. 2012" },
    Set { name: "sakha", folder: "sakha", stem: "sakha_paper_data_dbSNP-b131_pos-b37_1KG_strand", paper: "Fedorova et al. 2013" },
    Set { name: "afghan", folder: "afghan", stem: "afghan", paper: "Di Cristofaro et al. 2013" },
];

/// Three parts per set, in the order of `SETS`: positions (`.bim`), people (`.fam`) and
/// genotypes (`.bed`).
pub const PARTS: &[&str] = &[
    "https://evolbio.ut.ee/Ongaro_2019/Ongaro_2019.bim",
    "https://evolbio.ut.ee/Ongaro_2019/Ongaro_2019.fam",
    "https://evolbio.ut.ee/Ongaro_2019/Ongaro_2019.bed",
    "https://evolbio.ut.ee/Tamm_2019/Tamm_2019.bim",
    "https://evolbio.ut.ee/Tamm_2019/Tamm_2019.fam",
    "https://evolbio.ut.ee/Tamm_2019/Tamm_2019.bed",
    "https://evolbio.ut.ee/Tatte_2019/Tatte_2019.bim",
    "https://evolbio.ut.ee/Tatte_2019/Tatte_2019.fam",
    "https://evolbio.ut.ee/Tatte_2019/Tatte_2019.bed",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_1M.bim",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_1M.fam",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_1M.bed",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_610k.bim",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_610k.fam",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_610k.bed",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_660k.bim",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_660k.fam",
    "https://evolbio.ut.ee/Tambets2018/Tambets_et_al_2018_660k.bed",
    "https://evolbio.ut.ee/Pathak2018/Pathak_v1.0.bim",
    "https://evolbio.ut.ee/Pathak2018/Pathak_v1.0.fam",
    "https://evolbio.ut.ee/Pathak2018/Pathak_v1.0.bed",
    "https://evolbio.ut.ee/parsi/Parsi_data.bim",
    "https://evolbio.ut.ee/parsi/Parsi_data.fam",
    "https://evolbio.ut.ee/parsi/Parsi_data.bed",
    "https://evolbio.ut.ee/SEA/SEA_730K.bim",
    "https://evolbio.ut.ee/SEA/SEA_730K.fam",
    "https://evolbio.ut.ee/SEA/SEA_730K.bed",
    "https://evolbio.ut.ee/slavic/slavic_nomiss.bim",
    "https://evolbio.ut.ee/slavic/slavic_nomiss.fam",
    "https://evolbio.ut.ee/slavic/slavic_nomiss.bed",
    "https://evolbio.ut.ee/america/america_public_nomiss.bim",
    "https://evolbio.ut.ee/america/america_public_nomiss.fam",
    "https://evolbio.ut.ee/america/america_public_nomiss.bed",
    "https://evolbio.ut.ee/turkic/turkic.bim",
    "https://evolbio.ut.ee/turkic/turkic.fam",
    "https://evolbio.ut.ee/turkic/turkic.bed",
    "https://evolbio.ut.ee/arctic/arctic.bim",
    "https://evolbio.ut.ee/arctic/arctic.fam",
    "https://evolbio.ut.ee/arctic/arctic.bed",
    "https://evolbio.ut.ee/balkan/balkan_geno003.bim",
    "https://evolbio.ut.ee/balkan/balkan_geno003.fam",
    "https://evolbio.ut.ee/balkan/balkan_geno003.bed",
    "https://evolbio.ut.ee/khazar/new_data_in_paper.bim",
    "https://evolbio.ut.ee/khazar/new_data_in_paper.fam",
    "https://evolbio.ut.ee/khazar/new_data_in_paper.bed",
    "https://evolbio.ut.ee/malta/malta_new_data.bim",
    "https://evolbio.ut.ee/malta/malta_new_data.fam",
    "https://evolbio.ut.ee/malta/malta_new_data.bed",
    "https://evolbio.ut.ee/jew/jew_paper_data_dbSNP-b131_pos-b37_1KG_strand.bim",
    "https://evolbio.ut.ee/jew/jew_paper_data_dbSNP-b131_pos-b37_1KG_strand.fam",
    "https://evolbio.ut.ee/jew/jew_paper_data_dbSNP-b131_pos-b37_1KG_strand.bed",
    "https://evolbio.ut.ee/india/india_paper_data_dbSNP-b131_pos-b37_1KG_strand.bim",
    "https://evolbio.ut.ee/india/india_paper_data_dbSNP-b131_pos-b37_1KG_strand.fam",
    "https://evolbio.ut.ee/india/india_paper_data_dbSNP-b131_pos-b37_1KG_strand.bed",
    "https://evolbio.ut.ee/munda/munda_paper_data_dbSNP-b131_pos-b37_1KG_strand.bim",
    "https://evolbio.ut.ee/munda/munda_paper_data_dbSNP-b131_pos-b37_1KG_strand.fam",
    "https://evolbio.ut.ee/munda/munda_paper_data_dbSNP-b131_pos-b37_1KG_strand.bed",
    "https://evolbio.ut.ee/caucasus/caucasus_paper_data_dbSNP-b131_pos-b37_1KG_strand.bim",
    "https://evolbio.ut.ee/caucasus/caucasus_paper_data_dbSNP-b131_pos-b37_1KG_strand.fam",
    "https://evolbio.ut.ee/caucasus/caucasus_paper_data_dbSNP-b131_pos-b37_1KG_strand.bed",
    "https://evolbio.ut.ee/sakha/sakha_paper_data_dbSNP-b131_pos-b37_1KG_strand.bim",
    "https://evolbio.ut.ee/sakha/sakha_paper_data_dbSNP-b131_pos-b37_1KG_strand.fam",
    "https://evolbio.ut.ee/sakha/sakha_paper_data_dbSNP-b131_pos-b37_1KG_strand.bed",
    "https://evolbio.ut.ee/afghan/afghan.bim",
    "https://evolbio.ut.ee/afghan/afghan.fam",
    "https://evolbio.ut.ee/afghan/afghan.bed",
];

/// The catalogue entry (listed in `catalog::SOURCES`).
pub const SOURCE: Source = Source {
    id: "estonian_biocentre",
    kind: Kind::Populations,
    used_in: &[Section::Ancestry],
    later_in: &[],
    name: "Estonian Biocentre (present-day peoples)",
    publisher: "Estonian Biocentre and Institute of Genomics, University of Tartu",
    url: PARTS[0],
    md5_url: None,
    homepage: "https://evolbio.ut.ee/",
    licence: "Free for academic research; cite the original papers",
    licence_note: Some("noncommercial"),
    approx_download_mb: 790,
    approx_disk_mb: 150,
    importer: Importer::EstonianBiocentre,
    probe: VersionProbe::LastModified,
    required: false,
    build: None,
    language: None,
    parts: PARTS,
};

/// A position is kept when the sets that read it hold at least this share of the people.
pub const MIN_COVERAGE: f64 = 0.9;
/// Positions compared to find a person published twice (see `same_person`).
pub const FINGERPRINT_SITES: usize = 4_096;

const TABLE: &str = include_str!("../data/ebc_samples.tsv");

/// A population of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct Pop {
    pub group: &'static str,
    /// As the AADR names it ("Political Entity").
    pub country: &'static str,
    pub locality: &'static str,
    pub lat: f64,
    pub lon: f64,
}

struct Rule {
    set: &'static str,
    pattern: &'static str,
    /// None = left out.
    group: Option<&'static str>,
}

pub struct Table {
    pub pops: Vec<Pop>,
    rules: Vec<Rule>,
}

/// `*` matches any run of characters; case-sensitive.
pub fn glob(pat: &str, s: &str) -> bool {
    let parts: Vec<&str> = pat.split('*').collect();
    if parts.len() == 1 {
        return pat == s;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if s.len() < first.len() + last.len() || !s.starts_with(first) || !s.ends_with(last) {
        return false;
    }
    let mut rest = &s[first.len()..s.len() - last.len()];
    for p in &parts[1..parts.len() - 1] {
        match rest.find(p) {
            Some(i) => rest = &rest[i + p.len()..],
            None => return false,
        }
    }
    true
}

pub fn table() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut pops = Vec::new();
        let mut rules = Vec::new();
        let num = |s: &str| -> f64 { s.trim().parse().unwrap_or_else(|_| panic!("ebc_samples.tsv: number {s}")) };
        for line in TABLE.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let c: Vec<&'static str> = line.split('\t').collect();
            match c.as_slice() {
                ["pop", group, country, locality, lat, lon] => pops.push(Pop { group, country, locality, lat: num(lat), lon: num(lon) }),
                ["id", set, pattern, group] => rules.push(Rule { set, pattern, group: (*group != "-").then_some(*group) }),
                _ => panic!("ebc_samples.tsv: bad line {line}"),
            }
        }
        Table { pops, rules }
    })
}

impl Table {
    pub fn pop(&self, group: &str) -> Option<&Pop> {
        self.pops.iter().find(|p| p.group == group)
    }

    /// Who a person of a set is (family and sample id); None = not used.
    pub fn who(&self, set: &str, fid: &str, iid: &str) -> Option<&Pop> {
        let r = self.rules.iter().find(|r| r.set == set && (glob(r.pattern, iid) || glob(r.pattern, fid)))?;
        self.pop(r.group?)
    }
}

// ---- Genotypes compared to find a person published twice ----

/// A person's genotypes at some positions, packed: for each block of 64 positions, the
/// positions with 0, 1 and 2 copies.
#[derive(Clone, Debug, Default)]
pub struct Fingerprint {
    planes: Vec<[u64; 3]>,
}

impl Fingerprint {
    /// From genotypes (copies of one allele, 3 = no data), in the same order for everybody.
    pub fn new(genotypes: impl IntoIterator<Item = u8>) -> Fingerprint {
        let mut planes: Vec<[u64; 3]> = Vec::new();
        for (j, g) in genotypes.into_iter().enumerate() {
            if j % 64 == 0 {
                planes.push([0; 3]);
            }
            if g < 3 {
                planes.last_mut().unwrap()[g as usize] |= 1 << (j % 64);
            }
        }
        Fingerprint { planes }
    }

    /// Positions both have, and of them those where the genotypes differ.
    pub fn compare(&self, o: &Fingerprint) -> (u32, u32) {
        let (mut both, mut same) = (0u32, 0u32);
        for (a, b) in self.planes.iter().zip(&o.planes) {
            let called = (a[0] | a[1] | a[2]) & (b[0] | b[1] | b[2]);
            both += called.count_ones();
            same += ((a[0] & b[0]) | (a[1] & b[1]) | (a[2] & b[2])).count_ones();
        }
        (both, both - same)
    }

    /// Positions with data.
    pub fn called(&self) -> u32 {
        self.planes.iter().map(|a| (a[0] | a[1] | a[2]).count_ones()).sum()
    }
}

/// The same person: at least 300 positions in common, and at most 3 % of them different.
/// Two unrelated people differ at about half of common positions, a parent and a child at a
/// quarter; the same person on two arrays, at well under 1 %.
pub fn same_person(a: &Fingerprint, b: &Fingerprint) -> bool {
    // Most pairs are different people: stop as soon as they clearly differ.
    let (mut both, mut diff) = (0u32, 0u32);
    for (x, y) in a.planes.iter().zip(&b.planes) {
        let called = (x[0] | x[1] | x[2]) & (y[0] | y[1] | y[2]);
        both += called.count_ones();
        diff += called.count_ones() - ((x[0] & y[0]) | (x[1] & y[1]) | (x[2] & y[2])).count_ones();
        if both >= 64 && diff as f64 > 0.15 * both as f64 {
            return false;
        }
    }
    both >= 300 && (diff as f64) <= 0.03 * both as f64
}

// ---- Reading PLINK files ----

fn base(s: &str) -> u8 {
    match s {
        "A" => 0,
        "C" => 1,
        "G" => 2,
        "T" => 3,
        "0" => NONE,
        _ => BAD,
    }
}
const NONE: u8 = 254;
const BAD: u8 = 255;

/// How the copies of a site's counted allele come from a PLINK genotype.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ori {
    /// The counted allele is the first allele of the `.bim` (copies of A1).
    A1,
    /// It is the second one (2 - copies of A1).
    A2,
}

/// Copies of the counted allele from a PLINK 2-bit code (00 hom A1, 01 missing, 10 het,
/// 11 hom A2), 3 = missing.
#[inline]
fn copies(code: u8, ori: Ori) -> u8 {
    let a1 = match code {
        0b00 => 2,
        0b10 => 1,
        0b11 => 0,
        _ => return 3,
    };
    match ori {
        Ori::A1 => a1,
        Ori::A2 => 2 - a1,
    }
}

fn read_fam(path: &Path) -> Result<Vec<(String, String)>, ImportError> {
    let mut out = Vec::new();
    for line in BufReader::new(File::open(path)?).lines() {
        let line = line?;
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        if f.len() < 2 {
            return Err(ImportError::Format("an Estonian Biocentre sample list (.fam)"));
        }
        out.push((f[0].to_string(), f[1].to_string()));
    }
    Ok(out)
}

/// Each line of a `.bim`: chromosome (0 = not an autosome), position, A1, A2.
fn for_each_bim(path: &Path, mut f: impl FnMut(usize, u8, u32, u8, u8)) -> Result<usize, ImportError> {
    let mut n = 0;
    for line in BufReader::with_capacity(1 << 20, File::open(path)?).lines() {
        let line = line?;
        let c: Vec<&str> = line.split_whitespace().collect();
        if c.is_empty() {
            continue;
        }
        if c.len() < 6 {
            return Err(ImportError::Format("an Estonian Biocentre position list (.bim)"));
        }
        let chrom: u8 = c[0].parse().ok().filter(|x| (1..=22).contains(x)).unwrap_or(0);
        let pos: u32 = c[3].parse().unwrap_or(0);
        f(n, if pos == 0 { 0 } else { chrom }, pos, base(c[4]), base(c[5]));
        n += 1;
    }
    Ok(n)
}

/// A set as the importer reads it.
struct Input {
    bim: PathBuf,
    bed: PathBuf,
    bytes_per_row: usize,
    /// Kept people: their place in the file and who they are.
    people: Vec<(usize, Person)>,
}

const BED_MAGIC: [u8; 3] = [0x6c, 0x1b, 0x01];

fn open_inputs(downloaded: &[PathBuf]) -> Result<Vec<Input>, ImportError> {
    let t = table();
    let mut out = Vec::new();
    for (k, set) in SETS.iter().enumerate() {
        let (bim, fam, bed) = (&downloaded[3 * k], &downloaded[3 * k + 1], &downloaded[3 * k + 2]);
        let samples = read_fam(fam)?;
        let bytes_per_row = samples.len().div_ceil(4);
        let mut head = [0u8; 3];
        File::open(bed)?.read_exact(&mut head)?;
        if head != BED_MAGIC {
            return Err(ImportError::Format("an Estonian Biocentre genotype file (.bed, SNP-major)"));
        }
        let people = samples
            .iter()
            .enumerate()
            .filter_map(|(i, (fid, iid))| {
                let p = t.who(set.name, fid, iid)?;
                Some((
                    i,
                    Person {
                        individual_id: iid.clone(),
                        genetic_id: format!("{}:{}", set.name, iid),
                        group: p.group.to_string(),
                        country: p.country.to_string(),
                        locality: p.locality.to_string(),
                        lat: Some(p.lat),
                        lon: Some(p.lon),
                        data_type: "Illumina".into(),
                        diploid: true,
                        snps: 0,
                        publication: set.paper.to_string(),
                    },
                ))
            })
            .collect();
        out.push(Input { bim: bim.clone(), bed: bed.clone(), bytes_per_row, people });
    }
    Ok(out)
}

fn key(chrom: u8, pos: u32) -> u64 {
    ((chrom as u64) << 32) | pos as u64
}

/// The two alleles of a site, sorted, and whether the sets agree on them.
#[derive(Clone, Copy)]
struct Acc {
    lo: u8,
    hi: u8,
    conflict: bool,
    /// People of the sets that read it.
    people: u32,
}

/// Orientation of a `.bim` line for a site with alleles (`lo` counted as alt, `hi` ref), or
/// None if its alleles do not fit (also on the other strand).
fn orient(a1: u8, a2: u8, refb: u8, alt: u8) -> Option<Ori> {
    for (x, y) in [(a1, a2), (comp(a1), comp(a2))] {
        if x == alt && (y == refb || y == NONE) {
            return Some(Ori::A1);
        }
        if y == alt && (x == refb || x == NONE) {
            return Some(Ori::A2);
        }
        if x == NONE && y == refb {
            return Some(Ori::A1);
        }
        if x == refb && y == NONE {
            return Some(Ori::A2);
        }
    }
    None
}

fn comp(b: u8) -> u8 {
    if b < 4 {
        3 - b
    } else {
        b
    }
}

/// What the import found, for developer tools.
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub people_named: usize,
    pub duplicates: usize,
    pub people: usize,
    pub sites_seen: usize,
    pub sites_covered: usize,
    pub sites: usize,
}

/// Import a download: the parts in the order of `PARTS`. The downloads are removed once it is
/// installed.
pub fn import(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    if downloaded.len() != PARTS.len() {
        return Err(ImportError::Format("the Estonian Biocentre data sets (three files each)"));
    }
    let final_dir = store.data_path(s.id);
    let tmp = final_dir.with_extension("dataset.tmp");
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
    let stats = match build(&tmp, downloaded, MIN_COVERAGE, on_progress, cancelled) {
        Ok(x) => x,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
    };
    if final_dir.exists() {
        std::fs::remove_dir_all(&final_dir)?;
    }
    std::fs::rename(&tmp, &final_dir)?;
    let disk: u64 = std::fs::read_dir(&final_dir)?.filter_map(|e| e.ok()?.metadata().ok()).map(|m| m.len()).sum();
    let info = Installed { version: version.to_string(), installed_at: today(), disk_bytes: disk, rows: stats.people as u64, schema: s.importer.schema() };
    store.mark_installed(s.id, info.clone())?;
    for f in downloaded {
        let _ = std::fs::remove_file(f);
    }
    Ok(info)
}

/// Write the dataset into `dir` (developer tools try other coverages).
pub fn build(dir: &Path, downloaded: &[PathBuf], min_coverage: f64, on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<Stats, ImportError> {
    let mut inputs = open_inputs(downloaded)?;
    let mut stats = Stats { people_named: inputs.iter().map(|x| x.people.len()).sum(), ..Default::default() };
    if stats.people_named == 0 {
        return Err(ImportError::Format("the Estonian Biocentre data sets (nobody named)"));
    }

    // Sites: the alleles every set gives them and how many people read them.
    let mut acc: HashMap<u64, Acc> = HashMap::new();
    for inp in &inputs {
        let mut seen_here: std::collections::HashSet<u64> = std::collections::HashSet::new();
        let n_people = inp.people.len() as u32;
        for_each_bim(&inp.bim, |_, chrom, pos, a1, a2| {
            if chrom == 0 || a1 == BAD || a2 == BAD || !seen_here.insert(key(chrom, pos)) {
                return;
            }
            let e = acc.entry(key(chrom, pos)).or_insert(Acc { lo: NONE, hi: NONE, conflict: false, people: 0 });
            e.people += n_people;
            if a1 == NONE || a2 == NONE {
                // One allele only (nobody of this set carries the other): checked below.
                return;
            }
            let (lo, hi) = (a1.min(a2), a1.max(a2));
            if lo == hi || lo + hi == 3 {
                e.conflict = true;
            } else if e.lo == NONE {
                (e.lo, e.hi) = (lo, hi);
            } else if (e.lo, e.hi) != (lo, hi) && (comp(lo).min(comp(hi)), comp(lo).max(comp(hi))) != (e.lo, e.hi) {
                e.conflict = true;
            }
        })?;
    }
    stats.sites_seen = acc.len();
    on_progress(1);
    if cancelled() {
        return Err(ImportError::Cancelled);
    }

    // Each set's lines for the sites kept (an allele of a one-allele line must fit too).
    let total = stats.people_named as f64;
    let mut sites: Vec<(u64, u8, u8)> = acc.iter().filter(|(_, a)| !a.conflict && a.lo != NONE && a.people as f64 >= min_coverage * total).map(|(k, a)| (*k, a.hi, a.lo)).collect();
    drop(acc);
    sites.sort_unstable_by_key(|s| s.0);
    stats.sites_covered = sites.len();
    let index: HashMap<u64, u32> = sites.iter().enumerate().map(|(i, s)| (s.0, i as u32)).collect();
    // Per set: (site, row in the file, orientation), sorted by site.
    let mut lines: Vec<Vec<(u32, u32, Ori)>> = Vec::with_capacity(inputs.len());
    for inp in &inputs {
        let mut v: Vec<(u32, u32, Ori)> = Vec::new();
        for_each_bim(&inp.bim, |row, chrom, pos, a1, a2| {
            if chrom == 0 {
                return;
            }
            if let Some(&j) = index.get(&key(chrom, pos)) {
                let (_, r, a) = sites[j as usize];
                if let Some(o) = orient(a1, a2, r, a) {
                    v.push((j, row as u32, o));
                }
            }
        })?;
        v.sort_unstable_by_key(|x| x.0);
        v.dedup_by_key(|x| x.0);
        let len = std::fs::metadata(&inp.bed)?.len();
        let rows = v.iter().map(|x| x.1 as u64 + 1).max().unwrap_or(0);
        if len < 3 + rows * inp.bytes_per_row as u64 {
            return Err(ImportError::Format("an Estonian Biocentre genotype file (.bed, size)"));
        }
        lines.push(v);
    }
    on_progress(2);

    // People published twice: the same id in two sets, or the same genotypes.
    let step = (sites.len() / FINGERPRINT_SITES).max(1);
    let probe: Vec<u32> = (0..sites.len() as u32).step_by(step).collect();
    let mut prints: Vec<(usize, usize, Fingerprint)> = Vec::new();
    for (k, inp) in inputs.iter().enumerate() {
        let mut g = vec![vec![3u8; probe.len()]; inp.people.len()];
        let mut file = File::open(&inp.bed)?;
        let mut row = vec![0u8; inp.bytes_per_row];
        let mut li = 0;
        for (pi, &j) in probe.iter().enumerate() {
            while li < lines[k].len() && lines[k][li].0 < j {
                li += 1;
            }
            let Some(&(site, r, o)) = lines[k].get(li) else { break };
            if site != j {
                continue;
            }
            file.seek(SeekFrom::Start(3 + r as u64 * inp.bytes_per_row as u64))?;
            file.read_exact(&mut row)?;
            for (q, (i, _)) in inp.people.iter().enumerate() {
                g[q][pi] = copies((row[i / 4] >> (2 * (i % 4))) & 3, o);
            }
        }
        for (q, gq) in g.into_iter().enumerate() {
            prints.push((k, q, Fingerprint::new(gq)));
        }
    }
    let mut drop_person: Vec<Vec<bool>> = inputs.iter().map(|x| vec![false; x.people.len()]).collect();
    let calls: Vec<u32> = prints.iter().map(|p| p.2.called()).collect();
    for a in 0..prints.len() {
        for b in a + 1..prints.len() {
            let (ka, qa, fa) = &prints[a];
            let (kb, qb, fb) = &prints[b];
            if drop_person[*ka][*qa] || drop_person[*kb][*qb] {
                continue;
            }
            let same_id = inputs[*ka].people[*qa].1.individual_id == inputs[*kb].people[*qb].1.individual_id;
            if same_id || same_person(fa, fb) {
                // Keep the one with more of the genome read (the first one if equal).
                if calls[b] > calls[a] {
                    drop_person[*ka][*qa] = true;
                } else {
                    drop_person[*kb][*qb] = true;
                }
            }
        }
    }
    stats.duplicates = drop_person.iter().flatten().filter(|&&x| x).count();
    for (inp, d) in inputs.iter_mut().zip(&drop_person) {
        let mut i = 0;
        inp.people.retain(|_| {
            i += 1;
            !d[i - 1]
        });
    }
    let n: usize = inputs.iter().map(|x| x.people.len()).sum();
    stats.people = n;
    on_progress(3);

    // Genotypes, a chromosome at a time: each set's rows for it, then one row per site.
    let row_len = n.div_ceil(4);
    let mut out = BufWriter::with_capacity(1 << 22, File::create(dir.join(aadr_ho::GENOTYPES))?);
    out.write_all(aadr_ho::GENO_MAGIC)?;
    out.write_all(&[0u8; 8])?;
    let mut kept_sites: Vec<aadr_ho::Site> = Vec::new();
    let mut snps = vec![0u32; n];
    let mut row = vec![0u8; row_len];
    let mut cursor = vec![0usize; inputs.len()];
    for chrom in 1..=22u8 {
        if cancelled() {
            return Err(ImportError::Cancelled);
        }
        let a = sites.partition_point(|s| (s.0 >> 32) < chrom as u64) as u32;
        let b = sites.partition_point(|s| (s.0 >> 32) <= chrom as u64) as u32;
        // Each set's bytes for this chromosome (from its first to its last row).
        let mut chunks: Vec<(u64, Vec<u8>, &[(u32, u32, Ori)])> = Vec::new();
        for (k, inp) in inputs.iter().enumerate() {
            let start = lines[k][cursor[k]..].partition_point(|x| x.0 < a) + cursor[k];
            let end = lines[k][start..].partition_point(|x| x.0 < b) + start;
            cursor[k] = end;
            let mine = &lines[k][start..end];
            let (lo, hi) = mine.iter().fold((u32::MAX, 0u32), |(lo, hi), x| (lo.min(x.1), hi.max(x.1)));
            if mine.is_empty() {
                chunks.push((0, Vec::new(), mine));
                continue;
            }
            let mut buf = vec![0u8; (hi - lo + 1) as usize * inp.bytes_per_row];
            let mut f = File::open(&inp.bed)?;
            f.seek(SeekFrom::Start(3 + lo as u64 * inp.bytes_per_row as u64))?;
            f.read_exact(&mut buf)?;
            chunks.push((lo as u64, buf, mine));
        }
        let mut at = vec![0usize; inputs.len()];
        for j in a..b {
            row.iter_mut().for_each(|x| *x = 0xFF);
            let (mut alt, mut called) = (0u32, 0u32);
            let mut person = 0usize;
            let mut values: Vec<(usize, u8)> = Vec::new();
            for (k, inp) in inputs.iter().enumerate() {
                let (lo, buf, mine) = &chunks[k];
                while at[k] < mine.len() && mine[at[k]].0 < j {
                    at[k] += 1;
                }
                let here = mine.get(at[k]).filter(|x| x.0 == j);
                for (i, _) in &inp.people {
                    let g = match here {
                        Some(&(_, r, o)) => {
                            let off = (r as u64 - lo) as usize * inp.bytes_per_row;
                            copies((buf[off + i / 4] >> (2 * (i % 4))) & 3, o)
                        }
                        None => 3,
                    };
                    if g < 3 {
                        alt += g as u32;
                        called += 2;
                        values.push((person, g));
                    }
                    person += 1;
                }
            }
            if called == 0 {
                continue;
            }
            let af = alt as f64 / called as f64;
            if !(aadr_ho::MIN_MAF..=1.0 - aadr_ho::MIN_MAF).contains(&af) {
                continue;
            }
            for (p, g) in values {
                row[p >> 2] &= !(3 << (2 * (p & 3)));
                row[p >> 2] |= g << (2 * (p & 3));
                snps[p] += 1;
            }
            // Padding of the last byte: "no data".
            out.write_all(&row)?;
            let (k, r, alt_b) = sites[j as usize];
            kept_sites.push(aadr_ho::Site { chrom: (k >> 32) as u8, pos: k as u32, reference: r, alt: alt_b });
        }
        on_progress(3 + chrom as u64);
    }
    out.flush()?;
    let mut f = out.into_inner().map_err(|e| e.into_error())?;
    f.seek(SeekFrom::Start(8))?;
    f.write_all(&(n as u32).to_le_bytes())?;
    f.write_all(&(kept_sites.len() as u32).to_le_bytes())?;
    drop(f);
    aadr_ho::write_sites(&dir.join(aadr_ho::SITES), &kept_sites)?;
    let mut people: Vec<Person> = Vec::with_capacity(n);
    for inp in inputs {
        people.extend(inp.people.into_iter().map(|(_, p)| p));
    }
    for (p, s) in people.iter_mut().zip(snps) {
        p.snps = s;
    }
    aadr_ho::write_people(&dir.join(aadr_ho::PEOPLE), &people)?;
    stats.sites = kept_sites.len();
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_follow_the_sets() {
        assert_eq!(PARTS.len(), 3 * SETS.len());
        for (k, s) in SETS.iter().enumerate() {
            for (j, ext) in ["bim", "fam", "bed"].iter().enumerate() {
                assert_eq!(PARTS[3 * k + j], format!("https://evolbio.ut.ee/{}/{}.{}", s.folder, s.stem, ext));
            }
        }
        assert!(crate::catalog::source("estonian_biocentre").is_some());
    }

    #[test]
    fn the_table_names_people() {
        let t = table();
        for r in &t.rules {
            assert!(SETS.iter().any(|s| s.name == r.set), "unknown set {}", r.set);
            if let Some(g) = r.group {
                assert!(t.pop(g).is_some(), "no pop line for {g}");
            }
        }
        let mut groups: Vec<&str> = t.pops.iter().map(|p| p.group).collect();
        let n = groups.len();
        groups.sort();
        groups.dedup();
        assert_eq!(groups.len(), n, "repeated population");
        assert_eq!(t.who("Tamm_2019", "Portugal12", "Portugal12").map(|p| p.country), Some("Portugal"));
        assert_eq!(t.who("Parsi_data", "India_Parsi", "ParsiZ177").map(|p| p.group), Some("Parsi_India"));
        assert_eq!(t.who("turkic", "tatarmishar5", "tatarmishar5").map(|p| p.group), Some("Tatar_Mishar"));
        assert_eq!(t.who("jew", "Romanian_Jew_2", "Romanian_Jew_2").map(|p| p.group), Some("Jew_Ashkenazi"));
        assert_eq!(t.who("jew", "Romania3", "Romania3").map(|p| p.group), Some("Romanian"));
        assert_eq!(t.who("jew", "Indian_Jew_6", "Indian_Jew_6"), None);
        assert_eq!(t.who("new_data_in_paper", "GRC12118082", "GRC12118082"), None);
        assert!(glob("DAG*_lak", "DAG397_lak") && !glob("DAG*_lak", "DAG397") && glob("*-Sicily*", "W-Sicily3"));
    }

    #[test]
    fn fingerprints_find_the_same_person() {
        let a: Vec<u8> = (0..1000).map(|j| ((j * 7) % 3) as u8).collect();
        let mut b = a.clone();
        for j in (0..1000).step_by(100) {
            b[j] = (b[j] + 1) % 3;
        }
        let c: Vec<u8> = (0..1000).map(|j| ((j * 5 + 1) % 3) as u8).collect();
        let fa = Fingerprint::new(a.iter().copied());
        assert!(same_person(&fa, &Fingerprint::new(b)));
        assert!(!same_person(&fa, &Fingerprint::new(c)));
        // Too few positions in common.
        let few: Vec<u8> = a.iter().enumerate().map(|(j, &g)| if j < 200 { g } else { 3 }).collect();
        assert!(!same_person(&fa, &Fingerprint::new(few)));
    }

    #[test]
    fn orientations() {
        // Site A/G with G counted.
        assert_eq!(orient(2, 0, 0, 2), Some(Ori::A1));
        assert_eq!(orient(0, 2, 0, 2), Some(Ori::A2));
        // Other strand (T/C), one-allele lines, and alleles that do not fit.
        assert_eq!(orient(1, 3, 0, 2), Some(Ori::A1));
        assert_eq!(orient(NONE, 2, 0, 2), Some(Ori::A2));
        assert_eq!(orient(NONE, 0, 0, 2), Some(Ori::A1));
        assert_eq!(orient(1, 0, 0, 2), None);
        assert_eq!(copies(0b00, Ori::A1), 2);
        assert_eq!(copies(0b10, Ori::A2), 1);
        assert_eq!(copies(0b11, Ori::A2), 2);
        assert_eq!(copies(0b01, Ori::A1), 3);
    }

    /// A PLINK set: `.bim`, `.fam` and SNP-major `.bed` from genotypes (copies of A1, 3 = missing).
    fn write_set(dir: &Path, stem: &str, bim: &str, ids: &[&str], g: &[Vec<u8>]) -> [PathBuf; 3] {
        let p = |e: &str| dir.join(format!("{stem}.{e}"));
        std::fs::write(p("bim"), bim).unwrap();
        std::fs::write(p("fam"), ids.iter().map(|i| format!("{i} {i} 0 0 1 -9\n")).collect::<String>()).unwrap();
        let mut bed = BED_MAGIC.to_vec();
        for snp in g {
            let mut row = vec![0u8; ids.len().div_ceil(4)];
            for (i, &x) in snp.iter().enumerate() {
                let code = match x {
                    2 => 0b00,
                    1 => 0b10,
                    0 => 0b11,
                    _ => 0b01,
                };
                row[i / 4] |= code << (2 * (i % 4));
            }
            bed.extend(row);
        }
        std::fs::write(p("bed"), bed).unwrap();
        [p("bim"), p("fam"), p("bed")]
    }

    #[test]
    fn imports_and_reads_the_people() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        // Every set empty except two: Tamm (four Portuguese, one unknown) and Ongaro (two
        // Cretans).
        let mut parts: Vec<PathBuf> = Vec::new();
        for s in SETS {
            let files = match s.name {
                "Tamm_2019" => write_set(
                    dir.path(),
                    s.stem,
                    // 1:100 with the alleles the other way round; 2:50 on the other strand (G/T =
                    // complement of C/A).
                    "1\trs1\t0\t100\tG\tA\n1\trs2\t0\t200\tT\tC\n1\trs3\t0\t300\tA\tT\n2\trs4\t0\t50\tG\tT\n23\trs5\t0\t10\tA\tC\n",
                    &["Portugal1", "Portugal2", "Portugal3", "Portugal4", "Mystery1"],
                    &[vec![2, 1, 0, 1, 2], vec![0, 1, 2, 3, 1], vec![1, 1, 1, 1, 1], vec![2, 1, 0, 0, 1], vec![1, 1, 1, 1, 1]],
                ),
                // The first set: its alleles name the sites (1:100 A/G, 2:50 A/C).
                "Ongaro_2019" => write_set(dir.path(), s.stem, "1\trs1\t0\t100\tA\tG\n2\trs4\t0\t50\tA\tC\n", &["Crete1", "Crete2"], &[vec![0, 2], vec![0, 1]]),
                _ => write_set(dir.path(), s.stem, "", &[], &[]),
            };
            parts.extend(files);
        }
        let src = crate::catalog::source("estonian_biocentre").unwrap();
        let info = crate::import::import(&store, src, &parts, "2026-11-21", &mut |_| {}, &|| false).unwrap();
        // Crete1 has genotypes at two positions only: too few to be called the same person.
        assert_eq!(info.rows, 6);
        let ho = aadr_ho::Ho::open(&store, "estonian_biocentre").unwrap().unwrap();
        let ids: Vec<&str> = ho.people.iter().map(|p| p.genetic_id.as_str()).collect();
        assert_eq!(ids, vec!["Ongaro_2019:Crete1", "Ongaro_2019:Crete2", "Tamm_2019:Portugal1", "Tamm_2019:Portugal2", "Tamm_2019:Portugal3", "Tamm_2019:Portugal4"]);
        assert_eq!(ho.people[2].country, "Portugal");
        assert_eq!(ho.people[0].group, "Greek_Crete");
        // 1:100 (read by everybody), 2:50 (everybody): kept. 1:200 only Tamm (4 of 6 people,
        // under the coverage); 1:300 A/T; X chromosome.
        let pos: Vec<(u8, u32)> = ho.sites.iter().map(|s| (s.chrom, s.pos)).collect();
        assert_eq!(pos, vec![(1, 100), (2, 50)]);
        // 1:100 is A/G. Crete (A1 = A): 0 copies of A -> 2 of G for Crete1, 0 for Crete2.
        let s = ho.sites[0];
        assert_eq!((s.reference.min(s.alt), s.reference.max(s.alt)), (0, 2));
        let mut seen = Vec::new();
        ho.rows(&[0, 1], |_, row| seen.push((0..6).map(|i| aadr_ho::genotype(row, i)).collect::<Vec<_>>())).unwrap();
        let g_of_g = |x: u8| if ho.sites[0].alt == 2 { x } else { 2 - x };
        // Copies of G: Crete1 2, Crete2 0; Portugal: A1 = G, copies of G 2, 1, 0, 1.
        assert_eq!(seen[0].iter().map(|&x| g_of_g(x)).collect::<Vec<_>>(), vec![2, 0, 2, 1, 0, 1]);
        // 2:50 A/C. Crete (A1 = A): copies of C 2, 1. Portugal (A1 = G = complement of C):
        // copies of C 2, 1, 0, 0.
        let c_of = |x: u8| if ho.sites[1].alt == 1 { x } else { 2 - x };
        assert_eq!(seen[1].iter().map(|&x| c_of(x)).collect::<Vec<_>>(), vec![2, 1, 2, 1, 0, 0]);
        assert!(!parts[0].exists(), "the downloads are removed");
    }
}
