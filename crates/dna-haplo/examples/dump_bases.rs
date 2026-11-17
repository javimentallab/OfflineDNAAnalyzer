//! Developer tool: the haplogroup databases as the program lists them (`list_bases`), for the
//! screenshots without the app (`ui/scripts/shots-haplogroups.mjs`).
//! cargo run -p dna-haplo --example dump_bases -- <data dir> > bases-haplo.json
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = dna_db::Store::new(&a[1]).unwrap();
    let ids = ["phylotree", "yfull_ytree", "ybrowse_snps", "chain_grch37_38"];
    let list: Vec<serde_json::Value> = ids
        .iter()
        .map(|id| {
            let s = dna_db::catalog::source(id).unwrap();
            serde_json::json!({
                "busy": false,
                "current": store.is_current(id),
                "folder": "C:\\data\\bases",
                "installed": store.installed(id),
                "own_folder": false,
                "source": s,
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&list).unwrap());
}
