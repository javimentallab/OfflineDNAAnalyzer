//! Single bases as the codes of the reference tables (A=0, C=1, G=2, T=3), shared by the
//! analyses that compare a file with a panel of positions.

use crate::model::Allele;

/// The code of a single base; `None` for anything else (indels, no call).
pub fn allele_code(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(0),
        Allele::C => Some(1),
        Allele::G => Some(2),
        Allele::T => Some(3),
        _ => None,
    }
}

/// The code of the complementary base (A-T, C-G). `c` must be a base code (0-3).
pub fn complement(c: u8) -> u8 {
    3 - c
}

/// Copies of `alt` in a genotype read as codes `a`/`b` at a site with alleles `r`/`alt`, or
/// `None` if it does not fit. The other strand is tried only when it cannot be confused
/// (A/T and C/G pairs are ambiguous).
pub fn dosage(a: u8, b: u8, r: u8, alt: u8) -> Option<u8> {
    let fits = |x: u8| x == r || x == alt;
    if fits(a) && fits(b) {
        return Some((a == alt) as u8 + (b == alt) as u8);
    }
    if complement(r) != alt {
        let (ca, cb) = (complement(a), complement(b));
        if fits(ca) && fits(cb) {
            return Some((ca == alt) as u8 + (cb == alt) as u8);
        }
    }
    None
}

/// The complementary letter of a base (A-T, C-G); anything else stays as it is.
pub fn complement_letter(c: char) -> char {
    match c {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        x => x,
    }
}

/// The same for a byte (`b'A'`, ...).
pub fn complement_byte(b: u8) -> u8 {
    match b {
        b'A' => b'T',
        b'T' => b'A',
        b'C' => b'G',
        b'G' => b'C',
        x => x,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dosage_and_strand() {
        // A>G site: AG = 1, GG = 2, TC (other strand of AG) = 1.
        assert_eq!(dosage(0, 2, 0, 2), Some(1));
        assert_eq!(dosage(2, 2, 0, 2), Some(2));
        assert_eq!(dosage(3, 1, 0, 2), Some(1));
        // A>T site: the other strand is ambiguous and not used.
        assert_eq!(dosage(0, 0, 0, 3), Some(0));
        assert_eq!(dosage(1, 1, 0, 3), None);
        assert_eq!(allele_code(&Allele::G), Some(2));
        assert_eq!(allele_code(&Allele::Del), None);
        assert_eq!((complement_letter('C'), complement_letter('N')), ('G', 'N'));
        assert_eq!((complement_byte(b'T'), complement_byte(b'-')), (b'A', b'-'));
    }
}
