//! Extras section: consanguinity (runs of homozygosity), sex chromosomes, kinship with a
//! relative's file, what the optional imputation adds, and what changed for you with the
//! last ClinVar update. Not a diagnosis: every result says how far it can be trusted.

pub mod clinvar;
pub mod freq;
pub mod imputation;
pub mod kinship;
pub mod level;
pub mod place;
pub mod roh;
pub mod sex;

use dna_core::{Build, Genome};
use dna_db::genetic_map::GeneticMap;
use dna_db::Store;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum ExtrasError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("{0}")]
    Kinship(#[from] kinship::KinshipError),
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExtrasReport {
    pub build: Build,
    pub chip: bool,
    /// Positions shown on GRCh37 (the file was there or was moved there).
    pub on_grch37: bool,
    /// The genetic map is installed; otherwise lengths in cM are approximate.
    pub map_real: bool,
    pub roh: roh::RohReport,
    pub sex: sex::SexReport,
    pub imputation: imputation::ImputationReport,
    pub clinvar: clinvar::ClinvarChanges,
    /// Filled when the person opens a relative's file.
    pub kinship: Option<kinship::KinshipReport>,
    pub bases_used: Vec<BaseUse>,
    pub imputed_positions: u64,
}

/// The grid of a whole genome in VCF for runs of homozygosity: one common position of 1000
/// Genomes (less common allele at 5 % or more) every 3,000 bases, about 860,000 on the
/// autosomes, as many as a chip reads (with one every 5,000 bases, 520,000, the runs came out
/// longer than with the chip positions of the same person: HG002 of GIAB, 32 cM against 25).
const GRID_BIN: u32 = 3_000;
const GRID_MAF: f32 = 0.05;

pub fn chrom_label(n: u8) -> String {
    match n {
        23 => "X".into(),
        24 => "Y".into(),
        25 => "MT".into(),
        n => n.to_string(),
    }
}

/// `read` is the file as read; `imputed`, the same file with deduced positions when the
/// person chose to analyse with imputation. Runs of homozygosity and kinship use only what
/// was read (deduced genotypes copy the reference haplotypes and would lengthen runs);
/// ClinVar changes use the deduced positions too, marked like in Health.
pub fn analyse(read: &Genome, imputed: Option<&Genome>, store: &Store, lang: &str) -> Result<ExtrasReport, ExtrasError> {
    let map = GeneticMap::from_store(store);
    let placed = place::place(read, store);
    let mut auto: Vec<place::Marker> = placed.markers.iter().copied().filter(|m| (1..=22).contains(&m.chrom) && !m.haploid).collect();
    // A whole genome in VCF lists only its differences, and runs of homozygosity are made of
    // positions equal on both copies, mostly the reference: the runs are sought on a grid of
    // common positions like a chip's, with the reference where the file lists nothing.
    let grid = if place::assumes_reference(read) && placed.on_grch37 { freq::Freqs::grid(store, GRID_BIN, GRID_MAF) } else { None };
    let reference_grid = grid.is_some();
    let freqs = if let Some((sites, f)) = grid {
        let on_grid: Vec<place::Marker> = auto.iter().copied().filter(|m| sites.binary_search_by(|s| (s.chrom, s.pos).cmp(&(m.chrom, m.pos))).is_ok()).collect();
        let mut p = place::Placed { markers: on_grid, on_grch37: true, assumed: 0 };
        place::add_reference(&mut p, read, store, &sites);
        auto = p.markers;
        Some(f)
    } else if placed.on_grch37 {
        let wanted: Vec<(u8, u32)> = auto.iter().map(|m| (m.chrom, m.pos)).collect();
        freq::Freqs::load(store, &wanted)
    } else {
        None
    };
    let mut roh = roh::detect(&auto, &map, freqs.as_ref());
    roh.reference_grid = reference_grid;
    let sex = sex::analyse(read);
    let imputation = imputed.map(imputation::summarise).unwrap_or_default();
    let clinvar = clinvar::changes(imputed.unwrap_or(read), store, lang)?;
    let mut used: Vec<String> = Vec::new();
    if !clinvar.source.is_empty() {
        used.push(clinvar.source.clone());
    }
    for id in ["genetic_map", "thousand_genomes"] {
        used.push(id.into());
    }
    if clinvar.available {
        used.push("gnomad_exomes".into());
        used.push(format!("orphanet_{lang}"));
    }
    match read.build {
        Build::GRCh36 => used.push("liftover_grch36".into()),
        Build::GRCh38 => used.push("liftover_grch38".into()),
        _ => {}
    }
    if imputed.is_some() {
        used.push("imputation_panel".into());
    }
    let bases_used = used
        .into_iter()
        .filter(|id| store.is_current(id))
        .map(|id| BaseUse { version: store.installed(&id).map(|i| i.version).unwrap_or_default(), id })
        .collect();
    Ok(ExtrasReport {
        build: read.build,
        chip: read.format.is_chip(),
        on_grch37: placed.on_grch37,
        map_real: map.real,
        roh,
        sex,
        imputation,
        clinvar,
        kinship: None,
        bases_used,
        imputed_positions: imputed.map(|g| g.imputed_count() as u64).unwrap_or(0),
    })
}

/// Compare the person's file with a relative's. Both only as read (deduced positions never
/// count), with the reference where a whole genome in VCF lists nothing.
pub fn compare(you: &Genome, relative: &Genome, store: &Store) -> Result<kinship::KinshipReport, ExtrasError> {
    let map = GeneticMap::from_store(store);
    // A whole genome in VCF gets the reference where it lists nothing (`place::place_all`).
    let mut both = place::place_all(&[you, relative], store).into_iter();
    let (a, b) = (both.next().expect("two files"), both.next().expect("two files"));
    // Positions must be on the same build to be compared.
    let same = a.on_grch37 == b.on_grch37 && (a.on_grch37 || you.build == relative.build);
    if !same {
        return Err(kinship::KinshipError::NoLiftover.into());
    }
    // Lengths in cM come from a GRCh37 map: without it the even approximation is used.
    let map = if a.on_grch37 { map } else { GeneticMap::approximate() };
    Ok(kinship::compare(&a, &b, you.format == relative.format, &map, Some(store))?)
}
