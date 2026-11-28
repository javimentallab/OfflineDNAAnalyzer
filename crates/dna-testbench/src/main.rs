//! Banco de pruebas. Órdenes:
//!
//! ```text
//! cargo run -p dna-testbench --release -- prepare
//! cargo run -p dna-testbench --release -- run [--imputed] [--people HG00096,NA12878] [--formats 23andme,vcf37] [--sections health,drugs | --except ancestry]
//! cargo run -p dna-testbench --release -- formats [--formats vcf37,vcf38]
//! cargo run -p dna-testbench --release -- report
//! ```
//!
//! `prepare` baja lo necesario y escribe los ficheros; `run` pasa los ficheros por los
//! apartados y guarda los resultados en `testdata/public/testbench/out/`; `report` escribe
//! `testdata/testbench/INFORME.md` con lo guardado.

use dna_testbench::{accuracy, formats, paths, people, prepare, report};
use std::time::Instant;

fn arg_list(args: &[String], name: &str) -> Option<Vec<String>> {
    let i = args.iter().position(|a| a == name)?;
    Some(args.get(i + 1)?.split(',').map(str::to_string).collect())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let log = |s: &str| eprintln!("{s}");
    match args.first().map(String::as_str) {
        Some("prepare") => match prepare::prepare(&log) {
            Ok(st) => println!("{}", serde_json::to_string_pretty(&st).unwrap()),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
        Some("run") => {
            let Some(store) = paths::store_view() else {
                eprintln!("no hay bases instaladas");
                std::process::exit(1);
            };
            let Some(all) = people::saved() else {
                eprintln!("falta `prepare`");
                std::process::exit(1);
            };
            let want_people = arg_list(&args, "--people");
            let want_formats = arg_list(&args, "--formats");
            let want_sections = arg_list(&args, "--sections");
            let except = arg_list(&args, "--except").unwrap_or_default();
            let only: Option<Vec<&str>> = match &want_sections {
                Some(v) => Some(v.iter().map(String::as_str).collect()),
                None if !except.is_empty() => Some(dna_testbench::run::SECTIONS.iter().copied().filter(|s| !except.iter().any(|e| e == s)).collect()),
                None => None,
            };
            let imputed = args.iter().any(|a| a == "--imputed");
            std::fs::create_dir_all(paths::out_dir()).unwrap();
            for p in all.iter().filter(|p| want_people.as_ref().is_none_or(|w| w.contains(&p.sample))) {
                for f in formats::ALL.into_iter().filter(|f| want_formats.as_ref().is_none_or(|w| w.iter().any(|x| x == f.key()))) {
                    let t = Instant::now();
                    let res = report::run_file(p, f, &store, imputed, only.as_deref());
                    let out = report::out_path(&p.sample, f, imputed);
                    // Con una parte de los apartados, se suma a lo que ya hubiera guardado.
                    let mut merged = res.clone();
                    if only.is_some()
                        && let Some(old) = std::fs::read(&out).ok().and_then(|b| serde_json::from_slice::<report::FileResult>(&b).ok())
                    {
                        for sr in old.sections {
                            if !merged.sections.iter().any(|x| x.section == sr.section) {
                                merged.sections.push(sr);
                            }
                        }
                        let order = |n: &str| dna_testbench::run::SECTIONS.iter().position(|x| *x == n).unwrap_or(99);
                        merged.sections.sort_by_key(|x| order(&x.section));
                    }
                    std::fs::write(&out, serde_json::to_vec(&merged).unwrap()).unwrap();
                    let errs: Vec<String> = res.sections.iter().filter_map(|s| s.error.as_ref().map(|e| format!("{}: {e}", s.section))).collect();
                    let times: Vec<String> = res.sections.iter().map(|s| format!("{} {:.0}s", s.section, s.seconds)).collect();
                    eprintln!("{} {} {}: {:.0} s [{}] {}", p.sample, f.key(), if imputed { "imputado" } else { "leído" }, t.elapsed().as_secs_f64(), times.join(", "), errs.join(" | "));
                }
            }
        }
        Some("formats") => {
            // Vuelve a escribir los ficheros desde la verdad guardada, sin bajar nada.
            let (Some(store), Some(all)) = (paths::store_view(), people::saved()) else {
                eprintln!("falta `prepare` o no hay bases");
                std::process::exit(1);
            };
            let want = arg_list(&args, "--formats");
            let chain = dna_db::liftover::Liftover::load(&store.open("chain_grch37_38").ok().flatten().expect("chain_grch37_38")).expect("chain_grch37_38");
            for p in &all {
                let rows = dna_testbench::truth::read(&dna_testbench::truth::path(&p.sample)).expect("verdad");
                for f in formats::ALL.into_iter().filter(|f| want.as_ref().is_none_or(|w| w.iter().any(|x| x == f.key()))) {
                    std::fs::write(formats::path(&p.sample, f), formats::render(p, f, &rows, Some(&chain))).unwrap();
                }
                eprintln!("{}", p.sample);
            }
        }
        Some("accuracy") => {
            let Some(store) = paths::store_view() else {
                eprintln!("no hay bases instaladas");
                std::process::exit(1);
            };
            let rest = &args[1..];
            let r = match rest.first().map(String::as_str) {
                Some("ancestry") => accuracy::ancestry::run(&store, rest),
                Some("ancestry-formats") => accuracy::ancestry::run_formats(&store, rest),
                Some("ancient") => accuracy::ancient::run(&store, rest),
                Some("archaic") => accuracy::archaic::run(&store, rest),
                Some("haplo") => accuracy::haplo::run(&store, rest),
                Some("files") => accuracy::files::run(&store, rest),
                Some("chip-sites") => accuracy::files::sites(&store, rest),
                Some("getrm-files") => accuracy::getrm::run(&store, rest),
                Some("cpic-export") => accuracy::getrm::export_cpic(&store),
                Some("bench-chip-sites") => prepare::chip_sites(&store).map(|r| eprintln!("{} posiciones autosómicas del chip en {}", r.len(), prepare::chip_sites_path().display())),
                Some("kgfam") => accuracy::kgfam::run(&store, rest),
                Some("impute") => accuracy::impute::run(&store, rest),
                Some("pairs") => accuracy::filefam::pairs(&store, rest),
                Some("trio") => accuracy::filefam::trio(&store, rest),
                Some("rsid-elsewhere") => accuracy::rsid_elsewhere::run(&store, rest),
                _ => Err(std::io::Error::other("uso: accuracy ancestry | ancestry-formats | ancient | archaic | haplo | files | chip-sites | getrm-files | cpic-export | bench-chip-sites | kgfam | impute | pairs | trio | rsid-elsewhere")),
            };
            if let Err(e) = r {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        Some("report") => match report::write_report() {
            Ok(p) => println!("{}", p.display()),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
        _ => {
            eprintln!("uso: dna-testbench prepare | run [--imputed] [--people A,B] [--formats 23andme,vcf37] [--sections health,drugs] | report");
            std::process::exit(2);
        }
    }
}
