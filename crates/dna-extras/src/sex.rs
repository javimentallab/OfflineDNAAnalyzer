//! Sex chromosomes: chromosomal sex from the X heterozygosity and the Y calls (the
//! program's one rule, `dna_core::sex`), and, only when the numbers support it, prudent
//! warnings of a possible extra or missing sex chromosome (XXY, X0). A chip reads genotypes,
//! not copy numbers: XXX and XYY look like XX and XY, and mosaics are hard to see. Every
//! warning says «possible, confirm it».

use dna_core::sex::{SexCall, SexCounts, YSignal};
use dna_core::{Genome, Listing, Sex};
use dna_health::classic::Reliability;
use serde::Serialize;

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
    /// The file lists only its differences from the reference: its Y positions say nothing
    /// of the sex, which comes only from the X.
    YNotMeasured,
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
    let c = SexCounts::of(&g.variants, g.build);
    let (mut a_called, mut a_het) = (0u64, 0u64);
    for v in g.variants.iter().filter(|v| v.imputed.is_none() && !v.genotype.has_chip_indel() && v.chrom.is_autosome() && v.genotype.is_called()) {
        a_called += 1;
        a_het += u64::from(v.genotype.is_heterozygous());
    }
    let autosomal_het_rate = if a_called > 0 { a_het as f64 / a_called as f64 } else { 0.0 };
    let findings = classify(&c, g.listing);
    SexReport { x_called: c.x_called, x_het: c.x_het, x_het_rate: c.x_het_rate(), x_haploid: c.x_haploid, y_total: c.y_total, y_called: c.y_called, y_rate: c.y_rate(), autosomal_het_rate, findings }
}

/// The sex by the program's rule (`dna_core::sex::call`, the same as `Genome::sex`), its
/// measures and the warnings the numbers allow.
fn classify(c: &SexCounts, listing: Listing) -> Vec<SexFinding> {
    use Reliability::*;
    use SexFindingKind::*;
    let mut out = Vec::new();
    let SexCall { sex, few_x, enough_x: enough, low_x, high_x, y } = dna_core::sex::call(c, listing);
    if few_x {
        out.push(finding(FewXMarkers, Poor, Poor));
        return out;
    }
    let (y_total, y_rate) = (c.y_total, c.y_rate());
    let has_y = matches!(y, YSignal::On | YSignal::Off | YSignal::Partial);
    let (y_on, y_off, y_partial) = (y == YSignal::On, y == YSignal::Off, y == YSignal::Partial);
    let sex = match sex {
        Sex::Male => Male,
        Sex::Female => Female,
        Sex::Unknown => Unclear,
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
    match y {
        YSignal::NotMeasured => out.push(finding(YNotMeasured, Fair, Good)),
        _ if has_y => out.push(finding(YPresence, Good, y_read)),
        _ => out.push(finding(NoYData, Fair, Good)),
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

    /// The findings of a chip with these numbers.
    fn classify(x_called: u64, x_het: f64, y_total: u64, y_rate: f64) -> Vec<SexFinding> {
        let c = SexCounts { x_called, x_het: (x_called as f64 * x_het).round() as u64, x_haploid: 0, y_total, y_called: (y_total as f64 * y_rate).round() as u64 };
        super::classify(&c, Listing::Read)
    }

    /// A VCF of differences: the Y records say nothing (every one is called), the X decides;
    /// a woman with a few Y records is not «possible XXY».
    #[test]
    fn files_of_differences() {
        let c = SexCounts { x_called: 60_000, x_het: 33_000, x_haploid: 0, y_total: 400, y_called: 400 };
        let f = super::classify(&c, Listing::WholeGenome);
        assert_eq!(kinds(&f), vec![Female, XHeterozygosity, YNotMeasured]);
        assert_eq!(f[0].reliability, Reliability::Fair);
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
