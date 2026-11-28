//! Blood groups: a small table made for the program, one or two positions per system, read
//! only where a chip position decides the antigen. ABO is the very calculation of Health
//! (`dna_health::abo`), shared, so the two sections never differ.
//!
//! Every rsid, position, allele and strand below was checked on 21-nov-2026:
//! * the ISBT allele tables (Working Party on Red Cell Immunogenetics and Blood Group
//!   Terminology; the PDFs archived in Nov 2025 and the ISBT Blood Group Database), which
//!   give for each allele the change on the transcript and the rsid;
//! * Ensembl (GRCh37 and GRCh38: position, plus-strand alleles, HGVS on the transcript)
//!   and ClinVar (the blood-group entry of each rsid);
//! * the 1000 Genomes phase 3 frequencies, against the known frequency of each antigen
//!   (Fy(a) in East Asia, Js(a) only in Africa, Di(a) in America and East Asia, P2 in East
//!   Asia…), as a second check of which allele carries which antigen;
//! * the article that found each change (PubMed ids below).
//!
//! Every allele is on the plus strand of GRCh37 (the same orientation in GRCh38 for all of
//! these positions). Two pairs are C/G or A/T (rs609320 of RHCE and rs1047781 of FUT2): a
//! strand error cannot be seen there, so the file is taken to be on the plus strand.
//!
//! Left out on purpose:
//! * RhD: RhD-negative people lack the whole RHD gene (a deletion of about 60 kb in most
//!   of them); a chip cannot see a missing gene, and its probes read RHCE, a near copy.
//! * Rh C/c (four changes in exon 2 shared with RHD), M/N (GYPA, GYPB and GYPE are almost
//!   the same sequence: 1000 Genomes frequencies of the M/N positions do not match the
//!   serology), Lewis (needs several FUT3 positions read on the same chromosome, and the
//!   antigens are taken up from the plasma and change with age and pregnancy), Vel (a
//!   17-base deletion), Knops (weak antigens that depend on the amount of CR1), and the
//!   rare null alleles of each system.
//!
//! Evidence level of each system (before looking at the file):
//! * good (Fiable): one change in the protein decides the antigen, the ISBT table lists it
//!   as such and chips read the position well.
//! * fair (Con dudas): the position decides it in most people, but a near copy of the gene
//!   (GYPB, RHCE), a regulatory change (P1) or the phase can mislead.
//!
//! A genotype deduced by imputation lowers the level by one step.

use crate::snp::{read, Called, Snp};
use crate::table::{Ref, RefView};
use crate::Reliability;
use dna_core::Genome;
use dna_health::abo;
use dna_health::findings::ToDbBuild;
use serde::Serialize;

/// Date of the table.
pub const VERSION: &str = "2026-11-21";

const fn snp(rsid: u32, gene: &'static str, chrom: u8, pos37: u32, pos38: u32, reference: char, alt: char) -> Snp {
    Snp { rsid, gene, chrom, pos37, pos38, reference, alt, eur_alt: 0.0 }
}

const fn r(pmid: u32, cite: &'static str) -> Ref {
    Ref { pmid: Some(pmid), cite }
}

const fn isbt(cite: &'static str) -> Ref {
    Ref { pmid: None, cite }
}

/// Two antithetical antigens decided by one position.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub id: &'static str,
    /// System name and its ISBT number.
    pub system: &'static str,
    pub isbt: &'static str,
    pub snp: Snp,
    /// Plus-strand allele and antigen it carries, for each antigen of the pair.
    pub a: (char, &'static str),
    pub b: (char, &'static str),
    /// The phenotype as written in transfusion (`Fy(a{a}b{b})`, `K{a}k{b}`).
    pub notation: &'static str,
    /// Change on the transcript, as written in the ISBT table.
    pub change: &'static str,
    pub level: Reliability,
    /// Extra reasons always shown (`homology`).
    pub notes: &'static [&'static str],
    pub refs: &'static [Ref],
}

pub const PAIRS: &[Pair] = &[
    Pair {
        id: "kel_k",
        system: "Kell",
        isbt: "KEL 006",
        snp: snp(8176058, "KEL", 7, 142655008, 142957921, 'G', 'A'),
        a: ('A', "K"),
        b: ('G', "k"),
        notation: "K{a} k{b}",
        change: "c.578C>T p.Thr193Met",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(7849312, "Lee S. et al., Blood 1995"), isbt("ISBT 006 KEL alleles v8.0 (2023): KEL*01.01 = c.578C>T, rs8176058")],
    },
    Pair {
        id: "kel_kp",
        system: "Kell",
        isbt: "KEL 006",
        snp: snp(8176059, "KEL", 7, 142651354, 142954267, 'G', 'A'),
        a: ('A', "Kp(a)"),
        b: ('G', "Kp(b)"),
        notation: "Kp(a{a}b{b})",
        change: "c.841C>T p.Arg281Trp",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(8669078, "Lee S. et al., Transfusion 1996"), isbt("ISBT 006 KEL alleles v8.0 (2023): KEL*02.03 = c.841C>T, rs8176059")],
    },
    Pair {
        id: "kel_js",
        system: "Kell",
        isbt: "KEL 006",
        snp: snp(8176038, "KEL", 7, 142640113, 142943026, 'A', 'G'),
        a: ('G', "Js(a)"),
        b: ('A', "Js(b)"),
        notation: "Js(a{a}b{b})",
        change: "c.1790T>C p.Leu597Pro",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(7570911, "Lee S. et al., Transfusion 1995"), isbt("ISBT 006 KEL alleles v8.0 (2023): KEL*02.06 = c.1790T>C, rs8176038")],
    },
    Pair {
        id: "jk",
        system: "Kidd",
        isbt: "JK 009",
        snp: snp(1058396, "SLC14A1", 18, 43319519, 45739554, 'G', 'A'),
        a: ('G', "Jk(a)"),
        b: ('A', "Jk(b)"),
        notation: "Jk(a{a}b{b})",
        change: "c.838G>A p.Asp280Asn",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(9215669, "Olivès B. et al., Hum Mol Genet 1997"), isbt("ISBT 009 JK alleles v8.3 (2024): JK*02 = c.838G>A, rs1058396")],
    },
    Pair {
        id: "mns_s",
        system: "MNS",
        isbt: "MNS 002",
        snp: snp(7683365, "GYPB", 4, 144920596, 143999443, 'G', 'A'),
        a: ('A', "S"),
        b: ('G', "s"),
        notation: "S{a} s{b}",
        change: "c.143C>T p.Thr48Met",
        level: Reliability::Fair,
        notes: &["homology_gypb"],
        refs: &[r(6772538, "Dahr W. et al., Hoppe Seylers Z Physiol Chem 1980"), isbt("ISBT 002 MNS alleles: GYPB*03 (S) = c.143C>T, rs7683365")],
    },
    Pair {
        id: "lu",
        system: "Lutheran",
        isbt: "LU 005",
        snp: snp(28399653, "BCAM", 19, 45315445, 44812188, 'G', 'A'),
        a: ('A', "Lu(a)"),
        b: ('G', "Lu(b)"),
        notation: "Lu(a{a}b{b})",
        change: "c.230G>A p.Arg77His",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(9192786, "El Nemer W. et al., Blood 1997"), isbt("ISBT 005 LU alleles v5.1 (2023): LU*01 = c.230G>A, rs28399653")],
    },
    Pair {
        id: "di",
        system: "Diego",
        isbt: "DI 010",
        snp: snp(2285644, "SLC4A1", 17, 42328621, 44251253, 'G', 'A'),
        a: ('A', "Di(a)"),
        b: ('G', "Di(b)"),
        notation: "Di(a{a}b{b})",
        change: "c.2561C>T p.Pro854Leu",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(8206915, "Bruce L. J. et al., J Biol Chem 1994"), isbt("ISBT 010 DI alleles: DI*01 = c.2561C>T, rs2285644")],
    },
    Pair {
        id: "yt",
        system: "Yt",
        isbt: "YT 011",
        snp: snp(1799805, "ACHE", 7, 100490797, 100893176, 'G', 'T'),
        a: ('G', "Yt(a)"),
        b: ('T', "Yt(b)"),
        notation: "Yt(a{a}b{b})",
        change: "c.1057C>A p.His353Asn",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(8488842, "Bartels C. F. et al., Am J Hum Genet 1993"), isbt("ISBT 011 YT alleles: YT*02 = c.1057C>A, rs1799805")],
    },
    Pair {
        id: "do",
        system: "Dombrock",
        isbt: "DO 014",
        snp: snp(11276, "ART4", 12, 14993439, 14840505, 'C', 'T'),
        a: ('T', "Do(a)"),
        b: ('C', "Do(b)"),
        notation: "Do(a{a}b{b})",
        change: "c.793A>G p.Asn265Asp",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(11001920, "Gubin A. N. et al., Blood 2000"), isbt("ISBT 014 DO alleles: DO*02 = c.793A>G, rs11276")],
    },
    Pair {
        id: "co",
        system: "Colton",
        isbt: "CO 015",
        snp: snp(28362692, "AQP1", 7, 30951658, 30912043, 'C', 'T'),
        a: ('C', "Co(a)"),
        b: ('T', "Co(b)"),
        notation: "Co(a{a}b{b})",
        change: "c.134C>T p.Ala45Val",
        level: Reliability::Good,
        notes: &[],
        refs: &[r(7521882, "Smith B. L. et al., J Clin Invest 1994"), isbt("ISBT 015 CO alleles: CO*02 = c.134C>T, rs28362692")],
    },
    Pair {
        id: "rh_e",
        system: "Rh",
        isbt: "RH 004",
        snp: snp(609320, "RHCE", 1, 25717365, 25390874, 'C', 'G'),
        a: ('G', "E"),
        b: ('C', "e"),
        notation: "E{a} e{b}",
        change: "c.676G>C p.Ala226Pro",
        level: Reliability::Fair,
        notes: &["homology_rhce", "strand"],
        refs: &[r(8220426, "Mouro I. et al., Nat Genet 1993"), isbt("ISBT 004 RHCE alleles v6.2 (2022): RHCE*03 (cE) = c.676G>C, rs609320")],
    },
];

/// Duffy: rs12075 decides Fy(a)/Fy(b); rs2814778 (GATA box of the promoter) switches the
/// gene off in red cells only (Fy(a−b−), common in Africa, protects from P. vivax).
pub const FY_AB: Snp = snp(12075, "ACKR1", 1, 159175354, 159205564, 'G', 'A');
pub const FY_NULL: Snp = snp(2814778, "ACKR1", 1, 159174683, 159204893, 'T', 'C');
const FY_REFS: &[Ref] = &[
    r(7705836, "Tournamille C. et al., Hum Genet 1995"),
    r(7833467, "Iwamoto S. et al., Blood 1995"),
    r(7663520, "Tournamille C. et al., Nat Genet 1995"),
    isbt("ISBT 008 FY alleles v6.2 (2024): FY*02 = c.125G>A, rs12075; FY*01N.01 and FY*02N.01 = c.-67T>C, rs2814778"),
];

/// Secretor (FUT2, part of the H system): rs601338 A is the common null allele (old name
/// 428G>A, Trp143Ter; c.461G>A on today's transcript); rs1047781 T the weak secretor allele
/// of East and Southeast Asia (old 385A>T; c.418A>T).
pub const SE_NULL: Snp = snp(601338, "FUT2", 19, 49206674, 48703417, 'G', 'A');
pub const SE_WEAK: Snp = snp(1047781, "FUT2", 19, 49206631, 48703374, 'A', 'T');
const SE_REFS: &[Ref] = &[
    r(7876235, "Kelly R. J. et al., J Biol Chem 1995"),
    r(8526839, "Yu L. C. et al., Biochem J 1995"),
    isbt("ISBT 018 H (FUT1, FUT2) alleles v6.1 (2023): FUT2*01N.02 = c.461G>A, rs601338; FUT2*01W.02.01 = c.418A>T, rs1047781"),
];

/// P1PK: rs5751348 in intron 1 of A4GALT; the P2 allele (T on the gene's strand, A on the
/// plus strand) loses a RUNX1 binding site and makes much less enzyme.
pub const P1: Snp = snp(5751348, "A4GALT", 22, 43113793, 42717787, 'C', 'A');
const P1_REFS: &[Ref] = &[
    r(25041587, "Lai Y. J. et al., Transfusion 2014"),
    r(29438961, "Westman J. S. et al., Blood 2018"),
    isbt("ISBT 003 P1PK alleles v4.0 (2022): A4GALT*02 (P2) = rs5751348:G>T"),
];

const ABO_REFS: &[Ref] = &[
    r(2333095, "Yamamoto F. et al., Nature 1990"),
    r(8484251, "Yamamoto F. et al., Vox Sang 1993"),
    r(19648918, "Amundadottir L. et al., Nat Genet 2009"),
    isbt("ISBT 001 ABO alleles: ABO*O.01.01 = c.261delG, rs8176719; B = c.796C>A (rs8176746) and c.803G>C (rs8176747); ABO*O.02 = c.802G>A, rs41302905"),
];

/// How one position of a result was read.
#[derive(Clone, Debug, Serialize)]
pub struct BloodRead {
    pub rsid: u32,
    pub gene: &'static str,
    pub chrom: u8,
    pub pos37: u32,
    /// GRCh37 plus-strand alleles (`-` and `C` for the ABO deletion).
    pub reference: &'static str,
    pub alt: &'static str,
    /// As read (plus-strand letters; for ABO, as written in the file).
    pub genotype: String,
    /// The allele counted and what it marks.
    pub counted: &'static str,
    pub marks: &'static str,
    pub change: &'static str,
    /// `None` when the position cannot be read (a base call at the ABO deletion).
    pub copies: Option<u8>,
    pub imputed: bool,
    pub assumed_reference: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct BloodResult {
    /// `abo`, `fy`, `kel_k`, `kel_kp`, `kel_js`, `jk`, `mns_s`, `lu`, `di`, `yt`, `do`, `co`,
    /// `rh_e`, `secretor`, `p1`.
    pub id: &'static str,
    pub system: &'static str,
    pub isbt: &'static str,
    pub gene: &'static str,
    /// As written in transfusion (`Fy(a+b−)`, `K− k+`); empty when the interface names it
    /// (ABO, secretor, P1).
    pub phenotype: String,
    /// `a_only`, `both`, `b_only` for a pair; `null` (Duffy); ABO: `o`, `a`, `b`, `ab`,
    /// `not_o`; `secretor`, `weak_secretor`, `non_secretor`; `p1`, `p2`.
    pub result: &'static str,
    /// The two antigens of a pair (empty otherwise).
    pub antigens: [&'static str; 2],
    /// No level (decided by the author, 25-nov): no database (ISBT included) classifies these
    /// readings, so they are neither Fiable nor Con dudas nor Poco fiable. Always `None`.
    pub reliability: Option<Reliability>,
    /// The evidence of the table, kept for the program but not shown as a level. Always `None`.
    pub level: Option<Reliability>,
    pub imputed: bool,
    pub reads: Vec<BloodRead>,
    /// Positions that would help and the file lacks.
    pub missing: Vec<u32>,
    pub reasons: Vec<&'static str>,
    pub refs: Vec<RefView>,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct BloodReport {
    pub results: Vec<BloodResult>,
    /// Systems of the table the file cannot read.
    pub missing: Vec<&'static str>,
}

/// Every system of the table, in display order.
pub const IDS: &[&str] = &["abo", "fy", "kel_k", "kel_kp", "kel_js", "jk", "mns_s", "rh_e", "lu", "di", "yt", "do", "co", "secretor", "p1"];

fn refs(list: &[Ref]) -> Vec<RefView> {
    list.iter().map(|r| RefView { pmid: r.pmid, cite: r.cite }).collect()
}

fn sign(on: bool) -> &'static str {
    if on { "+" } else { "−" }
}

fn reads_of(s: &Snp, c: &Called, counted: char, marks: &'static str, change: &'static str) -> BloodRead {
    BloodRead {
        rsid: s.rsid,
        gene: s.gene,
        chrom: s.chrom,
        pos37: s.pos37,
        reference: char_str(s.reference),
        alt: char_str(s.alt),
        genotype: c.genotype.clone(),
        counted: char_str(counted),
        marks,
        change,
        copies: Some(c.copies(counted)),
        imputed: c.imputed,
        assumed_reference: c.assumed_reference,
    }
}

fn char_str(c: char) -> &'static str {
    match c {
        'A' => "A",
        'C' => "C",
        'G' => "G",
        'T' => "T",
        _ => "?",
    }
}

fn common_reasons(reasons: &mut Vec<&'static str>, calls: &[&Called]) {
    if calls.iter().any(|c| c.imputed) {
        reasons.push("deduced");
    }
    if calls.iter().any(|c| c.assumed_reference) {
        reasons.push("assumed_reference");
    }
}

fn pair(g: &Genome, p: &Pair) -> Option<BloodResult> {
    let c = read(g, &p.snp)?;
    let (na, nb) = (c.copies(p.a.0), c.copies(p.b.0));
    let result = match (na > 0, nb > 0) {
        (true, false) => "a_only",
        (true, true) => "both",
        (false, true) => "b_only",
        _ => return None,
    };
    let mut reasons: Vec<&'static str> = p.notes.to_vec();
    common_reasons(&mut reasons, &[&c]);
    Some(BloodResult {
        id: p.id,
        system: p.system,
        isbt: p.isbt,
        gene: p.snp.gene,
        phenotype: p.notation.replace("{a}", sign(na > 0)).replace("{b}", sign(nb > 0)),
        result,
        antigens: [p.a.1, p.b.1],
        reliability: None,
        level: None,
        imputed: c.imputed,
        reads: vec![reads_of(&p.snp, &c, p.a.0, p.a.1, p.change)],
        missing: vec![],
        reasons,
        refs: refs(p.refs),
    })
}

fn duffy(g: &Genome) -> Option<BloodResult> {
    let ab = read(g, &FY_AB)?;
    let null = read(g, &FY_NULL);
    let (mut fya, mut fyb) = (ab.copies('G'), ab.copies('A'));
    let mut reasons = Vec::new();
    let mut missing = Vec::new();
    let mut reads = vec![reads_of(&FY_AB, &ab, 'G', "Fy(a)", "c.125G>A p.Gly42Asp")];
    match &null {
        Some(n) => {
            reads.push(reads_of(&FY_NULL, n, 'C', "FY null (GATA)", "c.-67T>C"));
            // The silencing change sits almost always on FY*B (FY*02N.01); on FY*A it is rare.
            let copies = n.copies('C');
            let on_b = copies.min(fyb);
            fyb -= on_b;
            let on_a = (copies - on_b).min(fya);
            fya -= on_a;
            if on_a > 0 {
                reasons.push("null_on_a");
            }
            if on_b > 0 && fya > 0 {
                reasons.push("phase");
            }
        }
        None => {
            missing.push(FY_NULL.rsid);
            if fyb > 0 {
                reasons.push("null_unread");
            }
        }
    }
    let result = match (fya > 0, fyb > 0) {
        (true, false) => "a_only",
        (true, true) => "both",
        (false, true) => "b_only",
        (false, false) => "null",
    };
    let calls: Vec<&Called> = std::iter::once(&ab).chain(null.as_ref()).collect();
    common_reasons(&mut reasons, &calls);
    let imputed = calls.iter().any(|c| c.imputed);
    Some(BloodResult {
        id: "fy",
        system: "Duffy",
        isbt: "FY 008",
        gene: "ACKR1",
        phenotype: format!("Fy(a{}b{})", sign(fya > 0), sign(fyb > 0)),
        result,
        antigens: ["Fy(a)", "Fy(b)"],
        reliability: None,
        level: None,
        imputed,
        reads,
        missing,
        reasons,
        refs: refs(FY_REFS),
    })
}

fn secretor(g: &Genome) -> Option<BloodResult> {
    let se = read(g, &SE_NULL)?;
    let weak = read(g, &SE_WEAK);
    let null = se.copies('A').min(2);
    let functional = 2 - null;
    let mut reasons = Vec::new();
    let mut missing = Vec::new();
    let mut reads = vec![reads_of(&SE_NULL, &se, 'A', "se (non-secretor)", "c.461G>A p.Trp154Ter (428G>A)")];
    // The weak allele and the null one are different alleles: the weak copies are taken to
    // sit on the chromosomes without the null change.
    let weak_copies = match &weak {
        Some(w) => {
            reads.push(reads_of(&SE_WEAK, w, 'T', "Se(w) (weak secretor)", "c.418A>T p.Ile140Phe (385A>T)"));
            w.copies('T').min(functional)
        }
        None => {
            missing.push(SE_WEAK.rsid);
            0
        }
    };
    let full = functional - weak_copies;
    let result = if functional == 0 {
        "non_secretor"
    } else if full == 0 {
        "weak_secretor"
    } else {
        "secretor"
    };
    if result == "weak_secretor" {
        reasons.push("strand");
        if null > 0 {
            reasons.push("phase");
        }
    }
    if weak.is_none() && functional > 0 {
        reasons.push("weak_unread");
    }
    let calls: Vec<&Called> = std::iter::once(&se).chain(weak.as_ref()).collect();
    common_reasons(&mut reasons, &calls);
    let imputed = calls.iter().any(|c| c.imputed);
    Some(BloodResult {
        id: "secretor",
        system: "H (FUT2)",
        isbt: "H 018",
        gene: "FUT2",
        phenotype: String::new(),
        result,
        antigens: ["", ""],
        reliability: None,
        level: None,
        imputed,
        reads,
        missing,
        reasons,
        refs: refs(SE_REFS),
    })
}

fn p1(g: &Genome) -> Option<BloodResult> {
    let c = read(g, &P1)?;
    let result = if c.copies('C') > 0 { "p1" } else { "p2" };
    let mut reasons = vec!["regulatory"];
    common_reasons(&mut reasons, &[&c]);
    Some(BloodResult {
        id: "p1",
        system: "P1PK",
        isbt: "P1PK 003",
        gene: "A4GALT",
        phenotype: String::new(),
        result,
        antigens: ["", ""],
        reliability: None,
        level: None,
        imputed: c.imputed,
        reads: vec![reads_of(&P1, &c, 'A', "P2", "rs5751348:G>T (intron 1)")],
        missing: vec![],
        reasons,
        refs: refs(P1_REFS),
    })
}

/// ABO, with the calculation of Health.
fn abo_result(g: &Genome, to37: Option<&ToDbBuild>) -> Option<BloodResult> {
    let c = abo::call(g, to37);
    if c.result == "not_tested" {
        return None;
    }
    let reads = c
        .reads
        .iter()
        .filter_map(|x| {
            let m = abo::marker(x.rsid)?;
            Some(BloodRead {
                rsid: m.rsid,
                gene: "ABO",
                chrom: abo::CHROM,
                pos37: m.pos37,
                reference: m.reference,
                alt: m.alt,
                genotype: x.genotype.clone(),
                counted: m.allele,
                marks: m.marks,
                change: m.change,
                copies: x.copies,
                imputed: x.imputed,
                assumed_reference: x.assumed_reference,
            })
        })
        .collect();
    Some(BloodResult {
        id: "abo",
        system: "ABO",
        isbt: "ABO 001",
        gene: "ABO",
        phenotype: String::new(),
        result: c.result,
        antigens: ["", ""],
        reliability: None,
        level: None,
        imputed: c.imputed(),
        reads,
        missing: c.missing.clone(),
        reasons: c.reasons.clone(),
        refs: refs(ABO_REFS),
    })
}

/// `to37`: the file's build to GRCh37, for a file on GRCh36 (`ToDbBuild::load`): where ABO
/// checks the line named by a marker's rsid (`abo::call`).
pub fn analyse(g: &Genome, to37: Option<&ToDbBuild>) -> BloodReport {
    let mut out = BloodReport::default();
    for id in IDS {
        let r = match *id {
            "abo" => abo_result(g, to37),
            "fy" => duffy(g),
            "secretor" => secretor(g),
            "p1" => p1(g),
            _ => PAIRS.iter().find(|p| p.id == *id).and_then(|p| pair(g, p)),
        };
        match r {
            Some(r) => out.results.push(r),
            None => out.missing.push(id),
        }
    }
    out
}

/// GRCh37 positions of the table, for the imputation.
pub fn sites() -> Vec<(u8, u32)> {
    let mut v: Vec<(u8, u32)> = PAIRS.iter().map(|p| (p.snp.chrom, p.snp.pos37)).collect();
    v.extend([FY_AB, FY_NULL, SE_NULL, SE_WEAK, P1].iter().map(|s| (s.chrom, s.pos37)));
    v.extend(abo::MARKERS.iter().map(|m| (abo::CHROM, m.pos37)));
    v
}
