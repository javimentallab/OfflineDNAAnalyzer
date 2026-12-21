//! DPWG (Dutch Pharmacogenetics Working Group) guidelines: each table row names a
//! phenotype, diplotype, activity score or genotype and gives a recommendation for one
//! medicine. Phenotypes, diplotypes and scores come from the CPIC reading of the gene;
//! the few genotype rows (SLCO1B1 521, VKORC1 -1639, ABCG2 Q141K) are read by rsid.

use crate::classic::Reliability;
use crate::clinpgx::{base, sorted};
use crate::cpic::GeneCall;
use crate::fda::class_of;
use crate::rsid_sites::RsidSites;
use dna_core::{Genome, Genotype};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Debug, Serialize)]
pub struct DpwgFinding {
    pub guideline: String,
    pub gene: String,
    pub drug: String,
    /// The row of the table that applies to you, as DPWG writes it.
    pub label: String,
    /// What your file says: phenotype, diplotype or genotype.
    pub yours: String,
    /// Your phenotype as CPIC names it, when the row is about the gene reading.
    pub phenotype: Option<String>,
    pub description: String,
    pub recommendation: String,
    /// A second recommendation for a particular case (column header, text).
    pub alt: Option<(String, String)>,
    /// Older tables: level of evidence and clinical relevance, as DPWG wrote them.
    pub evidence: Option<String>,
    pub relevance: Option<String>,
    /// False when DPWG says no action is needed.
    pub action: bool,
    pub url: String,
    /// DPWG's own level of evidence (older tables), see `evidence_level`; `None` when the
    /// row has none. Lowered to the reading of the gene (doubtful or deduced).
    pub reliability: Option<Reliability>,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    /// The English originals of the texts, as DPWG wrote them in your download: shown under
    /// the program's summary, and kept to show the result in another language without
    /// analysing it again (none when no text changed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<DpwgEn>,
}

/// The English originals of a DPWG finding's texts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DpwgEn {
    /// Each medicine of `drug`.
    pub drugs: Vec<String>,
    pub description: String,
    pub recommendation: String,
    pub alt: Option<(String, String)>,
    pub evidence: Option<String>,
    pub relevance: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DpwgResult {
    pub installed: bool,
    pub findings: Vec<DpwgFinding>,
    /// Medicines whose genes were read and for which DPWG gives no row for your result
    /// (no change needed).
    pub no_change: Vec<String>,
    /// The English originals of `no_change` (same order), only when some is a translation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_change_en: Option<Vec<String>>,
    /// Genes in DPWG guidelines that a chip cannot read (CYP2D6, HLA…).
    pub unreadable: Vec<String>,
    /// Genes of the guidelines that could not be read from your file (positions missing, a
    /// genotype not read, an indeterminate phenotype): their medicines are neither findings
    /// nor "no change".
    pub not_read: Vec<String>,
    /// The texts are the program's own summaries of each recommendation (since 21-dic), not
    /// DPWG's wording or its translation. Missing in results saved before: the interface puts
    /// their texts again from the English originals (ui/src/lib/relocalize.ts).
    pub own_words: bool,
}

#[derive(Clone, Debug, Default)]
struct Row {
    label: String,
    drug: String,
    description: String,
    recommendation: String,
    alt_header: String,
    alt_recommendation: String,
    evidence: String,
    relevance: String,
}

#[derive(Debug, PartialEq)]
enum Cond {
    /// PM, IM, UM, NM; `other` = for the genotypes the table does not list one by one.
    Pheno(&'static str, bool),
    Diplo(Vec<(String, String)>),
    Activity(f64),
    /// rsid and the genotype on the plus strand.
    Geno(u32, String),
    Skip,
}

fn pairs(s: &str) -> Vec<(String, String)> {
    s.split(" or ")
        .filter_map(|x| {
            let x = x.trim().trim_end_matches(|c: char| c.is_ascii_lowercase() || c == ',');
            let (a, b) = x.split_once('/')?;
            let (a, b) = (a.trim(), b.trim());
            (a.starts_with('*') && b.starts_with('*')).then(|| (a.to_string(), b.to_string()))
        })
        .collect()
}

fn parse(label: &str, gene: &str) -> Cond {
    let l = label.trim();
    let low = l.to_lowercase();
    if low.contains("feno") || gene.starts_with("HLA") || low.contains("hla-") || gene == "CYP2D6" {
        return Cond::Skip;
    }
    // The gene name may lead the label.
    let rest = l.strip_prefix(gene).unwrap_or(l).trim();
    let rest = if gene == "DPYD" { rest.strip_prefix("DPD").unwrap_or(rest).trim() } else { rest };
    let rl = rest.to_lowercase();
    if let Some(x) = rl.strip_prefix("activity score").or_else(|| rl.strip_prefix("as"))
        && let Ok(v) = x.trim().parse::<f64>()
    {
        return Cond::Activity(v);
    }
    for class in ["PM", "IM", "UM", "NM"] {
        if rest.starts_with(class) {
            // "PM (*2/*2, *2/*3)" lists the genotypes, but the class is what counts.
            return Cond::Pheno(class, rl.contains("other"));
        }
    }
    if rl.contains("heterozygote expressor") {
        return Cond::Pheno("IM", false);
    }
    if rl.contains("homozygous expressor") {
        return Cond::Pheno("NM", false);
    }
    if rest.starts_with('*') {
        let p = pairs(rest);
        return if p.is_empty() { Cond::Skip } else { Cond::Diplo(p) };
    }
    let last = rest.split_whitespace().last().unwrap_or("");
    match gene {
        "SLCO1B1" if rest.starts_with("521") => Cond::Geno(4149056, last.to_string()),
        "VKORC1" if rest.starts_with("-1639") || rest.starts_with("rs9923231") => {
            // Written on the gene's strand (G>A); the file uses the plus strand (C>T).
            let plus: String = last.chars().map(|c| match c {
                'A' => 'T',
                'G' => 'C',
                x => x,
            }).collect();
            Cond::Geno(9923231, plus)
        }
        "VKORC1" if rest.starts_with("rs9934438") => Cond::Geno(9934438, last.to_string()),
        "ABCG2" if rest.contains("genotype") => {
            let g = rest.split('(').nth(1).and_then(|x| x.split_whitespace().next()).unwrap_or("");
            Cond::Geno(2231142, g.to_string())
        }
        _ => Cond::Skip,
    }
}

/// Rows about a genotype read by rsid, not about the gene reading.
fn specific_geno(label: &str, gene: &str) -> bool {
    matches!(parse(label, gene), Cond::Geno(..))
}

/// The texts of the DPWG rows in `lang`, by their English original: the program's own summary
/// of each recommendation (decided by the author, 21-dic: the KNMP publishes no licence for its
/// wording), written in English and machine-translated into the other languages. Also in
/// English, so every language shows the summary. With the names of ClinPGx and CPIC.
#[derive(Default)]
pub(crate) struct Texts {
    /// The summaries, by `row_key` of the original.
    rows: HashMap<u64, &'static str>,
    /// Medicines and other names of ClinPGx and CPIC, by their English text.
    names: HashMap<String, &'static str>,
}

pub(crate) fn translations(lang: &str) -> Texts {
    let rows = table(lang)
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(k, text)| Some((u64::from_str_radix(k, 16).ok()?, text)))
        .collect();
    Texts { rows, names: crate::clinpgx::translations(lang) }
}

/// The key of a DPWG text in the tables: the first 64 bits (16 hex digits in the files) of the
/// SHA-256 of its UTF-8 bytes, taken from the text as `tr` looks it up (its runs of whitespace
/// made one space, ends trimmed). The tables keep no original wording of the KNMP: the program
/// computes the key from the user's own download.
pub(crate) fn row_key(clean: &str) -> u64 {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(clean.as_bytes());
    u64::from_be_bytes(d[..8].try_into().expect("8 bytes"))
}

/// The table of summaries of `lang` (`row_key` in hex, tab, summary), or "" if it has none.
fn table(lang: &str) -> &'static str {
    match lang {
        "en" => include_str!("../data/dpwg/en.tsv"),
        "es" => include_str!("../data/dpwg/es.tsv"),
        "pt" => include_str!("../data/dpwg/pt.tsv"),
        "fr" => include_str!("../data/dpwg/fr.tsv"),
        "de" => include_str!("../data/dpwg/de.tsv"),
        "it" => include_str!("../data/dpwg/it.tsv"),
        "nl" => include_str!("../data/dpwg/nl.tsv"),
        "pl" => include_str!("../data/dpwg/pl.tsv"),
        "ru" => include_str!("../data/dpwg/ru.tsv"),
        "uk" => include_str!("../data/dpwg/uk.tsv"),
        "ja" => include_str!("../data/dpwg/ja.tsv"),
        "ko" => include_str!("../data/dpwg/ko.tsv"),
        "th" => include_str!("../data/dpwg/th.tsv"),
        "hi" => include_str!("../data/dpwg/hi.tsv"),
        "nb" => include_str!("../data/dpwg/nb.tsv"),
        "sv" => include_str!("../data/dpwg/sv.tsv"),
        "da" => include_str!("../data/dpwg/da.tsv"),
        "fi" => include_str!("../data/dpwg/fi.tsv"),
        "cs" => include_str!("../data/dpwg/cs.tsv"),
        "hu" => include_str!("../data/dpwg/hu.tsv"),
        "tr" => include_str!("../data/dpwg/tr.tsv"),
        "vi" => include_str!("../data/dpwg/vi.tsv"),
        "id" => include_str!("../data/dpwg/id.tsv"),
        "ar" => include_str!("../data/dpwg/ar.tsv"),
        "he" => include_str!("../data/dpwg/he.tsv"),
        "zh" | "zh-CN" => include_str!("../data/dpwg/zh-CN.tsv"),
        _ => "",
    }
}

/// Whether a genotype read (plus strand) is the one a row asks for, on either strand: a chip
/// may give the other one. A/T and C/G pairs are the same on both strands: only as read.
fn same_genotype(mine: &str, want: &str) -> bool {
    if sorted(mine) == sorted(want) {
        return true;
    }
    let comp = |s: &str| -> String { s.bytes().map(|b| dna_core::code::complement_byte(b) as char).collect() };
    let palindromic = |s: &str| s.bytes().any(|b| s.bytes().any(|c| dna_core::code::complement_byte(b) == c));
    !palindromic(want) && !palindromic(mine) && sorted(&comp(mine)) == sorted(want)
}

/// A DPWG text in the language of `t`: its summary, or the name; otherwise as it is.
pub(crate) fn tr(t: &Texts, s: &str) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    t.rows.get(&row_key(&s)).or_else(|| t.names.get(&s)).map(|x| x.to_string()).unwrap_or(s)
}

pub fn analyse(g: &Genome, store: &Store, lang: &str, calls: &[GeneCall]) -> DpwgResult {
    let Some(c) = store.open("dpwg").ok().flatten() else { return DpwgResult::default() };
    let trs = translations(lang);
    let sites = RsidSites::new(store, g.build);
    let guidelines: Vec<(String, String, String, String)> = c
        .prepare("SELECT id, url, genes, drugs FROM guideline")
        .and_then(|mut st| {
            st.query_map([], |r| Ok((r.get(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default(), r.get::<_, Option<String>>(2)?.unwrap_or_default(), r.get::<_, Option<String>>(3)?.unwrap_or_default())))
                .map(|it| it.flatten().collect())
        })
        .unwrap_or_default();
    let mut rows: HashMap<String, Vec<Row>> = HashMap::new();
    if let Ok(mut st) = c.prepare("SELECT guideline, label, drug, description, recommendation, alt_header, alt_recommendation, evidence, relevance FROM row")
        && let Ok(it) = st.query_map([], |r| {
            let s = |i: usize| r.get::<_, Option<String>>(i).map(|x| x.unwrap_or_default());
            Ok((
                r.get::<_, String>(0)?,
                Row { label: s(1)?, drug: s(2)?, description: s(3)?, recommendation: s(4)?, alt_header: s(5)?, alt_recommendation: s(6)?, evidence: s(7)?, relevance: s(8)? },
            ))
        }) {
            for (id, row) in it.flatten() {
                rows.entry(id).or_default().push(row);
            }
        }
    compare(g, &sites, &trs, calls, guidelines, &rows)
}

/// The guidelines (id, url, genes, medicines) and their rows against your file and the gene
/// readings of CPIC.
fn compare(g: &Genome, sites: &RsidSites, trs: &Texts, calls: &[GeneCall], guidelines: Vec<(String, String, String, String)>, rows: &HashMap<String, Vec<Row>>) -> DpwgResult {
    let by_gene: HashMap<&str, &GeneCall> = calls.iter().map(|c| (c.gene.as_str(), c)).collect();
    let mut findings = Vec::new();
    // Medicine in your language -> its English name.
    let mut no_change: BTreeMap<String, String> = BTreeMap::new();
    let clean = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut unreadable = BTreeSet::new();
    let mut not_read = BTreeSet::new();
    let mut with_finding: BTreeSet<String> = BTreeSet::new();
    for (id, url, genes, drugs) in guidelines {
        // DPWG guidelines are about one gene and one medicine.
        let Some(gene) = genes.split(';').next().map(str::to_string).filter(|x| !x.is_empty()) else { continue };
        let call = by_gene.get(gene.as_str()).copied().filter(|c| c.diplotype.is_some());
        let list = rows.get(&id).cloned().unwrap_or_default();
        let mut matched: Vec<(Row, String, Reliability, bool)> = vec![];
        // Whether the file says what some row asks (a phenotype that is a metabolizer group, a
        // diplotype, an activity score, a genotype read); otherwise its medicines are not read,
        // not "no change".
        let mut readable = false;
        let mut asked = false;
        for row in &list {
            let cond = parse(&row.label, &gene);
            asked |= cond != Cond::Skip;
            let hit: Option<(String, Reliability, bool)> = match &cond {
                Cond::Skip => None,
                Cond::Pheno(class, _) => call.and_then(|c| {
                    // DPWG counts CYP2C19 *1/*17 (CPIC's "Rapid") among its ultrarapid ones.
                    let mine = match class_of(c.phenotype.as_deref()?)? {
                        "RM" if gene == "CYP2C19" => "UM",
                        x => x,
                    };
                    readable = true;
                    (mine == *class).then(|| (c.diplotype.clone().unwrap_or_default(), c.reading, false))
                }),
                Cond::Diplo(p) => call.and_then(|c| {
                    readable = true;
                    let mut mine: Vec<String> = c.alleles.iter().map(|a| a.name.clone()).collect();
                    mine.sort();
                    p.iter()
                        .any(|(a, b)| {
                            let mut x = vec![a.clone(), b.clone()];
                            x.sort();
                            x == mine
                        })
                        .then(|| (c.diplotype.clone().unwrap_or_default(), c.reading, true))
                }),
                Cond::Activity(v) => call.and_then(|c| {
                    let mine: f64 = c.activity_score.as_deref()?.parse().ok()?;
                    readable = true;
                    ((mine - v).abs() < 0.01).then(|| (c.diplotype.clone().unwrap_or_default(), c.reading, false))
                }),
                Cond::Geno(rs, want) => sites.find(g, *rs).and_then(|v| {
                    let mine: String = match &v.genotype {
                        Genotype::Diploid(a, b) => [base(a)?, base(b)?].iter().collect(),
                        _ => return None,
                    };
                    readable = true;
                    let rel = if v.imputed.is_some() { Reliability::Poor } else { Reliability::Good };
                    same_genotype(&mine, want).then_some((mine, rel, true))
                }),
            };
            if let Some((yours, rel, specific)) = hit {
                matched.push((row.clone(), yours, rel, specific));
            }
        }
        if !readable {
            if list.iter().any(|r| parse(&r.label, &gene) == Cond::Skip) && call.is_none() && by_gene.get(gene.as_str()).is_none_or(|c| c.notes.contains(&crate::cpic::CallNote::NotReadableFromChip)) {
                unreadable.insert(gene.clone());
            } else if asked {
                not_read.insert(gene.clone());
            }
            continue;
        }
        // A row for your exact diplotype or genotype wins over the general phenotype rows.
        if matched.iter().any(|m| m.3) {
            matched.retain(|m| m.3);
        } else if matched.iter().any(|m| !m.0.label.to_lowercase().contains("other")) {
            matched.retain(|m| !m.0.label.to_lowercase().contains("other"));
        }
        if matched.is_empty() {
            for d in drugs.split(';').filter(|d| !d.is_empty()) {
                no_change.insert(tr(trs, d), clean(d));
            }
            continue;
        }
        for d in drugs.split(';').filter(|d| !d.is_empty()) {
            with_finding.insert(tr(trs, d));
        }
        for (row, yours, read, _) in matched {
            let evidence = evidence_level(&row.evidence);
            // Lowered to the reading of the gene, as CPIC, FDA and ClinPGx (decided by the author, 25-nov).
            let reliability = evidence.map(|e| crate::disease_refs::worse(e, read));
            let source_level = evidence.filter(|e| Some(*e) != reliability);
            let rec = row.recommendation.trim_start().to_lowercase();
            let action = !(rec.starts_with("no action") || rec.starts_with("none") || rec.is_empty());
            let phenotype = if specific_geno(&row.label, &gene) { None } else { call.and_then(|c| c.phenotype.clone()) };
            // In English first: the translations below, and the originals kept with them.
            let opt = |s: &str| Some(clean(s)).filter(|x| !x.is_empty());
            let en = DpwgEn {
                drugs: row.drug.split(';').map(clean).filter(|d| !d.is_empty()).collect(),
                description: clean(&row.description),
                recommendation: clean(&row.recommendation),
                alt: (!row.alt_header.is_empty()).then(|| (clean(&row.alt_header), clean(&row.alt_recommendation))),
                evidence: opt(&row.evidence),
                relevance: opt(&row.relevance),
            };
            let local = translate_dpwg(trs, &en);
            findings.push(DpwgFinding {
                guideline: id.clone(),
                gene: gene.clone(),
                drug: local.drugs.join(", "),
                label: row.label.clone(),
                yours,
                description: local.description.clone(),
                recommendation: local.recommendation.clone(),
                alt: local.alt.clone(),
                evidence: local.evidence.clone(),
                relevance: local.relevance.clone(),
                phenotype,
                action,
                url: url.clone(),
                reliability,
                source_level,
                en: (local != en).then_some(en),
            });
        }
    }
    findings.sort_by(|a, b| b.action.cmp(&a.action).then(a.drug.cmp(&b.drug)));
    // A medicine with a finding in one guideline is not "no change" because of another.
    for f in &findings {
        with_finding.extend(f.drug.split(", ").map(str::to_string));
    }
    let (no_change, en): (Vec<String>, Vec<String>) = no_change.into_iter().filter(|(d, _)| !with_finding.contains(d)).unzip();
    DpwgResult {
        installed: true,
        findings,
        no_change_en: crate::clinpgx::originals(&no_change, en),
        no_change,
        unreadable: unreadable.into_iter().collect(),
        not_read: not_read.into_iter().collect(),
        own_words: true,
    }
}

/// The texts of a finding in the language of `trs`.
fn translate_dpwg(trs: &Texts, en: &DpwgEn) -> DpwgEn {
    let opt = |s: &Option<String>| s.as_ref().map(|x| tr(trs, x)).filter(|x| !x.is_empty());
    DpwgEn {
        drugs: en.drugs.iter().map(|d| tr(trs, d)).filter(|d| !d.is_empty()).collect(),
        description: tr(trs, &en.description),
        recommendation: tr(trs, &en.recommendation),
        alt: en.alt.as_ref().map(|(h, r)| (tr(trs, h), tr(trs, r))),
        evidence: opt(&en.evidence),
        relevance: opt(&en.relevance),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpic::CalledAllele;

    fn genome(body: &str) -> Genome {
        let text = format!("# This data file generated by 23andMe\n# build 37\n{body}");
        Genome::from_parsed(dna_core::reader::read_text(std::io::Cursor::new(text.into_bytes())).unwrap())
    }

    fn row(label: &str, drug: &str, recommendation: &str) -> Row {
        Row { label: label.into(), drug: drug.into(), recommendation: recommendation.into(), evidence: "4".into(), ..Default::default() }
    }

    fn call(gene: &str, phenotype: &str) -> GeneCall {
        GeneCall {
            gene: gene.into(),
            diplotype: Some("*1/*35".into()),
            alleles: ["*1", "*35"].iter().map(|a| CalledAllele { name: a.to_string(), function: String::new(), activity: None, also: vec![], evidence: None }).collect(),
            phenotype: Some(phenotype.into()),
            activity_score: None,
            consultation: None,
            reliability: None,
            source_level: None,
            reading: Reliability::Good,
            notes: vec![],
            positions_read: 1,
            positions_total: 1,
            missing: vec![],
            lookup_value: None,
            alternatives: vec![],
            lookup_values: vec![],
        }
    }

    fn run(g: &Genome, calls: &[GeneCall]) -> DpwgResult {
        let guidelines = vec![
            ("g1".to_string(), String::new(), "SLCO1B1".to_string(), "simvastatin".to_string()),
            ("g2".to_string(), String::new(), "CYP2C19".to_string(), "clopidogrel".to_string()),
            ("g3".to_string(), String::new(), "CYP2C9".to_string(), "clopidogrel".to_string()),
        ];
        let rows = HashMap::from([
            ("g1".to_string(), vec![row("SLCO1B1 521 TC", "simvastatin", "Choose another statin"), row("SLCO1B1 521 CC", "simvastatin", "Avoid")]),
            ("g2".to_string(), vec![row("CYP2C19 PM", "clopidogrel", "Choose another"), row("CYP2C19 IM", "clopidogrel", "Choose another")]),
            ("g3".to_string(), vec![row("CYP2C9 PM", "clopidogrel", "Lower dose")]),
        ]);
        compare(g, &RsidSites::default(), &Texts::default(), calls, guidelines, &rows)
    }

    /// A genotype not read, or an indeterminate phenotype: not read, never "no change".
    #[test]
    fn what_is_not_read_is_not_no_change() {
        let g = genome("rs4149056\t12\t21331549\t--\n");
        let r = run(&g, &[call("CYP2C19", "Indeterminate")]);
        assert!(r.findings.is_empty());
        assert!(r.no_change.is_empty(), "{:?}", r.no_change);
        assert_eq!(r.not_read, vec!["CYP2C19", "CYP2C9", "SLCO1B1"]);
        // Read and outside every row: no change.
        let g = genome("rs4149056\t12\t21331549\tTT\n");
        let r = run(&g, &[call("CYP2C19", "Normal Metabolizer"), call("CYP2C9", "Normal Metabolizer")]);
        assert_eq!(r.no_change, vec!["clopidogrel", "simvastatin"]);
        assert!(r.not_read.is_empty());
    }

    /// The other strand of a chip (521 AG is TC), and a medicine with a finding in one
    /// guideline is not "no change" because of another.
    #[test]
    fn other_strand_and_one_medicine_once() {
        let g = genome("rs4149056\t12\t21331549\tAG\n");
        let r = run(&g, &[call("CYP2C19", "Poor Metabolizer"), call("CYP2C9", "Normal Metabolizer")]);
        let drugs: Vec<&str> = r.findings.iter().map(|f| f.drug.as_str()).collect();
        assert_eq!(drugs, vec!["clopidogrel", "simvastatin"]);
        assert!(r.no_change.is_empty(), "{:?}", r.no_change);
        assert!(same_genotype("TC", "CT") && same_genotype("AG", "TC") && !same_genotype("CC", "TT"));
        // A/T reads the same on both strands: only as read.
        assert!(same_genotype("AT", "TA") && !same_genotype("AT", "CG"));
    }

    /// In every language, English too, the texts are the program's own summaries, and the
    /// result keeps DPWG's English originals: shown under the summary, and used to change
    /// language without analysing again. A text with no summary stays as DPWG wrote it.
    #[test]
    fn summaries_and_the_english_originals() {
        // DPWG's wording of a row of data/dpwg/en.tsv, as the download gives it (its spaces
        // are made one before looking it up).
        const ORIGINAL: &str = "NO action is needed";
        let g = genome("rs4149056\t12\t21331549\tCC\n");
        let analyse_in = |lang: &str| {
            let guidelines = vec![
                ("g1".to_string(), String::new(), "SLCO1B1".to_string(), "simvastatin".to_string()),
                ("g2".to_string(), String::new(), "CYP2C19".to_string(), "clopidogrel".to_string()),
            ];
            let rows = HashMap::from([
                ("g1".to_string(), vec![row("SLCO1B1 521 CC", "simvastatin", " NO action  is\tneeded ")]),
                ("g2".to_string(), vec![row("CYP2C19 PM", "clopidogrel", "Choose another")]),
            ]);
            compare(&g, &RsidSites::default(), &translations(lang), &[call("CYP2C19", "Normal Metabolizer")], guidelines, &rows)
        };
        let r = analyse_in("es");
        let f = &r.findings[0];
        assert_eq!((f.drug.as_str(), f.recommendation.as_str()), ("simvastatina", "No es necesario hacer nada"));
        let en = f.en.as_ref().expect("originals");
        assert_eq!((en.drugs.clone(), en.recommendation.as_str()), (vec!["simvastatin".to_string()], ORIGINAL));
        assert_eq!(r.no_change, vec!["clopidogrel"]);
        // «clopidogrel» is the same in both: no originals.
        assert!(r.no_change_en.is_none());
        assert!(r.own_words);
        // In English, the summary in English, with the original kept.
        let r = analyse_in("en");
        let f = &r.findings[0];
        assert_eq!((f.drug.as_str(), f.recommendation.as_str()), ("simvastatin", "No action is needed"));
        assert_eq!(f.en.as_ref().map(|e| e.recommendation.as_str()), Some(ORIGINAL));
        assert!(r.no_change_en.is_none());
        // Texts with no summary (a newer download): as DPWG wrote them, nothing kept twice.
        let r = run(&g, &[call("CYP2C19", "Normal Metabolizer")]);
        assert!(r.findings.iter().all(|f| f.en.is_none()) && r.no_change_en.is_none());
    }

    /// The tables are keyed by the hash of the original, not by its text: a known original
    /// gives its row, and the summary in English and in Spanish.
    #[test]
    fn rows_are_found_by_the_hash_of_the_original() {
        assert_eq!(row_key("NO action is needed"), 0x9b61cd6e4a36592c);
        assert!(table("en").lines().any(|l| l == "9b61cd6e4a36592c\tNo action is needed"));
        assert_eq!(tr(&translations("en"), "NO  action is needed "), "No action is needed");
        assert_eq!(tr(&translations("es"), "NO action is needed"), "No es necesario hacer nada");
        // Names are still found by their text; anything else stays as it is.
        assert_eq!(tr(&translations("es"), "simvastatin"), "simvastatina");
        assert_eq!(tr(&translations("es"), "Not  a row"), "Not a row");
    }

    /// Every language has the rows of the English table, the same hashes in the same order, with
    /// no two alike, and no summary is empty.
    #[test]
    fn every_language_has_every_row() {
        let rows = |t: &'static str| t.lines().map(|l| l.split_once('\t').expect("two columns")).collect::<Vec<_>>();
        let en = rows(table("en"));
        assert!(en.len() > 400, "{}", en.len());
        let keys: Vec<&str> = en.iter().map(|r| r.0).collect();
        assert!(keys.iter().all(|k| k.len() == 16 && u64::from_str_radix(k, 16).is_ok()));
        assert_eq!(keys.iter().collect::<BTreeSet<_>>().len(), keys.len(), "two rows with the same hash");
        for lang in dna_core::LANGUAGES {
            let t = rows(table(lang));
            assert_eq!(t.iter().map(|r| r.0).collect::<Vec<_>>(), keys, "{lang}");
            assert!(t.iter().all(|r| !r.1.trim().is_empty() && !r.1.contains('\t')), "{lang}");
        }
        assert_eq!(table("zh"), table("zh-CN"));
    }
}

/// DPWG's scale of the level of evidence (0-4), as its older tables write it (decided by the
/// author, 25-nov): 4 and 3 (controlled studies of good or moderate quality) Fiable, 2 (case
/// series) Con dudas, 1 and 0 (case reports, product information, data on file, no evidence)
/// Poco fiable. A row without it has no level.
pub fn evidence_level(e: &str) -> Option<Reliability> {
    let l = e.trim().to_lowercase();
    let digit = l.chars().next().and_then(|c| c.to_digit(10));
    if matches!(digit, Some(3 | 4)) || l.contains("good quality") || l.contains("moderate quality") {
        Some(Reliability::Good)
    } else if digit == Some(2) || l.contains("case series") {
        Some(Reliability::Fair)
    } else if matches!(digit, Some(0 | 1))
        || l.contains("case report")
        || l.contains("product information")
        || l.contains("data on file")
        || l.contains("no evidence")
        || l.contains("no data")
        || l.trim_end_matches('.') == "none"
    {
        Some(Reliability::Poor)
    } else {
        None
    }
}
