//! Defences against infections (tab «Defences against infections» of Health): common,
//! well-studied variants of the person that make them more resistant or more vulnerable to
//! particular infections (the genetics of the host, as in any consumer test). A small table made
//! by hand for the program from the cited articles (`data/defences.tsv`, its texts in
//! `data/defences/<language>.tsv`; English when a language has none yet). Each marker is read
//! straight from the genotype, as the classic markers (`crate::classic`).
//!
//! Only effects replicated in several studies are in the table. Left out on purpose:
//! * The region 3p21.31 of COVID-19 and OAS1: already in «Archaic variants» (`crate::archaic`).
//! * G6PD (malaria) and the ABO blood group: already among the classics of «Clinical
//!   variants» (`crate::classic`).
//! * APOL1 G1 and G2 (African trypanosomiasis): the protection rests on one case-control study
//!   (Cooper et al. 2017, eLife) and goes in opposite ways for the two parasites; the kidney risk
//!   is already in ClinVar.
//! * IFITM3 rs12252 (severe influenza): the studies do not agree.
//!
//! Level: no database classifies these effects. Where ClinVar has an entry for the variant that
//! is about the same effect (`clinvar_level` in the table), its review stars give the level, as
//! in the classics (`disease_refs::stars_level`); otherwise there is none («Unrated»). The
//! reading of the file can only lower it: a position deduced by imputation (Unreliable), the other
//! strand, a tag SNP, a reference taken from a gVCF block. Without a database level, only the
//! imputation lowers it (the rule of the archaic variants).

use crate::classic::Reliability;
use crate::disease_refs::stars_level;
use crate::findings::{dosage, named_line_is_here, ToDbBuild};
use dna_core::{Allele, Build, Chrom, Genome, Variant};
use serde::Serialize;

const TABLE: &str = include_str!("../data/defences.tsv");
const EN: &str = include_str!("../data/defences/en.tsv");
const ES: &str = include_str!("../data/defences/es.tsv");

/// Bases around the position of the 32-base deletion of CCR5 where a VCF may place it (the
/// deleted sequence can be written at several places, because it begins and ends with ACA).
const DELETION_WINDOW: u32 = 6;
/// Length of the deletion of CCR5.
const DELETION_LEN: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// A single base: the allele counted is `alt`.
    Snv,
    /// The 32-base deletion of CCR5: the allele counted is the deletion (`D` in chips).
    Deletion,
}

#[derive(Clone, Debug)]
struct Def {
    id: String,
    genes: Vec<String>,
    rsid: u32,
    chrom: u8,
    pos37: u32,
    pos38: u32,
    reference: String,
    alt: String,
    kind: Kind,
    /// The marker is a tag SNP of the variant that has the effect (it can fail in some peoples).
    tag: bool,
    /// ClinVar's entry for the rsid is about this same effect: its stars give the level.
    clinvar_level: bool,
    references: Vec<(String, String)>,
}

fn refs(s: &str) -> Vec<(String, String)> {
    s.split(';').filter_map(|r| r.split_once('|').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
}

fn table() -> &'static [Def] {
    static T: std::sync::OnceLock<Vec<Def>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        TABLE
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|line| {
                let c: Vec<&str> = line.split('\t').collect();
                if c.len() < 12 {
                    return None;
                }
                Some(Def {
                    id: c[0].into(),
                    genes: c[1].split(';').map(String::from).collect(),
                    rsid: c[2].parse().ok()?,
                    chrom: c[3].parse().ok()?,
                    pos37: c[4].parse().ok()?,
                    pos38: c[5].parse().ok()?,
                    reference: c[6].into(),
                    alt: c[7].into(),
                    kind: if c[8] == "deletion" { Kind::Deletion } else { Kind::Snv },
                    tag: c[9] == "yes",
                    clinvar_level: c[10] == "yes",
                    references: refs(c[11]),
                })
            })
            .collect()
    })
}

/// The texts of a variant in a language: title, what it does, none, one, two copies, trade-off,
/// population, infections, note on the level; and whether they are the English ones. Also used
/// to show a saved result in another language without analysing it again.
pub fn texts(lang: &str, id: &str) -> ([String; 9], bool) {
    let (text, untranslated) = texts_of(lang);
    for line in text.lines() {
        let c: Vec<&str> = line.split('\t').collect();
        if c.first() == Some(&id) && c.len() >= 10 {
            return (std::array::from_fn(|i| c[i + 1].to_string()), untranslated);
        }
    }
    (Default::default(), untranslated)
}

/// The text table of a language, and whether it is the English one.
fn texts_of(lang: &str) -> (&'static str, bool) {
    match lang.split('-').next().unwrap_or("en") {
        "es" => (ES, false),
        "pt" => (include_str!("../data/defences/pt.tsv"), false),
        "fr" => (include_str!("../data/defences/fr.tsv"), false),
        "de" => (include_str!("../data/defences/de.tsv"), false),
        "it" => (include_str!("../data/defences/it.tsv"), false),
        "nl" => (include_str!("../data/defences/nl.tsv"), false),
        "pl" => (include_str!("../data/defences/pl.tsv"), false),
        "ru" => (include_str!("../data/defences/ru.tsv"), false),
        "uk" => (include_str!("../data/defences/uk.tsv"), false),
        "ja" => (include_str!("../data/defences/ja.tsv"), false),
        "ko" => (include_str!("../data/defences/ko.tsv"), false),
        "th" => (include_str!("../data/defences/th.tsv"), false),
        "hi" => (include_str!("../data/defences/hi.tsv"), false),
        "nb" => (include_str!("../data/defences/nb.tsv"), false),
        "sv" => (include_str!("../data/defences/sv.tsv"), false),
        "da" => (include_str!("../data/defences/da.tsv"), false),
        "fi" => (include_str!("../data/defences/fi.tsv"), false),
        "cs" => (include_str!("../data/defences/cs.tsv"), false),
        "hu" => (include_str!("../data/defences/hu.tsv"), false),
        "tr" => (include_str!("../data/defences/tr.tsv"), false),
        "vi" => (include_str!("../data/defences/vi.tsv"), false),
        "id" => (include_str!("../data/defences/id.tsv"), false),
        "ar" => (include_str!("../data/defences/ar.tsv"), false),
        "he" => (include_str!("../data/defences/he.tsv"), false),
        "zh" | "zh-CN" => (include_str!("../data/defences/zh-CN.tsv"), false),
        "en" => (EN, false),
        _ => (EN, true),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DefenceReference {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DefenceVariant {
    pub id: String,
    pub genes: Vec<String>,
    /// ClinVar's level when it is about this effect, lowered by the reading of the file; `None`
    /// when no database classifies it (Poco fiable if deduced by imputation).
    pub reliability: Option<Reliability>,
    /// The level of ClinVar, only when the reading of the file lowered it.
    pub source_level: Option<Reliability>,
    /// Codes of `defences.reason.*`: what to keep in mind about how the file was read.
    pub reasons: Vec<String>,
    pub title: String,
    pub what: String,
    pub none: String,
    pub one: String,
    pub two: String,
    pub tradeoff: String,
    pub population: String,
    pub infections: String,
    /// Why ClinVar's level fits only partly (empty when it fits, or when there is none).
    pub level_note: String,
    /// The texts are the English ones: this language has no table yet.
    pub untranslated: bool,
    pub rsid: u32,
    pub chrom: u8,
    pub pos: u32,
    /// What the position changes: `G>A`, or `del32` for the deletion of CCR5.
    pub change: String,
    /// The allele whose copies are counted.
    pub allele: String,
    /// The line of the file about this variant, as written (`AG`, `DI`); `None` = not in the file.
    pub genotype: Option<String>,
    /// Copies of the allele; `None` = not read: absent from the file, or the file gives something
    /// that cannot be the variant's alleles.
    pub copies: Option<u8>,
    pub imputed: bool,
    /// ClinVar's review stars of the variant, when ClinVar gives the level.
    pub stars: Option<u8>,
    pub clinvar_id: Option<i64>,
    pub references: Vec<DefenceReference>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DefencesSection {
    /// Every variant of the table, read or not.
    pub variants: Vec<DefenceVariant>,
}

/// What the file says of a marker.
struct Read {
    genotype: Option<String>,
    copies: Option<u8>,
    imputed: bool,
    /// Only fits on the other strand.
    flipped: bool,
    /// Not listed in a gVCF block or a whole genome: taken as the reference.
    assumed: bool,
}

fn palindromic(d: &Def) -> bool {
    d.kind == Kind::Snv && Allele::from_seq(&d.reference).complement().as_ref() == Some(&Allele::from_seq(&d.alt))
}

/// The lines of the file about a marker: the one it names with the marker's rsid, when it is at
/// the marker's position (the rule of Health, `named_line_is_here`), then those at its position
/// (`extra` bases around it, for the deletion).
fn lines<'a>(g: &'a Genome, d: &Def, to37: Option<&ToDbBuild>, extra: u32) -> Vec<&'a Variant> {
    let Some(chrom) = Chrom::autosome(d.chrom) else { return vec![] };
    let (db_build, db_pos) = if g.build == Build::GRCh38 { (Build::GRCh38, d.pos38) } else { (Build::GRCh37, d.pos37) };
    let named = g.by_rsid(d.rsid).filter(|v| v.genotype.is_called() && named_line_is_here(g, v, chrom, db_pos, db_build, to37));
    let mut out: Vec<&Variant> = named.into_iter().collect();
    let pos = match g.build {
        Build::GRCh37 => Some(d.pos37),
        Build::GRCh38 => Some(d.pos38),
        _ => None,
    };
    if let Some(p) = pos {
        for q in p.saturating_sub(extra)..=p + extra {
            for v in g.at(chrom, q) {
                if v.genotype.is_called() && !out.iter().any(|o| std::ptr::eq(*o, v)) {
                    out.push(v);
                }
            }
        }
    }
    out
}

fn read_snv(g: &Genome, d: &Def, to37: Option<&ToDbBuild>) -> Option<Read> {
    let mut mismatch: Option<&Variant> = None;
    for v in lines(g, d, to37, 0) {
        match dosage(v, &d.reference, &d.alt) {
            Some((n, flipped, false)) => {
                return Some(Read { genotype: Some(v.genotype.display()), copies: Some(n), imputed: v.imputed.is_some(), flipped, assumed: false });
            }
            _ => mismatch = mismatch.or(Some(v)),
        }
    }
    if let Some(v) = mismatch {
        return Some(Read { genotype: Some(v.genotype.display()), copies: None, imputed: v.imputed.is_some(), flipped: false, assumed: false });
    }
    let chrom = Chrom::autosome(d.chrom)?;
    let pos = if g.build == Build::GRCh38 { d.pos38 } else { d.pos37 };
    (g.build != Build::GRCh36 && g.by_rsid(d.rsid).is_none() && g.absent_is_reference(chrom, pos))
        .then_some(Read { genotype: None, copies: Some(0), imputed: false, flipped: false, assumed: true })
}

/// Copies of the deletion of CCR5. A chip calls it `I` (the 32 bases are there) or `D` (they
/// are not); a VCF writes the reference sequence and a shorter one (its place and its length of
/// reference change with the program that wrote it).
fn read_deletion(g: &Genome, d: &Def, to37: Option<&ToDbBuild>) -> Option<Read> {
    let mut unreadable: Option<&Variant> = None;
    for v in lines(g, d, to37, DELETION_WINDOW) {
        let alleles = v.genotype.alleles();
        let copies = if alleles.iter().all(|a| a.is_chip_indel()) {
            Some(alleles.iter().filter(|a| ***a == Allele::Del).count() as u8)
        } else if let Some(reference) = v.reference.as_deref().filter(|r| r.len() > DELETION_LEN) {
            let short = reference.len() - DELETION_LEN;
            let is_short = |a: &Allele| matches!(a, Allele::Seq(s) if s.len() == short) || (short == 1 && a.is_single_base());
            if alleles.iter().all(|a| a.matches_seq(reference) || is_short(a)) {
                Some(alleles.iter().filter(|a| is_short(a)).count() as u8)
            } else {
                // A line of the window that is not this deletion (a change of a base).
                if v.rsid == Some(d.rsid) {
                    unreadable = unreadable.or(Some(v));
                }
                continue;
            }
        } else {
            // A base call under the rsid of the deletion: not an I/D call, it cannot be read.
            if v.rsid == Some(d.rsid) {
                unreadable = unreadable.or(Some(v));
            }
            continue;
        };
        return Some(Read { genotype: Some(v.genotype.display()), copies, imputed: v.imputed.is_some(), flipped: false, assumed: false });
    }
    if let Some(v) = unreadable {
        return Some(Read { genotype: Some(v.genotype.display()), copies: None, imputed: v.imputed.is_some(), flipped: false, assumed: false });
    }
    let chrom = Chrom::autosome(d.chrom)?;
    let pos = if g.build == Build::GRCh38 { d.pos38 } else { d.pos37 };
    // The reference only where nothing at all lists the stretch of the deletion.
    let quiet = (pos.saturating_sub(DELETION_WINDOW)..=pos + DELETION_LEN as u32 + DELETION_WINDOW).all(|q| g.absent_is_reference(chrom, q));
    (matches!(g.build, Build::GRCh37 | Build::GRCh38) && g.by_rsid(d.rsid).is_none() && quiet)
        .then_some(Read { genotype: None, copies: Some(0), imputed: false, flipped: false, assumed: true })
}

/// ClinVar's entry for the rsid: review stars and variation id (the entry of the allele counted
/// first, then the best reviewed).
fn clinvar_entry(conn: &rusqlite::Connection, d: &Def) -> Option<(u8, i64)> {
    let alt = if d.kind == Kind::Snv { d.alt.as_str() } else { "" };
    conn.query_row(
        "SELECT stars, vid FROM variant WHERE rsid = ?1 ORDER BY (alt = ?2) DESC, stars DESC LIMIT 1",
        rusqlite::params![d.rsid, alt],
        |r| Ok((r.get::<_, i64>(0)? as u8, r.get::<_, i64>(1)?)),
    )
    .ok()
}

/// `conn`: the ClinVar of the analysis. `to37`: the file's build to GRCh37, for a file on GRCh36
/// (`ToDbBuild::load`).
pub fn section(g: &Genome, conn: &rusqlite::Connection, to37: Option<&ToDbBuild>, lang: &str) -> DefencesSection {
    let variants = table()
        .iter()
        .map(|d| {
            let read = match d.kind {
                Kind::Snv => read_snv(g, d, to37),
                Kind::Deletion => read_deletion(g, d, to37),
            };
            let entry = clinvar_entry(conn, d);
            let (t, untranslated) = texts(lang, &d.id);
            let [title, what, none, one, two, tradeoff, population, infections, level_note] = t;
            // What the reading of the file is worth, and why.
            let mut reasons: Vec<String> = Vec::new();
            let mut reading = Reliability::Good;
            let mut lower = |level: Reliability, reason: &str| {
                reading = reading.worse(level);
                reasons.push(reason.to_string());
            };
            let imputed = read.as_ref().is_some_and(|r| r.imputed);
            if let Some(r) = &read {
                if r.imputed {
                    lower(Reliability::Poor, "imputed");
                }
                if r.copies.is_none() {
                    lower(Reliability::Poor, if d.kind == Kind::Deletion { "unreadable_indel" } else { "unreadable" });
                }
                if r.flipped {
                    lower(Reliability::Fair, "strand_flipped");
                } else if r.copies.is_some() && !r.assumed && palindromic(d) && g.format.is_chip() {
                    lower(Reliability::Fair, "strand_pair");
                }
                if r.assumed {
                    lower(Reliability::Fair, "assumed_reference");
                }
                if d.tag && r.copies.is_some() {
                    lower(Reliability::Fair, "tag");
                }
            }
            let source = (d.clinvar_level && read.is_some()).then(|| entry.map(|(stars, _)| stars_level(stars))).flatten();
            let reliability = match source {
                Some(s) => Some(s.worse(reading)),
                None => imputed.then_some(Reliability::Poor),
            };
            let source_level = source.filter(|s| Some(*s) != reliability);
            DefenceVariant {
                id: d.id.clone(),
                genes: d.genes.clone(),
                reliability,
                source_level,
                reasons,
                title,
                what,
                none,
                one,
                two,
                tradeoff,
                population,
                infections,
                level_note: if d.clinvar_level { level_note } else { String::new() },
                untranslated,
                rsid: d.rsid,
                chrom: d.chrom,
                pos: if g.build == Build::GRCh38 { d.pos38 } else { d.pos37 },
                change: if d.kind == Kind::Deletion { format!("del{DELETION_LEN}") } else { format!("{}>{}", d.reference, d.alt) },
                allele: if d.kind == Kind::Deletion { "D".into() } else { d.alt.clone() },
                genotype: read.as_ref().and_then(|r| r.genotype.clone()),
                copies: read.as_ref().and_then(|r| r.copies),
                imputed,
                stars: if d.clinvar_level { entry.map(|(s, _)| s) } else { None },
                clinvar_id: entry.map(|(_, v)| v),
                references: d.references.iter().map(|(label, doi)| DefenceReference { label: label.clone(), url: format!("https://doi.org/{doi}") }).collect(),
            }
        })
        .collect();
    DefencesSection { variants }
}

/// Every id of the table, for the tests.
#[cfg(test)]
pub(crate) fn ids() -> Vec<&'static str> {
    table().iter().map(|d| d.id.as_str()).collect()
}

#[cfg(test)]
mod table_tests {
    use super::*;

    #[test]
    fn table_is_complete_in_every_language() {
        let t = table();
        assert_eq!(t.len(), TABLE.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).count());
        let mut ids: Vec<&str> = t.iter().map(|d| d.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), t.len());
        for d in t {
            assert!(d.rsid > 0 && (1..=22).contains(&d.chrom) && d.pos37 > 0 && d.pos38 > 0, "{}", d.id);
            assert!(!d.genes.is_empty() && !d.references.is_empty(), "{}", d.id);
            for (label, doi) in &d.references {
                assert!(doi.starts_with("10.") && label.is_ascii(), "{} {label} {doi}", d.id);
            }
            for &lang in dna_core::LANGUAGES {
                let (t, untranslated) = texts(lang, &d.id);
                assert!(!untranslated && t[..8].iter().all(|x| !x.is_empty()), "{} {lang}", d.id);
                // The note on the level only where ClinVar gives it, and always there when ClinVar
                // is about something else than the effect (said in the table: see the id).
                assert!(d.clinvar_level || t[8].is_empty(), "{} {lang}", d.id);
            }
        }
        assert!(!texts("fr", "fut2_nonsecretor").1 && !texts("zh-CN", "fut2_nonsecretor").1);
        assert!(texts("ca", "fut2_nonsecretor").1);
        // Every text line belongs to a variant.
        for &lang in dna_core::LANGUAGES {
            for line in texts_of(lang).0.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
                let id = line.split('\t').next().unwrap();
                assert!(super::ids().contains(&id), "{id}");
            }
        }
    }
}
