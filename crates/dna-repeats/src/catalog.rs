//! The repeat loci the program measures: built from STRchive (CC BY 4.0) by
//! `tools/repeats/make_catalog.py`, with the reference sequence around each repeat in GRCh37
//! and GRCh38 (UCSC). See the NOTICE file.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CatalogSource {
    pub name: String,
    pub url: String,
    pub licence: String,
    pub citation: String,
    /// Change of the STRchive file the catalogue was built from, and its date.
    pub commit: String,
    pub date: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LocusBuild {
    /// `1`..`22`, `X`, `Y`.
    pub chrom: String,
    /// The repeat, 0-based and half open.
    pub start: u32,
    pub end: u32,
    /// 60 reference bases on each side of the repeat, and the repeat of the reference.
    pub left: String,
    pub right: String,
    pub repeat: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Locus {
    /// STRchive identifier (`HD_HTT`, `FXS_FMR1`...).
    pub id: String,
    pub gene: String,
    /// Name of the disease in STRchive (English).
    pub disease: String,
    pub disease_id: String,
    /// `AD`, `AR`, `XR`, `XD`.
    pub inheritance: Vec<String>,
    /// Strength of the gene-disease link in STRchive (`Definitive`, `Strong`).
    pub evidence: String,
    pub location_in_gene: Option<String>,
    pub gene_strand: Option<String>,
    /// Repeat unit on the reference strand, in the phase of the repeat's first base
    /// (`N` = any base: alanine codons GCN).
    pub motif: String,
    /// Disease motif as written on the gene's strand.
    pub motif_gene: String,
    pub benign_max: u32,
    pub intermediate: Option<(Option<u32>, Option<u32>)>,
    pub premutation: Option<(u32, u32)>,
    pub premutation_source: Option<String>,
    pub pathogenic_min: u32,
    pub pathogenic_max: Option<u32>,
    /// STRchive says the gene has near copies elsewhere (paralogs): their reads can be
    /// taken for this locus.
    #[serde(default)]
    pub paralogs: bool,
    /// Where STRchive takes the ranges from (`pmid:…`, `genereviews:NBK…`, `stripy:…`, `doi:…`).
    pub range_refs: Vec<String>,
    #[serde(default)]
    pub omim: Vec<String>,
    #[serde(default)]
    pub orphanet: Vec<String>,
    pub builds: BTreeMap<String, LocusBuild>,
}

#[derive(Debug, Deserialize)]
pub struct Catalog {
    pub source: CatalogSource,
    pub loci: Vec<Locus>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

/// The built-in catalogue.
pub fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("../data/catalog.json")).expect("data/catalog.json"))
}

/// Where a number of copies falls in the ranges of a locus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Range {
    Normal,
    /// Between the normal maximum and the disease minimum, where the source gives no range.
    Unclassified,
    Intermediate,
    Premutation,
    Disease,
}

impl Locus {
    pub fn motif_len(&self) -> usize {
        self.motif.len()
    }

    /// Alanine codons (GCN): small expansions, always within one read.
    pub fn is_codon_repeat(&self) -> bool {
        self.motif.contains('N')
    }

    pub fn range_of(&self, copies: u32) -> Range {
        if copies >= self.pathogenic_min {
            return Range::Disease;
        }
        if let Some((a, b)) = self.premutation
            && (a..=b).contains(&copies)
        {
            return Range::Premutation;
        }
        if let Some((a, b)) = self.intermediate {
            let a = a.unwrap_or(self.benign_max + 1);
            let b = b.unwrap_or(self.pathogenic_min.saturating_sub(1));
            if (a..=b).contains(&copies) {
                return Range::Intermediate;
            }
        }
        if copies <= self.benign_max {
            return Range::Normal;
        }
        Range::Unclassified
    }

    /// True when one copy more or less would change the range.
    pub fn near_boundary(&self, copies: u32) -> bool {
        let r = self.range_of(copies);
        self.range_of(copies + 1) != r || (copies > 0 && self.range_of(copies - 1) != r)
    }
}
