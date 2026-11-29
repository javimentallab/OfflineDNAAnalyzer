//! Haplogroups section: the mitochondrial lineage (PhyloTree Build 17, mother's line) and the
//! Y-chromosome lineage (YFull YTree, father's line, men only), from the root of each tree
//! down to the deepest branch the file can confirm, with the markers for and against every
//! branch and where and when the main branches arose (table made for the program from the
//! cited studies).
//!
//! Mitochondrial positions are the same in every build (rCRS numbering). Y positions are
//! moved to GRCh38, the build of YBrowse, with the UCSC chains. The program's imputation is
//! only autosomal: it never deduces mitochondrial or Y positions, so it is not used here.

pub mod ancient;
pub mod kg;
pub mod mt;
pub mod origins;
pub mod tree;
pub mod seq_sites;
pub mod y;

use dna_core::{Allele, Build, Chrom, Genome, Genotype, Sex};
use dna_db::Store;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum HaploError {
    #[error("PhyloTree is not installed")]
    MissingPhyloTree,
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
}

/// How far a result can be trusted (the tabs of every section).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Reliability {
    Good,
    Fair,
    Poor,
}

/// What the file reads at a marker.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The allele after the mutation: in favour of the branch.
    Derived,
    /// The allele before it: against the branch.
    Ancestral,
    /// Neither of the two.
    Other,
    /// Not in the file.
    Unread,
}

/// A mutation that defines a branch, and what your file reads there.
#[derive(Clone, Debug, Serialize)]
pub struct Marker {
    /// `A2706G` (mitochondria) or `M269` (Y).
    pub name: String,
    /// Other names of the same Y SNP.
    pub synonyms: Vec<String>,
    /// rCRS position (mitochondria) or GRCh38 position (Y).
    pub pos: u32,
    /// Position in your file when it is on another build (Y).
    pub file_pos: Option<u32>,
    pub rsid: Option<u32>,
    pub ancestral: String,
    pub derived: String,
    pub yours: Option<String>,
    pub state: State,
    /// Between brackets in PhyloTree: recurrent or unstable in the clade; not counted.
    pub unstable: bool,
    /// Reversion to an earlier state (`!` in PhyloTree).
    pub back: u8,
    /// Changed again further down your line (a back mutation): not counted here.
    pub reverted_later: bool,
    /// The position mutates in many branches of the tree: weighs less.
    pub recurrent: bool,
}

/// A date estimate in years before present, with its interval.
#[derive(Clone, Debug, Serialize)]
pub struct Age {
    pub years: i64,
    pub low: Option<i64>,
    pub high: Option<i64>,
}

/// Where and when a branch arose or spread, from published studies.
#[derive(Clone, Debug, Serialize)]
pub struct Origin {
    pub lat: f64,
    pub lon: f64,
    pub place: String,
    pub story: String,
    /// Written age (mitochondria); the Y ages come from YFull.
    pub when: Option<String>,
    pub source: String,
}

/// One branch of your line, from the root down.
#[derive(Clone, Debug, Serialize)]
pub struct Branch {
    /// Empty for the PhyloTree branches without a name.
    pub name: String,
    pub depth: u32,
    /// Mutations as written in the tree (PhyloTree, with insertions and deletions).
    pub written: String,
    /// SNPs that define the branch in the tree.
    pub markers_total: u32,
    pub markers_read: u32,
    pub derived: u32,
    pub ancestral: u32,
    /// Mitochondria: every substitution of the branch; Y: only the ones your file reads.
    pub markers: Vec<Marker>,
    pub reliability: Reliability,
    /// The level its markers gave, when the reading of the file lowered it (the numbering of
    /// the mitochondria in doubt, `lower_for_mt_numbering`); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub reasons: Vec<String>,
    /// YFull estimates: when the branch split from its sisters, and the common ancestor of
    /// the men who carry it today.
    pub formed: Option<Age>,
    pub tmrca: Option<Age>,
    pub origin: Option<Origin>,
    pub children: u32,
}

/// A branch just below yours, and what your file reads of it.
#[derive(Clone, Debug, Serialize)]
pub struct Next {
    pub name: String,
    pub markers_total: u32,
    pub markers_read: u32,
    pub derived: u32,
    pub ancestral: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct Alternative {
    pub name: String,
    /// Path to it: the names of its last few branches.
    pub under: String,
    /// Points below yours (each marker counts one or two points).
    pub behind: i64,
}

/// The result for one tree (mitochondria or Y).
#[derive(Clone, Debug, Serialize)]
pub struct TreeResult {
    /// `ok`, `no_data` (the file reads too few positions of the tree), `female` (no Y),
    /// `missing_bases` (see `missing`) or `unknown_build`.
    pub status: String,
    pub version: String,
    /// Your haplogroup: the deepest branch the file confirms (the nearest named one).
    pub haplogroup: String,
    /// The deepest of your branches with a known origin (the "thick branch").
    pub major: String,
    pub reliability: Reliability,
    /// The level the markers of the line gave, when the reading of the file lowered it (the
    /// numbering of the mitochondria in doubt, `lower_for_mt_numbering`); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_level: Option<Reliability>,
    pub reasons: Vec<String>,
    /// Why it stops there: `leaf`, `next_unread`, `next_ancestral`, `next_mixed`, `conflict`.
    pub stop: String,
    pub path: Vec<Branch>,
    pub next: Vec<Next>,
    pub next_total: u32,
    pub alternatives: Vec<Alternative>,
    /// Mitochondria: your differences from the sequence expected for your branch; Y: your
    /// derived markers outside your line.
    pub unexplained: Vec<Marker>,
    pub unexplained_total: u32,
    pub positions_read: u32,
    pub positions_total: u32,
    /// Markers for and against your line, counted over the whole path.
    pub path_for: u32,
    pub path_against: u32,
    pub missing: Vec<String>,
}

impl TreeResult {
    pub fn empty(status: &str) -> TreeResult {
        TreeResult {
            status: status.into(),
            version: String::new(),
            haplogroup: String::new(),
            major: String::new(),
            reliability: Reliability::Poor,
            source_level: None,
            reasons: Vec::new(),
            stop: String::new(),
            path: Vec::new(),
            next: Vec::new(),
            next_total: 0,
            alternatives: Vec::new(),
            unexplained: Vec::new(),
            unexplained_total: 0,
            positions_read: 0,
            positions_total: 0,
            path_for: 0,
            path_against: 0,
            missing: Vec::new(),
        }
    }
}

/// A Y marker of your file found in YBrowse, and how it fits the tree and your line.
#[derive(Clone, Debug, Serialize)]
pub struct YMarkerItem {
    pub marker: Marker,
    /// YFull branch of the SNP, empty when YFull does not place it.
    pub branch: String,
    /// `on_path` (derived on your line), `off_path` (ancestral outside it), `no_branch`,
    /// `other_allele`, `against` (ancestral on your line) or `outside` (derived outside it).
    pub fit: String,
    pub reliability: Reliability,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Coverage {
    pub mt_calls: u32,
    /// Two different letters at a mitochondrial position (heteroplasmy or a chip error): not used.
    pub mt_mixed: u32,
    pub mt_in_tree: u32,
    /// Mitochondrial calls read on the other strand and turned over (chips).
    pub mt_turned: u32,
    /// The file numbers the mitochondria on the old Yoruba sequence (NC_001807, GRCh36 and
    /// UCSC hg19): moved to the rCRS numbering.
    pub mt_yoruba: bool,
    pub y_calls: u32,
    pub y_mixed: u32,
    /// Y calls placed on GRCh38.
    pub y_placed: u32,
    pub y_in_ybrowse: u32,
    pub y_in_yfull: u32,
    /// Y calls read on the other strand and turned over.
    pub y_turned: u32,
    /// Positions deduced by imputation in the file analysed (never used here).
    pub imputed_ignored: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct HaploReport {
    pub chip: bool,
    pub sex: Sex,
    pub build: Build,
    /// The Y positions were moved from another build.
    pub lifted: bool,
    pub mt: TreeResult,
    pub y: TreeResult,
    pub y_markers: Vec<YMarkerItem>,
    pub coverage: Coverage,
    pub bases_used: Vec<BaseUse>,
    /// Ancient people of the AADR who share your lines (base `aadr_haplogroups`); `None`
    /// when it is not installed.
    pub aadr: Option<ancient::AadrHaplo>,
    /// Your haplogroups among the present-day people of 1000 Genomes (base `kg_haplogroups`);
    /// None when it is not installed.
    pub kg: Option<kg::KgReport>,
}

pub(crate) fn base_letter(c: u8) -> String {
    dna_db::postable::code_base(c).to_string()
}

fn code(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(0),
        Allele::C => Some(1),
        Allele::G => Some(2),
        Allele::T => Some(3),
        _ => None,
    }
}

/// The single base read at a haploid position (mitochondria, male Y). Two equal letters
/// count as one; two different letters are a mixed call (`Err`).
pub(crate) fn single_base(g: &Genotype) -> Option<Result<u8, ()>> {
    match g {
        Genotype::Haploid(a) => code(a).map(Ok),
        Genotype::Diploid(a, b) if a == b => code(a).map(Ok),
        Genotype::Diploid(a, b) if code(a).is_some() && code(b).is_some() => Some(Err(())),
        _ => None,
    }
}

/// Reliability of a branch from the markers your file reads.
pub(crate) fn judge_branch(derived: u32, ancestral: u32, total: u32) -> (Reliability, Vec<String>) {
    if derived + ancestral == 0 {
        let why = if total == 0 { "no_markers" } else { "not_read" };
        return (Reliability::Poor, vec![why.into()]);
    }
    if derived >= 2 && ancestral == 0 {
        (Reliability::Good, vec!["several_for".into()])
    } else if derived >= 1 && ancestral == 0 {
        (Reliability::Fair, vec!["one_for".into()])
    } else if derived > ancestral {
        (Reliability::Fair, vec!["mostly_for".into()])
    } else {
        (Reliability::Poor, vec!["against".into()])
    }
}

/// Reliability of the haplogroup: markers for and against over the whole line, and whether
/// the last branch has evidence of its own.
pub(crate) fn judge_result(path_for: u32, path_against: u32, own_for: u32, conflict: bool) -> (Reliability, Vec<String>) {
    let mut reasons = Vec::new();
    let total = path_for + path_against;
    let share_against = if total > 0 { path_against as f64 / total as f64 } else { 1.0 };
    let mut r = if path_for >= 3 && share_against <= 0.1 && own_for >= 1 {
        Reliability::Good
    } else if path_for >= 1 && share_against <= 0.25 {
        Reliability::Fair
    } else {
        Reliability::Poor
    };
    reasons.push(if share_against <= 0.1 { "consistent" } else if share_against <= 0.25 { "some_against" } else { "many_against" }.into());
    if own_for == 0 {
        reasons.push("last_inferred".into());
    }
    if path_for < 3 {
        reasons.push("few_markers".into());
    }
    if conflict {
        reasons.push("conflict".into());
        r = r.max(Reliability::Fair);
    }
    (r, reasons)
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<HaploReport, HaploError> {
    let conn = store.open("phylotree")?.ok_or(HaploError::MissingPhyloTree)?;
    let mut coverage = Coverage { imputed_ignored: g.imputed_count() as u64, ..Default::default() };
    let origins = origins::Origins::load(lang);

    // Mitochondria: read positions only (the imputation never deduces them). Every position a
    // record says something of (a mixture, a `./.`, the bases of an insertion or deletion):
    // never the rCRS by default.
    let mut read_calls = std::collections::HashMap::new();
    let mut listed: std::collections::HashSet<u32> = std::collections::HashSet::new();
    for v in g.variants.iter().filter(|v| v.chrom == Chrom::MT && v.imputed.is_none()) {
        let len = v.reference.as_deref().map_or(1, |r| r.len().max(1)) as u32;
        listed.extend(v.pos..v.pos + len);
        match single_base(&v.genotype) {
            Some(Ok(b)) => {
                read_calls.insert(v.pos, b);
            }
            Some(Err(())) => coverage.mt_mixed += 1,
            None => {}
        }
    }
    coverage.mt_calls = read_calls.len() as u32;
    let mt_tree = mt::MtTree::load(&conn)?;
    // On the rCRS, from the file's own numbering: told once for every section, from the header
    // and the bases read (`Genome::mt`, `dna_core::mt::decide`).
    let yoruba = g.mt.numbering == Some(dna_core::mt::Numbering::Yoruba);
    let mut mt_calls = if yoruba { read_calls.into_iter().filter_map(|(p, b)| mt::yoruba_to_rcrs(p).map(|r| (r, b))).collect() } else { read_calls };
    coverage.mt_yoruba = yoruba;
    // A VCF that lists only the differences of a whole genome (or a gVCF): where it has
    // mitochondrial records, a position of the tree it does not list reads as the rCRS. Not a
    // VCF made from a chip, which lists the positions read (the rCRS ones too) and nothing
    // else, nor one that may be an exome or a panel (`Listing::VariantsOnly`): there a position
    // not listed was not tested.
    if g.assumes_reference() && !mt_calls.is_empty() {
        let listed: std::collections::HashSet<u32> = if yoruba { listed.iter().filter_map(|&p| mt::yoruba_to_rcrs(p)).collect() } else { listed };
        let blocks = g.listing == dna_core::Listing::ReferenceBlocks;
        fill_rcrs(&mut mt_calls, mt_tree.rcrs(), &listed, &|p| !blocks || (!yoruba && g.absent_is_reference(Chrom::MT, p)));
    } else if g.format.is_chip() {
        // A VCF and sequencing reads (BAM, CRAM, mitochondrial FASTA) are always on the
        // forward strand: only chips can have it turned.
        coverage.mt_turned = mt_tree.resolve_strand(&mut mt_calls);
    }
    let mut mt = mt::analyse(&mt_tree, &mt_calls, &origins);
    // Before the ancient people and 1000 Genomes, which take the level of your line.
    lower_for_mt_numbering(&mut mt, &g.mt);
    mt.version = store.installed("phylotree").map(|i| i.version).unwrap_or_default();
    coverage.mt_in_tree = mt.positions_read;

    let (y, y_markers, lifted) = y::analyse(g, store, &origins, &mut coverage)?;
    let kg = kg::analyse(store, &mt_tree, &mt, &y);

    let mut bases_used = Vec::new();
    let mut used = |id: &str| {
        if store.is_current(id) {
            bases_used.push(BaseUse { id: id.into(), version: store.installed(id).map(|i| i.version).unwrap_or_default() });
        }
    };
    used("phylotree");
    if y.status == "ok" || y.status == "no_data" {
        used("yfull_ytree");
        used("ybrowse_snps");
        if lifted {
            if g.build == Build::GRCh36 {
                used("liftover_grch36");
            }
            used("chain_grch37_38");
        }
    }
    if kg.as_ref().is_some_and(|k| k.error.is_none()) {
        used(kg::BASE);
    }
    let aadr = ancient::analyse(store, &mt_tree, &mt, &y)?;
    if aadr.is_some() {
        bases_used.push(BaseUse { id: ancient::BASE.into(), version: aadr.as_ref().map(|a| a.version.clone()).unwrap_or_default() });
    }
    Ok(HaploReport { chip: g.format.is_chip(), sex: g.sex, build: g.build, lifted, mt, y, y_markers, coverage, bases_used, aadr, kg })
}

/// With the numbering of the file's mitochondria in doubt (`Genome::mt`,
/// `dna_core::mt::decide`: the rCRS or the Yoruba sequence of UCSC hg19's `chrM`, two bases
/// apart), a marker read past 302 may be another position's. Every branch that rests on one
/// such marker, and the haplogroup, go down to Poco fiable, the level the markers gave kept in
/// `source_level` (the card warns), with the reason `mt_numbering`: the same rule as
/// Medicines (note `mt_numbering`) and Health (reason `mt_numbering`). The markers are on the
/// rCRS; 1 to 302 are the same position in both numberings, so `unsure_at` tells them apart
/// on either.
pub(crate) fn lower_for_mt_numbering(t: &mut TreeResult, mt: &dna_core::mt::MtNumbering) {
    if !mt.doubtful || t.status != "ok" {
        return;
    }
    let lower = |r: &mut Reliability, s: &mut Option<Reliability>| {
        if *r != Reliability::Poor {
            *s = Some(*r);
            *r = Reliability::Poor;
        }
    };
    let mut any = false;
    for b in &mut t.path {
        if b.markers.iter().any(|m| matches!(m.state, State::Derived | State::Ancestral) && mt.unsure_at(m.pos)) {
            any = true;
            lower(&mut b.reliability, &mut b.source_level);
            b.reasons.push("mt_numbering".into());
        }
    }
    if any {
        lower(&mut t.reliability, &mut t.source_level);
        t.reasons.push("mt_numbering".into());
    }
}

/// The rCRS at the positions of the tree a file of differences does not list (`listed`, on
/// the rCRS numbering) where `reference` says it has the reference.
fn fill_rcrs(calls: &mut std::collections::HashMap<u32, u8>, rcrs: std::collections::HashMap<u32, u8>, listed: &std::collections::HashSet<u32>, reference: &dyn Fn(u32) -> bool) {
    for (p, b) in rcrs {
        if !listed.contains(&p) && reference(p) {
            calls.entry(p).or_insert(b);
        }
    }
}

#[cfg(test)]
mod fill_tests {
    /// A mixture, a `./.` or the bases of a deletion that the file lists are not the rCRS.
    #[test]
    fn listed_positions_are_not_filled() {
        let rcrs = std::collections::HashMap::from([(73, 0u8), (150, 1), (263, 0), (310, 3)]);
        let mut calls = std::collections::HashMap::from([(263, 2u8)]);
        let listed = std::collections::HashSet::from([263, 150, 310, 311]);
        super::fill_rcrs(&mut calls, rcrs, &listed, &|_| true);
        assert_eq!(calls, std::collections::HashMap::from([(263, 2), (73, 0)]));
    }
}

#[cfg(test)]
mod tests;
