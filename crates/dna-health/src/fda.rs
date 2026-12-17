//! FDA Table of Pharmacogenetic Associations: for each medicine and gene, the group of
//! people the FDA says is affected ("poor metabolizers", "521 TC or 521 CC", "*57:01 allele
//! positive"…) and what it means for them.
//!
//! Metabolizer groups and star-allele diplotypes are compared with the CPIC reading of the
//! gene; the few groups defined by one variant (SLCO1B1 521, VKORC1 -1639, CYP4F2 V433M,
//! ALDH2*2, MT-RNR1 m.1555A>G, APOE ε4) are read by rsid. HLA, CYP2D6, G6PD and the other
//! genes a chip cannot read go to the coverage list.
//!
//! Reliability (provisional, his to decide): the section of the table sets the ceiling —
//! section 1 (the data support therapeutic management recommendations) Good, section 2
//! (potential impact on safety or response) Fair, section 3 (impact on pharmacokinetic
//! properties only) Poor — and a doubtful reading of the gene lowers it further.

use crate::classic::Reliability;
use crate::cpic::{CallNote, GeneCall};
use crate::disease_refs::worse;
use crate::rsid_sites::RsidSites;
use dna_core::{Genome, Genotype};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What your file says of one gene of the row.
#[derive(Clone, Debug, Serialize)]
pub struct FdaReading {
    pub gene: String,
    /// Your phenotype as CPIC names it, when it comes from the gene reading.
    pub phenotype: Option<String>,
    /// Your diplotype (`*1/*2`) or the genotype read (`rs4149056 TC`).
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FdaFinding {
    /// 1, 2 or 3: the section of the FDA table.
    pub section: u8,
    pub drug: String,
    pub genes: Vec<String>,
    /// The group the FDA names, in your language when translated.
    pub subgroup: String,
    pub description: String,
    pub readings: Vec<FdaReading>,
    pub reliability: Reliability,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub imputed: bool,
    /// The texts come from the program's automatic translation, not from the FDA.
    pub translated: bool,
    /// The English originals of `drug`, `subgroup` and `description`, to show the result in
    /// another language without analysing it again (none when nothing was translated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<FdaEn>,
}

/// The English originals of an FDA finding's texts.
#[derive(Clone, Debug, Serialize)]
pub struct FdaEn {
    pub drug: String,
    pub subgroup: String,
    pub description: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct FdaResult {
    pub installed: bool,
    pub findings: Vec<FdaFinding>,
    /// Rows in the table.
    pub total: u64,
    /// Medicines whose genes were read and whose group you are not in.
    pub no_change: Vec<String>,
    /// The English originals of `no_change` (same order), only when some is a translation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_change_en: Option<Vec<String>>,
    /// Genes of the table a chip cannot read (CYP2D6, HLA, G6PD…).
    pub unreadable: Vec<String>,
    /// Genes the program could not read from your file (positions missing, or genes it
    /// does not interpret yet).
    pub not_read: Vec<String>,
    pub url: String,
}

/// Genes whose groups need copy number, HLA typing, the X chromosome or rare variants
/// one by one: not readable from a chip.
fn chip_unreadable(gene: &str) -> bool {
    gene == "CYP2D6" || gene.starts_with("HLA-") || matches!(gene, "G6PD" | "UGT2B17" | "RYR1" | "CACNA1S")
}

/// "TPMT and/or NUDT15", "Nonspecific (NAT)".
fn genes_of(field: &str) -> Vec<String> {
    let f = field.trim();
    if let Some(x) = f.strip_prefix("Nonspecific (").and_then(|x| x.strip_suffix(')')) {
        // The FDA names the family of enzymes (N-acetyltransferases); the polymorphic one
        // behind the "poor metabolizer" (slow acetylator) group of isoniazid, procainamide,
        // sulfonamides and hydralazine is NAT2.
        let x = x.trim();
        return vec![if x == "NAT" { "NAT2" } else { x }.to_string()];
    }
    f.replace(" and/or ", ";").replace(" and ", ";").replace(" or ", ";").split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

/// UM, NM, IM, PM in the CPIC phenotype; `None` for rapid metabolizers, functions…
/// CPIC's phenotype as a metabolizer group: UM, RM (CPIC's "Rapid", CYP2C19 *1/*17), NM, IM
/// or PM; None for the rest (indeterminate, transporters…).
pub(crate) fn class_of(phenotype: &str) -> Option<&'static str> {
    let p = phenotype.to_lowercase();
    if p.contains("ultrarapid") {
        Some("UM")
    } else if p.contains("rapid metabolizer") {
        Some("RM")
    } else if p.contains("poor metabolizer") {
        Some("PM")
    } else if p.contains("intermediate metabolizer") {
        Some("IM")
    } else if p.contains("normal metabolizer") {
        Some("NM")
    } else {
        None
    }
}

/// One variant read by rsid: rsid, reference and alternative allele on the plus strand.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Snp {
    rs: u32,
    reference: &'static str,
    alt: &'static str,
}

#[derive(Debug, Default, PartialEq)]
struct Want {
    /// Metabolizer groups: UM, NM, IM, PM.
    classes: Vec<&'static str>,
    /// Diplotypes named one by one (`*28/*28`).
    diplos: Vec<(String, String)>,
    /// Carriers of these star alleles (`*3 carriers`).
    carriers: Vec<String>,
    /// A variant read by rsid and the copies of its alternative allele that count.
    snp: Option<(Snp, Vec<u8>)>,
    /// APOE ε4/ε4.
    apoe44: bool,
    /// HLA: the allele the group is about (`*57:01`).
    hla: Option<String>,
}

const SLCO1B1_521: Snp = Snp { rs: 4149056, reference: "T", alt: "C" };
const VKORC1_1639: Snp = Snp { rs: 9923231, reference: "C", alt: "T" };
const CYP4F2_V433M: Snp = Snp { rs: 2108622, reference: "C", alt: "T" };
const ALDH2_2: Snp = Snp { rs: 671, reference: "G", alt: "A" };
const MT_RNR1_1555: Snp = Snp { rs: 267606617, reference: "A", alt: "G" };
const APOE_429358: Snp = Snp { rs: 429358, reference: "T", alt: "C" };
const APOE_7412: Snp = Snp { rs: 7412, reference: "C", alt: "T" };

fn want(gene: &str, subgroup: &str) -> Want {
    let s = subgroup.to_lowercase();
    let mut w = Want::default();
    match gene {
        "SLCO1B1" if s.contains("521") => {
            let copies = if s.contains("521 tc") { vec![1, 2] } else { vec![2] };
            w.snp = Some((SLCO1B1_521, copies));
            return w;
        }
        "VKORC1" if s.contains("1639") => {
            w.snp = Some((VKORC1_1639, vec![1, 2]));
            return w;
        }
        "CYP4F2" if s.contains("v433m") => {
            w.snp = Some((CYP4F2_V433M, vec![1, 2]));
            return w;
        }
        "ALDH2" if s.contains("*2") => {
            w.snp = Some((ALDH2_2, vec![1, 2]));
            return w;
        }
        "MT-RNR1" if s.contains("1555a>g") => {
            // Mitochondrial: one copy in the file.
            w.snp = Some((MT_RNR1_1555, vec![1, 2]));
            return w;
        }
        "APOE" if s.contains("ε4/ε4") => {
            w.apoe44 = true;
            return w;
        }
        _ => {}
    }
    if gene.starts_with("HLA-") {
        w.hla = s.split_whitespace().find(|x| x.starts_with('*')).map(str::to_string);
        return w;
    }
    if s.contains("deficiency") {
        if s.contains("partial") {
            w.classes.push("IM");
        }
        if s.contains("complete") {
            w.classes.push("PM");
        }
        return w;
    }
    if s.contains("metabolizer") {
        for (word, class) in [("ultrarapid", "UM"), ("normal", "NM"), ("intermediate", "IM"), ("poor", "PM")] {
            if s.contains(word) {
                w.classes.push(class);
            }
        }
    }
    // "*1/*6, *1/*28 (…) or *6/*6" and "*3 carriers".
    for tok in subgroup.split(|c: char| c == ',' || c.is_whitespace() || c == '(' || c == ')') {
        if let Some((a, b)) = tok.split_once('/')
            && a.starts_with('*') && b.starts_with('*')
        {
            w.diplos.push((a.to_string(), b.to_string()));
        }
    }
    if s.contains("carriers") {
        let words: Vec<&str> = subgroup.split_whitespace().collect();
        for (i, x) in words.iter().enumerate() {
            if x.starts_with('*') && !x.contains('/') && words.get(i + 1).is_some_and(|n| n.starts_with("carrier")) {
                w.carriers.push(x.to_string());
            }
        }
    }
    w
}

fn section_reliability(section: u8) -> Reliability {
    match section {
        1 => Reliability::Good,
        2 => Reliability::Fair,
        _ => Reliability::Poor,
    }
}

/// Copies of the alternative allele, the genotype as the file gives it, and how far to
/// trust it (imputed: poor; read on the other strand: fair).
fn read_snp(g: &Genome, sites: &RsidSites, snp: Snp) -> Option<(u8, String, Reliability, bool)> {
    let v = sites.find(g, snp.rs).filter(|v| v.genotype.is_called())?;
    let (n, flipped, _) = crate::findings::dosage(v, snp.reference, snp.alt)?;
    // A haploid call (mitochondria) with the alternative allele counts as two copies.
    let n = if matches!(v.genotype, Genotype::Haploid(_)) { n * 2 } else { n };
    let rel = if v.imputed.is_some() { Reliability::Poor } else if flipped { Reliability::Fair } else { Reliability::Good };
    Some((n, format!("rs{} {}", snp.rs, v.genotype.display()), rel, v.imputed.is_some()))
}

/// The result of one gene for one row.
enum GeneOutcome {
    /// Read: whether you are in the group, what was read, reliability and imputation.
    Read(bool, FdaReading, Reliability, bool),
    Unreadable,
    NotRead,
}

fn gene_outcome(g: &Genome, sites: &RsidSites, gene: &str, subgroup: &str, call: Option<&GeneCall>) -> GeneOutcome {
    let w = want(gene, subgroup);
    if let Some((snp, counts)) = &w.snp {
        return match read_snp(g, sites, *snp) {
            Some((n, value, rel, imp)) => GeneOutcome::Read(counts.contains(&n), FdaReading { gene: gene.to_string(), phenotype: None, value }, rel, imp),
            None => GeneOutcome::NotRead,
        };
    }
    if w.apoe44 {
        let (Some(a), Some(b)) = (read_snp(g, sites, APOE_429358), read_snp(g, sites, APOE_7412)) else { return GeneOutcome::NotRead };
        // ε4 carries C at rs429358 and C (the reference) at rs7412.
        let hit = a.0 == 2 && b.0 == 0;
        return GeneOutcome::Read(hit, FdaReading { gene: gene.to_string(), phenotype: None, value: format!("{} · {}", a.1, b.1) }, worse(a.2, b.2), a.3 || b.3);
    }
    // Genes read from the reads of a whole genome (CYP2D6, HLA).
    let from_reads = call.is_some_and(|c| c.notes.contains(&CallNote::FromReads));
    if let (Some(target), true) = (&w.hla, from_reads) {
        let Some(c) = call.filter(|c| c.diplotype.is_some()) else { return GeneOutcome::NotRead };
        let want = format!("{gene}*{}", target.trim_start_matches('*'));
        let exact = c.alleles.iter().any(|a| a.name == want);
        let shared = c.alleles.iter().any(|a| a.also.contains(&want));
        let rel = if !exact && shared { worse(c.reading, Reliability::Fair) } else { c.reading };
        let reading = FdaReading { gene: gene.to_string(), phenotype: None, value: c.diplotype.clone().unwrap_or_default() };
        return GeneOutcome::Read(exact || shared, reading, rel, false);
    }
    if !from_reads && (chip_unreadable(gene) || call.is_some_and(|c| c.notes.contains(&CallNote::NotReadableFromChip))) {
        return GeneOutcome::Unreadable;
    }
    if from_reads && call.is_some_and(|c| c.diplotype.is_none()) {
        return GeneOutcome::NotRead;
    }
    let Some(c) = call.filter(|c| c.diplotype.is_some()) else { return GeneOutcome::NotRead };
    let reading = FdaReading { gene: gene.to_string(), phenotype: c.phenotype.clone(), value: c.diplotype.clone().unwrap_or_default() };
    let names: Vec<String> = c.alleles.iter().map(|a| a.name.clone()).collect();
    // "*80+*28" is both *80 and *28.
    let has = |x: &str| names.iter().filter(|n| n.split('+').any(|p| p == x)).count();
    let class = c.phenotype.as_deref().and_then(class_of);
    let class_hit = class.is_some_and(|k| w.classes.contains(&k));
    // A group of metabolizers and a phenotype that is none (indeterminate, or not in CPIC's
    // lookup): not read, not "not in the group".
    if w.diplos.is_empty() && !w.classes.is_empty() && class.is_none() && !w.carriers.iter().any(|x| has(x) >= 1) {
        return GeneOutcome::NotRead;
    }
    // La lectura del gen, no su nivel de CPIC: solo la lectura baja el nivel de la FDA.
    let mut rel = c.reading;
    let hit = if !w.diplos.is_empty() {
        let exact = w.diplos.iter().any(|(a, b)| {
            if a == b {
                has(a) >= 2
            } else {
                has(a) >= 1 && has(b) >= 1
            }
        });
        // The chip cannot see some of the alleles the FDA names (UGT1A1*28 is a repeat):
        // the metabolizer group alone is a doubtful match.
        if !exact && class_hit && c.notes.contains(&CallNote::UnseenAlleleTypes) {
            rel = worse(rel, Reliability::Fair);
            true
        } else {
            exact
        }
    } else {
        class_hit || w.carriers.iter().any(|x| has(x) >= 1)
    };
    GeneOutcome::Read(hit, reading, rel, false)
}

pub(crate) fn translations(lang: &str) -> HashMap<String, &'static str> {
    let t = match lang {
        "es" => include_str!("../data/fda/es.tsv"),
        "pt" => include_str!("../data/fda/pt.tsv"),
        "fr" => include_str!("../data/fda/fr.tsv"),
        "de" => include_str!("../data/fda/de.tsv"),
        "it" => include_str!("../data/fda/it.tsv"),
        "nl" => include_str!("../data/fda/nl.tsv"),
        "pl" => include_str!("../data/fda/pl.tsv"),
        "ru" => include_str!("../data/fda/ru.tsv"),
        "uk" => include_str!("../data/fda/uk.tsv"),
        "ja" => include_str!("../data/fda/ja.tsv"),
        "ko" => include_str!("../data/fda/ko.tsv"),
        "th" => include_str!("../data/fda/th.tsv"),
        "hi" => include_str!("../data/fda/hi.tsv"),
        "nb" => include_str!("../data/fda/nb.tsv"),
        "sv" => include_str!("../data/fda/sv.tsv"),
        "da" => include_str!("../data/fda/da.tsv"),
        "fi" => include_str!("../data/fda/fi.tsv"),
        "cs" => include_str!("../data/fda/cs.tsv"),
        "hu" => include_str!("../data/fda/hu.tsv"),
        "tr" => include_str!("../data/fda/tr.tsv"),
        "vi" => include_str!("../data/fda/vi.tsv"),
        "id" => include_str!("../data/fda/id.tsv"),
        "ar" => include_str!("../data/fda/ar.tsv"),
        "he" => include_str!("../data/fda/he.tsv"),
        "zh" | "zh-CN" => include_str!("../data/fda/zh-CN.tsv"),
        _ => "",
    };
    t.lines().filter_map(|l| l.split_once('\t')).map(|(en, tr)| (en.to_string(), tr)).collect()
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn tr(map: &HashMap<String, &'static str>, s: &str) -> String {
    let s = clean(s);
    map.get(&s).map(|x| x.to_string()).unwrap_or(s)
}

/// Sentence by sentence, the same way the texts were split for translation.
pub(crate) fn tr_text(map: &HashMap<String, &'static str>, text: &str) -> String {
    let text = clean(text);
    if map.is_empty() {
        return text;
    }
    text.split_inclusive(". ").map(|s| s.trim_end()).map(|s| map.get(s).map(|x| x.to_string()).unwrap_or_else(|| s.to_string())).collect::<Vec<_>>().join(" ")
}

pub fn analyse(g: &Genome, store: &Store, lang: &str, calls: &[GeneCall]) -> FdaResult {
    let Some(c) = store.open("fda_pgx").ok().flatten() else { return FdaResult::default() };
    let trs = translations(lang);
    let by_gene: HashMap<&str, &GeneCall> = calls.iter().map(|c| (c.gene.as_str(), c)).collect();
    let sites = RsidSites::new(store, g.build);
    let rows: Vec<(u8, String, String, String, String)> = c
        .prepare("SELECT section, drug, gene, subgroup, description FROM assoc")
        .and_then(|mut st| st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map(|it| it.flatten().collect()))
        .unwrap_or_default();
    let mut findings = Vec::new();
    // Medicine in your language -> its English name.
    let mut no_change: BTreeMap<String, String> = BTreeMap::new();
    let mut unreadable = BTreeSet::new();
    let mut not_read = BTreeSet::new();
    for (section, drug, gene_field, subgroup, description) in &rows {
        let genes = genes_of(gene_field);
        let mut hit_readings = vec![];
        let mut rel = section_reliability(*section);
        let mut imputed = false;
        let mut all_read = true;
        for gene in &genes {
            match gene_outcome(g, &sites, gene, subgroup, by_gene.get(gene.as_str()).copied()) {
                GeneOutcome::Read(true, reading, r, imp) => {
                    hit_readings.push(reading);
                    rel = worse(rel, r);
                    imputed |= imp;
                }
                GeneOutcome::Read(false, ..) => {}
                GeneOutcome::Unreadable => {
                    all_read = false;
                    unreadable.insert(gene.clone());
                }
                GeneOutcome::NotRead => {
                    all_read = false;
                    not_read.insert(gene.clone());
                }
            }
        }
        if hit_readings.is_empty() {
            if all_read {
                no_change.insert(tr(&trs, drug), clean(drug));
            }
            continue;
        }
        let en = FdaEn { drug: clean(drug), subgroup: clean(subgroup), description: clean(description) };
        let (drug, subgroup, text) = (tr(&trs, drug), tr(&trs, subgroup), tr_text(&trs, description));
        let changed = drug != en.drug || subgroup != en.subgroup || text != en.description;
        findings.push(FdaFinding {
            section: *section,
            drug,
            genes,
            subgroup,
            translated: text != en.description,
            description: text,
            readings: hit_readings,
            reliability: rel,
            source_level: Some(section_reliability(*section)).filter(|s| *s != rel),
            imputed,
            en: changed.then_some(en),
        });
    }
    findings.sort_by(|a, b| a.section.cmp(&b.section).then(a.drug.cmp(&b.drug)));
    // A medicine with a finding in one row is not "no change" because of another row.
    let (no_change, en): (Vec<String>, Vec<String>) = no_change.into_iter().filter(|(d, _)| !findings.iter().any(|f| &f.drug == d)).unzip();
    FdaResult {
        installed: true,
        findings,
        total: rows.len() as u64,
        no_change_en: crate::clinpgx::originals(&no_change, en),
        no_change,
        unreadable: unreadable.into_iter().collect(),
        not_read: not_read.into_iter().collect(),
        url: dna_db::catalog::source("fda_pgx").map(|s| s.homepage.to_string()).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpic::CalledAllele;
    use dna_core::reader::read_text;
    use std::io::Cursor;

    fn genome(body: &str) -> Genome {
        let text = format!("# This data file generated by 23andMe\n# build 37\n{body}");
        Genome::from_parsed(read_text(Cursor::new(text.into_bytes())).unwrap())
    }

    fn call(gene: &str, alleles: &[&str], phenotype: &str, notes: Vec<CallNote>) -> GeneCall {
        GeneCall {
            gene: gene.into(),
            diplotype: Some(alleles.join("/")),
            alleles: alleles.iter().map(|a| CalledAllele { name: a.to_string(), function: String::new(), activity: None, also: vec![], evidence: None }).collect(),
            phenotype: Some(phenotype.into()),
            activity_score: None,
            consultation: None,
            reliability: None,
            source_level: None,
            reading: Reliability::Good,
            notes,
            positions_read: 1,
            positions_total: 1,
            missing: vec![],
            lookup_value: None,
            alternatives: vec![],
            lookup_values: vec![],
        }
    }

    #[test]
    fn genes_and_groups() {
        assert_eq!(genes_of("TPMT and/or NUDT15"), vec!["TPMT", "NUDT15"]);
        assert_eq!(genes_of("Nonspecific (NAT)"), vec!["NAT2"]);
        assert_eq!(want("CYP2C19", "intermediate or poor metabolizers").classes, vec!["IM", "PM"]);
        assert_eq!(want("CYP2D6", "ultrarapid, normal, intermediate, or poor metabolizers").classes, vec!["UM", "NM", "IM", "PM"]);
        assert_eq!(want("DPYD", "complete DPD deficiency").classes, vec!["PM"]);
        assert_eq!(want("DPYD", "partial or complete DPD deficiency").classes, vec!["IM", "PM"]);
        let w = want("CYP2C9", "poor metabolizers or *3 carriers");
        assert_eq!((w.classes, w.carriers), (vec!["PM"], vec!["*3".to_string()]));
        let w = want("UGT1A1", "*1/*6, *1/*28 (intermediate metabolizers) or *6/*6, *6/*28, *28/*28 (poor metabolizers)");
        assert_eq!(w.diplos.len(), 5);
        assert_eq!(w.classes, vec!["IM", "PM"]);
        assert_eq!(want("SLCO1B1", "521 TC or 521 CC (intermediate or poor function transporters)").snp, Some((SLCO1B1_521, vec![1, 2])));
        assert_eq!(want("SLCO1B1", "521 CC (poor function transporters)").snp, Some((SLCO1B1_521, vec![2])));
        assert!(want("APOE", "ε4/ε4 (ε4 homozygotes)").apoe44);
    }

    #[test]
    fn compares_with_your_reading() {
        let g = genome("rs4149056\t12\t21331549\tCT\nrs9923231\t16\t31107689\tCC\nrs429358\t19\t45411941\tCC\nrs7412\t19\t45412079\tCC\nrs671\t12\t112241766\tGG\n");
        let pm = call("CYP2C19", &["*2", "*2"], "Poor Metabolizer", vec![]);
        let nm = call("CYP2C19", &["*1", "*1"], "Normal Metabolizer", vec![]);
        let hit = |o: GeneOutcome| matches!(o, GeneOutcome::Read(true, ..));
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "CYP2C19", "intermediate or poor metabolizers", Some(&pm))));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "CYP2C19", "intermediate or poor metabolizers", Some(&nm))));
        // A rapid metabolizer is read, and is in no group of poor ones.
        let rm = call("CYP2C19", &["*1", "*17"], "Rapid Metabolizer", vec![]);
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "CYP2C19", "intermediate or poor metabolizers", Some(&rm)), GeneOutcome::Read(false, ..)));
        // An indeterminate phenotype is not "not in the group".
        let ind = call("CYP2C19", &["*1", "*35"], "Indeterminate", vec![]);
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "CYP2C19", "intermediate or poor metabolizers", Some(&ind)), GeneOutcome::NotRead));
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "CYP2C9", "poor metabolizers or *3 carriers", Some(&call("CYP2C9", &["*3", "*61"], "Indeterminate", vec![])))));
        // Carriers of *3 are in the group whatever their phenotype.
        let im3 = call("CYP2C9", &["*1", "*3"], "Intermediate Metabolizer", vec![]);
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "CYP2C9", "poor metabolizers or *3 carriers", Some(&im3))));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "CYP2C9", "*3/*3 (poor metabolizers)", Some(&call("CYP2C9", &["*2", "*3"], "Poor Metabolizer", vec![])))));
        // UGT1A1*28 cannot be seen: the group alone, with doubts.
        let ugt = call("UGT1A1", &["*80", "*80"], "Poor Metabolizer", vec![CallNote::UnseenAlleleTypes]);
        match gene_outcome(&g, &RsidSites::default(), "UGT1A1", "*28/*28 (poor metabolizers)", Some(&ugt)) {
            GeneOutcome::Read(true, _, r, _) => assert_eq!(r, Reliability::Fair),
            _ => panic!("UGT1A1 should match"),
        }
        let ugt = call("UGT1A1", &["*80+*28", "*80+*28"], "Poor Metabolizer", vec![]);
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "UGT1A1", "*28/*28 (poor metabolizers)", Some(&ugt))));
        // By rsid.
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "SLCO1B1", "521 TC or 521 CC (intermediate or poor function transporters)", None)));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "SLCO1B1", "521 CC (poor function transporters)", None)));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "VKORC1", "-1639G>A variant carriers", None)));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "ALDH2", "*2 carriers", None)));
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "APOE", "ε4/ε4 (ε4 homozygotes)", None)));
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "CYP4F2", "V433M variant carriers", None), GeneOutcome::NotRead));
        // What a chip cannot read.
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "HLA-B", "*57:01 allele positive", None), GeneOutcome::Unreadable));
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "CYP2D6", "poor metabolizers", None), GeneOutcome::Unreadable));
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "NAT2", "poor metabolizers", None), GeneOutcome::NotRead));
        // NAT2 and BCHE read by the program's own panel.
        let nat2 = call("NAT2", &["*5", "*6"], "Poor Metabolizer", vec![CallNote::PhaseAmbiguous]);
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "NAT2", "poor metabolizers", Some(&nat2))));
        let bche = call("BCHE", &["A", "U"], "Intermediate Metabolizer", vec![CallNote::OwnPanel]);
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "BCHE", "intermediate or poor metabolizers", Some(&bche))));
        let bche = call("BCHE", &["U", "UK"], "Normal Metabolizer", vec![CallNote::OwnPanel]);
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "BCHE", "intermediate or poor metabolizers", Some(&bche))));
    }

    /// Genes read from the reads of a whole genome (HLA, CYP2D6) are compared like the others.
    #[test]
    fn genes_read_from_the_reads() {
        let g = genome("rs4149056	12	21331549	CT
");
        let reads = vec![CallNote::FromReads];
        let hit = |o: GeneOutcome| matches!(o, GeneOutcome::Read(true, ..));
        let carrier = call("HLA-B", &["HLA-B*07:02", "HLA-B*57:01"], "*57:01 positive", reads.clone());
        let other = call("HLA-B", &["HLA-B*07:02", "HLA-B*08:01"], "*57:01 negative", reads.clone());
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "HLA-B", "*57:01 allele positive", Some(&carrier))));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "HLA-B", "*57:01 allele positive", Some(&other))));
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "HLA-B", "*57:01 allele positive", Some(&other)), GeneOutcome::Read(false, ..)));
        // The same exons as the allele: possible, and not Good.
        let mut shared = call("HLA-B", &["HLA-B*07:02", "HLA-B*57:03"], "", reads.clone());
        shared.alleles[1].also = vec!["HLA-B*57:01".into()];
        match gene_outcome(&g, &RsidSites::default(), "HLA-B", "*57:01 allele positive", Some(&shared)) {
            GeneOutcome::Read(true, _, rel, _) => assert_eq!(rel, Reliability::Fair),
            _ => panic!("expected a doubtful positive"),
        }
        // A gene the reads could not type.
        let mut none = call("HLA-B", &[], "", reads.clone());
        none.diplotype = None;
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "HLA-B", "*57:01 allele positive", Some(&none)), GeneOutcome::NotRead));
        // CYP2D6 from the reads goes through its phenotype.
        let im = call("CYP2D6", &["*1", "*4"], "Intermediate Metabolizer", reads);
        assert!(hit(gene_outcome(&g, &RsidSites::default(), "CYP2D6", "intermediate or poor metabolizers", Some(&im))));
        assert!(!hit(gene_outcome(&g, &RsidSites::default(), "CYP2D6", "ultrarapid metabolizers", Some(&im))));
        // From a chip they stay unreadable.
        assert!(matches!(gene_outcome(&g, &RsidSites::default(), "CYP2D6", "poor metabolizers", None), GeneOutcome::Unreadable));
    }

    #[test]
    fn translated_sentence_by_sentence() {
        let m = translations("es");
        let t = tr_text(&m, "Results in higher systemic concentrations.  Refer to FDA labeling for specific dosing recommendations.");
        assert_eq!(t, "Aumenta las concentraciones sistémicas. Las recomendaciones de dosis concretas están en la ficha técnica de la FDA.");
        // A new sentence stays in English.
        assert_eq!(tr_text(&m, "Something new. Use with caution."), "Something new. Usar con precaución.");
        assert_eq!(tr(&m, "Warfarin"), "Warfarina");
        assert!(translations("en").is_empty());
    }

    /// Every language translates the same texts as the Spanish table.
    #[test]
    fn every_language_has_the_spanish_keys() {
        let es: BTreeSet<String> = translations("es").into_keys().collect();
        for &lang in dna_core::LANGUAGES.iter().filter(|l| **l != "en") {
            let m = translations(lang);
            assert!(m.values().all(|v| !v.trim().is_empty()), "{lang}");
            assert_eq!(m.into_keys().collect::<BTreeSet<_>>(), es, "{lang}");
        }
        assert_eq!(translations("zh").len(), es.len());
    }

    /// Every text of the real page has its translation:
    /// `FDA_PAGE=path cargo test -p dna-health real_page_translated -- --ignored`.
    #[test]
    #[ignore]
    fn real_page_translated() {
        let html = std::fs::read_to_string(std::env::var("FDA_PAGE").expect("FDA_PAGE")).unwrap();
        let m = translations("es");
        let mut missing = BTreeSet::new();
        for r in dna_db::fda::parse(&html, 100).unwrap() {
            for s in [&r.drug, &r.subgroup] {
                if !m.contains_key(&clean(s)) {
                    missing.insert(s.clone());
                }
            }
            for s in clean(&r.description).split_inclusive(". ").map(|s| s.trim_end().to_string()) {
                if !m.contains_key(&s) {
                    missing.insert(s);
                }
            }
            for gene in genes_of(&r.gene) {
                let w = want(&gene, &r.subgroup);
                assert!(w != Want::default() || chip_unreadable(&gene), "{gene}: {}", r.subgroup);
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }

    #[test]
    fn analyses_the_table() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let p = dir.path().join("fda.html");
        let mut html = String::from("<html><body>");
        let rows: [&[(&str, &str, &str)]; 3] = [
            &[("Clopidogrel", "CYP2C19", "intermediate or poor metabolizers"), ("Abacavir", "HLA-B", "*57:01 allele positive"), ("Azathioprine", "TPMT and/or NUDT15", "intermediate or poor metabolizers")],
            &[("Simvastatin", "SLCO1B1", "521 TC or 521 CC (intermediate or poor function transporters)"), ("Isoniazid", "Nonspecific (NAT)", "poor metabolizers")],
            &[("Omeprazole", "CYP2C19", "intermediate or poor metabolizers"), ("Diazepam", "CYP2C19", "poor metabolizers"), ("Clopidogrel", "CYP2C19", "ultrarapid metabolizers")],
        ];
        for (i, list) in rows.iter().enumerate() {
            html.push_str(&format!("<h2>Section {}: Pharmacogenetic Associations</h2><table><tr><th>Drug</th><th>Gene</th><th>Affected Subgroups+</th><th>Description of Gene-Drug Interaction</th></tr>", i + 1));
            for _ in 0..20 {
                for (d, g, s) in list.iter() {
                    html.push_str(&format!("<tr><td>{d}</td><td>{g}</td><td>{s}</td><td>Results in higher systemic concentrations.</td></tr>"));
                }
            }
            html.push_str("</table>");
        }
        std::fs::write(&p, html).unwrap();
        let src = dna_db::catalog::source("fda_pgx").unwrap();
        dna_db::import::import(&store, src, &[p], "2026-09-10", &mut |_| {}, &|| false).unwrap();
        let g = genome("rs4149056\t12\t21331549\tTC\n");
        let calls = vec![call("CYP2C19", &["*1", "*2"], "Intermediate Metabolizer", vec![]), call("TPMT", &["*1", "*1"], "Normal Metabolizer", vec![])];
        let r = analyse(&g, &store, "es", &calls);
        assert!(r.installed);
        assert_eq!(r.total, 160);
        let drugs: BTreeSet<&str> = r.findings.iter().map(|f| f.drug.as_str()).collect();
        assert_eq!(drugs, ["Clopidogrel", "Omeprazol", "Simvastatina"].into_iter().collect());
        let rel = |d: &str| r.findings.iter().find(|f| f.drug == d).unwrap().reliability;
        assert_eq!((rel("Clopidogrel"), rel("Simvastatina"), rel("Omeprazol")), (Reliability::Good, Reliability::Fair, Reliability::Poor));
        let f = r.findings.iter().find(|f| f.drug == "Clopidogrel").unwrap();
        assert_eq!(f.subgroup, "metabolizadores intermedios o lentos");
        assert_eq!(f.readings[0].value, "*1/*2");
        // Clopidogrel has a finding: its row for ultrarapid metabolizers does not make it "no change".
        assert_eq!(r.no_change, vec!["Diazepam"]);
        assert_eq!(r.unreadable, vec!["HLA-B"]);
        // NUDT15 not read: azathioprine is not "no change"; NAT is read as NAT2, which the
        // calls of this test do not include.
        assert_eq!(r.not_read, vec!["NAT2", "NUDT15"]);
    }
}
