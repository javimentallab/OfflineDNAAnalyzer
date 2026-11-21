//! Human Phenotype Ontology (HPO Consortium).
//!
//! `hpo`: the symptoms and signs described in each disease (OMIM, Orphanet and DECIPHER),
//! with the evidence, frequency, age of onset and sex that HPO gives each one; the genes of
//! those diseases (`genes_to_phenotype.txt`); and the names of the terms, each with the body
//! system it belongs to (`hp.obo`). Nothing is changed: rows are kept or left out whole.
//!
//! `hpo_<language>`: the official translation of the term names into one language (a
//! Babelon file of the HPO repository). Only the rows marked OFFICIAL, each with the English
//! name it translates, so a name changed since then can be told apart.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

/// "Phenotypic abnormality": its children are the body systems.
pub const PHENOTYPIC_ABNORMALITY: &str = "HP:0000118";
/// "Clinical course": onset, progression, mortality.
pub const CLINICAL_COURSE: &str = "HP:0031797";
/// Frequency "Excluded (0 %)": the feature is not present in the disease.
pub const EXCLUDED: &str = "HP:0040285";

#[derive(Default)]
struct Ontology {
    names: HashMap<String, String>,
    parents: HashMap<String, Vec<String>>,
    alt: HashMap<String, String>,
    obsolete: HashSet<String>,
    version: String,
}

fn parse_obo(path: &Path) -> Result<Ontology, ImportError> {
    let mut o = Ontology::default();
    let mut id: Option<String> = None;
    let mut term = false;
    for line in BufReader::with_capacity(1 << 20, File::open(path)?).lines() {
        let line = line?;
        let line = line.trim_end();
        if line.starts_with('[') {
            term = line == "[Term]";
            id = None;
            continue;
        }
        if !term {
            if let Some(v) = line.strip_prefix("data-version: ") {
                // `hp/releases/2026-09-01`
                o.version = v.rsplit('/').next().unwrap_or(v).to_string();
            }
            continue;
        }
        if let Some(v) = line.strip_prefix("id: ") {
            id = Some(v.to_string());
        } else if let Some(cur) = &id {
            if let Some(v) = line.strip_prefix("name: ") {
                o.names.insert(cur.clone(), v.to_string());
            } else if let Some(v) = line.strip_prefix("is_a: ") {
                let p = v.split_whitespace().next().unwrap_or("").to_string();
                o.parents.entry(cur.clone()).or_default().push(p);
            } else if let Some(v) = line.strip_prefix("alt_id: ") {
                o.alt.insert(v.to_string(), cur.clone());
            } else if line == "is_obsolete: true" {
                o.obsolete.insert(cur.clone());
            }
        }
    }
    if o.names.is_empty() {
        return Err(ImportError::Format("HPO ontology"));
    }
    Ok(o)
}

impl Ontology {
    /// The body system of a term: the closest ancestor that is a child of "Phenotypic
    /// abnormality" (the first parent listed wins a tie), or "Clinical course".
    fn system(&self, id: &str) -> Option<String> {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([id.to_string()]);
        while let Some(t) = queue.pop_front() {
            if !seen.insert(t.clone()) {
                continue;
            }
            let parents = self.parents.get(&t).map(Vec::as_slice).unwrap_or(&[]);
            if parents.iter().any(|p| p == PHENOTYPIC_ABNORMALITY) || t == CLINICAL_COURSE {
                return Some(t);
            }
            queue.extend(parents.iter().cloned());
        }
        None
    }

    fn current(&self, id: &str) -> String {
        self.alt.get(id).cloned().unwrap_or_else(|| id.to_string())
    }
}

#[derive(PartialEq)]
enum Part {
    Ontology,
    Annotations,
    GenesToPhenotype,
}

/// Which file is which, by its first line.
fn part_of(path: &Path) -> Result<Option<Part>, ImportError> {
    let mut head = vec![0u8; 4096];
    let n = File::open(path)?.read(&mut head)?;
    let head = String::from_utf8_lossy(&head[..n]);
    Ok(if head.starts_with("format-version:") {
        Some(Part::Ontology)
    } else if head.contains("database_id\tdisease_name\t") {
        Some(Part::Annotations)
    } else if head.starts_with("ncbi_gene_id\tgene_symbol\thpo_id") {
        Some(Part::GenesToPhenotype)
    } else {
        None
    })
}

/// The three release files (in any order): ontology, disease annotations, genes.
pub fn import(conn: &mut Connection, parts: &[PathBuf], on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let find = |want: Part| -> Result<PathBuf, ImportError> {
        for p in parts {
            if part_of(p)?.as_ref() == Some(&want) {
                return Ok(p.clone());
            }
        }
        Err(ImportError::Format("HPO"))
    };
    let (obo, hpoa, g2p) = (find(Part::Ontology)?, find(Part::Annotations)?, find(Part::GenesToPhenotype)?);
    conn.execute_batch(
        "CREATE TABLE term(id TEXT PRIMARY KEY, name TEXT NOT NULL, system TEXT);
         CREATE TABLE disease(id TEXT PRIMARY KEY, name TEXT NOT NULL);
         CREATE TABLE annotation(disease TEXT NOT NULL, term TEXT NOT NULL, negated INTEGER NOT NULL, evidence TEXT NOT NULL,
            onset TEXT, frequency TEXT, sex TEXT, aspect TEXT NOT NULL);
         CREATE TABLE gene_disease(gene TEXT NOT NULL, disease TEXT NOT NULL, PRIMARY KEY(gene, disease)) WITHOUT ROWID;",
    )?;
    let onto = parse_obo(&obo)?;
    on_progress(1);
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    {
        let mut ins_t = tx.prepare("INSERT INTO term VALUES(?1, ?2, ?3)")?;
        for (id, name) in &onto.names {
            if !onto.obsolete.contains(id) {
                ins_t.execute(params![id, name, onto.system(id)])?;
            }
        }
        if cancelled() {
            return Err(ImportError::Cancelled);
        }
        // Disease annotations: only the symptoms and signs (aspect P) and the clinical course
        // (C: onset, progression...). Inheritance, modifiers and history are left out.
        let mut ins_d = tx.prepare("INSERT OR IGNORE INTO disease VALUES(?1, ?2)")?;
        let mut ins_a = tx.prepare("INSERT INTO annotation VALUES(?1,?2,?3,?4,?5,?6,?7,?8)")?;
        let mut col: HashMap<String, usize> = HashMap::new();
        let mut annotations_version = String::new();
        for line in BufReader::with_capacity(1 << 20, File::open(&hpoa)?).lines() {
            let line = line?;
            if let Some(v) = line.strip_prefix("#version: ") {
                annotations_version = v.trim().to_string();
                continue;
            }
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if col.is_empty() {
                col = f.iter().enumerate().map(|(i, k)| (k.to_string(), i)).collect();
                if ["database_id", "disease_name", "qualifier", "hpo_id", "evidence", "onset", "frequency", "sex", "aspect"].iter().any(|k| !col.contains_key(*k)) {
                    return Err(ImportError::Format("HPO annotations"));
                }
                continue;
            }
            let get = |k: &str| f.get(col[k]).map(|s| s.trim()).unwrap_or("");
            let aspect = get("aspect");
            if aspect != "P" && aspect != "C" {
                continue;
            }
            let disease = get("database_id");
            let term = onto.current(get("hpo_id"));
            if disease.is_empty() || !onto.names.contains_key(&term) {
                continue;
            }
            let opt = |v: &str| (!v.is_empty()).then(|| v.to_string());
            ins_d.execute(params![disease, get("disease_name")])?;
            ins_a.execute(params![
                disease,
                term,
                get("qualifier").eq_ignore_ascii_case("NOT"),
                get("evidence"),
                opt(get("onset")).map(|o| onto.current(&o)),
                opt(get("frequency")),
                opt(&get("sex").to_ascii_lowercase()),
                aspect,
            ])?;
            rows += 1;
            if rows % 50_000 == 0 && cancelled() {
                return Err(ImportError::Cancelled);
            }
        }
        if col.is_empty() || rows == 0 {
            return Err(ImportError::Format("HPO annotations"));
        }
        on_progress(2);
        // Genes of each disease, from the gene-to-phenotype list.
        let mut ins_g = tx.prepare("INSERT OR IGNORE INTO gene_disease VALUES(?1, ?2)")?;
        let mut header = true;
        for line in BufReader::with_capacity(1 << 20, File::open(&g2p)?).lines() {
            let line = line?;
            if header {
                header = false;
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if let (Some(g), Some(d)) = (f.get(1), f.get(5)) {
                if !g.is_empty() && !d.is_empty() {
                    ins_g.execute(params![g.trim(), d.trim()])?;
                }
            }
        }
        on_progress(3);
        tx.execute("INSERT INTO meta VALUES('ontology_version', ?1), ('annotations_version', ?2)", params![onto.version, annotations_version])?;
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX annotation_disease ON annotation(disease);")?;
    Ok(rows)
}

/// An official translation of the term names (Babelon TSV; its columns come in any order).
pub fn import_translation(conn: &mut Connection, path: &Path) -> Result<u64, ImportError> {
    conn.execute_batch("CREATE TABLE label(id TEXT PRIMARY KEY, name TEXT NOT NULL, source TEXT NOT NULL);")?;
    let tx = conn.transaction()?;
    let mut n = 0u64;
    {
        let mut ins = tx.prepare("INSERT OR REPLACE INTO label VALUES(?1, ?2, ?3)")?;
        let mut col: HashMap<String, usize> = HashMap::new();
        let mut language = String::new();
        for line in BufReader::with_capacity(1 << 20, File::open(path)?).lines() {
            let line = line?;
            let f: Vec<&str> = line.split('\t').collect();
            if col.is_empty() {
                col = f.iter().enumerate().map(|(i, k)| (k.trim().to_string(), i)).collect();
                if ["subject_id", "predicate_id", "source_value", "translation_value", "translation_status"].iter().any(|k| !col.contains_key(*k)) {
                    return Err(ImportError::Format("HPO translation"));
                }
                continue;
            }
            let get = |k: &str| col.get(k).and_then(|&i| f.get(i)).map(|s| s.trim()).unwrap_or("");
            if get("predicate_id") != "rdfs:label" || get("translation_status") != "OFFICIAL" {
                continue;
            }
            let (id, name) = (get("subject_id"), get("translation_value"));
            if id.starts_with("HP:") && !name.is_empty() {
                ins.execute(params![id, name, get("source_value")])?;
                n += 1;
                if language.is_empty() {
                    language = get("translation_language").to_string();
                }
            }
        }
        if col.is_empty() {
            return Err(ImportError::Format("HPO translation"));
        }
        tx.execute("INSERT INTO meta VALUES('language', ?1)", params![language])?;
    }
    tx.commit()?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use crate::store::Store;

    const OBO: &str = "format-version: 1.2\ndata-version: hp/releases/2099-01-01\n\n\
[Term]\nid: HP:0000001\nname: All\n\n\
[Term]\nid: HP:0000118\nname: Phenotypic abnormality\nis_a: HP:0000001 ! All\n\n\
[Term]\nid: HP:0000707\nname: Abnormality of the nervous system\nis_a: HP:0000118 ! Phenotypic abnormality\n\n\
[Term]\nid: HP:0002086\nname: Abnormality of the respiratory system\nis_a: HP:0000118 ! Phenotypic abnormality\n\n\
[Term]\nid: HP:0001250\nname: Seizure\nalt_id: HP:0001275\nis_a: HP:0000707 ! Abnormality of the nervous system\n\n\
[Term]\nid: HP:0006528\nname: Chronic lung disease\nis_a: HP:0002086 ! Abnormality of the respiratory system\n\n\
[Term]\nid: HP:0012823\nname: Clinical modifier\nis_a: HP:0000001 ! All\n\n\
[Term]\nid: HP:0031797\nname: Clinical course\nis_a: HP:0012823 ! Clinical modifier\n\n\
[Term]\nid: HP:0003674\nname: Onset\nis_a: HP:0031797 ! Clinical course\n\n\
[Term]\nid: HP:0003577\nname: Congenital onset\nis_a: HP:0003674 ! Onset\n\n\
[Term]\nid: HP:0040281\nname: Very frequent\n\n\
[Term]\nid: HP:0000002\nname: obsolete thing\nis_obsolete: true\n\n\
[Typedef]\nid: part_of\nname: part of\n";

    const HPOA: &str = "#description: \"HPO annotations\"\n#version: 2099-01-02\n\
database_id\tdisease_name\tqualifier\thpo_id\treference\tevidence\tonset\tfrequency\tsex\tmodifier\taspect\tbiocuration\n\
OMIM:219700\tCystic fibrosis\t\tHP:0006528\tPMID:1\tPCS\t\t12/13\t\t\tP\tHPO:x\n\
OMIM:219700\tCystic fibrosis\t\tHP:0001275\tOMIM:219700\tTAS\tHP:0003577\tHP:0040281\t\t\tP\tHPO:x\n\
OMIM:219700\tCystic fibrosis\tNOT\tHP:0001250\tPMID:2\tPCS\t\t\t\t\tP\tHPO:x\n\
OMIM:219700\tCystic fibrosis\t\tHP:0003577\tOMIM:219700\tIEA\t\t\tMALE\t\tC\tHPO:x\n\
OMIM:219700\tCystic fibrosis\t\tHP:0000006\tOMIM:219700\tIEA\t\t\t\t\tI\tHPO:x\n\
ORPHA:586\tCystic fibrosis\t\tHP:0006528\tORPHA:586\tTAS\t\t45%\t\t\tP\tORPHA:orphadata\n";

    const G2P: &str = "ncbi_gene_id\tgene_symbol\thpo_id\thpo_name\tfrequency\tdisease_id\n\
1080\tCFTR\tHP:0006528\tChronic lung disease\t12/13\tOMIM:219700\n\
1080\tCFTR\tHP:0001250\tSeizure\t-\tOMIM:219700\n\
1080\tCFTR\tHP:0006528\tChronic lung disease\t-\tORPHA:586\n";

    const ES: &str = "source_language\ttranslation_language\tsubject_id\tsource_value\tpredicate_id\ttranslation_value\ttranslation_status\n\
en\tes\tHP:0001250\tSeizure\trdfs:label\tConvulsión\tOFFICIAL\n\
en\tes\tHP:0006528\tChronic lung disease\trdfs:label\tEnfermedad pulmonar crónica\tCANDIDATE\n\
en\tes\tHP:0000707\tAbnormality of nervous system\trdfs:label\tAnomalía del sistema nervioso\tOFFICIAL\n\
en\tes\tHP:0001250\tSeizure\tIAO:0000115\tUna definición\tOFFICIAL\n";

    /// With the real files: `DNA_HPO_DIR=<folder with phenotype.hpoa, genes_to_phenotype.txt,
    /// hp.obo, hp-es.babelon.tsv and ghr-summaries.xml> cargo test -p dna-db real_files -- --ignored`.
    #[test]
    #[ignore]
    fn real_files() {
        let real = std::path::PathBuf::from(std::env::var("DNA_HPO_DIR").expect("DNA_HPO_DIR"));
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        // Copies: the import deletes the files it has read.
        let src_dir = dir.path().join("copies");
        std::fs::create_dir(&src_dir).unwrap();
        for f in ["phenotype.hpoa", "genes_to_phenotype.txt", "hp.obo", "hp-es.babelon.tsv", "ghr-summaries.xml"] {
            std::fs::copy(real.join(f), src_dir.join(f)).unwrap();
        }
        let t = std::time::Instant::now();
        let parts: Vec<_> = ["phenotype.hpoa", "genes_to_phenotype.txt", "hp.obo"].iter().map(|f| src_dir.join(f)).collect();
        let info = crate::import::import(&store, crate::catalog::source("hpo").unwrap(), &parts, "x", &mut |_| {}, &|| false).unwrap();
        let c = store.open("hpo").unwrap().unwrap();
        let n = |q: &str| -> i64 { c.query_row(q, [], |r| r.get(0)).unwrap() };
        eprintln!(
            "hpo: {} annotations, {} diseases, {} terms, {} gene-disease, {:?}, {} KB",
            info.rows,
            n("SELECT count(*) FROM disease"),
            n("SELECT count(*) FROM term"),
            n("SELECT count(*) FROM gene_disease"),
            t.elapsed(),
            std::fs::metadata(store.data_path("hpo")).unwrap().len() / 1024
        );
        assert!(info.rows > 200_000 && n("SELECT count(*) FROM gene_disease WHERE gene='CFTR'") > 0);
        assert_eq!(n("SELECT count(*) FROM term WHERE id='HP:0001250' AND system='HP:0000707'"), 1);
        let t = std::time::Instant::now();
        let info = crate::import::import(&store, crate::catalog::source("hpo_es").unwrap(), &[src_dir.join("hp-es.babelon.tsv")], "x", &mut |_| {}, &|| false).unwrap();
        eprintln!("hpo_es: {} names, {:?}, {} KB", info.rows, t.elapsed(), std::fs::metadata(store.data_path("hpo_es")).unwrap().len() / 1024);
        assert!(info.rows > 15_000);
        let t = std::time::Instant::now();
        let info = crate::import::import(&store, crate::catalog::source("medlineplus_genetics").unwrap(), &[src_dir.join("ghr-summaries.xml")], "x", &mut |_| {}, &|| false).unwrap();
        let c = store.open("medlineplus_genetics").unwrap().unwrap();
        let n = |q: &str| -> i64 { c.query_row(q, [], |r| r.get(0)).unwrap() };
        eprintln!(
            "medlineplus: {} summaries ({} conditions, {} genes), version {}, {:?}, {} KB",
            info.rows,
            n("SELECT count(*) FROM condition"),
            n("SELECT count(*) FROM gene"),
            info.version,
            t.elapsed(),
            std::fs::metadata(store.data_path("medlineplus_genetics")).unwrap().len() / 1024
        );
        assert!(n("SELECT count(*) FROM condition_ref WHERE ref='OMIM:219700'") > 0);
        assert!(n("SELECT count(*) FROM gene WHERE symbol='CFTR' AND length(function) > 200") == 1);
        let text = std::fs::read_to_string(real.join("ghr-summaries.xml")).unwrap();
        assert_eq!(crate::download::newest_xml_date(&text, "published").as_deref(), Some(info.version.as_str()));
    }

    #[test]
    fn imports_hpo_and_a_translation() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        // Any order: each file is recognised by its content.
        let files: Vec<std::path::PathBuf> = [("g2p.txt", G2P), ("hp.obo", OBO), ("phenotype.hpoa", HPOA)]
            .iter()
            .map(|(n, t)| {
                let p = dir.path().join(n);
                std::fs::write(&p, t).unwrap();
                p
            })
            .collect();
        let src = crate::catalog::source("hpo").unwrap();
        let info = crate::import::import(&store, src, &files, "2099-01-02", &mut |_| {}, &|| false).unwrap();
        // Five symptom or course rows: the inheritance row (aspect I) is left out.
        assert_eq!(info.rows, 5);
        let c = store.open("hpo").unwrap().unwrap();
        let sys = |id: &str| -> Option<String> { c.query_row("SELECT system FROM term WHERE id=?1", [id], |r| r.get(0)).unwrap() };
        assert_eq!(sys("HP:0001250").as_deref(), Some("HP:0000707"));
        assert_eq!(sys("HP:0000707").as_deref(), Some("HP:0000707"));
        assert_eq!(sys("HP:0003577").as_deref(), Some("HP:0031797"));
        assert_eq!(sys("HP:0040281"), None);
        let obsolete: i64 = c.query_row("SELECT count(*) FROM term WHERE id='HP:0000002'", [], |r| r.get(0)).unwrap();
        assert_eq!(obsolete, 0);
        // The old id of a term becomes the current one; NOT is kept as such.
        let (negated, onset, freq): (bool, Option<String>, Option<String>) = c
            .query_row("SELECT negated, onset, frequency FROM annotation WHERE disease='OMIM:219700' AND term='HP:0001250' AND evidence='TAS'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!((negated, onset.as_deref(), freq.as_deref()), (false, Some("HP:0003577"), Some("HP:0040281")));
        let not: bool = c.query_row("SELECT negated FROM annotation WHERE evidence='PCS' AND term='HP:0001250'", [], |r| r.get(0)).unwrap();
        assert!(not);
        let sex: String = c.query_row("SELECT sex FROM annotation WHERE aspect='C'", [], |r| r.get(0)).unwrap();
        assert_eq!(sex, "male");
        let genes: i64 = c.query_row("SELECT count(*) FROM gene_disease WHERE gene='CFTR'", [], |r| r.get(0)).unwrap();
        assert_eq!(genes, 2);
        let v: String = c.query_row("SELECT value FROM meta WHERE key='ontology_version'", [], |r| r.get(0)).unwrap();
        assert_eq!(v, "2099-01-01");
        // A missing part is not an HPO release.
        assert!(crate::import::import(&store, src, &files[..2], "x", &mut |_| {}, &|| false).is_err());

        let p = dir.path().join("hp-es.babelon.tsv");
        std::fs::write(&p, ES).unwrap();
        let src = crate::catalog::source("hpo_es").unwrap();
        let info = crate::import::import(&store, src, &[p], "2026-02-16 (b8a74c1)", &mut |_| {}, &|| false).unwrap();
        // Only official names: not the candidate, not the definition.
        assert_eq!(info.rows, 2);
        let c = store.open("hpo_es").unwrap().unwrap();
        let (name, source): (String, String) = c.query_row("SELECT name, source FROM label WHERE id='HP:0001250'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((name.as_str(), source.as_str()), ("Convulsión", "Seizure"));
    }
}
