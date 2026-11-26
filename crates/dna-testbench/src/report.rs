//! Pasar los ficheros por los apartados, guardar los resultados y escribir el informe.

use crate::checks::{self, Expect, Finding, Level, Trees};
use crate::formats::{self, Fmt};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use crate::people::Person;
use crate::run::{self, SectionRun};
use crate::paths;
use dna_core::Genome;
use dna_db::Store;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileResult {
    pub sample: String,
    pub format: String,
    pub imputed: bool,
    pub open_error: Option<String>,
    pub summary: Option<serde_json::Value>,
    pub impute_error: Option<String>,
    pub impute_seconds: f64,
    pub sections: Vec<SectionRun>,
}

pub fn out_path(sample: &str, f: Fmt, imputed: bool) -> PathBuf {
    paths::out_dir().join(format!("{sample}.{}{}.json", f.key(), if imputed { ".imp" } else { "" }))
}

/// Abre el fichero de una persona en un formato y lo pasa por los apartados.
pub fn run_file(p: &Person, f: Fmt, store: &Store, imputed: bool, only: Option<&[&str]>) -> FileResult {
    let mut r = FileResult {
        sample: p.sample.clone(),
        format: f.key().into(),
        imputed,
        open_error: None,
        summary: None,
        impute_error: None,
        impute_seconds: 0.0,
        sections: Vec::new(),
    };
    let g = match Genome::open(&formats::path(&p.sample, f)) {
        Ok(g) => g,
        Err(e) => {
            r.open_error = Some(e.to_string());
            return r;
        }
    };
    r.summary = serde_json::to_value(g.summary()).ok();
    if imputed {
        let t = std::time::Instant::now();
        match run::impute(&g, store) {
            Ok((full, found)) => {
                r.impute_seconds = t.elapsed().as_secs_f64();
                r.sections = run::all(&g, Some((&full, &found)), store, "es", only);
            }
            Err(e) => r.impute_error = Some(e),
        }
    } else {
        r.sections = run::all(&g, None, store, "es", only);
    }
    r
}

/// Todos los resultados guardados por `run`.
pub fn load_results() -> Vec<FileResult> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(paths::out_dir()) else { return out };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for p in files {
        if let Some(r) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<FileResult>(&b).ok()) {
            out.push(r);
        }
    }
    out
}

/// Todos los hallazgos de unos resultados.
pub fn all_findings(results: &[FileResult], expects: &[Expect], trees: &Trees, i18n: Option<&crate::i18n::Checker>) -> Vec<Finding> {
    let mut out = Vec::new();
    for e in expects {
        let truth = crate::truth::read(&crate::truth::path(&e.sample)).unwrap_or_default();
        let mine: Vec<&FileResult> = results.iter().filter(|r| r.sample == e.sample).collect();
        for r in &mine {
            out.extend(checks::check_file(r, e, &truth, trees, i18n));
        }
        out.extend(checks::compare_formats(&mine));
    }
    out
}

fn md(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

const SECTION_NAMES: &[(&str, &str)] = &[
    ("archivo", "Lectura del fichero"),
    ("imputación", "Imputación"),
    ("health", "Salud"),
    ("salud", "Salud"),
    ("drugs", "Fármacos"),
    ("fármacos", "Fármacos"),
    ("polygenic", "Riesgo poligénico"),
    ("poligénico", "Riesgo poligénico"),
    ("traits", "Rasgos"),
    ("rasgos", "Rasgos"),
    ("ancestry", "Ascendencia"),
    ("ascendencia", "Ascendencia"),
    ("ancient", "Poblaciones antiguas"),
    ("antiguas", "Poblaciones antiguas"),
    ("history", "Tus rasgos en la historia"),
    ("historia", "Tus rasgos en la historia"),
    ("archaic", "Neandertal y denisovano"),
    ("arcaico", "Neandertal y denisovano"),
    ("haplogroups", "Haplogrupos"),
    ("haplo", "Haplogrupos"),
    ("extras", "Extras"),
];

pub fn section_name(k: &str) -> &str {
    SECTION_NAMES.iter().find(|(a, _)| *a == k).map(|(_, b)| *b).unwrap_or(k)
}

/// Escribe `testdata/testbench/INFORME.md` con lo guardado en `out/`. Si existe
/// `testdata/testbench/causas.md` (escrito a mano: el análisis de los fallos), va al principio.
pub fn write_report() -> std::io::Result<PathBuf> {
    let people = crate::people::saved().ok_or_else(|| std::io::Error::other("falta `prepare`"))?;
    let store = paths::store_view().ok_or_else(|| std::io::Error::other("no hay bases instaladas"))?;
    let trees = Trees::load(&store);
    let expects = checks::expectations(&store, &people, &trees);
    let results = load_results();
    let i18n = crate::i18n::Checker::new();
    let findings = all_findings(&results, &expects, &trees, i18n.as_ref());
    let stats: Option<crate::prepare::PrepareStats> = std::fs::read(paths::bench_dir().join("prepare.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let mut s = String::new();
    s.push_str("# Banco de pruebas con genomas públicos de 1000 Genomes\n\n");
    s.push_str("Informe generado por `cargo run -p dna-testbench -- report` (crate `crates/dna-testbench`). Cómo se rehace todo: ver «Cómo se pasa» al final.\n\n");
    if let Ok(c) = std::fs::read_to_string(paths::report_path().with_file_name("causas.md")) {
        s.push_str(&c);
        s.push_str("\n\n");
    }

    s.push_str("## Personas\n\n12 personas de la fase 3 de 1000 Genomes (datos de acceso abierto), de las cinco superpoblaciones. Esperado: sexo de la lista de muestras de 1000 Genomes; Y, las llamadas de Poznik et al. 2016 (y la rama de YFull de ese SNP); mitocondria, la secuencia completa de 1000 Genomes (base `kg_haplogroups`) clasificada con PhyloTree por el propio programa.\n\n");
    s.push_str("| Muestra | Población | Superpob. | Sexo | Y (Poznik 2016) | Rama YFull | mt (secuencia completa) |\n|---|---|---|---|---|---|---|\n");
    for e in &expects {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} {} | {} | {} |",
            e.sample,
            e.pop,
            e.super_pop,
            if e.male { "hombre" } else { "mujer" },
            e.y_isogg.clone().unwrap_or_else(|| "—".into()),
            e.y_snp.as_ref().map(|x| format!("({x})")).unwrap_or_default(),
            e.y_node.clone().unwrap_or_else(|| "—".into()),
            e.mt_full.clone().unwrap_or_else(|| "—".into())
        );
    }
    if let Some(st) = &stats {
        s.push_str("\n## Ficheros\n\n");
        let _ = writeln!(s, "Posiciones del chip: las de un 23andMe real (genoma público CC0 de Manu Sporny, build 36, {} rsid), situadas en GRCh37. Por cromosoma: {}.", st.chip_rsids, st.sites.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
        let _ = writeln!(s, "\n- Autosomas: {} posiciones del panel de imputación (haplotipos de la fase 3); fuera del panel, {} raras en las cinco superpoblaciones de 1000 Genomes (frecuencia < 0,5 %) escritas como referencia/referencia, {} con el alternativo casi fijo en todas (> 99,5 %) escritas como alternativo/alternativo y {} sin genotipo conocido (varios alternativos o frecuencias intermedias) que no se escriben; {} posiciones del chip (ya en GRCh37) no son variantes de 1000 Genomes (monomórficas o con frecuencia < 0,05 %) y no se escriben.", st.autosomal_in_panel, st.autosomal_rare_as_reference, st.autosomal_fixed_as_alt, st.autosomal_left_out, st.chip_not_in_1000g);
        let _ = writeln!(s, "- X: {} tramos del VCF de la fase 3 bajados por rangos ({:.0} MB): {}.", st.x_segments.len(), st.x_bytes_downloaded as f64 / 1e6, st.x_segments.iter().map(|(a, b)| format!("{a}-{b}")).collect::<Vec<_>>().join(", "));
        let _ = writeln!(s, "- Y: {} posiciones del chip, {} movidas a GRCh37, escritas las que son variantes en el VCF del Y de la fase 3.", st.y_chip, st.y_lifted);
        let _ = writeln!(s, "- Mitocondria: {} posiciones del chip, {} con variante en el VCF mitocondrial de la fase 3; el resto, la base de la rCRS.", st.mt_chip, st.mt_in_vcf);
        s.push_str("- Formatos: 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA (sin Y ni mitocondria, como Family Finder), LivingDNA, VCF GRCh37 y VCF GRCh38 (movido con `chain_grch37_38`).\n");
        s.push_str("- Las personas están en las referencias de 1000 Genomes del programa (panel de imputación, pestaña 1000 Genomes de Ascendencia, frecuencias): eso ayuda a la imputación y a esa pestaña. El AADR Human Origins y la base del Estonian Biocentre también incluyen muestras de 1000 Genomes (salen como `GBR@GB`, `CHB@CN_north`…). HGDP y SGDP no las contienen.\n");
    }

    // Resultados por apartado: una tabla por apartado, filas = personas (23andMe, leído e imputado).
    s.push_str("\n## Resultados por apartado (fichero 23andMe)\n\nCada celda: lo leído; entre corchetes, con imputación cuando se pasó.\n");
    let base: Vec<(&Expect, Option<BTreeMap<String, String>>, Option<BTreeMap<String, String>>)> = expects
        .iter()
        .map(|e| {
            let find = |imp: bool| results.iter().find(|r| r.sample == e.sample && r.format == "23andme" && r.imputed == imp).map(checks::key_values);
            (e, find(false), find(true))
        })
        .collect();
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (_, k, _) in &base {
        for key in k.iter().flat_map(|m| m.keys()) {
            let g = key.split('.').next().unwrap_or("").to_string();
            let v = groups.entry(g).or_default();
            if !v.contains(key) {
                v.push(key.clone());
            }
        }
    }
    for (g, keys) in &groups {
        let _ = writeln!(s, "\n### {}\n", section_name(g));
        let _ = writeln!(s, "| Muestra | {} |", keys.iter().map(|k| md(k.split_once('.').map(|x| x.1).unwrap_or(k))).collect::<Vec<_>>().join(" | "));
        let _ = writeln!(s, "|---|{}", "---|".repeat(keys.len()));
        for (e, k, ki) in &base {
            let cells: Vec<String> = keys
                .iter()
                .map(|key| {
                    let a = k.as_ref().and_then(|m| m.get(key)).cloned().unwrap_or_else(|| "—".into());
                    match ki.as_ref().and_then(|m| m.get(key)) {
                        Some(b) if *b != a => md(&format!("{a} [{b}]")),
                        _ => md(&a),
                    }
                })
                .collect();
            let _ = writeln!(s, "| {} ({}) | {} |", e.sample, e.pop, cells.join(" | "));
        }
    }

    // Tiempos.
    s.push_str("\n## Tiempos (segundos, media por fichero)\n\n| Apartado | leído | imputado |\n|---|---|---|\n");
    for sec in run::SECTIONS {
        let avg = |imp: bool| {
            let v: Vec<f64> = results.iter().filter(|r| r.imputed == imp).flat_map(|r| r.sections.iter().filter(|x| x.section == sec).map(|x| x.seconds)).collect();
            if v.is_empty() { "—".to_string() } else { format!("{:.1}", v.iter().sum::<f64>() / v.len() as f64) }
        };
        let _ = writeln!(s, "| {} | {} | {} |", section_name(sec), avg(false), avg(true));
    }
    let imp: Vec<f64> = results.iter().filter(|r| r.imputed).map(|r| r.impute_seconds).collect();
    if !imp.is_empty() {
        let _ = writeln!(s, "| (la imputación) | | {:.1} |", imp.iter().sum::<f64>() / imp.len() as f64);
    }

    // Hallazgos agrupados: por apartado y mensaje, con los ficheros donde sale.
    s.push_str("\n## Hallazgos automáticos\n\nFALLO = resultado equivocado frente a lo conocido, error o texto sin traducir; SOSPECHOSO = distinto entre formatos con los mismos genotipos, o raro. Cada línea dice en qué ficheros sale (muestra: formatos; `+imp` = con imputación).\n");
    let mut grouped: BTreeMap<(String, Level, String), BTreeMap<String, Vec<String>>> = BTreeMap::new();
    for fd in &findings {
        let sec = section_name(&fd.section).to_string();
        grouped
            .entry((sec, fd.level.clone(), fd.message.clone()))
            .or_default()
            .entry(fd.sample.clone())
            .or_default()
            .push(format!("{}{}", fd.format, if fd.imputed { "+imp" } else { "" }));
    }
    let mut last = String::new();
    for ((sec, lvl, msg), who) in &grouped {
        if *sec != last {
            let _ = writeln!(s, "\n### {sec}\n");
            last = sec.clone();
        }
        let where_: Vec<String> = who.iter().map(|(p, fs)| format!("{p}: {}", fs.join(", "))).collect();
        let _ = writeln!(s, "- **{}** {} — {}", if *lvl == Level::Fallo { "FALLO" } else { "SOSPECHOSO" }, md(msg), where_.join("; "));
    }
    if findings.is_empty() {
        s.push_str("\nNinguno.\n");
    }
    let n_files = results.len();
    let _ = writeln!(
        s,
        "\nResultados leídos: {n_files} pasadas ({} con imputación). Bases al día: {}.\n",
        results.iter().filter(|r| r.imputed).count(),
        paths::current_bases(&store).join(", ")
    );
    s.push_str("## Cómo se pasa

```text
# Sin LTO el perfil release compila en pocos minutos (en desarrollo, Ascendencia tarda ~4 min por fichero)
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
# 1. Bajar lo necesario y escribir los ficheros (testdata/public/testbench/, fuera del git)
cargo run -p dna-testbench --release -- prepare
# 2. Pruebas automáticas (las que necesitan bases se saltan si no están instaladas)
cargo test -p dna-testbench                                         # rápidas: los ficheros contra 1000 Genomes
cargo test -p dna-testbench --release -- --ignored --test-threads=1  # todos los apartados (una prueba por apartado)
# 3. Este informe
cargo run -p dna-testbench --release -- run --except ancestry                         # todos los formatos
cargo run -p dna-testbench --release -- run --formats 23andme,vcf38 --sections ancestry
cargo run -p dna-testbench --release -- run --imputed --formats 23andme --people HG00096,NA18488
cargo run -p dna-testbench --release -- report
```

Las bases se leen en solo lectura desde la carpeta de datos del programa (`%LOCALAPPDATA%\\com.javimentallab.offlinednaanalyzer\\data` y las carpetas propias que diga su `manifest.json`, p. ej. `D:\\dna-bbdd`), a través de una vista en `testdata/public/testbench/store-view` (un `manifest.json` propio que apunta a las carpetas reales; las SQLite se abren en solo lectura). `DNA_DATA_DIR` cambia la carpeta de datos y `DNA_TESTBENCH_DIR` la del banco.
");
    let p = paths::report_path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(&p, s)?;
    Ok(p)
}
