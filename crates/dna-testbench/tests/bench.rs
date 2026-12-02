//! Pruebas del banco con genomas públicos de 1000 Genomes.
//!
//! Requisitos: `cargo run -p dna-testbench -- prepare` (ficheros en
//! `testdata/public/testbench/`) y, salvo para la de los ficheros, las bases instaladas en el
//! programa (se leen en solo lectura). Todas van marcadas `#[ignore]`: sin ficheros o sin las
//! bases que pide, una prueba lanzada falla diciendo qué falta (no se da por buena sin
//! comprobar nada).
//!
//! ```text
//! cargo test -p dna-testbench -- --ignored ficheros             # ficheros contra 1000 Genomes
//! cargo test -p dna-testbench --release -- --ignored --test-threads=1   # todos los apartados
//! cargo test -p dna-testbench --release -- --ignored haplogrupos        # uno solo
//! ```
//!
//! En `--release` conviene quitar el LTO del perfil (tarda mucho en enlazar):
//! `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`. En el perfil de
//! desarrollo los crates del programa van con `opt-level = 1` y Ascendencia tarda unos 4 min
//! por fichero.

use dna_core::{Chrom, Genome, Genotype};
use dna_testbench::checks::{self, Expect, Finding, Level, Trees};
use dna_testbench::formats::{self, Fmt};
use dna_testbench::people::{self, Person};
use dna_testbench::report::{self, FileResult};
use dna_testbench::{i18n, paths, truth};
use std::sync::Mutex;

fn prepared() -> Vec<Person> {
    let p = people::saved();
    let ok = p.as_ref().is_some_and(|v| v.iter().all(|x| formats::ALL.iter().all(|f| formats::path(&x.sample, *f).exists())));
    assert!(ok, "faltan los ficheros del banco en {} (cargo run -p dna-testbench -- prepare)", paths::bench_dir().display());
    p.unwrap_or_default()
}

/// Las letras de un genotipo leído, ordenadas, con los haploides repetidos como en el chip.
fn letters(g: &Genotype) -> String {
    let mut v: Vec<String> = g.alleles().iter().map(|a| a.as_str().to_string()).collect();
    v.sort();
    v.concat()
}

fn truth_letters(r: &truth::Row) -> String {
    let mut v: Vec<char> = r.gt.chars().collect();
    v.sort();
    v.into_iter().collect()
}

/// Cada fichero se lee con el formato, el ensamblaje y el sexo correctos, y lee exactamente
/// los genotipos de 1000 Genomes (comprueba la herramienta y los lectores).
#[test]
#[ignore = "necesita los ficheros del banco (prepare)"]
fn ficheros_iguales_a_1000_genomes() {
    let people = prepared();
    let mut bad = Vec::new();
    for p in &people {
        let rows = truth::read(&truth::path(&p.sample)).unwrap();
        assert!(rows.len() > 500_000, "{}: solo {} posiciones", p.sample, rows.len());
        for f in formats::ALL {
            let g = Genome::open(&formats::path(&p.sample, f)).unwrap_or_else(|e| panic!("{} {}: {e}", p.sample, f.key()));
            if g.format != f.expected_format() {
                bad.push(format!("{} {}: formato {:?}", p.sample, f.key(), g.format));
            }
            if g.build != f.expected_build() {
                bad.push(format!("{} {}: ensamblaje {:?}", p.sample, f.key(), g.build));
            }
            let sex = if p.is_male() { dna_core::Sex::Male } else { dna_core::Sex::Female };
            if g.sex != sex {
                bad.push(format!("{} {}: sexo {:?} (1000 Genomes: {})", p.sample, f.key(), g.sex, p.sex));
            }
            if g.report.skipped > 0 {
                bad.push(format!("{} {}: {} líneas no entendidas", p.sample, f.key(), g.report.skipped));
            }
            if f == Fmt::Vcf38 {
                continue;
            }
            let mut wrong = 0;
            // In chips, the three mitochondrial probes that read the base next to them
            // (`dna_core::mt::MISREAD_PROBES`, at 300, 16179 and 16180 of build 37) are read as
            // no call on purpose: 1000 Genomes' base is not expected there.
            let misread = |r: &truth::Row| f != Fmt::Vcf37 && r.chrom == 25 && [300, 16179, 16180].contains(&r.pos);
            for r in rows.iter().filter(|r| (f.has_y_mt() || r.chrom <= 23) && !r.gt.is_empty() && !misread(r)) {
                let chrom = match r.chrom {
                    23 => Chrom::X,
                    24 => Chrom::Y,
                    25 => Chrom::MT,
                    n => Chrom::autosome(n).unwrap(),
                };
                let got = g.at(chrom, r.pos).first().map(|v| letters(&v.genotype)).unwrap_or_default();
                let mut want = truth_letters(r);
                if r.gt.len() == 1 && got.len() == 2 {
                    want = format!("{want}{want}");
                }
                if got != want {
                    wrong += 1;
                    if wrong <= 3 {
                        bad.push(format!("{} {} {}:{}: lee «{got}», 1000 Genomes «{}»", p.sample, f.key(), r.chrom_name(), r.pos, r.gt));
                    }
                }
            }
            if wrong > 3 {
                bad.push(format!("{} {}: {wrong} posiciones distintas en total", p.sample, f.key()));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

struct Bench {
    store: dna_db::Store,
    people: Vec<Person>,
    expects: Vec<Expect>,
    trees: Trees,
}

fn bench() -> Bench {
    let people = prepared();
    let store = paths::store_view().expect("no hay bases instaladas");
    let trees = Trees::load(&store);
    let expects = checks::expectations(&store, &people, &trees);
    Bench { store, people, expects, trees }
}

/// Pasa un apartado por todas las personas y formatos (4 personas a la vez) y comprueba.
fn section_test(section: &str, needs: &[&str], imputed: bool) {
    let b = bench();
    let missing: Vec<&&str> = needs.iter().filter(|id| !b.store.is_current(id)).collect();
    assert!(missing.is_empty(), "faltan las bases {missing:?}");
    let findings: Mutex<Vec<Finding>> = Mutex::new(Vec::new());
    // Ascendencia tarda minutos por fichero: solo 23andMe y VCF GRCh38 (el otro camino).
    let formats: Vec<Fmt> = if imputed {
        vec![Fmt::TwentyThree]
    } else if section == "ancestry" {
        vec![Fmt::TwentyThree, Fmt::Vcf38]
    } else {
        formats::ALL.to_vec()
    };
    let only = [section];
    let work: Vec<&Person> = b.people.iter().collect();
    for chunk in work.chunks(4) {
        std::thread::scope(|s| {
            for p in chunk {
                let (b, findings, formats) = (&b, &findings, &formats);
                s.spawn(move || {
                    let e = b.expects.iter().find(|e| e.sample == p.sample).unwrap();
                    let rows = truth::read(&truth::path(&p.sample)).unwrap_or_default();
                    let results: Vec<FileResult> = formats.iter().map(|f| report::run_file(p, *f, &b.store, imputed, Some(&only))).collect();
                    // El comprobador de traducciones no se comparte entre hilos: uno por persona.
                    let ck = i18n::Checker::new();
                    let mut out = Vec::new();
                    for r in &results {
                        // Con los de la lectura del fichero: uno que no se abre no puede pasar.
                        out.extend(checks::check_file(r, e, &rows, &b.trees, ck.as_ref()).into_iter().filter(|x| x.section == section || x.section == "imputación" || x.section == "archivo"));
                    }
                    let refs: Vec<&FileResult> = results.iter().collect();
                    let key_prefix = match section {
                        "health" => "salud",
                        "drugs" => "fármacos",
                        "polygenic" => "poligénico",
                        "traits" => "rasgos",
                        "ancestry" => "ascendencia",
                        "ancient" => "antiguas",
                        "history" => "historia",
                        "archaic" => "arcaico",
                        "haplogroups" => "haplo",
                        _ => "extras",
                    };
                    out.extend(checks::compare_formats(&refs).into_iter().filter(|x| x.section == key_prefix));
                    findings.lock().unwrap().extend(out);
                });
            }
        });
    }
    let findings = findings.into_inner().unwrap();
    let fails: Vec<String> = findings.iter().filter(|x| x.level == Level::Fallo).map(|x| format!("{} {}{}: {}", x.sample, x.format, if x.imputed { "+imp" } else { "" }, x.message)).collect();
    for x in findings.iter().filter(|x| x.level == Level::Sospechoso) {
        eprintln!("SOSPECHOSO {} {}: {}", x.sample, x.format, x.message);
    }
    assert!(fails.is_empty(), "{} fallos en {section}:\n{}", fails.len(), fails.join("\n"));
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn salud() {
    section_test("health", &["clinvar_grch37"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn farmacos() {
    section_test("drugs", &["clinvar_grch37"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn riesgo_poligenico() {
    section_test("polygenic", &["pgs_catalog", "imputation_panel"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn rasgos() {
    section_test("traits", &[], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn ascendencia() {
    section_test("ancestry", &["imputation_panel"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn poblaciones_antiguas() {
    section_test("ancient", &["aadr"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn rasgos_en_la_historia() {
    section_test("history", &["aadr"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn neandertal_y_denisovano() {
    section_test("archaic", &["sprime"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn haplogrupos() {
    section_test("haplogroups", &["phylotree", "yfull_ytree", "ybrowse_snps", "kg_haplogroups"], false);
}

#[test]
#[ignore = "necesita las bases instaladas; tarda"]
fn extras() {
    section_test("extras", &[], false);
}

/// Todos los apartados con imputación, en el fichero 23andMe de cada persona.
#[test]
#[ignore = "necesita las bases instaladas y el panel de imputación; tarda mucho"]
fn todo_con_imputacion() {
    let b = bench();
    assert!(b.store.is_current("imputation_panel"), "falta el panel de imputación");
    let ck = i18n::Checker::new();
    let mut fails = Vec::new();
    for p in &b.people {
        let e = b.expects.iter().find(|e| e.sample == p.sample).unwrap();
        let rows = truth::read(&truth::path(&p.sample)).unwrap_or_default();
        let r = report::run_file(p, Fmt::TwentyThree, &b.store, true, None);
        for x in checks::check_file(&r, e, &rows, &b.trees, ck.as_ref()) {
            if x.level == Level::Fallo {
                fails.push(format!("{} {}: [{}] {}", x.sample, x.format, x.section, x.message));
            }
        }
    }
    assert!(fails.is_empty(), "{} fallos con imputación:\n{}", fails.len(), fails.join("\n"));
}
