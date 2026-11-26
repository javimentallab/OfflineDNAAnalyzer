//! Lo que se puede comprobar de cada resultado frente a lo que se sabe de la persona.

use crate::formats::Fmt;
use crate::people::Person;
use crate::report::FileResult;
use crate::truth::Row;
use dna_db::Store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Resultado equivocado o error.
    Fallo,
    /// Raro o distinto entre formatos; mirar a mano.
    Sospechoso,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub level: Level,
    pub section: String,
    pub sample: String,
    pub format: String,
    pub imputed: bool,
    pub message: String,
}

/// Lo que se espera de una persona según 1000 Genomes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Expect {
    pub sample: String,
    pub pop: String,
    pub super_pop: String,
    pub male: bool,
    /// Poznik et al. 2016: SNP más derivado, haplogrupo de alto nivel, nombre ISOGG 2014.
    pub y_snp: Option<String>,
    pub y_major: Option<String>,
    pub y_isogg: Option<String>,
    /// La rama de YFull de ese SNP (como la sitúa el programa en «Haplogrupos de hoy»).
    pub y_node: Option<String>,
    /// El haplogrupo mitocondrial de la secuencia completa de 1000 Genomes (Rodriguez-Flores
    /// y Cerezo 2016, base `kg_haplogroups`) con el clasificador PhyloTree del programa.
    pub mt_full: Option<String>,
}

/// Continente de cada superpoblación, como lo nombra Ascendencia.
pub fn continent(super_pop: &str) -> &'static str {
    match super_pop {
        "AFR" => "africa",
        "EUR" => "europe",
        "EAS" => "east_asia",
        "SAS" => "south_asia",
        "AMR" => "america",
        _ => "?",
    }
}

/// Superpoblación de una población de 1000 Genomes.
pub fn super_of(pop: &str) -> &'static str {
    match pop {
        "GBR" | "FIN" | "IBS" | "TSI" | "CEU" => "EUR",
        "CHB" | "CHS" | "CDX" | "JPT" | "KHV" => "EAS",
        "BEB" | "GIH" | "ITU" | "PJL" | "STU" => "SAS",
        "MXL" | "PUR" | "CLM" | "PEL" => "AMR",
        "YRI" | "LWK" | "GWD" | "MSL" | "ESN" | "ACB" | "ASW" => "AFR",
        _ => "?",
    }
}

pub struct Trees {
    pub mt: Option<dna_haplo::mt::MtTree>,
    pub y: Option<dna_haplo::y::YTree>,
}

impl Trees {
    pub fn load(store: &Store) -> Trees {
        let mt = store.open("phylotree").ok().flatten().and_then(|c| dna_haplo::mt::MtTree::load(&c).ok());
        let y = store.open("yfull_ytree").ok().flatten().and_then(|c| dna_haplo::y::YTree::load(&c).ok());
        Trees { mt, y }
    }

    /// Relación entre el haplogrupo esperado y el obtenido en un árbol:
    /// `igual`, `más general` (el obtenido es antepasado), `más concreto` (descendiente) u
    /// `otra rama`. `None` si alguno no está en el árbol.
    pub fn relation(&self, kind: &str, expected: &str, got: &str) -> Option<&'static str> {
        let (names, tree) = match kind {
            "mt" => {
                let t = self.mt.as_ref()?;
                (&t.names, &t.tree)
            }
            _ => {
                let t = self.y.as_ref()?;
                (&t.names, &t.tree)
            }
        };
        let idx = |n: &str| names.iter().position(|x| x == n).map(|i| i as u32);
        let (e, g) = (idx(expected)?, idx(got)?);
        Some(if e == g {
            "igual"
        } else if tree.is_ancestor(g, e) {
            "más general"
        } else if tree.is_ancestor(e, g) {
            "más concreto"
        } else {
            "otra rama"
        })
    }
}

/// Lo esperado de cada persona, de las bases instaladas (`kg_haplogroups`, `phylotree`,
/// `yfull_ytree`), en solo lectura.
pub fn expectations(store: &Store, people: &[Person], trees: &Trees) -> Vec<Expect> {
    let kg = store.open("kg_haplogroups").ok().flatten();
    let yf = store.open("yfull_ytree").ok().flatten();
    let origins = dna_haplo::origins::Origins::load("es");
    people
        .iter()
        .map(|p| {
            let mut e = Expect {
                sample: p.sample.clone(),
                pop: p.pop.clone(),
                super_pop: p.super_pop.clone(),
                male: p.is_male(),
                y_snp: None,
                y_major: None,
                y_isogg: None,
                y_node: None,
                mt_full: None,
            };
            if let Some(kg) = &kg {
                if let Ok((snp, major, isogg)) = kg.query_row("SELECT snp, major, isogg FROM y_call WHERE sample = ?1", [&p.sample], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))) {
                    if let (Some(yt), Some(yf)) = (&trees.y, &yf) {
                        let letter = major.chars().next().unwrap_or('?');
                        let mut nodes: Vec<u32> = yf
                            .prepare("SELECT node FROM snp WHERE name = ?1")
                            .and_then(|mut q| q.query_map([&snp], |r| r.get(0))?.collect::<Result<Vec<u32>, _>>())
                            .unwrap_or_default();
                        nodes.retain(|&n| yt.names[n as usize].starts_with(letter));
                        let node = match nodes.first() {
                            Some(&f) => Some(nodes.iter().fold(f, |a, &b| yt.tree.lca(a, b))),
                            None => yt.names.iter().position(|n| *n == format!("{letter}-{}", snp.to_ascii_uppercase())).map(|i| i as u32),
                        };
                        e.y_node = node.map(|n| yt.names[n as usize].clone());
                    }
                    e.y_snp = Some(snp);
                    e.y_major = Some(major);
                    e.y_isogg = Some(isogg);
                }
                if let (Some(t), Ok(diffs), Ok(rcrs)) = (
                    &trees.mt,
                    kg.query_row("SELECT diffs FROM mt_seq WHERE sample = ?1", [&p.sample], |r| r.get::<_, String>(0)),
                    kg.query_row("SELECT value FROM meta WHERE key = 'rcrs'", [], |r| r.get::<_, String>(0)),
                ) {
                    let code = |b: u8| match b {
                        b'A' => Some(0u8),
                        b'C' => Some(1),
                        b'G' => Some(2),
                        b'T' => Some(3),
                        _ => None,
                    };
                    let rc = rcrs.as_bytes();
                    let mut calls: HashMap<u32, u8> = t.known.keys().filter_map(|&p| Some((p, code(*rc.get((p as usize).checked_sub(1)?)?)?))).collect();
                    for (p, l) in dna_db::kg_haplo::parse_diffs(&diffs) {
                        if !t.known.contains_key(&p) {
                            continue;
                        }
                        match code(l) {
                            Some(c) => calls.insert(p, c),
                            None => calls.remove(&p),
                        };
                    }
                    let r = dna_haplo::mt::analyse(t, &calls, &origins);
                    e.mt_full = Some(r.haplogroup);
                }
            }
            e
        })
        .collect()
}

fn sec<'a>(r: &'a FileResult, name: &str) -> Option<&'a Value> {
    r.sections.iter().find(|s| s.section == name).and_then(|s| s.report.as_ref())
}

fn s(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Null => "—".into(),
        other => other.to_string(),
    }
}

/// Valores clave de cada apartado, para el informe y para comparar formatos.
pub fn key_values(r: &FileResult) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    if let Some(sm) = &r.summary {
        for k in ["format", "build", "sex", "total", "called"] {
            m.insert(format!("archivo.{k}"), s(&sm[k]));
        }
    }
    if let Some(h) = sec(r, "health") {
        let mut cats: BTreeMap<String, usize> = BTreeMap::new();
        for x in h["findings"].as_array().into_iter().flatten() {
            *cats.entry(s(&x["category"])).or_default() += 1;
        }
        m.insert("salud.hallazgos".into(), cats.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
        let classic: Vec<String> = h["classic"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["result"] != "none")
            .map(|c| format!("{}={}", s(&c["id"]), s(&c["result"])))
            .collect();
        m.insert("salud.clásicos (≠ none)".into(), classic.join("; "));
    }
    if let Some(d) = sec(r, "drugs") {
        let calls: Vec<String> = d["cpic"]["calls"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| !c["diplotype"].is_null())
            .map(|c| format!("{} {}", s(&c["gene"]), s(&c["diplotype"])))
            .collect();
        m.insert("fármacos.cpic".into(), calls.join("; "));
        m.insert("fármacos.hallazgos".into(), d["findings"].as_array().map(|a| a.len()).unwrap_or(0).to_string());
    }
    if let Some(p) = sec(r, "polygenic") {
        m.insert("poligénico.ascendencia_cercana".into(), s(&p["closest"]));
        m.insert("poligénico.puntuaciones".into(), p["scores"].as_array().map(|a| a.len()).unwrap_or(0).to_string());
    }
    if let Some(t) = sec(r, "traits") {
        for k in ["eye", "hair", "skin"] {
            m.insert(format!("rasgos.{k}"), first_str(&t[k], &["predicted", "category", "result"]));
        }
        let blood: Vec<String> = t["blood"]["results"].as_array().into_iter().flatten().map(|b| format!("{} {}", s(&b["id"]), if b["phenotype"].as_str().is_some_and(|x| !x.is_empty()) { s(&b["phenotype"]) } else { s(&b["result"]) })).collect();
        m.insert("rasgos.sangre".into(), blood.join("; "));
    }
    if let Some(a) = sec(r, "ancestry") {
        for rf in a["references"].as_array().into_iter().flatten() {
            let tab = s(&rf["tab"]);
            let mut comps: Vec<&Value> = rf["components"].as_array().into_iter().flatten().collect();
            comps.sort_by(|x, y| y["share"].as_f64().unwrap_or(0.0).total_cmp(&x["share"].as_f64().unwrap_or(0.0)));
            let top: Vec<String> = comps.iter().take(3).map(|c| format!("{} {:.0}%", s(&c["code"]), 100.0 * c["share"].as_f64().unwrap_or(0.0))).collect();
            m.insert(format!("ascendencia.{tab}.componentes"), top.join(", "));
            if let Some(c) = comps.first() {
                m.insert(format!("ascendencia.{tab}.continente"), s(&c["continent"]));
            }
            let pop = rf["populations"].as_array().and_then(|p| p.first()).map(|p| s(&p["code"])).unwrap_or_default();
            m.insert(format!("ascendencia.{tab}.población"), pop);
        }
    }
    if let Some(a) = sec(r, "ancient") {
        let mut models: Vec<&Value> = a["models"].as_array().into_iter().flatten().collect();
        models.sort_by(|x, y| y["p_value"].as_f64().unwrap_or(0.0).total_cmp(&x["p_value"].as_f64().unwrap_or(0.0)));
        let best: Vec<String> = models.iter().take(2).map(|x| format!("{} p={:.2}", s(&x["id"]), x["p_value"].as_f64().unwrap_or(0.0))).collect();
        m.insert("antiguas.modelos_mejor_p".into(), best.join(", "));
        let grp = a["groups"].as_array().and_then(|x| x.first()).map(|x| format!("{} ({})", s(&x["group_id"]), s(&x["region"]))).unwrap_or_default();
        m.insert("antiguas.grupo_más_parecido".into(), grp);
        let ind = a["individuals"].as_array().and_then(|x| x.first()).map(|x| s(&x["group_id"])).unwrap_or_default();
        m.insert("antiguas.persona_más_parecida".into(), ind);
    }
    if let Some(h) = sec(r, "history") {
        m.insert("historia.variantes".into(), h["variants"].as_array().map(|a| a.len()).unwrap_or(0).to_string());
        m.insert("historia.sin_leer".into(), h["unread"].as_array().map(|a| a.len()).unwrap_or(0).to_string());
    }
    if let Some(a) = sec(r, "archaic") {
        let est: Vec<String> = a["estimates"].as_array().into_iter().flatten().map(|e| format!("{} {}", s(&e["class"]), e["percent"].as_f64().map(|x| format!("{x:.2} %")).unwrap_or_default())).collect();
        m.insert("arcaico.estimaciones".into(), est.join("; "));
    }
    if let Some(h) = sec(r, "haplogroups") {
        m.insert("haplo.mt".into(), format!("{} [{}]", s(&h["mt"]["haplogroup"]), s(&h["mt"]["status"])));
        m.insert("haplo.y".into(), format!("{} [{}]", s(&h["y"]["haplogroup"]), s(&h["y"]["status"])));
    }
    if let Some(e) = sec(r, "extras") {
        let f: Vec<String> = e["sex"]["findings"].as_array().into_iter().flatten().map(|x| first_str(x, &["kind", "code", "id"])).collect();
        m.insert("extras.sexo".into(), f.join(", "));
        m.insert("extras.roh".into(), format!("{} ({:.0} Mb)", s(&e["roh"]["estimate"]), e["roh"]["total_mb"].as_f64().unwrap_or(0.0)));
    }
    m
}

fn first_str(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        match v.get(*k) {
            Some(Value::Null) | None => continue,
            Some(x) if x.is_object() => continue,
            Some(x) => return s(x),
        }
    }
    "—".into()
}

fn f(level: Level, section: &str, r: &FileResult, message: String) -> Finding {
    Finding { level, section: section.into(), sample: r.sample.clone(), format: r.format.clone(), imputed: r.imputed, message }
}

/// Lo que falla o es sospechoso en el resultado de un fichero.
/// Las letras de un genotipo, ordenadas.
fn sorted(gt: &str) -> String {
    let mut v: Vec<char> = gt.chars().collect();
    v.sort();
    v.into_iter().collect()
}

/// `got` (ordenado) es el genotipo de la verdad, o el mismo leído en la otra hebra. Lo segundo
/// solo se puede decir cuando los dos alelos de la posición no son complementarios entre sí
/// (A/T, C/G): ahí la otra hebra de un genotipo es otro genotipo posible.
fn same_or_other_strand(got: &str, tr: &Row) -> bool {
    let want = sorted(&tr.gt);
    if got == want {
        return true;
    }
    let comp = |c: char| match c {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        x => x,
    };
    if comp(tr.reference) == tr.alt {
        return false;
    }
    got == sorted(&want.chars().map(comp).collect::<String>())
}

pub fn check_file(r: &FileResult, e: &Expect, truth: &[Row], trees: &Trees, i18n: Option<&crate::i18n::Checker>) -> Vec<Finding> {
    use Level::*;
    let mut out = Vec::new();
    let fmt = Fmt::from_key(&r.format).unwrap_or(Fmt::TwentyThree);
    if let Some(err) = &r.open_error {
        out.push(f(Fallo, "archivo", r, format!("no se abre: {err}")));
        return out;
    }
    if let Some(err) = &r.impute_error {
        out.push(f(Fallo, "imputación", r, format!("la imputación falla: {err}")));
    }
    if let Some(sm) = &r.summary {
        let want_fmt = serde_json::to_value(fmt.expected_format()).unwrap();
        if sm["format"] != want_fmt {
            out.push(f(Fallo, "archivo", r, format!("formato detectado {} (debía ser {})", s(&sm["format"]), s(&want_fmt))));
        }
        let want_build = serde_json::to_value(fmt.expected_build()).unwrap();
        if sm["build"] != want_build {
            out.push(f(Fallo, "archivo", r, format!("ensamblaje detectado {} (debía ser {})", s(&sm["build"]), s(&want_build))));
        }
        let want_sex = if e.male { "Male" } else { "Female" };
        if sm["sex"] != want_sex {
            out.push(f(Fallo, "archivo", r, format!("sexo deducido {} (1000 Genomes: {})", s(&sm["sex"]), if e.male { "hombre" } else { "mujer" })));
        }
        if sm["skipped_lines"].as_u64().unwrap_or(0) > 0 {
            out.push(f(Fallo, "archivo", r, format!("{} líneas no entendidas", s(&sm["skipped_lines"]))));
        }
    }
    for sr in &r.sections {
        if let Some(err) = &sr.error {
            out.push(f(Fallo, &sr.section, r, format!("error: {err}")));
        }
        if let (Some(rep), Some(ck)) = (&sr.report, i18n) {
            for m in ck.missing(&sr.section, rep) {
                out.push(f(Fallo, &sr.section, r, format!("sin traducir: {m}")));
            }
        }
    }
    // Ascendencia.
    if let Some(a) = sec(r, "ancestry") {
        let want = continent(&e.super_pop);
        for rf in a["references"].as_array().into_iter().flatten() {
            let tab = s(&rf["tab"]);
            let mut comps: Vec<&Value> = rf["components"].as_array().into_iter().flatten().collect();
            comps.sort_by(|x, y| y["share"].as_f64().unwrap_or(0.0).total_cmp(&x["share"].as_f64().unwrap_or(0.0)));
            let share_of = |cont: &str| comps.iter().filter(|c| c["continent"] == cont).map(|c| c["share"].as_f64().unwrap_or(0.0)).sum::<f64>();
            let top = comps.first().map(|c| s(&c["continent"])).unwrap_or_default();
            let mine = share_of(want);
            let ok = if e.super_pop == "AMR" { mine >= 0.25 } else { top == want };
            if !ok {
                // Los latinoamericanos son mezclas muy variables (MXL va de casi todo europeo a
                // casi todo americano): con ellos, sospechoso, no fallo.
                let lvl = if tab == "kg" && e.super_pop != "AMR" { Fallo } else { Sospechoso };
                out.push(f(lvl, "ancestry", r, format!("[{tab}] continente principal {top}, {want} solo {:.0} % (esperado {want}, {} {})", 100.0 * mine, e.pop, e.super_pop)));
            }
            if tab == "kg"
                && let Some(p0) = rf["populations"].as_array().and_then(|p| p.first())
            {
                let code = s(&p0["code"]);
                if super_of(&code) != e.super_pop {
                    out.push(f(if e.super_pop == "AMR" { Sospechoso } else { Fallo }, "ancestry", r, format!("[kg] población más parecida {code} ({}), la persona es {} ({})", super_of(&code), e.pop, e.super_pop)));
                }
            }
        }
    }
    // Haplogrupos.
    if let Some(h) = sec(r, "haplogroups") {
        let (mt, y) = (&h["mt"], &h["y"]);
        if !fmt.has_y_mt() {
            // FTDNA: sin mitocondria ni Y; solo que no se invente nada.
            if mt["status"] == "ok" || y["status"] == "ok" {
                out.push(f(Sospechoso, "haplogroups", r, format!("el fichero no trae MT ni Y y da mt {} / Y {}", s(&mt["haplogroup"]), s(&y["haplogroup"]))));
            }
        } else {
            if mt["status"] != "ok" {
                out.push(f(Fallo, "haplogroups", r, format!("mitocondria: estado {}", s(&mt["status"]))));
            } else if let Some(exp) = &e.mt_full {
                let got = s(&mt["haplogroup"]);
                match trees.relation("mt", exp, &got) {
                    Some("otra rama") => out.push(f(Fallo, "haplogroups", r, format!("mitocondria {got}, la secuencia completa de 1000 Genomes da {exp} (otra rama)"))),
                    Some("más concreto") => out.push(f(Sospechoso, "haplogroups", r, format!("mitocondria {got} más concreto que la secuencia completa ({exp}) con solo las posiciones del chip"))),
                    None => out.push(f(Sospechoso, "haplogroups", r, format!("mitocondria {got} / esperado {exp}: no se pueden comparar en el árbol"))),
                    _ => {}
                }
            }
            if e.male {
                if y["status"] != "ok" {
                    out.push(f(Fallo, "haplogroups", r, format!("cromosoma Y: estado {} en un hombre", s(&y["status"]))));
                } else {
                    let got = s(&y["haplogroup"]);
                    let letter_ok = e.y_major.as_ref().is_some_and(|m| got.starts_with(m.chars().next().unwrap_or('?')));
                    let rel = e.y_node.as_ref().and_then(|n| trees.relation("y", n, &got));
                    match rel {
                        Some("otra rama") => out.push(f(Fallo, "haplogroups", r, format!("Y {got}, Poznik 2016: {} ({}, rama YFull {}) — otra rama", e.y_isogg.clone().unwrap_or_default(), e.y_snp.clone().unwrap_or_default(), e.y_node.clone().unwrap_or_default()))),
                        None if !letter_ok => out.push(f(Fallo, "haplogroups", r, format!("Y {got}, Poznik 2016: {}", e.y_major.clone().unwrap_or_default()))),
                        _ => {}
                    }
                }
            } else if y["status"] != "female" {
                out.push(f(Fallo, "haplogroups", r, format!("cromosoma Y de una mujer: estado {} ({})", s(&y["status"]), s(&y["haplogroup"]))));
            }
        }
    }
    // Grupos sanguíneos: lo leído y el fenotipo, contra el genotipo de 1000 Genomes.
    if let Some(t) = sec(r, "traits") {
        let by_pos: HashMap<(u8, u32), &Row> = truth.iter().map(|x| ((x.chrom, x.pos), x)).collect();
        for b in t["blood"]["results"].as_array().into_iter().flatten() {
            let id = s(&b["id"]);
            for rd in b["reads"].as_array().into_iter().flatten() {
                let (c, p) = (rd["chrom"].as_u64().unwrap_or(0) as u8, rd["pos37"].as_u64().unwrap_or(0) as u32);
                let got: String = {
                    let mut v: Vec<char> = s(&rd["genotype"]).chars().filter(|c| "ACGT".contains(*c)).collect();
                    v.sort();
                    v.into_iter().collect()
                };
                if rd["imputed"].as_bool().unwrap_or(false) || rd["assumed_reference"].as_bool().unwrap_or(false) {
                    continue;
                }
                if let Some(tr) = by_pos.get(&(c, p)) {
                    let want = sorted(&tr.gt);
                    if !same_or_other_strand(&got, tr) {
                        out.push(f(Fallo, "traits", r, format!("sangre {id}: lee {got} en {c}:{p}, 1000 Genomes {want}")));
                    }
                }
            }
            if let Some(pair) = dna_traits::blood::PAIRS.iter().find(|x| x.id == id) {
                let Some(tr) = by_pos.get(&(pair.snp.chrom, pair.snp.pos37)) else { continue };
                let (na, nb) = (tr.gt.chars().filter(|&c| c == pair.a.0).count(), tr.gt.chars().filter(|&c| c == pair.b.0).count());
                let sign = |on: bool| if on { "+" } else { "−" };
                let want = pair.notation.replace("{a}", sign(na > 0)).replace("{b}", sign(nb > 0));
                if !b["imputed"].as_bool().unwrap_or(false) && s(&b["phenotype"]) != want {
                    out.push(f(Fallo, "traits", r, format!("sangre {id}: {} y el genotipo {} da {want}", s(&b["phenotype"]), tr.gt)));
                }
            }
        }
    }
    // ABO (Salud, el mismo cálculo que Rasgos): con el alelo B leído (rs8176746 T, sin
    // imputar) el grupo tiene que llevar B.
    if let Some(h) = sec(r, "health") {
        for c in h["classic"].as_array().into_iter().flatten().filter(|c| c["id"] == "abo") {
            let res = s(&c["result"]);
            let b_read = c["observed"].as_array().into_iter().flatten().any(|o| o["rsid"] == 8176746 && s(&o["genotype"]).contains('T'));
            if b_read && !res.contains('b') {
                out.push(f(Fallo, "health", r, format!("ABO «{res}» con el alelo B leído (rs8176746 {})", c["observed"].as_array().into_iter().flatten().find(|o| o["rsid"] == 8176746).map(|o| s(&o["genotype"])).unwrap_or_default())));
            }
        }
    }
    // Fármacos: genes de CPIC con todas sus posiciones leídas y sin diplotipo.
    if let Some(d) = sec(r, "drugs") {
        for c in d["cpic"]["calls"].as_array().into_iter().flatten() {
            let (read, total) = (c["positions_read"].as_u64().unwrap_or(0), c["positions_total"].as_u64().unwrap_or(0));
            if c["diplotype"].is_null() && total > 0 && read == total {
                out.push(f(Sospechoso, "drugs", r, format!("{}: {read}/{total} posiciones leídas y sin diplotipo", s(&c["gene"]))));
            }
        }
    }
    // Extras: el sexo cromosómico (personas sin aneuploidías conocidas).
    if let Some(x) = sec(r, "extras") {
        let kinds: Vec<String> = x["sex"]["findings"].as_array().into_iter().flatten().map(|fd| s(&fd["kind"])).collect();
        let want = if e.male { "male" } else { "female" };
        if !kinds.iter().any(|k| k == want) {
            out.push(f(Fallo, "extras", r, format!("cromosomas sexuales: {} (1000 Genomes: {want})", kinds.join(", "))));
        }
        for k in kinds.iter().filter(|k| matches!(k.as_str(), "possible_xxy" | "possible_x0" | "mixed_signals" | "unclear" | "few_x_markers")) {
            out.push(f(Fallo, "extras", r, format!("cromosomas sexuales: «{k}» en una persona sin aneuploidía conocida")));
        }
    }
    out
}

/// Diferencias entre los formatos de una misma persona (mismos genotipos, deberían dar lo
/// mismo salvo lo que el formato no trae).
pub fn compare_formats(results: &[&FileResult]) -> Vec<Finding> {
    let mut out = Vec::new();
    let Some(base) = results.iter().find(|r| r.format == "23andme" && !r.imputed) else { return out };
    let bk = key_values(base);
    for r in results.iter().filter(|r| !r.imputed && r.format != "23andme") {
        let k = key_values(r);
        let fmt = Fmt::from_key(&r.format).unwrap_or(Fmt::TwentyThree);
        for (key, v0) in &bk {
            if key.starts_with("archivo.") {
                continue;
            }
            // FTDNA no trae Y ni mitocondria: lo que depende de ellos cambia con razón.
            // GRCh38: unas mil posiciones no se pueden mover y los números cambian un poco.
            let small = key.ends_with(".componentes") || key.starts_with("antiguas.modelos") || key.starts_with("arcaico.") || key == "extras.roh";
            if fmt == Fmt::Vcf38 && small {
                continue;
            }
            // El VCF de una mujer no trae el Y (no hay nada que escribir): «no_y_data».
            let vcf = matches!(fmt, Fmt::Vcf37 | Fmt::Vcf38);
            if (!fmt.has_y_mt() && (key.starts_with("haplo.") || key == "extras.sexo" || key == "salud.hallazgos")) || (vcf && key == "extras.sexo" && v0.starts_with("female")) {
                continue;
            }
            if let Some(v) = k.get(key)
                && v != v0
            {
                let sec = key.split('.').next().unwrap_or("");
                out.push(Finding {
                    level: Level::Sospechoso,
                    section: sec.into(),
                    sample: r.sample.clone(),
                    format: r.format.clone(),
                    imputed: false,
                    message: format!("{key}: «{v}» frente a «{v0}» en 23andMe (mismos genotipos)"),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(reference: char, alt: char, gt: &str) -> Row {
        Row { chrom: 1, pos: 1, rsid: None, internal: None, reference, alt, gt: gt.into() }
    }

    #[test]
    fn blood_reads_on_the_other_strand() {
        // C/T: la otra hebra (G/A) es el mismo genotipo.
        assert!(same_or_other_strand("CT", &row('C', 'T', "TC")));
        assert!(same_or_other_strand("AG", &row('C', 'T', "TC")));
        assert!(!same_or_other_strand("CC", &row('C', 'T', "TC")));
        // A/T y C/G: la otra hebra de AA es TT, otro genotipo; no vale.
        assert!(same_or_other_strand("AA", &row('A', 'T', "AA")));
        assert!(!same_or_other_strand("TT", &row('A', 'T', "AA")));
        assert!(!same_or_other_strand("CC", &row('G', 'C', "GG")));
    }
}
