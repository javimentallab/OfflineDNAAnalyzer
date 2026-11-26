//! The star alleles of one gene from CPIC's tables (`allele_definition`, `allele_location_value`,
//! `sequence_location` and `allele`, which the program already downloads from the CPIC API).
//! CPIC takes the definitions of CYP2D6 from PharmVar.

use crate::cyp2d6::{Change, StarDef};
use serde_json::Value;
use std::collections::HashMap;

fn s(v: &Value, k: &str) -> Option<String> {
    match v.get(k)? {
        Value::String(x) => Some(x.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn i(v: &Value, k: &str) -> Option<i64> {
    v.get(k)?.as_i64()
}

/// What one row of CPIC's definition says.
#[derive(Debug, PartialEq)]
enum Parsed {
    /// A change that defines the allele.
    Change(Change),
    /// The allele carries one of these (CPIC gives an ambiguity code: `S` is C or G).
    Optional(Vec<Change>),
    /// The base of the reference.
    Same,
    /// A change the program does not read (a repeat).
    Unknown,
}

/// The bases of an IUPAC code; the same table as `dna_health::cpic` reads.
fn iupac(c: u8) -> &'static [u8] {
    match c {
        b'R' => b"AG",
        b'Y' => b"CT",
        b'S' => b"CG",
        b'W' => b"AT",
        b'K' => b"GT",
        b'M' => b"AC",
        b'B' => b"CGT",
        b'D' => b"AGT",
        b'H' => b"ACT",
        b'V' => b"ACG",
        b'N' => b"ACGT",
        _ => b"",
    }
}

/// The bases a value of the table allows at one position: a base, an IUPAC code or
/// `A or G`. As `dna_health::cpic` reads it, an ambiguous value is a variant of only some
/// sub-alleles only when the reference is among its bases; otherwise it is not read.
fn bases_of(allele: &str, reference: u8) -> Option<Vec<u8>> {
    let a = allele.trim();
    let bases: Vec<u8> = if a.len() == 1 {
        let b = a.as_bytes()[0];
        if b"ACGT".contains(&b) { vec![b] } else { iupac(b).to_vec() }
    } else {
        let parts: Vec<&str> = a.split(" or ").map(str::trim).collect();
        if parts.len() < 2 || !parts.iter().all(|p| p.len() == 1 && b"ACGT".contains(&p.as_bytes()[0])) {
            return None;
        }
        parts.iter().map(|p| p.as_bytes()[0]).collect()
    };
    (bases.len() == 1 || bases.contains(&reference)).then_some(bases).filter(|b| !b.is_empty())
}

/// `g.42126578C>T`, `g.42128242del`, `g.42126658_42126666dup`, `g.…_…insAG`.
fn parse_change(location: &str, allele: &str) -> Parsed {
    let Some(first) = location.split(';').next().map(str::trim) else { return Parsed::Unknown };
    let Some(body) = first.strip_prefix("g.") else { return Parsed::Unknown };
    let digits = |t: &str| -> Option<(u32, usize)> {
        let n: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
        Some((n.parse().ok()?, n.len()))
    };
    let Some((p1, l1)) = digits(body) else { return Parsed::Unknown };
    let rest = &body[l1..];
    if let Some((r, a)) = rest.split_once('>') {
        if r.len() != 1 || a.len() != 1 || !b"ACGT".contains(&r.as_bytes()[0]) {
            return Parsed::Unknown;
        }
        let reference = r.as_bytes()[0];
        let Some(bases) = bases_of(allele, reference) else { return Parsed::Unknown };
        if bases == [reference] {
            return Parsed::Same;
        }
        if bases.len() == 1 {
            return Parsed::Change(Change::Snv { pos: p1, reference, alt: bases[0] });
        }
        let opts: Vec<Change> = bases.iter().filter(|&&b| b != reference).map(|&b| Change::Snv { pos: p1, reference, alt: b }).collect();
        return if opts.is_empty() { Parsed::Unknown } else { Parsed::Optional(opts) };
    }
    let (p2, tail) = if let Some(t) = rest.strip_prefix('_') {
        let Some((p, l)) = digits(t) else { return Parsed::Unknown };
        (p, &t[l..])
    } else {
        (p1, rest)
    };
    if tail == "del" {
        return Parsed::Change(Change::Deletion { pos: p1, len: p2 - p1 + 1 });
    }
    if tail == "dup" {
        return Parsed::Change(Change::Insertion { pos: p2, len: p2 - p1 + 1 });
    }
    if let Some(seq) = tail.strip_prefix("ins") {
        return Parsed::Change(Change::Insertion { pos: p1, len: seq.len() as u32 });
    }
    Parsed::Unknown
}

/// All the star alleles of `gene`, with their activity value when CPIC gives one.
pub fn star_defs(gene: &str, definitions: &[Value], values: &[Value], locations: &[Value], alleles: &[Value]) -> Vec<StarDef> {
    let loc: HashMap<i64, &Value> = locations.iter().filter_map(|l| Some((i(l, "id")?, l))).collect();
    let mut by_def: HashMap<i64, (Vec<Change>, Vec<Change>, bool)> = HashMap::new();
    for v in values {
        let (Some(d), Some(l), Some(a)) = (i(v, "alleledefinitionid"), i(v, "locationid"), s(v, "variantallele")) else { continue };
        let Some(loc) = loc.get(&l) else { continue };
        let e = by_def.entry(d).or_default();
        match parse_change(&s(loc, "chromosomelocation").unwrap_or_default(), &a) {
            Parsed::Change(c) => e.0.push(c),
            Parsed::Optional(c) => e.1.extend(c),
            Parsed::Same => {}
            Parsed::Unknown => e.2 = true,
        }
    }
    let activity: HashMap<String, f64> = alleles
        .iter()
        .filter(|a| s(a, "genesymbol").as_deref() == Some(gene))
        .filter_map(|a| Some((s(a, "name")?, s(a, "activityvalue")?.parse::<f64>().ok()?)))
        .collect();
    // The mean frequency of the allele over the populations CPIC gives (a prior for telling apart
    // sets of alleles that explain the same variants; no population is the reference).
    let frequency: HashMap<String, f64> = alleles
        .iter()
        .filter(|a| s(a, "genesymbol").as_deref() == Some(gene))
        .filter_map(|a| {
            let f = a.get("frequency")?.as_object()?;
            let v: Vec<f64> = f.values().filter_map(|x| x.as_f64()).collect();
            Some((s(a, "name")?, if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }))
        })
        .collect();
    let mut out = vec![];
    for d in definitions.iter().filter(|d| s(d, "genesymbol").as_deref() == Some(gene)) {
        let (Some(id), Some(name)) = (i(d, "id"), s(d, "name")) else { continue };
        let (changes, optional, unread) = by_def.remove(&id).unwrap_or_default();
        out.push(StarDef { activity: activity.get(&name).copied(), max_frequency: frequency.get(&name).copied().unwrap_or(0.0), changes, optional, unread, name });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_locations() {
        let snv = |pos, reference, alt| Parsed::Change(Change::Snv { pos, reference, alt });
        assert_eq!(parse_change("g.42126578C>T", "T"), snv(42126578, b'C', b'T'));
        assert_eq!(parse_change("g.42126611C>G", "S"), Parsed::Optional(vec![Change::Snv { pos: 42126611, reference: b'C', alt: b'G' }]));
        assert_eq!(parse_change("g.42126611C>G", "C"), Parsed::Same);
        assert_eq!(parse_change("g.42128242del", "delT"), Parsed::Change(Change::Deletion { pos: 42128242, len: 1 }));
        assert_eq!(parse_change("g.42128176_42128178del", "delTCT"), Parsed::Change(Change::Deletion { pos: 42128176, len: 3 }));
        assert_eq!(parse_change("g.42128218dup", "GG"), Parsed::Change(Change::Insertion { pos: 42128218, len: 1 }));
        assert_eq!(parse_change("g.42126658_42126666dup", "AGTGGGCAC"), Parsed::Change(Change::Insertion { pos: 42126666, len: 9 }));
        assert_eq!(parse_change("g.42129033C>A; g.42129033C>T", "T"), snv(42129033, b'C', b'T'));
        assert_eq!(parse_change("g.42128934AAAGGGGCG[3]", "AAAGGGGCG(2)"), Parsed::Unknown);
        // As CPIC's reading of the other genes: a code without the reference is not read; three
        // bases and "or" are.
        assert_eq!(parse_change("g.42126611C>G", "R"), Parsed::Unknown);
        let opt = |alts: &[u8]| Parsed::Optional(alts.iter().map(|&alt| Change::Snv { pos: 1, reference: b'C', alt }).collect());
        assert_eq!(parse_change("g.1C>G", "V"), opt(b"AG"));
        assert_eq!(parse_change("g.1C>G", "C or T"), opt(b"T"));
    }
}
