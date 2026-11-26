//! NAT2 (acetylator status) from the unphased genotypes of a chip.
//!
//! The panel is the standard four-SNP panel that infers the acetylator phenotype as well as
//! the seven-SNP one (98.4 % against 98.4 %, Hein & Doll 2012, PMID 22092036): the four
//! variants that lower the activity, rs1801279 (c.191G>A, R64Q), rs1801280 (c.341T>C, I114T),
//! rs1799930 (c.590G>A, R197Q) and rs1799931 (c.857G>A, G286E). rs1208 (c.803G>A, R268K) does
//! not change the function of the enzyme (it separates `*1` from `*4`, `*5` from `*16`,
//! `*6` from `*34`…) and is read only to name the alleles as PharmVar and CPIC do since March
//! 2024 (PMID 41432551; function of every allele: CPIC NAT2 curation panel, PMID 42538601).
//!
//! Positions and alleles were checked in dbSNP (NCBI Variation API) and Ensembl (REST and
//! VEP, MANE transcript NM_000015.3, ENST00000286479): NAT2 is on the plus strand of
//! chromosome 8, so the bases of the file and the coding bases are the same.
//!
//! | rsID       | GRCh38 (NC_000008.11) | GRCh37 (NC_000008.10) | ref > alt | coding | protein  |
//! | rs1801279  | 18400194              | 18257704              | G > A     | c.191G>A | p.Arg64Gln  |
//! | rs1801280  | 18400344              | 18257854              | T > C     | c.341T>C | p.Ile114Thr |
//! | rs1799930  | 18400593              | 18258103              | G > A     | c.590G>A | p.Arg197Gln |
//! | rs1799931  | 18400860              | 18258370              | G > A     | c.857G>A | p.Gly286Glu |
//! | rs1208     | 18400806              | 18258316              | G > A     | c.803G>A | p.Arg268Lys |
//!
//! No pair is A/T or C/G, so the strand of the file is always decidable. (The GRCh38
//! reference carries the old `*12A` base at rs1208, hence `*1` = G and `*4` = A.)
//!
//! A chip does not say which variants sit on the same copy of the gene. Every way of
//! splitting the variants between the two copies is tried; each is named with the alleles of
//! the CPIC table whose variants all belong to the panel, and ranked by the product of the
//! allele frequencies CPIC gives (UK Biobank phased data, PMID 42326816). The most likely
//! split gives the diplotype and the phenotype. When the others give a different phenotype,
//! the reading is doubtful (`PhaseAmbiguous`) and they are listed as alternatives: two
//! decreased-function variants on one copy are rare (CPIC: `*29` and `*30` below 0.1 % in
//! every group), so the usual reading is the one with them on different copies.

use crate::classic::Reliability;
use crate::cpic::{read_location_flag, CallNote, CalledAllele, GeneCall, Location};
use dna_core::{Chrom, Genome};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

struct Site {
    rs: &'static str,
    /// GRCh38 position.
    pos: u32,
    reference: u8,
    alt: u8,
    /// Lowers the activity (the others only name the allele).
    functional: bool,
}

const PANEL: [Site; 5] = [
    Site { rs: "rs1801279", pos: 18400194, reference: b'G', alt: b'A', functional: true },
    Site { rs: "rs1801280", pos: 18400344, reference: b'T', alt: b'C', functional: true },
    Site { rs: "rs1799930", pos: 18400593, reference: b'G', alt: b'A', functional: true },
    Site { rs: "rs1799931", pos: 18400860, reference: b'G', alt: b'A', functional: true },
    Site { rs: "rs1208", pos: 18400806, reference: b'G', alt: b'A', functional: false },
];

/// An allele of the CPIC table that lives entirely inside the panel.
struct Named {
    name: String,
    function: String,
    freq: f64,
}

fn mean_frequency(a: &Value) -> Option<f64> {
    let o = a.get("frequency")?.as_object()?;
    let v: Vec<f64> = o.values().filter_map(|x| x.as_f64()).collect();
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

/// The alleles of the CPIC table whose variants are all in the panel, by the panel sites
/// they carry (bit i = PANEL[i]).
fn named_alleles(
    defs: &[&Value],
    variants_of: &HashMap<i64, Vec<(i64, String)>>,
    loc_by_id: &HashMap<i64, &Value>,
    function_of: &HashMap<i64, (String, Option<String>)>,
    freq_of: &HashMap<i64, f64>,
) -> Vec<(u8, Named)> {
    let mut out = Vec::new();
    for d in defs {
        let Some(id) = d.get("id").and_then(|x| x.as_i64()) else { continue };
        let reference = d.get("matchesreferencesequence").and_then(|x| x.as_bool()) == Some(true);
        let mut mask = 0u8;
        let mut inside = true;
        if !reference {
            let vars = variants_of.get(&id).cloned().unwrap_or_default();
            if vars.is_empty() {
                continue;
            }
            for (loc, alt) in vars {
                let rs = loc_by_id.get(&loc).and_then(|l| l.get("dbsnpid")).and_then(|x| x.as_str());
                match PANEL.iter().position(|s| Some(s.rs) == rs && alt.as_bytes() == [s.alt]) {
                    Some(i) => mask |= 1 << i,
                    None => inside = false,
                }
            }
        }
        if !inside {
            continue;
        }
        let name = d.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string();
        let function = function_of.get(&id).map(|f| f.0.clone()).unwrap_or_default();
        out.push((mask, Named { name, function, freq: freq_of.get(&id).copied().unwrap_or(1e-7).max(1e-7) }));
    }
    out
}

/// What the file says of each panel site: copies of the alternative allele, or `None`.
struct Reading {
    copies: [Option<u8>; 5],
    imputed: bool,
}

fn read_panel(g: &Genome, lift: Option<&dna_db::liftover::Liftover>) -> Reading {
    let chrom = Chrom::autosome(8);
    let mut copies = [None; 5];
    let mut imputed = false;
    for (i, s) in PANEL.iter().enumerate() {
        // The reference base is the same in GRCh37 and GRCh38 at these five positions (ClinVar of
        // both builds and the phase 3 of 1000 Genomes, checked on 26-nov-2026).
        let loc = Location { rsid: Some(s.rs.to_string()), chrom, pos: s.pos, reference: Some(s.reference), reference_here: Some(s.reference) };
        let alts: HashSet<u8> = HashSet::from([s.alt]);
        if let Some((bases, imp)) = read_location_flag(g, &loc, lift, &alts) {
            copies[i] = Some(bases.iter().filter(|b| **b == s.alt).count() as u8);
            imputed |= imp;
        }
    }
    Reading { copies, imputed }
}

/// A haplotype (bits over the panel) named with the best allele of the table that fits what
/// was read; a combination the table does not define is a decreased-function allele.
fn name_haplotype(hap: u8, read_mask: u8, table: &[(u8, Named)]) -> (String, String, f64) {
    let best = table.iter().filter(|(m, _)| m & read_mask == hap & read_mask).max_by(|a, b| a.1.freq.total_cmp(&b.1.freq).then(b.1.name.cmp(&a.1.name)));
    match best {
        Some((_, n)) => (n.name.clone(), n.function.clone(), n.freq),
        None => {
            let parts: Vec<String> = (0..PANEL.len())
                .filter(|i| hap >> i & 1 == 1 && PANEL[*i].functional)
                .map(|i| PANEL[i].rs.to_string())
                .collect();
            (parts.join("+"), "Decreased function".to_string(), 1e-9)
        }
    }
}

/// All the ways of splitting the variants between the two copies, as pairs of haplotypes
/// (bits over the panel), without repeats.
fn splits(copies: &[Option<u8>; 5]) -> Vec<(u8, u8)> {
    let mut both = 0u8;
    let mut het: Vec<usize> = vec![];
    for (i, c) in copies.iter().enumerate() {
        match c {
            Some(2) => both |= 1 << i,
            Some(1) => het.push(i),
            _ => {}
        }
    }
    let mut out: Vec<(u8, u8)> = vec![];
    for sub in 0u32..(1 << het.len()) {
        let mut a = both;
        let mut b = both;
        for (k, i) in het.iter().enumerate() {
            if sub >> k & 1 == 1 {
                a |= 1 << i;
            } else {
                b |= 1 << i;
            }
        }
        let pair = (a.min(b), a.max(b));
        if !out.contains(&pair) {
            out.push(pair);
        }
    }
    out
}

fn worse(a: Reliability, b: Reliability) -> Reliability {
    let rank = |r: Reliability| match r {
        Reliability::Good => 0,
        Reliability::Fair => 1,
        Reliability::Poor => 2,
    };
    if rank(b) > rank(a) { b } else { a }
}

/// Everything the CPIC tables give for the gene, as `cpic::analyse` has them loaded.
pub(crate) struct Tables<'a> {
    pub defs: &'a [&'a Value],
    pub variants_of: &'a HashMap<i64, Vec<(i64, String)>>,
    pub loc_by_id: &'a HashMap<i64, &'a Value>,
    pub function_of: &'a HashMap<i64, (String, Option<String>)>,
    /// The `allele` table, for the frequencies.
    pub alleles: &'a [Value],
}

/// The call of NAT2. `phenotype` gives the CPIC phenotype (and its consultation text) of a
/// pair of alleles.
pub(crate) fn call(
    g: &Genome,
    lift: Option<&dna_db::liftover::Liftover>,
    t: &Tables,
    phenotype: &dyn Fn(&[CalledAllele]) -> (Option<String>, Option<String>),
) -> GeneCall {
    let read = read_panel(g, lift);
    let positions_read = read.copies.iter().flatten().count() as u32;
    let positions_total = PANEL.len() as u32;
    let missing: Vec<String> = PANEL.iter().zip(read.copies.iter()).filter(|(_, c)| c.is_none()).map(|(s, _)| s.rs.to_string()).collect();
    let empty = |notes: Vec<CallNote>| GeneCall {
        gene: "NAT2".to_string(),
        diplotype: None,
        alleles: vec![],
        phenotype: None,
        activity_score: None,
        consultation: None,
        reliability: None,
        source_level: None,
        reading: Reliability::Poor,
        notes,
        positions_read,
        positions_total,
        missing: missing.clone(),
        lookup_value: None,
        lookup_values: vec![],
        alternatives: vec![],
    };
    let functional_read = PANEL.iter().zip(read.copies.iter()).filter(|(s, c)| s.functional && c.is_some()).count();
    if functional_read == 0 {
        return empty(vec![CallNote::NoPositionsRead]);
    }
    // The alleles and their frequencies (mean over the five groups CPIC gives).
    let freq_of: HashMap<i64, f64> = t
        .alleles
        .iter()
        .filter_map(|a| Some((a.get("definitionid")?.as_i64()?, mean_frequency(a)?)))
        .collect();
    let table = named_alleles(t.defs, t.variants_of, t.loc_by_id, t.function_of, &freq_of);
    let read_mask: u8 = read.copies.iter().enumerate().filter(|(_, c)| c.is_some()).fold(0, |m, (i, _)| m | 1 << i);
    let mut pairs: Vec<([CalledAllele; 2], f64)> = splits(&read.copies)
        .into_iter()
        .map(|(a, b)| {
            let (na, fa, pa) = name_haplotype(a, read_mask, &table);
            let (nb, fb, pb) = name_haplotype(b, read_mask, &table);
            ([CalledAllele { name: na, function: fa, activity: None, also: vec![], evidence: None }, CalledAllele { name: nb, function: fb, activity: None, also: vec![], evidence: None }], pa * pb)
        })
        .collect();
    pairs.sort_by(|x, y| y.1.total_cmp(&x.1).then_with(|| (&x.0[0].name, &x.0[1].name).cmp(&(&y.0[0].name, &y.0[1].name))));
    let mut best: Vec<CalledAllele> = pairs[0].0.to_vec();
    best.sort_by_key(|a| natural(&a.name));
    let (pheno, consultation) = phenotype(&best);
    let mut alternatives: Vec<String> = vec![];
    for (p, _) in pairs.iter().skip(1) {
        if let Some(x) = phenotype(p).0 {
            if Some(&x) != pheno.as_ref() && !alternatives.contains(&x) {
                alternatives.push(x);
            }
        }
    }
    let mut notes = vec![CallNote::OwnPanel];
    // The two most common variants (341 and 590) decide most readings; without one of them
    // the result is not to be trusted. The rarer two only leave a doubt.
    let unread_functional = |i: usize| read.copies[i].is_none();
    let mut reading = Reliability::Good;
    if (0..4).any(unread_functional) {
        notes.push(CallNote::MissingPositions);
        reading = if unread_functional(1) || unread_functional(2) { Reliability::Poor } else { Reliability::Fair };
    }
    if !alternatives.is_empty() {
        notes.push(CallNote::PhaseAmbiguous);
        reading = worse(reading, Reliability::Fair);
    }
    if pheno.is_none() || pheno.as_deref() == Some("Indeterminate") || read.imputed {
        reading = Reliability::Poor;
    }
    GeneCall {
        gene: "NAT2".to_string(),
        diplotype: Some(best.iter().map(|a| a.name.clone()).collect::<Vec<_>>().join("/")),
        alleles: best,
        phenotype: pheno.clone(),
        activity_score: None,
        consultation,
        // El nivel lo pone `cpic::analyse_with` con la fuerza de evidencia de CPIC.
        reliability: None,
        source_level: None,
        reading,
        notes,
        positions_read,
        positions_total,
        missing,
        lookup_value: pheno,
        lookup_values: vec![],
        alternatives,
    }
}

/// "*5" before "*16".
fn natural(n: &str) -> (u32, String) {
    let num: String = n.trim_start_matches('*').chars().take_while(|c| c.is_ascii_digit()).collect();
    (num.parse().unwrap_or(u32::MAX), n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dna_core::reader::read_text;
    use serde_json::json;
    use std::io::Cursor;

    fn genome(body: &str) -> Genome {
        let text = format!("# This data file generated by 23andMe\n# build 38\n{body}");
        Genome::from_parsed(read_text(Cursor::new(text.into_bytes())).unwrap())
    }

    /// The panel alleles of the CPIC table, as the database gives them (names, variants and
    /// frequencies of `*1`, `*4`, `*5`, `*6`, `*7`, `*14`, `*16`, `*34`, `*30`).
    struct Fixture {
        defs: Vec<Value>,
        variants_of: HashMap<i64, Vec<(i64, String)>>,
        loc_by_id: HashMap<i64, Value>,
        function_of: HashMap<i64, (String, Option<String>)>,
        alleles: Vec<Value>,
    }

    fn fixture() -> Fixture {
        let mut loc_by_id = HashMap::new();
        for (i, s) in PANEL.iter().enumerate() {
            loc_by_id.insert(i as i64 + 1, json!({ "dbsnpid": s.rs }));
        }
        // (id, name, panel bits, function, frequency)
        let rows: [(i64, &str, &[usize], &str, f64); 9] = [
            (10, "*1", &[], "Increased function", 0.005),
            (11, "*4", &[4], "Increased function", 0.22),
            (12, "*5", &[1], "Decreased function", 0.42),
            (13, "*6", &[2, 4], "Decreased function", 0.30),
            (14, "*7", &[3, 4], "Decreased function", 0.024),
            (15, "*14", &[0, 4], "Decreased function", 0.01),
            (16, "*16", &[1, 4], "Decreased function", 0.01),
            (17, "*34", &[2], "Decreased function", 0.0001),
            (18, "*30", &[1, 2, 4], "Decreased function", 0.00005),
        ];
        let mut defs = vec![];
        let mut variants_of = HashMap::new();
        let mut function_of = HashMap::new();
        let mut alleles = vec![];
        for (id, name, bits, function, freq) in rows {
            defs.push(json!({ "id": id, "name": name, "matchesreferencesequence": name == "*1" }));
            variants_of.insert(id, bits.iter().map(|b| (*b as i64 + 1, (PANEL[*b].alt as char).to_string())).collect());
            function_of.insert(id, (function.to_string(), None));
            alleles.push(json!({ "definitionid": id, "frequency": { "European": freq, "East Asian": freq } }));
        }
        Fixture { defs, variants_of, loc_by_id, function_of, alleles }
    }

    fn run(f: &Fixture, body: &str) -> GeneCall {
        let defs: Vec<&Value> = f.defs.iter().collect();
        let loc: HashMap<i64, &Value> = f.loc_by_id.iter().map(|(k, v)| (*k, v)).collect();
        let t = Tables { defs: &defs, variants_of: &f.variants_of, loc_by_id: &loc, function_of: &f.function_of, alleles: &f.alleles };
        // CPIC's lookup: increased + increased = rapid, one decreased = intermediate…
        let pheno = |a: &[CalledAllele]| {
            let dec = a.iter().filter(|x| x.function == "Decreased function").count();
            let p = match dec {
                0 => "Rapid Metabolizer",
                1 => "Intermediate Metabolizer",
                _ => "Poor Metabolizer",
            };
            (Some(p.to_string()), None)
        };
        call(&genome(body), None, &t, &pheno)
    }

    fn line(rs: &str, pos: u32, gt: &str) -> String {
        format!("{rs}\t8\t{pos}\t{gt}\n")
    }

    /// A genotype for every panel site: `gts` in the order of PANEL.
    fn body(gts: [&str; 5]) -> String {
        PANEL.iter().zip(gts).map(|(s, g)| line(s.rs, s.pos, g)).collect()
    }

    #[test]
    fn unambiguous_readings() {
        let f = fixture();
        // Everything reference: *1/*4 is the most frequent of the pairs that fit (803 GG = *1/*1).
        let c = run(&f, &body(["GG", "TT", "GG", "GG", "GG"]));
        assert_eq!(c.diplotype.as_deref(), Some("*1/*1"));
        assert_eq!(c.phenotype.as_deref(), Some("Rapid Metabolizer"));
        assert_eq!(c.reading, Reliability::Good);
        assert!(c.alternatives.is_empty());
        // 341 CC and 590 GG, 803 AA: *16/*16 (slow, both copies).
        let c = run(&f, &body(["GG", "CC", "GG", "GG", "AA"]));
        assert_eq!(c.diplotype.as_deref(), Some("*16/*16"));
        assert_eq!(c.phenotype.as_deref(), Some("Poor Metabolizer"));
        assert_eq!(c.reading, Reliability::Good);
        // One decreased variant on its own: intermediate, no doubt about the phenotype
        // even though 803 could be on either copy.
        let c = run(&f, &body(["GG", "TC", "GG", "GG", "AG"]));
        assert_eq!(c.phenotype.as_deref(), Some("Intermediate Metabolizer"));
        assert_eq!(c.reading, Reliability::Good);
        assert!(c.alternatives.is_empty());
        assert_eq!(c.diplotype.as_deref(), Some("*4/*5"));
        // A homozygous decreased variant fixes both copies: the other het site cannot change it.
        let c = run(&f, &body(["GG", "CC", "GA", "GG", "AG"]));
        assert_eq!(c.phenotype.as_deref(), Some("Poor Metabolizer"));
        assert_eq!(c.reading, Reliability::Good);
    }

    #[test]
    fn double_heterozygote_is_doubtful() {
        let f = fixture();
        // 341 TC and 590 GA: *5/*6 (slow, slow) unless both are on the same copy (*30/*1).
        let c = run(&f, &body(["GG", "TC", "GA", "GG", "AG"]));
        assert_eq!(c.diplotype.as_deref(), Some("*5/*6"));
        assert_eq!(c.phenotype.as_deref(), Some("Poor Metabolizer"));
        assert_eq!(c.alternatives, vec!["Intermediate Metabolizer"]);
        assert_eq!(c.reading, Reliability::Fair);
        assert!(c.notes.contains(&CallNote::PhaseAmbiguous));
    }

    #[test]
    fn missing_and_other_strand() {
        let f = fixture();
        // Without 341 (the commonest slow variant) the reading is poor.
        let b: String = PANEL.iter().zip(["GG", "TT", "GG", "GG", "GG"]).enumerate().filter(|(i, _)| *i != 1).map(|(_, (s, g))| line(s.rs, s.pos, g)).collect();
        let c = run(&f, &b);
        assert_eq!(c.reading, Reliability::Poor);
        assert_eq!(c.missing, vec!["rs1801280"]);
        // Without 857 only a doubt.
        let b: String = PANEL.iter().zip(["GG", "TC", "GG", "GG", "AG"]).enumerate().filter(|(i, _)| *i != 3).map(|(_, (s, g))| line(s.rs, s.pos, g)).collect();
        assert_eq!(run(&f, &b).reading, Reliability::Fair);
        // Nothing read.
        let c = run(&f, "rs1\t1\t10\tAA\n");
        assert_eq!(c.diplotype, None);
        assert_eq!(c.notes, vec![CallNote::NoPositionsRead]);
        // The file on the other strand: G/A read as C/T, T/C as A/G.
        let c = run(&f, &body(["CC", "AG", "CC", "CC", "TC"]));
        assert_eq!(c.phenotype.as_deref(), Some("Intermediate Metabolizer"));
        assert_eq!(c.diplotype.as_deref(), Some("*4/*5"));
    }

    #[test]
    fn splits_without_repeats() {
        assert_eq!(splits(&[Some(0); 5]), vec![(0, 0)]);
        let s = splits(&[Some(1), Some(1), Some(0), Some(2), None]);
        // two het sites: 4 assignments, 2 distinct pairs; bit 3 on both copies.
        assert_eq!(s.len(), 2);
        assert!(s.iter().all(|(a, b)| a & 8 != 0 && b & 8 != 0));
    }
}
