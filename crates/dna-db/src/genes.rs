//! Gene coordinates (NCBI RefSeq genes, as published by UCSC as `refGene`), to know in
//! which gene a predicted variant falls.

use rusqlite::Connection;
use std::collections::HashMap;

pub struct GeneIndex {
    /// chrom -> (start, end, symbol), sorted by start.
    by_chrom: HashMap<u8, Vec<(u32, u32, String)>>,
    /// Longest gene per chromosome, to bound the search.
    longest: HashMap<u8, u32>,
    /// symbol -> chromosome, start, end.
    by_symbol: HashMap<String, (u8, u32, u32)>,
}

impl GeneIndex {
    pub fn load(c: &Connection) -> rusqlite::Result<GeneIndex> {
        let mut by_chrom: HashMap<u8, Vec<(u32, u32, String)>> = HashMap::new();
        let mut st = c.prepare("SELECT chrom, start, end, symbol FROM gene ORDER BY chrom, start")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, u8>(0)?, r.get::<_, u32>(1)?, r.get::<_, u32>(2)?, r.get::<_, String>(3)?)))?;
        for row in rows {
            let (c, s, e, g) = row?;
            by_chrom.entry(c).or_default().push((s, e, g));
        }
        let longest = by_chrom.iter().map(|(c, v)| (*c, v.iter().map(|(s, e, _)| e - s).max().unwrap_or(0))).collect();
        let mut by_symbol = HashMap::new();
        // By chromosome: a gene of both pseudo-autosomal regions is placed on X, every time.
        let mut chroms: Vec<_> = by_chrom.iter().collect();
        chroms.sort_by_key(|(c, _)| **c);
        for (c, v) in chroms {
            for (s, e, g) in v {
                by_symbol.entry(g.clone()).or_insert((*c, *s, *e));
            }
        }
        Ok(GeneIndex { by_chrom, longest, by_symbol })
    }

    /// Where a gene is (the span on the lowest chromosome, X before Y).
    pub fn locate(&self, symbol: &str) -> Option<(u8, u32, u32)> {
        self.by_symbol.get(symbol).copied()
    }

    /// Genes whose span contains the position (1-based).
    pub fn at(&self, chrom: u8, pos: u32) -> Vec<&str> {
        let Some(v) = self.by_chrom.get(&chrom) else { return vec![] };
        let longest = self.longest.get(&chrom).copied().unwrap_or(0);
        let from = v.partition_point(|(s, _, _)| *s + longest < pos);
        let to = v.partition_point(|(s, _, _)| *s <= pos);
        let mut out: Vec<&str> = v[from..to].iter().filter(|(_, e, _)| *e >= pos).map(|(_, _, g)| g.as_str()).collect();
        out.sort();
        out.dedup();
        out
    }
}

/// Import UCSC `refGene.txt.gz` into the `gene` table: one span per symbol and chromosome.
pub fn import_refgene(conn: &mut Connection, path: &std::path::Path) -> Result<u64, crate::import::ImportError> {
    conn.execute_batch("CREATE TABLE gene(chrom INTEGER NOT NULL, start INTEGER NOT NULL, end INTEGER NOT NULL, symbol TEXT NOT NULL);")?;
    let mut spans: HashMap<(u8, String), (u32, u32)> = HashMap::new();
    let mut ok = false;
    crate::bgzf::for_each_line(path, &mut |_| {}, &mut |line| {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 13 {
            return true;
        }
        let (Some(chrom), Ok(start), Ok(end)) = (dna_core::Chrom::parse(c[2]), c[4].parse::<u32>(), c[5].parse::<u32>()) else {
            return true;
        };
        ok = true;
        // UCSC starts are 0-based.
        let e = spans.entry((chrom.index(), c[12].to_string())).or_insert((start + 1, end));
        e.0 = e.0.min(start + 1);
        e.1 = e.1.max(end);
        true
    })?;
    if !ok {
        return Err(crate::import::ImportError::Format("refGene"));
    }
    let tx = conn.transaction()?;
    {
        let mut ins = tx.prepare("INSERT INTO gene VALUES(?1, ?2, ?3, ?4)")?;
        for ((c, g), (s, e)) in &spans {
            ins.execute(rusqlite::params![c, s, e, g])?;
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX gene_pos ON gene(chrom, start);")?;
    Ok(spans.len() as u64)
}

#[cfg(test)]
mod tests {
    #[test]
    fn overlapping_genes() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE gene(chrom INTEGER, start INTEGER, end INTEGER, symbol TEXT);
             INSERT INTO gene VALUES (1, 100, 5000, 'BIG'), (1, 200, 300, 'SMALL'), (1, 6000, 7000, 'FAR'), (2, 1, 10, 'TWO');",
        )
        .unwrap();
        let g = super::GeneIndex::load(&c).unwrap();
        assert_eq!(g.at(1, 250), vec!["BIG", "SMALL"]);
        assert_eq!(g.at(1, 4000), vec!["BIG"]);
        assert!(g.at(1, 5500).is_empty());
        assert_eq!(g.at(2, 5), vec!["TWO"]);
        // The first and the last base of a gene are in it.
        assert_eq!(g.at(1, 100), vec!["BIG"]);
        assert_eq!(g.at(1, 6000), vec!["FAR"]);
        assert_eq!(g.at(1, 7000), vec!["FAR"]);
    }

    #[test]
    fn pseudo_autosomal_gene_is_on_x() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE gene(chrom INTEGER, start INTEGER, end INTEGER, symbol TEXT);
             INSERT INTO gene VALUES (24, 624344, 659411, 'SHOX'), (23, 624344, 659411, 'SHOX'), (1, 1, 2, 'A'), (2, 1, 2, 'B'), (3, 1, 2, 'C');",
        )
        .unwrap();
        // The order of a HashMap changes from one to the next.
        for _ in 0..20 {
            assert_eq!(super::GeneIndex::load(&c).unwrap().locate("SHOX"), Some((23, 624344, 659411)));
        }
    }
}
