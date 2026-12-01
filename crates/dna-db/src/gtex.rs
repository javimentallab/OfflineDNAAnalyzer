//! GTEx (Genotype-Tissue Expression, Broad Institute): which variants make a gene work more or
//! less in each organ or tissue (eQTL). The open-access fine-mapping of release v11: for each
//! gene and each of 50 tissues, the credible sets of SuSiE (sets of variants of which one,
//! with high probability, is the one that changes the gene's activity), each variant with its
//! posterior inclusion probability (PIP), and the allelic fold change (aFC, log2) of the
//! set's lead variant: how much more (or less) the gene works on a copy of the chromosome with
//! the variant's alternative allele than on one with the reference allele.
//!
//! Downloaded: one `.tar` of Parquet files, one per tissue (`<Tissue>.v11.eQTLs.SuSiE_summary
//! .parquet`, on GRCh38), and the UCSC chain from GRCh38 to GRCh37. Kept: only the lead
//! variant of each set (the one with an aFC: the effect is measured on it, not on the other
//! variants of its set, whose direction could be the opposite), of a gene with a name, with a
//! PIP of at least `MIN_PIP`. Positions on both builds (GRCh37 through the chain; empty where
//! the chain does not place it).
//!
//! Licence (https://gtexportal.org/home/license): free use; cite the GTEx Portal and the date
//! of the data; do not suggest that GTEx endorses the program. GTEx gives no classification
//! of how certain each result is (the PIP is a probability, not a class).
//!
//! Tables: `tissue(id, name)` (GTEx's name, `Brain_Cerebellum`), `gene(id, ensembl, symbol,
//! biotype)` and `eqtl(chrom, pos37, pos38, ref, alt, gene, tissue, pip, afc, afc_se)`.

use crate::catalog::{Importer, Kind, Section, Source, VersionProbe};
use crate::import::ImportError;
use crate::parquet;
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const ID: &str = "gtex_eqtl";

/// The SuSiE fine-mapping of the eQTLs of release v11, and the chain GRCh38 -> GRCh37.
pub const PARTS: &[&str] = &[
    "https://storage.googleapis.com/adult-gtex/bulk-qtl/v11/susie-qtl/GTEx_Analysis_v11_eQTL_SuSiE.tar",
    "https://hgdownload.soe.ucsc.edu/goldenPath/hg38/liftOver/hg38ToHg19.over.chain.gz",
];

/// Lead variants below this PIP are not kept (the analysis asks for more, see
/// `dna-health::organ_activity`).
pub const MIN_PIP: f64 = 0.5;

pub const SOURCE: Source = Source {
    id: ID,
    kind: Kind::Associations,
    used_in: &[Section::Health],
    later_in: &[],
    name: "GTEx eQTL fine-mapping (v11)",
    publisher: "GTEx Consortium (Broad Institute), GTEx Portal",
    url: PARTS[0],
    md5_url: None,
    homepage: "https://gtexportal.org/home/downloads/adult-gtex/qtl",
    licence: "GTEx Portal data licence: free use citing the GTEx Portal, without suggesting its endorsement",
    licence_note: None,
    approx_download_mb: 184,
    approx_disk_mb: 9,
    importer: Importer::GtexEqtl,
    probe: VersionProbe::LastModified,
    required: false,
    build: None,
    language: None,
    parts: PARTS,
};

/// `parts` = [SuSiE `.tar`, hg38ToHg19 chain]. Returns the rows kept.
pub fn import(conn: &mut Connection, parts: &[PathBuf], on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let [tar, chain] = parts else { return Err(ImportError::Format("the GTEx download")) };
    let lift = {
        let mut c = Connection::open_in_memory()?;
        crate::liftover::import_chain(&mut c, chain)?;
        crate::liftover::Liftover::load(&c)?
    };
    conn.execute_batch(
        "CREATE TABLE tissue(id INTEGER PRIMARY KEY, name TEXT NOT NULL);
         CREATE TABLE gene(id INTEGER PRIMARY KEY, ensembl TEXT NOT NULL, symbol TEXT NOT NULL, biotype TEXT NOT NULL);
         CREATE TABLE eqtl(chrom INTEGER NOT NULL, pos37 INTEGER, pos38 INTEGER NOT NULL, ref TEXT NOT NULL, alt TEXT NOT NULL,
                           gene INTEGER NOT NULL, tissue INTEGER NOT NULL, pip REAL NOT NULL, afc REAL NOT NULL, afc_se REAL);",
    )?;
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    let mut tissues = 0u32;
    {
        let mut ins_tissue = tx.prepare("INSERT INTO tissue VALUES(?1, ?2)")?;
        let mut ins_gene = tx.prepare("INSERT INTO gene VALUES(?1, ?2, ?3, ?4)")?;
        let mut ins = tx.prepare("INSERT INTO eqtl VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)")?;
        let mut genes: HashMap<String, i64> = HashMap::new();
        let mut err: Option<ImportError> = None;
        let mut read = 0u64;
        tar_each(tar, &mut |name, data| {
            read += data.len() as u64 + 512;
            on_progress(read);
            if cancelled() {
                err = Some(ImportError::Cancelled);
                return false;
            }
            let Some(tissue) = tissue_of(name) else { return true };
            tissues += 1;
            let r = (|| -> Result<(), ImportError> {
                ins_tissue.execute(params![tissues, tissue])?;
                let f = parquet::File::open(data)?;
                let [gid, gname, biotype, variant, pip, afc, se] =
                    ["phenotype_id", "gene_name", "biotype", "variant_id", "pip", "afc", "afc_se"].map(|c| f.column(c));
                let (gid, gname, biotype, variant, pip, afc, se) = (gid?, gname?, biotype?, variant?, pip?, afc?, se?);
                for i in 0..f.rows as usize {
                    let (Some(a), Some(p)) = (afc.number(i), pip.number(i)) else { continue };
                    let (Some(sym), Some(ens), Some(v)) = (gname.text(i), gid.text(i), variant.text(i)) else { continue };
                    if p < MIN_PIP || sym.starts_with("ENSG") || !a.is_finite() {
                        continue;
                    }
                    let Some((chrom, pos38, rf, alt)) = parse_variant(v) else { continue };
                    let pos37 = lift.map(chrom, pos38).filter(|(c, _)| *c == chrom).map(|(_, p)| p);
                    let next = genes.len() as i64 + 1;
                    let g = *genes.entry(ens.to_string()).or_insert(next);
                    if g == next {
                        ins_gene.execute(params![g, ens, sym, biotype.text(i).unwrap_or("")])?;
                    }
                    ins.execute(params![chrom, pos37, pos38, rf, alt, g, tissues, p, a, se.number(i)])?;
                    rows += 1;
                }
                Ok(())
            })();
            if let Err(e) = r {
                err = Some(e);
                return false;
            }
            true
        })?;
        if let Some(e) = err {
            return Err(e);
        }
    }
    tx.execute("INSERT INTO meta VALUES('release', 'v11')", [])?;
    tx.commit()?;
    if tissues == 0 {
        return Err(ImportError::Format("the GTEx SuSiE archive"));
    }
    Ok(rows)
}

/// `Brain_Cerebellum` from `GTEx_Analysis_v11_eQTL/Brain_Cerebellum.v11.eQTLs.SuSiE_summary.parquet`.
fn tissue_of(path: &str) -> Option<&str> {
    let file = path.rsplit('/').next()?;
    if !file.ends_with(".parquet") {
        return None;
    }
    file.split('.').next().filter(|s| !s.is_empty())
}

/// `chr1_282564_C_A_b38` -> (1, 282564, "C", "A").
fn parse_variant(v: &str) -> Option<(u8, u32, &str, &str)> {
    let mut it = v.split('_');
    let chrom = dna_core::Chrom::parse(it.next()?)?;
    let pos = it.next()?.parse().ok()?;
    let (rf, alt) = (it.next()?, it.next()?);
    let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| matches!(b, b'A' | b'C' | b'G' | b'T'));
    (ok(rf) && ok(alt)).then_some((chrom.index(), pos, rf, alt))
}

/// Call `f(name, content)` with each regular file of an uncompressed tar (ustar, GNU long
/// names and pax paths). `f` returns false to stop.
pub(crate) fn tar_each(path: &Path, f: &mut dyn FnMut(&str, &[u8]) -> bool) -> Result<(), ImportError> {
    let mut r = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut long_name: Option<String> = None;
    loop {
        let mut h = [0u8; 512];
        if r.read_exact(&mut h).is_err() || h.iter().all(|b| *b == 0) {
            return Ok(());
        }
        let field = |a: usize, b: usize| {
            let s = &h[a..b];
            String::from_utf8_lossy(&s[..s.iter().position(|x| *x == 0).unwrap_or(s.len())]).into_owned()
        };
        let size = u64::from_str_radix(field(124, 136).trim(), 8).map_err(|_| ImportError::Format("a tar archive"))?;
        if size > 2_000_000_000 {
            return Err(ImportError::Format("a tar archive"));
        }
        let mut data = vec![0u8; size as usize];
        r.read_exact(&mut data)?;
        let pad = (512 - size % 512) % 512;
        std::io::copy(&mut (&mut r).take(pad), &mut std::io::sink())?;
        let name = match long_name.take() {
            Some(n) => n,
            None => {
                let (prefix, name) = (field(345, 500), field(0, 100));
                if &h[257..262] == b"ustar" && !prefix.is_empty() { format!("{prefix}/{name}") } else { name }
            }
        };
        match h[156] {
            b'L' => long_name = Some(String::from_utf8_lossy(&data).trim_end_matches('\0').to_string()),
            b'x' => {
                // pax records: "<len> key=value\n".
                let text = String::from_utf8_lossy(&data);
                long_name = text.lines().find_map(|l| l.split_once(' ').and_then(|(_, kv)| kv.strip_prefix("path=")).map(str::to_string));
            }
            b'0' | 0 if !f(&name, &data) => return Ok(()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_variants() {
        assert_eq!(tissue_of("GTEx_Analysis_v11_eQTL/Brain_Cerebellum.v11.eQTLs.SuSiE_summary.parquet"), Some("Brain_Cerebellum"));
        assert_eq!(tissue_of("GTEx_Analysis_v11_eQTL/"), None);
        assert_eq!(parse_variant("chr1_282564_C_A_b38"), Some((1, 282564, "C", "A")));
        assert_eq!(parse_variant("chrX_100_A_AT_b38"), Some((23, 100, "A", "AT")));
        assert_eq!(parse_variant("chr1_100_N_A_b38"), None);
    }

    /// With the real files: `DNA_GTEX_DIR=<folder with GTEx_Analysis_v11_eQTL_SuSiE.tar and
    /// hg38ToHg19.over.chain.gz> cargo test -p dna-db gtex::tests::real_files -- --ignored`;
    /// `DNA_GTEX_STORE=<folder>` keeps the database there.
    #[test]
    #[ignore]
    fn real_files() {
        let real = PathBuf::from(std::env::var("DNA_GTEX_DIR").expect("DNA_GTEX_DIR"));
        let dir = tempfile::tempdir().unwrap();
        let store_dir = std::env::var("DNA_GTEX_STORE").map(PathBuf::from).unwrap_or_else(|_| dir.path().join("store"));
        let store = crate::Store::new(&store_dir).unwrap();
        // Copies: the import deletes the files it has read.
        let parts: Vec<PathBuf> = ["GTEx_Analysis_v11_eQTL_SuSiE.tar", "hg38ToHg19.over.chain.gz"]
            .iter()
            .map(|f| {
                let to = dir.path().join(f);
                std::fs::copy(real.join(f), &to).unwrap();
                to
            })
            .collect();
        let t = std::time::Instant::now();
        let info = crate::import::import(&store, &SOURCE, &parts, "test", &mut |_| {}, &|| false).unwrap();
        let c = store.open(ID).unwrap().unwrap();
        let n = |q: &str| -> i64 { c.query_row(q, [], |r| r.get(0)).unwrap() };
        eprintln!(
            "gtex: {} rows, {} genes, {} tissues, {} without GRCh37, {:?}, {} KB",
            info.rows,
            n("SELECT count(*) FROM gene"),
            n("SELECT count(*) FROM tissue"),
            n("SELECT count(*) FROM eqtl WHERE pos37 IS NULL"),
            t.elapsed(),
            info.disk_bytes / 1024
        );
        assert_eq!(n("SELECT count(*) FROM tissue"), 50);
        assert!(info.rows > 100_000);
    }

    /// A tar made by hand with one file in a folder and one with a pax path.
    #[test]
    fn reads_a_tar() {
        fn header(name: &str, size: usize, kind: u8) -> Vec<u8> {
            let mut h = vec![0u8; 512];
            h[..name.len()].copy_from_slice(name.as_bytes());
            let s = format!("{size:011o}");
            h[124..135].copy_from_slice(s.as_bytes());
            h[156] = kind;
            h[257..262].copy_from_slice(b"ustar");
            h
        }
        fn pad(v: &mut Vec<u8>) {
            while !v.len().is_multiple_of(512) {
                v.push(0);
            }
        }
        let mut t = header("dir/a.txt", 3, b'0');
        t.extend_from_slice(b"abc");
        pad(&mut t);
        let rec = "30 path=dir/a_very_long_name\n";
        t.extend(header("PaxHeader", rec.len(), b'x'));
        t.extend_from_slice(rec.as_bytes());
        pad(&mut t);
        t.extend(header("short", 2, b'0'));
        t.extend_from_slice(b"xy");
        pad(&mut t);
        t.extend(vec![0u8; 1024]);
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.tar");
        std::fs::write(&p, &t).unwrap();
        let mut seen = Vec::new();
        tar_each(&p, &mut |n, d| {
            seen.push((n.to_string(), d.to_vec()));
            true
        })
        .unwrap();
        assert_eq!(seen, vec![("dir/a.txt".to_string(), b"abc".to_vec()), ("dir/a_very_long_name".to_string(), b"xy".to_vec())]);
    }
}
