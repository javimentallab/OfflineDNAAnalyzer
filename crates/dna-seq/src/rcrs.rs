//! The revised Cambridge Reference Sequence of the human mitochondria (rCRS, GenBank
//! NC_012920.1), kept in `dna_core::mt` (where every section finds it) and named here as
//! before. Position 3107 is an `N`. It is the `MT` of GRCh37 (1000 Genomes) and the `chrM` of
//! GRCh38.

pub use dna_core::mt::{RCRS, RCRS_LEN};

/// Base of the rCRS at a 1-based position (`N` at 3107), `None` outside it.
pub fn base(pos: u32) -> Option<u8> {
    dna_core::mt::rcrs_base(pos)
}

#[cfg(test)]
mod tests {
    #[test]
    fn length_and_landmarks() {
        assert_eq!(super::RCRS.len(), super::RCRS_LEN);
        assert_eq!(super::base(3107), Some(b'N'));
        assert_eq!(super::base(73), Some(b'A'));
        assert_eq!(super::base(16519), Some(b'T'));
    }
}
