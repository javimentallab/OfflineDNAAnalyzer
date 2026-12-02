//! Claves de traducción que le faltan a la interfaz para lo que devuelve cada apartado.
//!
//! Los apartados devuelven códigos (`reliability: "good"`, `reasons: ["few_markers"]`,
//! `stop: "next_unread"`…) que la interfaz traduce con claves como `haplo.stop.<código>`.
//! Aquí, para los campos cuya plantilla en la interfaz (`ui/src/pages`) está clara, se
//! comprueba que la clave existe en `en.json` y en `es.json`:
//! - motivos (`reasons`), con los prefijos que usa la página del apartado;
//! - fiabilidad, categorías, cigosidad, interpretación (Salud), estados y paradas
//!   (Haplogrupos), grupos sanguíneos y predicciones (Rasgos), hallazgos de cromosomas
//!   sexuales (Extras), periodos (Poblaciones antiguas), categorías (Riesgo poligénico,
//!   Tus rasgos en la historia);
//! - las bases usadas (`base_name.<id>`, o `traits.base.` / `history.base.`).
//!
//! Es una comprobación estática de claves: no sabe si la página enseña de verdad ese campo.

use serde_json::Value;
use std::collections::{BTreeSet, HashSet};

pub struct Checker {
    langs: Vec<(String, HashSet<String>)>,
}

fn flatten(v: &Value, prefix: &str, out: &mut HashSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                flatten(x, &format!("{prefix}{k}."), out);
            }
        }
        _ => {
            let k = prefix.trim_end_matches('.').to_string();
            // Las formas de plural cuentan como la clave base.
            for suf in ["_zero", "_one", "_two", "_few", "_many", "_other"] {
                if let Some(b) = k.strip_suffix(suf) {
                    out.insert(b.to_string());
                }
            }
            out.insert(k);
        }
    }
}

pub fn locales_dir() -> std::path::PathBuf {
    crate::paths::repo_root().join("ui").join("src").join("i18n").join("locales")
}

/// Prefijos con que la página de cada apartado traduce los motivos (`reasons`).
pub fn reason_prefixes(section: &str) -> &'static [&'static str] {
    match section {
        "health" => &["reason.", "archaic.reason.", "defences.reason."],
        "drugs" => &["reason."],
        "polygenic" => &["polygenic.reason."],
        "traits" => &["traits.reason.", "blood.reason.", "reason."],
        "ancestry" => &["ancestry.reason."],
        "ancient" => &["ancient.reason."],
        "history" => &["history.reason.", "history.aadr_", "history.studies_"],
        "archaic" => &["archaic.reason."],
        "haplogroups" => &["haplo.reason.", "haplo.reason.branch_"],
        "extras" => &["reason.", "extras.kin_reason.", "extras.roh_reason.", "extras.seg_reason."],
        _ => &["reason."],
    }
}

/// Claves que necesita un campo con código, según el apartado y el campo (con el nombre del
/// campo que lo contiene: `findings.category`). `{}` es el código. Todas deben existir.
fn rule(section: &str, parent: &str, field: &str) -> Option<&'static [&'static str]> {
    Some(match (section, parent, field) {
        (_, _, "reliability") => &["reliability.{}"],
        ("health", "findings", "category") => &["category.{}"],
        ("health", "findings", "zygosity") => &["zygosity.{}"],
        ("health", "findings", "interpretation") => &["interpretation.{}"],
        ("haplogroups", _, "stop") => &["haplo.stop.{}"],
        ("haplogroups", _, "state") => &["haplo.state.{}"],
        ("haplogroups", _, "fit") => &["haplo.fit.{}", "haplo.fit_tag.{}"],
        ("haplogroups", _, "period") | ("ancient", _, "period") => &["ancient.period.{}"],
        ("extras", "findings", "kind") => &["extras.sex.{}.title"],
        ("polygenic", "scores", "category") => &["polygenic.category.{}"],
        ("history", "variants", "category") => &["history.category.{}"],
        _ => return None,
    })
}

fn is_code(s: &str) -> bool {
    !s.is_empty() && s.len() <= 48 && s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Checker {
    pub fn new() -> Option<Checker> {
        let mut langs = Vec::new();
        for l in ["en", "es"] {
            let v: Value = serde_json::from_slice(&std::fs::read(locales_dir().join(format!("{l}.json"))).ok()?).ok()?;
            let mut s = HashSet::new();
            flatten(&v, "", &mut s);
            langs.push((l.to_string(), s));
        }
        Some(Checker { langs })
    }

    /// Las claves (de varias candidatas, basta una) que faltan: `clave (idiomas)`.
    fn need_any(&self, cands: &[String]) -> Option<String> {
        let miss: Vec<&str> = self.langs.iter().filter(|(_, ks)| !cands.iter().any(|c| ks.contains(c))).map(|(l, _)| l.as_str()).collect();
        (!miss.is_empty()).then(|| format!("{} (falta en {})", cands.join(" o "), miss.join(", ")))
    }

    fn need_all(&self, keys: &[String], what: &str, out: &mut BTreeSet<String>) {
        for k in keys {
            if let Some(m) = self.need_any(std::slice::from_ref(k)) {
                out.insert(format!("{what}: {m}"));
            }
        }
    }

    /// Lo que no tiene traducción en el informe de un apartado.
    pub fn missing(&self, section: &str, report: &Value) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.walk(section, report, "", &mut out);
        // Rasgos: grupos sanguíneos y predicciones de HIrisPlex-S.
        if section == "traits" {
            for b in report["blood"]["results"].as_array().into_iter().flatten() {
                let (id, r) = (b["id"].as_str().unwrap_or(""), b["result"].as_str().unwrap_or(""));
                // Como `headline` y `subtitle` de BloodGroups.tsx.
                let mut keys: Vec<String> = vec![match (id, r) {
                    ("abo", _) => format!("classic.abo.r.{r}"),
                    ("secretor" | "p1", _) => format!("blood.{id}.{r}"),
                    (_, "null") => "blood.fy_null".into(),
                    _ => format!("blood.pair.{r}"),
                }];
                if b["phenotype"].as_str().is_none_or(str::is_empty) {
                    keys.push(if id == "abo" { format!("blood.abo_group.{r}") } else { format!("blood.{id}.short.{r}") });
                }
                self.need_all(&keys, &format!("sangre {id} = {r}"), &mut out);
            }
            for m in ["eye", "hair", "skin"] {
                let p = &report[m];
                if let (Some(c), Some(pr)) = (p["conclusion"].as_str(), p["predicted"].as_str()) {
                    self.need_all(&[format!("traits.{m}.conclusion.{c}"), format!("traits.cat.{m}.{pr}")], &format!("{m} = {pr}/{c}"), &mut out);
                }
            }
        }
        out
    }

    fn walk(&self, section: &str, v: &Value, parent: &str, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(m) => {
                // Textos que el propio apartado marca como no traducidos al idioma pedido.
                if m.get("untranslated") == Some(&Value::Bool(true)) {
                    let id = ["id", "title", "name", "symbol"].iter().find_map(|k| m.get(*k).and_then(Value::as_str)).unwrap_or("?");
                    out.insert(format!("texto marcado «untranslated» (sin traducir al idioma pedido): {id}"));
                }
                for (k, x) in m {
                    match (k.as_str(), x) {
                        ("bases_used", Value::Array(a)) => {
                            for b in a {
                                if let Some(id) = b.get("id").and_then(Value::as_str) {
                                    let mut c = vec![format!("base_name.{id}")];
                                    if matches!(section, "traits" | "history") {
                                        c.push(format!("{section}.base.{id}"));
                                    }
                                    if let Some(m) = self.need_any(&c) {
                                        out.insert(format!("base usada {id}: {m}"));
                                    }
                                }
                            }
                        }
                        ("reasons" | "study_reasons", Value::Array(a)) => {
                            for r in a {
                                // Texto, o un objeto con su código (Riesgo poligénico).
                                let code = r.as_str().or_else(|| r.get("code").and_then(Value::as_str));
                                if let Some(c) = code.filter(|c| is_code(c)) {
                                    let cands: Vec<String> = reason_prefixes(section).iter().map(|p| format!("{p}{c}")).collect();
                                    if let Some(m) = self.need_any(&cands) {
                                        out.insert(format!("motivo {c}: {m}"));
                                    }
                                }
                            }
                        }
                        (_, Value::String(s)) if is_code(s) => {
                            if let Some(keys) = rule(section, parent, k) {
                                let keys: Vec<String> = keys.iter().map(|t| t.replace("{}", s)).collect();
                                self.need_all(&keys, &format!("{k} = {s}"), out);
                            }
                        }
                        _ => self.walk(section, x, k, out),
                    }
                }
            }
            Value::Array(a) => {
                for x in a {
                    self.walk(section, x, parent, out);
                }
            }
            _ => {}
        }
    }
}
