//! Public databases: catalogue, download from the original sources, import and storage.

pub mod big;
pub mod bgzf;
pub mod catalog;
pub mod clinpgx;
pub mod genes;
pub mod postable;
pub mod download;
pub mod import;
pub mod integrity;
pub mod kgtree;
pub mod liftover;
pub mod panel;
pub mod pgs;
pub mod store;
pub mod clinvar_history;
pub mod genetic_map;
pub mod archaic;
/// PROVISIONAL: the "Ancient populations" branch owns the AADR importer.
pub mod aadr;
pub mod gwas;
#[cfg(test)]
mod testserver;

pub use catalog::{Kind, Section, Source, SOURCES};
pub use store::{Installed, Store};
