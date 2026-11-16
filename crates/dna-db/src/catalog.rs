//! The public databases each section uses. The program never ships them: the user
//! downloads each one from its original source, only when they want that section.

use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Health,
    Drugs,
    Polygenic,
    Traits,
    Ancestry,
    Ancient,
    History,
    Archaic,
    Haplogroups,
    Extras,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Importer {
    ClinVar,
    ClinGenValidity,
    Orphanet,
}

impl Importer {
    /// Bumped whenever the imported tables change, so older copies are processed again.
    pub fn schema(self) -> u32 {
        match self {
            Importer::ClinVar => 2,
            Importer::ClinGenValidity => 1,
            Importer::Orphanet => 1,
        }
    }
}

/// How to learn whether the source has a newer release.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionProbe {
    /// A `.md5` file next to the data that names `..._YYYYMMDD...`.
    Md5FileDate,
    /// The HTTP `Last-Modified` header.
    LastModified,
}

#[derive(Clone, Debug, Serialize)]
pub struct Source {
    pub id: &'static str,
    pub section: Section,
    pub name: &'static str,
    pub publisher: &'static str,
    pub url: &'static str,
    pub md5_url: Option<&'static str>,
    pub homepage: &'static str,
    pub licence: &'static str,
    /// Shown before downloading so the user can decide.
    pub licence_note: Option<&'static str>,
    pub approx_download_mb: u32,
    pub approx_disk_mb: u32,
    pub importer: Importer,
    pub probe: VersionProbe,
    /// Required for the section to run, or only an extra.
    pub required: bool,
    /// Only needed for files on this reference build.
    pub build: Option<&'static str>,
    /// Only useful for this interface language.
    pub language: Option<&'static str>,
}

pub const SOURCES: &[Source] = &[
    Source {
        id: "clinvar_grch37",
        section: Section::Health,
        name: "ClinVar (GRCh37)",
        publisher: "NCBI, U.S. National Library of Medicine",
        url: "https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh37/clinvar.vcf.gz",
        md5_url: Some("https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh37/clinvar.vcf.gz.md5"),
        homepage: "https://www.ncbi.nlm.nih.gov/clinvar/",
        licence: "Public domain (NCBI data policy)",
        licence_note: None,
        approx_download_mb: 200,
        approx_disk_mb: 160,
        importer: Importer::ClinVar,
        probe: VersionProbe::Md5FileDate,
        required: true,
        build: Some("GRCh37"),
        language: None,
    },
    Source {
        id: "clinvar_grch38",
        section: Section::Health,
        name: "ClinVar (GRCh38)",
        publisher: "NCBI, U.S. National Library of Medicine",
        url: "https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh38/clinvar.vcf.gz",
        md5_url: Some("https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh38/clinvar.vcf.gz.md5"),
        homepage: "https://www.ncbi.nlm.nih.gov/clinvar/",
        licence: "Public domain (NCBI data policy)",
        licence_note: None,
        approx_download_mb: 200,
        approx_disk_mb: 160,
        importer: Importer::ClinVar,
        probe: VersionProbe::Md5FileDate,
        required: true,
        build: Some("GRCh38"),
        language: None,
    },
    Source {
        id: "clingen_validity",
        section: Section::Health,
        name: "ClinGen Gene-Disease Validity",
        publisher: "Clinical Genome Resource (ClinGen)",
        url: "https://search.clinicalgenome.org/kb/gene-validity/download",
        md5_url: None,
        homepage: "https://search.clinicalgenome.org/kb/gene-validity",
        licence: "CC0 1.0",
        licence_note: None,
        approx_download_mb: 2,
        approx_disk_mb: 2,
        importer: Importer::ClinGenValidity,
        probe: VersionProbe::LastModified,
        required: true,
        build: None,
        language: None,
    },
    orphanet("orphanet_es", "es", "https://www.orphadata.com/data/xml/es_product1.xml"),
    orphanet("orphanet_fr", "fr", "https://www.orphadata.com/data/xml/fr_product1.xml"),
    orphanet("orphanet_de", "de", "https://www.orphadata.com/data/xml/de_product1.xml"),
    orphanet("orphanet_it", "it", "https://www.orphadata.com/data/xml/it_product1.xml"),
    orphanet("orphanet_nl", "nl", "https://www.orphadata.com/data/xml/nl_product1.xml"),
    orphanet("orphanet_pt", "pt", "https://www.orphadata.com/data/xml/pt_product1.xml"),
    orphanet("orphanet_pl", "pl", "https://www.orphadata.com/data/xml/pl_product1.xml"),
];

/// Official disease names in one language (Orphanet nomenclature).
const fn orphanet(id: &'static str, lang: &'static str, url: &'static str) -> Source {
    Source {
        id,
        section: Section::Health,
        name: "Orphanet",
        publisher: "Orphanet (INSERM)",
        url,
        md5_url: None,
        homepage: "https://www.orphadata.com/",
        licence: "CC BY 4.0",
        licence_note: None,
        approx_download_mb: 56,
        approx_disk_mb: 4,
        importer: Importer::Orphanet,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: Some(lang),
    }
}

pub fn source(id: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.id == id)
}

/// ACMG SF v3.3 genes (84): where a confirmed pathogenic variant is worth acting on.
/// Lee K. et al., Genetics in Medicine 2025;27(8):101454. A list of gene symbols,
/// updated with each release of the program.
pub const ACMG_SF_V3_3: &[&str] = &[
    "ABCD1", "ACTA2", "ACTC1", "ACVRL1", "APC", "APOB", "ATP7B", "BAG3", "BMPR1A", "BRCA1", "BRCA2", "BTD",
    "CACNA1S", "CALM1", "CALM2", "CALM3", "CASQ2", "COL3A1", "CYP27A1", "DES", "DSC2", "DSG2", "DSP", "ENG",
    "FBN1", "FLNC", "GAA", "GLA", "HFE", "HNF1A", "KCNH2", "KCNQ1", "LDLR", "LMNA", "MAX", "MEN1", "MLH1",
    "MSH2", "MSH6", "MUTYH", "MYBPC3", "MYH11", "MYH7", "MYL2", "MYL3", "NF2", "OTC", "PALB2", "PCSK9",
    "PKP2", "PLN", "PMS2", "PRKAG2", "PTEN", "RB1", "RBM20", "RET", "RPE65", "RYR1", "RYR2", "SCN5A",
    "SDHAF2", "SDHB", "SDHC", "SDHD", "SMAD3", "SMAD4", "STK11", "TGFBR1", "TGFBR2", "TMEM127", "TMEM43",
    "TNNC1", "TNNI3", "TNNT2", "TP53", "TPM1", "TRDN", "TSC1", "TSC2", "TTN", "TTR", "VHL", "WT1",
];

#[cfg(test)]
mod tests {
    #[test]
    fn acmg_list_is_complete() {
        assert_eq!(super::ACMG_SF_V3_3.len(), 84);
        let mut v = super::ACMG_SF_V3_3.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), 84);
    }
}
