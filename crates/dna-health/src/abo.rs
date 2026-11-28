//! ABO blood group, read from a few positions of the ABO gene. One single calculation,
//! shared by Health (classic markers) and Traits (blood groups), so the two never differ.
//!
//! ABO is on the minus strand of chromosome 9; every allele below is on the plus strand.
//! Each marker was checked on 18-nov-2026 against dbSNP (HGVS on NM_020469.3, GRCh37 and
//! GRCh38 positions) and against the frequency of each allele in 1000 Genomes phase 3, and
//! again on 21-nov-2026 against the ISBT ABO allele table (ISBT Blood Group Database: the
//! same c. changes and rsids on NM_020469.2) and Ensembl GRCh37/GRCh38 (whose canonical
//! transcript, ENST00000611156, numbers the same changes three bases lower: c.259-1_259insG,
//! c.793C>A, c.799G>A, c.800G>C):
//! * rs8176719, c.261delG: the deletion that defines the O1 alleles (Yamamoto F et al.,
//!   Nature 1990, doi:10.1038/345229a0). Both references carry it: the plus strand lacks a C
//!   after chr9:136132908 (GRCh37) / 133257521 (GRCh38). Chips call it D (O) or I (not O);
//!   a VCF writes the reference (O) and the insertion of the C. 1000 Genomes (dbSNP):
//!   insertion 34 % of all copies, so O about 66 %.
//! * rs8176746, c.796C>A (p.Leu266Met), plus-strand T: B. 1000 Genomes: Europe 8 %, East
//!   Asia 19 %, Africa 17 %.
//! * rs8176747, c.803G>C (p.Gly268Ala), plus-strand G: B as well, in complete linkage with
//!   rs8176746 in 1000 Genomes (765 copies each). It is C/G, so a strand error cannot be
//!   seen: it is used only when the file lacks rs8176746.
//! * rs41302905, c.802G>A (p.Gly268Arg), plus-strand T: the O allele without the deletion
//!   (ABO*O.02, the old O2 or O03; Yamamoto F et al., Vox Sang 1993,
//!   doi:10.1111/j.1423-0410.1993.tb05158.x). 1000 Genomes: Europe 2.9 %, Africa 0.3 %,
//!   East Asia 0.
//! * rs505922 (intron 1), plus-strand T: goes with the O deletion. Only a tag, used when the
//!   file lacks the deletion. The GRCh37 reference has T, the GRCh38 reference C.
//!
//! What cannot be seen with these positions: A1 and A2, the weak A and B, cis-AB and B(A),
//! other O alleles, and the phase (which chromosome carries which allele), which is assumed:
//! the B marker is taken to sit on a chromosome without the deletion, and c.802G>A on one
//! without it (the rare ABO*O.01.57 carries both and would be counted twice).
//!
//! Reliability: good only for group O with two copies of the deletion read from the file;
//! A, B, AB, an O through ABO*O.02, a position taken from the VCF reference or a genotype
//! deduced by imputation give fair; the tag rs505922 gives poor, and so does a B read where
//! the O count leaves no room for it (`incoherent`: the B read is kept).

use crate::classic::{Observed, Reliability};
use crate::findings::{dosage, named_line_is_here, ToDbBuild};
use dna_core::{Allele, Build, Chrom, Genome, Variant};
use serde::Serialize;

/// One position of ABO.
#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub rsid: u32,
    pub pos37: u32,
    pub pos38: u32,
    /// GRCh37 plus-strand alleles; for the deletion, `-` and `C`.
    pub reference: &'static str,
    pub alt: &'static str,
    /// The allele counted (plus strand; `D` = the deletion).
    pub allele: &'static str,
    /// What that allele marks, in the usual names (`O (c.261delG)`).
    pub marks: &'static str,
    /// Change on the transcript and in the protein.
    pub change: &'static str,
}

pub const CHROM: u8 = 9;

pub const DELETION: Marker =
    Marker { rsid: 8176719, pos37: 136132908, pos38: 133257521, reference: "-", alt: "C", allele: "D", marks: "O (ABO*O.01)", change: "c.261delG" };
pub const B_MAIN: Marker =
    Marker { rsid: 8176746, pos37: 136131322, pos38: 133255935, reference: "G", alt: "T", allele: "T", marks: "B", change: "c.796C>A p.Leu266Met" };
pub const B_ALT: Marker =
    Marker { rsid: 8176747, pos37: 136131315, pos38: 133255928, reference: "C", alt: "G", allele: "G", marks: "B", change: "c.803G>C p.Gly268Ala" };
pub const O2: Marker =
    Marker { rsid: 41302905, pos37: 136131316, pos38: 133255929, reference: "C", alt: "T", allele: "T", marks: "O (ABO*O.02)", change: "c.802G>A p.Gly268Arg" };
pub const TAG: Marker =
    Marker { rsid: 505922, pos37: 136149229, pos38: 133273813, reference: "T", alt: "C", allele: "T", marks: "O (tag)", change: "intron 1" };

/// Every marker, in display order.
pub const MARKERS: [Marker; 5] = [DELETION, B_MAIN, B_ALT, O2, TAG];

pub fn marker(rsid: u32) -> Option<&'static Marker> {
    MARKERS.iter().find(|m| m.rsid == rsid)
}

/// What the file has at one marker.
#[derive(Clone, Debug, Serialize)]
pub struct MarkerRead {
    pub rsid: u32,
    /// As written in the file (`DI`, `GT`, `T/TC`).
    pub genotype: String,
    /// Copies of the marker's allele; `None` when the position cannot be read (a base call
    /// at the deletion).
    pub copies: Option<u8>,
    pub imputed: bool,
    /// Not in a VCF that lists only differences: taken as the reference.
    pub assumed_reference: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct AboCall {
    /// `o`, `a`, `b`, `ab`, `not_o` (not O, the B marker is missing) or `not_tested`.
    pub result: &'static str,
    pub reliability: Reliability,
    /// Copies of O, A and B (they add up to two when the group is known).
    pub o: u8,
    pub a: u8,
    pub b: u8,
    /// The markers read, used or not.
    pub reads: Vec<MarkerRead>,
    /// Markers that were needed and the file does not have.
    pub missing: Vec<u32>,
    /// `tag`, `indel_unreadable`, `o2`, `b_alt`, `deduced`, `assumed_reference`, `incoherent`
    /// (the O count and the B read cannot both be right).
    pub reasons: Vec<&'static str>,
}

impl AboCall {
    pub fn observed(&self) -> Vec<Observed> {
        self.reads.iter().map(|r| Observed { rsid: r.rsid, genotype: r.genotype.clone() }).collect()
    }
    pub fn imputed(&self) -> bool {
        self.reasons.contains(&"deduced")
    }
}

fn position(g: &Genome, m: &Marker) -> Option<u32> {
    match g.build {
        Build::GRCh37 => Some(m.pos37),
        Build::GRCh38 => Some(m.pos38),
        _ => None,
    }
}

/// The lines of the file for a marker: by rsid first, then at its position (and the next
/// one for the deletion: some chips put an insertion after its anchor base). The line named by
/// the rsid only where it is the marker's position (GRCh38 for a file on GRCh38, GRCh37
/// otherwise; `to37` moves a file on GRCh36 to GRCh37), with the rule of Health
/// (`findings::named_line_is_here`): a chip can give the rsid to a probe somewhere else.
fn lines<'a>(g: &'a Genome, m: &Marker, to37: Option<&ToDbBuild>) -> Vec<(&'a Variant, bool)> {
    let chrom = Chrom::autosome(CHROM).expect("chromosome 9");
    let extra = if m.rsid == DELETION.rsid { 1 } else { 0 };
    let (db_build, db_pos) = if g.build == Build::GRCh38 { (Build::GRCh38, m.pos38) } else { (Build::GRCh37, m.pos37) };
    let named = g.by_rsid(m.rsid).filter(|v| (db_pos..=db_pos + extra).any(|p| named_line_is_here(g, v, chrom, p, db_build, to37)));
    let mut out: Vec<(&Variant, bool)> = named.map(|v| (v, true)).into_iter().collect();
    if let Some(p) = position(g, m) {
        for p in p..=p + extra {
            out.extend(g.at(chrom, p).iter().filter(|v| named.is_none() || v.rsid != Some(m.rsid)).map(|v| (v, false)));
        }
    }
    out.retain(|(v, _)| v.genotype.is_called());
    out
}

/// Nothing at all at the position of a gVCF block or of a whole genome that lists only the
/// differences (`Genome::absent_is_reference`): the reference is assumed, as the rest of the
/// program does. Not in a VCF made from a chip, which lists the reference positions too, nor
/// in a VCF of differences that may not be a whole genome (an exome).
fn assumed_reference(g: &Genome, m: &Marker) -> bool {
    let chrom = Chrom::autosome(CHROM).expect("chromosome 9");
    g.by_rsid(m.rsid).is_none() && position(g, m).is_some_and(|p| g.absent_is_reference(chrom, p))
}

/// Copies of the O deletion.
fn read_deletion(g: &Genome, to37: Option<&ToDbBuild>) -> Option<MarkerRead> {
    for (v, by_rsid) in lines(g, &DELETION, to37) {
        let alleles = v.genotype.alleles();
        let copies = if alleles.iter().all(|a| a.is_chip_indel()) {
            Some(alleles.iter().filter(|a| ***a == Allele::Del).count() as u8)
        } else if let Some(reference) = v.reference.as_deref() {
            // VCF: the reference sequence is the O allele. Found by position only, every other
            // allele must be the one-base insertion, not a change of a base there.
            let insertion = |a: &Allele| matches!(a, Allele::Seq(s) if s.len() == reference.len() + 1);
            if !by_rsid && !alleles.iter().all(|a| a.matches_seq(reference) || insertion(a)) {
                continue;
            }
            Some(alleles.iter().filter(|a| a.matches_seq(reference)).count() as u8)
        } else if by_rsid {
            // A base call at an indel position cannot be read.
            None
        } else {
            continue;
        };
        return Some(MarkerRead { rsid: DELETION.rsid, genotype: v.genotype.display(), copies, imputed: v.imputed.is_some(), assumed_reference: false });
    }
    assumed_reference(g, &DELETION).then(|| MarkerRead { rsid: DELETION.rsid, genotype: String::new(), copies: Some(2), imputed: false, assumed_reference: true })
}

/// Copies of the allele of a single-base marker; the other strand is read when the pair is
/// not A/T or C/G.
fn read_snp(g: &Genome, m: &Marker, assume: bool, to37: Option<&ToDbBuild>) -> Option<MarkerRead> {
    for (v, _) in lines(g, m, to37) {
        let Some((alt, _, false)) = dosage(v, m.reference, m.alt) else { continue };
        let total = v.genotype.alleles().len() as u8;
        let copies = if m.allele == m.alt { alt } else { total - alt };
        return Some(MarkerRead { rsid: m.rsid, genotype: v.genotype.display(), copies: Some(copies), imputed: v.imputed.is_some(), assumed_reference: false });
    }
    let copies = if m.allele == m.reference { 2 } else { 0 };
    (assume && assumed_reference(g, m)).then(|| MarkerRead { rsid: m.rsid, genotype: String::new(), copies: Some(copies), imputed: false, assumed_reference: true })
}

/// `to37`: the file's build to GRCh37, for a file on GRCh36 (`ToDbBuild::load`); without it
/// the line named by a marker's rsid is not checked there.
pub fn call(g: &Genome, to37: Option<&ToDbBuild>) -> AboCall {
    let mut c = AboCall { result: "not_tested", reliability: Reliability::Fair, o: 0, a: 0, b: 0, reads: vec![], missing: vec![], reasons: vec![] };
    let mut used: Vec<MarkerRead> = Vec::new();
    // O copies, from the deletion or else from the tag.
    let deletion = read_deletion(g, to37);
    if let Some(d) = &deletion {
        c.reads.push(d.clone());
    }
    let mut from_deletion = None;
    match deletion {
        Some(d) if d.copies.is_some() => from_deletion = Some(d),
        Some(_) => c.reasons.push("indel_unreadable"),
        None => c.missing.push(DELETION.rsid),
    }
    let tag = read_snp(g, &TAG, false, to37);
    let mut n_o = match (&from_deletion, &tag) {
        (Some(d), _) => {
            used.push(d.clone());
            d.copies.unwrap_or(0).min(2)
        }
        (None, Some(t)) => {
            c.reads.push(t.clone());
            used.push(t.clone());
            c.reasons.push("tag");
            t.copies.unwrap_or(0).min(2)
        }
        (None, None) => {
            c.missing.push(TAG.rsid);
            c.reliability = if c.reasons.contains(&"indel_unreadable") { Reliability::Poor } else { Reliability::Fair };
            return c;
        }
    };
    let deletion_o = n_o;
    // The O allele without the deletion, only next to the deletion itself.
    if from_deletion.is_some() {
        match read_snp(g, &O2, true, to37) {
            Some(o2) => {
                c.reads.push(o2.clone());
                if o2.copies.unwrap_or(0) > 0 {
                    n_o = (n_o + o2.copies.unwrap_or(0)).min(2);
                    c.reasons.push("o2");
                }
                used.push(o2);
            }
            None => c.missing.push(O2.rsid),
        }
    }
    // B copies.
    let b = match read_snp(g, &B_MAIN, true, to37) {
        Some(b) => Some(b),
        None => {
            let alt = read_snp(g, &B_ALT, false, to37);
            if alt.is_some() {
                c.reasons.push("b_alt");
            } else {
                c.missing.push(B_MAIN.rsid);
            }
            alt
        }
    };
    let non_o = 2 - n_o;
    if let Some(b) = &b {
        c.reads.push(b.clone());
        used.push(b.clone());
    }
    c.o = n_o;
    let b_read = b.as_ref().and_then(|b| b.copies).unwrap_or(0).min(2);
    if b_read > non_o {
        // More copies of B than the O count leaves room for (two copies of the deletion and
        // a B read, say): one of the readings is wrong. The B marker is a plain base; the O
        // count comes from an indel call, a tag or an assumed reference, which fail more
        // often. The B read is kept, the rest is O, and the call is poor.
        c.reasons.push("incoherent");
        c.b = b_read;
        c.o = 2 - b_read;
        c.a = 0;
    } else {
        c.b = b_read;
        c.a = non_o - c.b;
    }
    c.result = match (c.a, c.b) {
        (0, 0) => "o",
        (_, 0) => "a",
        (0, _) => "b",
        _ => "ab",
    };
    if b.is_none() && non_o > 0 {
        c.result = "not_o";
    }
    if used.iter().any(|r| r.assumed_reference) {
        c.reasons.push("assumed_reference");
    }
    if used.iter().any(|r| r.imputed) {
        c.reasons.push("deduced");
    }
    c.reliability = if c.reasons.iter().any(|r| matches!(*r, "tag" | "incoherent")) {
        Reliability::Poor
    } else if c.result == "o" && deletion_o == 2 && !c.reasons.iter().any(|r| matches!(*r, "deduced" | "assumed_reference" | "o2")) {
        Reliability::Good
    } else {
        Reliability::Fair
    };
    c.reads.sort_by_key(|r| MARKERS.iter().position(|m| m.rsid == r.rsid));
    c
}
