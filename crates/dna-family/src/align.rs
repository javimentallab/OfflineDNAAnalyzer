//! Another person's genotypes at your positions, on your strand.

use dna_extras::place::{Marker, Placed};

/// For each of your markers (same order), the other person's genotype there, or None when
/// that file did not read it or its alleles do not fit.
pub struct Aligned {
    pub at: Vec<Option<Marker>>,
    /// Positions read in both files.
    pub shared: u64,
    /// Read in both but with alleles that do not fit (other strand of a palindromic SNP,
    /// another variant).
    pub discordant: u64,
}

fn fits(p: &[u8]) -> bool {
    let mut s: Vec<u8> = p.to_vec();
    s.sort();
    s.dedup();
    s.len() <= 2
}

fn palindromic(m: &Marker) -> bool {
    m.a != m.b && 3 - m.a == m.b
}

/// `comparable`: the two files are on the same build (see `same_build`); otherwise nothing is
/// aligned. `same_format`: files of the same company keep the same strand, so A/T and C/G
/// positions can be trusted.
pub fn align(you: &Placed, other: &Placed, comparable: bool, same_format: bool) -> Aligned {
    let mut at = vec![None; you.markers.len()];
    let (mut shared, mut discordant) = (0u64, 0u64);
    if !comparable {
        return Aligned { at, shared, discordant };
    }
    let (a, b) = (&you.markers, &other.markers);
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let (x, y) = (a[i], b[j]);
        match (x.chrom, x.pos).cmp(&(y.chrom, y.pos)) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                if x.chrom <= 23 {
                    shared += 1;
                    if fits(&[x.a, x.b, y.a, y.b]) {
                        if same_format || !dna_extras::kinship::palindromic_pair(&x, &y) {
                            at[i] = Some(y);
                        }
                    } else if fits(&[x.a, x.b, 3 - y.a, 3 - y.b]) && !palindromic(&x) {
                        at[i] = Some(Marker { a: 3 - y.a, b: 3 - y.b, ..y });
                    } else {
                        discordant += 1;
                    }
                }
                i += 1;
                j += 1;
            }
        }
    }
    Aligned { at, shared, discordant }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(pos: u32, a: u8, b: u8) -> Marker {
        Marker { chrom: 1, pos, a, b, haploid: false }
    }

    #[test]
    fn strands_and_missing() {
        let you = Placed { markers: vec![m(1, 0, 2), m(2, 0, 2), m(3, 0, 3), m(4, 1, 1)], on_grch37: true, assumed: 0 };
        // Position 2 reported on the other strand (T/C for A/G); 3 is A/T: kept only with the
        // same format; 4 missing.
        let other = Placed { markers: vec![m(1, 2, 2), m(2, 3, 1), m(3, 3, 3)], on_grch37: true, assumed: 0 };
        let r = align(&you, &other, true, false);
        assert_eq!(r.at[0], Some(m(1, 2, 2)));
        assert_eq!(r.at[1], Some(m(2, 0, 2)));
        assert_eq!(r.at[2], None);
        assert_eq!(r.at[3], None);
        assert!(align(&you, &other, true, true).at[2].is_some());
        assert!(align(&you, &other, false, true).at.iter().all(Option::is_none));
    }
}
