//! The positions Health and Medicines read, for genotyping a sequencing file (crate
//! `dna-seq`): the single-base variants of ClinVar (with their dbSNP number, so the
//! sections that look variants up by it find them), the positions of the CPIC alleles and
//! the GTEx eQTLs that «Activity by organ» can show.

use dna_core::{Build, Chrom};
use dna_db::Store;
use serde_json::Value;

/// One position: chromosome (1-22, 23 X, 24 Y, 25 MT), position, reference and
/// alternative base when known, dbSNP number.
pub type SeqSite = (u8, u32, Option<u8>, Option<u8>, Option<u32>);

/// Positions in the build they are written in (ClinVar's own, GRCh38 for CPIC).
pub fn sequencing_sites(store: &Store, build: Build) -> Vec<(Build, Vec<SeqSite>)> {
    let mut out = Vec::new();
    if let Some((id, db_build)) = crate::pick_clinvar(store, build)
        && let Ok(Some(c)) = store.open(id)
    {
        let mut v: Vec<SeqSite> = Vec::new();
        if let Ok(mut st) = c.prepare("SELECT chrom, pos, ref, alt, rsid FROM variant WHERE length(ref) = 1 AND length(alt) = 1")
            && let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, u8>(0)?, r.get::<_, u32>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, Option<i64>>(4)?))
            })
        {
            for (chrom, pos, rf, alt, rs) in rows.filter_map(Result::ok) {
                v.push((chrom, pos, rf.bytes().next(), alt.bytes().next(), rs.and_then(|x| u32::try_from(x).ok())));
            }
        }
        out.push((db_build, v));
    }
    // GTEx eQTLs of the tab «Activity by organ», on the file's build.
    if let Some(gtex) = crate::organ_activity::sequencing_sites(store, build) {
        out.push(gtex);
    }
    let cpic = cpic_sites(store);
    if !cpic.is_empty() {
        out.push((Build::GRCh38, cpic));
    }
    out
}

fn table(c: &rusqlite::Connection, name: &str) -> Vec<Value> {
    c.query_row("SELECT json FROM tbl WHERE name=?1", [name], |r| r.get::<_, String>(0))
        .ok()
        .and_then(|j| serde_json::from_str::<Vec<Value>>(&j).ok())
        .unwrap_or_default()
}

/// CPIC allele positions (GRCh38): the chromosome comes from the gene, the reference base
/// from the HGVS text (`g.94781859G>A`), the alternatives from the allele definitions.
fn cpic_sites(store: &Store) -> Vec<SeqSite> {
    let Ok(Some(c)) = store.open("cpic") else { return Vec::new() };
    let defs = table(&c, "allele_definition");
    let alv = table(&c, "allele_location_value");
    let locs = table(&c, "sequence_location");
    let genes = table(&c, "gene");
    let s = |v: &Value, k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let i = |v: &Value, k: &str| v.get(k).and_then(|x| x.as_i64());
    let chr_of_gene: std::collections::HashMap<String, Chrom> =
        genes.iter().filter_map(|g| Some((s(g, "symbol")?, Chrom::parse(&s(g, "chr")?)?))).collect();
    let gene_of_def: std::collections::HashMap<i64, String> = defs.iter().filter_map(|d| Some((i(d, "id")?, s(d, "genesymbol")?))).collect();
    let mut chrom_of_loc: std::collections::HashMap<i64, Chrom> = std::collections::HashMap::new();
    let mut alt_of_loc: std::collections::HashMap<i64, u8> = std::collections::HashMap::new();
    for v in &alv {
        let (Some(d), Some(l)) = (i(v, "alleledefinitionid"), i(v, "locationid")) else { continue };
        if let Some(c) = gene_of_def.get(&d).and_then(|g| chr_of_gene.get(g)) {
            chrom_of_loc.insert(l, *c);
        }
        if let Some(va) = s(v, "variantallele").filter(|x| x.len() == 1) {
            alt_of_loc.insert(l, va.as_bytes()[0]);
        }
    }
    let mut out = Vec::new();
    for l in &locs {
        let Some(id) = i(l, "id") else { continue };
        let (Some(chrom), Some(pos)) = (chrom_of_loc.get(&id), i(l, "position")) else { continue };
        let reference = s(l, "chromosomelocation")
            .and_then(|cl| cl.split('>').next().and_then(|x| x.chars().last()))
            .filter(|c| "ACGT".contains(*c))
            .map(|c| c as u8);
        let rsid = s(l, "dbsnpid").as_deref().and_then(dna_core::parse_rsid);
        out.push((chrom.index(), pos as u32, reference, alt_of_loc.get(&id).copied(), rsid));
    }
    out
}
