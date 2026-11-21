//! The Y positions this section reads, for genotyping a sequencing file (crate `dna-seq`):
//! the YBrowse SNPs that have a name in the YFull tree, on GRCh38, with their ancestral and
//! derived alleles. The mitochondria needs nothing here: a sequencing file is read whole
//! there.

use dna_db::Store;
use std::collections::HashSet;

/// (GRCh38 position, ancestral base, derived base), bases as `A` `C` `G` `T`. Empty when
/// YBrowse or YFull are not installed.
pub fn y_sites(store: &Store) -> Vec<(u32, u8, u8)> {
    let (Ok(Some(yb)), Ok(Some(yf))) = (store.open("ybrowse_snps"), store.open("yfull_ytree")) else { return Vec::new() };
    let names: HashSet<String> = match yf.prepare("SELECT name FROM snp") {
        Ok(mut st) => st.query_map([], |r| r.get::<_, String>(0)).map(|it| it.filter_map(Result::ok).collect()).unwrap_or_default(),
        Err(_) => return Vec::new(),
    };
    let Ok(mut st) = yb.prepare("SELECT pos, anc, der, names FROM ysnp") else { return Vec::new() };
    let rows = st.query_map([], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, u8>(1)?, r.get::<_, u8>(2)?, r.get::<_, String>(3)?)));
    let Ok(rows) = rows else { return Vec::new() };
    let letter = |c: u8| b"ACGT".get(c as usize).copied();
    let mut out = Vec::new();
    for (pos, anc, der, nm) in rows.filter_map(Result::ok) {
        if nm.split(',').map(str::trim).any(|n| names.contains(n))
            && let (Some(a), Some(d)) = (letter(anc), letter(der))
        {
            out.push((pos, a, d));
        }
    }
    out
}
