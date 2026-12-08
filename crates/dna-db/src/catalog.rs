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
    /// Family and partner: files of other people besides yours.
    Family,
}

/// Kind of data, independent of the analyses that use it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Variants with a clinical classification.
    Clinical,
    /// Genes, diseases and their names.
    GenesDiseases,
    /// How common each variant is in the population.
    Frequencies,
    /// Computer predictions of harm.
    Predictions,
    /// Gene positions and equivalences between reference builds.
    GenomeReference,
    /// Reference haplotypes to deduce the positions a chip does not read.
    Imputation,
    /// How genes change the response to medicines (pharmacogenomics).
    Pharmacogenomics,
    /// Polygenic scores: many variants added up into one genetic predisposition.
    PolygenicScores,
    /// Archaic (Neanderthal and Denisovan) sequence in present-day people and archaic genomes.
    Archaic,
    /// Published associations between variants and traits (genome-wide studies).
    Associations,
    /// Trees of the mitochondrial and Y-chromosome lineages and the markers that define them.
    Haplogroups,
    /// Genomes of ancient people, with their date and place.
    AncientGenomes,
    /// Genomes of present-day peoples from around the world, to compare a file with them.
    Populations,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Importer {
    ClinVar,
    ClinGenValidity,
    Orphanet,
    Genes,
    Liftover,
    ThousandGenomes,
    GnomadExomes,
    AlphaMissense,
    Cadd,
    ImputationPanel,
    /// CPIC: several JSON tables of its public API.
    Cpic,
    /// ClinPGx clinical annotations (zip with tab-separated files).
    ClinPgxClinical,
    /// DPWG guidelines, from the ClinPGx guideline annotations (zip with JSON files).
    Dpwg,
    /// PGS Catalog scores, their metadata and the 1000 Genomes sample list.
    PgsCatalog,
    /// HapMap II genetic map (centimorgans per position), `.tar.gz` of text files.
    GeneticMap,
    /// Sprime introgressed segments: one `.tar.gz` per population.
    Sprime,
    /// A high-coverage archaic genome: one VCF per chromosome.
    ArchaicGenome,
    /// NHGRI-EBI GWAS Catalog associations (zip with one tab-separated file).
    GwasCatalog,
    /// PhyloTree mtDNA tree (zip with the Excel page saved as HTML).
    PhyloTree,
    /// YFull YTree (one JSON file with the whole tree).
    YFull,
    /// YBrowse list of named Y-chromosome SNPs (VCF on GRCh38).
    YBrowse,
    /// Allen Ancient DNA Resource: annotations, people, positions and genotypes (see `aadr`).
    Aadr,
    /// HGDP genomes (Bergström et al. 2020): phased VCF on GRCh38, sample list and the
    /// GRCh38 -> GRCh37 chain; kept as allele counts per population (`ancref`).
    HgdpReference,
    /// SGDP variant set (Reich lab, PLINK) and sample list; allele counts per population.
    SgdpReference,
    /// AADR "Human Origins" release: its present-day people and their genotypes (`aadr_ho`).
    AadrHo,
    /// GenCC submissions: gene-disease validity from many curation groups (`gencc`).
    Gencc,
    /// ClinGen Actionability: the adult and paediatric summaries (`actionability`).
    ClinGenActionability,
    /// MedlinePlus Genetics summaries of genes and conditions (one XML file, see `medlineplus`).
    MedlinePlus,
    /// Human Phenotype Ontology: disease annotations, genes and terms (see `hpo`).
    Hpo,
    /// Official translations of the HPO term names into one language (see `hpo`).
    HpoTranslation,
    /// FDA Table of Pharmacogenetic Associations: one web page with three tables (`fda`).
    FdaPgx,
    /// AADR annotation file only: the haplogroups of the ancient people (`aadr_haplo`; test
    /// bench only, `DEV_SOURCES`).
    AadrHaplogroups,
    /// Haplogroups of the present-day people of 1000 Genomes (see `kg_haplo`; test bench
    /// only, `DEV_SOURCES`).
    KgHaplogroups,
    /// Estonian Biocentre PLINK sets of present-day peoples (`ebc`).
    EstonianBiocentre,
    /// IPD-IMGT/HLA allele sequences: one alignment per HLA gene (`imgt_hla`).
    ImgtHla,
    /// GTEx eQTL fine-mapping: which variants change a gene's activity in each tissue (`gtex`).
    GtexEqtl,
}

impl Importer {
    /// Bumped whenever the imported tables change, so older copies are processed again.
    pub fn schema(self) -> u32 {
        match self {
            // 3: completed with the entries only the other build's file has (`lifted_from`).
            // 4: also those its own file has without an alternative allele (seven of CYP2D6
            // on GRCh38).
            Importer::ClinVar => 4,
            Importer::ClinGenValidity => 1,
            Importer::Orphanet => 1,
            Importer::Genes => 1,
            Importer::Liftover => 1,
            Importer::ThousandGenomes | Importer::GnomadExomes | Importer::AlphaMissense | Importer::Cadd => 1,
            Importer::ImputationPanel => 1,
            Importer::Cpic => 1,
            Importer::ClinPgxClinical => 1,
            Importer::Dpwg => 1,
            // 2: an evaluation's sample set keeps every row (size and ancestry of all its samples).
            // 3: 18 more scores, for Mind and behaviour (Traits) and Blood tests (Health).
            Importer::PgsCatalog => 3,
            Importer::GeneticMap => 1,
            Importer::Sprime => 1,
            Importer::ArchaicGenome => 1,
            Importer::GwasCatalog => 1,
            Importer::PhyloTree | Importer::YFull | Importer::YBrowse => 1,
            Importer::Aadr => 1,
            Importer::HgdpReference | Importer::SgdpReference => 1,
            Importer::AadrHo => 1,
            Importer::Gencc | Importer::ClinGenActionability => 1,
            Importer::MedlinePlus | Importer::Hpo | Importer::HpoTranslation => 1,
            Importer::FdaPgx => 1,
            Importer::AadrHaplogroups => 1,
            Importer::KgHaplogroups => 1,
            Importer::EstonianBiocentre => 1,
            Importer::ImgtHla => 1,
            Importer::GtexEqtl => 1,
        }
    }

    /// Stored as a folder of files, one per chromosome (`<id>.panel`).
    pub fn is_folder(self) -> bool {
        matches!(self, Importer::ImputationPanel | Importer::HgdpReference | Importer::SgdpReference)
    }

    /// Stored as a compact positional table (`.pt`) instead of SQLite.
    pub fn is_table(self) -> bool {
        matches!(self, Importer::ThousandGenomes | Importer::GnomadExomes | Importer::AlphaMissense | Importer::Cadd)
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
    /// A small text file next to the data that holds only the version (`14.06.0`).
    TextFile(&'static str),
    /// The latest release of a Harvard Dataverse dataset (see `DATAVERSE`): its files are
    /// looked up there, so an update downloads the new ones.
    Dataverse,
    /// The newest date in this column of the source's own tab-separated files, for small
    /// files served by an API without a date header (ClinGen Actionability, `lastUpdated`).
    NewestInColumn(&'static str),
    /// The newest date in this XML element of the file itself: for sources generated again
    /// every day, whose `Last-Modified` changes even when their content does not.
    NewestXmlDate(&'static str),
    /// The last commit of a file in a GitHub repository, from this GitHub API address
    /// (`.../commits?path=...&per_page=1`): for files kept in a repository, not released.
    GitHubCommit(&'static str),
    /// The date the page itself gives after this text (`<time datetime="2026-09-10…">` or
    /// `09/10/2026`), for pages whose `Last-Modified` changes on every request (fda.gov);
    /// without it, a fingerprint of the page's tables.
    PageDate(&'static str),
}

#[derive(Clone, Debug, Serialize)]
pub struct Source {
    pub id: &'static str,
    /// What kind of data it is, to group the databases page.
    pub kind: Kind,
    /// The analyses that use it today.
    pub used_in: &'static [Section],
    /// Analyses not made yet that will use it.
    pub later_in: &'static [Section],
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
    /// Several files (one per chromosome); empty = just `url`.
    pub parts: &'static [&'static str],
}

/// Babelon file of the official HPO translation into one language, and the GitHub API
/// address of its last commit (its version).
macro_rules! hpo_babelon {
    ($l:literal) => {
        concat!("https://raw.githubusercontent.com/obophenotype/human-phenotype-ontology/master/src/translations/hp-", $l, ".babelon.tsv")
    };
}
macro_rules! hpo_commits {
    ($l:literal) => {
        concat!("https://api.github.com/repos/obophenotype/human-phenotype-ontology/commits?path=src/translations/hp-", $l, ".babelon.tsv&per_page=1")
    };
}

pub const SOURCES: &[Source] = &[
    Source {
        id: "clinvar_grch37",
        kind: Kind::Clinical,
        used_in: &[Section::Health, Section::Drugs, Section::Extras, Section::Family],
        later_in: &[],
        name: "ClinVar (GRCh37)",
        publisher: "NCBI, U.S. National Library of Medicine",
        url: CLINVAR37_VCF,
        md5_url: Some("https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh37/clinvar.vcf.gz.md5"),
        homepage: "https://www.ncbi.nlm.nih.gov/clinvar/",
        licence: "Public domain (NCBI data policy)",
        licence_note: None,
        approx_download_mb: 400,
        approx_disk_mb: 160,
        importer: Importer::ClinVar,
        probe: VersionProbe::Md5FileDate,
        required: true,
        build: Some("GRCh37"),
        language: None,
        parts: CLINVAR37_PARTS,
    },
    Source {
        id: "clinvar_grch38",
        kind: Kind::Clinical,
        used_in: &[Section::Health, Section::Drugs, Section::Extras, Section::Family],
        later_in: &[],
        name: "ClinVar (GRCh38)",
        publisher: "NCBI, U.S. National Library of Medicine",
        url: CLINVAR38_VCF,
        md5_url: Some("https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh38/clinvar.vcf.gz.md5"),
        homepage: "https://www.ncbi.nlm.nih.gov/clinvar/",
        licence: "Public domain (NCBI data policy)",
        licence_note: None,
        approx_download_mb: 400,
        approx_disk_mb: 160,
        importer: Importer::ClinVar,
        probe: VersionProbe::Md5FileDate,
        required: true,
        build: Some("GRCh38"),
        language: None,
        parts: CLINVAR38_PARTS,
    },
    Source {
        id: "clingen_validity",
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health, Section::Family],
        later_in: &[],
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
        parts: &[],
    },
    Source {
        id: "gencc",
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health, Section::Family],
        later_in: &[],
        name: "GenCC gene-disease validity",
        publisher: "The Gene Curation Coalition (GenCC), with the data of each submitter",
        // The "new" format; the address without `format=new` gives the old one, announced to
        // be withdrawn. GenCC allows about 20 downloads a day from one address (HEAD is free).
        url: "https://thegencc.org/download/action/submissions-export-tsv?format=new",
        md5_url: None,
        homepage: "https://thegencc.org/",
        licence: "CC0 1.0 (cite GenCC and each submitter)",
        licence_note: None,
        approx_download_mb: 26,
        approx_disk_mb: 6,
        importer: Importer::Gencc,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "clingen_actionability",
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health],
        later_in: &[],
        name: "ClinGen Actionability (adult and paediatric)",
        publisher: "Clinical Genome Resource (ClinGen), Actionability Working Group",
        url: ACTIONABILITY_PARTS[0],
        md5_url: None,
        homepage: "https://actionability.clinicalgenome.org/",
        licence: "CC0 1.0",
        licence_note: None,
        approx_download_mb: 1,
        approx_disk_mb: 1,
        importer: Importer::ClinGenActionability,
        // The service sends no date header: the newest curation date in the files.
        probe: VersionProbe::NewestInColumn("lastUpdated"),
        required: false,
        build: None,
        language: None,
        parts: ACTIONABILITY_PARTS,
    },
    genes("genes_grch37", "GRCh37", "https://hgdownload.soe.ucsc.edu/goldenPath/hg19/database/refGene.txt.gz"),
    genes("genes_grch38", "GRCh38", "https://hgdownload.soe.ucsc.edu/goldenPath/hg38/database/refGene.txt.gz"),
    liftover("liftover_grch36", "GRCh36", "https://hgdownload.soe.ucsc.edu/goldenPath/hg18/liftOver/hg18ToHg19.over.chain.gz", 1),
    liftover("liftover_grch38", "GRCh38", "https://hgdownload.soe.ucsc.edu/goldenPath/hg38/liftOver/hg38ToHg19.over.chain.gz", 2),
    Source {
        id: "thousand_genomes",
        kind: Kind::Frequencies,
        used_in: &[Section::Health, Section::Drugs, Section::Traits, Section::History, Section::Archaic, Section::Extras, Section::Family],
        later_in: &[],
        name: "1000 Genomes",
        publisher: "International Genome Sample Resource",
        url: "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.wgs.phase3_shapeit2_mvncall_integrated_v5c.20130502.sites.vcf.gz",
        md5_url: None,
        homepage: "https://www.internationalgenome.org/",
        licence: "Free use, no restrictions",
        licence_note: None,
        approx_download_mb: 1460,
        approx_disk_mb: 1510,
        importer: Importer::ThousandGenomes,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some("GRCh37"),
        language: None,
        parts: &[],
    },
    Source {
        id: "gnomad_exomes",
        kind: Kind::Frequencies,
        used_in: &[Section::Health, Section::Drugs, Section::Family],
        later_in: &[Section::Archaic],
        name: "gnomAD exomes v2.1.1",
        publisher: "Broad Institute",
        url: "https://storage.googleapis.com/gcp-public-data--gnomad/release/2.1.1/vcf/exomes/gnomad.exomes.r2.1.1.sites.vcf.bgz",
        md5_url: None,
        homepage: "https://gnomad.broadinstitute.org/",
        licence: "CC0 1.0",
        licence_note: None,
        approx_download_mb: 63145,
        approx_disk_mb: 600,
        importer: Importer::GnomadExomes,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some("GRCh37"),
        language: None,
        parts: &[],
    },
    alphamissense("alphamissense_grch37", "GRCh37", "https://storage.googleapis.com/dm_alphamissense/AlphaMissense_hg19.tsv.gz", 622),
    alphamissense("alphamissense_grch38", "GRCh38", "https://storage.googleapis.com/dm_alphamissense/AlphaMissense_hg38.tsv.gz", 643),
    cadd(
        "cadd_grch37",
        "GRCh37",
        "https://kircherlab.bihealth.org/download/CADD/v1.7/GRCh37/whole_genome_SNVs.tsv.gz",
        "https://kircherlab.bihealth.org/download/CADD/v1.7/GRCh37/whole_genome_SNVs.tsv.gz.md5",
        85229,
    ),
    cadd(
        "cadd_grch38",
        "GRCh38",
        "https://kircherlab.bihealth.org/download/CADD/v1.7/GRCh38/whole_genome_SNVs.tsv.gz",
        "https://kircherlab.bihealth.org/download/CADD/v1.7/GRCh38/whole_genome_SNVs.tsv.gz.md5",
        87473,
    ),
    Source {
        id: "imputation_panel",
        kind: Kind::Imputation,
        used_in: &[Section::Health, Section::Drugs, Section::Polygenic, Section::Traits, Section::Ancestry, Section::Ancient, Section::History, Section::Archaic, Section::Extras, Section::Family],
        // Autosomes only: the haplogroups (mitochondria and Y) never use it.
        later_in: &[],
        name: "1000 Genomes phased haplotypes",
        publisher: "International Genome Sample Resource",
        url: PANEL_PARTS[0],
        md5_url: None,
        homepage: "https://www.internationalgenome.org/",
        licence: "Free use, no restrictions",
        licence_note: None,
        approx_download_mb: 15500,
        approx_disk_mb: 3000,
        importer: Importer::ImputationPanel,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some("GRCh37"),
        language: None,
        parts: PANEL_PARTS,
    },
    Source {
        id: "cpic",
        kind: Kind::Pharmacogenomics,
        used_in: &[Section::Drugs],
        later_in: &[],
        name: "CPIC",
        publisher: "Clinical Pharmacogenetics Implementation Consortium",
        url: CPIC_PARTS[0],
        md5_url: None,
        homepage: "https://cpicpgx.org/",
        licence: "CC0 1.0",
        licence_note: None,
        approx_download_mb: 5,
        approx_disk_mb: 6,
        importer: Importer::Cpic,
        probe: VersionProbe::LastModified,
        required: true,
        build: None,
        language: None,
        parts: CPIC_PARTS,
    },
    Source {
        id: "dpwg",
        kind: Kind::Pharmacogenomics,
        used_in: &[Section::Drugs],
        later_in: &[],
        name: "DPWG guidelines",
        publisher: "Royal Dutch Pharmacists Association (KNMP), via ClinPGx",
        url: "https://api.clinpgx.org/v1/download/file/data/guidelineAnnotations.json.zip",
        md5_url: None,
        homepage: "https://www.knmp.nl/",
        licence: "CC BY-SA 4.0",
        licence_note: Some("nosale"),
        approx_download_mb: 1,
        approx_disk_mb: 1,
        importer: Importer::Dpwg,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "clinpgx_clinical",
        kind: Kind::Pharmacogenomics,
        used_in: &[Section::Drugs],
        later_in: &[],
        name: "ClinPGx clinical annotations",
        publisher: "ClinPGx (formerly PharmGKB), Stanford University",
        url: "https://api.clinpgx.org/v1/download/file/data/clinicalAnnotations.zip",
        md5_url: None,
        homepage: "https://www.clinpgx.org/",
        licence: "CC BY-SA 4.0",
        licence_note: Some("nosale"),
        approx_download_mb: 2,
        approx_disk_mb: 15,
        importer: Importer::ClinPgxClinical,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "fda_pgx",
        kind: Kind::Pharmacogenomics,
        used_in: &[Section::Drugs],
        later_in: &[],
        name: "FDA Table of Pharmacogenetic Associations",
        publisher: "U.S. Food and Drug Administration (FDA)",
        // Only published as a web page (the Excel button is made by the browser).
        url: "https://www.fda.gov/medical-devices/precision-medicine/table-pharmacogenetic-associations",
        md5_url: None,
        homepage: "https://www.fda.gov/medical-devices/precision-medicine/table-pharmacogenetic-associations",
        // https://www.fda.gov/about-fda/about-website/website-policies: "not copyrighted",
        // "in the public domain and may be republished, reprinted and otherwise used freely".
        licence: "Public domain (U.S. Government work, FDA website policies)",
        licence_note: None,
        approx_download_mb: 1,
        approx_disk_mb: 1,
        importer: Importer::FdaPgx,
        probe: VersionProbe::PageDate("Content current as of"),
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "imgt_hla",
        kind: Kind::Pharmacogenomics,
        used_in: &[Section::Drugs],
        later_in: &[],
        name: "IPD-IMGT/HLA",
        publisher: "Anthony Nolan Research Institute (IPD-IMGT/HLA Database)",
        url: IMGT_HLA_PARTS[0],
        md5_url: None,
        homepage: "https://www.ebi.ac.uk/ipd/imgt/hla/",
        // https://github.com/ANHIG/IMGTHLA/blob/Latest/LICENCE.md: Creative Commons
        // Attribution-NoDerivs, citing the database; modified versions are not to be passed on
        // (the program only reads it on this computer).
        licence: "CC BY-ND (Creative Commons Attribution-NoDerivs), citing the IPD-IMGT/HLA Database",
        licence_note: None,
        approx_download_mb: 81,
        approx_disk_mb: 16,
        importer: Importer::ImgtHla,
        // The release (`3.66.0`) as the import keeps it from the files' headers; the date of
        // the last commit never matched it, so the installed release always looked old.
        probe: VersionProbe::TextFile("https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/release_version.txt"),
        required: false,
        build: None,
        language: None,
        parts: IMGT_HLA_PARTS,
    },
    orphanet("orphanet_es", "es", "https://www.orphadata.com/data/xml/es_product1.xml"),
    orphanet("orphanet_fr", "fr", "https://www.orphadata.com/data/xml/fr_product1.xml"),
    orphanet("orphanet_de", "de", "https://www.orphadata.com/data/xml/de_product1.xml"),
    orphanet("orphanet_it", "it", "https://www.orphadata.com/data/xml/it_product1.xml"),
    orphanet("orphanet_nl", "nl", "https://www.orphadata.com/data/xml/nl_product1.xml"),
    orphanet("orphanet_pt", "pt", "https://www.orphadata.com/data/xml/pt_product1.xml"),
    orphanet("orphanet_pl", "pl", "https://www.orphadata.com/data/xml/pl_product1.xml"),
    Source {
        id: "pgs_catalog",
        kind: Kind::PolygenicScores,
        used_in: &[Section::Polygenic],
        later_in: &[],
        name: "PGS Catalog",
        publisher: "PGS Catalog (EMBL-EBI and University of Cambridge)",
        // The score metadata changes with every release: it gives the version.
        url: PGS_PARTS[0],
        md5_url: None,
        homepage: "https://www.pgscatalog.org/",
        licence: "EMBL-EBI terms of use; each score keeps its authors' licence",
        licence_note: None,
        approx_download_mb: 430,
        approx_disk_mb: 160,
        importer: Importer::PgsCatalog,
        probe: VersionProbe::LastModified,
        required: true,
        build: None,
        language: None,
        parts: PGS_PARTS,
    },
    Source {
        id: "sprime",
        kind: Kind::Archaic,
        used_in: &[Section::Archaic],
        later_in: &[],
        name: "Sprime archaic segments",
        publisher: "Browning, Browning, Zhou, Tucci and Akey (University of Washington), via Mendeley Data",
        url: SPRIME_PARTS[0],
        md5_url: None,
        homepage: "https://data.mendeley.com/datasets/y7hyt83vxr/1",
        licence: "CC BY 4.0",
        licence_note: None,
        approx_download_mb: 48,
        approx_disk_mb: 60,
        importer: Importer::Sprime,
        probe: VersionProbe::LastModified,
        required: true,
        build: None,
        language: None,
        parts: SPRIME_PARTS,
    },
    Source {
        id: "genetic_map",
        kind: Kind::GenomeReference,
        used_in: &[Section::Extras, Section::Family],
        later_in: &[],
        name: "HapMap II genetic map (GRCh37)",
        publisher: "International HapMap Project, via NCBI",
        url: "https://ftp.ncbi.nlm.nih.gov/hapmap/recombination/2011-01_phaseII_B37/genetic_map_HapMapII_GRCh37.tar.gz",
        md5_url: None,
        homepage: "https://ftp.ncbi.nlm.nih.gov/hapmap/recombination/2011-01_phaseII_B37/",
        licence: "Public domain (HapMap data release)",
        licence_note: None,
        approx_download_mb: 38,
        approx_disk_mb: 12,
        importer: Importer::GeneticMap,
        probe: VersionProbe::LastModified,
        required: false,
        // On GRCh37, but files on other builds are moved there first: it serves them all.
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "gwas_catalog",
        kind: Kind::Associations,
        used_in: &[Section::Traits],
        later_in: &[],
        name: "NHGRI-EBI GWAS Catalog",
        publisher: "EMBL-EBI and the U.S. National Human Genome Research Institute",
        url: "https://ftp.ebi.ac.uk/pub/databases/gwas/releases/latest/gwas-catalog-associations_ontology-annotated-full.zip",
        md5_url: None,
        homepage: "https://www.ebi.ac.uk/gwas/",
        licence: "EMBL-EBI Terms of Use",
        licence_note: None,
        approx_download_mb: 73,
        approx_disk_mb: 260,
        importer: Importer::GwasCatalog,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "phylotree",
        kind: Kind::Haplogroups,
        used_in: &[Section::Haplogroups],
        later_in: &[],
        name: "PhyloTree mtDNA tree Build 17",
        publisher: "Mannis van Oven and Manfred Kayser (PhyloTree.org)",
        url: "https://www.phylotree.org/builds/mtDNA_tree_Build_17.zip",
        md5_url: None,
        homepage: "https://www.phylotree.org/",
        licence: "No licence published; free access, citation requested (van Oven & Kayser 2009)",
        licence_note: None,
        approx_download_mb: 1,
        approx_disk_mb: 1,
        importer: Importer::PhyloTree,
        probe: VersionProbe::LastModified,
        required: true,
        // Mitochondrial positions are the same in every build (rCRS numbering).
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "yfull_ytree",
        kind: Kind::Haplogroups,
        used_in: &[Section::Haplogroups],
        later_in: &[],
        name: "YFull YTree",
        publisher: "YFull",
        url: "https://raw.githubusercontent.com/YFullTeam/YTree/master/current_tree.json",
        md5_url: None,
        homepage: "https://www.yfull.com/tree/",
        licence: "CC BY 4.0",
        licence_note: None,
        approx_download_mb: 15,
        approx_disk_mb: 30,
        importer: Importer::YFull,
        probe: VersionProbe::TextFile("https://raw.githubusercontent.com/YFullTeam/YTree/master/current_version.txt"),
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "ybrowse_snps",
        kind: Kind::Haplogroups,
        used_in: &[Section::Haplogroups],
        later_in: &[],
        name: "YBrowse Y-SNP list (GRCh38)",
        publisher: "Thomas Krahn, YSEQ (YBrowse)",
        url: "https://ybrowse.org/gbrowse2/gff/snps_hg38.vcf.gz",
        md5_url: None,
        homepage: "https://ybrowse.org/",
        licence: "CC BY-SA",
        licence_note: None,
        approx_download_mb: 39,
        approx_disk_mb: 150,
        importer: Importer::YBrowse,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "chain_grch37_38",
        kind: Kind::GenomeReference,
        used_in: &[Section::Haplogroups],
        later_in: &[],
        name: "UCSC liftOver chain GRCh37 → GRCh38",
        publisher: "UCSC Genome Browser",
        url: "https://hgdownload.soe.ucsc.edu/goldenPath/hg19/liftOver/hg19ToHg38.over.chain.gz",
        md5_url: None,
        homepage: "https://genome.ucsc.edu/",
        licence: "Free use",
        licence_note: None,
        approx_download_mb: 1,
        approx_disk_mb: 2,
        importer: Importer::Liftover,
        probe: VersionProbe::LastModified,
        required: false,
        // Files on GRCh36 and GRCh37 need it to place their Y chromosome on GRCh38 (YBrowse).
        build: Some("GRCh37"),
        language: None,
        parts: &[],
    },
    Source {
        id: "aadr",
        kind: Kind::AncientGenomes,
        used_in: &[Section::Ancient, Section::History],
        later_in: &[],
        name: "Allen Ancient DNA Resource (AADR), 1240K",
        publisher: "Swapan Mallick and David Reich (Harvard Medical School), via Harvard Dataverse",
        url: AADR_PARTS[0],
        md5_url: None,
        homepage: "https://doi.org/10.7910/DVN/FFIDCW",
        licence: "CC0 1.0 (cite the AADR and the original papers)",
        licence_note: None,
        approx_download_mb: 7210,
        approx_disk_mb: 7140,
        importer: Importer::Aadr,
        probe: VersionProbe::Dataverse,
        required: true,
        build: None,
        language: None,
        parts: AADR_PARTS,
    },
    Source {
        id: "hgdp",
        kind: Kind::Populations,
        used_in: &[Section::Ancestry, Section::History],
        later_in: &[],
        name: "Human Genome Diversity Project (HGDP)",
        publisher: "Wellcome Sanger Institute (Bergström et al. 2020), from the HGDP-CEPH collection",
        url: HGDP_PARTS[0],
        md5_url: None,
        homepage: "https://www.internationalgenome.org/data-portal/data-collection/hgdp",
        licence: "Free use, no restrictions (cite Bergström et al. 2020)",
        licence_note: None,
        approx_download_mb: 6320,
        approx_disk_mb: 300,
        importer: Importer::HgdpReference,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: HGDP_PARTS,
    },
    Source {
        id: "sgdp",
        kind: Kind::Populations,
        used_in: &[Section::Ancestry, Section::History],
        later_in: &[],
        name: "Simons Genome Diversity Project (SGDP)",
        publisher: "Reich laboratory, Harvard Medical School (Mallick et al. 2016)",
        url: SGDP_PARTS[0],
        md5_url: None,
        homepage: "https://reichdata.hms.harvard.edu/pub/datasets/sgdp/",
        licence: "Public data release (279 fully public genomes; cite Mallick et al. 2016)",
        licence_note: None,
        approx_download_mb: 3205,
        approx_disk_mb: 500,
        importer: Importer::SgdpReference,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: SGDP_PARTS,
    },
    Source {
        id: "aadr_ho",
        kind: Kind::Populations,
        used_in: &[Section::Ancestry],
        later_in: &[],
        name: "AADR Human Origins (present-day people)",
        publisher: "Swapan Mallick and David Reich (Harvard Medical School), via Harvard Dataverse",
        url: AADR_HO_PARTS[0],
        md5_url: None,
        homepage: "https://doi.org/10.7910/DVN/FFIDCW",
        licence: "CC0 1.0 (cite the AADR and the original papers)",
        licence_note: None,
        approx_download_mb: 4082,
        approx_disk_mb: 690,
        importer: Importer::AadrHo,
        probe: VersionProbe::Dataverse,
        required: false,
        build: None,
        language: None,
        parts: AADR_HO_PARTS,
    },
    archaic_genome("archaic_vindija", "Vindija 33.19 Neanderthal genome", "https://cdna.eva.mpg.de/neandertal/Vindija/", VINDIJA_PARTS, 50505),
    archaic_genome("archaic_denisova", "Denisova 3 genome", "https://cdna.eva.mpg.de/neandertal/Vindija/", DENISOVA_PARTS, 48494),
    Source {
        id: "medlineplus_genetics",
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health],
        later_in: &[],
        name: "MedlinePlus Genetics",
        publisher: "U.S. National Library of Medicine (MedlinePlus)",
        url: "https://medlineplus.gov/download/ghr-summaries.xml",
        md5_url: None,
        homepage: "https://medlineplus.gov/genetics/",
        // https://medlineplus.gov/about/using/usingcontent/: works of the U.S. Government, not
        // copyrighted; credit "Source: MedlinePlus, National Library of Medicine", no NLM logo,
        // no suggestion that NLM endorses the program. Only in English.
        licence: "Public domain (U.S. Government work); credit: \"Source: MedlinePlus, National Library of Medicine\"",
        licence_note: None,
        approx_download_mb: 8,
        approx_disk_mb: 6,
        importer: Importer::MedlinePlus,
        // The file is generated again every day: its version is the date of its newest summary.
        probe: VersionProbe::NewestXmlDate("published"),
        required: false,
        build: None,
        language: None,
        parts: &[],
    },
    Source {
        id: "hpo",
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health],
        later_in: &[],
        name: "Human Phenotype Ontology (HPO)",
        publisher: "Human Phenotype Ontology Consortium (Monarch Initiative)",
        url: HPO_PARTS[0],
        md5_url: None,
        homepage: "https://hpo.jax.org/",
        // https://hpo.jax.org/license: cite the HPO Consortium, show the version next to the
        // data, do not alter the content or the relations of the files (so no translation of
        // our own: only the official ones, see `hpo_translation`).
        licence: "HPO licence: free use citing the HPO Consortium, showing the version and without altering the files",
        licence_note: None,
        approx_download_mb: 68,
        approx_disk_mb: 21,
        importer: Importer::Hpo,
        probe: VersionProbe::LastModified,
        required: false,
        build: None,
        language: None,
        parts: HPO_PARTS,
    },
    crate::gtex::SOURCE,
    hpo_translation("hpo_es", "es", 2, hpo_babelon!("es"), hpo_commits!("es")),
    hpo_translation("hpo_pt", "pt", 1, hpo_babelon!("pt"), hpo_commits!("pt")),
    hpo_translation("hpo_fr", "fr", 7, hpo_babelon!("fr"), hpo_commits!("fr")),
    hpo_translation("hpo_de", "de", 1, hpo_babelon!("de"), hpo_commits!("de")),
    hpo_translation("hpo_it", "it", 1, hpo_babelon!("it"), hpo_commits!("it")),
    hpo_translation("hpo_nl", "nl", 6, hpo_babelon!("nl"), hpo_commits!("nl")),
    hpo_translation("hpo_ja", "ja", 4, hpo_babelon!("ja"), hpo_commits!("ja")),
    hpo_translation("hpo_zh", "zh", 2, hpo_babelon!("zh"), hpo_commits!("zh")),
    crate::ebc::SOURCE,
];

/// Databases the program no longer uses (the user removed the AADR and 1000 Genomes tabs of
/// Haplogroups, 30-nov) that the test bench (`dna-testbench`) still reads as the truth it
/// measures against: the haplogroups of the AADR people (`aadr_haplo`) and of the 1000
/// Genomes people with their mitochondrial sequences (`kg_haplo`). Not in `SOURCES`, so the
/// Databases page neither lists nor offers them and an installed copy shows among the
/// databases the program no longer uses (`Store::unused`); `source` still finds them, to
/// install them with the examples (`fetch_bases`) and to open them.
pub const DEV_SOURCES: &[Source] = &[
    Source {
        id: "aadr_haplogroups",
        kind: Kind::AncientGenomes,
        used_in: &[],
        later_in: &[],
        name: "AADR haplogroups of ancient people (annotations)",
        publisher: "Swapan Mallick and David Reich (Harvard Medical School), via Harvard Dataverse",
        url: AADR_HAPLO_PARTS[0],
        md5_url: None,
        homepage: "https://doi.org/10.7910/DVN/FFIDCW",
        licence: "CC0 1.0 (cite the AADR and the original papers)",
        licence_note: None,
        approx_download_mb: 14,
        approx_disk_mb: 5,
        importer: Importer::AadrHaplogroups,
        probe: VersionProbe::Dataverse,
        required: false,
        build: None,
        language: None,
        parts: AADR_HAPLO_PARTS,
    },
    crate::kg_haplo::SOURCE,
];

/// ClinVar: each build's database is made from its own VCF, the other build's VCF and the
/// UCSC chain from that build to its own, to add the entries only the other file has
/// (`clinvar_cross`). In this order.
const CLINVAR37_VCF: &str = "https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh37/clinvar.vcf.gz";
const CLINVAR38_VCF: &str = "https://ftp.ncbi.nlm.nih.gov/pub/clinvar/vcf_GRCh38/clinvar.vcf.gz";
const CLINVAR37_PARTS: &[&str] = &[CLINVAR37_VCF, CLINVAR38_VCF, "https://hgdownload.soe.ucsc.edu/goldenPath/hg38/liftOver/hg38ToHg19.over.chain.gz"];
const CLINVAR38_PARTS: &[&str] = &[CLINVAR38_VCF, CLINVAR37_VCF, "https://hgdownload.soe.ucsc.edu/goldenPath/hg19/liftOver/hg19ToHg38.over.chain.gz"];

/// Big files that several databases download: one download serves them all (see
/// `Store::download_dest`). Each ClinVar VCF is needed by both ClinVar databases.
const SHARED_DOWNLOADS: &[&str] = &[CLINVAR37_VCF, CLINVAR38_VCF];

/// `url` is downloaded once for every database that needs it.
pub fn shared_download(url: &str) -> bool {
    SHARED_DOWNLOADS.contains(&url)
}

/// The files of a source in download order: its parts, or its only file.
pub fn files_of(s: &Source) -> Vec<&'static str> {
    if s.parts.is_empty() { vec![s.url] } else { s.parts.to_vec() }
}

/// ClinGen Actionability summaries of consensus assertions: adults, then children and
/// adolescents (order used by the importer, see `actionability`).
const ACTIONABILITY_PARTS: &[&str] = &[
    "https://actionability.clinicalgenome.org/ac/Adult/api/summ/assertion?format=tsv",
    "https://actionability.clinicalgenome.org/ac/Pediatric/api/summ/assertion?format=tsv",
];

/// HGDP: the phased genomes (GRCh38), the sample list (population, place) and the UCSC
/// chain that moves GRCh38 positions to GRCh37. In this order (`ancimport::hgdp`).
const HGDP_PARTS: &[&str] = &[
    "https://ngs.sanger.ac.uk/production/hgdp/hgdp_wgs.20190516/statphase/hgdp_wgs.20190516.statphase.autosomes.vcf.gz",
    "https://ngs.sanger.ac.uk/production/hgdp/hgdp_wgs.20190516/metadata/hgdp_wgs.20190516.metadata.txt",
    "https://hgdownload.soe.ucsc.edu/goldenPath/hg38/liftOver/hg38ToHg19.over.chain.gz",
];

/// SGDP: PLINK genotypes (GRCh37), their variants (zip), their samples and the sample list
/// with population, place and release category. In this order (`ancimport::sgdp`).
const SGDP_PARTS: &[&str] = &[
    "https://sharehost.hms.harvard.edu/genetics/reich_lab/sgdp/variant_set/cteam_extended.v4.maf0.1perc.bed",
    "https://sharehost.hms.harvard.edu/genetics/reich_lab/sgdp/variant_set/cteam_extended.v4.maf0.1perc.bim.zip",
    "https://sharehost.hms.harvard.edu/genetics/reich_lab/sgdp/variant_set/cteam_extended.v4.maf0.1perc.fam",
    "https://sharehost.hms.harvard.edu/genetics/reich_lab/sgdp/SGDP_metadata.279public.21signedLetter.44Fan.samples.txt",
];

/// A high-coverage archaic genome (MPI EVA), processed on the computer: only the positions
/// where it differs from the reference and the stretches it can call are kept.
const fn archaic_genome(id: &'static str, name: &'static str, homepage: &'static str, parts: &'static [&'static str], mb: u32) -> Source {
    Source {
        id,
        kind: Kind::Archaic,
        used_in: &[Section::Archaic],
        later_in: &[],
        name,
        publisher: "Max Planck Institute for Evolutionary Anthropology (Leipzig)",
        url: parts[0],
        md5_url: None,
        homepage,
        licence: "Free use (Fort Lauderdale principles)",
        licence_note: None,
        approx_download_mb: mb,
        approx_disk_mb: 200,
        importer: Importer::ArchaicGenome,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some("GRCh37"),
        language: None,
        parts,
    }
}

/// Source id, dataset DOI and, per part, the end of its file name and its pinned MD5.
pub type DataverseSet = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// Datasets on Harvard Dataverse: source id, dataset DOI and, for each part (same order as
/// `parts`), the end of its file name (after the release prefix such as `v66.p1_`) and the
/// MD5 of the pinned release, used when Dataverse cannot be asked for the latest one.
pub const DATAVERSE: &[DataverseSet] = &[
    (
        "aadr",
        "doi:10.7910/DVN/FFIDCW",
        &[
            ("_1240K.aadr.PUB.anno", "a2db1ac16f0f3558ed66fb251e1d5c7d"),
            ("_1240K.aadr.patch.PUB.ind", "19a434ac954bcd10dbb8dba1d1188a09"),
            ("_1240K.aadr.patch.PUB.snp", "50f66178fc81b8aa087cc4b135317e59"),
            ("_1240K.aadr.patch.PUB.geno", "5ea1d2675a271c81e55b8f8b08b3ff3b"),
        ],
    ),
    (
        "aadr_ho",
        "doi:10.7910/DVN/FFIDCW",
        &[
            ("_HO.aadr.PUB.anno", "548b011b4adbcd46f0ff66b957c59c3f"),
            ("_HO.aadr.patch.PUB.ind", "a14985ffae6dd33a00f4fd5bfefe58c5"),
            ("_HO.aadr.patch.PUB.snp", "fbd2cfe09ec6bad794f7607768b57a3a"),
            ("_HO.aadr.patch.PUB.geno", "9f9f0629f803835985bc38856e989995"),
        ],
    ),
    ("aadr_haplogroups", "doi:10.7910/DVN/FFIDCW", &[("_1240K.aadr.PUB.anno", "a2db1ac16f0f3558ed66fb251e1d5c7d")]),
];

/// AADR v66.p1, 1240K set: only the annotation file (the first part of `AADR_PARTS`), with
/// the haplogroups of every person. One part, so a failed Dataverse query still has its
/// address and MD5.
const AADR_HAPLO_PARTS: &[&str] = &["https://dataverse.harvard.edu/api/access/datafile/13994515"];

/// AADR v66.p1 (Dataverse version 14.0, 8 June 2026), 1240K set: annotations, people,
/// positions, genotypes (order used by the importer, see `aadr`).
const AADR_PARTS: &[&str] = &[
    "https://dataverse.harvard.edu/api/access/datafile/13994515",
    "https://dataverse.harvard.edu/api/access/datafile/13994513",
    "https://dataverse.harvard.edu/api/access/datafile/13994514",
    "https://dataverse.harvard.edu/api/access/datafile/13994829",
];

/// AADR v66.p1, Human Origins set (584,131 positions): annotations, people, positions,
/// genotypes (order used by the importer, see `aadr_ho`). The release also has a
/// "compatibility_HO" set (276,725 of these positions, chosen to mix ancient capture and
/// shotgun data with the array); it is not used: only present-day people are kept, and the
/// full set has half as many positions again in common with a chip file.
const AADR_HO_PARTS: &[&str] = &[
    "https://dataverse.harvard.edu/api/access/datafile/13994528",
    "https://dataverse.harvard.edu/api/access/datafile/13994526",
    "https://dataverse.harvard.edu/api/access/datafile/13994527",
    "https://dataverse.harvard.edu/api/access/datafile/13994808",
];

/// Sprime results, one archive per population, in the order of `archaic::SPRIME_POPS`.
const SPRIME_PARTS: &[&str] = &[
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/46dcb65f-47dc-4cd4-84e6-f0ffb5a189ef/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/a225099b-8404-498e-a8a8-53dc19cd409f/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/3ec4a2b4-9e65-40f6-89b1-6da39bdf7754/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/d93b3e25-142f-485e-9761-de5c7a43625f/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/67163b17-220c-4e36-8184-2f085f30e73b/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/6625276a-bcc8-4ac3-be58-e7b15c786bae/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/0b77dfa9-dc7b-44b7-b7db-f2dde8a87104/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/f01566ae-0a9b-4847-b312-1af059fae3d1/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/f6c6ce7a-77fa-4c2a-bd82-3d10996932b7/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/964a196f-2472-4a30-a6be-9c31cc120710/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/72c6314c-10ad-4626-8ad5-d4d846aa65bf/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/f129f344-b21c-4e39-bd54-1cf66ca26292/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/117b0f85-6cca-44bd-8bf5-f10a14e8a242/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/55746b93-b90e-48d6-94fc-9cdcd281d287/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/1dff818f-ffbd-446d-8b80-15983ba430e5/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/cc28e670-c93f-44b1-ad46-f149957b67da/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/4b677041-353a-459c-8537-a6a468f7b15e/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/03547a83-a35a-4827-a94d-c106361922c3/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/d92b175b-2ea8-4553-87b1-d52fa7742a72/file_downloaded",
    "https://data.mendeley.com/public-files/datasets/y7hyt83vxr/files/7af62f7d-b3d8-4ffa-b982-e4680c1370eb/file_downloaded",
];


const fn genes(id: &'static str, build: &'static str, url: &'static str) -> Source {
    Source {
        id,
        kind: Kind::GenomeReference,
        used_in: &[Section::Health, Section::Drugs, Section::Traits, Section::History, Section::Archaic],
        later_in: &[],
        name: "NCBI RefSeq genes",
        publisher: "NCBI RefSeq, via UCSC Genome Browser",
        url,
        md5_url: None,
        homepage: "https://genome.ucsc.edu/",
        licence: "Free use",
        licence_note: None,
        approx_download_mb: 9,
        approx_disk_mb: 2,
        importer: Importer::Genes,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some(build),
        language: None,
        parts: &[],
    }
}

/// Position equivalences from `build` to GRCh37, for files on another build.
const fn liftover(id: &'static str, build: &'static str, url: &'static str, mb: u32) -> Source {
    Source {
        id,
        kind: Kind::GenomeReference,
        // Haplogroups: the Y chromosome of GRCh36 files goes GRCh36 -> GRCh37 -> GRCh38.
        // "Your traits in history" reads each variant on the file's own build.
        used_in: &[Section::Health, Section::Drugs, Section::Polygenic, Section::Traits, Section::Ancestry, Section::Ancient, Section::Archaic, Section::Haplogroups, Section::Extras, Section::Family],
        later_in: &[],
        name: "UCSC liftOver chains",
        publisher: "UCSC Genome Browser",
        url,
        md5_url: None,
        homepage: "https://genome.ucsc.edu/",
        licence: "Free use",
        licence_note: None,
        approx_download_mb: mb,
        approx_disk_mb: 2,
        importer: Importer::Liftover,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some(build),
        language: None,
        parts: &[],
    }
}

const fn alphamissense(id: &'static str, build: &'static str, url: &'static str, mb: u32) -> Source {
    Source {
        id,
        kind: Kind::Predictions,
        used_in: &[Section::Health],
        later_in: &[],
        name: "AlphaMissense",
        publisher: "Google DeepMind",
        url,
        md5_url: None,
        homepage: "https://github.com/google-deepmind/alphamissense",
        // CC BY 4.0 since the 2024 release on Zenodo (doi:10.5281/zenodo.10813168); the header
        // of the 2023 files still says CC BY-NC-SA 4.0.
        licence: "CC BY 4.0",
        licence_note: None,
        approx_download_mb: mb,
        approx_disk_mb: 790,
        importer: Importer::AlphaMissense,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some(build),
        language: None,
        parts: &[],
    }
}

const fn cadd(id: &'static str, build: &'static str, url: &'static str, md5: &'static str, mb: u32) -> Source {
    Source {
        id,
        kind: Kind::Predictions,
        used_in: &[Section::Health],
        later_in: &[],
        name: "CADD v1.7",
        publisher: "University of Washington, HudsonAlpha and Berlin Institute of Health",
        url,
        // The .md5 file names only the file, without a date: it checks the download.
        md5_url: Some(md5),
        homepage: "https://cadd.bihealth.org/",
        licence: "Free for non-commercial use",
        licence_note: Some("noncommercial"),
        approx_download_mb: mb,
        approx_disk_mb: 950,
        importer: Importer::Cadd,
        probe: VersionProbe::LastModified,
        required: false,
        build: Some(build),
        language: None,
        parts: &[],
    }
}

/// Official disease names in one language (Orphanet nomenclature).
const fn orphanet(id: &'static str, lang: &'static str, url: &'static str) -> Source {
    Source {
        id,
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health, Section::Family],
        later_in: &[],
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
        parts: &[],
    }
}

/// HPO release files, through the OBO Foundry addresses that always point to the latest
/// release: the disease annotations (first: its date is the version), the genes of each
/// disease and the ontology with the term names. The importer recognises each one by its
/// content.
const HPO_PARTS: &[&str] = &[
    "https://purl.obolibrary.org/obo/hp/hpoa/phenotype.hpoa",
    "https://purl.obolibrary.org/obo/hp/hpoa/genes_to_phenotype.txt",
    "https://purl.obolibrary.org/obo/hp.obo",
];

/// Official translation of the HPO term names into one language (Babelon file of the HPO
/// repository). Those files have no release of their own: the version is the date and
/// commit of their last change on GitHub (`api`). Only the rows marked OFFICIAL are used.
const fn hpo_translation(id: &'static str, lang: &'static str, mb: u32, url: &'static str, api: &'static str) -> Source {
    Source {
        id,
        kind: Kind::GenesDiseases,
        used_in: &[Section::Health],
        later_in: &[],
        name: "HPO official translation",
        publisher: "Human Phenotype Ontology Consortium (Monarch Initiative)",
        url,
        md5_url: None,
        homepage: "https://github.com/obophenotype/human-phenotype-ontology/tree/master/src/translations",
        licence: "HPO licence: free use citing the HPO Consortium, showing the version and without altering the files",
        licence_note: None,
        approx_download_mb: mb,
        approx_disk_mb: 2,
        importer: Importer::HpoTranslation,
        probe: VersionProbe::GitHubCommit(api),
        required: false,
        build: None,
        language: Some(lang),
        parts: &[],
    }
}

/// The 22 autosomes of 1000 Genomes phase 3, phased (the X chromosome comes later).
const PANEL_PARTS: &[&str] = &[
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr1.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr2.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr3.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr4.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr5.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr6.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr7.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr8.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr9.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr10.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr11.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr12.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr13.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr14.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr15.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr16.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr17.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr18.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr19.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr20.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr21.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
        "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/ALL.chr22.phase3_shapeit2_mvncall_integrated_v5b.20130502.genotypes.vcf.gz",
];

/// IPD-IMGT/HLA alignments of the HLA genes typed for medicines, in the order of
/// `imgt_hla::GENES`.
const IMGT_HLA_PARTS: &[&str] = &[
    "https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/alignments/A_nuc.txt",
    "https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/alignments/B_nuc.txt",
    "https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/alignments/C_nuc.txt",
    "https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/alignments/DRB1_nuc.txt",
    "https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/alignments/DQA1_nuc.txt",
    "https://raw.githubusercontent.com/ANHIG/IMGTHLA/Latest/alignments/DQB1_nuc.txt",
];

/// CPIC tables, downloaded whole from its public API, in this order.
pub const CPIC_TABLES: &[&str] = &["allele_definition", "allele_location_value", "sequence_location", "allele", "gene", "gene_result", "gene_result_lookup", "drug", "guideline", "recommendation", "pair_view"];
const CPIC_PARTS: &[&str] = &[
    "https://api.cpicpgx.org/v1/allele_definition",
    "https://api.cpicpgx.org/v1/allele_location_value",
    "https://api.cpicpgx.org/v1/sequence_location",
    "https://api.cpicpgx.org/v1/allele",
    "https://api.cpicpgx.org/v1/gene",
    "https://api.cpicpgx.org/v1/gene_result",
    "https://api.cpicpgx.org/v1/gene_result_lookup",
    "https://api.cpicpgx.org/v1/drug",
    "https://api.cpicpgx.org/v1/guideline",
    "https://api.cpicpgx.org/v1/recommendation",
    "https://api.cpicpgx.org/v1/pair_view",
];

/// The polygenic scores the program uses, one per disease or trait, chosen for their
/// published evaluation (see `dna-polygenic`, which says the tab of each). Same order as their files in `PGS_PARTS`.
pub const PGS_SCORES: &[&str] = &[
    "PGS003725", "PGS005168", "PGS002026", "PGS002724", "PGS000043", "PGS000889", "PGS002172", "PGS002197",
    "PGS002228", "PGS002237", "PGS002030", "PGS002161", "PGS002802", "PGS000004", "PGS000662", "PGS002265",
    "PGS000430", "PGS002061", "PGS002025", "PGS000040", "PGS002088", "PGS002083", "PGS002038", "PGS004023",
    "PGS002024", "PGS002280", "PGS000902", "PGS000137", "PGS002041", "PGS002095", "PGS002072", "PGS000803",
    // Mind and behaviour (Traits) and blood tests (Health): see `dna_polygenic::traits`.
    "PGS002135", "PGS002231", "PGS002213", "PGS000702", "PGS003426", "PGS000685", "PGS000700", "PGS000677",
    "PGS000689", "PGS000697", "PGS000668", "PGS000683", "PGS000675", "PGS000676", "PGS000678", "PGS000168", "PGS000186", "PGS000191",
];

/// PGS Catalog metadata, the 1000 Genomes sample list (the population of each haplotype of
/// the imputation panel, in the same order) and the scoring files harmonised to GRCh37.
const PGS_PARTS: &[&str] = &[
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/metadata/pgs_all_metadata_scores.csv",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/metadata/pgs_all_metadata_performance_metrics.csv",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/metadata/pgs_all_metadata_evaluation_sample_sets.csv",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/metadata/pgs_all_metadata_score_development_samples.csv",
    "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/integrated_call_samples_v3.20130502.ALL.panel",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS003725/ScoringFiles/Harmonized/PGS003725_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS005168/ScoringFiles/Harmonized/PGS005168_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002026/ScoringFiles/Harmonized/PGS002026_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002724/ScoringFiles/Harmonized/PGS002724_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000043/ScoringFiles/Harmonized/PGS000043_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000889/ScoringFiles/Harmonized/PGS000889_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002172/ScoringFiles/Harmonized/PGS002172_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002197/ScoringFiles/Harmonized/PGS002197_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002228/ScoringFiles/Harmonized/PGS002228_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002237/ScoringFiles/Harmonized/PGS002237_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002030/ScoringFiles/Harmonized/PGS002030_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002161/ScoringFiles/Harmonized/PGS002161_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002802/ScoringFiles/Harmonized/PGS002802_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000004/ScoringFiles/Harmonized/PGS000004_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000662/ScoringFiles/Harmonized/PGS000662_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002265/ScoringFiles/Harmonized/PGS002265_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000430/ScoringFiles/Harmonized/PGS000430_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002061/ScoringFiles/Harmonized/PGS002061_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002025/ScoringFiles/Harmonized/PGS002025_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000040/ScoringFiles/Harmonized/PGS000040_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002088/ScoringFiles/Harmonized/PGS002088_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002083/ScoringFiles/Harmonized/PGS002083_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002038/ScoringFiles/Harmonized/PGS002038_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS004023/ScoringFiles/Harmonized/PGS004023_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002024/ScoringFiles/Harmonized/PGS002024_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002280/ScoringFiles/Harmonized/PGS002280_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000902/ScoringFiles/Harmonized/PGS000902_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000137/ScoringFiles/Harmonized/PGS000137_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002041/ScoringFiles/Harmonized/PGS002041_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002095/ScoringFiles/Harmonized/PGS002095_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002072/ScoringFiles/Harmonized/PGS002072_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000803/ScoringFiles/Harmonized/PGS000803_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002135/ScoringFiles/Harmonized/PGS002135_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002231/ScoringFiles/Harmonized/PGS002231_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS002213/ScoringFiles/Harmonized/PGS002213_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000702/ScoringFiles/Harmonized/PGS000702_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS003426/ScoringFiles/Harmonized/PGS003426_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000685/ScoringFiles/Harmonized/PGS000685_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000700/ScoringFiles/Harmonized/PGS000700_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000677/ScoringFiles/Harmonized/PGS000677_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000689/ScoringFiles/Harmonized/PGS000689_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000697/ScoringFiles/Harmonized/PGS000697_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000668/ScoringFiles/Harmonized/PGS000668_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000683/ScoringFiles/Harmonized/PGS000683_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000675/ScoringFiles/Harmonized/PGS000675_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000676/ScoringFiles/Harmonized/PGS000676_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000678/ScoringFiles/Harmonized/PGS000678_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000168/ScoringFiles/Harmonized/PGS000168_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000186/ScoringFiles/Harmonized/PGS000186_hmPOS_GRCh37.txt.gz",
    "https://ftp.ebi.ac.uk/pub/databases/spot/pgs/scores/PGS000191/ScoringFiles/Harmonized/PGS000191_hmPOS_GRCh37.txt.gz",
];

/// VINDIJA_PARTS: chromosomes 1-22 (mapping quality 25, unique mappability).
const VINDIJA_PARTS: &[&str] = &[
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr1_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr2_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr3_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr4_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr5_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr6_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr7_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr8_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr9_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr10_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr11_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr12_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr13_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr14_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr15_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr16_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr17_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr18_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr19_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr20_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr21_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Vindija33.19/chr22_mq25_mapab100.vcf.gz",
];

/// DENISOVA_PARTS: chromosomes 1-22 (mapping quality 25, unique mappability).
const DENISOVA_PARTS: &[&str] = &[
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr1_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr2_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr3_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr4_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr5_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr6_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr7_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr8_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr9_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr10_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr11_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr12_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr13_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr14_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr15_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr16_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr17_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr18_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr19_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr20_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr21_mq25_mapab100.vcf.gz",
    "https://cdna.eva.mpg.de/neandertal/Vindija/VCF/Denisova/chr22_mq25_mapab100.vcf.gz",
];

pub fn source(id: &str) -> Option<&'static Source> {
    SOURCES.iter().chain(DEV_SOURCES).find(|s| s.id == id)
}

/// ACMG SF v3.3 genes (84): where a confirmed pathogenic variant is worth acting on.
/// Lee K. et al., Genetics in Medicine 2025;27(8):101454, doi:10.1016/j.gim.2025.101454.
/// Only the gene symbols, updated with each release of the program. In its recessive
/// genes the list asks to report only two copies (see the Health page).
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
    fn pgs_parts_match_the_scores() {
        let files: Vec<&str> = super::PGS_PARTS.iter().filter(|u| u.contains("/scores/PGS")).copied().collect();
        assert_eq!(files.len(), super::PGS_SCORES.len());
        for (u, id) in files.iter().zip(super::PGS_SCORES) {
            assert!(u.ends_with(&format!("/{id}_hmPOS_GRCh37.txt.gz")));
        }
    }

    #[test]
    fn acmg_list_is_complete() {
        assert_eq!(super::ACMG_SF_V3_3.len(), 84);
        let mut v = super::ACMG_SF_V3_3.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), 84);
    }

    #[test]
    fn shared_downloads_are_needed_twice() {
        // Each one is a file of at least two databases, all of them with the ClinVar
        // importer: the only one that leaves shared files to `Store::release_shared`.
        for u in super::SHARED_DOWNLOADS {
            let users: Vec<_> = super::SOURCES.iter().filter(|s| super::files_of(s).contains(u)).collect();
            assert!(users.len() >= 2, "{u}");
            assert!(users.iter().all(|s| s.importer == super::Importer::ClinVar), "{u}");
        }
    }
}
