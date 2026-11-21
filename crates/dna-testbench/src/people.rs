//! Las personas del banco: 12 de 1000 Genomes fase 3 (datos de acceso abierto, consentimiento
//! para publicarlos sin restricciones), de las cinco superpoblaciones, hombres y mujeres.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Person {
    pub sample: String,
    pub pop: String,
    pub super_pop: String,
    /// `male` o `female`, como lo da 1000 Genomes.
    pub sex: String,
    /// Índice en el orden de los genotipos de la fase 3 (el del panel de imputación).
    pub index: usize,
}

impl Person {
    pub fn is_male(&self) -> bool {
        self.sex == "male"
    }
}

/// Muestra, población esperada y sexo esperado (se comprueban contra la lista de 1000 Genomes).
pub const CHOSEN: &[(&str, &str, &str)] = &[
    ("HG00096", "GBR", "male"),
    ("NA12878", "CEU", "female"),
    ("HG01500", "IBS", "male"),
    ("NA18488", "YRI", "female"),
    ("NA19020", "LWK", "male"),
    ("HG02923", "ESN", "male"),
    ("HG01565", "PEL", "male"),
    ("NA19648", "MXL", "female"),
    ("NA18530", "CHB", "male"),
    ("NA18939", "JPT", "female"),
    ("NA20845", "GIH", "male"),
    ("HG03007", "BEB", "female"),
];

/// Nombre del fichero de la lista de muestras de la fase 3.
pub const PANEL_FILE: &str = "integrated_call_samples_v3.20130502.ALL.panel";

/// Lee la lista de muestras (en el orden de los VCF de la fase 3) y devuelve las elegidas.
pub fn load(panel: &std::path::Path) -> std::io::Result<Vec<Person>> {
    let text = std::fs::read_to_string(panel)?;
    let mut out = Vec::new();
    let rows: Vec<Vec<&str>> = text.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|c| c.len() >= 4).collect();
    for &(s, pop, sex) in CHOSEN {
        let (i, c) = rows
            .iter()
            .enumerate()
            .find(|(_, c)| c[0] == s)
            .ok_or_else(|| std::io::Error::other(format!("{s} no está en la lista de 1000 Genomes")))?;
        if c[1] != pop || c[3] != sex {
            return Err(std::io::Error::other(format!("{s}: la lista dice {} {}, se esperaba {pop} {sex}", c[1], c[3])));
        }
        out.push(Person { sample: s.into(), pop: c[1].into(), super_pop: c[2].into(), sex: c[3].into(), index: i });
    }
    Ok(out)
}

/// Lo guardado por `prepare` (`people.json`).
pub fn saved() -> Option<Vec<Person>> {
    serde_json::from_slice(&std::fs::read(crate::paths::bench_dir().join("people.json")).ok()?).ok()
}
