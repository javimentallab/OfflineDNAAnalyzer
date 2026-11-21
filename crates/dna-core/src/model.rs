//! Genotype model shared by every reader and analysis.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Chromosome, stored as 1-22 for autosomes, 23 = X, 24 = Y, 25 = MT.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct Chrom(u8);

impl Chrom {
    pub const X: Chrom = Chrom(23);
    pub const Y: Chrom = Chrom(24);
    pub const MT: Chrom = Chrom(25);

    pub fn autosome(n: u8) -> Option<Chrom> {
        (1..=22).contains(&n).then_some(Chrom(n))
    }

    /// Accepts the spellings used by the usual vendors and by VCF:
    /// `1`..`22`, `X`, `Y`, `MT`, `M`, `XY` (pseudo-autosomal, read as X),
    /// PLINK/AncestryDNA numbers (`23` X, `24` Y, `25` XY, `26` MT) and a `chr` prefix.
    pub fn parse(s: &str) -> Option<Chrom> {
        let s = s.trim();
        let s = s
            .strip_prefix("chr")
            .or_else(|| s.strip_prefix("Chr"))
            .or_else(|| s.strip_prefix("CHR"))
            .unwrap_or(s);
        match s {
            "X" | "x" | "23" | "XY" | "xy" | "25" => Some(Chrom::X),
            "Y" | "y" | "24" => Some(Chrom::Y),
            "MT" | "M" | "mt" | "m" | "26" => Some(Chrom::MT),
            _ => s.parse::<u8>().ok().and_then(Chrom::autosome),
        }
    }

    pub fn index(self) -> u8 {
        self.0
    }

    pub fn is_autosome(self) -> bool {
        self.0 <= 22
    }
}

impl fmt::Display for Chrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            23 => f.write_str("X"),
            24 => f.write_str("Y"),
            25 => f.write_str("MT"),
            n => write!(f, "{n}"),
        }
    }
}

/// One allele as reported by the file.
///
/// Chips report insertions and deletions only as `I` / `D`, without the sequence, so
/// they cannot be matched to a database entry with certainty. VCF files carry the
/// exact sequence.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Allele {
    A,
    C,
    G,
    T,
    /// Chip deletion call (`D`).
    Del,
    /// Chip insertion call (`I`).
    Ins,
    /// Exact sequence from a VCF (anything other than a single A/C/G/T).
    Seq(Box<str>),
}

impl Allele {
    pub fn from_base(b: u8) -> Option<Allele> {
        match b {
            b'A' | b'a' => Some(Allele::A),
            b'C' | b'c' => Some(Allele::C),
            b'G' | b'g' => Some(Allele::G),
            b'T' | b't' => Some(Allele::T),
            b'D' | b'd' => Some(Allele::Del),
            b'I' | b'i' => Some(Allele::Ins),
            _ => None,
        }
    }

    /// Allele from an exact VCF sequence.
    pub fn from_seq(s: &str) -> Allele {
        if s.len() == 1 {
            match s.as_bytes()[0] {
                b'A' | b'a' => return Allele::A,
                b'C' | b'c' => return Allele::C,
                b'G' | b'g' => return Allele::G,
                b'T' | b't' => return Allele::T,
                _ => {}
            }
        }
        Allele::Seq(s.to_ascii_uppercase().into_boxed_str())
    }

    /// Sequence spelling (`D`/`I` for chip indels).
    pub fn as_str(&self) -> &str {
        match self {
            Allele::A => "A",
            Allele::C => "C",
            Allele::G => "G",
            Allele::T => "T",
            Allele::Del => "D",
            Allele::Ins => "I",
            Allele::Seq(s) => s,
        }
    }

    pub fn is_single_base(&self) -> bool {
        matches!(self, Allele::A | Allele::C | Allele::G | Allele::T)
    }

    pub fn is_chip_indel(&self) -> bool {
        matches!(self, Allele::Del | Allele::Ins)
    }

    /// Complementary base, for strand checks. Only single bases have one.
    pub fn complement(&self) -> Option<Allele> {
        match self {
            Allele::A => Some(Allele::T),
            Allele::T => Some(Allele::A),
            Allele::C => Some(Allele::G),
            Allele::G => Some(Allele::C),
            _ => None,
        }
    }

    /// True if `seq` (an exact sequence from a database) is this allele.
    pub fn matches_seq(&self, seq: &str) -> bool {
        match self {
            Allele::Del | Allele::Ins => false,
            other => other.as_str().eq_ignore_ascii_case(seq),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Genotype {
    NoCall,
    /// One allele: X and Y in males, mitochondria.
    Haploid(Allele),
    Diploid(Allele, Allele),
}

impl Genotype {
    pub fn is_called(&self) -> bool {
        !matches!(self, Genotype::NoCall)
    }

    pub fn alleles(&self) -> Vec<&Allele> {
        match self {
            Genotype::NoCall => vec![],
            Genotype::Haploid(a) => vec![a],
            Genotype::Diploid(a, b) => vec![a, b],
        }
    }

    pub fn is_heterozygous(&self) -> bool {
        matches!(self, Genotype::Diploid(a, b) if a != b)
    }

    pub fn has_chip_indel(&self) -> bool {
        self.alleles().iter().any(|a| a.is_chip_indel())
    }

    /// Text such as `AG`, `A`, `DI`, `--`; VCF sequences are joined with `/`.
    pub fn display(&self) -> String {
        match self {
            Genotype::NoCall => "--".into(),
            Genotype::Haploid(a) => a.as_str().into(),
            Genotype::Diploid(a, b) if a.is_single_base() || a.is_chip_indel() => {
                if b.is_single_base() || b.is_chip_indel() {
                    format!("{}{}", a.as_str(), b.as_str())
                } else {
                    format!("{}/{}", a.as_str(), b.as_str())
                }
            }
            Genotype::Diploid(a, b) => format!("{}/{}", a.as_str(), b.as_str()),
        }
    }
}

/// One line of the file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Variant {
    pub chrom: Chrom,
    pub pos: u32,
    /// dbSNP number without the `rs` prefix.
    pub rsid: Option<u32>,
    /// Reference allele, only known for VCF.
    pub reference: Option<Box<str>>,
    pub genotype: Genotype,
    /// Deduced by imputation, with the probability of this genotype; `None` = read.
    #[serde(default)]
    pub imputed: Option<f32>,
}

impl Variant {
    /// Deduced by imputation as two copies of the reference allele (no alternative allele).
    pub fn is_deduced_reference(&self) -> bool {
        if self.imputed.is_none() {
            return false;
        }
        let Some(r) = self.reference.as_deref() else { return false };
        match &self.genotype {
            Genotype::Diploid(a, b) => a == b && a.matches_seq(r),
            _ => false,
        }
    }
}

pub fn parse_rsid(s: &str) -> Option<u32> {
    let s = s.trim();
    let digits = s.strip_prefix("rs").or_else(|| s.strip_prefix("RS"))?;
    digits.parse().ok()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Build {
    GRCh36,
    GRCh37,
    GRCh38,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Format {
    TwentyThreeAndMe,
    AncestryDna,
    MyHeritage,
    FamilyTreeDna,
    LivingDna,
    Vcf,
    /// Four or five columns without a recognised vendor header.
    Generic,
    /// Whole-genome (or partial) alignment, genotyped by this program at the positions
    /// the analyses look at (crate `dna-seq`).
    Bam,
    Cram,
    /// Full mitochondrial sequence (FASTA) compared with the rCRS: only mitochondrial
    /// positions.
    MtFasta,
}

impl Format {
    /// A genotyping chip (a fixed list of positions read by hybridisation): rare variants
    /// may be wrong, insertions and deletions come as `I`/`D`, a strand may be reversed.
    pub fn is_chip(self) -> bool {
        matches!(
            self,
            Format::TwentyThreeAndMe | Format::AncestryDna | Format::MyHeritage | Format::FamilyTreeDna | Format::LivingDna | Format::Generic
        )
    }

    /// Read from sequencing reads by this program (BAM, CRAM, mitochondrial FASTA): every
    /// position listed was read, including the ones equal to the reference.
    pub fn is_sequencing(self) -> bool {
        matches!(self, Format::Bam | Format::Cram | Format::MtFasta)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sex {
    Female,
    Male,
    Unknown,
}
