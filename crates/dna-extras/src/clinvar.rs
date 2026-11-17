//! What changed for you with the last ClinVar update: your variants (the ones the Health
//! section shows) whose classification or review is different from the previous version,
//! the ones that are new and the ones that left (now benign, uncertain or withdrawn).
//! The previous version is the file `dna_db::clinvar_history` keeps when ClinVar is
//! updated; both versions are matched against your file exactly as Health does.

use dna_core::{Build, Genome};
use dna_db::Store;
use dna_health::classic::Reliability;
use dna_health::findings::{self, Category, ClinVarRow, Finding, Inheritance, MatchOptions, Reason, Zygosity};
use dna_health::names::{ConditionName, Namer};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    /// Now a more serious classification (e.g. likely pathogenic → pathogenic).
    MoreSerious,
    /// Now a less serious one, still in the database (e.g. pathogenic → risk factor).
    LessSerious,
    /// Another wording of the same level.
    Reclassified,
    /// Same classification, different review (stars).
    Review,
    /// Was not among the relevant classifications before.
    New,
    /// Left the relevant classifications: now benign, uncertain or withdrawn.
    Left,
}

/// A classification outside the database (it keeps only the clinically relevant ones).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outside {
    Benign,
    LikelyBenign,
    BenignLikelyBenign,
    Uncertain,
    Other,
    /// No longer in ClinVar.
    Withdrawn,
}

#[derive(Clone, Debug, Serialize)]
pub struct Class {
    pub category: Category,
    pub stars: u8,
}

#[derive(Clone, Debug, Serialize)]
pub struct Change {
    pub variation_id: Option<i64>,
    pub rsid: Option<i64>,
    pub chrom: String,
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub genes: Vec<String>,
    pub conditions: Vec<ConditionName>,
    pub genotype: String,
    pub zygosity: Zygosity,
    pub imputed: Option<f32>,
    pub kind: ChangeKind,
    pub before: Option<Class>,
    pub after: Option<Class>,
    pub outside: Option<Outside>,
    pub outside_stars: Option<u8>,
    pub reliability: Reliability,
    pub reasons: Vec<Reason>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ClinvarChanges {
    /// A previous version is kept (there has been at least one update).
    pub available: bool,
    pub source: String,
    pub previous_version: String,
    pub current_version: String,
    /// Your variants in each version.
    pub before_count: u64,
    pub after_count: u64,
    pub changes: Vec<Change>,
}

fn pick(store: &Store, build: Build) -> Option<(&'static str, Build)> {
    let order: [(&str, Build); 2] = if build == Build::GRCh38 {
        [("clinvar_grch38", Build::GRCh38), ("clinvar_grch37", Build::GRCh37)]
    } else {
        [("clinvar_grch37", Build::GRCh37), ("clinvar_grch38", Build::GRCh38)]
    };
    order.into_iter().find(|(id, _)| store.is_current(id))
}

fn rows(c: &Connection, previous: bool) -> rusqlite::Result<Vec<ClinVarRow>> {
    let sql = if previous {
        "SELECT v.chrom, v.pos, v.ref, v.alt, v.rsid, v.vid, v.sig, v.stars, c.conditions, c.condition_ids, v.genes, v.af
         FROM variant v LEFT JOIN cond c ON c.id = v.cond"
    } else {
        "SELECT chrom, pos, ref, alt, rsid, vid, sig, stars, conditions, condition_ids, genes, af FROM variant"
    };
    let mut st = c.prepare(sql)?;
    let out = st
        .query_map([], |r| {
            Ok(ClinVarRow {
                chrom: r.get(0)?,
                pos: r.get(1)?,
                reference: r.get(2)?,
                alternate: r.get(3)?,
                rsid: r.get(4)?,
                vid: r.get(5)?,
                sig: r.get(6)?,
                stars: r.get::<_, i64>(7)? as u8,
                review: String::new(),
                conditions: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                condition_ids: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                genes: r.get::<_, Option<String>>(10)?.unwrap_or_default(),
                consequence: String::new(),
                af: r.get(11)?,
                af_source: None,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(out)
}

/// Same frequencies as Health (gnomAD, then 1000 Genomes), so the reliability matches.
fn better_frequencies(store: &Store, a: &mut [ClinVarRow], b: &mut [ClinVarRow]) {
    let mut wanted: Vec<(u8, u32)> = a.iter().chain(b.iter()).map(|r| (r.chrom, r.pos)).collect();
    wanted.sort();
    wanted.dedup();
    let f = dna_health::extra::frequencies(store, &wanted);
    if f.map.is_empty() {
        return;
    }
    for r in a.iter_mut().chain(b.iter_mut()) {
        if let Some((x, src)) = f.get(r.chrom, r.pos, &r.alternate) {
            r.af = Some(x as f64);
            r.af_source = Some(src);
        }
    }
}

fn matched(g: &Genome, rows: Vec<ClinVarRow>, namer: &Namer, db_build: Build) -> Vec<Finding> {
    let inh = Inheritance { by_gene: HashMap::new(), curations: HashMap::new() };
    let acmg = HashSet::new();
    let skip = HashSet::new();
    // Health (everything but drug responses) and Medicines (drug responses) together.
    let mut out = Vec::new();
    let rows: Vec<ClinVarRow> = rows;
    let (drug, rest): (Vec<ClinVarRow>, Vec<ClinVarRow>) = rows.into_iter().partition(|r| Category::from_clinvar(&r.sig) == Category::DrugResponse);
    for (list, drugs) in [(rest, false), (drug, true)] {
        let opt = MatchOptions { drugs, db_build, acmg: &acmg, skip_rsids: &skip };
        out.extend(findings::match_rows(g, list.into_iter(), &inh, namer, &opt).0);
    }
    out
}

fn key(f: &Finding) -> (i64, String, u32, String) {
    match f.variation_id {
        Some(v) => (v, String::new(), 0, String::new()),
        None => (-1, f.chrom.clone(), f.pos, f.alternate.clone()),
    }
}

fn rank(c: Category) -> u8 {
    match c {
        Category::Pathogenic => 0,
        Category::LikelyPathogenic => 1,
        Category::Conflicting => 2,
        Category::RiskFactor => 3,
        _ => 4,
    }
}

fn outside(sig: &str) -> Outside {
    let s = sig.to_ascii_lowercase();
    if s.starts_with("benign/likely benign") {
        Outside::BenignLikelyBenign
    } else if s.starts_with("likely benign") {
        Outside::LikelyBenign
    } else if s.starts_with("benign") {
        Outside::Benign
    } else if s.starts_with("uncertain") {
        Outside::Uncertain
    } else {
        Outside::Other
    }
}

pub fn changes(g: &Genome, store: &Store, lang: &str) -> rusqlite::Result<ClinvarChanges> {
    let Some((id, db_build)) = pick(store, g.build) else { return Ok(ClinvarChanges::default()) };
    let prev_path = dna_db::clinvar_history::previous_path(store, id);
    let current_version = store.installed(id).map(|i| i.version).unwrap_or_default();
    let mut out = ClinvarChanges { source: id.to_string(), current_version, ..Default::default() };
    if !prev_path.exists() {
        return Ok(out);
    }
    let Some(cur) = store.open(id)? else { return Ok(out) };
    let prev = Connection::open_with_flags(&prev_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    out.previous_version = dna_db::clinvar_history::versions(&prev).0;
    out.available = true;
    let mut new_rows = rows(&cur, false)?;
    let mut old_rows = rows(&prev, true)?;
    if db_build == Build::GRCh37 {
        better_frequencies(store, &mut new_rows, &mut old_rows);
    }
    let gone: HashMap<i64, (String, u8)> = {
        let mut st = prev.prepare("SELECT vid, sig, stars FROM gone")?;
        st.query_map([], |r| Ok((r.get::<_, i64>(0)?, (r.get::<_, String>(1)?, r.get::<_, i64>(2)? as u8))))?.collect::<Result<_, _>>()?
    };
    let orpha_id = format!("orphanet_{lang}");
    let namer = Namer::new(lang, if dna_db::catalog::source(&orpha_id).is_some() { store.open(&orpha_id)? } else { None });
    let after = matched(g, new_rows, &namer, db_build);
    let before = matched(g, old_rows, &namer, db_build);
    out.before_count = before.len() as u64;
    out.after_count = after.len() as u64;
    let old: HashMap<_, &Finding> = before.iter().map(|f| (key(f), f)).collect();
    let new_keys: HashSet<_> = after.iter().map(key).collect();
    let class = |f: &Finding| Class { category: f.category, stars: f.stars };
    let base = |f: &Finding, kind: ChangeKind| Change {
        variation_id: f.variation_id,
        rsid: f.rsid,
        chrom: f.chrom.clone(),
        pos: f.pos,
        reference: f.reference.clone(),
        alternate: f.alternate.clone(),
        genes: f.genes.clone(),
        conditions: f.conditions.clone(),
        genotype: f.genotype.clone(),
        zygosity: f.zygosity,
        imputed: f.imputed,
        kind,
        before: None,
        after: None,
        outside: None,
        outside_stars: None,
        reliability: f.reliability,
        reasons: f.reasons.clone(),
    };
    for f in &after {
        match old.get(&key(f)) {
            None => out.changes.push(Change { after: Some(class(f)), ..base(f, ChangeKind::New) }),
            Some(o) => {
                let kind = if o.significance == f.significance && o.stars == f.stars {
                    continue;
                } else if rank(f.category) < rank(o.category) {
                    ChangeKind::MoreSerious
                } else if rank(f.category) > rank(o.category) {
                    ChangeKind::LessSerious
                } else if o.significance != f.significance {
                    ChangeKind::Reclassified
                } else {
                    ChangeKind::Review
                };
                out.changes.push(Change { before: Some(class(o)), after: Some(class(f)), ..base(f, kind) });
            }
        }
    }
    for o in &before {
        if new_keys.contains(&key(o)) {
            continue;
        }
        let (outside_class, stars) = match o.variation_id.and_then(|v| gone.get(&v)) {
            Some((sig, stars)) => (outside(sig), Some(*stars)),
            None => (Outside::Withdrawn, None),
        };
        let reliability = if o.imputed.is_some() {
            Reliability::Poor
        } else {
            match stars {
                Some(s) if s >= 2 => Reliability::Good,
                Some(1) => Reliability::Fair,
                None => Reliability::Fair,
                _ => Reliability::Poor,
            }
        };
        out.changes.push(Change {
            before: Some(class(o)),
            outside: Some(outside_class),
            outside_stars: stars,
            reliability,
            reasons: if o.imputed.is_some() { vec![Reason::Imputed] } else { vec![] },
            ..base(o, ChangeKind::Left)
        });
    }
    let extra = crate::names::Extra::new(lang);
    for c in &mut out.changes {
        extra.complete(&mut c.conditions);
    }
    out.changes.sort_by_key(|c| {
        let order = match c.kind {
            ChangeKind::MoreSerious => 0,
            ChangeKind::New => 1,
            ChangeKind::LessSerious => 2,
            ChangeKind::Left => 3,
            ChangeKind::Reclassified => 4,
            ChangeKind::Review => 5,
        };
        (order, c.genes.first().cloned().unwrap_or_default())
    });
    Ok(out)
}
