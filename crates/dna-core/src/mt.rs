//! Numbering of the mitochondria on each build, and of each file.
//!
//! GRCh37 (its `MT`, the one of 1000 Genomes, of ClinVar and of the files on build 37 of
//! 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA and the VCFs) and GRCh38 number
//! the mitochondria on the rCRS (NC_012920, 16,569 bases). GRCh36 (hg18, the build 36 of
//! 23andMe) numbers it on the older Yoruba sequence NC_001807 (16,571 bases), as does the
//! `chrM` of UCSC hg19. The UCSC chains (hg18 to hg19, hg38 to hg19, hg19 to hg38) align the
//! `chrM` of UCSC, so on the GRCh37 side they give the Yoruba numbering, up to two bases away
//! from the rCRS: a mitochondrial position is moved between builds with `between`, never with
//! a chain. With the chain, MT-RNR1 m.951G>A of a file on GRCh37 was read at 953, whose
//! reference base is the complement of the variant's (`docs/aciertos-salud.md`, fault 12).
//!
//! A file on GRCh37 can still carry hg19's `chrM` (BAM, CRAM and VCF aligned to UCSC's hg19:
//! `chrM`, 16,571 bases): its build does not say its numbering. `decide` says it once per file
//! (`Genome::mt`), from the length of the contig in the header, from the bases read and, last,
//! from the build; every section reads the mitochondria through it (`Genome::mt_from`,
//! `Genome::mt_to`).

use crate::{Build, Chrom, Genotype, Variant};
use serde::Serialize;

/// The revised Cambridge Reference Sequence of the human mitochondria (rCRS, GenBank
/// NC_012920.1; Andrews et al. 1999, Nature Genetics 23:147), as 1000 Genomes publishes it
/// (`release/20130502/supporting/MT/rCRS.fasta.gz`). Position 3107 is an `N`: the rCRS keeps
/// it only so the numbering of the old Cambridge sequence does not change. It is the `MT` of
/// GRCh37 (1000 Genomes) and the `chrM` of GRCh38.
pub const RCRS: &str = include_str!("rcrs.txt");
pub const RCRS_LEN: usize = 16_569;
/// Length of the Yoruba sequence NC_001807 (hg18, and UCSC hg19 `chrM`).
pub const YORUBA_LEN: usize = 16_571;

/// Base of the rCRS at a 1-based position (`N` at 3107), `None` outside it.
pub fn rcrs_base(pos: u32) -> Option<u8> {
    RCRS.as_bytes().get((pos as usize).checked_sub(1)?).copied()
}

/// Old files (GRCh36 / hg18, and UCSC hg19 `chrM`) number the mitochondria on the Yoruba
/// sequence NC_001807 (16,571 bases) instead of the rCRS (16,569): two extra bases in the
/// C stretch near 310, none at 3107 (an `N` kept in the rCRS only for the numbering) and one
/// more in the C stretch near 16193. The two C stretches cannot be matched base to base.
pub fn yoruba_to_rcrs(y: u32) -> Option<u32> {
    match y {
        1..=302 => Some(y),
        319..=3108 => Some(y - 2),
        3109..=16183 => Some(y - 1),
        16196..=16571 => Some(y - 2),
        _ => None,
    }
}

/// The other way round (`None` in the two C stretches and at 3107).
pub fn rcrs_to_yoruba(r: u32) -> Option<u32> {
    match r {
        1..=302 => Some(r),
        317..=3106 => Some(r + 2),
        3108..=16182 => Some(r + 1),
        16194..=16569 => Some(r + 2),
        _ => None,
    }
}

/// Whether a position is the same base in both numberings (1 to 302): there the numbering of
/// the file does not matter.
pub fn same_in_both(pos: u32) -> bool {
    (1..=302).contains(&pos)
}

/// Mitochondrial lines of 23andMe that never give the base of the position they are written at
/// (`docs/aciertos-salud.md`, fault 20): in the 120 chips of the Harvard PGP of the test bench
/// (build 36 and build 37), every call of these three probes is the base of the rCRS one
/// position before (299, 16178 and 16179), and the whole genome of the same person has the rCRS
/// base at the written one (A, C and A) in the 15 pairs. Same probe, same fault, in both builds,
/// so it is not the build 36 numbering: i4001199 at 300 (both builds), i4001351 at 16180 of
/// build 36 and 16179 of build 37, i4001352 at 16181 and 16180. Whether the probe reads the base
/// next to it or 23andMe writes it one position off cannot be told (no one has another base at
/// either); either way the line does not say what its position has, so it is read as no call.
/// No other probe of the mitochondria of those chips fails like this.
pub const MISREAD_PROBES: [&str; 3] = ["i4001199", "i4001351", "i4001352"];

/// Whether a line of a chip file (its name, the first column) is one of `MISREAD_PROBES`.
pub fn misread_probe(name: &str) -> bool {
    MISREAD_PROBES.contains(&name.trim())
}

/// A numbering of the mitochondria.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Numbering {
    /// The rCRS (NC_012920, 16,569 bases): GRCh37 and GRCh38.
    Rcrs,
    /// The Yoruba sequence (NC_001807, 16,571 bases): GRCh36 / hg18 and UCSC hg19 `chrM`.
    Yoruba,
}

impl Numbering {
    /// The numbering of the files and databases of a build (`None` for an unknown build).
    pub fn of_build(b: Build) -> Option<Numbering> {
        match b {
            Build::GRCh36 => Some(Numbering::Yoruba),
            Build::GRCh37 | Build::GRCh38 => Some(Numbering::Rcrs),
            Build::Unknown => None,
        }
    }

    /// The numbering of a mitochondrial contig of this length (`None` for any other length).
    pub fn of_length(len: u64) -> Option<Numbering> {
        match len as usize {
            RCRS_LEN => Some(Numbering::Rcrs),
            YORUBA_LEN => Some(Numbering::Yoruba),
            _ => None,
        }
    }
}

/// A mitochondrial position on the numbering `to` (`None` where the two sequences have no
/// base-to-base pair).
pub fn convert(from: Numbering, to: Numbering, pos: u32) -> Option<u32> {
    match (from, to) {
        (Numbering::Yoruba, Numbering::Rcrs) => yoruba_to_rcrs(pos),
        (Numbering::Rcrs, Numbering::Yoruba) => rcrs_to_yoruba(pos),
        _ => Some(pos),
    }
}

/// A mitochondrial position of a database on `from`, on the numbering of `to`: the same
/// between GRCh37 and GRCh38 (both rCRS), moved between GRCh36 (Yoruba) and the others. `None`
/// where the two sequences have no base-to-base pair, and for an unknown build. For a file,
/// whose build does not say its numbering, `Genome::mt_from` and `Genome::mt_to`.
pub fn between(from: Build, to: Build, pos: u32) -> Option<u32> {
    convert(Numbering::of_build(from)?, Numbering::of_build(to)?, pos)
}

/// What told the numbering of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// The bases read (`Vote`).
    Reads,
    /// The length of the mitochondrial contig in the header (VCF `##contig`, BAM or CRAM `@SQ`).
    Header,
    /// Only the build of the file (its usual numbering).
    Build,
}

/// The numbering of the mitochondria of a file (`decide`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MtNumbering {
    /// `None` when nothing tells it (an unknown build, nothing in the header, too few bases
    /// read): the mitochondria is then not read by position.
    pub numbering: Option<Numbering>,
    pub evidence: Evidence,
    /// Not sure of it (`decide`): what is read at a position numbered differently in the two
    /// sequences (past 302) only goes down in level, with a notice (`unsure_at`).
    pub doubtful: bool,
}

impl MtNumbering {
    /// The usual numbering of a build, without doubt.
    pub fn of_build(b: Build) -> MtNumbering {
        MtNumbering { numbering: Numbering::of_build(b), evidence: Evidence::Build, doubtful: false }
    }

    /// Whether a reading at this position of the file depends on a numbering that is not sure.
    pub fn unsure_at(&self, pos: u32) -> bool {
        self.doubtful && !same_in_both(pos)
    }
}

/// Bases read on the mitochondria at the positions where the two numberings expect bases of
/// different pairs (A or T against C or G): there a base fits one numbering at most, also when
/// a chip gives it on the other strand (23andMe gives part of the mitochondria so). With the
/// right numbering almost every base fits (a person differs from the rCRS at a few tens of
/// positions); with the wrong one, almost none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vote {
    pub informative: u32,
    /// Bases that fit the rCRS read as it is.
    pub rcrs: u32,
    /// Bases that fit the rCRS once the position is taken as the Yoruba one.
    pub yoruba: u32,
    /// Positions read past 302, where the numbering matters, informative or not.
    pub numbered: u32,
}

/// Fewer informative bases than this say nothing.
pub const MIN_INFORMATIVE: u32 = 10;

/// A or T, C or G: a base and its complement are of the same pair.
fn pair(b: u8) -> Option<u8> {
    match b.to_ascii_uppercase() {
        b'A' | b'T' => Some(0),
        b'C' | b'G' => Some(1),
        _ => None,
    }
}

impl Vote {
    /// One base read at a position of the file.
    pub fn add(&mut self, pos: u32, base: u8) {
        if !same_in_both(pos) {
            self.numbered += 1;
        }
        let (Some(b), Some(r), Some(y)) = (pair(base), rcrs_base(pos).and_then(pair), yoruba_to_rcrs(pos).and_then(rcrs_base).and_then(pair)) else { return };
        if r == y {
            return;
        }
        self.informative += 1;
        if b == r {
            self.rcrs += 1;
        } else {
            self.yoruba += 1;
        }
    }

    /// The mitochondrial records of a file read (not deduced): the reference base of a VCF
    /// record (the sequence the file was aligned to: the right numbering also where the person
    /// differs), or the base called on a chip (one, or two equal).
    pub fn of(variants: &[Variant]) -> Vote {
        let mut v = Vote::default();
        for x in variants.iter().filter(|x| x.chrom == Chrom::MT && x.imputed.is_none()) {
            let base = match (&x.reference, &x.genotype) {
                (Some(r), _) => r.as_bytes().first().copied(),
                (None, Genotype::Haploid(a)) if a.is_single_base() => a.as_str().as_bytes().first().copied(),
                (None, Genotype::Diploid(a, b)) if a == b && a.is_single_base() => a.as_str().as_bytes().first().copied(),
                _ => None,
            };
            if let Some(b) = base {
                v.add(x.pos, b);
            }
        }
        v
    }

    /// The numbering the bases say, when they say it clearly: at least `MIN_INFORMATIVE`
    /// informative bases, three in four or more fitting one numbering and one in five or fewer
    /// the other.
    pub fn verdict(&self) -> Option<Numbering> {
        let n = self.informative;
        if n < MIN_INFORMATIVE {
            return None;
        }
        let (win, lose, numbering) = if self.rcrs >= self.yoruba { (self.rcrs, self.yoruba, Numbering::Rcrs) } else { (self.yoruba, self.rcrs, Numbering::Yoruba) };
        (win * 4 >= n * 3 && lose * 5 <= n).then_some(numbering)
    }

    /// The numbering more bases fit, however few (`None` on a tie).
    fn leans(&self) -> Option<Numbering> {
        match self.rcrs.cmp(&self.yoruba) {
            std::cmp::Ordering::Greater => Some(Numbering::Rcrs),
            std::cmp::Ordering::Less => Some(Numbering::Yoruba),
            std::cmp::Ordering::Equal => None,
        }
    }
}

/// What the header of a file says of its mitochondria.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clues {
    /// Length of the mitochondrial contig (VCF `##contig`, BAM or CRAM `@SQ`).
    pub length: Option<u64>,
    /// Its name as the file writes it (`MT`, `chrM`, `M`…), from the header or the records.
    pub name: Option<String>,
}

/// UCSC's name (`chrM`, `M`) on GRCh37 is hg19's `chrM`, the Yoruba sequence, unless something
/// else says it is the rCRS; `MT` is GRCh37's own (rCRS). On GRCh38 both names are the rCRS.
fn name_hint(name: &str, build: Build) -> Option<Numbering> {
    let n = name.trim();
    let n = n.strip_prefix("chr").or_else(|| n.strip_prefix("Chr")).or_else(|| n.strip_prefix("CHR")).unwrap_or(n);
    match (n, build) {
        ("M" | "m", Build::GRCh37) => Some(Numbering::Yoruba),
        ("MT" | "mt", Build::GRCh37) => Some(Numbering::Rcrs),
        _ => None,
    }
}

/// The numbering of a file's mitochondria, in this order:
/// 1. the bases read, when they say it clearly (`Vote::verdict`): what the file carries,
///    whatever its build says (a mislabelled file too); doubtful when the header gives the
///    length of the other sequence;
/// 2. the length of the contig in the header (16,569 the rCRS, 16,571 the Yoruba sequence);
/// 3. the build (GRCh36 the Yoruba sequence; GRCh37 and GRCh38 the rCRS), which is the prudent
///    choice: the files on GRCh37 and GRCh38 almost always number it on the rCRS. Doubtful when
///    the file reads positions where the numbering matters and the name of the contig (`chrM`
///    on GRCh37, UCSC's hg19) or the few bases read point to the other one.
pub fn decide(build: Build, clues: &Clues, vote: Vote) -> MtNumbering {
    let by_length = clues.length.and_then(Numbering::of_length);
    if let Some(n) = vote.verdict() {
        return MtNumbering { numbering: Some(n), evidence: Evidence::Reads, doubtful: by_length.is_some_and(|l| l != n) };
    }
    if let Some(n) = by_length {
        return MtNumbering { numbering: Some(n), evidence: Evidence::Header, doubtful: false };
    }
    let numbering = Numbering::of_build(build);
    let other = |h: Option<Numbering>| h.is_some_and(|h| Some(h) != numbering);
    let hint = clues.name.as_deref().and_then(|n| name_hint(n, build));
    let doubtful = numbering.is_some() && vote.numbered > 0 && (other(hint) || other(vote.leans()));
    MtNumbering { numbering, evidence: Evidence::Build, doubtful }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landmarks() {
        assert_eq!(yoruba_to_rcrs(73), Some(73));
        assert_eq!(yoruba_to_rcrs(310), None);
        assert_eq!(yoruba_to_rcrs(2708), Some(2706));
        assert_eq!(yoruba_to_rcrs(7029), Some(7028));
        assert_eq!(yoruba_to_rcrs(16225), Some(16223));
        // rs28384199 of the build 36 of 23andMe: 11778 there, 11777 on the rCRS.
        assert_eq!(yoruba_to_rcrs(11778), Some(11777));
        // MT-RNR1 m.951G>A and m.663A>G: 953 and 665 on the Yoruba sequence (hg18, hg19 `chrM`).
        assert_eq!(rcrs_to_yoruba(951), Some(953));
        assert_eq!(rcrs_to_yoruba(663), Some(665));
        assert_eq!(rcrs_to_yoruba(3107), None);
        assert_eq!(rcrs_to_yoruba(310), None);
    }

    #[test]
    fn rcrs_sequence() {
        assert_eq!(RCRS.len(), RCRS_LEN);
        assert_eq!(rcrs_base(3107), Some(b'N'));
        assert_eq!(rcrs_base(73), Some(b'A'));
        assert_eq!(rcrs_base(16519), Some(b'T'));
        assert_eq!((rcrs_base(951), rcrs_base(663)), (Some(b'G'), Some(b'A')));
        assert_eq!(rcrs_base(0), None);
        assert_eq!(rcrs_base(16_570), None);
    }

    /// Every rCRS position with a pair goes to the Yoruba sequence and back, and the other way.
    #[test]
    fn round_trip() {
        for r in 1..=16_569 {
            if let Some(y) = rcrs_to_yoruba(r) {
                assert_eq!(yoruba_to_rcrs(y), Some(r), "{r}");
            }
        }
        for y in 1..=16_571 {
            if let Some(r) = yoruba_to_rcrs(y) {
                assert_eq!(rcrs_to_yoruba(r), Some(y), "{y}");
            }
        }
        assert_eq!((1..=16_569).filter(|&r| rcrs_to_yoruba(r).is_none()).count(), 14 + 1 + 11);
    }

    #[test]
    fn between_builds() {
        use Build::*;
        assert_eq!(between(GRCh38, GRCh37, 951), Some(951));
        assert_eq!(between(GRCh37, GRCh38, 663), Some(663));
        assert_eq!(between(GRCh38, GRCh36, 951), Some(953));
        assert_eq!(between(GRCh36, GRCh37, 11778), Some(11777));
        assert_eq!(between(GRCh36, GRCh36, 310), Some(310));
        assert_eq!(between(GRCh36, GRCh38, 310), None);
        assert_eq!(between(Unknown, GRCh37, 951), None);
        assert_eq!(convert(Numbering::Rcrs, Numbering::Yoruba, 951), Some(953));
        assert_eq!(Numbering::of_length(16_571), Some(Numbering::Yoruba));
        assert_eq!(Numbering::of_length(16_569), Some(Numbering::Rcrs));
        assert_eq!(Numbering::of_length(16_299), None);
    }

    /// The bases of the rCRS between 303 and 2000, written on the rCRS numbering or on the
    /// Yoruba one; every third on the other strand, as a chip may give them.
    fn reads(yoruba: bool) -> Vote {
        let mut v = Vote::default();
        for r in (317..2000).step_by(7) {
            let mut b = rcrs_base(r).unwrap();
            if r % 3 == 0 {
                b = match b {
                    b'A' => b'T',
                    b'T' => b'A',
                    b'C' => b'G',
                    _ => b'C',
                };
            }
            v.add(if yoruba { rcrs_to_yoruba(r).unwrap() } else { r }, b);
        }
        v
    }

    #[test]
    fn the_bases_read_tell_the_numbering() {
        let (r, y) = (reads(false), reads(true));
        assert!(r.informative >= MIN_INFORMATIVE && y.informative >= MIN_INFORMATIVE);
        assert_eq!((r.yoruba, y.rcrs), (0, 0));
        assert_eq!(r.verdict(), Some(Numbering::Rcrs));
        assert_eq!(y.verdict(), Some(Numbering::Yoruba));
        // Positions 1-302 are the same in both: they say nothing.
        let mut v = Vote::default();
        for p in 1..=302 {
            v.add(p, rcrs_base(p).unwrap());
        }
        assert_eq!((v.informative, v.numbered, v.verdict()), (0, 0, None));
        // Too few bases, or as many for each: nothing.
        let mut few = Vote::default();
        few.add(953, b'G');
        few.add(665, b'A');
        assert_eq!(few.verdict(), None);
        let mixed = Vote { informative: 40, rcrs: 20, yoruba: 20, numbered: 40 };
        assert_eq!(mixed.verdict(), None);
    }

    #[test]
    fn decide_the_numbering() {
        use Build::*;
        let none = Clues::default();
        let chr_m = |len: Option<u64>| Clues { length: len, name: Some("chrM".into()) };
        let mt = Clues { length: None, name: Some("MT".into()) };
        // The bases read decide, whatever the build (hg19 `chrM` on GRCh37).
        assert_eq!(decide(GRCh37, &none, reads(true)), MtNumbering { numbering: Some(Numbering::Yoruba), evidence: Evidence::Reads, doubtful: false });
        assert_eq!(decide(GRCh36, &none, reads(false)).numbering, Some(Numbering::Rcrs));
        // Against the header: doubtful.
        assert!(decide(GRCh37, &chr_m(Some(16_569)), reads(true)).doubtful);
        // Too few bases (one, that fits the rCRS): the length of the contig.
        let few = Vote { informative: 1, rcrs: 1, yoruba: 0, numbered: 1 };
        assert_eq!(decide(GRCh37, &chr_m(Some(16_571)), few), MtNumbering { numbering: Some(Numbering::Yoruba), evidence: Evidence::Header, doubtful: false });
        assert_eq!(decide(GRCh37, &chr_m(Some(16_569)), few), MtNumbering { numbering: Some(Numbering::Rcrs), evidence: Evidence::Header, doubtful: false });
        // Nor that: the build, doubtful with UCSC's name on GRCh37.
        assert_eq!(decide(GRCh37, &chr_m(None), few), MtNumbering { numbering: Some(Numbering::Rcrs), evidence: Evidence::Build, doubtful: true });
        assert_eq!(decide(GRCh37, &mt, few), MtNumbering { numbering: Some(Numbering::Rcrs), evidence: Evidence::Build, doubtful: false });
        assert!(!decide(GRCh38, &chr_m(None), few).doubtful);
        assert_eq!(decide(GRCh36, &none, few).numbering, Some(Numbering::Yoruba));
        // A few bases that fit the other numbering better: doubtful.
        let mut lean = Vote::default();
        for (p, b) in [(953, b'G'), (665, b'A')] {
            lean.add(p, b);
        }
        assert!(lean.yoruba > lean.rcrs, "{lean:?}");
        assert!(decide(GRCh37, &mt, lean).doubtful);
        // Nothing past 302 read: no doubt, whatever the name.
        let mut start = Vote::default();
        start.add(73, b'G');
        assert!(!decide(GRCh37, &chr_m(None), start).doubtful);
        // Unknown build and nothing else: unknown.
        assert_eq!(decide(Unknown, &none, few).numbering, None);
    }
}
