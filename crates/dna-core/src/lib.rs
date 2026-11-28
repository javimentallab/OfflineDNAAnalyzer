//! Reading raw DNA files (23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA,
//! VCF, plain or inside `.gz` / `.zip`) into one genotype model.

pub mod code;
pub mod genome;
pub mod model;
pub mod mt;
pub mod reader;
pub mod sex;
pub mod world;

pub use genome::{Genome, Listing, Summary};
pub use model::*;
pub use reader::ReadError;

#[cfg(test)]
mod tests;
