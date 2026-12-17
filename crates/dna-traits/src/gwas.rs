//! Other traits from the NHGRI-EBI GWAS Catalog: the published associations of a chosen
//! list of non-disease traits (`data/gwas_traits.tsv`), for the variants of the file whose
//! associated allele the person carries.
//!
//! Reliability of each variant–trait pair:
//! * good (Fiable): genome-wide significant (p ≤ 5×10⁻⁸) in two or more publications;
//! * fair (Con dudas): genome-wide significant in a single publication;
//! * poor (Poco fiable): only suggestive (5×10⁻⁸ < p ≤ 10⁻⁵, the catalogue's threshold).
//!
//! A genotype deduced by imputation lowers it one step.

use crate::Reliability;
use dna_core::{Build, Chrom, Genome};
use dna_db::Store;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

const WHITELIST: &str = include_str!("../data/gwas_traits.tsv");
/// −log10(5×10⁻⁸): genome-wide significance.
const SIGNIFICANT_MLOG: f64 = 7.30103;

/// Names of the trait groups in each language with a table. Every other language shows
/// the English name.
fn names(lang: &str) -> Option<&'static str> {
    match lang.split('-').next().unwrap_or("") {
        "es" => Some(include_str!("../data/gwas/es.tsv")),
        "pt" => Some(include_str!("../data/gwas/pt.tsv")),
        "fr" => Some(include_str!("../data/gwas/fr.tsv")),
        "de" => Some(include_str!("../data/gwas/de.tsv")),
        "it" => Some(include_str!("../data/gwas/it.tsv")),
        "nl" => Some(include_str!("../data/gwas/nl.tsv")),
        "pl" => Some(include_str!("../data/gwas/pl.tsv")),
        "ru" => Some(include_str!("../data/gwas/ru.tsv")),
        "uk" => Some(include_str!("../data/gwas/uk.tsv")),
        "ja" => Some(include_str!("../data/gwas/ja.tsv")),
        "ko" => Some(include_str!("../data/gwas/ko.tsv")),
        "th" => Some(include_str!("../data/gwas/th.tsv")),
        "hi" => Some(include_str!("../data/gwas/hi.tsv")),
        "nb" => Some(include_str!("../data/gwas/nb.tsv")),
        "sv" => Some(include_str!("../data/gwas/sv.tsv")),
        "da" => Some(include_str!("../data/gwas/da.tsv")),
        "fi" => Some(include_str!("../data/gwas/fi.tsv")),
        "cs" => Some(include_str!("../data/gwas/cs.tsv")),
        "hu" => Some(include_str!("../data/gwas/hu.tsv")),
        "tr" => Some(include_str!("../data/gwas/tr.tsv")),
        "vi" => Some(include_str!("../data/gwas/vi.tsv")),
        "id" => Some(include_str!("../data/gwas/id.tsv")),
        "ar" => Some(include_str!("../data/gwas/ar.tsv")),
        "he" => Some(include_str!("../data/gwas/he.tsv")),
        "zh" | "zh-CN" => Some(include_str!("../data/gwas/zh-CN.tsv")),
        _ => None,
    }
}

pub struct Group {
    pub id: &'static str,
    pub category: &'static str,
    pub en: &'static str,
}

/// Ontology term -> group.
pub fn whitelist() -> HashMap<&'static str, Group> {
    WHITELIST
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .filter_map(|l| {
            let f: Vec<&str> = l.trim_end_matches('\r').split('\t').collect();
            (f.len() >= 4).then(|| (f[0], Group { id: f[1], category: f[2], en: f[3] }))
        })
        .collect()
}

/// The chosen ontology terms as an SQL list. They come from the program, not from the user.
fn terms_sql(wl: &HashMap<&'static str, Group>) -> String {
    wl.keys().map(|t| format!("'{t}'")).collect::<Vec<_>>().join(",")
}

/// Group id -> name in the language, when there is a table for it.
pub fn local_names(lang: &str) -> HashMap<&'static str, &'static str> {
    names(lang)
        .map(|t| {
            t.lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .filter_map(|l| l.trim_end_matches('\r').split_once('\t'))
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Clone, Debug, Serialize)]
pub struct Study {
    pub pubmed: Option<i64>,
    pub author: String,
    pub year: Option<i64>,
    pub accession: String,
    /// The allele this study reports, and how many copies of it you carry.
    pub allele: Option<String>,
    pub copies: Option<u8>,
    /// p-value as −log10(p): very small p-values do not fit in a number.
    pub mlog: f64,
    /// Odds ratio, or a beta when `beta` is true (its sign says the direction).
    pub effect: Option<f64>,
    pub beta: bool,
    pub n: Option<i64>,
    /// `eur`, `eas`, `afr`, `amr`, `sas`.
    pub ancestry: Vec<String>,
    /// Frequency of the allele in that study.
    pub raf: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub rsid: i64,
    pub group: String,
    pub category: String,
    /// Name in the interface language, and whether it is a machine translation (`automatic`)
    /// or the English name (`english`, no table for the language).
    pub name: String,
    pub name_origin: &'static str,
    /// The allele most studies report, and your copies of it.
    pub allele: String,
    pub genotype: String,
    pub copies: u8,
    pub genes: Vec<String>,
    pub chrom: String,
    pub pos38: Option<u32>,
    /// Best p-value, as −log10(p).
    pub best_mlog: f64,
    /// Publications where it was genome-wide significant.
    pub significant_pubs: usize,
    pub studies: Vec<Study>,
    pub reliability: Reliability,
    pub imputed: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GwasResult {
    pub installed: bool,
    pub findings: Vec<Finding>,
    /// Associations of the chosen traits in the catalogue, distinct variants among them and
    /// how many of those the file reads.
    pub associations: u64,
    pub variants: u64,
    pub variants_read: u64,
}

#[derive(Clone)]
struct Row {
    rsid: i64,
    chrom: String,
    pos: Option<u32>,
    allele: Option<String>,
    mlog: f64,
    effect: Option<f64>,
    ci: String,
    uris: String,
    genes: String,
    pubmed: Option<i64>,
    author: String,
    year: Option<i64>,
    accession: String,
    n: Option<i64>,
    ancestry: String,
    raf: Option<f64>,
}

pub(crate) fn genes_of(s: &str) -> Vec<String> {
    // Protein-coding genes only: no RNA genes, pseudogenes (`RNU6-366P`) or uncharacterised loci.
    let noise = |x: &str| {
        ["LOC", "LINC", "RNU", "RNA5", "RNY", "MIR", "SNOR", "Y_RNA", "Metazoa"].iter().any(|p| x.starts_with(p))
            || (x.ends_with('P') && x.contains('-'))
            || x.contains("-AS")
    };
    let mut v: Vec<String> = s.split([',', ' ', ';']).map(|x| x.trim()).filter(|x| !x.is_empty() && *x != "-" && !noise(x)).map(String::from).collect();
    v.dedup();
    v.truncate(2);
    v
}

/// The genotype of a catalogue variant: by rsid, or by position (GRCh38 directly, or moved
/// to GRCh37 for GRCh37 files and imputed genomes).
fn genotype_of<'a>(g: &'a Genome, r: &Row, lift: Option<&dna_db::liftover::Liftover>) -> Option<&'a dna_core::Variant> {
    genotype_at(g, r.rsid, &r.chrom, r.pos, lift)
}

/// The same from the rsid and the GRCh38 position of a catalogue row.
pub(crate) fn genotype_at<'a>(g: &'a Genome, rsid: i64, chrom: &str, pos38: Option<u32>, lift: Option<&dna_db::liftover::Liftover>) -> Option<&'a dna_core::Variant> {
    if let Ok(rs) = u32::try_from(rsid)
        && let Some(v) = g.by_rsid(rs).filter(|v| v.genotype.is_called())
    {
        return Some(v);
    }
    let chrom = Chrom::parse(chrom)?;
    let pos38 = pos38?;
    let pos = match g.build {
        // Not with the chain (its GRCh37 side is hg19's `chrM`, on the Yoruba sequence): at the
        // file's own numbering, and not where it is not sure (`Genome::mt`).
        _ if chrom == Chrom::MT => g.mt_from(Build::GRCh38, pos38).filter(|&p| !g.mt.unsure_at(p))?,
        Build::GRCh38 => pos38,
        Build::GRCh37 => lift?.map(chrom.index(), pos38)?.1,
        _ => return None,
    };
    g.at(chrom, pos).iter().find(|v| v.genotype.is_called())
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> rusqlite::Result<GwasResult> {
    let Some(conn) = store.open("gwas_catalog")? else { return Ok(GwasResult::default()) };
    let wl = whitelist();
    let local = local_names(lang);
    let lift = if g.build == Build::GRCh37 {
        store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok())
    } else {
        None
    };
    // Only rows that mention one of the chosen terms; the exact check is done below.
    let sql = format!(
        "SELECT rsid, chrom, pos, allele, p, mlog, effect, ci, uris, genes, pubmed, author, year, accession, n, ancestry, raf FROM assoc WHERE rowid IN (SELECT id FROM term WHERE term IN ({}))",
        terms_sql(&wl)
    );
    let mut st = conn.prepare(&sql)?;
    let rows = st.query_map([], |r| {
        Ok(Row {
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
            uris: r.get(8)?,
            genes: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
            pubmed: r.get(10)?,
            author: r.get::<_, Option<String>>(11)?.unwrap_or_default(),
            year: r.get(12)?,
            accession: r.get::<_, Option<String>>(13)?.unwrap_or_default(),
            n: r.get(14)?,
            ancestry: r.get::<_, Option<String>>(15)?.unwrap_or_default(),
            raf: r.get(16)?,
        })
    })?;
    let mut out = GwasResult { installed: true, ..Default::default() };
    // (rsid, group) -> rows
    let mut groups: BTreeMap<(i64, &'static str), Vec<Row>> = BTreeMap::new();
    for r in rows {
        let r = r?;
        let terms: Vec<&str> = r.uris.split(',').map(|u| u.trim().rsplit('/').next().unwrap_or("")).collect();
        if terms.is_empty() || !terms.iter().all(|t| wl.contains_key(t)) {
            continue;
        }
        out.associations += 1;
        let mut seen: Vec<&'static str> = Vec::new();
        for t in &terms {
            let gid = wl[t].id;
            if !seen.contains(&gid) {
                seen.push(gid);
            }
        }
        for gid in seen {
            groups.entry((r.rsid, gid)).or_default().push(r.clone());
        }
    }
    let mut variants: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut read: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for ((rsid, gid), rows) in groups {
        variants.insert(rsid);
        let Some(v) = genotype_of(g, &rows[0], lift.as_ref()) else { continue };
        if !v.genotype.alleles().iter().all(|a| a.is_single_base()) {
            continue;
        }
        read.insert(rsid);
        let carries = |a: &str| v.genotype.alleles().iter().filter(|x| x.as_str() == a).count() as u8;
        // Shown only when the person carries an allele that some study reports.
        if !rows.iter().any(|r| r.allele.as_deref().is_some_and(|a| carries(a) > 0)) {
            continue;
        }
        // One study per publication and allele, with its best p-value.
        let mut per_pub: BTreeMap<(String, String), &Row> = BTreeMap::new();
        for r in &rows {
            let key = (r.pubmed.map(|p| p.to_string()).unwrap_or_else(|| r.accession.clone()), r.allele.clone().unwrap_or_default());
            match per_pub.get(&key) {
                Some(old) if old.mlog >= r.mlog => {}
                _ => {
                    per_pub.insert(key, r);
                }
            }
        }
        let mut studies: Vec<Study> = per_pub
            .values()
            .map(|r| {
                let ci = r.ci.to_ascii_lowercase();
                let beta = ci.contains("increase") || ci.contains("decrease");
                let effect = r.effect.map(|e| if ci.contains("decrease") { -e.abs() } else { e });
                Study {
                    pubmed: r.pubmed,
                    author: r.author.clone(),
                    year: r.year,
                    accession: r.accession.clone(),
                    allele: r.allele.clone(),
                    copies: r.allele.as_deref().map(carries),
                    mlog: r.mlog,
                    effect,
                    beta,
                    n: r.n,
                    ancestry: r.ancestry.split(',').filter(|x| !x.is_empty()).map(String::from).collect(),
                    raf: r.raf,
                }
            })
            .collect();
        studies.sort_by(|a, b| b.mlog.total_cmp(&a.mlog));
        let best_mlog = studies.first().map(|s| s.mlog).unwrap_or(0.0);
        let mut pubs: Vec<String> = studies.iter().filter(|s| s.mlog >= SIGNIFICANT_MLOG).map(|s| s.pubmed.map(|p| p.to_string()).unwrap_or_else(|| s.accession.clone())).collect();
        pubs.sort();
        pubs.dedup();
        let significant_pubs = pubs.len();
        let base = match significant_pubs {
            0 => Reliability::Poor,
            1 => Reliability::Fair,
            _ => Reliability::Good,
        };
        // The allele you carry that most studies report, to sum the card up.
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for s in &studies {
            if let Some(a) = &s.allele {
                *counts.entry(a.as_str()).or_default() += 1;
            }
        }
        let allele = counts.iter().max_by_key(|(a, n)| (carries(a) > 0, **n)).map(|(a, _)| a.to_string()).unwrap_or_default();
        let imputed = v.imputed.is_some();
        let group = wl.values().find(|x| x.id == gid).expect("group");
        let (name, name_origin) = match local.get(gid) {
            Some(n) => (n.to_string(), "automatic"),
            None if lang.starts_with("en") => (group.en.to_string(), "official"),
            None => (group.en.to_string(), "english"),
        };
        out.findings.push(Finding {
            rsid,
            group: gid.to_string(),
            category: group.category.to_string(),
            name,
            name_origin,
            copies: carries(&allele),
            allele,
            genotype: v.genotype.display(),
            genes: genes_of(&rows[0].genes),
            chrom: rows[0].chrom.clone(),
            pos38: rows[0].pos,
            best_mlog,
            significant_pubs,
            studies,
            reliability: if imputed { base.lower() } else { base },
            imputed,
        });
    }
    out.variants = variants.len() as u64;
    out.variants_read = read.len() as u64;
    out.findings.sort_by(|a, b| a.name.cmp(&b.name).then(b.best_mlog.total_cmp(&a.best_mlog)));
    Ok(out)
}

/// GRCh37 positions of the chosen catalogue variants, for the imputation to keep their
/// genotype even when it is the reference one.
pub fn sites37(store: &Store) -> Vec<(u8, u32)> {
    let Ok(Some(conn)) = store.open("gwas_catalog") else { return vec![] };
    let Some(lift) = store.open("liftover_grch38").ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok()) else { return vec![] };
    let wl = whitelist();
    let sql = format!("SELECT DISTINCT chrom, pos FROM assoc WHERE rowid IN (SELECT id FROM term WHERE term IN ({}))", terms_sql(&wl));
    let Ok(mut st) = conn.prepare(&sql) else { return vec![] };
    let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<i64>>(1)?))) else { return vec![] };
    rows.flatten()
        .filter_map(|(c, p)| {
            let c = Chrom::parse(&c?)?;
            let p = u32::try_from(p?).ok()?;
            // The mitochondria keeps its position (rCRS on both builds, `dna_core::mt`).
            if c == Chrom::MT { Some((c.index(), p)) } else { lift.map(c.index(), p) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// Every language names the same groups as the Spanish table, and all of them are groups of
    /// the list; `zh` and `zh-CN` reach the same table.
    #[test]
    fn every_language_has_the_spanish_groups() {
        let ids: std::collections::BTreeSet<&str> = super::whitelist().values().map(|g| g.id).collect();
        let keys = |lang: &str| -> std::collections::BTreeSet<&'static str> {
            let m = super::local_names(lang);
            assert!(m.values().all(|v| !v.trim().is_empty()), "{lang}");
            m.into_keys().collect()
        };
        let es = keys("es");
        assert!(es.iter().all(|k| ids.contains(k)));
        for &lang in dna_core::LANGUAGES.iter().filter(|l| **l != "en") {
            assert_eq!(keys(lang), es, "{lang}");
        }
        assert_eq!(keys("zh"), es);
        assert!(super::local_names("en").is_empty());
    }
}
