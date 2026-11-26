//! Sex chromosomes: chromosomal sex from the X heterozygosity and the Y calls, and, only
//! when the numbers support it, prudent warnings of a possible extra or missing sex
//! chromosome (XXY, X0). A chip reads genotypes, not copy numbers: XXX and XYY look like
//! XX and XY, and mosaics are hard to see. Every warning says «possible, confirm it».

use dna_core::{Build, Chrom, Genome};
use dna_health::classic::Reliability;
use serde::Serialize;

/// Pseudo-autosomal regions of the X (behave like autosomes in both sexes): start-end of
/// PAR1 and PAR2 on each build.
fn par(build: Build) -> [(u32, u32); 2] {
    match build {
        Build::GRCh36 => [(1, 2_709_520), (154_584_238, 154_913_754)],
        Build::GRCh38 => [(10_001, 2_781_479), (155_701_383, 156_030_895)],
        _ => [(60_001, 2_699_520), (154_931_044, 155_260_560)],
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SexFindingKind {
    /// XY: one X (almost no heterozygous calls) and a Y.
    Male,
    /// XX: two X (heterozygous calls) and no Y.
    Female,
    /// The numbers do not fit either pattern clearly.
    Unclear,
    /// Measure: heterozygous calls on the X outside the pseudo-autosomal regions.
    XHeterozygosity,
    /// Measure: share of the Y positions with a call.
    YPresence,
    /// Two different X plus a Y: possible XXY (Klinefelter), or a mixed sample.
    PossibleXxy,
    /// A single X and no Y: possible X0 (Turner), or a file whose Y positions are empty.
    PossibleX0,
    /// Signals in between: possible mosaicism, a mixed sample or an unusual chip.
    MixedSignals,
    /// The file has no Y positions: the sex comes only from the X.
    NoYData,
    /// Too few X positions to say anything.
    FewXMarkers,
}

#[derive(Clone, Debug, Serialize)]
pub struct SexFinding {
    pub kind: SexFindingKind,
    pub reliability: Reliability,
    /// The method's level (`crate::level`) when the reading lowered it.
    pub source_level: Option<Reliability>,
}

/// A finding with the method's level (`crate::level`) and what the reading allows.
fn finding(kind: SexFindingKind, method: Reliability, reading: Reliability) -> SexFinding {
    let (reliability, source_level) = crate::level::with_reading(method, reading);
    SexFinding { kind, reliability, source_level }
}

#[derive(Clone, Debug, Serialize)]
pub struct SexReport {
    /// X calls outside the pseudo-autosomal regions, and how many are heterozygous.
    pub x_called: u64,
    pub x_het: u64,
    pub x_het_rate: f64,
    pub x_haploid: u64,
    /// Y positions in the file and how many have a call.
    pub y_total: u64,
    pub y_called: u64,
    pub y_rate: f64,
    pub autosomal_het_rate: f64,
    pub findings: Vec<SexFinding>,
}

pub fn analyse(g: &Genome) -> SexReport {
    let pars = par(g.build);
    let in_par = |p: u32| pars.iter().any(|(s, e)| p >= *s && p <= *e);
    let (mut x_called, mut x_het, mut x_haploid, mut y_total, mut y_called, mut a_called, mut a_het) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    for v in g.variants.iter().filter(|v| v.imputed.is_none()) {
        if v.genotype.has_chip_indel() {
            continue;
        }
        if v.chrom == Chrom::X {
            if in_par(v.pos) || !v.genotype.is_called() {
                continue;
            }
            x_called += 1;
            if v.genotype.is_heterozygous() {
                x_het += 1;
            }
            if matches!(v.genotype, dna_core::Genotype::Haploid(_)) {
                x_haploid += 1;
            }
        } else if v.chrom == Chrom::Y {
            y_total += 1;
            if v.genotype.is_called() {
                y_called += 1;
            }
        } else if v.chrom.is_autosome() && v.genotype.is_called() {
            a_called += 1;
            if v.genotype.is_heterozygous() {
                a_het += 1;
            }
        }
    }
    let rate = |a: u64, b: u64| if b > 0 { a as f64 / b as f64 } else { 0.0 };
    let x_het_rate = rate(x_het, x_called);
    let y_rate = rate(y_called, y_total);
    let autosomal_het_rate = rate(a_het, a_called);
    let findings = classify(x_called, x_het_rate, y_total, y_rate);
    SexReport { x_called, x_het, x_het_rate, x_haploid, y_total, y_called, y_rate, autosomal_het_rate, findings }
}

/// Chips: a man has almost no heterozygous X calls outside the pseudo-autosomal regions
/// (errors only, well under 1 %) and most Y positions called; a woman has many
/// heterozygous X calls and the Y positions empty (a few cross-reactive probes aside).
/// A Y read only in part (15-35 % of its positions: a whole genome written as a chip's file,
/// whose reads leave much of the Y without a call) says nothing either way; with enough X
/// positions and no heterozygous ones, the X alone says one X, as in a file without Y.
fn classify(x_called: u64, x_het: f64, y_total: u64, y_rate: f64) -> Vec<SexFinding> {
    use Reliability::*;
    use SexFindingKind::*;
    let mut out = Vec::new();
    if x_called < 300 {
        out.push(finding(FewXMarkers, Poor, Poor));
        return out;
    }
    let enough = x_called >= 2000;
    let has_y = y_total >= 50;
    let low_x = x_het < 0.01;
    let high_x = x_het > 0.03;
    let y_on = has_y && y_rate > 0.35;
    let y_off = has_y && y_rate < 0.15;
    let y_partial = has_y && !y_on && !y_off;
    let sex = if low_x && (y_on || !has_y || (y_partial && enough)) {
        Male
    } else if high_x && (y_off || !has_y) {
        Female
    } else {
        Unclear
    };
    // The method (`crate::level`): X and Y agree, reliable; the X alone (no Y, or a Y read
    // only in part), doubtful; neither pattern, unreliable. The reading: under 2,000 X
    // positions, or under 200 Y positions for the Y, it can only be doubtful.
    let x_read = if enough { Good } else { Fair };
    let y_read = if y_total >= 200 { Good } else { Fair };
    let method = match sex {
        Unclear => Poor,
        _ if has_y && !y_partial => Good,
        _ => Fair,
    };
    out.push(finding(sex, method, x_read));
    out.push(finding(XHeterozygosity, Good, x_read));
    if has_y {
        out.push(finding(YPresence, Good, y_read));
    } else {
        out.push(finding(NoYData, Fair, Good));
    }
    // Possible, to confirm: doubtful at best; with few positions, unreliable.
    let both_read = if enough && y_total >= 200 { Good } else { Poor };
    if high_x && y_on {
        out.push(finding(PossibleXxy, Fair, both_read));
    } else if low_x && y_off && y_rate < 0.1 {
        out.push(finding(PossibleX0, Fair, both_read));
    } else if sex == Unclear {
        out.push(finding(MixedSignals, Poor, Good));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::SexFindingKind::*;
    use super::*;

    fn kinds(v: &[SexFinding]) -> Vec<SexFindingKind> {
        v.iter().map(|f| f.kind).collect()
    }

    #[test]
    fn patterns() {
        assert_eq!(kinds(&classify(15000, 0.002, 2000, 0.95)), vec![Male, XHeterozygosity, YPresence]);
        assert_eq!(classify(15000, 0.002, 2000, 0.95)[0].reliability, Reliability::Good);
        assert_eq!(kinds(&classify(15000, 0.2, 2000, 0.02)), vec![Female, XHeterozygosity, YPresence]);
        assert_eq!(kinds(&classify(15000, 0.2, 2000, 0.9)), vec![Unclear, XHeterozygosity, YPresence, PossibleXxy]);
        assert_eq!(kinds(&classify(15000, 0.003, 2000, 0.02)), vec![Unclear, XHeterozygosity, YPresence, PossibleX0]);
        assert_eq!(kinds(&classify(15000, 0.02, 2000, 0.3)), vec![Unclear, XHeterozygosity, YPresence, MixedSignals]);
        // A whole genome written as a chip's file: the Y read in part, the X of a man.
        let partial = classify(15000, 0.001, 2000, 0.25);
        assert_eq!(kinds(&partial), vec![Male, XHeterozygosity, YPresence]);
        assert_eq!(partial[0].reliability, Reliability::Fair);
        // Never the other sex: two X and a Y read in part stay unclear.
        assert_eq!(classify(15000, 0.2, 2000, 0.25)[0].kind, Unclear);
        // X and Y agree but few X positions: the reading lowers it, and says from where.
        let few = classify(1000, 0.2, 2000, 0.02);
        assert_eq!((few[0].kind, few[0].reliability, few[0].source_level), (Female, Reliability::Fair, Some(Reliability::Good)));
        assert_eq!(classify(15000, 0.2, 2000, 0.02)[0].source_level, None);
        // Few X positions: the X alone is not enough.
        assert_eq!(classify(1000, 0.001, 2000, 0.25)[0].kind, Unclear);
        assert_eq!(kinds(&classify(15000, 0.2, 0, 0.0)), vec![Female, XHeterozygosity, NoYData]);
        assert_eq!(kinds(&classify(10, 0.2, 0, 0.0)), vec![FewXMarkers]);
    }
}
