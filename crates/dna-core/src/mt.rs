//! Numbering of the mitochondria on each build.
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

use crate::Build;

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

/// Whether the files of a build number the mitochondria on the Yoruba sequence (GRCh36) or on
/// the rCRS (GRCh37 and GRCh38); `None` for an unknown build.
fn on_yoruba(b: Build) -> Option<bool> {
    match b {
        Build::GRCh36 => Some(true),
        Build::GRCh37 | Build::GRCh38 => Some(false),
        Build::Unknown => None,
    }
}

/// A mitochondrial position of a file or database on `from`, on the numbering of `to`: the
/// same between GRCh37 and GRCh38 (both rCRS), moved between GRCh36 (Yoruba) and the others.
/// `None` where the two sequences have no base-to-base pair, and for an unknown build.
pub fn between(from: Build, to: Build, pos: u32) -> Option<u32> {
    match (on_yoruba(from)?, on_yoruba(to)?) {
        (true, false) => yoruba_to_rcrs(pos),
        (false, true) => rcrs_to_yoruba(pos),
        _ => Some(pos),
    }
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
    }
}
