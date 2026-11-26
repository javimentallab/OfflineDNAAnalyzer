//! Moving positions from one reference build to another with UCSC chain files.
//! Only same-strand blocks are used: the few inverted ones would also flip the alleles.

use rusqlite::Connection;
use std::collections::HashMap;

/// Import a `.over.chain.gz` into the `block` table (1-based starts).
pub fn import_chain(conn: &mut Connection, path: &std::path::Path) -> Result<u64, crate::import::ImportError> {
    conn.execute_batch(
        "CREATE TABLE block(from_chrom INTEGER NOT NULL, from_start INTEGER NOT NULL, size INTEGER NOT NULL,
                            to_chrom INTEGER NOT NULL, to_start INTEGER NOT NULL);",
    )?;
    let mut blocks: Vec<(u8, u32, u32, u8, u32)> = Vec::new();
    let mut cur: Option<(u8, u32, u8, u32)> = None; // from chrom, from pos, to chrom, to pos (0-based)
    let mut seen = false;
    crate::bgzf::for_each_line(path, &mut |_| {}, &mut |line| {
        if let Some(h) = line.strip_prefix("chain ") {
            seen = true;
            let f: Vec<&str> = h.split_whitespace().collect();
            // score tName tSize tStrand tStart tEnd qName qSize qStrand qStart qEnd id
            cur = None;
            if f.len() >= 11 && f[3] == "+" && f[8] == "+" {
                if let (Some(tc), Some(qc), Ok(ts), Ok(qs)) =
                    (dna_core::Chrom::parse(f[1]), dna_core::Chrom::parse(f[6]), f[4].parse::<u32>(), f[9].parse::<u32>())
                {
                    cur = Some((tc.index(), ts, qc.index(), qs));
                }
            }
            return true;
        }
        let Some((tc, tp, qc, qp)) = cur.as_mut() else { return true };
        let n: Vec<u32> = line.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if n.is_empty() {
            return true;
        }
        blocks.push((*tc, *tp + 1, n[0], *qc, *qp + 1));
        if n.len() == 3 {
            *tp += n[0] + n[1];
            *qp += n[0] + n[2];
        } else {
            cur = None;
        }
        true
    })?;
    if !seen {
        return Err(crate::import::ImportError::Format("chain file"));
    }
    let tx = conn.transaction()?;
    {
        let mut ins = tx.prepare("INSERT INTO block VALUES(?1, ?2, ?3, ?4, ?5)")?;
        for b in &blocks {
            ins.execute(rusqlite::params![b.0, b.1, b.2, b.3, b.4])?;
        }
    }
    tx.commit()?;
    conn.execute_batch("CREATE INDEX block_from ON block(from_chrom, from_start);")?;
    Ok(blocks.len() as u64)
}

pub struct Liftover {
    by_chrom: HashMap<u8, Vec<(u32, u32, u8, u32)>>,
}

impl Liftover {
    pub fn load(c: &Connection) -> rusqlite::Result<Liftover> {
        let mut by_chrom: HashMap<u8, Vec<(u32, u32, u8, u32)>> = HashMap::new();
        let mut st = c.prepare("SELECT from_chrom, from_start, size, to_chrom, to_start FROM block ORDER BY from_chrom, from_start")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, u8>(0)?, r.get::<_, u32>(1)?, r.get::<_, u32>(2)?, r.get::<_, u8>(3)?, r.get::<_, u32>(4)?)))?;
        for row in rows {
            let (fc, fs, size, tc, ts) = row?;
            by_chrom.entry(fc).or_default().push((fs, size, tc, ts));
        }
        Ok(Liftover { by_chrom })
    }

    /// The position on the other build, if it falls inside an aligned block.
    pub fn map(&self, chrom: u8, pos: u32) -> Option<(u8, u32)> {
        let v = self.by_chrom.get(&chrom)?;
        let i = v.partition_point(|(s, _, _, _)| *s <= pos);
        let (s, size, tc, ts) = *v.get(i.checked_sub(1)?)?;
        (pos < s + size).then(|| (tc, ts + (pos - s)))
    }

    /// The same blocks the other way round (from the target build back to the source one).
    /// Where two blocks reach the same target position, a position mapped back is kept only
    /// when it maps forward to where it came from (`map_back`).
    pub fn inverse(&self) -> Liftover {
        let mut by_chrom: HashMap<u8, Vec<(u32, u32, u8, u32)>> = HashMap::new();
        for (&fc, blocks) in &self.by_chrom {
            for &(fs, size, tc, ts) in blocks {
                by_chrom.entry(tc).or_default().push((ts, size, fc, fs));
            }
        }
        for v in by_chrom.values_mut() {
            v.sort();
        }
        Liftover { by_chrom }
    }

    /// With the inverse of a chain: the position on the source build, only when the chain
    /// maps it back to `pos` (`forward` is the chain this one was made from).
    pub fn map_back(&self, forward: &Liftover, chrom: u8, pos: u32) -> Option<(u8, u32)> {
        let (c, p) = self.map(chrom, pos)?;
        (forward.map(c, p) == Some((chrom, pos))).then_some((c, p))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn maps_inside_blocks_only() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("c.chain.gz");
        let mut e = flate2::write::GzEncoder::new(std::fs::File::create(&p).unwrap(), flate2::Compression::fast());
        // Block 1: from 100..110 -> 200..210; gap 5 in source, 7 in target; block 2: 10 long.
        e.write_all(b"chain 1 chr1 1000 + 99 125 chr1 1000 + 199 227 1\n10\t5\t7\n10\n\n").unwrap();
        e.write_all(b"chain 1 chr2 1000 + 0 10 chr2 1000 - 0 10 2\n10\n").unwrap();
        e.finish().unwrap();
        let mut c = rusqlite::Connection::open_in_memory().unwrap();
        assert_eq!(super::import_chain(&mut c, &p).unwrap(), 2);
        let l = super::Liftover::load(&c).unwrap();
        assert_eq!(l.map(1, 100), Some((1, 200)));
        assert_eq!(l.map(1, 109), Some((1, 209)));
        assert_eq!(l.map(1, 112), None, "in the gap");
        assert_eq!(l.map(1, 115), Some((1, 217)));
        assert_eq!(l.map(2, 5), None, "inverted chains are skipped");
    }
}
