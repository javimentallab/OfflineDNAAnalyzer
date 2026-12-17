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

/// The languages of the program, as the interface names them (`zh-CN`, not `zh`). The tables the
/// program translates itself (diseases, traits, archaic variants, history, haplogroups, defences,
/// FDA texts) have one file per language besides English; a code with a region (`zh-CN`) or
/// without it (`zh`) reaches the same file.
pub const LANGUAGES: &[&str] = &[
    "en", "es", "pt", "fr", "de", "it", "nl", "pl", "ru", "uk", "zh-CN", "ja", "ko", "th", "hi", "nb", "sv", "da", "fi", "cs", "hu", "tr", "vi",
    "id", "ar", "he",
];

#[cfg(test)]
mod tests;
