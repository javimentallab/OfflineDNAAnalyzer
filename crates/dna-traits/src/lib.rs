//! Traits section: eye, hair and skin colour with HIrisPlex-S (the four models of the
//! Erasmus MC web tool, computed here), single-gene traits from a table made for the program
//! (caffeine, alcohol, bitter taste, earwax…) and other traits from the GWAS Catalog.
//! Every result says how far it can be trusted (good, fair, poor) and why.

pub mod blood;
pub mod gwas;
pub mod hirisplex;
pub mod personality;
pub mod snp;
pub mod table;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod blood_tests;

pub use dna_health::classic::Reliability;
use dna_core::{Build, Genome, Sex};
use dna_db::Store;
use dna_health::genes::{GeneInfo, GeneVariant};
use dna_health::BaseUse;
use serde::Serialize;
use std::collections::BTreeMap;

/// Date of the embedded tables (models, single-gene traits, chosen GWAS traits).
pub const TABLES_VERSION: &str = "2026-11-17";

/// A single-gene trait whose variant the file does not read: which, in what gene and at what
/// rsID (said above the levels of its tab, which leave it out).
#[derive(Clone, Debug, Serialize)]
pub struct MissingSnp {
    pub id: &'static str,
    pub gene: &'static str,
    pub rsid: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct TraitsReport {
    pub chip: bool,
    pub build: Build,
    pub sex: Sex,
    /// Positions deduced by imputation in the analysed genome (0 = normal analysis).
    pub imputed_positions: u64,
    pub eye: Option<hirisplex::Prediction>,
    /// Hair colour, with hair shade.
    pub hair: Option<hirisplex::Prediction>,
    pub skin: Option<hirisplex::Prediction>,
    /// HIrisPlex-S models that could not be computed, and why.
    pub blocked: Vec<hirisplex::Blocked>,
    /// The 41 HIrisPlex-S variants and what the file has of each.
    pub hirisplex: Vec<hirisplex::CoverageSnp>,
    pub traits: Vec<table::TraitResult>,
    /// Traits of the table whose variant the file does not have.
    pub traits_missing: Vec<&'static str>,
    /// The gene and rsID of each of `traits_missing`, in the same order (absent in reports
    /// saved before 2-dic).
    pub traits_missing_snps: Vec<MissingSnp>,
    pub gwas: gwas::GwasResult,
    /// Every gene in the results, with its position and the 1000 Genomes frequencies.
    pub genes: Vec<GeneInfo>,
    pub bases_used: Vec<BaseUse>,
    /// Blood groups (tab of their own; absent in reports saved before it).
    pub blood: blood::BloodReport,
    /// Variants of four Big Five personality traits, for Mind and behaviour (absent in reports
    /// saved before 2-dic).
    pub personality: personality::PersonalityReport,
}

#[derive(Debug, thiserror::Error)]
pub enum TraitsError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
}

fn chrom_name(n: u8) -> String {
    match n {
        23 => "X".into(),
        24 => "Y".into(),
        25 => "MT".into(),
        n => n.to_string(),
    }
}

/// GRCh37 positions the imputation should keep even when it deduces the reference
/// genotype: without them a missing SNP would be ambiguous (not deduced, or reference).
pub fn imputation_sites(store: &Store) -> dna_impute::Sites {
    hirisplex::SITES
        .iter()
        .map(|x| (x.chrom, x.pos37))
        .chain(table::TRAITS.iter().map(|t| (t.snp.chrom, t.snp.pos37)))
        .chain(gwas::sites37(store))
        .chain(personality::sites37(store))
        .chain(blood::sites())
        .collect()
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<TraitsReport, TraitsError> {
    let hirisplex::Pigmentation { eye, hair, skin, blocked, coverage: hirisplex } = hirisplex::analyse(g);
    let (traits, traits_missing) = table::analyse(g);
    let traits_missing_snps = missing_snps(&traits_missing);
    let gwas = gwas::analyse(g, store, lang)?;
    let mut personality = personality::analyse(g, store)?;
    let to37 = dna_health::findings::ToDbBuild::load(store, g.build, Build::GRCh37);
    let blood = blood::analyse(g, to37.as_ref());
    // One pass over 1000 Genomes for the genes and for the strand of the personality variants.
    let (genes, sites) = gene_infos(g, store, [&eye, &hair, &skin], &traits, &gwas, &blood, &personality::wanted(&personality));
    personality::check_strand(&mut personality, &sites);
    let suffix = if g.build == Build::GRCh38 { "grch38" } else { "grch37" };
    let mut bases_used: Vec<BaseUse> = ["hirisplex_s", "traits_table"].iter().map(|id| BaseUse { id: id.to_string(), version: TABLES_VERSION.into() }).collect();
    bases_used.push(BaseUse { id: "blood_groups".into(), version: blood::VERSION.into() });
    let mut optional = vec!["gwas_catalog".to_string(), "thousand_genomes".to_string(), format!("genes_{suffix}")];
    match g.build {
        Build::GRCh36 => optional.push("liftover_grch36".into()),
        Build::GRCh37 if g.imputed_count() == 0 => optional.push("liftover_grch38".into()),
        Build::GRCh38 => optional.push("liftover_grch38".into()),
        _ => {}
    }
    if g.imputed_count() > 0 {
        optional.push("imputation_panel".into());
    }
    for id in optional {
        if store.is_current(&id) {
            bases_used.push(BaseUse { version: store.installed(&id).map(|i| i.version).unwrap_or_default(), id });
        }
    }
    Ok(TraitsReport {
        chip: g.format.is_chip(),
        build: g.build,
        sex: g.sex,
        imputed_positions: g.imputed_count() as u64,
        eye,
        hair,
        skin,
        blocked,
        hirisplex,
        traits,
        traits_missing,
        traits_missing_snps,
        gwas,
        genes,
        bases_used,
        blood,
        personality,
    })
}

/// The gene and rsID of the single-gene traits `ids`, in the same order.
pub(crate) fn missing_snps(ids: &[&'static str]) -> Vec<MissingSnp> {
    ids.iter()
        .filter_map(|id| table::TRAITS.iter().find(|t| t.id == *id))
        .map(|t| MissingSnp { id: t.id, gene: t.snp.gene, rsid: t.snp.rsid })
        .collect()
}

fn variant(chrom: u8, pos37: Option<u32>, rsid: i64, reference: String, alternate: String, genotype: String, from: &str) -> GeneVariant {
    GeneVariant {
        chrom: chrom_name(chrom),
        pos: pos37.unwrap_or(0),
        rsid: Some(rsid),
        reference,
        alternate,
        genotype,
        from: from.into(),
        kg: None,
        gnomad: None,
    }
}

/// One card per gene for the 1000 Genomes and RefSeq tabs: the variants of the results
/// with their frequency in each population, and where the gene is. Also the 1000 Genomes
/// records of the GRCh37 sites `extra`, read in the same pass.
fn gene_infos(
    g: &Genome,
    store: &Store,
    pigmentation: [&Option<hirisplex::Prediction>; 3],
    traits: &[table::TraitResult],
    gw: &gwas::GwasResult,
    blood: &blood::BloodReport,
    extra: &[(u8, u32)],
) -> (Vec<GeneInfo>, Vec<dna_db::postable::Record>) {
    let mut genes: BTreeMap<String, GeneInfo> = BTreeMap::new();
    let mut add = |gene: &str, v: GeneVariant| {
        genes
            .entry(gene.to_string())
            .or_insert_with(|| GeneInfo { symbol: gene.to_string(), location: None, clingen: vec![], orphanet: vec![], variants: vec![] })
            .variants
            .push(v);
    };
    for u in pigmentation.into_iter().flatten().flat_map(|p| p.snps.iter()) {
        let s = hirisplex::site(u.rsid);
        if let (Some(gt), false) = (&u.genotype, s.is_insertion()) {
            add(u.gene, variant(s.chrom, Some(s.pos37), u.rsid as i64, s.reference.to_string(), s.alt.to_string(), gt.clone(), "hirisplex_s"));
        }
    }
    for t in traits {
        add(t.gene, variant(t.chrom, Some(t.pos37), t.rsid as i64, t.reference.to_string(), t.alt.to_string(), t.genotype.clone(), "traits_table"));
    }
    for u in blood.results.iter().flat_map(|b| b.reads.iter()) {
        if u.reference.len() == 1 && u.alt.len() == 1 && !u.genotype.is_empty() {
            add(u.gene, variant(u.chrom, Some(u.pos37), u.rsid as i64, u.reference.to_string(), u.alt.to_string(), u.genotype.clone(), "blood_groups"));
        }
    }
    // Catalogue variants: their GRCh37 position, to look up the frequencies.
    let lift = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok());
    for f in &gw.findings {
        let Some(c) = dna_core::Chrom::parse(&f.chrom) else { continue };
        let pos37 = match (g.build, u32::try_from(f.rsid).ok().and_then(|r| g.by_rsid(r))) {
            // The mitochondria keeps its position (rCRS on both builds, `dna_core::mt`), not the
            // file's (a file on GRCh37 can number it on hg19's `chrM`).
            _ if c == dna_core::Chrom::MT => f.pos38,
            (Build::GRCh37, Some(v)) => Some(v.pos),
            _ => f.pos38.and_then(|p| lift.as_ref()?.map(c.index(), p)).map(|x| x.1),
        };
        for gene in &f.genes {
            add(gene, variant(c.index(), pos37, f.rsid, String::new(), f.allele.clone(), f.genotype.clone(), "gwas_catalog"));
        }
    }
    for gi in genes.values_mut() {
        gi.variants.sort_by(|a, b| (a.pos, &a.rsid, &a.from).cmp(&(b.pos, &b.rsid, &b.from)));
        gi.variants.dedup_by(|a, b| a.rsid == b.rsid && a.from == b.from);
    }
    // 1000 Genomes: frequencies of the alternative allele of the site that holds the allele.
    let mut wanted: Vec<(u8, u32)> = genes
        .values()
        .flat_map(|g| g.variants.iter())
        .filter(|v| v.pos > 0)
        .filter_map(|v| dna_core::Chrom::parse(&v.chrom).map(|c| (c.index(), v.pos)))
        .collect();
    wanted.extend_from_slice(extra);
    wanted.sort();
    wanted.dedup();
    let mut extra_recs = vec![];
    if let Ok(Some(t)) = store.table("thousand_genomes") {
        let recs = t.lookup(&wanted).unwrap_or_default();
        extra_recs = recs.iter().filter(|r| extra.contains(&(r.chrom, r.pos))).cloned().collect();
        for gi in genes.values_mut() {
            for v in &mut gi.variants {
                let Some(c) = dna_core::Chrom::parse(&v.chrom) else { continue };
                let code = dna_db::postable::base_code(&v.alternate);
                let hit = recs.iter().find(|r| r.chrom == c.index() && r.pos == v.pos && (Some(r.alt) == code || (v.reference.is_empty() && Some(r.reference) == code)));
                if let Some(r) = hit {
                    v.reference = dna_db::postable::code_base(r.reference).to_string();
                    v.alternate = dna_db::postable::code_base(r.alt).to_string();
                    v.kg = Some(r.values.clone());
                }
            }
        }
    }
    let suffix = if g.build == Build::GRCh38 { "grch38" } else { "grch37" };
    if let Some(conn) = store.open(&format!("genes_{suffix}")).ok().flatten()
        && let Ok(idx) = dna_db::genes::GeneIndex::load(&conn)
    {
        for gi in genes.values_mut() {
            gi.location = idx.locate(&gi.symbol).map(|(c, s, e)| (chrom_name(c), s, e));
        }
    }
    (genes.into_values().collect(), extra_recs)
}
