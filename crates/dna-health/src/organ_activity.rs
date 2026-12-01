//! Activity by organ (tab of Health, database GTEx, `dna_db::gtex`): the variants of the file
//! that make a gene work more or less in some organ or tissue (eQTL), with how much, counting
//! the copies of the allele that does it. It describes how active a gene is, not a disease.
//!
//! What is shown: GTEx's fine-mapped lead variants (SuSiE) that the file reads and of which it
//! carries the alternative allele (with none of it, nothing changes); in genes that make a
//! protein; only where GTEx is almost sure that the variant is the one that changes the gene
//! (posterior inclusion probability `MIN_PIP`) and only genes where, in some tissue, the
//! activity at least doubles or halves (`MIN_FOLD`). The rest is counted (`other_genes`),
//! not shown: with a chip, a person carries thousands of eQTLs of small effect.
//!
//! How much: GTEx gives the allelic fold change (aFC, log2): how much more the gene works on a
//! copy of the chromosome with the alternative allele than on one with the reference allele.
//! With one copy the gene works (1 + 2^aFC) / 2 times as much as without it; with two, 2^aFC
//! times (Mohammadi et al. 2017); on a single X or Y, 2^aFC.
//!
//! Level: GTEx gives no classification of how certain a result is (its PIP is a probability,
//! not a class), so every result is unrated (rule of the author: Fiable / Con dudas / Poco
//! fiable only from a database's own classification). A position deduced by imputation is
//! said in the card (`reasons`), as CADD does.

use crate::classic::Reliability;
use dna_core::{Allele, Build, Chrom, Genome, Genotype, Variant};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

pub use dna_db::gtex::ID;

/// Only variants GTEx gives at least this posterior inclusion probability (90 %).
pub const MIN_PIP: f64 = 0.9;
/// Only genes whose activity, with your copies, at least doubles or halves in some tissue.
pub const MIN_FOLD: f64 = 2.0;
/// Only genes that make a protein.
const BIOTYPE: &str = "protein_coding";

#[derive(Clone, Debug, Serialize)]
pub struct TissueEffect {
    /// GTEx's name (`Brain_Cerebellum`).
    pub tissue: String,
    /// Activity with your copies, relative to someone without the allele (1 = the same).
    pub fold: f64,
    /// GTEx's allelic fold change (log2) and its standard error.
    pub afc: f64,
    pub afc_se: Option<f64>,
    pub pip: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct OrganVariant {
    pub rsid: Option<u32>,
    pub chrom: String,
    /// Position on the file's build.
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub genotype: String,
    /// Copies of the alternative allele (1 or 2).
    pub copies: u8,
    pub imputed: bool,
    /// Tissues where GTEx is almost sure of this variant, the largest change first.
    pub tissues: Vec<TissueEffect>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MedlineLink {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct OrganGene {
    pub symbol: String,
    pub ensembl: String,
    /// Always `None`: GTEx gives no classification.
    pub reliability: Option<Reliability>,
    /// Codes of the notes of the reading (`imputed`).
    pub reasons: Vec<String>,
    pub variants: Vec<OrganVariant>,
    /// Its page in MedlinePlus Genetics, when that database is installed and has it.
    pub medlineplus: Option<MedlineLink>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct OrganSection {
    /// GTEx, or the chain the file's build needs, not installed: nothing is read.
    pub missing_base: Option<String>,
    pub genes: Vec<OrganGene>,
    /// Other genes whose activity your variants change, less or with less certainty.
    pub other_genes: u32,
    pub min_pip: f64,
    pub min_fold: f64,
}

/// The activity of the gene with `copies` copies of an allele of aFC `afc` (log2), relative
/// to none; `haploid`: a single copy of the chromosome.
pub fn fold(afc: f64, copies: u8, haploid: bool) -> f64 {
    let r = 2f64.powf(afc);
    match (copies, haploid) {
        (0, _) => 1.0,
        (_, true) | (2.., _) => r,
        (1, false) => (1.0 + r) / 2.0,
    }
}

fn chrom_of(n: u8) -> Option<Chrom> {
    match n {
        23 => Some(Chrom::X),
        24 => Some(Chrom::Y),
        n => Chrom::autosome(n),
    }
}

fn complement(a: &Allele) -> Option<Allele> {
    a.complement()
}

/// Copies of `alt` in a genotype read on either strand (the other strand only when the pair
/// is not A/T or C/G); `None` when the genotype does not fit the two alleles.
pub fn copies(gt: &Genotype, rf: &str, alt: &str) -> Option<u8> {
    let alleles = gt.alleles();
    if alleles.is_empty() || alleles.iter().any(|a| a.is_chip_indel()) {
        return None;
    }
    let count = |al: &[Allele]| -> Option<u8> {
        let mut n = 0;
        for a in al {
            if a.matches_seq(alt) {
                n += 1;
            } else if !a.matches_seq(rf) {
                return None;
            }
        }
        Some(n)
    };
    let own: Vec<Allele> = alleles.iter().map(|a| (*a).clone()).collect();
    if let Some(n) = count(&own) {
        return Some(n);
    }
    let palindromic = matches!((rf, alt), ("A", "T") | ("T", "A") | ("C", "G") | ("G", "C"));
    if rf.len() == 1 && alt.len() == 1 && !palindromic {
        let flipped: Option<Vec<Allele>> = alleles.iter().map(|a| complement(a)).collect();
        return flipped.and_then(|f| count(&f));
    }
    None
}

struct Row {
    chrom: u8,
    pos37: Option<u32>,
    pos38: u32,
    rf: String,
    alt: String,
    symbol: String,
    ensembl: String,
    biotype: String,
    tissue: String,
    pip: f64,
    afc: f64,
    afc_se: Option<f64>,
}

fn load_rows(c: &rusqlite::Connection) -> rusqlite::Result<Vec<Row>> {
    let mut st = c.prepare(
        "SELECT e.chrom, e.pos37, e.pos38, e.ref, e.alt, g.symbol, g.ensembl, g.biotype, t.name, e.pip, e.afc, e.afc_se
         FROM eqtl e JOIN gene g ON g.id = e.gene JOIN tissue t ON t.id = e.tissue",
    )?;
    st.query_map([], |r| {
        Ok(Row {
            chrom: r.get(0)?,
            pos37: r.get(1)?,
            pos38: r.get(2)?,
            rf: r.get(3)?,
            alt: r.get(4)?,
            symbol: r.get(5)?,
            ensembl: r.get(6)?,
            biotype: r.get(7)?,
            tissue: r.get(8)?,
            pip: r.get(9)?,
            afc: r.get(10)?,
            afc_se: r.get(11)?,
        })
    })?
    .collect()
}

pub fn section(g: &Genome, store: &Store) -> OrganSection {
    let base = |missing: &str| OrganSection { missing_base: Some(missing.to_string()), min_pip: MIN_PIP, min_fold: MIN_FOLD, ..Default::default() };
    let Some(conn) = store.is_current(ID).then(|| store.open(ID).ok().flatten()).flatten() else { return base(ID) };
    // GTEx has both builds; a GRCh36 file is placed on GRCh37 with its chain.
    let from36 = if g.build == Build::GRCh36 {
        match crate::findings::ToDbBuild::load(store, Build::GRCh36, Build::GRCh37) {
            Some(t) => {
                let mut m: HashMap<(u8, u32), Vec<&Variant>> = HashMap::new();
                for v in &g.variants {
                    if let Some(k) = t.map(v.chrom.index(), v.pos) {
                        m.entry(k).or_default().push(v);
                    }
                }
                Some(m)
            }
            None => return base("liftover_grch36"),
        }
    } else {
        None
    };
    let Ok(rows) = load_rows(&conn) else { return base(ID) };
    analyse(g, rows, from36.as_ref(), dna_db_medline(store))
}

/// The MedlinePlus Genetics gene pages (name and address), when it is installed.
fn dna_db_medline(store: &Store) -> HashMap<String, MedlineLink> {
    let mut out = HashMap::new();
    if let Ok(Some(c)) = store.open("medlineplus_genetics")
        && let Ok(mut st) = c.prepare("SELECT symbol, name, url FROM gene")
        && let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
    {
        for (s, name, url) in rows.flatten() {
            out.insert(s, MedlineLink { name, url });
        }
    }
    out
}

fn analyse(g: &Genome, rows: Vec<Row>, from36: Option<&HashMap<(u8, u32), Vec<&Variant>>>, medline: HashMap<String, MedlineLink>) -> OrganSection {
    let b38 = g.build == Build::GRCh38;
    // (gene, variant position) -> the variant read and its tissues.
    let mut found: BTreeMap<(String, u8, u32, String), (Row, OrganVariant)> = BTreeMap::new();
    let mut carried_genes: std::collections::HashSet<String> = std::collections::HashSet::new();
    for row in rows {
        let Some(chrom) = chrom_of(row.chrom) else { continue };
        let pos = if b38 { Some(row.pos38) } else { row.pos37 };
        let Some(pos) = pos else { continue };
        let at: Vec<&Variant> = match from36 {
            Some(m) => m.get(&(row.chrom, pos)).cloned().unwrap_or_default(),
            None => g.at(chrom, pos).iter().collect(),
        };
        let Some((v, n)) = at.iter().find_map(|v| copies(&v.genotype, &row.rf, &row.alt).map(|n| (*v, n))) else { continue };
        if n == 0 {
            continue;
        }
        carried_genes.insert(row.ensembl.clone());
        if row.biotype != BIOTYPE || row.pip < MIN_PIP {
            continue;
        }
        let haploid = matches!(v.genotype, Genotype::Haploid(_));
        let effect = TissueEffect { tissue: row.tissue.clone(), fold: fold(row.afc, n, haploid), afc: row.afc, afc_se: row.afc_se, pip: row.pip };
        let key = (row.ensembl.clone(), row.chrom, row.pos38, row.alt.clone());
        let entry = found.entry(key).or_insert_with(|| {
            let ov = OrganVariant {
                rsid: v.rsid,
                chrom: chrom.to_string(),
                pos: v.pos,
                reference: row.rf.clone(),
                alternate: row.alt.clone(),
                genotype: v.genotype.display(),
                copies: n,
                imputed: v.imputed.is_some(),
                tissues: Vec::new(),
            };
            (row, ov)
        });
        entry.1.tissues.push(effect);
    }
    let size = |f: f64| f.log2().abs();
    let mut by_gene: BTreeMap<String, OrganGene> = BTreeMap::new();
    for ((ensembl, ..), (row, mut v)) in found {
        v.tissues.sort_by(|a, b| size(b.fold).total_cmp(&size(a.fold)).then_with(|| a.tissue.cmp(&b.tissue)));
        let gene = by_gene.entry(ensembl.clone()).or_insert_with(|| OrganGene {
            symbol: row.symbol.clone(),
            ensembl,
            reliability: None,
            reasons: Vec::new(),
            variants: Vec::new(),
            medlineplus: medline.get(&row.symbol).cloned(),
        });
        if v.imputed && !gene.reasons.iter().any(|r| r == "imputed") {
            gene.reasons.push("imputed".into());
        }
        gene.variants.push(v);
    }
    let biggest = |g: &OrganGene| g.variants.iter().flat_map(|v| v.tissues.iter()).map(|t| size(t.fold)).fold(0.0, f64::max);
    let threshold = MIN_FOLD.log2();
    let mut genes: Vec<OrganGene> = by_gene.into_values().filter(|g| biggest(g) >= threshold - 1e-9).collect();
    genes.sort_by(|a, b| biggest(b).total_cmp(&biggest(a)).then_with(|| a.symbol.cmp(&b.symbol)));
    for gene in &mut genes {
        gene.variants.sort_by(|a, b| {
            let m = |v: &OrganVariant| v.tissues.first().map_or(0.0, |t| size(t.fold));
            m(b).total_cmp(&m(a))
        });
    }
    let other_genes = carried_genes.len().saturating_sub(genes.len()) as u32;
    OrganSection { missing_base: None, genes, other_genes, min_pip: MIN_PIP, min_fold: MIN_FOLD }
}

/// The positions a sequencing file has to genotype for this tab, on the file's build (GRCh38
/// for GRCh38, GRCh37 otherwise): the single-base variants that can be shown.
pub fn sequencing_sites(store: &Store, build: Build) -> Option<(Build, Vec<crate::seq_sites::SeqSite>)> {
    let c = store.is_current(ID).then(|| store.open(ID).ok().flatten()).flatten()?;
    let b38 = build == Build::GRCh38;
    let mut st = c
        .prepare(&format!(
            "SELECT DISTINCT e.chrom, {} , e.ref, e.alt FROM eqtl e JOIN gene g ON g.id = e.gene
             WHERE e.pip >= ?1 AND g.biotype = '{BIOTYPE}' AND length(e.ref) = 1 AND length(e.alt) = 1",
            if b38 { "e.pos38" } else { "e.pos37" }
        ))
        .ok()?;
    let rows = st
        .query_map([MIN_PIP], |r| Ok((r.get::<_, u8>(0)?, r.get::<_, Option<u32>>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))
        .ok()?;
    let sites = rows
        .flatten()
        .filter_map(|(c, p, rf, alt)| Some((c, p?, rf.bytes().next(), alt.bytes().next(), None)))
        .collect();
    Some((if b38 { Build::GRCh38 } else { Build::GRCh37 }, sites))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dna_core::{Format, Sex};

    fn var(chrom: Chrom, pos: u32, a: Allele, b: Allele) -> Variant {
        Variant { chrom, pos, rsid: Some(pos), reference: None, genotype: Genotype::Diploid(a, b), imputed: None }
    }

    #[allow(clippy::too_many_arguments)]
    fn row(pos37: u32, rf: &str, alt: &str, symbol: &str, tissue: &str, pip: f64, afc: f64, biotype: &str) -> Row {
        Row {
            chrom: 1,
            pos37: Some(pos37),
            pos38: pos37 + 1000,
            rf: rf.into(),
            alt: alt.into(),
            symbol: symbol.into(),
            ensembl: format!("ENSG_{symbol}"),
            biotype: biotype.into(),
            tissue: tissue.into(),
            pip,
            afc,
            afc_se: Some(0.1),
        }
    }

    #[test]
    fn fold_counts_the_copies() {
        assert_eq!(fold(1.0, 2, false), 2.0);
        assert_eq!(fold(1.0, 1, false), 1.5);
        assert_eq!(fold(-1.0, 2, false), 0.5);
        assert_eq!(fold(1.0, 1, true), 2.0);
        assert_eq!(fold(3.0, 0, false), 1.0);
    }

    #[test]
    fn copies_on_both_strands() {
        let gt = |a, b| Genotype::Diploid(a, b);
        assert_eq!(copies(&gt(Allele::C, Allele::A), "C", "A"), Some(1));
        assert_eq!(copies(&gt(Allele::A, Allele::A), "C", "A"), Some(2));
        assert_eq!(copies(&gt(Allele::C, Allele::C), "C", "A"), Some(0));
        // Other strand: G/T is C/A.
        assert_eq!(copies(&gt(Allele::T, Allele::T), "C", "A"), Some(2));
        // A/T: the strand cannot be told, and T is not on the plus strand list.
        assert_eq!(copies(&gt(Allele::G, Allele::G), "A", "T"), None);
        assert_eq!(copies(&gt(Allele::Del, Allele::Ins), "C", "A"), None);
        assert_eq!(copies(&Genotype::NoCall, "C", "A"), None);
    }

    #[test]
    fn keeps_large_and_sure_changes_by_gene() {
        let g = Genome::from_variants(
            Format::TwentyThreeAndMe,
            Build::GRCh37,
            Sex::Unknown,
            vec![
                var(Chrom::autosome(1).unwrap(), 100, Allele::A, Allele::A),
                var(Chrom::autosome(1).unwrap(), 200, Allele::C, Allele::A),
                var(Chrom::autosome(1).unwrap(), 300, Allele::C, Allele::C),
                var(Chrom::autosome(1).unwrap(), 400, Allele::A, Allele::A),
                var(Chrom::autosome(1).unwrap(), 500, Allele::A, Allele::A),
            ],
        );
        let rows = vec![
            // Two copies of A: x4 in liver, x0.5^... in lung: shown, liver first.
            row(100, "C", "A", "BIG", "Lung", 0.95, -0.5, "protein_coding"),
            row(100, "C", "A", "BIG", "Liver", 0.99, 2.0, "protein_coding"),
            // One copy: (1 + 2^1) / 2 = 1.5: too small, counted.
            row(200, "C", "A", "SMALL", "Liver", 0.99, 1.0, "protein_coding"),
            // No copy: nothing.
            row(300, "C", "A", "NONE", "Liver", 0.99, 3.0, "protein_coding"),
            // Unsure (PIP 0.6): counted, not shown.
            row(400, "C", "A", "UNSURE", "Liver", 0.6, 3.0, "protein_coding"),
            // Not a protein gene: counted, not shown.
            row(500, "C", "A", "LNC", "Liver", 0.99, 3.0, "lncRNA"),
        ];
        let s = analyse(&g, rows, None, HashMap::new());
        assert_eq!(s.genes.len(), 1);
        let big = &s.genes[0];
        assert_eq!(big.symbol, "BIG");
        assert_eq!(big.reliability, None);
        assert_eq!(big.variants[0].copies, 2);
        assert_eq!(big.variants[0].tissues.iter().map(|t| t.tissue.as_str()).collect::<Vec<_>>(), ["Liver", "Lung"]);
        assert_eq!(big.variants[0].tissues[0].fold, 4.0);
        assert_eq!(s.other_genes, 3);
    }

    /// With a real file and a store with GTEx (and the chain its build needs):
    /// `DNA_GTEX_STORE=<store> DNA_GENOME=<file> cargo test -p dna-health organ_activity::tests::real_file -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_file() {
        let store = Store::new(std::env::var("DNA_GTEX_STORE").expect("DNA_GTEX_STORE")).unwrap();
        let g = Genome::open(std::path::Path::new(&std::env::var("DNA_GENOME").expect("DNA_GENOME"))).unwrap();
        let t = std::time::Instant::now();
        let s = section(&g, &store);
        let tissues: usize = s.genes.iter().flat_map(|g| &g.variants).map(|v| v.tissues.len()).sum();
        eprintln!("{:?}: {} genes shown, {} tissue effects, {} other genes, {:?}", s.missing_base, s.genes.len(), tissues, s.other_genes, t.elapsed());
        for gene in s.genes.iter().take(5) {
            let v = &gene.variants[0];
            eprintln!("  {} {} {}x {:?}", gene.symbol, v.genotype, v.copies, v.tissues.iter().take(3).map(|t| (&t.tissue, (t.fold * 100.0).round() / 100.0)).collect::<Vec<_>>());
        }
        if let Ok(out) = std::env::var("DNA_ORGAN_JSON") {
            std::fs::write(out, serde_json::to_string(&s).unwrap()).unwrap();
        }
        assert!(s.missing_base.is_none() && !s.genes.is_empty());
    }

    #[test]
    fn grch38_files_use_the_grch38_positions() {
        let g = Genome::from_variants(Format::Vcf, Build::GRCh38, Sex::Unknown, vec![var(Chrom::autosome(1).unwrap(), 1100, Allele::A, Allele::A)]);
        let s = analyse(&g, vec![row(100, "C", "A", "BIG", "Liver", 0.99, 2.0, "protein_coding")], None, HashMap::new());
        assert_eq!(s.genes.len(), 1);
        assert_eq!(s.genes[0].variants[0].pos, 1100);
    }
}
