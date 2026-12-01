//! Public databases: catalogue, download from the original sources, import and storage.

pub mod aadr;
pub mod aadr_haplo;
pub mod aadr_ho;
pub mod aadr_pca;
pub mod assumed;
pub mod big;
pub mod bgzf;
pub mod catalog;
pub mod clinpgx;
pub mod fda;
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
pub mod clinvar_cross;
pub mod clinvar_history;
pub mod genetic_map;
pub mod archaic;
pub mod ancref;
pub mod ancimport;
pub mod gwas;
pub mod haplo;
pub mod gencc;
pub mod actionability;
pub mod hpo;
pub mod medlineplus;
pub mod kg_haplo;
pub mod ebc;
pub mod imgt_hla;
pub mod gtex;
mod parquet;
#[cfg(test)]
mod testserver;

pub use catalog::{Kind, Section, Source, SOURCES};
pub use store::{Installed, Store};
