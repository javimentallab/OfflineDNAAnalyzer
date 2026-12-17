//! Importers: turn the original files into small indexed SQLite databases.

use crate::catalog::{Importer, Source};
use crate::store::{Installed, Store};
use dna_core::Chrom;
use flate2::read::MultiGzDecoder;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("disk error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("the file does not look like {0}")]
    Format(&'static str),
    #[error("cancelled")]
    Cancelled,
}

/// Import the downloaded file of `s` into its database and record it as installed.
pub fn import(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    match s.importer {
        Importer::ImputationPanel => import_panel(store, s, downloaded, version, on_progress, cancelled),
        Importer::HgdpReference | Importer::SgdpReference => import_population_reference(store, s, downloaded, version, on_progress, cancelled),
        Importer::Cpic => import_cpic(store, s, downloaded, version, on_progress),
        Importer::Aadr => crate::aadr::import(store, s, downloaded, version, on_progress, cancelled),
        Importer::AadrHo => crate::aadr_ho::import(store, s, downloaded, version, on_progress, cancelled),
        Importer::KgHaplogroups => crate::kg_haplo::import(store, s, downloaded, version, on_progress, cancelled),
        Importer::EstonianBiocentre => crate::ebc::import(store, s, downloaded, version, on_progress, cancelled),
        Importer::Sprime | Importer::ArchaicGenome => import_parts_sqlite(store, s, downloaded, version, on_progress, cancelled),
        i if i.is_table() => import_table(store, s, &downloaded[0], version, on_progress, cancelled),
        _ => import_sqlite(store, s, downloaded, version, on_progress, cancelled),
    }
}

/// Record `s` as installed now, built from `version` with the current importer.
pub(crate) fn record(store: &Store, s: &Source, version: &str, disk_bytes: u64, rows: u64) -> std::io::Result<Installed> {
    let info = Installed { version: version.to_string(), installed_at: today(), disk_bytes, rows, schema: s.importer.schema() };
    store.mark_installed(s.id, info.clone())?;
    Ok(info)
}

/// Put a finished file (built under a temporary name) in the place of `dest`.
pub(crate) fn replace_file(tmp: &Path, dest: &Path) -> std::io::Result<()> {
    if dest.exists() {
        std::fs::remove_file(dest)?;
    }
    std::fs::rename(tmp, dest)
}

/// The downloads are no longer needed once their content is installed.
pub(crate) fn remove_downloads(files: &[PathBuf]) {
    for f in files {
        let _ = std::fs::remove_file(f);
    }
}

/// Bytes of the files directly inside `dir`.
pub(crate) fn folder_bytes(dir: &Path) -> std::io::Result<u64> {
    Ok(std::fs::read_dir(dir)?.filter_map(|e| e.ok()?.metadata().ok()).map(|m| m.len()).sum())
}

/// The imputation panel: one file per chromosome in `<id>.panel`. Progress counts finished
/// chromosomes. Built in a temporary folder and moved in place once complete, so an update
/// cut halfway does not mix chromosomes of two editions.
fn import_panel(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    let dir = store.panel_dir(s.id);
    let tmp = dir.with_extension("panel.tmp");
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
    let mut rows = 0u64;
    for (i, f) in downloaded.iter().enumerate() {
        match crate::panel::import_chromosome(f, &tmp, &mut |_| {}, cancelled) {
            Ok((_, n)) => rows += n,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&tmp);
                return Err(e);
            }
        }
        on_progress(i as u64 + 1);
    }
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::rename(&tmp, &dir)?;
    let info = record(store, s, version, folder_bytes(&dir)?, rows)?;
    remove_downloads(downloaded);
    Ok(info)
}

/// HGDP and SGDP (see `ancimport`): built in a temporary folder and moved in place once
/// complete.
fn import_population_reference(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    let dir = store.panel_dir(s.id);
    let tmp = dir.with_extension("panel.tmp");
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    let rows = match s.importer {
        Importer::HgdpReference => crate::ancimport::hgdp(downloaded, &tmp, on_progress, cancelled),
        _ => crate::ancimport::sgdp(downloaded, &tmp, on_progress, cancelled),
    };
    let rows = match rows {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
    };
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::rename(&tmp, &dir)?;
    let info = record(store, s, version, folder_bytes(&dir)?, rows)?;
    remove_downloads(downloaded);
    Ok(info)
}

/// CPIC: one table per downloaded part, kept as JSON (a few megabytes).
fn import_cpic(store: &Store, s: &Source, downloaded: &[PathBuf], version: &str, on_progress: &mut dyn FnMut(u64)) -> Result<Installed, ImportError> {
    let final_path = store.db_path(s.id);
    let tmp = final_path.with_extension("sqlite.tmp");
    let mut conn = Connection::open(&tmp)?;
    conn.execute_batch("CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT); DROP TABLE IF EXISTS tbl; CREATE TABLE tbl(name TEXT PRIMARY KEY, json TEXT NOT NULL);")?;
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    for (i, f) in downloaded.iter().enumerate() {
        let text = std::fs::read_to_string(f)?;
        let v: serde_json::Value = serde_json::from_str(&text).map_err(|_| ImportError::Format("CPIC"))?;
        rows += v.as_array().map(|a| a.len() as u64).unwrap_or(0);
        let name = crate::catalog::CPIC_TABLES.get(i).copied().unwrap_or("unknown");
        tx.execute("INSERT INTO tbl VALUES(?1, ?2)", params![name, text])?;
        on_progress(i as u64 + 1);
    }
    tx.execute("INSERT OR REPLACE INTO meta VALUES('version', ?1)", params![version])?;
    tx.commit()?;
    drop(conn);
    replace_file(&tmp, &final_path)?;
    let info = record(store, s, version, std::fs::metadata(&final_path)?.len(), rows)?;
    remove_downloads(downloaded);
    Ok(info)
}

/// The very large sources (see `big`), kept as a positional table.
fn import_table(
    store: &Store,
    s: &Source,
    downloaded: &Path,
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    let dest = store.table_path(s.id);
    let rows = match s.importer {
        Importer::ThousandGenomes => crate::big::thousand_genomes(downloaded, &dest, on_progress, cancelled)?,
        Importer::GnomadExomes => crate::big::gnomad_exomes(downloaded, &dest, on_progress, cancelled)?,
        Importer::AlphaMissense => crate::big::alphamissense(downloaded, &dest, on_progress, cancelled)?,
        _ => crate::big::cadd(downloaded, &dest, on_progress, cancelled)?,
    };
    let info = record(store, s, version, std::fs::metadata(&dest)?.len(), rows)?;
    let _ = std::fs::remove_file(downloaded);
    Ok(info)
}

/// The sources kept as one SQLite database. `all_parts`: every downloaded file, in the order
/// of the catalogue; most importers read only the first.
fn import_sqlite(
    store: &Store,
    s: &Source,
    all_parts: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    let downloaded: &Path = &all_parts[0];
    let final_path = store.db_path(s.id);
    let tmp = final_path.with_extension("sqlite.tmp");
    if tmp.exists() {
        std::fs::remove_file(&tmp)?;
    }
    let mut conn = Connection::open(&tmp)?;
    conn.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; PRAGMA page_size=8192;")?;
    conn.execute_batch("CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);")?;
    let rows = match s.importer {
        Importer::ClinVar => clinvar(&mut conn, all_parts, s.build, on_progress, cancelled)?,
        Importer::ClinGenValidity => clingen_validity(&mut conn, downloaded)?,
        Importer::Orphanet => orphanet(&mut conn, downloaded, cancelled)?,
        Importer::Genes => crate::genes::import_refgene(&mut conn, downloaded)?,
        Importer::Liftover => crate::liftover::import_chain(&mut conn, downloaded)?,
        Importer::ClinPgxClinical => crate::clinpgx::import_clinical(&mut conn, downloaded)?,
        Importer::Dpwg => crate::clinpgx::import_dpwg(&mut conn, downloaded)?,
        Importer::FdaPgx => crate::fda::import(&mut conn, downloaded)?,
        Importer::PgsCatalog => crate::pgs::import(&mut conn, all_parts, on_progress, cancelled)?,
        Importer::GeneticMap => crate::genetic_map::import(&mut conn, downloaded)?,
        Importer::GwasCatalog => crate::gwas::import(&mut conn, downloaded, on_progress, cancelled)?,
        Importer::PhyloTree => crate::haplo::import_phylotree(&mut conn, downloaded)?,
        Importer::YFull => crate::haplo::import_yfull(&mut conn, downloaded, cancelled)?,
        Importer::YBrowse => crate::haplo::import_ybrowse(&mut conn, downloaded, on_progress, cancelled)?,
        Importer::Gencc => crate::gencc::import(&mut conn, downloaded, cancelled)?,
        Importer::ClinGenActionability => crate::actionability::import(&mut conn, all_parts)?,
        Importer::MedlinePlus => crate::medlineplus::import(&mut conn, downloaded, cancelled)?,
        Importer::Hpo => crate::hpo::import(&mut conn, all_parts, on_progress, cancelled)?,
        Importer::HpoTranslation => crate::hpo::import_translation(&mut conn, downloaded)?,
        Importer::AadrHaplogroups => crate::aadr_haplo::import(&mut conn, downloaded, cancelled)?,
        Importer::ImgtHla => crate::imgt_hla::import(&mut conn, all_parts, cancelled)?,
        Importer::GtexEqtl => crate::gtex::import(&mut conn, all_parts, on_progress, cancelled)?,
        _ => unreachable!("the other importers are handled by `import`"),
    };
    // A source whose version comes from its own content (MedlinePlus: the date of its newest
    // summary, not of the file, which is generated again every day) says it here.
    let own_version: Option<String> = conn.query_row("SELECT value FROM meta WHERE key='content_version'", [], |r| r.get(0)).ok();
    let version = own_version.as_deref().filter(|v| !v.is_empty()).unwrap_or(version);
    conn.execute("INSERT INTO meta VALUES('source', ?1), ('version', ?2)", params![s.id, version])?;
    conn.execute_batch("ANALYZE; VACUUM;")?;
    drop(conn);
    // A new ClinVar version: keep what the old one said, to show what changed (Extras).
    if s.importer == Importer::ClinVar && final_path.exists()
        && let Some(old) = store.installed(s.id).filter(|o| o.version != version)
    {
        let _ = crate::clinvar_history::snapshot(&final_path, &old.version, &tmp, version, downloaded, &crate::clinvar_history::previous_path(store, s.id));
    }
    replace_file(&tmp, &final_path)?;
    let info = record(store, s, version, std::fs::metadata(&final_path)?.len(), rows)?;
    // A file shared with other databases (the ClinVar VCFs) stays while another one needs it.
    for f in all_parts.iter().filter(|f| !store.is_shared_dest(s, f)) {
        let _ = std::fs::remove_file(f);
    }
    store.release_shared(s);
    Ok(info)
}

/// Sources made of several downloaded files that end in one SQLite database (archaic section).
fn import_parts_sqlite(
    store: &Store,
    s: &Source,
    downloaded: &[PathBuf],
    version: &str,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Installed, ImportError> {
    let final_path = store.db_path(s.id);
    let tmp = final_path.with_extension("sqlite.tmp");
    if tmp.exists() {
        std::fs::remove_file(&tmp)?;
    }
    let mut conn = Connection::open(&tmp)?;
    conn.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; PRAGMA page_size=8192;")?;
    conn.execute_batch("CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);")?;
    let rows = match s.importer {
        Importer::Sprime => crate::archaic::import_sprime(&mut conn, downloaded, on_progress, cancelled)?,
        _ => crate::archaic::import_archaic_genome(&mut conn, downloaded, on_progress, cancelled)?,
    };
    conn.execute("INSERT INTO meta VALUES('source', ?1), ('version', ?2)", params![s.id, version])?;
    conn.execute_batch("ANALYZE;")?;
    drop(conn);
    replace_file(&tmp, &final_path)?;
    let info = record(store, s, version, std::fs::metadata(&final_path)?.len(), rows)?;
    remove_downloads(downloaded);
    Ok(info)
}

pub fn today() -> String {
    // Days since 1970 to a civil date (UTC), without pulling a date crate.
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Classifications kept for the health section. Benign, likely benign and uncertain
/// entries are left out: they would only make the database ten times bigger.
pub fn clinvar_keep(sig: &str, sigconf: &str) -> bool {
    let s = sig.to_ascii_lowercase();
    if s.starts_with("conflicting") {
        return sigconf.to_ascii_lowercase().contains("pathogenic");
    }
    ["pathogenic", "risk", "drug_response", "protective", "affects", "association", "sensitivity"]
        .iter()
        .any(|k| s.contains(k))
}

pub fn review_stars(revstat: &str) -> i64 {
    match revstat {
        "practice_guideline" => 4,
        "reviewed_by_expert_panel" => 3,
        "criteria_provided,_multiple_submitters,_no_conflicts" => 2,
        "criteria_provided,_single_submitter" | "criteria_provided,_conflicting_classifications" => 1,
        _ => 0,
    }
}

fn clean(s: &str) -> String {
    s.replace('_', " ")
}

/// One ClinVar entry as the `variant` table keeps it.
pub(crate) struct ClinVarEntry {
    pub chrom: u8,
    pub pos: u32,
    pub reference: String,
    pub alt: String,
    pub rsid: Option<i64>,
    pub vid: Option<i64>,
    pub sig: String,
    pub sigconf: Option<String>,
    pub stars: i64,
    pub revstat: String,
    pub conditions: String,
    pub condition_ids: String,
    pub genes: String,
    pub consequence: String,
    pub af: Option<f64>,
    pub vtype: String,
    pub hgvs: String,
}

/// Chromosome, position, reference, VariationID and the entry (see `clinvar_line`).
pub(crate) type ClinVarLine<'a> = (u8, u32, &'a str, Option<i64>, Option<ClinVarEntry>);

/// One data line of a ClinVar VCF: chromosome, position, reference, VariationID and, when
/// its classification is one the database keeps, the whole entry. `None` for lines with no
/// alternative allele or an unknown chromosome.
pub(crate) fn clinvar_line(t: &str) -> Option<ClinVarLine<'_>> {
    let c: Vec<&str> = t.splitn(8, '\t').collect();
    if c.len() < 8 || c[4] == "." {
        return None;
    }
    let chrom = Chrom::parse(c[0])?.index();
    let pos = c[1].parse::<u32>().ok()?;
    let vid = c[2].parse::<i64>().ok();
    let mut sig = "";
    let mut sigconf = "";
    let mut revstat = "";
    let mut dn = "";
    let mut disdb = "";
    let mut gene = "";
    let mut mc = "";
    let mut rs = None;
    let mut af: Option<f64> = None;
    let mut vtype = "";
    let mut hgvs = "";
    for f in c[7].split(';') {
        let Some((k, v)) = f.split_once('=') else { continue };
        match k {
            "CLNSIG" => sig = v,
            "CLNSIGCONF" => sigconf = v,
            "CLNREVSTAT" => revstat = v,
            "CLNDN" => dn = v,
            "CLNDISDB" => disdb = v,
            "GENEINFO" => gene = v,
            "MC" => mc = v,
            "RS" => rs = v.split('|').next().and_then(|x| x.parse::<i64>().ok()),
            "AF_EXAC" | "AF_TGP" | "AF_ESP" => {
                if let Ok(x) = v.parse::<f64>() {
                    af = Some(af.map_or(x, |a: f64| a.max(x)));
                }
            }
            "CLNVC" => vtype = v,
            "CLNHGVS" => hgvs = v,
            _ => {}
        }
    }
    if !clinvar_keep(sig, sigconf) {
        return Some((chrom, pos, c[3], vid, None));
    }
    // Names and their identifiers (Orphanet, OMIM, MONDO...) go in the same order.
    let ids: Vec<&str> = disdb.split('|').collect();
    let mut conditions: Vec<String> = Vec::new();
    let mut condition_ids: Vec<String> = Vec::new();
    for (i, d) in dn.split('|').map(clean).enumerate() {
        if d.is_empty() || d == "not provided" || d == "not specified" {
            continue;
        }
        conditions.push(d);
        condition_ids.push(ids.get(i).map(|x| x.replace("MONDO:MONDO:", "MONDO:")).unwrap_or_default());
    }
    let genes: Vec<&str> = gene.split('|').filter_map(|g| g.split(':').next()).filter(|g| !g.is_empty()).collect();
    let cons: Vec<&str> = mc.split(',').filter_map(|m| m.split('|').nth(1)).collect();
    let entry = ClinVarEntry {
        chrom,
        pos,
        reference: c[3].to_string(),
        alt: c[4].to_string(),
        rsid: rs,
        vid,
        sig: clean(sig),
        sigconf: (!sigconf.is_empty()).then(|| clean(sigconf)),
        stars: review_stars(revstat),
        revstat: clean(revstat),
        conditions: conditions.join("|"),
        condition_ids: condition_ids.join("|"),
        genes: genes.join("|"),
        consequence: cons.join("|"),
        af,
        vtype: clean(vtype),
        hgvs: hgvs.to_string(),
    };
    Some((chrom, pos, c[3], vid, Some(entry)))
}

/// A ClinVar line without an alternative allele (`ALT` is `.`): its variant allele is the
/// reference of the file's build. Chromosome, position, reference and VariationID.
fn clinvar_reference_line(t: &str) -> Option<(u8, u32, &str, Option<i64>)> {
    let c: Vec<&str> = t.splitn(6, '\t').collect();
    if c.len() < 6 || c[4] != "." {
        return None;
    }
    Some((Chrom::parse(c[0])?.index(), c[1].parse().ok()?, c[3], c[2].parse().ok()))
}

pub(crate) const CLINVAR_INSERT: &str = "INSERT INTO variant VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)";

/// `lifted_from`: the build of the ClinVar file the entry was taken from, when it is not
/// the database's own (see `clinvar_cross`).
pub(crate) fn insert_clinvar(ins: &mut rusqlite::Statement, e: &ClinVarEntry, lifted_from: Option<&str>) -> rusqlite::Result<usize> {
    ins.execute(params![
        e.chrom,
        e.pos,
        e.reference,
        e.alt,
        e.rsid,
        e.vid,
        e.sig,
        e.sigconf,
        e.stars,
        e.revstat,
        e.conditions,
        e.condition_ids,
        e.genes,
        e.consequence,
        e.af,
        e.vtype,
        e.hgvs,
        lifted_from,
    ])
}

/// `parts`: the ClinVar VCF of the database's build and, to complete it, the one of the
/// other build and the UCSC chain from that build to this one (`clinvar_cross`). With the
/// first part only, just that file.
fn clinvar(
    conn: &mut Connection,
    parts: &[std::path::PathBuf],
    build: Option<&str>,
    on_progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE variant(
            chrom INTEGER NOT NULL, pos INTEGER NOT NULL, ref TEXT NOT NULL, alt TEXT NOT NULL,
            rsid INTEGER, vid INTEGER, sig TEXT NOT NULL, sigconf TEXT, stars INTEGER NOT NULL,
            revstat TEXT, conditions TEXT, condition_ids TEXT, genes TEXT, consequence TEXT, af REAL,
            vtype TEXT, hgvs TEXT, lifted_from TEXT);",
    )?;
    let mut other = match (parts.get(1), parts.get(2)) {
        (Some(vcf), Some(chain)) => Some(crate::clinvar_cross::Other::load(vcf, chain, build, cancelled)?),
        _ => None,
    };
    let mut r = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(File::open(&parts[0])?));
    let mut line = String::new();
    let mut seen_header = false;
    let mut n = 0u64;
    let mut lines = 0u64;
    let tx = conn.transaction()?;
    {
        let mut ins = tx.prepare(CLINVAR_INSERT)?;
        loop {
            line.clear();
            if r.read_line(&mut line)? == 0 {
                break;
            }
            let t = line.trim_end();
            if t.starts_with("##source=ClinVar") {
                seen_header = true;
            }
            if t.starts_with('#') || t.is_empty() {
                continue;
            }
            if !seen_header {
                return Err(ImportError::Format("ClinVar"));
            }
            lines += 1;
            if lines.is_multiple_of(200_000) {
                on_progress(lines);
                if cancelled() {
                    return Err(ImportError::Cancelled);
                }
            }
            let Some((chrom, pos, reference, vid, entry)) = clinvar_line(t) else {
                if let (Some(o), Some((chrom, pos, reference, vid))) = (other.as_mut(), clinvar_reference_line(t)) {
                    o.saw_own_reference(chrom, pos, reference, vid);
                }
                continue;
            };
            if let Some(o) = other.as_mut() {
                o.saw_own(chrom, pos, reference, vid);
            }
            if let Some(e) = entry {
                insert_clinvar(&mut ins, &e, None)?;
                n += 1;
            }
        }
        if !seen_header {
            return Err(ImportError::Format("ClinVar"));
        }
        if let Some(o) = other {
            let from = o.from;
            let st = o.insert_missing(&mut ins)?;
            n += st.added();
            tx.execute(
                "INSERT INTO meta VALUES('lifted_from', ?1), ('lifted_stats', ?2)",
                params![from, format!("{st:?}")],
            )?;
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX variant_pos ON variant(chrom, pos); CREATE INDEX variant_rs ON variant(rsid);")?;
    Ok(n)
}

/// Orphanet nomenclature: official disease names in one language, and their links to
/// OMIM and MONDO so ClinVar and ClinGen names can be matched.
///
/// Two layouts are read. Up to 2026 the root is `JDBOR` and each link is an
/// `ExternalReference` with `Source` and `Reference` inside. Since December 2026 the root
/// is `NJDBOR`, each link is a `DisorderExternalReferenceSourceAssociation` with
/// `Reference` inside, and its `Source` is one level deeper, in `ExternalReferenceSource`.
/// In both, only the disorders of the main `DisorderList` count, so a disorder named
/// inside another one never gives its name or links to it.
fn orphanet(conn: &mut Connection, path: &Path, cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    use quick_xml::events::Event;
    conn.execute_batch(
        "CREATE TABLE orpha(code TEXT PRIMARY KEY, name TEXT NOT NULL);
         CREATE TABLE xref(ref TEXT NOT NULL, code TEXT NOT NULL);",
    )?;
    let mut rd = quick_xml::Reader::from_reader(BufReader::with_capacity(1 << 20, File::open(path)?));
    rd.config_mut().trim_text(true);
    let tx = conn.transaction()?;
    let mut n = 0u64;
    let mut seen_root = false;
    {
        let mut ins_o = tx.prepare("INSERT OR IGNORE INTO orpha VALUES(?1, ?2)")?;
        let mut ins_x = tx.prepare("INSERT INTO xref VALUES(?1, ?2)")?;
        let mut buf = Vec::new();
        let mut path: Vec<String> = Vec::new();
        let (mut code, mut name, mut src, mut reference) = (String::new(), String::new(), String::new(), String::new());
        let mut refs: Vec<String> = Vec::new();
        let mut text = String::new();
        loop {
            match rd.read_event_into(&mut buf) {
                Err(_) => return Err(ImportError::Format("Orphanet")),
                Ok(Event::Eof) => break,
                Ok(Event::Start(e)) => {
                    let qname = e.name();
                    let tag: &str = qname.as_ref();
                    if path.is_empty() && (tag == "JDBOR" || tag == "NJDBOR") {
                        seen_root = true;
                    }
                    if tag == "Disorder" && path.last().map(String::as_str) == Some("DisorderList") {
                        code.clear();
                        name.clear();
                        refs.clear();
                    }
                    path.push(tag.to_string());
                    text.clear();
                }
                Ok(Event::Text(t)) => text.push_str(&t.into_inner()),
                Ok(Event::GeneralRef(r)) => {
                    if let Ok(Some(c)) = r.resolve_char_ref() {
                        text.push(c);
                    } else {
                        let name: &str = r.as_ref();
                        text.push_str(match name {
                            "amp" => "&",
                            "lt" => "<",
                            "gt" => ">",
                            "quot" => "\"",
                            "apos" => "'",
                            _ => "",
                        });
                    }
                }
                Ok(Event::End(_)) => {
                    let tag = path.pop().unwrap_or_default();
                    let parent = path.last().map(String::as_str);
                    // The disorder being read is one of the main list (not one inside another).
                    let main = |depth: usize| path.len() >= depth && path[path.len() - depth] == "DisorderList";
                    match (tag.as_str(), parent) {
                        ("OrphaCode", Some("Disorder")) if main(2) => code = text.trim().to_string(),
                        ("Name", Some("Disorder")) if main(2) => name = text.trim().to_string(),
                        ("Source", Some("ExternalReference" | "ExternalReferenceSource")) => src = text.trim().to_string(),
                        ("Reference", Some("ExternalReference" | "DisorderExternalReferenceSourceAssociation")) => {
                            reference = text.trim().to_string()
                        }
                        ("ExternalReference" | "DisorderExternalReferenceSourceAssociation", _) => {
                            match src.as_str() {
                                "OMIM" => refs.push(format!("OMIM:{reference}")),
                                "MONDO" if reference.starts_with("MONDO:") => refs.push(reference.clone()),
                                "MONDO" => refs.push(format!("MONDO:{reference}")),
                                _ => {}
                            }
                            src.clear();
                            reference.clear();
                        }
                        ("Disorder", Some("DisorderList")) if !code.is_empty() && !name.is_empty() => {
                            ins_o.execute(params![code, name])?;
                            for r in &refs {
                                ins_x.execute(params![r, code])?;
                            }
                            n += 1;
                            if n.is_multiple_of(1000) && cancelled() {
                                return Err(ImportError::Cancelled);
                            }
                        }
                        _ => {}
                    }
                    text.clear();
                }
                _ => {}
            }
            buf.clear();
        }
    }
    tx.commit()?;
    if !seen_root {
        return Err(ImportError::Format("Orphanet"));
    }
    conn.execute_batch("CREATE INDEX xref_ref ON xref(ref);")?;
    Ok(n)
}

/// Split one CSV line with double-quoted fields.
pub fn csv_fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out
}

fn clingen_validity(conn: &mut Connection, path: &Path) -> Result<u64, ImportError> {
    conn.execute_batch(
        "CREATE TABLE gene_validity(gene TEXT NOT NULL, disease TEXT, mondo TEXT, moi TEXT,
            classification TEXT, report TEXT);",
    )?;
    let r = BufReader::new(File::open(path)?);
    let tx = conn.transaction()?;
    let mut n = 0u64;
    let mut header_seen = false;
    {
        let mut ins = tx.prepare("INSERT INTO gene_validity VALUES(?1,?2,?3,?4,?5,?6)")?;
        for line in r.lines() {
            let line = line?;
            let f = csv_fields(&line);
            if f.first().map(|x| x.as_str()) == Some("GENE SYMBOL") {
                header_seen = true;
                continue;
            }
            if !header_seen || f.len() < 8 || f[0].starts_with('+') {
                continue;
            }
            ins.execute(params![f[0], f[2], f[3], f[4], f[6], f[7]])?;
            n += 1;
        }
    }
    tx.commit()?;
    if !header_seen {
        return Err(ImportError::Format("ClinGen gene-disease validity"));
    }
    conn.execute_batch("CREATE INDEX gv_gene ON gene_validity(gene);")?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_useful_classifications() {
        assert!(clinvar_keep("Pathogenic", ""));
        assert!(clinvar_keep("Likely_pathogenic,_low_penetrance", ""));
        assert!(clinvar_keep("drug_response", ""));
        assert!(clinvar_keep("Benign|risk_factor", ""));
        assert!(!clinvar_keep("Uncertain_significance", ""));
        assert!(!clinvar_keep("Likely_benign", ""));
        assert!(clinvar_keep("Conflicting_classifications_of_pathogenicity", "Pathogenic(1)|Uncertain_significance(2)"));
        assert!(!clinvar_keep("Conflicting_classifications_of_pathogenicity", "Benign(1)|Uncertain_significance(2)"));
    }

    #[test]
    fn reads_both_orphanet_layouts() {
        // Up to 2026 (JDBOR) and since December 2026 (NJDBOR, links one level deeper). The
        // second disorder of each has another disorder inside, which must not count.
        let old = r#"<?xml version="1.0" encoding="UTF-8"?>
<JDBOR><DisorderList count="2">
  <Disorder id="1"><OrphaCode>58</OrphaCode><Name lang="es">Enfermedad de Alexander</Name>
    <ExternalReferenceList count="2">
      <ExternalReference id="2"><Source>OMIM</Source><Reference>203450</Reference></ExternalReference>
      <ExternalReference id="3"><Source>MONDO</Source><Reference>MONDO:0008752</Reference></ExternalReference>
    </ExternalReferenceList>
  </Disorder>
  <Disorder id="4"><OrphaCode>15</OrphaCode><Name lang="es">Acondroplasia</Name>
    <DisorderDisorderAssociationList count="1"><DisorderDisorderAssociation>
      <TargetDisorder><Disorder id="5"><OrphaCode>99</OrphaCode><Name lang="es">Otra</Name></Disorder></TargetDisorder>
    </DisorderDisorderAssociation></DisorderDisorderAssociationList>
  </Disorder>
</DisorderList></JDBOR>"#;
        let new = r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR><DisorderList count="2">
  <Disorder id=":1" class="Disorder"><Name lang="es">Enfermedad de Alexander</Name>
    <DisorderType id=":2" class="DisorderType"><Name lang="es">Enfermedad</Name><OrphaNumber>377788</OrphaNumber></DisorderType>
    <DisorderExternalReferenceSourceAssociationList count="3">
      <DisorderExternalReferenceSourceAssociation id=":3">
        <DisorderMappingProximityRelationship id=":4"><Name lang="es">correspondencia exacta</Name></DisorderMappingProximityRelationship>
        <Reference>203450</Reference>
        <ExternalReferenceSource id=":5"><Source>OMIM</Source></ExternalReferenceSource>
      </DisorderExternalReferenceSourceAssociation>
      <DisorderExternalReferenceSourceAssociation id=":6">
        <Reference>G93.8</Reference>
        <ExternalReferenceSource id=":7"><Source>ICD-10</Source></ExternalReferenceSource>
      </DisorderExternalReferenceSourceAssociation>
      <DisorderExternalReferenceSourceAssociation id=":8">
        <Reference>0008752</Reference>
        <ExternalReferenceSource id=":9"><Source>MONDO</Source></ExternalReferenceSource>
      </DisorderExternalReferenceSourceAssociation>
    </DisorderExternalReferenceSourceAssociationList>
    <OrphaCode>58</OrphaCode>
  </Disorder>
  <Disorder id=":10" class="Disorder"><Name lang="es">Acondroplasia</Name>
    <DisorderDisorderAssociationList count="1"><DisorderDisorderAssociation id=":11">
      <TargetDisorder><Disorder id=":12"><Name lang="es">Otra</Name><OrphaCode>99</OrphaCode></Disorder></TargetDisorder>
    </DisorderDisorderAssociation></DisorderDisorderAssociationList>
    <OrphaCode>15</OrphaCode>
  </Disorder>
</DisorderList></NJDBOR>"#;
        for (label, xml) in [("JDBOR", old), ("NJDBOR", new)] {
            let dir = tempfile::tempdir().unwrap();
            let store = Store::new(dir.path()).unwrap();
            let file = dir.path().join("orpha.xml");
            std::fs::write(&file, xml).unwrap();
            let src = crate::catalog::source("orphanet_es").unwrap();
            let info = import(&store, src, std::slice::from_ref(&file), "v", &mut |_| {}, &|| false).unwrap();
            assert_eq!(info.rows, 2, "{label}");
            let c = store.open("orphanet_es").unwrap().unwrap();
            let names: Vec<(String, String)> = c
                .prepare("SELECT code, name FROM orpha ORDER BY code")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            assert_eq!(names, [("15".into(), "Acondroplasia".into()), ("58".into(), "Enfermedad de Alexander".into())], "{label}");
            let refs: Vec<(String, String)> = c
                .prepare("SELECT ref, code FROM xref ORDER BY ref")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            assert_eq!(refs, [("MONDO:0008752".into(), "58".into()), ("OMIM:203450".into(), "58".into())], "{label}");
        }
        // Another root is not Orphanet.
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let file = dir.path().join("x.xml");
        std::fs::write(&file, "<OTHER><DisorderList/></OTHER>").unwrap();
        let src = crate::catalog::source("orphanet_es").unwrap();
        assert!(import(&store, src, std::slice::from_ref(&file), "v", &mut |_| {}, &|| false).is_err());
    }

    #[test]
    fn csv_with_quotes() {
        assert_eq!(csv_fields("\"a\",\"b, c\",\"d\"\"e\""), vec!["a", "b, c", "d\"e"]);
    }

    #[test]
    fn panel_update_cut_halfway_keeps_the_old_edition() {
        use flate2::{write::GzEncoder, Compression};
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let gz = |name: &str, text: &str| {
            let p = dir.path().join(name);
            let mut e = GzEncoder::new(File::create(&p).unwrap(), Compression::fast());
            e.write_all(text.as_bytes()).unwrap();
            e.finish().unwrap();
            p
        };
        let head = "##fileformat=VCFv4.1\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tA\n";
        let site = |c: u8, pos: u32| format!("{c}\t{pos}\t.\tA\tG\t.\tPASS\tAF=0.5\tGT\t0|1\n");
        let src = crate::catalog::source("imputation_panel").unwrap();
        let v1 = [gz("a21", &format!("{head}{}", site(21, 100))), gz("a22", &format!("{head}{}", site(22, 100)))];
        assert_eq!(import(&store, src, &v1, "v1", &mut |_| {}, &|| false).unwrap().rows, 2);
        // The new edition: chromosome 21 imports, chromosome 22 is damaged.
        let v2 = [gz("b21", &format!("{head}{}{}", site(21, 100), site(21, 200))), gz("b22", "##fileformat=VCFv4.1\n")];
        assert!(import(&store, src, &v2, "v2", &mut |_| {}, &|| false).is_err());
        let panel = store.panel_dir("imputation_panel");
        assert_eq!(crate::panel::Panel::open(&panel, 21).unwrap().sites.len(), 1);
        assert_eq!(crate::panel::Panel::open(&panel, 22).unwrap().sites.len(), 1);
        assert!(!panel.with_extension("panel.tmp").exists());
        assert_eq!(store.installed("imputation_panel").unwrap().version, "v1");
    }

    #[test]
    fn imports_small_clinvar_and_clingen() {
        use flate2::{write::GzEncoder, Compression};
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let vcf = "##fileformat=VCFv4.1\n##source=ClinVar\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n\
1\t100\t11\tA\tG\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=reviewed_by_expert_panel;CLNDN=Some_disease|not_provided;GENEINFO=BRCA1:672;MC=SO:0001587|nonsense;RS=80357906;AF_EXAC=0.00001\n\
1\t200\t12\tC\tT\t.\t.\tCLNSIG=Benign;CLNREVSTAT=criteria_provided,_single_submitter\n";
        let gz = dir.path().join("cv.gz");
        let mut e = GzEncoder::new(File::create(&gz).unwrap(), Compression::fast());
        e.write_all(vcf.as_bytes()).unwrap();
        e.finish().unwrap();
        let src = crate::catalog::source("clinvar_grch37").unwrap();
        let info = import(&store, src, std::slice::from_ref(&gz), "2026-11-08", &mut |_| {}, &|| false).unwrap();
        assert_eq!(info.rows, 1);
        let c = store.open("clinvar_grch37").unwrap().unwrap();
        let (genes, stars, cond): (String, i64, String) = c
            .query_row("SELECT genes, stars, conditions FROM variant WHERE rsid=80357906", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!((genes.as_str(), stars, cond.as_str()), ("BRCA1", 3, "Some disease"));

        let csv = "\"CLINGEN GENE DISEASE VALIDITY CURATIONS\",\"\"\n\"+++\",\"+++\"\n\
\"GENE SYMBOL\",\"GENE ID (HGNC)\",\"DISEASE LABEL\",\"DISEASE ID (MONDO)\",\"MOI\",\"SOP\",\"CLASSIFICATION\",\"ONLINE REPORT\",\"CLASSIFICATION DATE\",\"GCEP\"\n\
\"+++\",\"+++\",\"+++\",\"+++\",\"+++\",\"+++\",\"+++\",\"+++\",\"+++\",\"+++\"\n\
\"CFTR\",\"HGNC:1884\",\"cystic fibrosis\",\"MONDO:0009061\",\"AR\",\"SOP8\",\"Definitive\",\"https://x\",\"2024\",\"P\"\n";
        let p = dir.path().join("cg.csv");
        std::fs::write(&p, csv).unwrap();
        let src = crate::catalog::source("clingen_validity").unwrap();
        assert_eq!(import(&store, src, std::slice::from_ref(&p), "2026-11-16", &mut |_| {}, &|| false).unwrap().rows, 1);
        assert!(store.installed("clingen_validity").is_some());
    }
}
