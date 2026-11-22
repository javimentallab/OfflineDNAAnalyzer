//! What ClinVar said before the last update, to tell the person which of their variants
//! changed classification («novedades al actualizar ClinVar»).
//!
//! When a new ClinVar replaces an older one, the older classifications are kept in
//! `<id>.previous.sqlite` next to it: only what is needed to match a file again and to
//! show the change (position, alleles, identifiers, classification, stars, genes, disease
//! names stored once each, frequency). About a fifth of the full database. For the
//! entries that left the database (now benign, uncertain or withdrawn: the database keeps
//! only the clinically relevant ones) the new classification is read from the downloaded
//! file and kept in the `gone` table.

use crate::import::{review_stars, ImportError};
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub fn previous_path(store: &crate::Store, id: &str) -> PathBuf {
    store.base_dir(id).join(format!("{id}.previous.sqlite"))
}

/// Keep the classifications of `old_db` (version `old_version`) before it is replaced by
/// `new_db` (version `new_version`), imported from `vcf`.
pub fn snapshot(old_db: &Path, old_version: &str, new_db: &Path, new_version: &str, vcf: &Path, dest: &Path) -> Result<u64, ImportError> {
    let tmp = dest.with_extension("sqlite.tmp");
    if tmp.exists() {
        std::fs::remove_file(&tmp)?;
    }
    let c = Connection::open(&tmp)?;
    c.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;")?;
    c.execute("ATTACH DATABASE ?1 AS o", params![old_db.display().to_string()])?;
    c.execute("ATTACH DATABASE ?1 AS n", params![new_db.display().to_string()])?;
    // Only ClinVar's own entries for the build: not the ones taken from the other build's
    // file (`lifted_from`, `clinvar_cross`), which older databases do not have.
    let own = |schema: &str| -> rusqlite::Result<&'static str> {
        let lifted = c.prepare(&format!("PRAGMA {schema}.table_info(variant)"))?.query_map([], |r| r.get::<_, String>(1))?.flatten().any(|n| n == "lifted_from");
        Ok(if lifted { " AND lifted_from IS NULL" } else { "" })
    };
    let (own_o, own_n) = (own("o")?, own("n")?);
    c.execute_batch(&format!(
        "CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
         CREATE TABLE cond(id INTEGER PRIMARY KEY, conditions TEXT, condition_ids TEXT);
         INSERT INTO cond(conditions, condition_ids) SELECT DISTINCT conditions, condition_ids FROM o.variant WHERE 1{own_o};
         CREATE INDEX cond_text ON cond(conditions, condition_ids);
         CREATE TABLE variant(chrom INTEGER NOT NULL, pos INTEGER NOT NULL, ref TEXT NOT NULL, alt TEXT NOT NULL,
             rsid INTEGER, vid INTEGER, sig TEXT NOT NULL, stars INTEGER NOT NULL, genes TEXT, cond INTEGER, af REAL);
         INSERT INTO variant SELECT v.chrom, v.pos, v.ref, v.alt, v.rsid, v.vid, v.sig, v.stars, v.genes, c.id, v.af
             FROM o.variant v JOIN cond c ON c.conditions IS v.conditions AND c.condition_ids IS v.condition_ids WHERE 1{own_o};
         DROP INDEX cond_text;
         CREATE INDEX variant_pos ON variant(chrom, pos);
         CREATE INDEX variant_rs ON variant(rsid);
         CREATE TABLE gone(vid INTEGER PRIMARY KEY, sig TEXT NOT NULL, stars INTEGER NOT NULL);"
    ))?;
    c.execute("INSERT INTO meta VALUES('version', ?1), ('next_version', ?2)", params![old_version, new_version])?;
    // Entries of the old version that the new database no longer has.
    let missing: HashSet<i64> = {
        let mut st = c.prepare(&format!("SELECT vid FROM variant WHERE vid IS NOT NULL AND vid NOT IN (SELECT vid FROM n.variant WHERE vid IS NOT NULL{own_n})"))?;
        st.query_map([], |r| r.get::<_, i64>(0))?.collect::<Result<_, _>>()?
    };
    let mut gone: HashMap<i64, (String, i64)> = HashMap::new();
    if !missing.is_empty() {
        crate::bgzf::for_each_line(vcf, &mut |_| {}, &mut |line| {
            if line.starts_with('#') {
                return true;
            }
            let mut cols = line.splitn(9, '\t');
            let (Some(_), Some(_), Some(id), Some(_), Some(_), Some(_), Some(_), Some(info)) =
                (cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next(), cols.next())
            else {
                return true;
            };
            let Ok(vid) = id.parse::<i64>() else { return true };
            if !missing.contains(&vid) {
                return true;
            }
            let mut sig = "";
            let mut rev = "";
            for f in info.split(';') {
                if let Some(v) = f.strip_prefix("CLNSIG=") {
                    sig = v;
                } else if let Some(v) = f.strip_prefix("CLNREVSTAT=") {
                    rev = v;
                }
            }
            if !sig.is_empty() {
                gone.insert(vid, (sig.replace('_', " "), review_stars(rev)));
            }
            true
        })?;
    }
    {
        let mut ins = c.prepare("INSERT OR REPLACE INTO gone VALUES(?1, ?2, ?3)")?;
        for (vid, (sig, stars)) in &gone {
            ins.execute(params![vid, sig, stars])?;
        }
    }
    let rows: u64 = c.query_row("SELECT COUNT(*) FROM variant", [], |r| r.get::<_, i64>(0))? as u64;
    c.execute_batch("DETACH DATABASE o; DETACH DATABASE n; VACUUM;")?;
    drop(c);
    if dest.exists() {
        std::fs::remove_file(dest)?;
    }
    std::fs::rename(&tmp, dest)?;
    Ok(rows)
}

/// The version recorded in a previous-classifications file and the one that replaced it.
pub fn versions(c: &Connection) -> (String, String) {
    let get = |k: &str| c.query_row("SELECT value FROM meta WHERE key=?1", params![k], |r| r.get::<_, String>(0)).unwrap_or_default();
    (get("version"), get("next_version"))
}

#[cfg(test)]
mod tests {
    use crate::catalog::source;
    use crate::import::import;
    use crate::Store;
    use std::io::Write;

    fn gz(path: &std::path::Path, text: &str) {
        let mut e = flate2::write::GzEncoder::new(std::fs::File::create(path).unwrap(), flate2::Compression::fast());
        e.write_all(text.as_bytes()).unwrap();
        e.finish().unwrap();
    }

    const HEAD: &str = "##fileformat=VCFv4.1\n##source=ClinVar\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n";

    #[test]
    fn update_keeps_previous_classifications() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let src = source("clinvar_grch37").unwrap();
        let v1 = format!(
            "{HEAD}1\t100\t11\tA\tG\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;CLNDN=Disease_A;GENEINFO=AAA:1;RS=111\n\
1\t200\t12\tC\tT\t.\t.\tCLNSIG=Likely_pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;CLNDN=Disease_B;GENEINFO=BBB:2;RS=222\n"
        );
        let p1 = dir.path().join("v1.gz");
        gz(&p1, &v1);
        import(&store, src, &[p1], "2026-01-01", &mut |_| {}, &|| false).unwrap();
        assert!(!super::previous_path(&store, src.id).exists(), "nothing before the first version");
        // Version 2: 11 is downgraded to benign (leaves the database), 12 goes up to pathogenic.
        let v2 = format!(
            "{HEAD}1\t100\t11\tA\tG\t.\t.\tCLNSIG=Benign;CLNREVSTAT=criteria_provided,_multiple_submitters,_no_conflicts;CLNDN=Disease_A;GENEINFO=AAA:1;RS=111\n\
1\t200\t12\tC\tT\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=reviewed_by_expert_panel;CLNDN=Disease_B;GENEINFO=BBB:2;RS=222\n"
        );
        let p2 = dir.path().join("v2.gz");
        gz(&p2, &v2);
        import(&store, src, &[p2], "2026-02-01", &mut |_| {}, &|| false).unwrap();
        let prev = super::previous_path(&store, src.id);
        assert!(prev.exists());
        let c = rusqlite::Connection::open(&prev).unwrap();
        assert_eq!(super::versions(&c), ("2026-01-01".into(), "2026-02-01".into()));
        let sig12: String = c.query_row("SELECT sig FROM variant WHERE vid=12", [], |r| r.get(0)).unwrap();
        assert_eq!(sig12, "Likely pathogenic");
        let cond: String = c
            .query_row("SELECT conditions FROM variant JOIN cond ON cond.id = variant.cond WHERE vid=11", [], |r| r.get(0))
            .unwrap();
        assert_eq!(cond, "Disease A");
        let (gs, gst): (String, i64) = c.query_row("SELECT sig, stars FROM gone WHERE vid=11", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((gs.as_str(), gst), ("Benign", 2));
        drop(c);
        // Processing the same version again keeps the comparison with the real previous one.
        let p3 = dir.path().join("v3.gz");
        gz(&p3, &v2);
        import(&store, src, &[p3], "2026-02-01", &mut |_| {}, &|| false).unwrap();
        let c = rusqlite::Connection::open(&prev).unwrap();
        assert_eq!(super::versions(&c).0, "2026-01-01");
    }
}
