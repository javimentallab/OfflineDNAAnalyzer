//! Traits → Mind and behaviour: the single variants the GWAS Catalog associates with four of
//! the Big Five personality traits (extraversion, openness, agreeableness, conscientiousness),
//! with your genotype at each. Neuroticism has a polygenic score in the same tab; the PGS
//! Catalog has none for these four (checked by the author, 2-dic).
//!
//! The catalogue does not rate how far these associations can be trusted, so the results carry
//! no level ("Unrated"): levels come only from the databases (decided by the author).
//!
//! Strand: the catalogue gives only the associated allele. With 1000 Genomes installed the
//! site's two alleles say whether the study and the file use the same strand; A/T and C/G
//! sites cannot tell and are marked (`Strand::Ambiguous`), as are the variants that could not
//! be checked without that database (`Strand::Unchecked`).

use dna_core::code::complement;
use dna_core::{Build, Chrom, Genome};
use dna_db::Store;
use serde::Serialize;
use std::collections::BTreeMap;

/// The four traits, in the order of the tab (ids of the texts `big_five.trait.<key>`).
pub const TRAITS: [&str; 4] = ["extraversion", "openness", "agreeableness", "conscientiousness"];

/// Ontology terms of the catalogue for each trait (EFO; checked on the 2026-11-19 release).
/// A row is used only when every term it maps to is of the same trait: the rows of a
/// combined analysis ("response to SSRIs or openness") are left out.
const TERMS: &[(&str, &str)] = &[
    ("EFO_0004317", "extraversion"),
    ("EFO_0007913", "extraversion"),
    ("EFO_0007914", "openness"),
    ("EFO_0007915", "agreeableness"),
    ("EFO_0007912", "conscientiousness"),
];

/// Studies mapped to one of those terms that do not measure the trait: Heilbronner et al. 2021
/// measured Type A behaviour, which the catalogue maps to "extraversion measurement".
const LEFT_OUT: &[&str] = &["GCST90013454"];

/// Journal of the publications with associations of these terms (the catalogue's download has
/// no journal column). Others are shown without it.
fn journal(pubmed: Option<i64>) -> Option<&'static str> {
    match pubmed? {
        27918536 => Some("Nature Genetics"),
        21173776 => Some("Molecular Psychiatry"),
        _ => None,
    }
}

fn trait_of(term: &str) -> Option<&'static str> {
    TERMS.iter().find(|(t, _)| *t == term).map(|(_, k)| *k)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Strand {
    /// The site's alleles (1000 Genomes) fit the study's allele and the file.
    Checked,
    /// A/T or C/G site: the other strand gives the same letters, so a study on the other strand
    /// would mean the opposite count.
    Ambiguous,
    /// Not checked (1000 Genomes not installed, or the site not in it).
    Unchecked,
}

#[derive(Clone, Debug, Serialize)]
pub struct Study {
    pub pubmed: Option<i64>,
    pub author: String,
    pub year: Option<i64>,
    pub accession: String,
    pub journal: Option<&'static str>,
    /// People in the discovery sample.
    pub n: Option<i64>,
    /// `eur`, `eas`, `afr`, `amr`, `sas`.
    pub ancestry: Vec<String>,
    /// The allele the study reports, on the file's strand, and your copies of it.
    pub allele: Option<String>,
    pub copies: Option<u8>,
    /// p-value as −log10(p).
    pub mlog: f64,
    /// +1: each copy of the allele goes with more of the trait; −1 with less; None: not said.
    pub direction: Option<i8>,
    /// The effect per copy as the study gives it (a beta, with the sign of `direction`).
    pub effect: Option<f64>,
    /// `sd` (standard deviations of the trait) or `unit` (points of the study's scale).
    pub unit: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Variant {
    pub rsid: i64,
    pub genes: Vec<String>,
    pub genotype: String,
    /// The associated allele of the most significant study, on the file's strand.
    pub allele: String,
    pub copies: u8,
    pub strand: Strand,
    pub imputed: bool,
    /// One per publication and allele, most significant first.
    pub studies: Vec<Study>,
    /// GRCh37 position, to check the strand with 1000 Genomes.
    #[serde(skip)]
    pub(crate) site37: Option<(u8, u32)>,
}

/// A catalogue variant the file does not read.
#[derive(Clone, Debug, Serialize)]
pub struct Unread {
    pub rsid: i64,
    pub genes: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BigFiveTrait {
    pub key: &'static str,
    /// Distinct variants of the trait in the catalogue.
    pub catalogue: u32,
    /// Those the file reads, most significant first.
    pub variants: Vec<Variant>,
    pub unread: Vec<Unread>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PersonalityReport {
    pub installed: bool,
    /// The four traits, in `TRAITS` order (also those without variants).
    pub traits: Vec<BigFiveTrait>,
}

struct Row {
    rsid: i64,
    chrom: String,
    pos: Option<u32>,
    allele: Option<String>,
    mlog: f64,
    effect: Option<f64>,
    ci: String,
    genes: String,
    pubmed: Option<i64>,
    author: String,
    year: Option<i64>,
    accession: String,
    n: Option<i64>,
    ancestry: String,
}

fn terms_sql() -> String {
    TERMS.iter().map(|(t, _)| format!("'{t}'")).collect::<Vec<_>>().join(",")
}

/// Direction and unit of an effect from the catalogue's "95% CI (TEXT)": "[0.01-0.03] unit increase".
fn direction_unit(ci: &str) -> (Option<i8>, Option<&'static str>) {
    let c = ci.to_ascii_lowercase();
    let dir = if c.contains("increase") {
        Some(1)
    } else if c.contains("decrease") {
        Some(-1)
    } else {
        None
    };
    let unit = if c.contains("s.d.") || c.contains(" sd ") || c.ends_with(" sd") {
        Some("sd")
    } else if c.contains("unit") {
        Some("unit")
    } else {
        None
    };
    (dir, unit)
}

pub fn analyse(g: &Genome, store: &Store) -> rusqlite::Result<PersonalityReport> {
    let Some(conn) = store.open("gwas_catalog")? else { return Ok(PersonalityReport::default()) };
    // GRCh38 -> GRCh37: positions of GRCh37 files, and the 1000 Genomes site of every variant.
    let lift = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok());
    let sql = format!(
        "SELECT rsid, chrom, pos, allele, p, mlog, effect, ci, uris, genes, pubmed, author, year, accession, n, ancestry FROM assoc WHERE rowid IN (SELECT id FROM term WHERE term IN ({}))",
        terms_sql()
    );
    let mut st = conn.prepare(&sql)?;
    let mut rows = st.query([])?;
    // trait -> rsid -> rows
    let mut by_trait: BTreeMap<&'static str, BTreeMap<i64, Vec<Row>>> = BTreeMap::new();
    while let Some(r) = rows.next()? {
        let uris: String = r.get(8)?;
        let keys: Vec<Option<&'static str>> = uris.split(',').map(|u| trait_of(u.trim().rsplit('/').next().unwrap_or(""))).collect();
        let Some(Some(key)) = keys.first().copied() else { continue };
        if keys.iter().any(|k| *k != Some(key)) {
            continue;
        }
        let accession = r.get::<_, Option<String>>(13)?.unwrap_or_default();
        if LEFT_OUT.contains(&accession.as_str()) {
            continue;
        }
        let row = Row {
            rsid: r.get(0)?,
            chrom: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
            pos: r.get::<_, Option<i64>>(2)?.and_then(|p| u32::try_from(p).ok()),
            allele: r.get(3)?,
            mlog: match (r.get::<_, Option<f64>>(4)?, r.get::<_, Option<f64>>(5)?) {
                (_, Some(m)) => m,
                (Some(p), None) if p > 0.0 => -p.log10(),
                _ => 0.0,
            },
            effect: r.get(6)?,
            ci: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
            genes: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
            pubmed: r.get(10)?,
            author: r.get::<_, Option<String>>(11)?.unwrap_or_default(),
            year: r.get(12)?,
            accession,
            n: r.get(14)?,
            ancestry: r.get::<_, Option<String>>(15)?.unwrap_or_default(),
        };
        by_trait.entry(key).or_default().entry(row.rsid).or_default().push(row);
    }
    let mut out = PersonalityReport { installed: true, traits: vec![] };
    for key in TRAITS {
        let variants_rows = by_trait.remove(key).unwrap_or_default();
        let mut t = BigFiveTrait { key, catalogue: variants_rows.len() as u32, variants: vec![], unread: vec![] };
        for (rsid, rows) in variants_rows {
            let genes = crate::gwas::genes_of(&rows[0].genes);
            let v = crate::gwas::genotype_at(g, rsid, &rows[0].chrom, rows[0].pos, if g.build == Build::GRCh37 { lift.as_ref() } else { None })
                .filter(|v| v.genotype.alleles().iter().all(|a| a.is_single_base()));
            let Some(v) = v else {
                t.unread.push(Unread { rsid, genes });
                continue;
            };
            let carries = |a: &str| v.genotype.alleles().iter().filter(|x| x.as_str() == a).count() as u8;
            // One study per publication and allele, with its best p-value.
            let mut per_pub: BTreeMap<(String, String), &Row> = BTreeMap::new();
            for r in &rows {
                let k = (r.pubmed.map(|p| p.to_string()).unwrap_or_else(|| r.accession.clone()), r.allele.clone().unwrap_or_default());
                match per_pub.get(&k) {
                    Some(old) if old.mlog >= r.mlog => {}
                    _ => {
                        per_pub.insert(k, r);
                    }
                }
            }
            let mut studies: Vec<Study> = per_pub
                .values()
                .map(|r| {
                    let (direction, unit) = direction_unit(&r.ci);
                    Study {
                        pubmed: r.pubmed,
                        author: r.author.clone(),
                        year: r.year,
                        accession: r.accession.clone(),
                        journal: journal(r.pubmed),
                        n: r.n,
                        ancestry: r.ancestry.split(',').filter(|x| !x.is_empty()).map(String::from).collect(),
                        allele: r.allele.clone(),
                        copies: r.allele.as_deref().map(carries),
                        mlog: r.mlog,
                        direction,
                        effect: r.effect.map(|e| match direction {
                            Some(d) => e.abs() * d as f64,
                            None => e,
                        }),
                        unit,
                    }
                })
                .collect();
            studies.sort_by(|a, b| b.mlog.total_cmp(&a.mlog));
            let allele = studies.iter().find_map(|s| s.allele.clone()).unwrap_or_default();
            let c = Chrom::parse(&rows[0].chrom);
            let site37 = match (c, g.build) {
                (Some(c), _) if c == Chrom::MT => None,
                (Some(c), Build::GRCh37) if v.chrom == c => Some((c.index(), v.pos)),
                (Some(c), _) => rows[0].pos.and_then(|p| lift.as_ref()?.map(c.index(), p)),
                _ => None,
            };
            t.variants.push(Variant {
                rsid,
                genes,
                genotype: v.genotype.display(),
                copies: carries(&allele),
                allele,
                strand: Strand::Unchecked,
                imputed: v.imputed.is_some(),
                studies,
                site37,
            });
        }
        t.variants.sort_by(|a, b| b.studies[0].mlog.total_cmp(&a.studies[0].mlog));
        out.traits.push(t);
    }
    Ok(out)
}

/// GRCh37 positions of the catalogue variants of these traits (imputation, 1000 Genomes).
pub fn sites37(store: &Store) -> Vec<(u8, u32)> {
    let Ok(Some(conn)) = store.open("gwas_catalog") else { return vec![] };
    let Some(lift) = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()) else { return vec![] };
    let sql = format!("SELECT DISTINCT chrom, pos FROM assoc WHERE rowid IN (SELECT id FROM term WHERE term IN ({}))", terms_sql());
    let Ok(mut st) = conn.prepare(&sql) else { return vec![] };
    let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<i64>>(1)?))) else { return vec![] };
    rows.flatten()
        .filter_map(|(c, p)| {
            let c = Chrom::parse(&c?)?;
            let p = u32::try_from(p?).ok()?;
            if c == Chrom::MT { None } else { lift.map(c.index(), p) }
        })
        .collect()
}

/// The sites to look up in 1000 Genomes.
pub(crate) fn wanted(r: &PersonalityReport) -> Vec<(u8, u32)> {
    r.traits.iter().flat_map(|t| t.variants.iter()).filter_map(|v| v.site37).collect()
}

/// How one allele of a study reads in the file, with the site's alleles `r`/`a` (codes):
/// the allele on the file's strand and its copies, or `None` when the letters do not fit.
fn on_file_strand(allele: &str, genotype: &[u8], r: u8, a: u8) -> Option<(String, u8)> {
    let e = dna_db::postable::base_code(allele)?;
    let fits = |x: u8| x == r || x == a;
    let palindromic = complement(r) == a;
    // The study's allele on the site's strand.
    let e = if fits(e) {
        e
    } else if !palindromic && fits(complement(e)) {
        complement(e)
    } else {
        return None;
    };
    // The file on the site's strand, or on the other one.
    let (e_file, gt): (u8, Vec<u8>) = if genotype.iter().all(|&x| fits(x)) {
        (e, genotype.to_vec())
    } else if !palindromic && genotype.iter().all(|&x| fits(complement(x))) {
        (complement(e), genotype.to_vec())
    } else {
        return None;
    };
    let copies = gt.iter().filter(|&&x| x == e_file).count() as u8;
    Some((dna_db::postable::code_base(e_file).to_string(), copies))
}

/// Checks the strand of each variant with the 1000 Genomes records of their sites.
pub(crate) fn check_strand(r: &mut PersonalityReport, recs: &[dna_db::postable::Record]) {
    for v in r.traits.iter_mut().flat_map(|t| t.variants.iter_mut()) {
        let Some((c, p)) = v.site37 else { continue };
        let Some(rec) = recs.iter().find(|x| x.chrom == c && x.pos == p && x.reference < 4 && x.alt < 4) else { continue };
        let gt: Vec<u8> = v.genotype.chars().filter_map(|ch| dna_db::postable::base_code(&ch.to_string())).collect();
        if gt.is_empty() {
            continue;
        }
        let Some((allele, copies)) = on_file_strand(&v.allele, &gt, rec.reference, rec.alt) else { continue };
        v.allele = allele;
        v.copies = copies;
        for s in &mut v.studies {
            if let Some((a, n)) = s.allele.as_deref().and_then(|a| on_file_strand(a, &gt, rec.reference, rec.alt)) {
                s.allele = Some(a);
                s.copies = Some(n);
            }
        }
        v.strand = if complement(rec.reference) == rec.alt { Strand::Ambiguous } else { Strand::Checked };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strand_of_the_study_and_of_the_file() {
        // A/G site (A=0, G=2), study allele G.
        assert_eq!(on_file_strand("G", &[0, 2], 0, 2), Some(("G".into(), 1)));
        assert_eq!(on_file_strand("G", &[0, 0], 0, 2), Some(("G".into(), 0)));
        // The study on the other strand (C = complement of G).
        assert_eq!(on_file_strand("C", &[2, 2], 0, 2), Some(("G".into(), 2)));
        // The file on the other strand (TC = AG): one copy of C, the G of the file's strand.
        assert_eq!(on_file_strand("G", &[3, 1], 0, 2), Some(("C".into(), 1)));
        // A/T site: read as given.
        assert_eq!(on_file_strand("A", &[0, 3], 0, 3), Some(("A".into(), 1)));
        // Letters that fit nothing.
        assert_eq!(on_file_strand("G", &[1, 1], 0, 3), None);
    }

    #[test]
    fn direction_and_unit_of_the_effect() {
        assert_eq!(direction_unit("[0.014-0.038] unit increase GPC-2 Discovery cohort"), (Some(1), Some("unit")));
        assert_eq!(direction_unit("[NR] s.d. decrease"), (Some(-1), Some("sd")));
        assert_eq!(direction_unit(""), (None, None));
    }

    #[test]
    fn every_term_has_a_trait() {
        for (_, k) in TERMS {
            assert!(TRAITS.contains(k));
        }
        for k in TRAITS {
            assert!(TERMS.iter().any(|(_, x)| *x == k), "{k}");
        }
    }
}
