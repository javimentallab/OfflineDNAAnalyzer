//! The revised Cambridge Reference Sequence of the human mitochondria (rCRS, GenBank
//! NC_012920.1; Andrews et al. 1999, Nature Genetics 23:147), as 1000 Genomes publishes it
//! (`release/20130502/supporting/MT/rCRS.fasta.gz`). Position 3107 is an `N`: the rCRS keeps
//! it only so the numbering of the old Cambridge sequence does not change.
//! It is the `MT` of GRCh37 (1000 Genomes) and the `chrM` of GRCh38.

pub const RCRS: &str = include_str!("rcrs.txt");
pub const RCRS_LEN: usize = 16_569;

/// Base of the rCRS at a 1-based position (`N` at 3107), `None` outside it.
pub fn base(pos: u32) -> Option<u8> {
    RCRS.as_bytes().get((pos as usize).checked_sub(1)?).copied()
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
