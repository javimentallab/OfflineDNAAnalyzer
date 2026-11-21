//! Pasar un fichero por todos los apartados, como lo hace la aplicación (`src-tauri`): las
//! mismas funciones, con y sin imputación. Un pánico se recoge como error del apartado.

use dna_core::Genome;
use dna_db::Store;
use serde::{Deserialize, Serialize};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;

/// Los diez apartados, en el orden de la aplicación.
pub const SECTIONS: [&str; 10] = ["health", "drugs", "polygenic", "traits", "ancestry", "ancient", "history", "archaic", "haplogroups", "extras"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SectionRun {
    pub section: String,
    pub imputed: bool,
    /// El informe del apartado en JSON (lo que recibe la interfaz).
    pub report: Option<serde_json::Value>,
    pub error: Option<String>,
    pub seconds: f64,
}

/// Las posiciones donde la imputación compartida guarda también el genotipo deducido igual a
/// la referencia (copia de `imputation_sites` de `src-tauri`).
pub fn imputation_sites(store: &Store) -> dna_impute::Sites {
    let mut keep = dna_traits::imputation_sites(store);
    keep.extend(dna_history::imputation_sites());
    if let Ok(scores) = dna_polygenic::score_positions(store) {
        keep.extend(scores.iter());
    }
    keep.extend(dna_ancient::imputation_sites(store));
    keep
}

/// La imputación compartida (`imputed_genome` de la aplicación) y la misma sin los genotipos
/// deducidos iguales a la referencia (`imputed_found`).
pub fn impute(g: &Genome, store: &Store) -> Result<(Genome, Genome), String> {
    let opt = dna_impute::Options { keep_reference_at: std::sync::Arc::new(imputation_sites(store)), ..Default::default() };
    let (imp, _) = dna_impute::impute(g, store, &opt, &|_, _| {}, &|| false).map_err(|e| e.to_string())?;
    let found = imp.without_deduced_reference();
    Ok((imp, found))
}

fn json<T: Serialize, E: std::fmt::Display>(r: Result<T, E>) -> Result<serde_json::Value, String> {
    r.map_err(|e| e.to_string()).and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string()))
}

/// Un apartado. `imputed`: (imputación completa, imputación sin la referencia deducida).
pub fn section(name: &str, read: &Genome, imputed: Option<(&Genome, &Genome)>, store: &Store, lang: &str) -> SectionRun {
    let t = Instant::now();
    let full = imputed.map(|i| i.0).unwrap_or(read);
    let found = imputed.map(|i| i.1).unwrap_or(read);
    let r = catch_unwind(AssertUnwindSafe(|| match name {
        "health" => json(dna_health::analyse(found, store, lang)),
        "drugs" => json(dna_health::drugs::analyse_drugs(found, store, lang)),
        "polygenic" => json(dna_polygenic::analyse(full, store, lang)),
        "traits" => json(dna_traits::analyse(full, store, lang)),
        "ancestry" => {
            let kept = imputed.map(|_| imputation_sites(store));
            json(dna_ancestry::analyse_with(full, store, lang, kept.as_ref()))
        }
        "ancient" => json(dna_ancient::analyse(full, store, &|| false)),
        "history" => json(dna_history::analyse(full, store, lang)),
        "archaic" => json(dna_archaic::analyse(found, store, lang)),
        "haplogroups" => json(dna_haplo::analyse(read, store, lang)),
        "extras" => json(dna_extras::analyse(read, imputed.map(|i| i.1), store, lang)),
        _ => Err(format!("apartado desconocido {name}")),
    }));
    let (report, error) = match r {
        Ok(Ok(v)) => (Some(v), None),
        Ok(Err(e)) => (None, Some(e)),
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            (None, Some(format!("PÁNICO: {msg}")))
        }
    };
    SectionRun { section: name.into(), imputed: imputed.is_some(), report, error, seconds: t.elapsed().as_secs_f64() }
}

/// Todos los apartados de un fichero.
pub fn all(read: &Genome, imputed: Option<(&Genome, &Genome)>, store: &Store, lang: &str, only: Option<&[&str]>) -> Vec<SectionRun> {
    SECTIONS.iter().filter(|s| only.is_none_or(|o| o.contains(s))).map(|s| section(s, read, imputed, store, lang)).collect()
}
