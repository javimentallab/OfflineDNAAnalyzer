//! The big sources: population frequencies (gnomAD, 1000 Genomes) and predictions of
//! damage (AlphaMissense, CADD) for the variants in the file.

use crate::classic::Reliability;
use crate::findings::{Curation, GeneDisease, Inheritance, Interpretation, Reason, Zygosity};
use crate::names::{ConditionName, Namer};
use dna_core::{Allele, Build, Chrom, Genome, Genotype};
use dna_db::postable::{code_base, Record};
use dna_db::Store;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Frequency of each (chrom, pos, alt) found, from the best source available.
#[derive(Default)]
pub struct Frequencies {
    pub map: HashMap<(u8, u32, u8), (f32, &'static str)>,
    /// The reference base of each entry of `map`.
    reference: HashMap<(u8, u32, u8), u8>,
}

impl Frequencies {
    pub fn get(&self, chrom: u8, pos: u32, alt: &str) -> Option<(f32, &'static str)> {
        let a = dna_db::postable::base_code(alt)?;
        self.map.get(&(chrom, pos, a)).copied()
    }

    /// For a single-base change written the other way round in the table (its reference is
    /// `alt`, its alternative `reference`: GRCh38 changed the reference base there), the
    /// frequency of `alt`.
    fn get_swapped(&self, chrom: u8, pos: u32, reference: &str, alt: &str) -> Option<(f32, &'static str)> {
        let (r, a) = (dna_db::postable::base_code(reference)?, dna_db::postable::base_code(alt)?);
        let (f, src) = self.map.get(&(chrom, pos, r)).copied()?;
        (self.reference.get(&(chrom, pos, r)) == Some(&a)).then_some((1.0 - f, src))
    }
}

fn lookup(store: &Store, id: &str, wanted: &[(u8, u32)]) -> Vec<Record> {
    match store.table(id) {
        Ok(Some(r)) => r.lookup(wanted).unwrap_or_default(),
        _ => vec![],
    }
}

/// Frequencies at the given GRCh37 positions (sorted, unique): gnomAD first, then 1000 Genomes.
pub fn frequencies(store: &Store, wanted: &[(u8, u32)]) -> Frequencies {
    let mut f = Frequencies::default();
    for r in lookup(store, "thousand_genomes", wanted) {
        if r.values[0].is_finite() {
            f.map.insert((r.chrom, r.pos, r.alt), (r.values[0], "1000 Genomes"));
            f.reference.insert((r.chrom, r.pos, r.alt), r.reference);
        }
    }
    for r in lookup(store, "gnomad_exomes", wanted) {
        if r.values[0].is_finite() {
            f.map.insert((r.chrom, r.pos, r.alt), (r.values[0], "gnomAD"));
            f.reference.insert((r.chrom, r.pos, r.alt), r.reference);
        }
    }
    f
}

/// `frequencies` at positions of `build`: the tables are on GRCh37, so GRCh38 positions are
/// looked up at their GRCh37 position, moved with the UCSC chain (`liftover_grch38`; same-strand
/// blocks only, so the alleles do not change), and given back at the GRCh38 ones; the
/// mitochondria keeps its position (both on the rCRS, `dna_core::mt`). Without the chain, none.
pub fn frequencies_on(store: &Store, build: Build, wanted: &[(u8, u32)]) -> Frequencies {
    match build {
        Build::GRCh37 => frequencies(store, wanted),
        Build::GRCh38 => {
            let Some(l) = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()) else { return Frequencies::default() };
            let mut back: HashMap<(u8, u32), Vec<(u8, u32)>> = HashMap::new();
            for &(c, p) in wanted {
                let at37 = if c == Chrom::MT.index() { Some((c, p)) } else { l.map(c, p).filter(|x| x.0 == c) };
                if let Some(x) = at37 {
                    back.entry(x).or_default().push((c, p));
                }
            }
            let mut at37: Vec<(u8, u32)> = back.keys().copied().collect();
            at37.sort();
            let f37 = frequencies(store, &at37);
            let mut f = Frequencies::default();
            for (&(c, p, alt), v) in &f37.map {
                for &(c38, p38) in back.get(&(c, p)).into_iter().flatten() {
                    f.map.insert((c38, p38, alt), *v);
                    if let Some(r) = f37.reference.get(&(c, p, alt)) {
                        f.reference.insert((c38, p38, alt), *r);
                    }
                }
            }
            f
        }
        _ => Frequencies::default(),
    }
}

/// Better frequencies for ClinVar rows on `build`, from gnomAD or 1000 Genomes (see
/// `frequencies`). Both tables are on GRCh37: the rows of a GRCh38 ClinVar are looked up at
/// their GRCh37 position, moved with the UCSC chain (`liftover_grch38`; same-strand blocks
/// only, so the alleles do not change; the mitochondria keeps its position, `dna_core::mt`).
/// Rows without a frequency there keep ClinVar's.
pub fn set_clinvar_frequencies(store: &Store, build: Build, rows: Vec<&mut crate::findings::ClinVarRow>) {
    let lift = match build {
        Build::GRCh37 => None,
        Build::GRCh38 => match store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()) {
            Some(l) => Some(l),
            None => return,
        },
        _ => return,
    };
    let at37: Vec<Option<(u8, u32)>> = rows
        .iter()
        .map(|r| match &lift {
            Some(l) if r.chrom != Chrom::MT.index() => l.map(r.chrom, r.pos),
            _ => Some((r.chrom, r.pos)),
        })
        .collect();
    let mut wanted: Vec<(u8, u32)> = at37.iter().flatten().copied().collect();
    wanted.sort();
    wanted.dedup();
    let freqs = frequencies(store, &wanted);
    if freqs.map.is_empty() {
        return;
    }
    let lifted = lift.is_some();
    for (r, p) in rows.into_iter().zip(at37) {
        let Some((c, pos)) = p else { continue };
        // Written the other way round: GRCh38 positions, and entries taken from the GRCh38
        // file into the GRCh37 ClinVar where the reference base changed (`lifted_from`).
        let swapped = lifted || r.lifted_from.is_some();
        let found = freqs.get(c, pos, &r.alternate).or_else(|| if swapped { freqs.get_swapped(c, pos, &r.reference, &r.alternate) } else { None });
        if let Some((f, src)) = found {
            r.af = Some(f as f64);
            r.af_source = Some(src);
        }
    }
}

/// Where each called single-base variant of the file sits on `build`: directly when the
/// file is on that build, or moved to GRCh37 with the UCSC chain of the file's build. The
/// mitochondria, from the file's own numbering (`Genome::mt_to`: a file on GRCh37 can carry
/// hg19's `chrM`), and left out where that numbering is not sure.
pub fn sites_on(g: &Genome, store: &Store, build: Build) -> Vec<(u8, u32, usize)> {
    let called = |i: usize| {
        let v = &g.variants[i];
        v.genotype.is_called() && v.genotype.alleles().iter().all(|a| a.is_single_base())
    };
    let mt_on = |v: &dna_core::Variant| if g.mt.unsure_at(v.pos) { None } else { g.mt_to(build, v.pos).map(|p| (v.chrom.index(), p)) };
    let mut out: Vec<(u8, u32, usize)> = Vec::new();
    if g.build == build {
        for (i, v) in g.variants.iter().enumerate() {
            if !called(i) {
                continue;
            }
            let at = if v.chrom == Chrom::MT { mt_on(v) } else { Some((v.chrom.index(), v.pos)) };
            if let Some((c, p)) = at {
                out.push((c, p, i));
            }
        }
    } else if build == Build::GRCh37 {
        let chain = match g.build {
            Build::GRCh36 => "liftover_grch36",
            Build::GRCh38 => "liftover_grch38",
            _ => return out,
        };
        let Some(lift) = store.open(chain).ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()) else {
            return out;
        };
        for (i, v) in g.variants.iter().enumerate() {
            if !called(i) {
                continue;
            }
            // The mitochondria is not moved with the chain (`dna_core::mt`).
            let moved = if v.chrom == Chrom::MT { mt_on(v) } else { lift.map(v.chrom.index(), v.pos) };
            if let Some((c, p)) = moved {
                out.push((c, p, i));
            }
        }
    }
    out.sort();
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Predictor {
    AlphaMissense,
    Cadd,
}

#[derive(Clone, Debug, Serialize)]
pub struct Prediction {
    pub source: Predictor,
    pub rsid: Option<u32>,
    pub chrom: String,
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub genes: Vec<String>,
    pub conditions: Vec<ConditionName>,
    pub gene_validity: Vec<GeneDisease>,
    pub genotype: String,
    pub imputed: Option<f32>,
    pub copies: u8,
    pub zygosity: Zygosity,
    pub inheritance: Vec<String>,
    pub interpretation: Interpretation,
    /// AlphaMissense: Con dudas (or Poco fiable by the reading). CADD: `None`, it has no classes.
    pub reliability: Option<Reliability>,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub reasons: Vec<Reason>,
    pub allele_frequency: Option<f32>,
    pub frequency_source: Option<String>,
    /// AlphaMissense pathogenicity (0-1), when known.
    pub alphamissense: Option<f32>,
    /// UniProt id and protein change, from AlphaMissense.
    pub protein_change: Option<String>,
    /// CADD PHRED, when 20 or more.
    pub cadd: Option<f32>,
    /// ClinVar also has this variant (it is in the ClinVar tab too).
    pub in_clinvar: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PredictionSummary {
    /// Single-base variants of the file placed on the predictor's build.
    pub sites: u64,
    /// Of those, how many the predictor flags (before keeping only disease genes).
    pub flagged: u64,
    /// Chip readings dropped as unreadable: strand-ambiguous pairs (A/T, C/G) and two
    /// copies of a rare variant, which on a chip is almost always a reading error.
    pub discarded: u64,
    pub installed: bool,
    pub build: Option<String>,
}

/// Copies of `alt` when the genotype fits ref/alt; None otherwise.
fn copies(gt: &Genotype, reference: &str, alt: &str) -> Option<u8> {
    let al = gt.alleles();
    let (r, a) = (Allele::from_seq(reference), Allele::from_seq(alt));
    if !al.iter().all(|x| **x == r || **x == a) {
        return None;
    }
    Some(al.iter().filter(|x| ***x == a).count() as u8)
}

/// Genes with a disease relationship of at least moderate evidence in ClinGen, and the
/// genes ClinGen has not curated that GenCC gives an inheritance to (definitive or strong
/// evidence, its sources agreeing; see `gencc`).
fn disease_genes(inh: &Inheritance) -> HashSet<&str> {
    let mut s: HashSet<&str> = inh
        .curations
        .iter()
        .filter(|(_, v)| v.iter().any(|c| matches!(c.classification.as_str(), "Definitive" | "Strong" | "Moderate")))
        .map(|(g, _)| g.as_str())
        .collect();
    s.extend(inh.by_gene.keys().filter(|g| !inh.curations.contains_key(*g)).map(String::as_str));
    s
}

pub struct Predictions {
    pub items: Vec<Prediction>,
    pub alphamissense: PredictionSummary,
    pub cadd: PredictionSummary,
}

/// AlphaMissense and CADD findings, only in disease genes and only for variants that are
/// not common (a common variant does not cause a rare disease on its own).
#[allow(clippy::too_many_arguments)]
pub fn predictions(
    g: &Genome,
    store: &Store,
    inh: &Inheritance,
    namer: &Namer,
    clinvar_seen: &HashSet<(String, u32, String)>,
    interpret: &dyn Fn(bool, &[String], Zygosity) -> Interpretation,
) -> Predictions {
    let chip = g.format.is_chip();
    let dgenes = disease_genes(inh);
    let mut out = Predictions { items: vec![], alphamissense: Default::default(), cadd: Default::default() };
    let pick = |base: &str| -> Option<(String, Build)> {
        let (b37, b38) = (format!("{base}_grch37"), format!("{base}_grch38"));
        if g.build == Build::GRCh38 && store.is_current(&b38) {
            Some((b38, Build::GRCh38))
        } else if store.is_current(&b37) {
            Some((b37, Build::GRCh37))
        } else {
            None
        }
    };
    let am = pick("alphamissense");
    let cadd = pick("cadd");
    let builds: HashSet<Build> = am.iter().chain(cadd.iter()).map(|(_, b)| *b).collect();
    for build in builds {
        let sites = sites_on(g, store, build);
        let wanted: Vec<(u8, u32)> = {
            let mut w: Vec<(u8, u32)> = sites.iter().map(|(c, p, _)| (*c, *p)).collect();
            w.dedup();
            w
        };
        let at: HashMap<(u8, u32), usize> = sites.iter().map(|(c, p, i)| ((*c, *p), *i)).collect();
        let genes_id = if build == Build::GRCh38 { "genes_grch38" } else { "genes_grch37" };
        let genes = store.open(genes_id).ok().flatten().and_then(|c| dna_db::genes::GeneIndex::load(&c).ok());
        let freqs = frequencies_on(store, build, &wanted);
        let am_recs: Vec<Record> = am.as_ref().filter(|(_, b)| *b == build).map(|(id, _)| lookup(store, id, &wanted)).unwrap_or_default();
        let cadd_recs: Vec<Record> = cadd.as_ref().filter(|(_, b)| *b == build).map(|(id, _)| lookup(store, id, &wanted)).unwrap_or_default();
        if let Some((_, b)) = &am
            && *b == build
        {
            out.alphamissense = PredictionSummary { sites: wanted.len() as u64, installed: true, build: Some(format!("{b:?}")), ..Default::default() };
        }
        if let Some((_, b)) = &cadd
            && *b == build
        {
            out.cadd = PredictionSummary { sites: wanted.len() as u64, installed: true, build: Some(format!("{b:?}")), ..Default::default() };
        }
        let cadd_at: HashMap<(u8, u32, u8), f32> = cadd_recs.iter().map(|r| ((r.chrom, r.pos, r.alt), r.values[0])).collect();
        let am_at: HashMap<(u8, u32, u8), (f32, String)> =
            am_recs.iter().map(|r| ((r.chrom, r.pos, r.alt), (r.values[0], r.text.clone()))).collect();
        let mut done: HashSet<(u8, u8, u32, u8)> = HashSet::new();
        let mut emit = |source: Predictor, r: &Record, out: &mut Predictions| {
            let Some(&i) = at.get(&(r.chrom, r.pos)) else { return };
            let v = &g.variants[i];
            let (reference, alternate) = (code_base(r.reference), code_base(r.alt));
            let Some(n) = copies(&v.genotype, reference, alternate) else { return };
            if n == 0 {
                return;
            }
            match source {
                Predictor::AlphaMissense => out.alphamissense.flagged += 1,
                Predictor::Cadd => out.cadd.flagged += 1,
            }
            // Each database lists its own findings, also those ClinVar already has.
            let src_key = matches!(source, Predictor::Cadd) as u8;
            if !done.insert((src_key, r.chrom, r.pos, r.alt)) {
                return;
            }
            let chrom_name = chrom_label(r.chrom);
            let in_clinvar = clinvar_seen.contains(&(chrom_name.clone(), r.pos, alternate.to_string()));
            let gene_list: Vec<String> = genes
                .as_ref()
                .map(|gi| gi.at(r.chrom, r.pos).into_iter().filter(|x| dgenes.contains(x)).map(str::to_string).collect())
                .unwrap_or_default();
            if gene_list.is_empty() {
                return;
            }
            let freq = freqs.map.get(&(r.chrom, r.pos, r.alt)).copied().or_else(|| freqs.get_swapped(r.chrom, r.pos, reference, alternate));
            if freq.is_some_and(|(f, _)| f >= 0.01) {
                return;
            }
            let palindromic = matches!((reference, alternate), ("A", "T") | ("T", "A") | ("C", "G") | ("G", "C"));
            let rare_or_unknown = freq.is_none_or(|(f, _)| f < 0.0001);
            if chip && v.imputed.is_none() && (palindromic || (n == 2 && rare_or_unknown)) {
                match source {
                    Predictor::AlphaMissense => out.alphamissense.discarded += 1,
                    Predictor::Cadd => out.cadd.discarded += 1,
                }
                return;
            }
            let zygosity = match (&v.genotype, n) {
                (Genotype::Haploid(_), _) => Zygosity::Hemizygous,
                (_, 1) => Zygosity::Heterozygous,
                _ => Zygosity::Homozygous,
            };
            let mut reasons = vec![];
            let rare = freq.is_none_or(|(f, _)| f < 0.0001);
            if chip && rare {
                reasons.push(Reason::ChipRare);
            }
            if v.imputed.is_some() {
                reasons.push(Reason::Imputed);
            }
            // Sequencing in a gene with a pseudogene, as in the ClinVar findings.
            let pseudogene = !chip && crate::findings::has_pseudogene(&gene_list);
            if pseudogene {
                reasons.push(Reason::Pseudogene);
            }
            // Decided by the author (25-nov): AlphaMissense keeps only what it classes as "likely
            // pathogenic", taken as Con dudas, and lowered by the reading as ClinVar is; CADD has
            // no classes of its own, so no level.
            let reliability = match source {
                Predictor::AlphaMissense if (chip && rare) || v.imputed.is_some() || pseudogene => Some(Reliability::Poor),
                Predictor::AlphaMissense => Some(Reliability::Fair),
                Predictor::Cadd => None,
            };
            let source_level = (matches!(source, Predictor::AlphaMissense) && reliability == Some(Reliability::Poor)).then_some(Reliability::Fair);
            let curations: Vec<(&String, &Curation)> =
                gene_list.iter().flat_map(|gn| inh.curations.get(gn).into_iter().flatten().map(move |c| (gn, c))).collect();
            let gene_validity: Vec<GeneDisease> = curations
                .iter()
                .map(|(gn, c)| GeneDisease {
                    gene: (*gn).clone(),
                    disease: namer.name(&c.disease, &c.mondo),
                    moi: c.moi.clone(),
                    classification: c.classification.clone(),
                    report: c.report.clone(),
                })
                .collect();
            let mut conditions: Vec<ConditionName> = Vec::new();
            for gd in &gene_validity {
                if matches!(gd.classification.as_str(), "Definitive" | "Strong" | "Moderate") && !conditions.iter().any(|c| c.en == gd.disease.en) {
                    conditions.push(gd.disease.clone());
                }
            }
            let mut inheritance: Vec<String> = gene_list.iter().flat_map(|x| inh.by_gene.get(x).cloned().unwrap_or_default()).collect();
            inheritance.sort();
            inheritance.dedup();
            let interpretation = interpret(true, &inheritance, zygosity);
            let am_hit = am_at.get(&(r.chrom, r.pos, r.alt));
            out.items.push(Prediction {
                source,
                rsid: v.rsid,
                chrom: chrom_name,
                pos: r.pos,
                reference: reference.to_string(),
                alternate: alternate.to_string(),
                genes: gene_list,
                conditions,
                gene_validity,
                genotype: v.genotype.display(),
                imputed: v.imputed,
                copies: n,
                zygosity,
                inheritance,
                interpretation,
                reliability,
                source_level,
                reasons,
                allele_frequency: freq.map(|f| f.0),
                frequency_source: freq.map(|f| f.1.to_string()),
                alphamissense: am_hit.map(|x| x.0),
                protein_change: am_hit.map(|x| x.1.clone()),
                cadd: cadd_at.get(&(r.chrom, r.pos, r.alt)).copied(),
                in_clinvar,
            });
        };
        for r in &am_recs {
            emit(Predictor::AlphaMissense, r, &mut out);
        }
        // CADD alone only for the clearest cases (PHRED 30: the top 0.1 %).
        for r in cadd_recs.iter().filter(|r| r.values[0] >= 30.0) {
            emit(Predictor::Cadd, r, &mut out);
        }
    }
    out.items.sort_by(|a, b| {
        let ra = matches!(a.reliability, Some(Reliability::Poor));
        let rb = matches!(b.reliability, Some(Reliability::Poor));
        (ra, &a.genes, a.pos).cmp(&(rb, &b.genes, b.pos))
    });
    out
}

pub fn chrom_label(n: u8) -> String {
    match n {
        23 => "X".into(),
        24 => "Y".into(),
        25 => "MT".into(),
        n => Chrom::autosome(n).map(|c| c.to_string()).unwrap_or_default(),
    }
}
