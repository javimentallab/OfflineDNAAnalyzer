//! Haplogroup trees: PhyloTree (mitochondria), YFull YTree and the YBrowse list of Y SNPs.
//!
//! - PhyloTree Build 17 is published as an Excel sheet saved as a web page: each branch is a
//!   row with its name in the column of its depth and its mutations in the next column.
//! - YFull publishes its whole tree as one JSON file: branches with the names of their SNPs
//!   and age estimates, but no positions.
//! - YBrowse gives the position on GRCh38 and the ancestral and derived alleles of every
//!   named Y SNP, which places the YFull names on the chromosome.

use crate::import::ImportError;
use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

/// One mutation of a PhyloTree branch, as written in the tree (`A2706G`, `(C64T)`, `T16519C!`).
#[derive(Clone, Debug, PartialEq)]
pub struct MtMutation {
    pub pos: u32,
    pub anc: u8,
    pub der: u8,
    /// Back mutations: `!` = reversion to an ancestral state.
    pub back: u8,
    /// Between brackets: recurrent or unstable within the clade, or still uncertain.
    pub unstable: bool,
}

/// A substitution token of PhyloTree, or None for insertions, deletions and anything else.
pub fn parse_mt_token(tok: &str) -> Option<MtMutation> {
    let mut t = tok.trim();
    let unstable = t.starts_with('(') && t.ends_with(')');
    if unstable {
        t = &t[1..t.len() - 1];
    }
    let back = t.bytes().rev().take_while(|&b| b == b'!').count();
    let t = &t[..t.len() - back];
    let b = t.as_bytes();
    if b.len() < 3 {
        return None;
    }
    let anc = crate::postable::base_code(&t[..1])?;
    let der = crate::postable::base_code(&t[t.len() - 1..])?;
    let pos: u32 = t[1..t.len() - 1].parse().ok()?;
    if !(1..=16569).contains(&pos) || anc == der {
        return None;
    }
    Some(MtMutation { pos, anc, der, back: back as u8, unstable })
}

/// A branch of PhyloTree read from the page.
#[derive(Clone, Debug, PartialEq)]
pub struct MtNode {
    pub id: u32,
    pub parent: Option<u32>,
    /// Empty for the branches the tree leaves without a name.
    pub name: String,
    pub depth: u32,
    /// The mutations as written in the tree.
    pub muts: String,
}

/// The page as text: Windows-1252 bytes read as Latin-1 (only spaces fall outside ASCII).
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn attr_num(attrs: &str, name: &str) -> Option<usize> {
    let i = attrs.find(name)?;
    let rest = attrs[i + name.len()..].trim_start_matches(['=', '"', '\'']);
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// Text of a cell: without tags and entities, spaces collapsed.
fn cell_text(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut in_tag = false;
    for c in body.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace('\u{a0}', " ");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cells with text of every row: (row, column, text, rows spanned). Rows and columns spanned
/// by earlier cells are taken into account, so the column is the one seen on screen.
fn grid(html: &str) -> Vec<(usize, usize, String, usize)> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut occupied: HashSet<(usize, usize)> = HashSet::new();
    let mut at = lower.find("<table").unwrap_or(0);
    let mut row = 0usize;
    while let Some(s) = lower[at..].find("<tr") {
        let start = at + s;
        let Some(e) = lower[start..].find("</tr>") else { break };
        let end = start + e;
        let mut col = 0usize;
        let mut p = start;
        while let Some(td) = lower[p..end].find("<td") {
            let open = p + td;
            let Some(gt) = lower[open..end].find('>') else { break };
            let attrs = &lower[open + 3..open + gt];
            let body_start = open + gt + 1;
            let body_end = lower[body_start..end].find("</td>").map(|x| body_start + x).unwrap_or(end);
            while occupied.contains(&(row, col)) {
                col += 1;
            }
            let rs = attr_num(attrs, "rowspan").unwrap_or(1).max(1);
            let cs = attr_num(attrs, "colspan").unwrap_or(1).max(1);
            for k in 1..rs {
                for c in 0..cs {
                    occupied.insert((row + k, col + c));
                }
            }
            let text = cell_text(&html[body_start..body_end]);
            if !text.is_empty() {
                out.push((row, col, text, rs));
            }
            col += cs;
            p = body_end;
        }
        row += 1;
        at = end + 5;
    }
    out
}

/// The branches of the PhyloTree page, root first. Named branches have their name with two
/// rows spanned and their mutations in the next column; branches without a name only have
/// the mutations. The root (`mt-MRCA`) and its children share the first column.
pub fn parse_phylotree(html: &str) -> Result<Vec<MtNode>, ImportError> {
    let cells = grid(html);
    let accessions = cells.iter().find(|c| c.2.starts_with("Example accessions")).map(|c| c.1).unwrap_or(25);
    let root_row = cells.iter().find(|c| c.2.starts_with("mt-MRCA")).map(|c| c.0).ok_or(ImportError::Format("PhyloTree"))?;
    let mut nodes = vec![MtNode { id: 0, parent: None, name: "mt-MRCA".into(), depth: 0, muts: String::new() }];
    // Last branch seen at each depth.
    let mut stack: Vec<u32> = vec![0];
    let mut i = 0;
    while i < cells.len() {
        let r = cells[i].0;
        let mut j = i;
        while j < cells.len() && cells[j].0 == r {
            j += 1;
        }
        if r > root_row {
            let row: Vec<&(usize, usize, String, usize)> = cells[i..j].iter().filter(|c| c.1 < accessions).collect();
            let (name, col_muts, muts) = match row.as_slice() {
                [n, m, ..] if n.3 >= 2 && m.1 == n.1 + 1 => (n.2.clone(), Some(m.1), m.2.clone()),
                [n] if n.3 >= 2 => (n.2.clone(), Some(n.1 + 1), String::new()),
                [m, ..] => (String::new(), Some(m.1), m.2.clone()),
                [] => (String::new(), None, String::new()),
            };
            if let Some(c) = col_muts {
                let depth = c as u32;
                if depth >= 1 {
                    stack.truncate(depth as usize);
                    let parent = *stack.last().unwrap_or(&0);
                    let id = nodes.len() as u32;
                    nodes.push(MtNode { id, parent: Some(parent), name, depth, muts });
                    stack.push(id);
                }
            }
        }
        i = j;
    }
    if nodes.len() < 100 {
        return Err(ImportError::Format("PhyloTree"));
    }
    Ok(nodes)
}

fn read_zip_page(path: &Path) -> Result<String, ImportError> {
    let f = std::fs::File::open(path)?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| ImportError::Format("PhyloTree"))?;
    let name = zip
        .file_names()
        .filter_map(|n| n.ok().map(|n| n.to_string()))
        .find(|n| n.to_ascii_lowercase().ends_with(".htm") || n.to_ascii_lowercase().ends_with(".html"))
        .ok_or(ImportError::Format("PhyloTree"))?;
    let mut entry = zip.by_name(&name).map_err(|_| ImportError::Format("PhyloTree"))?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    Ok(latin1(&bytes))
}

/// Import the PhyloTree zip into `node` and `mut` tables.
pub fn import_phylotree(conn: &mut Connection, path: &Path) -> Result<u64, ImportError> {
    let html = read_zip_page(path)?;
    let nodes = parse_phylotree(&html)?;
    conn.execute_batch(
        "CREATE TABLE node(id INTEGER PRIMARY KEY, parent INTEGER, name TEXT NOT NULL, depth INTEGER NOT NULL, muts TEXT NOT NULL);
         CREATE TABLE mut(node INTEGER NOT NULL, pos INTEGER NOT NULL, anc INTEGER NOT NULL, der INTEGER NOT NULL, back INTEGER NOT NULL, unstable INTEGER NOT NULL);",
    )?;
    let tx = conn.transaction()?;
    {
        let mut n = tx.prepare("INSERT INTO node VALUES(?1, ?2, ?3, ?4, ?5)")?;
        let mut m = tx.prepare("INSERT INTO mut VALUES(?1, ?2, ?3, ?4, ?5, ?6)")?;
        for x in &nodes {
            n.execute(params![x.id, x.parent, x.name, x.depth, x.muts])?;
            for tok in x.muts.split_whitespace() {
                if let Some(mu) = parse_mt_token(tok) {
                    m.execute(params![x.id, mu.pos, mu.anc, mu.der, mu.back, mu.unstable])?;
                }
            }
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX mut_node ON mut(node);")?;
    Ok(nodes.len() as u64)
}

/// Age in years, or None for `-`, empty or zero (YFull writes 0 when it gives no estimate).
fn age(v: Option<&serde_json::Value>) -> Option<i64> {
    let v = v?;
    let n = v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))?;
    (n > 0).then_some(n)
}

/// The SNP names of a YFull branch: `A/B, C, D/E` = names of 3 SNPs, with synonyms.
pub fn yfull_names(snps: &str) -> Vec<String> {
    snps.split(',').flat_map(|g| g.split('/')).map(|n| n.trim()).filter(|n| !n.is_empty()).map(|n| n.to_string()).collect()
}

/// Import the YFull JSON into `node` (with the age estimates) and `snp` (name -> branch).
pub fn import_yfull(conn: &mut Connection, path: &Path, cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    let text = std::fs::read_to_string(path)?;
    let root: serde_json::Value = serde_json::from_str(&text).map_err(|_| ImportError::Format("YFull YTree"))?;
    drop(text);
    if root.get("children").is_none() {
        return Err(ImportError::Format("YFull YTree"));
    }
    conn.execute_batch(
        "CREATE TABLE node(id INTEGER PRIMARY KEY, parent INTEGER, name TEXT NOT NULL, depth INTEGER NOT NULL, snps INTEGER NOT NULL,
                           formed INTEGER, formed_lo INTEGER, formed_hi INTEGER, tmrca INTEGER, tmrca_lo INTEGER, tmrca_hi INTEGER);
         CREATE TABLE snp(name TEXT NOT NULL, node INTEGER NOT NULL);",
    )?;
    let tx = conn.transaction()?;
    let mut count = 0u64;
    {
        let mut n = tx.prepare("INSERT INTO node VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)")?;
        let mut s = tx.prepare("INSERT INTO snp VALUES(?1, ?2)")?;
        // Depth-first without recursion: (branch, parent id, depth).
        let mut todo: Vec<(&serde_json::Value, Option<u32>, u32)> = vec![(&root, None, 0)];
        while let Some((v, parent, depth)) = todo.pop() {
            if count.is_multiple_of(4096) && cancelled() {
                return Err(ImportError::Cancelled);
            }
            let id = count as u32;
            count += 1;
            let name = v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let snps = v.get("snps").and_then(|x| x.as_str()).unwrap_or("");
            let names = yfull_names(snps);
            // SNPs of the branch: each comma-separated group is one SNP with its synonyms.
            let groups = snps.split(',').filter(|g| !g.trim().is_empty()).count() as u32;
            n.execute(params![
                id,
                parent,
                name,
                depth,
                groups,
                age(v.get("formed")),
                age(v.get("formedlowage")),
                age(v.get("formedhighage")),
                age(v.get("tmrca")),
                age(v.get("tmrcalowage")),
                age(v.get("tmrcahighage")),
            ])?;
            for nm in &names {
                s.execute(params![nm, id])?;
            }
            if let Some(ch) = v.get("children").and_then(|c| c.as_array()) {
                for c in ch.iter().rev() {
                    todo.push((c, Some(id), depth + 1));
                }
            }
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX snp_name ON snp(name); CREATE INDEX node_parent ON node(parent);")?;
    Ok(count)
}

/// One line of the YBrowse VCF: position, ancestral and derived allele and the names.
pub fn parse_ybrowse_line(line: &str) -> Option<(u32, u8, u8, String)> {
    if line.starts_with('#') {
        return None;
    }
    let mut f = line.split('\t');
    let chrom = f.next()?;
    if !(chrom == "chrY" || chrom == "Y") {
        return None;
    }
    let pos: u32 = f.next()?.parse().ok()?;
    let names = f.next()?.trim();
    let r = crate::postable::base_code(f.next()?)?;
    let a = crate::postable::base_code(f.next()?)?;
    let info = f.nth(2)?;
    let aa = info.split(';').find_map(|kv| kv.strip_prefix("AA=")).and_then(crate::postable::base_code)?;
    let (anc, der) = if aa == r {
        (r, a)
    } else if aa == a {
        (a, r)
    } else {
        return None;
    };
    if names.is_empty() || names == "." {
        return None;
    }
    Some((pos, anc, der, names.to_string()))
}

/// Import the YBrowse VCF into `ysnp` (GRCh38 position, alleles, names separated by commas).
pub fn import_ybrowse(conn: &mut Connection, path: &Path, on_progress: &mut dyn FnMut(u64), cancelled: &dyn Fn() -> bool) -> Result<u64, ImportError> {
    conn.execute_batch("CREATE TABLE ysnp(pos INTEGER NOT NULL, anc INTEGER NOT NULL, der INTEGER NOT NULL, names TEXT NOT NULL);")?;
    let tx = conn.transaction()?;
    let mut rows = 0u64;
    let mut seen_header = false;
    let mut stop = false;
    {
        let mut ins = tx.prepare("INSERT INTO ysnp VALUES(?1, ?2, ?3, ?4)")?;
        let mut err: Option<rusqlite::Error> = None;
        crate::bgzf::for_each_line(path, on_progress, &mut |line| {
            if line.starts_with("#CHROM") {
                seen_header = true;
            }
            if let Some((pos, anc, der, names)) = parse_ybrowse_line(line) {
                if let Err(e) = ins.execute(params![pos, anc, der, names]) {
                    err = Some(e);
                    return false;
                }
                rows += 1;
                if rows.is_multiple_of(100_000) && cancelled() {
                    stop = true;
                    return false;
                }
            }
            true
        })?;
        if let Some(e) = err {
            return Err(e.into());
        }
    }
    if stop {
        return Err(ImportError::Cancelled);
    }
    if !seen_header || rows == 0 {
        return Err(ImportError::Format("the YBrowse SNP list"));
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX ysnp_pos ON ysnp(pos);")?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mt_tokens() {
        assert_eq!(parse_mt_token("A2706G"), Some(MtMutation { pos: 2706, anc: 0, der: 2, back: 0, unstable: false }));
        assert_eq!(parse_mt_token("C5178a"), Some(MtMutation { pos: 5178, anc: 1, der: 0, back: 0, unstable: false }));
        assert_eq!(parse_mt_token("(C64T)"), Some(MtMutation { pos: 64, anc: 1, der: 3, back: 0, unstable: true }));
        assert_eq!(parse_mt_token("A263G!"), Some(MtMutation { pos: 263, anc: 0, der: 2, back: 1, unstable: false }));
        assert_eq!(parse_mt_token("T16519C!!"), Some(MtMutation { pos: 16519, anc: 3, der: 1, back: 2, unstable: false }));
        assert_eq!(parse_mt_token("A249d"), None);
        assert_eq!(parse_mt_token("8281-8289d"), None);
        assert_eq!(parse_mt_token("2156.1A"), None);
    }

    /// A few rows shaped like the PhyloTree page (names over two rows, mutations beside them).
    pub const SAMPLE: &str = r#"<html><table>
<tr><td colspan=3>PhyloTree.org - mtDNA tree Build 17</td></tr>
<tr><td>&nbsp;</td><td colspan=24>&nbsp;</td><td>Example accessions</td></tr>
<tr><td rowspan=2>mt-MRCA (RSRS)</td><td>&nbsp;</td></tr>
<tr><td>&nbsp;</td></tr>
<tr><td rowspan=2>L0</td><td>G263A C1048T</td><td>&nbsp;</td></tr>
<tr><td>&nbsp;</td></tr>
<tr><td>&nbsp;</td><td rowspan=2>L0a</td><td>&nbsp;C146T (C64T)&nbsp;</td></tr>
<tr><td>&nbsp;</td></tr>
<tr><td>&nbsp;</td><td>&nbsp;</td><td>&nbsp;</td><td>A200G</td></tr>
<tr><td rowspan=2>L1'2'3'4'5'6</td><td>A2758G</td></tr>
<tr><td>&nbsp;</td></tr>
</table></html>"#;

    #[test]
    fn phylotree_page() {
        // Too small for the real-tree check: parse the grid directly.
        let cells = grid(SAMPLE);
        assert!(cells.iter().any(|c| c.2 == "L0a" && c.1 == 1 && c.3 == 2));
        let mut html = SAMPLE.to_string();
        // Repeat a sibling 100 times so the size check passes.
        let extra: String = (0..120).map(|i| format!("<tr><td rowspan=2>X{i}</td><td>A{}G</td></tr><tr><td>&nbsp;</td></tr>\n", 3000 + i)).collect();
        html = html.replace("</table>", &format!("{extra}</table>"));
        let nodes = parse_phylotree(&html).unwrap();
        let by = |n: &str| nodes.iter().find(|x| x.name == n).unwrap().clone();
        assert_eq!(by("L0").parent, Some(0));
        assert_eq!(by("L0").depth, 1);
        assert_eq!(by("L0a").parent, Some(by("L0").id));
        assert_eq!(by("L0a").muts, "C146T (C64T)");
        let unnamed = nodes.iter().find(|x| x.muts == "A200G").unwrap();
        assert_eq!(unnamed.name, "");
        assert_eq!(unnamed.parent, Some(by("L0a").id));
        assert_eq!(by("L1'2'3'4'5'6").parent, Some(0));
        assert_eq!(by("X5").parent, Some(0));
    }

    #[test]
    fn ybrowse_lines() {
        let l = "chrY\t20577481\tM269,MF53029,PF6517\tC\tT\t0\tPASS\tDP=100;NS=2;AA=T;HG=\"R1b\"\tGT:PL\t0/0\t1/1";
        assert_eq!(parse_ybrowse_line(l), Some((20577481, 3, 1, "M269,MF53029,PF6517".into())));
        let l = "chrY\t12910796\tM253\tC\tT\t0\tPASS\tDP=100;AA=C;HG=\"I1\"\tGT:PL\t0/0\t1/1";
        assert_eq!(parse_ybrowse_line(l), Some((12910796, 1, 3, "M253".into())));
        assert_eq!(parse_ybrowse_line("chrY\t5\tX1\tC\tT\t0\tPASS\tAA=G\tGT"), None);
    }

    #[test]
    fn yfull_name_lists() {
        assert_eq!(yfull_names("M269/PF6517, L265 ,"), vec!["M269", "PF6517", "L265"]);
    }
}
