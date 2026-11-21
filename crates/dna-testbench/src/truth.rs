//! Los genotipos de verdad de cada persona en las posiciones del chip (GRCh37), tal como
//! salen de 1000 Genomes. De aquí se escriben todos los formatos y con esto se comparan los
//! resultados.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Una posición del chip con el genotipo de la persona.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// 1-22, 23 = X, 24 = Y, 25 = MT.
    pub chrom: u8,
    /// GRCh37 (MT: rCRS).
    pub pos: u32,
    pub rsid: Option<u32>,
    /// Identificador interno de 23andMe (`i4001200`) cuando no hay rsid.
    pub internal: Option<u32>,
    pub reference: char,
    pub alt: char,
    /// Letras leídas: dos (diploide), una (X e Y de hombre, MT) o ninguna (sin lectura).
    pub gt: String,
}

impl Row {
    pub fn chrom_name(&self) -> &'static str {
        const N: [&str; 26] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "X", "Y", "MT"];
        N.get(self.chrom as usize).copied().unwrap_or("0")
    }

    /// `rs123`, `i4001200` o `.`.
    pub fn id(&self) -> String {
        match (self.rsid, self.internal) {
            (Some(n), _) => format!("rs{n}"),
            (None, Some(n)) => format!("i{n}"),
            _ => ".".into(),
        }
    }

    /// Copias del alelo alternativo, si hay lectura (haploide: 0 o 1).
    pub fn alt_copies(&self) -> Option<u8> {
        if self.gt.is_empty() {
            return None;
        }
        Some(self.gt.chars().filter(|&c| c == self.alt).count() as u8)
    }
}

pub fn path(sample: &str) -> PathBuf {
    crate::paths::truth_dir().join(format!("{sample}.tsv"))
}

pub fn write(p: &Path, rows: &[Row]) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut w = BufWriter::new(std::fs::File::create(p)?);
    writeln!(w, "#chrom\tpos37\trsid\tref\talt\tgenotype")?;
    for r in rows {
        let rs = r.id();
        let gt = if r.gt.is_empty() { "--" } else { &r.gt };
        writeln!(w, "{}\t{}\t{rs}\t{}\t{}\t{gt}", r.chrom, r.pos, r.reference, r.alt)?;
    }
    w.flush()
}

pub fn read(p: &Path) -> std::io::Result<Vec<Row>> {
    let mut out = Vec::new();
    for line in BufReader::new(std::fs::File::open(p)?).lines() {
        let line = line?;
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 6 {
            continue;
        }
        let ch = |s: &str| s.chars().next().unwrap_or('N');
        out.push(Row {
            chrom: c[0].parse().unwrap_or(0),
            pos: c[1].parse().unwrap_or(0),
            rsid: c[2].strip_prefix("rs").and_then(|n| n.parse().ok()),
            internal: c[2].strip_prefix('i').and_then(|n| n.parse().ok()),
            reference: ch(c[3]),
            alt: ch(c[4]),
            gt: if c[5] == "--" { String::new() } else { c[5].to_string() },
        });
    }
    Ok(out)
}

/// Por rsid, para buscar rápido lo que el fichero debería leer en una posición.
pub fn by_rsid(rows: &[Row]) -> HashMap<u32, &Row> {
    rows.iter().filter_map(|r| r.rsid.map(|n| (n, r))).collect()
}
