//! Positions a file does not list that are the reference, asked on GRCh37 (every reference
//! of the analyses is on GRCh37). A gVCF, or a VCF with only the differences of a whole
//! genome, does not list where the person has the reference (`Genome::absent_is_reference`):
//! an analysis that skipped those positions would see only the alternative alleles.
//!
//! The reference base is the one of the GRCh37 reference the analysis uses. A file on GRCh38
//! has another reference base at a few thousand positions of the genome (where GRCh37 had
//! the rare allele), too few to move an analysis of many positions.

use crate::liftover::Liftover;
use crate::Store;
use dna_core::{Build, Chrom, Genome};

pub struct AssumedReference<'g> {
    g: &'g Genome,
    /// GRCh37 -> the file's build (chain inverse and forward), for files on other builds.
    back: Option<(Liftover, Liftover)>,
}

impl<'g> AssumedReference<'g> {
    /// None when the file never says a position it does not list is the reference (chips,
    /// exomes, panels), its build is unknown, or the chain to its build is not installed.
    pub fn new(g: &'g Genome, store: &Store) -> Option<AssumedReference<'g>> {
        if !g.assumes_reference() {
            return None;
        }
        let back = match g.build {
            Build::GRCh37 => None,
            Build::GRCh36 | Build::GRCh38 => {
                let id = if g.build == Build::GRCh36 { "liftover_grch36" } else { "liftover_grch38" };
                let forward = Liftover::load(&store.open(id).ok().flatten()?).ok()?;
                let inverse = forward.inverse();
                Some((inverse, forward))
            }
            Build::Unknown => return None,
        };
        Some(AssumedReference { g, back })
    }

    /// For tests: a file on GRCh37.
    pub fn grch37(g: &'g Genome) -> Option<AssumedReference<'g>> {
        (g.assumes_reference() && g.build == Build::GRCh37).then_some(AssumedReference { g, back: None })
    }

    /// The file is on GRCh37, the build of the references.
    pub fn same_build(&self) -> bool {
        self.back.is_none()
    }

    /// Whether the file says the person has the reference at this autosomal GRCh37 position
    /// it does not list.
    pub fn is_reference(&self, chrom: u8, pos: u32) -> bool {
        let Some(c) = Chrom::autosome(chrom) else { return false };
        let pos = match &self.back {
            None => pos,
            Some((inverse, forward)) => match inverse.map_back(forward, chrom, pos) {
                Some((fc, fp)) if fc == chrom => fp,
                _ => return false,
            },
        };
        self.g.absent_is_reference(c, pos)
    }
}
