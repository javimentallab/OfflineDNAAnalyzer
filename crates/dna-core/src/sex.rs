//! Chromosomal sex, one rule for the whole program (`Genome::sex`, and Extras, which adds its
//! warnings of a possible extra or missing sex chromosome).
//!
//! The X decides: outside the pseudo-autosomal regions a man has a single X, so almost no
//! heterozygous calls (errors only), and a woman many. The Y only confirms, and only where it
//! says something: in a file that lists every position it read (a chip, a VCF made from one,
//! positions genotyped from reads) a man has most Y positions called and a woman almost none.
//! A file that lists only its differences (a whole genome or an exome in VCF, a gVCF) lists Y
//! positions only where they differ, and a woman's has a few too (reads of the X placed on the
//! Y): there the share of Y positions with a call is about 1 for anybody, and it is not used.

use crate::genome::Listing;
use crate::model::{Build, Chrom, Genotype, Sex, Variant};

/// Pseudo-autosomal regions of the X (behave like autosomes in both sexes): start-end of
/// PAR1 and PAR2 on each build.
pub fn par(build: Build) -> [(u32, u32); 2] {
    match build {
        Build::GRCh36 => [(1, 2_709_520), (154_584_238, 154_913_754)],
        Build::GRCh38 => [(10_001, 2_781_479), (155_701_383, 156_030_895)],
        _ => [(60_001, 2_699_520), (154_931_044, 155_260_560)],
    }
}

/// Whether an X position is in a pseudo-autosomal region.
pub fn in_par(build: Build, pos: u32) -> bool {
    par(build).iter().any(|(s, e)| pos >= *s && pos <= *e)
}

/// A position of a single copy in this person: the X of a man outside the pseudo-autosomal
/// regions. A diploid call there is one allele written twice (or, when heterozygous, an
/// error).
pub fn one_x_copy(sex: Sex, build: Build, chrom: Chrom, pos: u32) -> bool {
    chrom == Chrom::X && sex == Sex::Male && !in_par(build, pos)
}

/// Fewer X positions than this (outside the pseudo-autosomal regions): nothing can be said.
pub const MIN_X: u64 = 300;
/// From this many X positions the X alone can say one X when the Y is read only in part.
pub const ENOUGH_X: u64 = 2_000;
/// Fewer Y positions than this: as a file without Y.
pub const MIN_Y: u64 = 50;

/// What the file reads of the sex chromosomes: only what was read (not deduced), without
/// chip insertions and deletions and without the pseudo-autosomal regions of the X.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SexCounts {
    pub x_called: u64,
    pub x_het: u64,
    pub x_haploid: u64,
    pub y_total: u64,
    pub y_called: u64,
}

impl SexCounts {
    pub fn of(variants: &[Variant], build: Build) -> SexCounts {
        let mut c = SexCounts::default();
        for v in variants.iter().filter(|v| v.imputed.is_none() && !v.genotype.has_chip_indel()) {
            if v.chrom == Chrom::X {
                if in_par(build, v.pos) || !v.genotype.is_called() {
                    continue;
                }
                c.x_called += 1;
                c.x_het += u64::from(v.genotype.is_heterozygous());
                c.x_haploid += u64::from(matches!(v.genotype, Genotype::Haploid(_)));
            } else if v.chrom == Chrom::Y {
                c.y_total += 1;
                c.y_called += u64::from(v.genotype.is_called());
            }
        }
        c
    }

    pub fn x_het_rate(&self) -> f64 {
        if self.x_called > 0 { self.x_het as f64 / self.x_called as f64 } else { 0.0 }
    }

    pub fn y_rate(&self) -> f64 {
        if self.y_total > 0 { self.y_called as f64 / self.y_total as f64 } else { 0.0 }
    }
}

/// What the Y says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YSignal {
    /// No Y positions (or under `MIN_Y`).
    Absent,
    /// The file lists only its differences: the Y positions say nothing.
    NotMeasured,
    /// Most Y positions called (over 35 %).
    On,
    /// Almost none (under 15 %).
    Off,
    /// In between: a whole genome written as a chip's file, whose reads leave much of the Y
    /// without a call.
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SexCall {
    pub sex: Sex,
    /// Too few X positions to say anything (`MIN_X`).
    pub few_x: bool,
    /// At least `ENOUGH_X` X positions.
    pub enough_x: bool,
    /// The X of one copy, or of two.
    pub low_x: bool,
    pub high_x: bool,
    pub y: YSignal,
}

/// The sex from the counts, for a file with this listing (`Genome::listing`). A file of
/// differences lists the X only where it differs: a man's X positions are then almost all
/// the alternative allele in its only copy (some heterozygous from reads placed wrongly),
/// a woman's half or more heterozygous; the thresholds are those of its share, not of a
/// chip's, where most X positions are the reference.
pub fn call(c: &SexCounts, listing: Listing) -> SexCall {
    let differences = listing != Listing::Read;
    let rate = c.x_het_rate();
    let (low, high) = if differences { (0.10, 0.30) } else { (0.01, 0.03) };
    let few_x = c.x_called < MIN_X;
    let enough_x = c.x_called >= ENOUGH_X;
    let low_x = rate < low;
    let high_x = rate > high;
    let y = if c.y_total < MIN_Y {
        YSignal::Absent
    } else if differences {
        YSignal::NotMeasured
    } else if c.y_rate() > 0.35 {
        YSignal::On
    } else if c.y_rate() < 0.15 {
        YSignal::Off
    } else {
        YSignal::Partial
    };
    let without_y = matches!(y, YSignal::Absent | YSignal::NotMeasured);
    let sex = if few_x {
        Sex::Unknown
    } else if low_x && (y == YSignal::On || without_y || (y == YSignal::Partial && enough_x)) {
        Sex::Male
    } else if high_x && (y == YSignal::Off || without_y) {
        Sex::Female
    } else {
        Sex::Unknown
    };
    SexCall { sex, few_x, enough_x, low_x, high_x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(x_called: u64, x_het: f64, y_total: u64, y_rate: f64) -> SexCounts {
        SexCounts { x_called, x_het: (x_called as f64 * x_het).round() as u64, x_haploid: 0, y_total, y_called: (y_total as f64 * y_rate).round() as u64 }
    }

    #[test]
    fn chips() {
        let s = |c| call(&c, Listing::Read).sex;
        assert_eq!(s(counts(15000, 0.002, 2000, 0.95)), Sex::Male);
        assert_eq!(s(counts(15000, 0.2, 2000, 0.02)), Sex::Female);
        assert_eq!(s(counts(15000, 0.2, 2000, 0.9)), Sex::Unknown);
        assert_eq!(s(counts(15000, 0.003, 2000, 0.02)), Sex::Unknown);
        assert_eq!(s(counts(15000, 0.001, 2000, 0.25)), Sex::Male);
        assert_eq!(s(counts(1000, 0.001, 2000, 0.25)), Sex::Unknown);
        assert_eq!(s(counts(15000, 0.2, 0, 0.0)), Sex::Female);
        assert_eq!(s(counts(100, 0.2, 0, 0.0)), Sex::Unknown);
    }

    /// A VCF of differences: every Y record listed is called; the X decides alone.
    #[test]
    fn files_of_differences() {
        let woman = call(&counts(60000, 0.55, 400, 1.0), Listing::WholeGenome);
        assert_eq!((woman.sex, woman.y), (Sex::Female, YSignal::NotMeasured));
        let man = call(&counts(40000, 0.04, 9000, 1.0), Listing::VariantsOnly);
        assert_eq!(man.sex, Sex::Male);
        assert_eq!(call(&counts(40000, 0.2, 9000, 1.0), Listing::ReferenceBlocks).sex, Sex::Unknown);
    }
}
