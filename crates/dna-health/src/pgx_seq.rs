//! The pharmacogenes that need the reads of a whole genome (CYP2D6 and HLA), as `GeneCall`s
//! that CPIC, the FDA table and the other guideline readers use like the rest of the genes.
//!
//! The work is in `dna-pgxseq`; this reads CPIC's tables (the star alleles and the
//! phenotype for each activity score) and the IPD-IMGT/HLA sequences from the installed bases
//! and turns the result into what the Medicines section shows.

use crate::classic::Reliability;
use crate::cpic::{CallNote, CalledAllele, GeneCall};
use dna_db::Store;
use dna_pgxseq::cyp2d6::{self, Cyp2d6Note};
use dna_pgxseq::hla::{self, HlaDb, HlaNote, SeqRow};
use dna_pgxseq::{cpic_defs, Confidence};
use dna_seq::AlignmentFile;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

/// What the reads gave for CYP2D6 beyond the call itself.
#[derive(Clone, Debug, Serialize)]
pub struct Cyp2d6Detail {
    /// One entry per copy of the gene (a deletion is `*5`).
    pub copies: Vec<String>,
    pub total_copies: f64,
    /// Copies of CYP2D6 along the gene, 5' to 3' (exon 1 and intron 1, the body, exon 9).
    pub profile: Vec<Option<f64>>,
    pub baseline_depth: f64,
    pub gene_depth: f64,
    pub alternatives: u32,
    pub unexplained: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HlaAlleleDetail {
    pub name: String,
    /// Other two-field alleles with the same typed exons.
    pub also: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HlaDetail {
    pub gene: String,
    pub alleles: Vec<HlaAlleleDetail>,
    pub reads: u32,
    pub depth: f64,
    pub covered: f64,
    pub margin: f64,
    pub mismatch_rate: f64,
    pub reliability: Reliability,
}

/// The genes read from the alignment: the calls (used like CPIC's), and the details.
#[derive(Clone, Debug, Default, Serialize)]
pub struct SeqPgx {
    pub calls: Vec<GeneCall>,
    pub cyp2d6: Option<Cyp2d6Detail>,
    pub hla: Vec<HlaDetail>,
    /// The IPD-IMGT/HLA base is not installed: HLA was not typed.
    pub hla_base_missing: bool,
    /// CPIC is not installed: CYP2D6 was not called.
    pub cpic_missing: bool,
    /// What went wrong reading the file (the alignment has no index…), if anything.
    pub error: Option<String>,
}

fn rel(c: Confidence) -> Reliability {
    match c {
        Confidence::Good => Reliability::Good,
        Confidence::Fair => Reliability::Fair,
        Confidence::Poor => Reliability::Poor,
    }
}

fn table(c: &rusqlite::Connection, name: &str) -> Vec<Value> {
    c.query_row("SELECT json FROM tbl WHERE name=?1", [name], |r| r.get::<_, String>(0))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

fn text(v: &Value, k: &str) -> Option<String> {
    match v.get(k)? {
        Value::String(x) => Some(x.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// `1.0`, `0.25`, `2.5`: how CPIC writes an activity score.
pub fn score_text(v: f64) -> String {
    let t = format!("{:.2}", v);
    let t = t.trim_end_matches('0');
    if t.ends_with('.') { format!("{t}0") } else { t.to_string() }
}

/// CPIC's phenotype and the text its recommendations use for a total activity score.
fn phenotype_of(results: &[Value], score: f64) -> (Option<String>, Option<String>) {
    let exact = score_text(score);
    let mut best: Option<(f64, String, String)> = None;
    for r in results {
        let (Some(a), Some(res)) = (text(r, "activityscore"), text(r, "result")) else { continue };
        if a == exact {
            return (Some(res), Some(a));
        }
        if let Some(x) = a.strip_prefix('≥').and_then(|x| x.parse::<f64>().ok())
            && score >= x
            && best.as_ref().is_none_or(|b| x > b.0)
        {
            best = Some((x, res, a));
        }
    }
    match best {
        Some((_, res, a)) => (Some(res), Some(a)),
        None => (None, None),
    }
}

fn cyp2d6_note(n: Cyp2d6Note) -> Option<CallNote> {
    Some(match n {
        Cyp2d6Note::LowDepth => CallNote::LowReadDepth,
        Cyp2d6Note::FuzzyCopyNumber => CallNote::FuzzyCopyNumber,
        Cyp2d6Note::UnexplainedVariants => CallNote::UnexplainedVariants,
        Cyp2d6Note::AmbiguousAlleles => CallNote::Ambiguous,
        Cyp2d6Note::DeletionHidden => CallNote::DeletionHidden,
        Cyp2d6Note::FewReadsAtVariants => CallNote::MissingPositions,
    })
}

fn hla_note(n: HlaNote) -> CallNote {
    match n {
        HlaNote::LowDepth => CallNote::LowReadDepth,
        HlaNote::CloseSecond => CallNote::Ambiguous,
        HlaNote::SameExons => CallNote::SameTypedExons,
        HlaNote::OddReads => CallNote::OddReads,
        HlaNote::PartlyCovered => CallNote::PartlyCovered,
    }
}

/// CYP2D6 from the reads, with CPIC's star alleles and phenotype.
fn call_cyp2d6(file: &AlignmentFile, c: &rusqlite::Connection, out: &mut SeqPgx) {
    let defs_t = table(c, "allele_definition");
    let defs = cpic_defs::star_defs("CYP2D6", &defs_t, &table(c, "allele_location_value"), &table(c, "sequence_location"), &table(c, "allele"));
    if defs.is_empty() {
        out.cpic_missing = true;
        return;
    }
    let r = match cyp2d6::call(file, &defs) {
        Ok(r) => r,
        Err(e) => {
            out.error = Some(e.to_string());
            return;
        }
    };
    let alleles_t: Vec<Value> = table(c, "allele").into_iter().filter(|a| text(a, "genesymbol").as_deref() == Some("CYP2D6")).collect();
    let info: HashMap<String, (String, Option<f64>)> = alleles_t
        .iter()
        .filter_map(|a| Some((text(a, "name")?, (text(a, "clinicalfunctionalstatus").unwrap_or_default(), text(a, "activityvalue").and_then(|x| x.parse::<f64>().ok())))))
        .collect();
    let mut total = Some(0.0);
    let called: Vec<CalledAllele> = r
        .copies
        .iter()
        .map(|n| {
            let (f, a) = info.get(n).cloned().unwrap_or_default();
            total = match (total, a) {
                (Some(t), Some(a)) => Some(t + a),
                _ => None,
            };
            CalledAllele { name: n.clone(), function: f, activity: a.map(score_text), also: vec![], evidence: None }
        })
        .collect();
    let results: Vec<Value> = table(c, "gene_result").into_iter().filter(|x| text(x, "genesymbol").as_deref() == Some("CYP2D6")).collect();
    let (phenotype, activity_score, lookup) = match total {
        Some(t) => {
            let (p, a) = phenotype_of(&results, t);
            (p, Some(score_text(t)), a)
        }
        None => (Some("Indeterminate".to_string()), None, None),
    };
    let consultation = results
        .iter()
        .find(|x| text(x, "result") == phenotype && text(x, "activityscore") == lookup)
        .and_then(|x| text(x, "consultationtext"))
        .or_else(|| results.iter().find(|x| text(x, "result") == phenotype).and_then(|x| text(x, "consultationtext")));
    // Lo que vale la lectura de las lecturas del BAM; el nivel lo pone `cpic::analyse_with` con
    // la fuerza de evidencia de CPIC de cada alelo.
    let mut reading = rel(r.confidence);
    if phenotype.is_none() || phenotype.as_deref() == Some("Indeterminate") {
        reading = Reliability::Poor;
    }
    let mut notes = vec![CallNote::FromReads];
    notes.extend(r.notes.iter().filter_map(|n| cyp2d6_note(*n)));
    out.calls.push(GeneCall {
        gene: "CYP2D6".into(),
        diplotype: Some(r.diplotype.clone()),
        alleles: called,
        phenotype,
        activity_score,
        consultation,
        reliability: None,
        source_level: None,
        reading,
        notes,
        positions_read: 0,
        positions_total: 0,
        missing: vec![],
        lookup_value: lookup,
        lookup_values: vec![],
        alternatives: vec![],
    });
    out.cyp2d6 = Some(Cyp2d6Detail {
        copies: r.copies,
        total_copies: r.total_copies,
        profile: r.profile.iter().map(|x| if x.is_nan() { None } else { Some(*x) }).collect(),
        baseline_depth: r.baseline_depth,
        gene_depth: r.gene_depth,
        alternatives: r.alternatives,
        unexplained: r.unexplained,
    });
}

/// The typed exons of every installed allele, per gene.
pub fn load_hla_db(c: &rusqlite::Connection) -> HlaDb {
    let mut genes = vec![];
    for (gene, nexon) in hla::GENES {
        let mut rows: std::collections::BTreeMap<i64, SeqRow> = Default::default();
        if let Ok(mut st) = c.prepare("SELECT s.id, s.exon2, s.exon3, a.name FROM seq s JOIN allele a ON a.seq = s.id WHERE s.gene = ?1")
            && let Ok(it) = st.query_map([gene], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))
        {
            for (id, e2, e3, name) in it.flatten() {
                rows.entry(id).or_insert_with(|| SeqRow { exon2: e2.into_bytes(), exon3: if nexon > 1 { e3.into_bytes() } else { vec![] }, names: vec![] }).names.push(name);
            }
        }
        genes.push(rows.into_values().collect());
    }
    HlaDb { genes }
}

/// The alleles CPIC names for the gene (`*57:01` from `*57:01 positive`).
fn hla_targets(results: &[Value], gene: &str) -> Vec<String> {
    let mut t: Vec<String> = results
        .iter()
        .filter(|x| text(x, "genesymbol").as_deref() == Some(gene))
        .filter_map(|x| text(x, "result")?.split_whitespace().next().map(str::to_string))
        .filter(|x| x.starts_with('*'))
        .collect();
    t.sort();
    t.dedup();
    t
}

fn call_hla(file: &AlignmentFile, hla_conn: &rusqlite::Connection, cpic: Option<&rusqlite::Connection>, out: &mut SeqPgx) {
    let db = load_hla_db(hla_conn);
    let typed = match hla::type_all(file, &db) {
        Ok(t) => t,
        Err(e) => {
            out.error = Some(e.to_string());
            return;
        }
    };
    let results: Vec<Value> = cpic.map(|c| table(c, "gene_result")).unwrap_or_default();
    for c in typed {
        // HLA typed from the reads is experimental: it agreed with the reference typing of 1000
        // Genomes in only 59 % of the alleles (two fields) and its "reliable" readings failed
        // most of the time. It is always unreliable, whatever the depth.
        let _ = c.confidence;
        let reliability = Reliability::Poor;
        out.hla.push(HlaDetail {
            gene: c.gene.clone(),
            alleles: c.alleles.iter().map(|a| HlaAlleleDetail { name: a.name.clone(), also: a.also.clone() }).collect(),
            reads: c.reads,
            depth: c.depth,
            covered: c.covered,
            margin: c.margin,
            mismatch_rate: c.mismatch_rate,
            reliability,
        });
        let mut notes = vec![CallNote::FromReads, CallNote::Experimental];
        notes.extend(c.notes.iter().map(|n| hla_note(*n)));
        if c.alleles.is_empty() {
            out.calls.push(GeneCall {
                gene: c.gene.clone(),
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
                lookup_values: vec![],
                alternatives: vec![],
            });
            continue;
        }
        let short = |n: &str| n.trim_start_matches("HLA-").to_string();
        let diplotype = c.alleles.iter().map(|a| short(&a.name)).collect::<Vec<_>>().join("/");
        // Positive for each allele CPIC names when one of the two typed alleles is it or
        // shares its typed exons.
        let gene_prefix = format!("{}*", c.gene);
        let mut lookups = vec![];
        let mut shown = vec![];
        let mut doubtful = false;
        for t in hla_targets(&results, &c.gene) {
            let want = format!("{gene_prefix}{}", t.trim_start_matches('*'));
            let exact = c.alleles.iter().any(|a| a.name == want);
            let shared = c.alleles.iter().any(|a| a.also.iter().any(|x| *x == want));
            let word = if exact || shared { "positive" } else { "negative" };
            lookups.push(format!("{t} {word}"));
            shown.push(format!("{t} {word}{}", if !exact && shared { " (?)" } else { "" }));
            doubtful |= !exact && shared;
        }
        // A positive that rests on alleles that share the typed exons is not sure.
        let _ = doubtful;
        out.calls.push(GeneCall {
            gene: c.gene.clone(),
            diplotype: Some(diplotype),
            alleles: c.alleles.iter().map(|a| CalledAllele { name: a.name.clone(), function: String::new(), activity: None, also: a.also.clone(), evidence: None }).collect(),
            phenotype: if shown.is_empty() { None } else { Some(shown.join(", ")) },
            activity_score: None,
            consultation: None,
            // CPIC no da fuerza de evidencia a los alelos HLA: sin nivel; la lectura experimental
            // (siempre poco fiable) baja lo que se apoye en ella.
            reliability: None,
            source_level: None,
            reading: reliability,
            notes,
            positions_read: 0,
            positions_total: 0,
            missing: vec![],
            lookup_value: lookups.first().cloned(),
            lookup_values: lookups,
            alternatives: vec![],
        });
    }
}

/// Reads CYP2D6 and the HLA genes from the reads of `file` with the bases the user installed.
pub fn analyse(file: &AlignmentFile, store: &Store) -> SeqPgx {
    let mut out = SeqPgx::default();
    let cpic = store.open("cpic").ok().flatten();
    match &cpic {
        Some(c) => call_cyp2d6(file, c, &mut out),
        None => out.cpic_missing = true,
    }
    match store.open("imgt_hla").ok().flatten() {
        Some(h) if store.is_current("imgt_hla") => call_hla(file, &h, cpic.as_ref(), &mut out),
        _ => out.hla_base_missing = true,
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_scores_are_written_like_cpic() {
        assert_eq!(score_text(1.0), "1.0");
        assert_eq!(score_text(0.25), "0.25");
        assert_eq!(score_text(2.5), "2.5");
        assert_eq!(score_text(0.0), "0.0");
        assert_eq!(score_text(3.25), "3.25");
    }

    #[test]
    fn phenotype_from_the_score() {
        let r = |a: &str, p: &str| serde_json::json!({"activityscore": a, "result": p});
        let rows = vec![r("0.0", "Poor Metabolizer"), r("1.25", "Normal Metabolizer"), r("3.0", "Ultrarapid Metabolizer"), r("≥3.25", "Ultrarapid Metabolizer"), r("≥3.5", "Ultrarapid Metabolizer")];
        assert_eq!(phenotype_of(&rows, 0.0), (Some("Poor Metabolizer".into()), Some("0.0".into())));
        assert_eq!(phenotype_of(&rows, 1.25).1.as_deref(), Some("1.25"));
        assert_eq!(phenotype_of(&rows, 3.5).1.as_deref(), Some("≥3.5"));
        assert_eq!(phenotype_of(&rows, 3.25).1.as_deref(), Some("≥3.25"));
        assert_eq!(phenotype_of(&rows, 1.75), (None, None));
    }

    #[test]
    fn hla_targets_of_a_gene() {
        let rows = vec![
            serde_json::json!({"genesymbol": "HLA-B", "result": "*15:02 negative"}),
            serde_json::json!({"genesymbol": "HLA-B", "result": "*57:01 positive"}),
            serde_json::json!({"genesymbol": "HLA-A", "result": "*31:01 positive"}),
        ];
        assert_eq!(hla_targets(&rows, "HLA-B"), vec!["*15:02", "*57:01"]);
    }
}
