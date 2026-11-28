//! Your two copies separated with the files of your parents (phasing by trio or duo).
//!
//! Where you are heterozygous, a parent with two equal copies tells which allele came from
//! them, and so which came from the other side. With both parents, a heterozygous parent is
//! resolved by the other one; only when both are heterozygous too it stays unknown. A position
//! where your genotype cannot come from your parents' (Mendelian inconsistency) is a reading
//! error, a deletion, or a file that is not your parent's.
//!
//! On X: a son's only X comes from his mother; a daughter's X from her father is his only one.

use crate::align::Aligned;
use dna_db::genetic_map::GeneticMap;
use dna_extras::place::{Marker, Placed};
use dna_health::classic::Reliability;
use dna_db::Store;
use dna_health::findings::{Category, Finding, ToDbBuild, Zygosity};
use dna_core::{Build, Chrom, Genome, Sex};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhaseReason {
    /// Only one parent: positions where that parent is heterozygous stay unknown.
    OneParent,
    /// More than 1 % of the positions do not fit (a reading error is about 1 in 1,000).
    ManyInconsistencies,
    /// The file marked as parent does not share what a parent and child share.
    ParentNotConfirmed,
    /// Few positions read in both files (different chips).
    FewShared,
    /// Your X comes only from your mother: nothing to separate on it.
    MaleX,
    /// The file marked as father is a woman's and the one marked as mother a man's (their X
    /// and Y): they were used the other way round.
    RolesSwapped,
    /// The file marked as father is a woman's (two different X): it cannot be your father.
    FatherNotMale,
    /// The file marked as mother is a man's (one X and a Y): it cannot be your mother.
    MotherNotFemale,
}

#[derive(Clone, Debug, Serialize)]
pub struct PhaseChrom {
    pub chrom: String,
    pub chrom_index: u8,
    /// Your positions read also in a parent's file.
    pub compared: u32,
    /// Of those, where you are heterozygous (the ones with something to separate).
    pub het: u32,
    /// Heterozygous positions whose origin is known.
    pub phased: u32,
    /// Positions where your genotype cannot come from your parents'.
    pub inconsistent: u32,
    /// Length covered by the phased positions, in cM (first to last).
    pub span_cm: f64,
    pub reliability: Reliability,
    /// The method's level (`dna_extras::level`: separating by the parents' genotypes is
    /// reliable) when the reading lowered it.
    pub source_level: Option<Reliability>,
    pub reasons: Vec<PhaseReason>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Father,
    Mother,
    /// Both parents carry it: either could have passed it (or both, if you have two copies).
    Both,
    /// Neither parent carries it: a reading error is far more likely than a new mutation.
    Neither,
    /// The parents' files do not read that position.
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginReason {
    /// Seen in a parent: two files read it, which makes a reading error less likely, though a
    /// faulty probe can fail the same way on the same chip.
    SeenInParent,
    /// The other parent was not loaded: it is taken to come from them.
    OtherParentMissing,
    NotInParents,
    NotReadInParents,
    /// Your variant was already "Poor" in Health (very rare on a chip, deduced…).
    PoorInHealth,
    Imputed,
    /// You carry two copies and a parent read none: it does not fit inheritance (a reading
    /// error, a deletion in that parent, or not that parent).
    NotMendelian,
    /// You carry two copies: one came from each parent, also from the one not loaded or not
    /// read.
    TwoCopies,
}

/// With two copies (not on the X of a son) one came from each parent: a parent read with
/// none does not fit, and one parent carrying it means both. The origin, and the reason.
fn two_copies(origin: Origin, copies: u8, father: Option<u8>, mother: Option<u8>) -> (Origin, Option<OriginReason>) {
    if copies < 2 {
        return (origin, None);
    }
    if father == Some(0) || mother == Some(0) {
        return (origin, Some(OriginReason::NotMendelian));
    }
    match origin {
        Origin::Father | Origin::Mother => (Origin::Both, Some(OriginReason::TwoCopies)),
        _ => (origin, None),
    }
}

/// One of your disease variants (Health) and the parent it came from.
#[derive(Clone, Debug, Serialize)]
pub struct VariantOrigin {
    pub genes: Vec<String>,
    pub conditions: Vec<dna_health::names::ConditionName>,
    pub category: Category,
    pub variation_id: Option<i64>,
    pub rsid: Option<i64>,
    pub chrom: String,
    pub pos: u32,
    pub reference: String,
    pub alternate: String,
    pub genotype: String,
    pub copies: u8,
    pub zygosity: Zygosity,
    pub stars: u8,
    pub father_genotype: Option<String>,
    pub mother_genotype: Option<String>,
    pub father_copies: Option<u8>,
    pub mother_copies: Option<u8>,
    pub origin: Origin,
    pub health_reliability: Reliability,
    pub reliability: Reliability,
    /// The method's level (`dna_extras::level`) when the reading lowered it.
    pub source_level: Option<Reliability>,
    pub reasons: Vec<OriginReason>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PhaseReport {
    /// Ids of the parents' files used.
    pub father: Option<u32>,
    pub mother: Option<u32>,
    /// For each parent's file: whether it looks like your parent (None: could not compare).
    pub parents_confirmed: Vec<(u32, Option<bool>)>,
    pub chroms: Vec<PhaseChrom>,
    pub compared: u64,
    pub het: u64,
    pub phased: u64,
    pub inconsistent: u64,
    pub reliability: Option<Reliability>,
    /// The method's level when the reading lowered it (see `PhaseChrom::source_level`).
    pub source_level: Option<Reliability>,
    pub reasons: Vec<PhaseReason>,
    pub origins: Vec<VariantOrigin>,
}

/// The report and, for each of your markers, (allele from your father, allele from your
/// mother) when both are known.
pub struct Phased {
    pub report: PhaseReport,
    pub alleles: Vec<Option<(u8, u8)>>,
}

fn has(m: &Marker, a: u8) -> bool {
    m.a == a || m.b == a
}

fn hom(m: &Marker) -> bool {
    m.a == m.b
}

/// One position: (paternal, maternal) when known, and whether it is inconsistent.
fn one(you: &Marker, f: Option<&Marker>, mo: Option<&Marker>, x_male: bool, x_female: bool) -> (Option<(u8, u8)>, bool) {
    let (a, b) = (you.a, you.b);
    if x_male {
        // Your only X, from your mother.
        let bad = mo.is_some_and(|m| !has(m, a));
        return (None, bad);
    }
    // A father's X is single: a heterozygous call there is a reading error of his file.
    let f = if x_female { f.filter(|m| hom(m)) } else { f };
    if a == b {
        let bad = f.is_some_and(|m| !has(m, a)) || mo.is_some_and(|m| !has(m, a));
        return (if bad { None } else { Some((a, a)) }, bad);
    }
    let other = |x: u8| if x == a { b } else { a };
    let from = |m: &Marker| -> Option<Result<u8, ()>> {
        if hom(m) {
            Some(if m.a == a || m.a == b { Ok(m.a) } else { Err(()) })
        } else {
            None
        }
    };
    let pf = f.and_then(from);
    let pm = mo.and_then(from);
    match (pf, pm) {
        (Some(Err(())), _) | (_, Some(Err(()))) => (None, true),
        (Some(Ok(p)), Some(Ok(m))) => {
            if p == m {
                (None, true)
            } else {
                (Some((p, m)), false)
            }
        }
        (Some(Ok(p)), None) => {
            let m = other(p);
            if mo.is_some_and(|x| !has(x, m)) { (None, true) } else { (Some((p, m)), false) }
        }
        (None, Some(Ok(m))) => {
            let p = other(m);
            if f.is_some_and(|x| !has(x, p)) { (None, true) } else { (Some((p, m)), false) }
        }
        (None, None) => {
            // Heterozygous parents (or missing): unknown, but still a check.
            let bad = f.is_some_and(|x| !has(x, a) && !has(x, b)) || mo.is_some_and(|x| !has(x, a) && !has(x, b));
            (None, bad)
        }
    }
}

pub fn phase(you: &Placed, father: Option<&Aligned>, mother: Option<&Aligned>, you_male: bool, map: &GeneticMap) -> Phased {
    let n = you.markers.len();
    let mut alleles = vec![None; n];
    let mut chroms: Vec<PhaseChrom> = Vec::new();
    let one_parent = father.is_none() || mother.is_none();
    let mut i = 0;
    while i < n {
        let c = you.markers[i].chrom;
        let j = i + you.markers[i..].partition_point(|m| m.chrom == c);
        if c > 23 {
            i = j;
            continue;
        }
        let x = c == 23;
        // Of unknown sex, one X: heterozygous calls below 1 % (reading errors), as the sex of
        // the file (`dna_core::sex`); a single one does not make a daughter.
        let het_x = you.markers[i..j].iter().filter(|m| !m.haploid && m.a != m.b).count();
        let male = x && (you_male || (het_x as f64) < 0.01 * (j - i) as f64);
        let (mut compared, mut het, mut phased, mut bad) = (0u32, 0u32, 0u32, 0u32);
        let (mut first, mut last) = (None, None);
        for k in i..j {
            let y = &you.markers[k];
            let f = father.and_then(|a| a.at[k].as_ref());
            let m = mother.and_then(|a| a.at[k].as_ref());
            // On X a son's father says nothing.
            let f = if male { None } else { f };
            if f.is_none() && m.is_none() {
                continue;
            }
            compared += 1;
            if y.a != y.b {
                het += 1;
            }
            let (al, inconsistent) = one(y, f, m, male, x && !male);
            if inconsistent {
                bad += 1;
            }
            if let Some((p, q)) = al {
                alleles[k] = Some((p, q));
                if p != q {
                    phased += 1;
                    first.get_or_insert(y.pos);
                    last = Some(y.pos);
                }
            }
        }
        if compared > 0 {
            let span_cm = match (first, last) {
                (Some(s), Some(e)) => (map.cm(c, e) - map.cm(c, s)).max(0.0),
                _ => 0.0,
            };
            let mut reasons = Vec::new();
            if male {
                reasons.push(PhaseReason::MaleX);
            } else if one_parent {
                reasons.push(PhaseReason::OneParent);
            }
            let rate = bad as f64 / compared as f64;
            if rate > 0.01 {
                reasons.push(PhaseReason::ManyInconsistencies);
            }
            if compared < 500 {
                reasons.push(PhaseReason::FewShared);
            }
            let reliability = if rate > 0.05 {
                Reliability::Poor
            } else if rate > 0.01 || compared < 500 {
                Reliability::Fair
            } else {
                Reliability::Good
            };
            chroms.push(PhaseChrom {
                chrom: dna_extras::chrom_label(c),
                chrom_index: c,
                compared,
                het,
                phased,
                inconsistent: bad,
                span_cm,
                reliability,
                source_level: (reliability != Reliability::Good).then_some(Reliability::Good),
                reasons,
            });
        }
        i = j;
    }
    let sum = |f: fn(&PhaseChrom) -> u32| chroms.iter().map(|c| f(c) as u64).sum::<u64>();
    let (compared, het, phased, inconsistent) = (sum(|c| c.compared), sum(|c| c.het), sum(|c| c.phased), sum(|c| c.inconsistent));
    let mut reasons = Vec::new();
    if one_parent {
        reasons.push(PhaseReason::OneParent);
    }
    let rate = inconsistent as f64 / compared.max(1) as f64;
    if rate > 0.01 {
        reasons.push(PhaseReason::ManyInconsistencies);
    }
    if compared < 20_000 {
        reasons.push(PhaseReason::FewShared);
    }
    let reliability = (compared > 0).then_some({
        if rate > 0.05 {
            Reliability::Poor
        } else if rate > 0.01 || compared < 20_000 {
            Reliability::Fair
        } else {
            Reliability::Good
        }
    });
    Phased {
        report: PhaseReport {
            chroms,
            compared,
            het,
            phased,
            inconsistent,
            source_level: reliability.filter(|r| *r != Reliability::Good).map(|_| Reliability::Good),
            reliability,
            reasons,
            ..Default::default()
        },
        alleles,
    }
}

/// A file marked as parent that does not look like one makes the separation meaningless.
pub fn downgrade_unconfirmed(r: &mut PhaseReport) {
    if r.parents_confirmed.iter().any(|(_, ok)| *ok == Some(false)) {
        downgrade(r, PhaseReason::ParentNotConfirmed);
    }
}

/// Everything to "Poor", with the reason, like a file that is not your parent's.
fn downgrade(r: &mut PhaseReport, reason: PhaseReason) {
    r.reasons.push(reason);
    r.reliability = r.reliability.map(|_| Reliability::Poor);
    r.source_level = r.reliability.map(|_| Reliability::Good);
    for c in &mut r.chroms {
        c.reliability = Reliability::Poor;
        c.source_level = Some(Reliability::Good);
        c.reasons.push(reason);
    }
    for o in &mut r.origins {
        o.source_level = o.source_level.or(Some(o.reliability)).filter(|s| *s != Reliability::Poor);
        o.reliability = Reliability::Poor;
    }
}

/// Whether the files marked as father and mother fit, by the sex each file shows (its X and
/// Y, `Genome::sex`): a father's file must be a man's and a mother's a woman's. Returns the
/// two in the order to use (exchanged when both are the wrong way round) and the reason to
/// show. Parent and child share the same in both directions, so a file marked the other way
/// round is seen only by its sex or, with both parents, by the one that is not related.
pub fn check_roles(father: Option<(usize, Sex)>, mother: Option<(usize, Sex)>) -> (Option<usize>, Option<usize>, Vec<PhaseReason>) {
    let father_female = father.is_some_and(|f| f.1 == Sex::Female);
    let mother_male = mother.is_some_and(|m| m.1 == Sex::Male);
    let (f, m) = (father.map(|x| x.0), mother.map(|x| x.0));
    if father_female && mother_male {
        return (m, f, vec![PhaseReason::RolesSwapped]);
    }
    let mut reasons = Vec::new();
    if father_female {
        reasons.push(PhaseReason::FatherNotMale);
    }
    if mother_male {
        reasons.push(PhaseReason::MotherNotFemale);
    }
    (f, m, reasons)
}

/// Adds the reasons of `check_roles`: a parent of the wrong sex makes the separation
/// meaningless (as a file that is not your parent's); exchanged files only say so.
pub fn apply_roles(r: &mut PhaseReport, reasons: &[PhaseReason]) {
    for &reason in reasons {
        if reason == PhaseReason::RolesSwapped {
            r.reasons.push(reason);
        } else {
            downgrade(r, reason);
        }
    }
}

/// The parent's copies of the variant (None when their file does not read it). The lines are
/// found as Health finds them (`file_lines`: by the rsid only where it is the variant's
/// position).
fn copies_in(g: &Genome, f: &Finding, db_build: Build, to_db: Option<&ToDbBuild>) -> Option<(u8, String)> {
    let chrom = Chrom::parse(&f.chrom)?;
    dna_health::findings::file_lines(g, chrom, f.pos, f.rsid, db_build, to_db)
        .into_iter()
        .filter(|v| v.genotype.is_called() && v.imputed.is_none())
        .find_map(|v| dna_health::findings::dosage(v, &f.reference, &f.alternate).filter(|d| !d.2).map(|d| (d.0, v.genotype.display())))
}

/// From which parent each of your disease variants came (pathogenic or likely pathogenic).
/// `store` gives the chains for a parent's file on another build than ClinVar's.
pub fn origins(findings: &[Finding], db_build: Build, father: Option<&Genome>, mother: Option<&Genome>, you_male: bool, store: &Store) -> Vec<VariantOrigin> {
    let father_lift = father.and_then(|g| ToDbBuild::load(store, g.build, db_build));
    let mother_lift = mother.and_then(|g| ToDbBuild::load(store, g.build, db_build));
    let mut out = Vec::new();
    for f in findings.iter().filter(|f| matches!(f.category, Category::Pathogenic | Category::LikelyPathogenic)) {
        let x = f.chrom == "X";
        // A son's X: only his mother's file says anything.
        let fa = if x && you_male { None } else { father.map(|g| copies_in(g, f, db_build, father_lift.as_ref())) };
        let mo = mother.map(|g| copies_in(g, f, db_build, mother_lift.as_ref()));
        let fc = fa.as_ref().and_then(|o| o.as_ref().map(|x| x.0));
        let mc = mo.as_ref().and_then(|o| o.as_ref().map(|x| x.0));
        let in_f = fc.is_some_and(|c| c > 0);
        let in_m = mc.is_some_and(|c| c > 0);
        let father_known = fc.is_some();
        let mother_known = mc.is_some();
        let mut reasons = Vec::new();
        let origin = match (in_f, in_m) {
            (true, true) => Origin::Both,
            (true, false) => Origin::Father,
            (false, true) => Origin::Mother,
            (false, false) => {
                if (father_known && mother_known) || (x && you_male && mother_known) {
                    Origin::Neither
                } else if father_known && father.is_some() && mother.is_none() {
                    reasons.push(OriginReason::OtherParentMissing);
                    Origin::Mother
                } else if mother_known && mother.is_some() && father.is_none() && !(x && you_male) {
                    reasons.push(OriginReason::OtherParentMissing);
                    Origin::Father
                } else {
                    Origin::Unknown
                }
            }
        };
        let son_x = x && you_male;
        let (origin, two) = if son_x { (origin, None) } else { two_copies(origin, f.copies, fc, mc) };
        if two == Some(OriginReason::TwoCopies) {
            reasons.retain(|r| *r != OriginReason::OtherParentMissing);
        }
        let seen = in_f || in_m;
        if seen {
            reasons.push(OriginReason::SeenInParent);
        }
        reasons.extend(two);
        match origin {
            Origin::Neither => reasons.push(OriginReason::NotInParents),
            Origin::Unknown => reasons.push(OriginReason::NotReadInParents),
            _ => {}
        }
        if f.imputed.is_some() {
            reasons.push(OriginReason::Imputed);
        } else if f.reliability == Reliability::Poor {
            reasons.push(OriginReason::PoorInHealth);
        }
        let rare_chip = f.reasons.contains(&dna_health::findings::Reason::ChipRare);
        // The method (`dna_extras::level`): seen in one parent's file, reliable; inferred from
        // the absence in the only parent loaded, or carried by both, doubtful; not in the
        // parents or not read in them, unreliable.
        let method = if matches!(origin, Origin::Neither | Origin::Unknown) || two == Some(OriginReason::NotMendelian) {
            Reliability::Poor
        } else if !seen || origin == Origin::Both {
            Reliability::Fair
        } else {
            Reliability::Good
        };
        // The reading: deduced, unreliable; very rare and read by chips (a faulty probe fails
        // alike in both) or already unreliable in Health, doubtful.
        let reading = if f.imputed.is_some() {
            Reliability::Poor
        } else if rare_chip || f.reliability == Reliability::Poor {
            Reliability::Fair
        } else {
            Reliability::Good
        };
        let (reliability, source_level) = dna_extras::level::with_reading(method, reading);
        out.push(VariantOrigin {
            genes: f.genes.clone(),
            conditions: f.conditions.clone(),
            category: f.category,
            variation_id: f.variation_id,
            rsid: f.rsid,
            chrom: f.chrom.clone(),
            pos: f.pos,
            reference: f.reference.clone(),
            alternate: f.alternate.clone(),
            genotype: f.genotype.clone(),
            copies: f.copies,
            zygosity: f.zygosity,
            stars: f.stars,
            father_genotype: fa.flatten().map(|x| x.1),
            mother_genotype: mo.flatten().map(|x| x.1),
            father_copies: fc,
            mother_copies: mc,
            origin,
            health_reliability: f.reliability,
            reliability,
            source_level,
            reasons,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::align::Aligned;

    fn mk(pos: u32, a: u8, b: u8) -> Marker {
        Marker { chrom: 1, pos, a, b, haploid: false }
    }

    #[test]
    fn trio_and_duo() {
        // You A/G at 1 (father A/A, mother G/G); A/G at 2 (father A/G, mother A/A: from the
        // mother A, from the father G); A/G at 3 both A/G: unknown; G/G at 4 with father A/A:
        // inconsistent.
        let you = Placed { markers: vec![mk(1, 0, 2), mk(2, 0, 2), mk(3, 0, 2), mk(4, 2, 2)], on_grch37: true, assumed: 0 };
        let f = Aligned { at: vec![Some(mk(1, 0, 0)), Some(mk(2, 0, 2)), Some(mk(3, 0, 2)), Some(mk(4, 0, 0))], shared: 4, discordant: 0 };
        let m = Aligned { at: vec![Some(mk(1, 2, 2)), Some(mk(2, 0, 0)), Some(mk(3, 0, 2)), Some(mk(4, 2, 2))], shared: 4, discordant: 0 };
        let map = GeneticMap::approximate();
        let r = phase(&you, Some(&f), Some(&m), false, &map);
        assert_eq!(r.alleles[0], Some((0, 2)));
        assert_eq!(r.alleles[1], Some((2, 0)));
        assert_eq!(r.alleles[2], None);
        assert_eq!(r.alleles[3], None);
        assert_eq!(r.report.het, 3);
        assert_eq!(r.report.phased, 2);
        assert_eq!(r.report.inconsistent, 1);
        // Only the father: position 2 stays unknown.
        let d = phase(&you, Some(&f), None, false, &map);
        assert_eq!(d.alleles[0], Some((0, 2)));
        assert_eq!(d.alleles[1], None);
        assert!(d.report.reasons.contains(&PhaseReason::OneParent));
    }

    /// The files marked as father and mother, by their sex: exchanged when both are the wrong
    /// way round, everything "Poor" when only one is.
    /// Two copies with the mother read in none: not "from the father", reliable; with one
    /// parent only, from both.
    #[test]
    fn two_copies_come_from_both() {
        assert_eq!(two_copies(Origin::Father, 2, Some(1), Some(0)), (Origin::Father, Some(OriginReason::NotMendelian)));
        assert_eq!(two_copies(Origin::Father, 2, Some(1), None), (Origin::Both, Some(OriginReason::TwoCopies)));
        assert_eq!(two_copies(Origin::Both, 2, Some(1), Some(1)), (Origin::Both, None));
        assert_eq!(two_copies(Origin::Father, 1, Some(1), Some(0)), (Origin::Father, None));
    }

    #[test]
    fn roles_by_sex() {
        let (f, m, r) = check_roles(Some((0, Sex::Male)), Some((1, Sex::Female)));
        assert_eq!((f, m, r), (Some(0), Some(1), vec![]));
        let (f, m, r) = check_roles(Some((0, Sex::Female)), Some((1, Sex::Male)));
        assert_eq!((f, m, r), (Some(1), Some(0), vec![PhaseReason::RolesSwapped]));
        // Your daughter's file marked as your father's.
        let (f, m, r) = check_roles(Some((0, Sex::Female)), None);
        assert_eq!((f, m, r.clone()), (Some(0), None, vec![PhaseReason::FatherNotMale]));
        let (_, _, r2) = check_roles(Some((0, Sex::Unknown)), Some((1, Sex::Male)));
        assert_eq!(r2, vec![PhaseReason::MotherNotFemale]);
        let mut rep = PhaseReport { reliability: Some(Reliability::Good), ..Default::default() };
        apply_roles(&mut rep, &r);
        assert_eq!(rep.reliability, Some(Reliability::Poor));
        let mut rep = PhaseReport { reliability: Some(Reliability::Good), ..Default::default() };
        apply_roles(&mut rep, &[PhaseReason::RolesSwapped]);
        assert_eq!((rep.reliability, rep.reasons), (Some(Reliability::Good), vec![PhaseReason::RolesSwapped]));
    }

    #[test]
    fn x_of_a_son_comes_from_his_mother() {
        let x = |pos, a| Marker { chrom: 23, pos, a, b: a, haploid: true };
        let you = Placed { markers: vec![x(1, 0), x(2, 1)], on_grch37: true, assumed: 0 };
        let m = Aligned { at: vec![Some(Marker { chrom: 23, pos: 1, a: 0, b: 2, haploid: false }), Some(Marker { chrom: 23, pos: 2, a: 0, b: 0, haploid: false })], shared: 2, discordant: 0 };
        let r = phase(&you, None, Some(&m), true, &GeneticMap::approximate());
        assert_eq!(r.report.chroms[0].inconsistent, 1);
        assert!(r.report.chroms[0].reasons.contains(&PhaseReason::MaleX));
        // Sex unknown: one heterozygous call among 200 (an error) is still one X.
        let mut markers: Vec<Marker> = (1..=200).map(|p| Marker { chrom: 23, pos: p * 10_000, a: 0, b: 0, haploid: false }).collect();
        markers[100].b = 2;
        let you = Placed { markers, on_grch37: true, assumed: 0 };
        let m = Aligned { at: (1..=200).map(|p| Some(Marker { chrom: 23, pos: p * 10_000, a: 0, b: 0, haploid: false })).collect(), shared: 200, discordant: 0 };
        let r = phase(&you, None, Some(&m), false, &GeneticMap::approximate());
        assert!(r.report.chroms[0].reasons.contains(&PhaseReason::MaleX), "{:?}", r.report.chroms[0].reasons);
    }

    /// A parent's chip that names with the variant's rsid a probe somewhere else (rs421016,
    /// GBA1 L444P, in the pseudogene GBAP1) does not read the variant: not "from both".
    #[test]
    fn parent_line_named_by_the_rsid_elsewhere_is_not_read() {
        let mut f = crate::carriers::tests::finding("GBA1", 155205043, 2, "AR", "1", Reliability::Good);
        f.rsid = Some(421016);
        let chip = |line: &str| {
            let text = format!("# This data file generated by 23andMe\n# build 37\n{line}");
            Genome::from_parsed(dna_core::reader::read_text(std::io::Cursor::new(text.into_bytes())).unwrap())
        };
        let dir = tempfile::tempdir().unwrap();
        let store = dna_db::Store::new(dir.path().join("data")).unwrap();
        let elsewhere = chip("rs421016\t1\t155184416\tGG\n");
        let here = chip("rs421016\t1\t155205043\tAG\n");
        let o = origins(std::slice::from_ref(&f), Build::GRCh37, Some(&elsewhere), Some(&here), false, &store);
        assert_eq!((o[0].father_copies, o[0].mother_copies), (None, Some(1)));
        assert_eq!(o[0].origin, Origin::Both);
        let o = origins(std::slice::from_ref(&f), Build::GRCh37, Some(&elsewhere), Some(&elsewhere), false, &store);
        assert_eq!((o[0].father_copies, o[0].mother_copies, o[0].origin), (None, None, Origin::Unknown));
    }
}
