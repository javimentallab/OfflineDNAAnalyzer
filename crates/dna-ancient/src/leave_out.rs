//! Developer tool (`dna-testbench accuracy`, see docs/aciertos-origen.md): the peoples of
//! history of an AADR person, with that person left out of every group, from calls given
//! directly (as `tests_world.rs` does) and without the rest of the section (the published
//! models, the world model of ancient sources and the nearest people), which are not needed
//! to measure them. The fits are the section's own (`count`, `fit_peoples`, the peoples part
//! of `fit_world` and `fit_by_era`).
//! `nearest_excluding` da la lista de personas y grupos más cercanos del apartado, con la
//! persona fuera (la misma función que usa `analyse_excluding`).

use crate::calls::{self, Call, Calls};
use crate::{count, fit_by_era, fit_peoples, peoples, world_model, AncientError, GroupMatch, IndividualMatch};
use dna_db::aadr::Aadr;
use dna_db::aadr_pca::Coords;
use std::collections::HashSet;

/// The calls of one AADR record: every autosomal position read that is not A/T or C/G, and
/// only those of `mask` (indices of AADR positions) when given, as a chip would read them.
pub fn record_calls(aadr: &Aadr, rec: &[u8], mask: Option<&HashSet<u32>>) -> Calls {
    let mut out = Calls::default();
    for (j, snp) in aadr.snps.iter().enumerate() {
        let v = dna_db::aadr::genotype(rec, j);
        if v == 3 || !(1..=22).contains(&snp.chrom) || calls::ambiguous(snp.a1, snp.a2) || mask.is_some_and(|m| !m.contains(&(j as u32))) {
            continue;
        }
        out.list.push(Call { snp: j as u32, copies: v, imputed: false });
    }
    out
}

/// The peoples of history (all eras, with the world mixture, and era by era) for `calls`,
/// leaving the person `exclude` (individual id) out of every group.
pub fn peoples_excluding(aadr: &Aadr, calls: &Calls, exclude: Option<&str>) -> Result<peoples::PeoplesReport, AncientError> {
    let cancelled = || false;
    let counted = count(aadr, calls, exclude, &cancelled)?;
    let mut report = fit_peoples(aadr, calls, &counted, &cancelled);
    let model_group = |labels: &[&str]| counted.groups.iter().position(|g| *g == labels).map(|i| (&counted.pops[i], counted.members[i].as_slice()));
    let of = peoples::pops_of(&counted.peoples, &counted.people_pops);
    report.world = world_model::fit_peoples(aadr, calls, &counted.peoples, &of, &model_group, false, world_model::threads(), &cancelled);
    report.by_period = fit_by_era(aadr, calls, &counted, &cancelled);
    Ok(report)
}

/// Las personas y los grupos antiguos más cercanos (enteros, sin la lista corta del informe),
/// como los calcula el apartado (`analyse_excluding`), con la persona `exclude` fuera de la
/// lista y del centro de su grupo; `coords` son los de `Aadr::pca` y `you`, el sitio de las
/// llamadas entre los componentes. Devuelve también cuántas personas no salen por tener muy
/// pocas posiciones.
pub fn nearest_excluding(aadr: &Aadr, coords: &[Coords], you: &Coords, exclude: Option<&str>) -> (Vec<IndividualMatch>, Vec<GroupMatch>, u32) {
    crate::nearest(aadr, coords, you, exclude)
}
