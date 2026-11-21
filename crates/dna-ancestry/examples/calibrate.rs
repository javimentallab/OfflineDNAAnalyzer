//! Developer tool: how often is a component of the ancestry analysis right? (see
//! `dna_ancestry::calibrate` and `docs/ancestry-calibration.md`).
//!
//! cargo run --release -p dna-ancestry --example calibrate -- <data dir> <chip file> <out csv> <base> [people per component] [mixed cases] [seed]
//!     <base>: kg, hgdp, sgdp, ho (AADR Human Origins) or ebc (Estonian Biocentre with it).
//!     Appends one line per component found to <out csv> (header written if it is new).
//! cargo run --release -p dna-ancestry --example calibrate -- <data dir> <chip file> export <out dir> POP:N,POP:N...
//!     Writes the first N people of each 1000 Genomes population as 23andMe-style files (GRCh37).
//! The data folder and the chip file are only read.
use dna_ancestry::calibrate::{self, Options, Reading};
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("usage: calibrate <data dir> <chip file> <out csv> <kg|hgdp|sgdp|ho|ebc> [people per component] [mixed cases] [seed]");
        std::process::exit(2);
    }
    let store = dna_db::Store::new(&a[1]).unwrap();
    let chip = calibrate::open_chip(std::path::Path::new(&a[2])).unwrap();
    let chip = calibrate::chip_of(&chip, &store).unwrap();
    if a[3] == "export" {
        // calibrate <data dir> <chip file> export <out dir> POP:N,POP:N...
        let picks: Vec<(String, usize)> = a[5].split(',').map(|x| { let f: Vec<&str> = x.split(':').collect(); (f[0].to_string(), f[1].parse().unwrap()) }).collect();
        let picks: Vec<(&str, usize)> = picks.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        calibrate::kg_export(&store, &chip, std::path::Path::new(&a[4]), &picks).unwrap();
        return;
    }
    let mut opts = Options::default();
    if let Some(x) = a.get(5) {
        opts.per_group = x.parse().unwrap();
    }
    if let Some(x) = a.get(6) {
        opts.mixed = x.parse().unwrap();
    }
    if let Some(x) = a.get(7) {
        opts.seed = x.parse().unwrap();
    }
    let new = !std::path::Path::new(&a[3]).exists();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&a[3]).unwrap();
    if new {
        writeln!(file, "{}", Reading::csv_header()).unwrap();
    }
    let mut n = 0usize;
    let mut write = |r: &Reading| {
        writeln!(file, "{}", r.csv()).unwrap();
        file.flush().unwrap();
        n += 1;
    };
    let result = match a[4].as_str() {
        "kg" => calibrate::kg(&store, &chip, &opts, &mut write),
        "hgdp" => calibrate::counts(&store, "hgdp", &chip, &opts, &mut write),
        "sgdp" => calibrate::counts(&store, "sgdp", &chip, &opts, &mut write),
        "ho" => calibrate::people(&store, false, &chip, &opts, &mut write),
        "ebc" => calibrate::people(&store, true, &chip, &opts, &mut write),
        other => panic!("unknown base {other}"),
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
    eprintln!("{n} readings written");
}
