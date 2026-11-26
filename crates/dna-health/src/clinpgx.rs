//! ClinPGx clinical annotations: for each variant-medicine association whose genotype your
//! file reads, the text ClinPGx gives for that genotype and its level of evidence.
//!
//! Single-letter genotypes (CT, A) are read from the file by rsid, on the strand the
//! annotation uses (never for A/T or C/G pairs, where the strand cannot be told). Star
//! alleles (*2, *1/*2) come from the CPIC reading of the gene. Insertions, deletions and
//! repeats are not interpreted on chips.

use crate::classic::Reliability;
use crate::cpic::GeneCall;
use crate::rsid_sites::RsidSites;
use dna_core::{Allele, Genome, Genotype};
use dna_db::Store;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Serialize)]
pub struct AlleleText {
    /// The genotype or allele the text is about (yours).
    pub allele: String,
    pub text: String,
    pub function: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ClinPgxFinding {
    pub id: String,
    pub gene: String,
    pub variant: String,
    /// Your genotype as ClinPGx writes it.
    pub genotype: String,
    /// 1A, 1B, 2A, 2B, 3 or 4.
    pub level: String,
    pub score: Option<f64>,
    /// Efficacy, Toxicity, Dosage, Metabolism/PK, Other, PD.
    pub categories: Vec<String>,
    pub drugs: Vec<String>,
    pub phenotypes: Vec<String>,
    pub texts: Vec<AlleleText>,
    pub url: String,
    pub population: Option<String>,
    /// El nivel de evidencia de ClinPGx como nivel (`level_reliability`), bajado por la lectura;
    /// `None` si ClinPGx no da uno de sus niveles.
    pub reliability: Option<Reliability>,
    /// The database's own level, only when the reading of your file lowered it (the card
    /// warns that the result is less reliable because the file cannot be read well).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub imputed: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ClinPgxResult {
    pub installed: bool,
    pub findings: Vec<ClinPgxFinding>,
    /// Annotations ClinPGx has, and how many could be read from your file.
    pub total: u64,
}

pub(crate) fn translations(lang: &str) -> HashMap<String, &'static str> {
    let t = match lang {
        "es" => concat!(include_str!("../data/clinpgx/es.tsv"), include_str!("../data/cpic/es.tsv")),
        _ => "",
    };
    t.lines().filter_map(|l| l.split_once('\t')).map(|(en, tr)| (en.to_string(), tr)).collect()
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Sentence by sentence, the same way the texts were split for translation.
fn tr_text(map: &HashMap<String, &'static str>, text: &str) -> String {
    let text = clean(text);
    if map.is_empty() {
        return text;
    }
    let mut out = Vec::new();
    for s in text.split_inclusive(". ") {
        let s = s.trim_end();
        out.push(map.get(s).map(|x| x.to_string()).unwrap_or_else(|| s.to_string()));
    }
    out.join(" ")
}

fn tr_word(map: &HashMap<String, &'static str>, s: &str) -> String {
    let s = clean(s);
    map.get(&s).map(|x| x.to_string()).unwrap_or(s)
}

fn base(a: &Allele) -> Option<char> {
    match a {
        Allele::A => Some('A'),
        Allele::C => Some('C'),
        Allele::G => Some('G'),
        Allele::T => Some('T'),
        _ => None,
    }
}

fn comp(c: char) -> char {
    match c {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        x => x,
    }
}

fn sorted(s: &str) -> String {
    let mut v: Vec<char> = s.chars().collect();
    v.sort();
    v.into_iter().collect()
}

/// El nivel de evidencia de ClinPGx (de 1A a 4) como nivel: 1A y 1B, Fiable; 2A y 2B, Con
/// dudas; 3 (un solo estudio o resultados que no concuerdan) y 4 (casos aislados o pruebas de
/// laboratorio), Poco fiable. Otro valor no es un nivel de ClinPGx: sin nivel (antes iba a
/// Poco fiable sin que lo dijera la base).
fn level_reliability(level: &str) -> Option<Reliability> {
    match level.trim() {
        "1A" | "1B" => Some(Reliability::Good),
        "2A" | "2B" => Some(Reliability::Fair),
        "3" | "4" => Some(Reliability::Poor),
        _ => None,
    }
}

fn worse(a: Reliability, b: Reliability) -> Reliability {
    let r = |x: Reliability| match x {
        Reliability::Good => 0,
        Reliability::Fair => 1,
        Reliability::Poor => 2,
    };
    if r(b) > r(a) { b } else { a }
}

struct Row {
    genotype: String,
    text: String,
    function: Option<String>,
}

pub fn analyse(g: &Genome, store: &Store, lang: &str, calls: &[GeneCall]) -> ClinPgxResult {
    let Some(c) = store.open("clinpgx_clinical").ok().flatten() else { return ClinPgxResult::default() };
    let trs = translations(lang);
    let sites = RsidSites::new(store, g.build);
    let mut rows: HashMap<String, Vec<Row>> = HashMap::new();
    if let Ok(mut st) = c.prepare("SELECT id, genotype, text, function FROM allele") {
        let it = st.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, Row { genotype: r.get(1)?, text: r.get(2)?, function: r.get::<_, Option<String>>(3)?.filter(|x| !x.is_empty()) }))
        });
        if let Ok(it) = it {
            for (id, row) in it.flatten() {
                rows.entry(id).or_default().push(row);
            }
        }
    }
    let readable: HashMap<&str, &GeneCall> = calls.iter().filter(|c| c.diplotype.is_some()).map(|c| (c.gene.as_str(), c)).collect();
    let mut out = Vec::new();
    let mut total = 0u64;
    let Ok(mut st) = c.prepare("SELECT id, variant, gene, level, score, category, drugs, phenotypes, url, population FROM ann") else {
        return ClinPgxResult::default();
    };
    let anns: Vec<(String, String, String, String, Option<f64>, String, String, String, String, String)> = st
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                r.get(4)?,
                r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                r.get::<_, Option<String>>(9)?.unwrap_or_default(),
            ))
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();
    for (id, variant, gene, level, score, category, drugs, phenotypes, url, population) in anns {
        total += 1;
        let Some(list) = rows.get(&id) else { continue };
        let mut matched: Vec<AlleleText> = vec![];
        let genotype: String;
        // Lo que vale la lectura de tu fichero: solo baja el nivel de ClinPGx.
        let mut reading = Reliability::Good;
        let mut imputed = false;
        if let Some(rs) = dna_core::parse_rsid(&variant) {
            // Single-letter genotypes only.
            let snv: Vec<&Row> = list.iter().filter(|r| !r.genotype.is_empty() && r.genotype.len() <= 2 && r.genotype.chars().all(|c| "ACGT".contains(c))).collect();
            if snv.is_empty() {
                continue;
            }
            let Some(v) = sites.find(g, rs) else { continue };
            let mine: String = match &v.genotype {
                Genotype::Diploid(a, b) => match (base(a), base(b)) {
                    (Some(x), Some(y)) => [x, y].iter().collect(),
                    _ => continue,
                },
                Genotype::Haploid(a) => match base(a) {
                    Some(x) => x.to_string(),
                    None => continue,
                },
                _ => continue,
            };
            let letters: HashSet<char> = snv.iter().flat_map(|r| r.genotype.chars()).collect();
            let palindromic = letters.iter().any(|c| letters.contains(&comp(*c)));
            let find = |m: &str| snv.iter().find(|r| r.genotype.len() == m.len() && sorted(&r.genotype) == sorted(m)).copied();
            let hit = find(&mine).or_else(|| {
                if palindromic {
                    return None;
                }
                let flipped: String = mine.chars().map(comp).collect();
                find(&flipped)
            });
            let Some(row) = hit else { continue };
            genotype = row.genotype.clone();
            imputed = v.imputed.is_some();
            matched.push(AlleleText { allele: row.genotype.clone(), text: tr_text(&trs, &row.text), function: row.function.clone() });
        } else if variant.contains('*') {
            let Some(call) = readable.get(gene.as_str()) else { continue };
            let names: Vec<String> = call.alleles.iter().map(|a| a.name.clone()).collect();
            let mut pair = names.clone();
            pair.sort();
            for r in list {
                let gt = r.genotype.trim();
                let ok = if let Some((a, b)) = gt.split_once('/') {
                    let mut p = vec![a.trim().to_string(), b.trim().to_string()];
                    p.sort();
                    p == pair
                } else {
                    gt.starts_with('*') && names.iter().any(|n| n == gt)
                };
                if ok && !matched.iter().any(|m| m.allele == gt) {
                    matched.push(AlleleText { allele: gt.to_string(), text: tr_text(&trs, &r.text), function: r.function.clone() });
                }
            }
            if matched.is_empty() {
                continue;
            }
            genotype = call.diplotype.clone().unwrap_or_default();
            reading = worse(reading, call.reading);
        } else {
            continue;
        }
        if imputed {
            reading = Reliability::Poor;
        }
        let split = |s: &str| s.split(';').map(|x| x.trim()).filter(|x| !x.is_empty()).map(|x| tr_word(&trs, x)).collect::<Vec<_>>();
        let source = level_reliability(&level);
        let reliability = source.map(|s| worse(s, reading));
        let source_level = source.filter(|s| Some(*s) != reliability);
        out.push(ClinPgxFinding {
            id,
            gene,
            variant,
            genotype,
            level,
            score,
            categories: category.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
            drugs: split(&drugs),
            phenotypes: split(&phenotypes),
            texts: matched,
            url,
            population: Some(population).filter(|p| !p.is_empty()),
            reliability,
            source_level,
            imputed,
        });
    }
    let order = |l: &str| ["1A", "1B", "2A", "2B", "3", "4"].iter().position(|x| *x == l).unwrap_or(9);
    out.sort_by(|a, b| order(&a.level).cmp(&order(&b.level)).then(b.score.unwrap_or(0.0).total_cmp(&a.score.unwrap_or(0.0))));
    ClinPgxResult { installed: true, findings: out, total }
}
