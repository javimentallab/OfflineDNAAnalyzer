//! Levels of the program's own methods, which no database classifies (sex chromosomes, runs
//! of homozygosity, kinship, segments shared, the separation of your two copies and the
//! origin of your variants in Family). The same criterion everywhere:
//!
//! - The method gives the level of the result from its own published cuts and the evidence
//!   that backs it: **reliable** when the result sits clear of the method's cuts and the
//!   independent signals agree (X and Y for the sex; a KING degree away from its cut; a
//!   segment of 12 cM or more, Durand et al. 2014 and the ISOGG; a run of 5 cM or more);
//!   **doubtful** when only one signal backs it, it sits close to a cut or several
//!   relationships fit (the X alone, a degree near a cut, 5-6 meioses or nothing found,
//!   7-12 cM, 2-5 cM); **unreliable** when the signals do not decide or contradict each
//!   other (unclear sex, 7 meioses or more, under 7 cM or 2 cM).
//! - What the reading of the file measures (positions read or shared, the genetic map
//!   missing, positions that do not fit) can only lower that level, and then the result keeps
//!   the method's level as `source_level`, as the classifications of the databases do
//!   elsewhere, so the card says it went down (`LoweredNotice`).

use dna_health::classic::Reliability;

fn rank(r: Reliability) -> u8 {
    match r {
        Reliability::Good => 0,
        Reliability::Fair => 1,
        Reliability::Poor => 2,
    }
}

/// The less reliable of the two.
pub fn worse(a: Reliability, b: Reliability) -> Reliability {
    if rank(a) >= rank(b) { a } else { b }
}

/// One level down.
pub fn down(r: Reliability) -> Reliability {
    match r {
        Reliability::Good => Reliability::Fair,
        _ => Reliability::Poor,
    }
}

/// The level of a result: the method's, capped by what the reading allows; and the method's
/// level as `source_level` when the reading lowered it.
pub fn with_reading(method: Reliability, reading: Reliability) -> (Reliability, Option<Reliability>) {
    let level = worse(method, reading);
    (level, (level != method).then_some(method))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Reliability::*;

    #[test]
    fn the_reading_only_lowers() {
        assert_eq!(with_reading(Good, Good), (Good, None));
        assert_eq!(with_reading(Good, Poor), (Poor, Some(Good)));
        assert_eq!(with_reading(Fair, Good), (Fair, None));
        assert_eq!(with_reading(Poor, Fair), (Poor, None));
        assert_eq!(down(Fair), Poor);
    }
}
