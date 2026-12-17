//! CPIC: star alleles and phenotype of each pharmacogene from the file, and the CPIC
//! recommendations for the medicines that depend on them.
//!
//! Each allele is defined by the variants it carries (GRCh38 positions with rsids). With
//! unphased chip genotypes, every pair of alleles the readings allow is tried (`pairs`); the
//! one given is the greedy assignment (the alleles explaining more variants first, at most
//! two copies; the rest is the reference allele), and the other pairs that explain the
//! readings as well are said when they give another phenotype. The phenotype comes from the
//! function or activity of the two alleles, through CPIC's own lookup.

use crate::classic::Reliability;
use crate::disease_refs::worse;
use dna_core::code::complement_byte as comp;
use dna_core::{Allele, Build, Chrom, Genome, Genotype};
use dna_db::Store;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CallNote {
    /// Needs copy number or structural changes (CYP2D6), HLA typing or the X chromosome.
    NotReadableFromChip,
    /// None of the positions that define its alleles is in the file.
    NoPositionsRead,
    /// More than two alleles fit the readings: the combination cannot be resolved.
    Ambiguous,
    /// Some positions that define alleles with a changed function are not in the file.
    MissingPositions,
    /// Some alleles are insertions, deletions or structural changes a chip cannot see.
    UnseenAlleleTypes,
    /// The file does not say which variants sit on the same copy of the gene, and the
    /// combinations that fit do not all give the same phenotype (NAT2).
    PhaseAmbiguous,
    /// Read with a short panel of published variants, not with the full allele table of CPIC
    /// (NAT2, BCHE): alleles outside the panel are not seen.
    OwnPanel,
    /// Read from the reads of a whole genome (BAM or CRAM), not from a chip.
    FromReads,
    /// Few reads at the gene: the reading is noisy.
    LowReadDepth,
    /// The number of copies of the gene is not close to a whole number.
    FuzzyCopyNumber,
    /// The reads show variants that no star allele explains.
    UnexplainedVariants,
    /// Two copies of the gene could hide a deletion next to a duplication.
    DeletionHidden,
    /// Alleles with different names share the exons that were typed (HLA).
    SameTypedExons,
    /// Reads that fit no allele of the database (a new allele, or another gene).
    OddReads,
    /// Parts of the typed exons have few reads.
    PartlyCovered,
    /// HLA typed from the reads: experimental, always unreliable, to confirm with a clinical test.
    Experimental,
    /// An allele found has, in CPIC's table, a position that may or may not carry a repeat
    /// (NUDT15 *3: `GAGTCG(3) or GAGTCG(4)`); the file does not read repeats, so the allele was
    /// recognised by its other variants.
    RepeatNotRead,
    /// The file lists only the differences of a whole genome (or is a gVCF): positions it does
    /// not list were taken as the reference.
    AbsentAsReference,
    /// The file lists only the differences and nothing says it is a whole genome (an exome,
    /// a panel): positions it does not list were not tested.
    VariantsOnly,
    /// Some positions of the gene were deduced by imputation, not read: the call is not to be
    /// trusted.
    Imputed,
    /// Some positions are on the mitochondria and nothing tells for sure whether the file
    /// numbers it on the rCRS or on the Yoruba sequence of UCSC hg19's `chrM`, two bases apart
    /// (`dna_core::mt::decide`): the call is not to be trusted.
    MtNumbering,
}

#[derive(Clone, Debug, Serialize)]
pub struct CalledAllele {
    pub name: String,
    pub function: String,
    pub activity: Option<String>,
    /// HLA: other two-field alleles with the same typed exons.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
    /// Fuerza de la evidencia con la que CPIC da a este alelo su función, tal como la escribe
    /// su tabla (`strength`: «Definitive», «Strong», «Moderate», «Limited», «Inadequate»,
    /// «No evidence»); `None` cuando CPIC no la da. La pone `analyse_with` para todos los genes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneCall {
    pub gene: String,
    pub diplotype: Option<String>,
    pub alleles: Vec<CalledAllele>,
    pub phenotype: Option<String>,
    pub activity_score: Option<String>,
    pub consultation: Option<String>,
    /// Nivel de CPIC (norma del autor: solo la clasificación de la base): la fuerza de la
    /// evidencia de la función de los alelos (`evidence_level`), la más baja de los que CPIC
    /// gradúa (uno sin grado es neutral), bajada por `reading`. `None` cuando CPIC no gradúa
    /// ninguno de los dos o no hay diplotipo.
    pub reliability: Option<Reliability>,
    /// El nivel de CPIC, solo cuando la lectura de tu fichero lo bajó (la tarjeta lo avisa).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    /// Lo que vale la lectura del fichero en este gen (posiciones que faltan, fase dudosa,
    /// lecturas de un BAM…). No es un nivel de la base: solo baja el de CPIC y el de las
    /// recomendaciones, DPWG, FDA y ClinPGx que se apoyan en este gen.
    #[serde(skip)]
    pub reading: Reliability,
    pub notes: Vec<CallNote>,
    pub positions_read: u32,
    pub positions_total: u32,
    /// rsids that define alleles with a changed function and are not in the file.
    pub missing: Vec<String>,
    /// What recommendations use for this gene: phenotype or activity score.
    #[serde(skip)]
    pub lookup_value: Option<String>,
    /// Other phenotypes that also fit the readings when the phase is unknown; the one in
    /// `phenotype` is the most likely.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<String>,
    /// More values the recommendations may ask for (HLA: `*57:01 negative`, `*15:02 negative`…).
    #[serde(skip)]
    pub lookup_values: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DrugRecommendation {
    pub drug: String,
    pub genes: Vec<String>,
    /// Gene -> phenotype or activity score the recommendation applies to.
    pub applies_to: BTreeMap<String, String>,
    pub implications: BTreeMap<String, String>,
    pub recommendation: String,
    /// Strong, Moderate, Optional, No Recommendation.
    pub classification: String,
    pub population: String,
    pub comments: Option<String>,
    pub guideline: Option<String>,
    pub guideline_url: Option<String>,
    /// CPIC's strength of the recommendation (Strong Fiable, Moderate Con dudas, Optional Poco
    /// fiable), lowered to the least reliable of the gene readings it rests on (decided by the
    /// author, 25-nov); `None` for "No Recommendation" or none given.
    pub reliability: Option<Reliability>,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    /// The English originals of the translated texts, to show the result in another language
    /// without analysing it again (none when nothing was translated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<RecommendationEn>,
}

/// The English originals of a recommendation's texts.
#[derive(Clone, Debug, Default, Serialize)]
pub struct RecommendationEn {
    pub drug: String,
    pub implications: BTreeMap<String, String>,
    pub recommendation: String,
    pub comments: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct CpicResult {
    pub calls: Vec<GeneCall>,
    pub recommendations: Vec<DrugRecommendation>,
    /// Gene -> English original of its `consultation`, only for those translated (to show the
    /// result in another language without analysing it again).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub consultation_en: BTreeMap<String, String>,
}

/// Translations of CPIC texts and medicine names shipped with the program:
/// `english<TAB>translation` lines.
pub(crate) fn translations(lang: &str) -> HashMap<String, &'static str> {
    let t = match lang {
        "es" => include_str!("../data/cpic/es.tsv"),
        "pt" => include_str!("../data/cpic/pt.tsv"),
        "fr" => include_str!("../data/cpic/fr.tsv"),
        "de" => include_str!("../data/cpic/de.tsv"),
        "it" => include_str!("../data/cpic/it.tsv"),
        "nl" => include_str!("../data/cpic/nl.tsv"),
        "pl" => include_str!("../data/cpic/pl.tsv"),
        "ru" => include_str!("../data/cpic/ru.tsv"),
        "uk" => include_str!("../data/cpic/uk.tsv"),
        "ja" => include_str!("../data/cpic/ja.tsv"),
        "ko" => include_str!("../data/cpic/ko.tsv"),
        "th" => include_str!("../data/cpic/th.tsv"),
        "hi" => include_str!("../data/cpic/hi.tsv"),
        "nb" => include_str!("../data/cpic/nb.tsv"),
        "sv" => include_str!("../data/cpic/sv.tsv"),
        "da" => include_str!("../data/cpic/da.tsv"),
        "fi" => include_str!("../data/cpic/fi.tsv"),
        "cs" => include_str!("../data/cpic/cs.tsv"),
        "hu" => include_str!("../data/cpic/hu.tsv"),
        "tr" => include_str!("../data/cpic/tr.tsv"),
        "vi" => include_str!("../data/cpic/vi.tsv"),
        "id" => include_str!("../data/cpic/id.tsv"),
        "ar" => include_str!("../data/cpic/ar.tsv"),
        "he" => include_str!("../data/cpic/he.tsv"),
        "zh" | "zh-CN" => include_str!("../data/cpic/zh-CN.tsv"),
        _ => "",
    };
    t.lines().filter_map(|l| l.split_once('\t')).map(|(en, tr)| (en.to_string(), tr)).collect()
}

/// The text in the chosen language, or the original when there is no translation.
pub(crate) fn tr(map: &HashMap<String, &'static str>, text: &str) -> String {
    let key: String = text.replace(['\t', '\r', '\n'], " ").trim().to_string();
    map.get(&key).map(|x| x.to_string()).unwrap_or_else(|| text.to_string())
}

fn table(c: &rusqlite::Connection, name: &str) -> Vec<Value> {
    c.query_row("SELECT json FROM tbl WHERE name=?1", [name], |r| r.get::<_, String>(0))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

fn s(v: &Value, k: &str) -> Option<String> {
    match v.get(k)? {
        Value::String(x) => Some(x.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn i(v: &Value, k: &str) -> Option<i64> {
    v.get(k)?.as_i64()
}

fn base(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(b'A'),
        Allele::C => Some(b'C'),
        Allele::G => Some(b'G'),
        Allele::T => Some(b'T'),
        _ => None,
    }
}

/// The bases of an IUPAC ambiguity code (`R` = A or G); empty for anything else.
fn iupac(c: u8) -> &'static [u8] {
    match c {
        b'R' => b"AG",
        b'Y' => b"CT",
        b'S' => b"CG",
        b'W' => b"AT",
        b'K' => b"GT",
        b'M' => b"AC",
        b'B' => b"CGT",
        b'D' => b"AGT",
        b'H' => b"ACT",
        b'V' => b"ACG",
        b'N' => b"ACGT",
        _ => b"",
    }
}

/// What one value of CPIC's allele table asks of the file at its position.
#[derive(Debug, PartialEq)]
enum Need {
    /// This base.
    Base(u8),
    /// Either of these bases, the reference among them: CPIC's "ambiguous change", a
    /// variant present in some but not all sub-alleles of the allele (an IUPAC code, `R`, or
    /// `A or G`). It does not decide the allele; when the variant is there, it is the
    /// allele's.
    Either(Vec<u8>),
    /// Either of several values, the reference among them, that the file cannot read (a
    /// repeat: `GAGTCG(3) or GAGTCG(4)`). It does not decide the allele either.
    EitherUnread,
    /// Something a chip or a VCF read site by site cannot see (an insertion, a deletion, a
    /// repeat, a value without the reference among its options).
    Unseen,
}

/// What `value` asks of the file at a location whose reference base is `reference` and
/// whose value in the reference allele of the gene is `reference_value`. CPIC's tables
/// write the variants found in only some sub-alleles of an allele as ambiguous changes, with
/// an IUPAC code or with "or" (notes of the allele definition tables of CYP2C19 and NUDT15,
/// files.cpicpgx.org, read on 26-nov-2026).
fn need(value: &str, reference: Option<u8>, reference_value: Option<&str>) -> Need {
    let v = value.trim();
    if v.len() == 1 {
        let b = v.as_bytes()[0];
        if b"ACGT".contains(&b) {
            return Need::Base(b);
        }
        let bases = iupac(b);
        return match reference {
            Some(r) if bases.contains(&r) => Need::Either(bases.to_vec()),
            _ => Need::Unseen,
        };
    }
    let options: Vec<&str> = v.split(" or ").map(str::trim).collect();
    if options.len() > 1 {
        let is_reference = |o: &str| reference_value == Some(o) || (o.len() == 1 && reference == Some(o.as_bytes()[0]));
        if !options.iter().any(|o| is_reference(o)) {
            return Need::Unseen;
        }
        if options.iter().all(|o| o.len() == 1 && b"ACGT".contains(&o.as_bytes()[0])) {
            return Need::Either(options.iter().map(|o| o.as_bytes()[0]).collect());
        }
        return Need::EitherUnread;
    }
    Need::Unseen
}

pub(crate) struct Location {
    pub(crate) rsid: Option<String>,
    pub(crate) chrom: Option<Chrom>,
    /// GRCh38 position.
    pub(crate) pos: u32,
    pub(crate) reference: Option<u8>,
    /// The reference base in the file's build, when known: a position a whole genome does not
    /// list is taken as this one (GRCh37 and GRCh38 differ at some positions: rs3758581 of
    /// CYP2C19 is G in GRCh37 and A in GRCh38).
    pub(crate) reference_here: Option<u8>,
}

/// The chains to find the locations of the tables (GRCh38) in a file.
#[derive(Clone, Copy, Default)]
pub(crate) struct Lifts<'a> {
    /// GRCh38 to GRCh37 (`liftover_grch38`): where a location is in a file on GRCh37.
    pub(crate) to37: Option<&'a dna_db::liftover::Liftover>,
    /// The file's build to GRCh38 (`findings::ToDbBuild`), to check that the line named by a
    /// location's rsid is at the location (`findings::named_line_is_here`).
    pub(crate) to38: Option<&'a crate::findings::ToDbBuild>,
}

/// Bases read at a location (two for autosomes), on the plus strand, and whether the variant
/// was deduced by imputation instead of read.
pub(crate) fn read_location_flag(g: &Genome, loc: &Location, lift: Lifts, alts: &HashSet<u8>) -> Option<(Vec<u8>, bool)> {
    read_location_full(g, loc, lift, alts).map(|(b, imputed, _)| (b, imputed))
}

/// Where a location is in the file's build. The mitochondria, at the file's own numbering
/// (`Genome::mt`): a file on GRCh37 can carry hg19's `chrM` (the Yoruba sequence), whose build
/// does not say it.
fn file_position(g: &Genome, loc: &Location, lift: Lifts) -> Option<(Chrom, u32)> {
    match loc.chrom? {
        Chrom::MT => g.mt_from(Build::GRCh38, loc.pos).map(|p| (Chrom::MT, p)),
        c => on_build(c, loc.pos, g.build, lift.to37),
    }
}

/// The line the file names with a location's rsid, only where it is the location (moved to
/// GRCh38): a chip can give a gene's rsid to a probe somewhere else (Health's rule,
/// `named_line_is_here`).
fn named_record<'a>(g: &'a Genome, loc: &Location, lift: Lifts) -> Option<&'a dna_core::Variant> {
    loc.rsid
        .as_deref()
        .and_then(dna_core::parse_rsid)
        .and_then(|rs| g.by_rsid(rs))
        .filter(|v| loc.chrom.is_some_and(|c| crate::findings::named_line_is_here(g, v, c, loc.pos, Build::GRCh38, lift.to38)))
}

/// Whether a location of the mitochondria is read by its position on a numbering that is not
/// sure (`MtNumbering::unsure_at`; a line named by its rsid is not in doubt).
fn mt_unsure(g: &Genome, loc: &Location, lift: Lifts) -> bool {
    loc.chrom == Some(Chrom::MT) && named_record(g, loc, lift).is_none() && file_position(g, loc, lift).is_some_and(|(_, p)| g.mt.unsure_at(p))
}

/// A GRCh38 position (CPIC's) on `build`: on GRCh37 with the chain (`to37`), except on the
/// mitochondria, which is not moved with a chain (`dna_core::mt`): the chain's GRCh37 side
/// is hg19's `chrM`, the Yoruba sequence, while GRCh37 numbers it on the rCRS, as CPIC. With
/// the chain, MT-RNR1 m.951G>A was read at 953 of a file on GRCh37, whose reference base is
/// the complement of the variant (`docs/aciertos-salud.md`, fault 12). For the positions of a
/// file, `file_position`, which takes the file's own numbering.
fn on_build(chrom: Chrom, pos: u32, build: Build, to37: Option<&dna_db::liftover::Liftover>) -> Option<(Chrom, u32)> {
    match build {
        Build::GRCh38 => Some((chrom, pos)),
        _ if chrom == Chrom::MT => dna_core::mt::between(Build::GRCh38, build, pos).map(|p| (chrom, p)),
        Build::GRCh37 => to37.and_then(|l| l.map(chrom.index(), pos)).and_then(|(c, p)| (c == chrom.index()).then_some((chrom, p))),
        _ => None,
    }
}

/// The same, and whether the file does not list the position and it was taken as the
/// reference (`Genome::absent_is_reference`: a gVCF block or a whole genome), with the
/// reference base of the file's build (`Location::reference_here`); when that base is not
/// known, the position is not read.
pub(crate) fn read_location_full(g: &Genome, loc: &Location, lift: Lifts, alts: &HashSet<u8>) -> Option<(Vec<u8>, bool, bool)> {
    let by_rsid = named_record(g, loc, lift);
    let at = file_position(g, loc, lift);
    // The record named by the rsid; otherwise every record at the position (a VCF may list
    // one per alternative allele): of those whose alleles fit, the first with a variant.
    let records: Vec<&dna_core::Variant> = match by_rsid {
        Some(v) => vec![v],
        None => at.map(|(c, p)| g.at(c, p).iter().collect()).unwrap_or_default(),
    };
    if records.is_empty() {
        let (c, p) = at?;
        let r = loc.reference_here?;
        // A base the alleles name here (the reference of GRCh38 or one of their variants).
        let fits = loc.reference == Some(r) || alts.contains(&r);
        return (fits && c.is_autosome() && g.absent_is_reference(c, p)).then(|| (vec![r, r], false, true));
    }
    let fitting: Vec<(Vec<u8>, bool, bool)> = records.into_iter().filter_map(|v| fitting_bases(v, loc, alts)).collect();
    let variant = fitting.iter().position(|(b, ..)| b.iter().any(|x| Some(*x) != loc.reference));
    fitting.into_iter().nth(variant.unwrap_or(0))
}

/// The two bases of a record at a location, on the plus strand, when they are the
/// location's (its reference or the alleles' variants), with whether deduced. A single base
/// of the mitochondria (MT-RNR1) is its only copy, written as two.
fn fitting_bases(v: &dna_core::Variant, loc: &Location, alts: &HashSet<u8>) -> Option<(Vec<u8>, bool, bool)> {
    let imputed = v.imputed.is_some();
    let bases: Vec<u8> = match &v.genotype {
        Genotype::Diploid(a, b) => vec![base(a)?, base(b)?],
        Genotype::Haploid(a) if v.chrom == Chrom::MT => vec![base(a)?, base(a)?],
        _ => return None,
    };
    let reference = loc.reference?;
    let fits = |x: &u8| *x == reference || alts.contains(x);
    if bases.iter().all(fits) {
        return Some((bases, imputed, false));
    }
    // Other strand, unless the pair is ambiguous (A/T, C/G).
    let flipped: Vec<u8> = bases.iter().map(|b| comp(*b)).collect();
    let palindromic = alts.iter().any(|a| comp(*a) == reference);
    if !palindromic && flipped.iter().all(fits) {
        return Some((flipped, imputed, false));
    }
    None
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> CpicResult {
    analyse_with(g, store, lang, &[])
}

/// The same, with genes already read from the reads of the alignment (CYP2D6, HLA): they
/// take the place of the chip's "cannot be read".
pub fn analyse_with(g: &Genome, store: &Store, lang: &str, from_reads: &[GeneCall]) -> CpicResult {
    let trs = translations(lang);
    let Some(c) = store.open("cpic").ok().flatten() else { return CpicResult::default() };
    let defs = table(&c, "allele_definition");
    let alv = table(&c, "allele_location_value");
    let locs = table(&c, "sequence_location");
    let alleles = table(&c, "allele");
    let genes_t = table(&c, "gene");
    let results = table(&c, "gene_result");
    let lookups = table(&c, "gene_result_lookup");
    let drugs = table(&c, "drug");
    let guidelines = table(&c, "guideline");
    let recs = table(&c, "recommendation");
    let lift = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok());
    let to38 = crate::findings::ToDbBuild::load(store, g.build, Build::GRCh38);
    let lifts = Lifts { to37: lift.as_ref(), to38: to38.as_ref() };

    let gene_info: HashMap<String, &Value> = genes_t.iter().filter_map(|x| Some((s(x, "symbol")?, x))).collect();
    // A whole genome in GRCh37 that does not list a position has there the base of GRCh37,
    // which is not always CPIC's (of GRCh38).
    let assumes = g.sparse && matches!(g.listing, dna_core::Listing::WholeGenome | dna_core::Listing::ReferenceBlocks);
    let refs37: HashMap<(u8, u32), u8> = if assumes && g.build == Build::GRCh37 {
        let chr_of_gene: HashMap<&String, Chrom> = gene_info.iter().filter_map(|(k, v)| Some((k, Chrom::parse(&s(v, "chr")?)?))).collect();
        let gene_of_def: HashMap<i64, String> = defs.iter().filter_map(|d| Some((i(d, "id")?, s(d, "genesymbol")?))).collect();
        let mut chrom_of_loc: HashMap<i64, Chrom> = HashMap::new();
        for v in &alv {
            if let (Some(d), Some(l)) = (i(v, "alleledefinitionid"), i(v, "locationid"))
                && let Some(c) = gene_of_def.get(&d).and_then(|gs| chr_of_gene.get(gs))
            {
                chrom_of_loc.insert(l, *c);
            }
        }
        let positions: Vec<(u8, u32)> = locs
            .iter()
            .filter_map(|l| {
                let c = chrom_of_loc.get(&i(l, "id")?)?;
                on_build(*c, i(l, "position")? as u32, Build::GRCh37, lift.as_ref()).map(|(c, p)| (c.index(), p))
            })
            .collect();
        grch37_references(store, &positions)
    } else {
        HashMap::new()
    };
    // Genes the recommendations depend on.
    let mut wanted: Vec<String> = recs
        .iter()
        .filter_map(|r| r.get("lookupkey")?.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()))
        .flatten()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    // NAT2 is read with its own panel even when no recommendation of this version names it
    // (the FDA table does).
    if gene_info.contains_key("NAT2") && !wanted.iter().any(|g| g == "NAT2") {
        wanted.push("NAT2".to_string());
    }
    wanted.sort();

    let loc_by_id: HashMap<i64, &Value> = locs.iter().filter_map(|l| Some((i(l, "id")?, l))).collect();
    let mut variants_of: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    for v in &alv {
        if let (Some(d), Some(l), Some(va)) = (i(v, "alleledefinitionid"), i(v, "locationid"), s(v, "variantallele")) {
            variants_of.entry(d).or_default().push((l, va));
        }
    }
    let func_of: HashMap<i64, (String, Option<String>)> = alleles
        .iter()
        .filter_map(|a| Some((i(a, "definitionid")?, (s(a, "clinicalfunctionalstatus").unwrap_or_default(), s(a, "activityvalue")))))
        .collect();

    let mut calls = Vec::new();
    for gene in &wanted {
        let info = gene_info.get(gene);
        let method = info.and_then(|x| s(x, "lookupmethod")).unwrap_or_default();
        let chr = info.and_then(|x| s(x, "chr")).unwrap_or_default();
        let empty = |notes: Vec<CallNote>| GeneCall {
            gene: gene.clone(),
            diplotype: None,
            alleles: vec![],
            phenotype: None,
            activity_score: None,
            consultation: None,
            reliability: None,
            source_level: None,
            reading: Reliability::Poor,
            notes,
            positions_read: 0,
            positions_total: 0,
            missing: vec![],
            lookup_value: None,
            alternatives: vec![],
            lookup_values: vec![],
        };
        if let Some(c) = from_reads.iter().find(|c| c.gene == *gene) {
            calls.push(c.clone());
            continue;
        }
        if gene == "CYP2D6" || gene.starts_with("HLA-") || method == "ALLELE_STATUS" || chr == "chrX" {
            calls.push(empty(vec![CallNote::NotReadableFromChip]));
            continue;
        }
        let chrom = Chrom::parse(&chr);
        let gene_defs: Vec<&Value> = defs.iter().filter(|d| s(d, "genesymbol").as_deref() == Some(gene.as_str())).collect();
        let Some(reference_def) = gene_defs.iter().find(|d| d.get("matchesreferencesequence").and_then(|x| x.as_bool()) == Some(true)) else {
            calls.push(empty(vec![CallNote::NoPositionsRead]));
            continue;
        };
        if gene == "NAT2" {
            // Unphased chip data: its own four-SNP panel and every way of splitting it.
            let tables = crate::nat2::Tables { defs: &gene_defs, variants_of: &variants_of, loc_by_id: &loc_by_id, function_of: &func_of, alleles: &alleles };
            let pheno = |called: &[CalledAllele]| {
                let r = phenotype_of(gene, false, called, &results, &lookups);
                (r.and_then(|r| s(r, "result")), r.and_then(|r| s(r, "consultationtext")))
            };
            calls.push(crate::nat2::call(g, lifts, &tables, &pheno));
            continue;
        }
        // Every location used by the gene's alleles, read once.
        let mut loc_ids: Vec<i64> = gene_defs.iter().filter_map(|d| i(d, "id")).flat_map(|d| variants_of.get(&d).into_iter().flatten().map(|(l, _)| *l)).collect();
        loc_ids.sort();
        loc_ids.dedup();
        let mut reads: HashMap<i64, Vec<u8>> = HashMap::new();
        let mut assumed = 0u32;
        let mut imputed = false;
        // Some position of the mitochondria read on a numbering that is not sure.
        let mut mt_numbering = false;
        // Reference base of each location and its value in the gene's reference allele.
        let mut ref_base: HashMap<i64, u8> = HashMap::new();
        let reference_values: HashMap<i64, String> = i(reference_def, "id").and_then(|d| variants_of.get(&d)).into_iter().flatten().map(|(l, va)| (*l, va.clone())).collect();
        for lid in &loc_ids {
            let Some(l) = loc_by_id.get(lid) else { continue };
            let cl = s(l, "chromosomelocation").unwrap_or_default();
            // g.94781859G>A: single-base changes only.
            let reference = cl.split('>').next().and_then(|x| x.chars().last()).filter(|c| "ACGT".contains(*c)).map(|c| c as u8);
            if let Some(r) = reference {
                ref_base.insert(*lid, r);
            }
            // The bases the alleles name here, the ambiguity codes (`R`) as their bases.
            let alts: HashSet<u8> = gene_defs
                .iter()
                .filter_map(|d| i(d, "id"))
                .flat_map(|d| variants_of.get(&d).into_iter().flatten())
                .filter(|(x, _)| x == lid)
                .flat_map(|(_, va)| match need(va, reference, None) {
                    Need::Base(b) => vec![b],
                    Need::Either(bs) => bs,
                    _ => vec![],
                })
                .collect();
            let mut loc = Location { rsid: s(l, "dbsnpid"), chrom, pos: i(l, "position").unwrap_or(0) as u32, reference, reference_here: None };
            loc.reference_here = match g.build {
                Build::GRCh38 => reference,
                _ => file_position(g, &loc, lifts).and_then(|(c, p)| refs37.get(&(c.index(), p)).copied()),
            };
            if let Some((b, deduced, absent)) = read_location_full(g, &loc, lifts, &alts) {
                reads.insert(*lid, b);
                assumed += u32::from(absent);
                imputed |= deduced;
                mt_numbering |= mt_unsure(g, &loc, lifts);
            }
        }
        let positions_total = loc_ids.len() as u32;
        let positions_read = reads.len() as u32;
        // What the file says about the positions it does not list.
        let mut listing_notes: Vec<CallNote> = vec![];
        if assumed > 0 {
            listing_notes.push(CallNote::AbsentAsReference);
        }
        if g.listing == dna_core::Listing::VariantsOnly && positions_read < positions_total {
            listing_notes.push(CallNote::VariantsOnly);
        }
        if positions_read == 0 {
            let mut notes = vec![CallNote::NoPositionsRead];
            notes.extend(listing_notes);
            calls.push(GeneCall { positions_total, ..empty(notes) });
            continue;
        }
        // Candidate alleles and how many copies the readings allow.
        let mut notes: Vec<CallNote> = listing_notes;
        let mut missing: HashSet<String> = HashSet::new();
        let mut candidates: Vec<Candidate> = vec![];
        for d in &gene_defs {
            let Some(id) = i(d, "id") else { continue };
            if id == i(reference_def, "id").unwrap_or(-1) {
                continue;
            }
            let name = s(d, "name").unwrap_or_default();
            let function = func_of.get(&id).map(|f| f.0.clone()).unwrap_or_default();
            let changed = !function.eq_ignore_ascii_case("normal function") && !function.is_empty();
            let structural = d.get("structuralvariation").and_then(|x| x.as_bool()) == Some(true);
            let vars = variants_of.get(&id).cloned().unwrap_or_default();
            // No positions and no structural change: a sub-allele CPIC has folded into another
            // (NUDT15 *2 into *3, table of 2026): nothing of its own to look for.
            if vars.is_empty() && !structural {
                continue;
            }
            let needs: Vec<(i64, Need)> = vars.iter().map(|(l, va)| (*l, need(va, ref_base.get(l).copied(), reference_values.get(l).map(String::as_str)))).collect();
            let required: Vec<(i64, u8)> = needs.iter().filter_map(|(l, n)| if let Need::Base(b) = n { Some((*l, *b)) } else { None }).collect();
            let seen = !structural && !required.is_empty() && !needs.iter().any(|(_, n)| *n == Need::Unseen);
            if !seen {
                if changed && !notes.contains(&CallNote::UnseenAlleleTypes) {
                    notes.push(CallNote::UnseenAlleleTypes);
                }
                continue;
            }
            // Only the positions that decide the allele must be read; the ambiguous ones may not.
            let unread: Vec<i64> = required.iter().filter(|(l, _)| !reads.contains_key(l)).map(|(l, _)| *l).collect();
            if !unread.is_empty() {
                if changed {
                    for l in unread {
                        if let Some(rs) = loc_by_id.get(&l).and_then(|x| s(x, "dbsnpid")) {
                            missing.insert(rs);
                        }
                    }
                }
                continue;
            }
            let either: Vec<(i64, Vec<u8>)> = needs.iter().filter_map(|(l, n)| if let Need::Either(b) = n { Some((*l, b.clone())) } else { None }).collect();
            let repeat_unread = needs.iter().any(|(_, n)| *n == Need::EitherUnread);
            candidates.push(Candidate { id, name, size: vars.len(), required, either, repeat_unread });
        }
        // Greedy: alleles defined by more variants first.
        candidates.sort_by(|a, b| b.size.cmp(&a.size).then(a.name.cmp(&b.name)));
        let mut left: HashMap<(i64, u8), u32> = HashMap::new();
        for (l, bases) in &reads {
            for b in bases {
                *left.entry((*l, *b)).or_default() += 1;
            }
        }
        let observed = left.clone();
        let mut assigned: Vec<i64> = vec![];
        for c in &candidates {
            loop {
                let ok = c.required.iter().all(|k| left.get(k).copied().unwrap_or(0) > 0);
                if !ok {
                    break;
                }
                for k in &c.required {
                    *left.get_mut(k).unwrap() -= 1;
                }
                // An ambiguous position takes the variant when the file has it left (CYP2C19
                // *4 with the -806T of *17 on the same copy is *4, not *4 plus *17), otherwise
                // the reference.
                for (l, bases) in &c.either {
                    let reference = ref_base.get(l).copied();
                    let pick = bases.iter().filter(|b| Some(**b) != reference).chain(bases.iter().filter(|b| Some(**b) == reference)).find(|b| left.get(&(*l, **b)).copied().unwrap_or(0) > 0);
                    if let Some(b) = pick {
                        *left.get_mut(&(*l, *b)).unwrap() -= 1;
                    }
                }
                assigned.push(c.id);
            }
        }
        let reference_id = i(reference_def, "id").unwrap_or(-1);
        let all_pairs = pairs(&candidates, &observed, &ref_base);
        if assigned.len() > 2 {
            notes.push(CallNote::Ambiguous);
            if !missing.is_empty() {
                notes.push(CallNote::MissingPositions);
            }
            calls.push(GeneCall { positions_read, positions_total, missing: sorted(missing), ..empty(notes) });
            continue;
        }
        // The greedy pair, unless another pair explains more of the readings.
        let best_left = all_pairs.first().map(|p| p.2).unwrap_or(0);
        let greedy = (assigned.first().copied(), assigned.get(1).copied());
        let greedy_left = all_pairs.iter().find(|p| same_pair((p.0, p.1), greedy)).map(|p| p.2);
        let chosen = match greedy_left {
            Some(l) if l <= best_left => greedy,
            _ => all_pairs.first().map(|p| (p.0, p.1)).unwrap_or(greedy),
        };
        let unexplained = all_pairs.iter().find(|p| same_pair((p.0, p.1), chosen)).map(|p| p.2).unwrap_or(0);
        let others: Vec<(Option<i64>, Option<i64>)> = all_pairs.iter().filter(|p| p.2 == unexplained && !same_pair((p.0, p.1), chosen)).map(|p| (p.0, p.1)).collect();
        assigned = [chosen.0, chosen.1].into_iter().flatten().collect();
        if candidates.iter().any(|c| c.repeat_unread && assigned.contains(&c.id)) && !notes.contains(&CallNote::RepeatNotRead) {
            notes.push(CallNote::RepeatNotRead);
        }
        // The repeat left unread does not change the phenotype (NUDT15 *2 and *3 both have no
        // function): it is said, not counted against the reading.
        let mut reading = if missing.is_empty() && notes.iter().all(|n| *n == CallNote::RepeatNotRead) { Reliability::Good } else { Reliability::Fair };
        if !missing.is_empty() {
            notes.push(CallNote::MissingPositions);
        }
        if unexplained > 0 {
            notes.push(CallNote::UnexplainedVariants);
            reading = worse(reading, Reliability::Fair);
        }
        while assigned.len() < 2 {
            assigned.push(reference_id);
        }
        let name_of = |id: i64| gene_defs.iter().find(|d| i(d, "id") == Some(id)).and_then(|d| s(d, "name")).unwrap_or_default();
        let allele_of = |id: &i64| {
            let (function, activity) = func_of.get(id).cloned().unwrap_or_default();
            CalledAllele { name: name_of(*id), function, activity, also: vec![], evidence: None }
        };
        let called: Vec<CalledAllele> = assigned.iter().map(allele_of).collect();
        let mut names: Vec<String> = called.iter().map(|a| a.name.clone()).collect();
        names.sort_by_key(|n| natural(n));
        let diplotype = Some(names.join("/"));
        // Phenotype through CPIC's lookup: activity values or functions, as a multiset.
        let activity = method == "ACTIVITY_SCORE";
        let result = phenotype_of(gene, activity, &called, &results, &lookups);
        let phenotype = result.and_then(|r| s(r, "result"));
        let activity_score = result.and_then(|r| s(r, "activityscore")).filter(|x| x != "n/a");
        let lookup_value = if activity { activity_score.clone() } else { phenotype.clone() };
        // The other pairs that explain the readings as well: their phenotypes, when different.
        let mut alternatives: Vec<String> = vec![];
        for (a, b) in &others {
            let pair: Vec<CalledAllele> = [a.unwrap_or(reference_id), b.unwrap_or(reference_id)].iter().map(allele_of).collect();
            if let Some(x) = phenotype_of(gene, activity, &pair, &results, &lookups).and_then(|r| s(r, "result"))
                && Some(&x) != phenotype.as_ref()
                && !alternatives.contains(&x)
            {
                alternatives.push(x);
            }
        }
        if !alternatives.is_empty() {
            notes.push(CallNote::PhaseAmbiguous);
            reading = worse(reading, Reliability::Fair);
        }
        if imputed {
            notes.push(CallNote::Imputed);
        }
        if mt_numbering {
            notes.push(CallNote::MtNumbering);
        }
        if phenotype.is_none() || phenotype.as_deref() == Some("Indeterminate") || imputed || mt_numbering {
            reading = Reliability::Poor;
        }
        calls.push(GeneCall {
            gene: gene.clone(),
            diplotype,
            alleles: called,
            phenotype,
            activity_score,
            consultation: result.and_then(|r| s(r, "consultationtext")),
            reliability: None,
            source_level: None,
            reading,
            notes,
            positions_read,
            positions_total,
            missing: sorted(missing),
            lookup_value,
            alternatives,
            lookup_values: vec![],
        });
    }
    // Genes CPIC does not define: read with a short published panel.
    calls.push(crate::bche::call(g, lifts));
    // Genes read from the reads that no recommendation asks for (the FDA table does).
    for c in from_reads {
        if !calls.iter().any(|x| x.gene == c.gene) {
            calls.push(c.clone());
        }
    }
    // El nivel de cada gen: la fuerza de la evidencia que CPIC da a la función de sus alelos.
    let strength_of: HashMap<(String, String), String> =
        alleles.iter().filter_map(|a| Some(((s(a, "genesymbol")?, s(a, "name")?), s(a, "strength").filter(|x| !x.trim().is_empty())?))).collect();
    for c in &mut calls {
        rate_call(c, &strength_of);
    }

    // Recommendations whose genes were all read.
    let by_gene: HashMap<&str, &GeneCall> = calls.iter().map(|c| (c.gene.as_str(), c)).collect();
    let drug_name: HashMap<String, String> = drugs.iter().filter_map(|d| Some((s(d, "drugid")?, s(d, "name")?))).collect();
    let guideline: HashMap<i64, (String, String)> =
        guidelines.iter().filter_map(|x| Some((i(x, "id")?, (s(x, "name").unwrap_or_default(), s(x, "url").unwrap_or_default())))).collect();
    let mut out = Vec::new();
    for r in &recs {
        let Some(key) = r.get("lookupkey").and_then(|o| o.as_object()) else { continue };
        if key.is_empty() {
            continue;
        }
        let mut ok = true;
        let mut worst = Reliability::Good;
        let mut applies_to = BTreeMap::new();
        for (gene, want) in key {
            let Some(call) = by_gene.get(gene.as_str()) else {
                ok = false;
                break;
            };
            let want = want.as_str().map(str::to_string).unwrap_or_else(|| want.to_string());
            if call.lookup_value.as_deref() != Some(want.as_str()) && !call.lookup_values.contains(&want) {
                ok = false;
                break;
            }
            // HLA: the allele asked about, not the whole list of alleles CPIC names for the gene.
            let shown = if call.lookup_values.is_empty() { call.phenotype.clone().unwrap_or(want) } else { want };
            applies_to.insert(gene.clone(), shown);
            // Solo la lectura del gen baja la fuerza de la recomendación, no el nivel del gen.
            worst = worse(worst, call.reading);
        }
        if !ok {
            continue;
        }
        // In English first: the translations below, and the originals kept with them.
        let en = RecommendationEn {
            drug: s(r, "drugid").and_then(|d| drug_name.get(&d).cloned()).unwrap_or_default(),
            implications: r
                .get("implications")
                .and_then(|o| o.as_object())
                .map(|o| o.iter().filter_map(|(k, v)| v.as_str().filter(|x| !x.is_empty() && *x != "n/a").map(|x| (k.clone(), x.to_string()))).collect())
                .unwrap_or_default(),
            recommendation: s(r, "drugrecommendation").unwrap_or_default(),
            comments: s(r, "comments").filter(|c| c != "n/a"),
        };
        let implications: BTreeMap<String, String> = en.implications.iter().map(|(k, v)| (k.clone(), tr(&trs, v))).collect();
        let gid = i(r, "guidelineid");
        let strength = strength_level(&s(r, "classification").unwrap_or_default());
        let drug = if en.drug.is_empty() { String::new() } else { tr(&trs, &en.drug) };
        let recommendation = tr(&trs, &en.recommendation);
        let comments = en.comments.as_ref().map(|c| tr(&trs, c));
        let translated = drug != en.drug || implications != en.implications || recommendation != en.recommendation || comments != en.comments;
        out.push(DrugRecommendation {
            drug,
            genes: key.keys().cloned().collect(),
            applies_to,
            implications,
            recommendation,
            classification: s(r, "classification").unwrap_or_default(),
            population: s(r, "population").unwrap_or_default(),
            comments,
            guideline: gid.and_then(|g| guideline.get(&g).map(|x| x.0.clone())),
            guideline_url: gid.and_then(|g| guideline.get(&g).map(|x| x.1.clone())).filter(|u| !u.is_empty()),
            reliability: strength.map(|st| worse(st, worst)),
            source_level: strength.filter(|st| worse(*st, worst) != *st),
            en: translated.then_some(en),
        });
    }
    out.sort_by(|a, b| (&a.drug, &a.population).cmp(&(&b.drug, &b.population)));
    // The consultation texts, translated last so that their originals can be kept.
    let mut consultation_en = BTreeMap::new();
    for c in &mut calls {
        if let Some(text) = c.consultation.as_mut() {
            let local = tr(&trs, text);
            if local != *text {
                consultation_en.insert(c.gene.clone(), std::mem::replace(text, local));
            }
        }
    }
    CpicResult { calls, recommendations: out, consultation_en }
}

/// The reference base of GRCh37 at these GRCh37 positions (chromosome, position), from the
/// program's GRCh37 databases: 1000 Genomes, gnomAD exomes and ClinVar. A position where they disagree, or
/// that neither has, is left out: there a whole genome in GRCh37 that does not list it is not
/// taken as anything.
fn grch37_references(store: &Store, positions: &[(u8, u32)]) -> HashMap<(u8, u32), u8> {
    let mut wanted: Vec<(u8, u32)> = positions.to_vec();
    wanted.sort();
    wanted.dedup();
    // 1000 Genomes and gnomAD exomes (both GRCh37): a base, or 0 where they disagree.
    let mut kg: HashMap<(u8, u32), u8> = HashMap::new();
    for id in ["thousand_genomes", "gnomad_exomes"] {
        if let Ok(Some(t)) = store.table(id) {
            for r in t.lookup(&wanted).unwrap_or_default() {
                let b = dna_db::postable::code_base(r.reference).as_bytes()[0];
                let e = kg.entry((r.chrom, r.pos)).or_insert(b);
                if *e != b {
                    *e = 0;
                }
            }
        }
    }
    let mut cv: HashMap<(u8, u32), u8> = HashMap::new();
    if let Ok(Some(c)) = store.open("clinvar_grch37") {
        // Not the entries moved from GRCh38 (`lifted_from`): they keep the base of GRCh38.
        if let Ok(mut st) = c.prepare("SELECT ref FROM variant WHERE chrom = ?1 AND pos = ?2 AND length(ref) = 1 AND lifted_from IS NULL") {
            for &(chrom, pos) in &wanted {
                let found: Vec<String> = st.query_map(rusqlite::params![chrom, pos], |r| r.get::<_, String>(0)).map(|rows| rows.filter_map(Result::ok).collect()).unwrap_or_default();
                if let Some(b) = found.first().and_then(|x| x.bytes().next())
                    && found.iter().all(|x| x.bytes().next() == Some(b))
                {
                    cv.insert((chrom, pos), b.to_ascii_uppercase());
                }
            }
        }
    }
    let mut out = HashMap::new();
    for p in wanted {
        match (kg.get(&p), cv.get(&p)) {
            (Some(a), Some(b)) if a != b => {}
            (Some(a), _) | (None, Some(a)) if b"ACGT".contains(a) => {
                out.insert(p, *a);
            }
            _ => {}
        }
    }
    out
}

/// An allele that the readings may explain: the bases that decide it and the ambiguous
/// positions that it takes when the variant is there.
struct Candidate {
    id: i64,
    name: String,
    /// Positions of its definition, for the order of the greedy assignment.
    size: usize,
    required: Vec<(i64, u8)>,
    either: Vec<(i64, Vec<u8>)>,
    repeat_unread: bool,
}

/// The same pair of alleles in either order (`None` = the reference allele).
fn same_pair(a: (Option<i64>, Option<i64>), b: (Option<i64>, Option<i64>)) -> bool {
    a == b || (a.0, a.1) == (b.1, b.0)
}

/// Every pair of `candidates` (`None` = the reference allele) whose deciding variants are all
/// in the readings (`observed`: copies of each base at each location), with the variants of
/// the readings it leaves unexplained, fewest first. The ambiguous positions of an allele
/// explain a variant when it is there.
fn pairs(candidates: &[Candidate], observed: &HashMap<(i64, u8), u32>, ref_base: &HashMap<i64, u8>) -> Vec<(Option<i64>, Option<i64>, u32)> {
    let is_variant = |l: i64, b: u8| ref_base.get(&l).is_some_and(|r| *r != b);
    let variants: u32 = observed.iter().filter(|((l, b), _)| is_variant(*l, *b)).map(|(_, n)| *n).sum();
    let mut out = vec![];
    let options: Vec<Option<&Candidate>> = std::iter::once(None).chain(candidates.iter().map(Some)).collect();
    for (x, a) in options.iter().enumerate() {
        for b in &options[x..] {
            let mut left = observed.clone();
            let mut fits = true;
            let mut explained = 0u32;
            for c in [a, b].into_iter().flatten() {
                for k in &c.required {
                    match left.get_mut(k) {
                        Some(n) if *n > 0 => {
                            *n -= 1;
                            explained += u32::from(is_variant(k.0, k.1));
                        }
                        _ => fits = false,
                    }
                }
            }
            if !fits {
                continue;
            }
            for c in [a, b].into_iter().flatten() {
                for (l, bases) in &c.either {
                    if let Some(b) = bases.iter().find(|b| is_variant(*l, **b) && left.get(&(*l, **b)).copied().unwrap_or(0) > 0) {
                        *left.get_mut(&(*l, *b)).unwrap() -= 1;
                        explained += 1;
                    }
                }
            }
            out.push((a.map(|c| c.id), b.map(|c| c.id), variants.saturating_sub(explained)));
        }
    }
    out.sort_by_key(|p| p.2);
    out
}

/// CPIC's phenotype for a pair of alleles: the gene result whose lookup key is the
/// multiset of their activity values or functions.
fn phenotype_of<'a>(gene: &str, activity: bool, called: &[CalledAllele], results: &'a [Value], lookups: &[Value]) -> Option<&'a Value> {
    let mut key: BTreeMap<String, u32> = BTreeMap::new();
    for a in called {
        let k = if activity { a.activity.clone().unwrap_or_else(|| "n/a".into()) } else { a.function.clone() };
        *key.entry(k).or_default() += 1;
    }
    let gene_results: Vec<&Value> = results.iter().filter(|r| s(r, "genesymbol").as_deref() == Some(gene)).collect();
    let result_ids: HashSet<i64> = gene_results.iter().filter_map(|r| i(r, "id")).collect();
    let found = lookups.iter().find(|lk| {
        i(lk, "phenotypeid").is_some_and(|p| result_ids.contains(&p))
            && lk.get("lookupkey").and_then(|o| o.as_object()).is_some_and(|o| o.len() == key.len() && o.iter().all(|(k, v)| key.get(k).copied() == v.as_u64().map(|x| x as u32)))
    });
    found.and_then(|lk| i(lk, "phenotypeid")).and_then(|p| gene_results.iter().find(|r| i(r, "id") == Some(p)).copied())
}

fn sorted(set: HashSet<String>) -> Vec<String> {
    let mut v: Vec<String> = set.into_iter().collect();
    v.sort();
    v
}

/// CPIC's classification of a recommendation as a level: Strong Fiable, Moderate Con dudas,
/// Optional Poco fiable; "No Recommendation" (or none) has no level.
pub fn strength_level(classification: &str) -> Option<Reliability> {
    match classification.trim().to_lowercase().as_str() {
        "strong" => Some(Reliability::Good),
        "moderate" => Some(Reliability::Fair),
        "optional" => Some(Reliability::Poor),
        _ => None,
    }
}

/// La fuerza de la evidencia con la que CPIC da su función a un alelo (columna `strength` de
/// su tabla de alelos, la misma escala que ClinGen) como nivel: «Definitive» y «Strong»,
/// Fiable; «Moderate», Con dudas; «Limited», «Inadequate» y «No evidence», Poco fiable (como
/// «Limited» e «Insufficient» de ClinGen en `actionability`). La tabla trae también la errata
/// «Definitve» y valores en minúsculas. Sin fuerza, sin nivel.
pub fn evidence_level(strength: &str) -> Option<Reliability> {
    match strength.trim().to_lowercase().as_str() {
        "definitive" | "definitve" | "strong" => Some(Reliability::Good),
        "moderate" => Some(Reliability::Fair),
        "limited" | "inadequate" | "inadequate evidence" | "no evidence" => Some(Reliability::Poor),
        _ => None,
    }
}

/// Pone a un gen su fuerza de evidencia por alelo (`strength_of`: gen y nombre del alelo) y su
/// nivel: el más bajo de los alelos que CPIC gradúa, bajado por la lectura (`reading`). Un
/// alelo sin grado (el de referencia de CYP2C9, CYP2B6, DPYD o CYP2D6…) es neutral, decidido
/// por el autor el 26-nov: no baja nada y manda el otro (CYP2C9 *1/*2 lleva el nivel del *2).
/// Si ninguno de los dos tiene grado (CYP2C9 *1/*1, todo UGT1A1 y CYP3A5, el panel propio de
/// BCHE, el HLA…), el gen queda sin nivel: el programa no se lo inventa.
fn rate_call(c: &mut GeneCall, strength_of: &HashMap<(String, String), String>) {
    for a in &mut c.alleles {
        if a.evidence.is_none() {
            a.evidence = strength_of.get(&(c.gene.clone(), a.name.clone())).cloned();
        }
    }
    let graded: Vec<Reliability> = c.alleles.iter().filter_map(|a| a.evidence.as_deref().and_then(evidence_level)).collect();
    let source = if c.diplotype.is_some() { graded.into_iter().reduce(worse) } else { None };
    c.reliability = source.map(|s| worse(s, c.reading));
    c.source_level = source.filter(|s| worse(*s, c.reading) != *s);
}

/// "*2" before "*10": compare the number after the star when there is one.
pub(crate) fn natural(n: &str) -> (u32, String) {
    let num: String = n.trim_start_matches('*').chars().take_while(|c| c.is_ascii_digit()).collect();
    (num.parse().unwrap_or(u32::MAX), n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dna_core::reader::read_text;
    use serde_json::json;
    use std::io::Cursor;

    #[test]
    fn ambiguous_values() {
        assert_eq!(need("A", Some(b'G'), None), Need::Base(b'A'));
        assert_eq!(need("R", Some(b'A'), None), Need::Either(b"AG".to_vec()));
        // A code without the reference among its bases is not an ambiguous change.
        assert_eq!(need("Y", Some(b'A'), None), Need::Unseen);
        assert_eq!(need("GAGTCG(3) or GAGTCG(4)", None, Some("GAGTCG(3)")), Need::EitherUnread);
        assert_eq!(need("GAGTCG(4)", None, Some("GAGTCG(3)")), Need::Unseen);
        assert_eq!(need("A or G", Some(b'G'), None), Need::Either(b"AG".to_vec()));
        assert_eq!(need("delA", Some(b'A'), None), Need::Unseen);
    }

    fn genome(body: &str) -> Genome {
        let text = format!("# This data file generated by 23andMe\n# build 37\n{body}");
        Genome::from_parsed(read_text(Cursor::new(text.into_bytes())).unwrap())
    }

    /// A CPIC store with part of the CYP2C19 and NUDT15 tables, as the API gives them.
    fn store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        // Locations: id, rsid, HGVS, GRCh38 position.
        let locs = [
            (1, "rs12248560", "g.94761900C>T", 94761900),
            (2, "rs28399504", "g.94762706A>G", 94762706),
            (3, "rs12769205", "g.94775367A>G", 94775367),
            (4, "rs58973490", "g.94775507G>A", 94775507),
            (5, "rs4244285", "g.94781859G>A", 94781859),
            (6, "rs3758581", "g.94842866A>G", 94842866),
            (7, "rs746071566", "g.48037784GAGTCG[2]; g.48037784GAGTCG[4]", 48037784),
            (8, "rs116855232", "g.48045719C>T", 48045719),
            (9, "rs1800460", "g.18138997C>T", 18138997),
            (10, "rs1142345", "g.18130687T>C", 18130687),
        ];
        // Alleles: id, gene, name, function, reference?, values (location, value).
        let defs: [(i64, &str, &str, &str, bool, &[(i64, &str)]); 13] = [
            (10, "CYP2C19", "*38", "Normal function", true, &[(1, "C"), (2, "A"), (3, "A"), (4, "G"), (5, "G"), (6, "A")]),
            (11, "CYP2C19", "*1", "Normal function", false, &[(6, "G")]),
            (12, "CYP2C19", "*2", "No function", false, &[(3, "R"), (4, "R"), (5, "A"), (6, "R")]),
            (13, "CYP2C19", "*4", "No function", false, &[(1, "Y"), (2, "G"), (6, "G")]),
            (14, "CYP2C19", "*17", "Increased function", false, &[(1, "T"), (6, "G")]),
            (20, "NUDT15", "*1", "Normal function", true, &[(7, "GAGTCG(3)"), (8, "C")]),
            (21, "NUDT15", "*2", "No function", false, &[]),
            (22, "NUDT15", "*3", "No function", false, &[(7, "GAGTCG(3) or GAGTCG(4)"), (8, "T")]),
            (23, "NUDT15", "*6", "No function", false, &[(7, "GAGTCG(4)")]),
            (30, "TPMT", "*1", "Normal function", true, &[(9, "C"), (10, "T")]),
            (31, "TPMT", "*3A", "No function", false, &[(9, "T"), (10, "C")]),
            (32, "TPMT", "*3B", "No function", false, &[(9, "T")]),
            (33, "TPMT", "*3C", "No function", false, &[(10, "C")]),
        ];
        let mut d = vec![];
        let mut alv = vec![];
        let mut al = vec![];
        for (id, gene, name, f, reference, values) in defs {
            d.push(json!({"id": id, "genesymbol": gene, "name": name, "matchesreferencesequence": reference, "structuralvariation": false}));
            // Fuerza de la evidencia de la función, como la escribe CPIC (con su errata
            // «Definitve»); NUDT15 *1 sin ella.
            let strength = match (gene, name) {
                ("CYP2C19", "*2") => Some("Definitve"),
                ("CYP2C19", "*4") => Some("Limited"),
                ("CYP2C19", _) | ("NUDT15", "*3") => Some("Definitive"),
                ("NUDT15", "*6") => Some("Moderate"),
                _ => None,
            };
            al.push(json!({"definitionid": id, "genesymbol": gene, "name": name, "clinicalfunctionalstatus": f, "strength": strength}));
            for (l, v) in values {
                alv.push(json!({"alleledefinitionid": id, "locationid": l, "variantallele": v}));
            }
        }
        let sl: Vec<Value> = locs.iter().map(|(id, rs, cl, p)| json!({"id": id, "dbsnpid": rs, "chromosomelocation": cl, "position": p})).collect();
        let gene = json!([{"symbol": "CYP2C19", "chr": "chr10", "lookupmethod": "PHENOTYPE"}, {"symbol": "NUDT15", "chr": "chr13", "lookupmethod": "PHENOTYPE"}, {"symbol": "TPMT", "chr": "chr6", "lookupmethod": "PHENOTYPE"}]);
        let mut results = vec![];
        let mut lookups = vec![];
        let mut n = 100;
        for (gene, pairs) in [
            ("CYP2C19", vec![("Normal Metabolizer", vec![("Normal function", 2)]), ("Intermediate Metabolizer", vec![("Normal function", 1), ("No function", 1)]), ("Poor Metabolizer", vec![("No function", 2)]), ("Intermediate Metabolizer", vec![("Increased function", 1), ("No function", 1)])]),
            ("NUDT15", vec![("Normal Metabolizer", vec![("Normal function", 2)]), ("Intermediate Metabolizer", vec![("Normal function", 1), ("No function", 1)])]),
            ("TPMT", vec![("Normal Metabolizer", vec![("Normal function", 2)]), ("Intermediate Metabolizer", vec![("Normal function", 1), ("No function", 1)]), ("Poor Metabolizer", vec![("No function", 2)])]),
        ] {
            for (result, key) in pairs {
                n += 1;
                results.push(json!({"id": n, "genesymbol": gene, "result": result}));
                let key: serde_json::Map<String, Value> = key.into_iter().map(|(k, c)| (k.to_string(), json!(c))).collect();
                lookups.push(json!({"phenotypeid": n, "lookupkey": key}));
            }
        }
        let recs = json!([{"lookupkey": {"CYP2C19": "Normal Metabolizer"}}, {"lookupkey": {"NUDT15": "Normal Metabolizer"}}, {"lookupkey": {"TPMT": "Normal Metabolizer"}}]);
        let tables = [json!(d), json!(alv), json!(sl), json!(al), gene, json!(results), json!(lookups), json!([]), json!([]), recs, json!([])];
        let mut paths = vec![];
        for (i, t) in tables.iter().enumerate() {
            let p = dir.path().join(format!("t{i}.json"));
            std::fs::write(&p, t.to_string()).unwrap();
            paths.push(p);
        }
        dna_db::import::import(&store, dna_db::catalog::source("cpic").unwrap(), &paths, "test", &mut |_| {}, &|| false).unwrap();
        (dir, store)
    }

    fn call<'a>(r: &'a CpicResult, gene: &str) -> &'a GeneCall {
        r.calls.iter().find(|c| c.gene == gene).unwrap()
    }

    /// CYP2C19 *2 is defined with IUPAC codes (`R`): they do not keep it from being called.
    #[test]
    fn alleles_with_ambiguity_codes() {
        let (_d, store) = store();
        let g = genome("rs12248560\t10\t96521657\tCC\nrs28399504\t10\t96522463\tAA\nrs12769205\t10\t96535124\tAG\nrs58973490\t10\t96535264\tGG\nrs4244285\t10\t96541616\tGA\nrs3758581\t10\t96602623\tGG\nrs116855232\t13\t48619855\tCT\n");
        let r = analyse(&g, &store, "en");
        let c = call(&r, "CYP2C19");
        assert_eq!(c.diplotype.as_deref(), Some("*1/*2"));
        assert_eq!(c.phenotype.as_deref(), Some("Intermediate Metabolizer"));
        // NUDT15 *3: the repeat is not read and does not keep it from being called.
        let n = call(&r, "NUDT15");
        assert_eq!(n.diplotype.as_deref(), Some("*1/*3"));
        assert!(n.notes.contains(&CallNote::RepeatNotRead));
        // *6 is the repeat alone: not seen, and said.
        assert!(n.notes.contains(&CallNote::UnseenAlleleTypes));
        // Two copies of *2.
        let g = genome("rs12248560\t10\t96521657\tCC\nrs28399504\t10\t96522463\tAA\nrs4244285\t10\t96541616\tAA\nrs3758581\t10\t96602623\tGG\n");
        assert_eq!(call(&analyse(&g, &store, "en"), "CYP2C19").diplotype.as_deref(), Some("*2/*2"));
        // *4 with the -806T of *17 on the same copy (*4B): *1/*4, not *4 plus *17.
        let g = genome("rs12248560\t10\t96521657\tCT\nrs28399504\t10\t96522463\tAG\nrs4244285\t10\t96541616\tGG\nrs3758581\t10\t96602623\tGG\n");
        assert_eq!(call(&analyse(&g, &store, "en"), "CYP2C19").diplotype.as_deref(), Some("*1/*4"));
        // *1/*17 is still *1/*17.
        let g = genome("rs12248560\t10\t96521657\tCT\nrs28399504\t10\t96522463\tAA\nrs4244285\t10\t96541616\tGG\nrs3758581\t10\t96602623\tGG\n");
        assert_eq!(call(&analyse(&g, &store, "en"), "CYP2C19").diplotype.as_deref(), Some("*1/*17"));
    }

    /// TPMT with both variants of *3A in one copy each: *1/*3A or *3B/*3C, which the file
    /// cannot tell apart; the second is a poor metabolizer, and that is said.
    #[test]
    fn phase_that_changes_the_phenotype() {
        let (_d, store) = store();
        let g = genome("rs1800460\t6\t18139228\tCT\nrs1142345\t6\t18130918\tTC\n");
        let c = call(&analyse(&g, &store, "en"), "TPMT").clone();
        assert_eq!(c.diplotype.as_deref(), Some("*1/*3A"));
        assert_eq!(c.phenotype.as_deref(), Some("Intermediate Metabolizer"));
        assert_eq!(c.alternatives, vec!["Poor Metabolizer".to_string()]);
        assert!(c.notes.contains(&CallNote::PhaseAmbiguous));
        assert_eq!(c.reading, Reliability::Fair);
        // Both variants in two copies: only *3A/*3A.
        let g = genome("rs1800460\t6\t18139228\tTT\nrs1142345\t6\t18130918\tCC\n");
        let c = call(&analyse(&g, &store, "en"), "TPMT").clone();
        assert_eq!((c.diplotype.as_deref(), c.alternatives.len()), (Some("*3A/*3A"), 0));
        // CYP2C19 *4 with the -806T: *4/*17 fits too, with the same phenotype: nothing said.
        let g = genome("rs12248560\t10\t96521657\tCT\nrs28399504\t10\t96522463\tAG\nrs4244285\t10\t96541616\tGG\nrs3758581\t10\t96602623\tGG\n");
        let c = call(&analyse(&g, &store, "en"), "CYP2C19").clone();
        assert!(c.alternatives.is_empty() && !c.notes.contains(&CallNote::PhaseAmbiguous));
    }

    /// A variant that no allele explains is said, and the reading doubts.
    #[test]
    fn unexplained_variant() {
        let (_d, store) = store();
        // rs12769205 (an ambiguous position of *2) with its variant, without *2's own one.
        let g = genome("rs12248560\t10\t96521657\tCC\nrs28399504\t10\t96522463\tAA\nrs12769205\t10\t96535124\tAG\nrs4244285\t10\t96541616\tGG\nrs3758581\t10\t96602623\tGG\n");
        let c = call(&analyse(&g, &store, "en"), "CYP2C19").clone();
        assert_eq!(c.diplotype.as_deref(), Some("*1/*1"));
        assert!(c.notes.contains(&CallNote::UnexplainedVariants));
        assert_eq!(c.reading, Reliability::Fair);
    }

    /// A genotype deduced by imputation: the call is shown, but its reading is unreliable.
    #[test]
    fn imputed_positions_lower_the_reading() {
        let (_d, store) = store();
        let v = |rs: u32, pos: u32, a: Allele, b: Allele, imputed: Option<f32>| dna_core::Variant { chrom: Chrom::autosome(10).unwrap(), pos, rsid: Some(rs), reference: None, genotype: Genotype::Diploid(a, b), imputed };
        let g = Genome::from_variants(
            dna_core::Format::TwentyThreeAndMe,
            Build::GRCh37,
            dna_core::Sex::Unknown,
            vec![
                v(12248560, 96521657, Allele::C, Allele::C, None),
                v(28399504, 96522463, Allele::A, Allele::A, None),
                v(4244285, 96541616, Allele::G, Allele::A, Some(0.9)),
                v(3758581, 96602623, Allele::G, Allele::G, None),
            ],
        );
        let r = analyse(&g, &store, "en");
        let c = call(&r, "CYP2C19");
        assert_eq!(c.diplotype.as_deref(), Some("*1/*2"));
        assert!(c.notes.contains(&CallNote::Imputed));
        assert_eq!((c.reading, c.reliability, c.source_level), (Reliability::Poor, Some(Reliability::Poor), Some(Reliability::Good)));
    }

    /// A VCF with two records at one position (one per alternative allele): the one whose
    /// alleles fit; a mitochondrial base is its only copy.
    #[test]
    fn records_that_fit_and_the_mitochondria() {
        let vcf = "##fileformat=VCFv4.2\n##contig=<ID=chr10,length=133797422>\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS\n\
chr10\t94781859\t.\tG\tC\t50\tPASS\t.\tGT\t0/0\n\
chr10\t94781859\t.\tG\tA\t50\tPASS\t.\tGT\t0/1\n\
chrM\t1555\trs267606617\tA\tG\t50\tPASS\t.\tGT\t1\n";
        let mut g = Genome::from_parsed(read_text(Cursor::new(vcf.as_bytes().to_vec())).unwrap());
        g.build = Build::GRCh38;
        let loc = Location { rsid: None, chrom: Chrom::autosome(10), pos: 94781859, reference: Some(b'G'), reference_here: Some(b'G') };
        assert_eq!(read_location_full(&g, &loc, Lifts::default(), &HashSet::from([b'A'])), Some((vec![b'G', b'A'], false, false)));
        let mt = Location { rsid: Some("rs267606617".into()), chrom: Some(Chrom::MT), pos: 1555, reference: Some(b'A'), reference_here: Some(b'A') };
        assert_eq!(read_location_full(&g, &mt, Lifts::default(), &HashSet::from([b'G'])), Some((vec![b'G', b'G'], false, false)));
    }

    /// MT-RNR1 in a 23andMe on GRCh37 (the mitochondria on the rCRS, as CPIC): m.951G>A and
    /// m.663A>G are read at 951 and 663, not where UCSC's chain from GRCh38 to hg19 puts them
    /// (953 and 665 of hg19's `chrM`, the Yoruba sequence). At 953 the reference is T, the
    /// complement of m.951's A: through the chain every such file carried m.951G>A in two
    /// copies (fault 12). On GRCh36 (Yoruba numbering) the positions are moved.
    #[test]
    fn mitochondria_on_grch37_is_not_moved_with_the_chain() {
        // hg38 to hg19 on `chrM`, as UCSC's chain (rCRS 317-3106 is Yoruba 319-3108).
        let c = rusqlite::Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE block(from_chrom INTEGER, from_start INTEGER, size INTEGER, to_chrom INTEGER, to_start INTEGER);
             INSERT INTO block VALUES(25, 1, 302, 25, 1), (25, 317, 2790, 25, 319);",
        )
        .unwrap();
        let chain = dna_db::liftover::Liftover::load(&c).unwrap();
        assert_eq!(chain.map(25, 951), Some((25, 953)), "the chain reproduces the fault");
        let lifts = Lifts { to37: Some(&chain), to38: None };
        let rcrs = |p: u32| dna_seq::rcrs::base(p).unwrap() as char;
        assert_eq!((rcrs(951), rcrs(953), rcrs(663), rcrs(665)), ('G', 'T', 'A', 'C'));
        let m951 = Location { rsid: None, chrom: Some(Chrom::MT), pos: 951, reference: Some(b'G'), reference_here: None };
        let m663 = Location { rsid: None, chrom: Some(Chrom::MT), pos: 663, reference: Some(b'A'), reference_here: None };
        let (a951, a663) = (HashSet::from([b'A']), HashSet::from([b'G']));
        // HG01565: the rCRS at 951 and 953, and m.663A>G (G at 663, the rCRS at 665).
        let g = genome("i701\tMT\t663\tG\ni702\tMT\t665\tC\ni703\tMT\t951\tG\ni704\tMT\t953\tT\n");
        assert_eq!(g.build, Build::GRCh37);
        assert_eq!(read_location_full(&g, &m951, lifts, &a951), Some((vec![b'G', b'G'], false, false)));
        assert_eq!(read_location_full(&g, &m663, lifts, &a663), Some((vec![b'G', b'G'], false, false)));
        // Without the chain installed, the same.
        assert_eq!(read_location_full(&g, &m951, Lifts::default(), &a951), Some((vec![b'G', b'G'], false, false)));
        // Build 36: the same file on the Yoruba numbering (663 at 665, 951 at 953).
        let text = "# This data file generated by 23andMe\n# We are using reference human assembly build 36\ni701\tMT\t665\tG\ni702\tMT\t667\tC\ni703\tMT\t953\tG\ni704\tMT\t955\tT\n";
        let g36 = Genome::from_parsed(read_text(Cursor::new(text.as_bytes().to_vec())).unwrap());
        assert_eq!(g36.build, Build::GRCh36);
        assert_eq!(read_location_full(&g36, &m951, lifts, &a951), Some((vec![b'G', b'G'], false, false)));
        assert_eq!(read_location_full(&g36, &m663, lifts, &a663), Some((vec![b'G', b'G'], false, false)));
    }

    /// A file on GRCh37 aligned to UCSC's hg19, whose `chrM` is the Yoruba sequence (16,571
    /// bases): a VCF that says so in its header, and a BAM (`@SQ chrM LN:16571`, its reads on
    /// the Yoruba numbering). m.951 and m.663 are read at 953 and 665 (HG01565: the rCRS at 951,
    /// m.663A>G). The same records on GRCh37's own `MT` (16,569 bases, the rCRS) are read where
    /// they are.
    #[test]
    fn hg19_chrm_on_grch37_is_moved_to_the_rcrs() {
        let m951 = Location { rsid: None, chrom: Some(Chrom::MT), pos: 951, reference: Some(b'G'), reference_here: None };
        let m663 = Location { rsid: None, chrom: Some(Chrom::MT), pos: 663, reference: Some(b'A'), reference_here: None };
        let (a951, a663) = (HashSet::from([b'A']), HashSet::from([b'G']));
        let vcf = |contig: &str, name: &str, at663: u32, at951: u32| {
            // The rCRS around: 665 is C and 953 T on the rCRS, A and G on the Yoruba numbering.
            let t = format!(
                "##fileformat=VCFv4.2\n##reference=GRCh37\n{contig}#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS\n\
{name}\t{at663}\t.\tA\tG\t50\tPASS\t.\tGT\t1\n{name}\t{at951}\t.\tG\tA\t50\tPASS\t.\tGT\t0\n"
            );
            Genome::from_parsed(read_text(Cursor::new(t.into_bytes())).unwrap())
        };
        let hg19 = vcf("##contig=<ID=chrM,length=16571>\n", "chrM", 665, 953);
        assert_eq!((hg19.build, hg19.mt.numbering, hg19.mt.doubtful), (Build::GRCh37, Some(dna_core::mt::Numbering::Yoruba), false));
        assert_eq!(read_location_full(&hg19, &m951, Lifts::default(), &a951), Some((vec![b'G', b'G'], false, false)));
        assert_eq!(read_location_full(&hg19, &m663, Lifts::default(), &a663), Some((vec![b'G', b'G'], false, false)));
        let b37 = vcf("##contig=<ID=MT,length=16569>\n", "MT", 663, 951);
        assert_eq!((b37.mt.numbering, b37.mt.doubtful), (Some(dna_core::mt::Numbering::Rcrs), false));
        assert_eq!(read_location_full(&b37, &m951, Lifts::default(), &a951), Some((vec![b'G', b'G'], false, false)));
        assert_eq!(read_location_full(&b37, &m663, Lifts::default(), &a663), Some((vec![b'G', b'G'], false, false)));
        // The hg19 records read as if they were the rCRS (what happened before): 951 and 663 are
        // not in the file, and the program does not take 953 or 665 for them.
        let as_b37 = vcf("##contig=<ID=MT,length=16569>\n", "MT", 665, 953);
        assert_eq!(read_location_full(&as_b37, &m951, Lifts::default(), &a951), None);
        // A BAM in GRCh37 with hg19's `chrM`: what `dna_seq::read_alignment` builds (the bases
        // read on the Yoruba numbering, the length of `@SQ`).
        let mt = |pos: u32, a: Allele| dna_core::Variant { chrom: Chrom::MT, pos, rsid: None, reference: None, genotype: Genotype::Haploid(a), imputed: None };
        let mut bam = Genome::from_variants(dna_core::Format::Bam, Build::GRCh37, dna_core::Sex::Unknown, vec![mt(665, Allele::G), mt(953, Allele::G)]);
        bam.set_mt_contig(dna_core::mt::Clues { length: Some(16_571), name: Some("chrM".into()) });
        assert_eq!((bam.mt.numbering, bam.mt.doubtful), (Some(dna_core::mt::Numbering::Yoruba), false));
        assert_eq!(read_location_full(&bam, &m951, Lifts::default(), &a951), Some((vec![b'G', b'G'], false, false)));
        assert_eq!(read_location_full(&bam, &m663, Lifts::default(), &a663), Some((vec![b'G', b'G'], false, false)));
    }

    /// A CPIC store with MT-RNR1 only (m.951G>A and m.663A>G), every allele Definitive.
    fn mt_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let sl = json!([{"id": 1, "dbsnpid": null, "chromosomelocation": "m.951G>A", "position": 951}, {"id": 2, "dbsnpid": null, "chromosomelocation": "m.663A>G", "position": 663}]);
        let d = json!([
            {"id": 1, "genesymbol": "MT-RNR1", "name": "Reference", "matchesreferencesequence": true, "structuralvariation": false},
            {"id": 2, "genesymbol": "MT-RNR1", "name": "m.951G>A", "matchesreferencesequence": false, "structuralvariation": false},
            {"id": 3, "genesymbol": "MT-RNR1", "name": "m.663A>G", "matchesreferencesequence": false, "structuralvariation": false}
        ]);
        let alv = json!([
            {"alleledefinitionid": 1, "locationid": 1, "variantallele": "G"}, {"alleledefinitionid": 1, "locationid": 2, "variantallele": "A"},
            {"alleledefinitionid": 2, "locationid": 1, "variantallele": "A"}, {"alleledefinitionid": 3, "locationid": 2, "variantallele": "G"}
        ]);
        let al = json!([
            {"definitionid": 1, "genesymbol": "MT-RNR1", "name": "Reference", "clinicalfunctionalstatus": "Normal risk", "strength": "Definitive"},
            {"definitionid": 2, "genesymbol": "MT-RNR1", "name": "m.951G>A", "clinicalfunctionalstatus": "Increased risk", "strength": "Definitive"},
            {"definitionid": 3, "genesymbol": "MT-RNR1", "name": "m.663A>G", "clinicalfunctionalstatus": "Increased risk", "strength": "Definitive"}
        ]);
        let gene = json!([{"symbol": "MT-RNR1", "chr": "chrM", "lookupmethod": "PHENOTYPE"}]);
        let results = json!([{"id": 1, "genesymbol": "MT-RNR1", "result": "Normal risk"}, {"id": 2, "genesymbol": "MT-RNR1", "result": "Increased risk"}, {"id": 3, "genesymbol": "MT-RNR1", "result": "Increased risk"}]);
        let lookups = json!([{"phenotypeid": 1, "lookupkey": {"Normal risk": 2}}, {"phenotypeid": 2, "lookupkey": {"Normal risk": 1, "Increased risk": 1}}, {"phenotypeid": 3, "lookupkey": {"Increased risk": 2}}]);
        let recs = json!([{"lookupkey": {"MT-RNR1": "Normal risk"}}]);
        let tables = [d, alv, sl, al, gene, results, lookups, json!([]), json!([]), recs, json!([])];
        let mut paths = vec![];
        for (i, t) in tables.iter().enumerate() {
            let p = dir.path().join(format!("t{i}.json"));
            std::fs::write(&p, t.to_string()).unwrap();
            paths.push(p);
        }
        dna_db::import::import(&store, dna_db::catalog::source("cpic").unwrap(), &paths, "test", &mut |_| {}, &|| false).unwrap();
        (dir, store)
    }

    /// MT-RNR1 of a file whose numbering of the mitochondria cannot be told for sure (a VCF on
    /// GRCh37 with UCSC's `chrM` and no length, two records): read on the rCRS (the prudent
    /// choice, as GRCh37), and the level of CPIC only goes down, with the notice. With the length
    /// in the header, or a line at 1-302 only, no doubt.
    #[test]
    fn unsure_numbering_of_the_mitochondria_lowers_mt_rnr1() {
        let (_d, store) = mt_store();
        let vcf = |contig: &str| {
            let t = format!(
                "##fileformat=VCFv4.2\n##reference=GRCh37\n{contig}#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS\n\
chrM\t663\t.\tA\t.\t50\tPASS\t.\tGT\t0\nchrM\t951\t.\tG\t.\t50\tPASS\t.\tGT\t0\n"
            );
            Genome::from_parsed(read_text(Cursor::new(t.into_bytes())).unwrap())
        };
        let unsure = vcf("");
        assert!(unsure.mt.doubtful);
        let r = analyse(&unsure, &store, "en");
        let c = call(&r, "MT-RNR1");
        assert_eq!(c.diplotype.as_deref(), Some("Reference/Reference"));
        assert!(c.notes.contains(&CallNote::MtNumbering));
        assert_eq!((c.reading, c.reliability, c.source_level), (Reliability::Poor, Some(Reliability::Poor), Some(Reliability::Good)));
        // The header says the rCRS: Fiable, as CPIC.
        let sure = vcf("##contig=<ID=chrM,length=16569>\n");
        let r = analyse(&sure, &store, "en");
        let c = call(&r, "MT-RNR1");
        assert!(!c.notes.contains(&CallNote::MtNumbering));
        assert_eq!((c.diplotype.as_deref(), c.reliability, c.source_level), (Some("Reference/Reference"), Some(Reliability::Good), None));
    }

    /// The line named by a location's rsid counts only at the location (Health's rule,
    /// `findings::named_line_is_here`): CYP2C19*2 (rs4244285, GRCh38 10:94781859) named on a
    /// probe 30 bases away is not read there; a line at the location is, whatever its name.
    #[test]
    fn rsid_at_another_position_is_not_the_location() {
        let chip = |lines: &str| {
            let mut g = Genome::from_parsed(read_text(Cursor::new(format!("# This data file generated by 23andMe\n{lines}").into_bytes())).unwrap());
            g.build = Build::GRCh38;
            g
        };
        let loc = Location { rsid: Some("rs4244285".into()), chrom: Chrom::autosome(10), pos: 94781859, reference: Some(b'G'), reference_here: Some(b'G') };
        let alts = HashSet::from([b'A']);
        assert_eq!(read_location_full(&chip("rs4244285\t10\t94781829\tAA\n"), &loc, Lifts::default(), &alts), None);
        let g = chip("rs4244285\t10\t94781829\tAA\ni5000003\t10\t94781859\tGA\n");
        assert_eq!(read_location_full(&g, &loc, Lifts::default(), &alts), Some((vec![b'G', b'A'], false, false)));
        assert_eq!(read_location_full(&chip("rs4244285\t10\t94781859\tGA\n"), &loc, Lifts::default(), &alts), Some((vec![b'G', b'A'], false, false)));
    }

    #[test]
    fn evidence_levels() {
        use Reliability::*;
        assert_eq!(evidence_level("Definitive"), Some(Good));
        assert_eq!(evidence_level("Definitve"), Some(Good));
        assert_eq!(evidence_level("strong"), Some(Good));
        assert_eq!(evidence_level("Moderate"), Some(Fair));
        assert_eq!(evidence_level("limited"), Some(Poor));
        assert_eq!(evidence_level("Inadequate evidence"), Some(Poor));
        assert_eq!(evidence_level("No Evidence"), Some(Poor));
        assert_eq!(evidence_level(""), None);
        assert_eq!(evidence_level("n/a"), None);
    }

    /// El nivel de un gen sale de la fuerza de evidencia de CPIC de sus alelos, no de la lectura.
    #[test]
    fn gene_level_from_cpic_evidence() {
        let (_d, store) = store();
        // CYP2C19 *1/*2, todo leído: *1 Definitive y *2 «Definitve», Fiable.
        let g = genome("rs12248560\t10\t96521657\tCC\nrs28399504\t10\t96522463\tAA\nrs12769205\t10\t96535124\tAG\nrs58973490\t10\t96535264\tGG\nrs4244285\t10\t96541616\tGA\nrs3758581\t10\t96602623\tGG\nrs116855232\t13\t48619855\tCT\n");
        let r = analyse(&g, &store, "en");
        let c = call(&r, "CYP2C19");
        assert_eq!((c.reliability, c.source_level, c.reading), (Some(Reliability::Good), None, Reliability::Good));
        let mut ev: Vec<(&str, Option<&str>)> = c.alleles.iter().map(|a| (a.name.as_str(), a.evidence.as_deref())).collect();
        ev.sort();
        assert_eq!(ev, vec![("*1", Some("Definitive")), ("*2", Some("Definitve"))]);
        // NUDT15 *1/*3: CPIC no gradúa *1 en esta tabla; es neutral y manda *3 (Definitive). La
        // lectura no lo baja: la repetición que no se lee no cuenta, pero *6 (solo la
        // repetición) no se ve, y eso deja la lectura con dudas.
        let n = call(&r, "NUDT15");
        assert_eq!((n.reliability, n.source_level), (Some(Reliability::Fair), Some(Reliability::Good)));
        // Ningún alelo graduado (NUDT15 *1/*1): sin nivel.
        let g = genome("rs116855232\t13\t48619855\tCC\n");
        let n = analyse(&g, &store, "en").calls.into_iter().find(|c| c.gene == "NUDT15").unwrap();
        assert_eq!((n.diplotype.as_deref(), n.reliability), (Some("*1/*1"), None));
        // CYP2C19 *1/*4 (*4 Limited): Poco fiable por CPIC, no por la lectura.
        let g = genome("rs12248560\t10\t96521657\tCT\nrs28399504\t10\t96522463\tAG\nrs4244285\t10\t96541616\tGG\nrs3758581\t10\t96602623\tGG\n");
        let c = analyse(&g, &store, "en").calls.into_iter().find(|c| c.gene == "CYP2C19").unwrap();
        assert_eq!((c.reliability, c.source_level), (Some(Reliability::Poor), None));
        // Sin rs4244285 (*2) la lectura duda: CPIC dice Fiable y la lectura lo baja.
        let g = genome("rs12248560\t10\t96521657\tCC\nrs28399504\t10\t96522463\tAA\nrs3758581\t10\t96602623\tGG\n");
        let c = analyse(&g, &store, "en").calls.into_iter().find(|c| c.gene == "CYP2C19").unwrap();
        assert_eq!(c.diplotype.as_deref(), Some("*1/*1"));
        assert_eq!((c.reliability, c.source_level, c.reading), (Some(Reliability::Fair), Some(Reliability::Good), Reliability::Fair));
    }
}
