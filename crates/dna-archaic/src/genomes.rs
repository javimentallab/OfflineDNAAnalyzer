//! What the high-coverage archaic genomes (Vindija 33.19, Denisova 3) carry at your
//! archaic alleles: for each archaic region you carry, how many of your archaic alleles
//! that genome also has, and its genotype at the studied variants.

use crate::effects::EffectResult;
use crate::sprime::{Read, Sprime};
use crate::{RegionResult, Reliability};
use dna_db::postable::{base_code, code_base};
use dna_db::Store;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

pub const GENOMES: [&str; 2] = ["archaic_vindija", "archaic_denisova"];

/// What the genome says at one position.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Has {
    Yes,
    No,
    NoData,
}

pub struct Genome {
    conn: Connection,
}

impl Genome {
    pub fn open(store: &Store, id: &str) -> Option<Genome> {
        store.open(id).ok().flatten().map(|conn| Genome { conn })
    }

    fn callable(&self, chrom: u8, pos: u32) -> bool {
        self.conn
            .query_row("SELECT end FROM callable WHERE chrom=?1 AND start<=?2 ORDER BY start DESC LIMIT 1", params![chrom, pos], |r| r.get::<_, u32>(0))
            .optional()
            .ok()
            .flatten()
            .is_some_and(|end| end >= pos)
    }

    /// Genotype as (ref, alt, copies of alt), or None where it cannot call.
    pub fn genotype(&self, chrom: u8, pos: u32) -> Option<(u8, u8, u8)> {
        if !self.callable(chrom, pos) {
            return None;
        }
        let v: Option<(String, String, u8)> = self
            .conn
            .query_row("SELECT ref, alt, copies FROM variant WHERE chrom=?1 AND pos=?2", params![chrom, pos], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()
            .ok()
            .flatten();
        match v {
            Some((r, a, c)) => Some((base_code(&r)?, base_code(&a)?, c)),
            // Callable and not listed: same as the reference (0 copies of anything else).
            None => Some((9, 9, 0)),
        }
    }

    /// Whether the genome carries `allele` at a site whose reference allele is `reference`.
    pub fn has(&self, chrom: u8, pos: u32, reference: u8, allele: u8) -> Has {
        match self.genotype(chrom, pos) {
            None => Has::NoData,
            Some((_, _, 0)) => {
                if allele == reference {
                    Has::Yes
                } else {
                    Has::No
                }
            }
            Some((_, a, c)) => {
                if allele == a || (allele == reference && c == 1) {
                    Has::Yes
                } else {
                    Has::No
                }
            }
        }
    }

    pub fn chromosomes(&self) -> Vec<u8> {
        self.conn
            .prepare("SELECT DISTINCT chrom FROM callable ORDER BY chrom")
            .and_then(|mut s| s.query_map([], |r| r.get::<_, u8>(0))?.collect())
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct GenomeRegion {
    pub region: String,
    pub genes: Vec<String>,
    /// Your archaic alleles in the region that the genome can call, and of them the ones it carries.
    pub compared: u32,
    pub matched: u32,
    pub no_data: u32,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
    pub imputed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct GenomeSnp {
    pub rsid: String,
    pub archaic_allele: String,
    /// The archaic genome's genotype (`GG`), or None where it cannot call.
    pub genotype: Option<String>,
    pub carries: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GenomeEffect {
    pub effect: String,
    pub genes: Vec<String>,
    pub title: String,
    pub snps: Vec<GenomeSnp>,
    pub reliability: Reliability,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GenomeResult {
    pub installed: bool,
    pub chromosomes: Vec<u8>,
    pub regions: Vec<GenomeRegion>,
    pub effects: Vec<GenomeEffect>,
    /// Your archaic alleles compared and matched over every region you carry.
    pub compared: u32,
    pub matched: u32,
}

/// Fiable: at least 5 of your archaic alleles compared and 80 % in the genome; Con dudas:
/// at least 2 and half of them; otherwise Poco fiable.
pub fn judge(compared: u32, matched: u32) -> (Reliability, Vec<String>) {
    let rate = if compared > 0 { matched as f64 / compared as f64 } else { 0.0 };
    if compared >= 5 && rate >= 0.8 {
        (Reliability::Good, vec!["many_compared".into(), "most_match".into()])
    } else if compared >= 2 && rate >= 0.5 {
        (Reliability::Fair, vec![if compared >= 5 { "many_compared" } else { "few_compared" }.into(), "half_match".into()])
    } else {
        (Reliability::Poor, vec![if compared < 2 { "few_compared" } else { "few_match" }.into()])
    }
}

pub fn analyse(store: &Store, id: &str, sp: &Sprime, reads: &[Read], regions: &[RegionResult], effects: &[EffectResult]) -> GenomeResult {
    let Some(g) = Genome::open(store, id) else { return GenomeResult::default() };
    let mut out = GenomeResult { installed: true, chromosomes: g.chromosomes(), ..Default::default() };
    for r in regions {
        let (mut compared, mut matched, mut no_data) = (0u32, 0u32, 0u32);
        for read in reads.iter().filter(|x| x.copies > 0 && sp.sites[x.site].region == r.index) {
            let s = &sp.sites[read.site];
            match g.has(s.chrom, s.pos, s.reference, s.allele) {
                Has::Yes => {
                    compared += 1;
                    matched += 1;
                }
                Has::No => compared += 1,
                Has::NoData => no_data += 1,
            }
        }
        if compared == 0 {
            continue;
        }
        out.compared += compared;
        out.matched += matched;
        let (mut reliability, mut reasons) = judge(compared, matched);
        if r.imputed {
            reliability = reliability.lower();
            reasons.push("imputed".into());
        }
        out.regions.push(GenomeRegion { region: r.id.clone(), genes: r.genes.clone(), compared, matched, no_data, reliability, reasons, imputed: r.imputed });
    }
    for e in effects {
        let snps: Vec<GenomeSnp> = e
            .snps
            .iter()
            .map(|s| {
                let (r, a) = (base_code(&s.reference).unwrap_or(9), base_code(&s.archaic_allele).unwrap_or(9));
                let gt = g.genotype(s.chrom, s.pos).map(|(vr, va, c)| {
                    let refb = code_base(r);
                    let altb = if vr == 9 { refb } else { code_base(va) };
                    match c {
                        0 => format!("{refb}{refb}"),
                        1 => format!("{refb}{altb}"),
                        _ => format!("{altb}{altb}"),
                    }
                });
                let carries = match g.has(s.chrom, s.pos, r, a) {
                    Has::Yes => Some(true),
                    Has::No => Some(false),
                    Has::NoData => None,
                };
                GenomeSnp { rsid: s.rsid.clone(), archaic_allele: s.archaic_allele.clone(), genotype: gt, carries }
            })
            .collect();
        if snps.iter().all(|s| s.genotype.is_none()) {
            continue;
        }
        // A genome position called with quality: the reading is reliable; what it means for
        // the effect is in the other tabs.
        out.effects.push(GenomeEffect { effect: e.id.clone(), genes: e.genes.clone(), title: e.title.clone(), snps, reliability: Reliability::Good });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_allele() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(
            "CREATE TABLE variant(chrom INTEGER, pos INTEGER, ref TEXT, alt TEXT, copies INTEGER);
             CREATE TABLE callable(chrom INTEGER, start INTEGER, end INTEGER);
             INSERT INTO callable VALUES(1, 100, 200);
             INSERT INTO variant VALUES(1, 150, 'A', 'G', 2), (1, 160, 'C', 'T', 1);",
        )
        .unwrap();
        let g = Genome { conn: c };
        assert_eq!(g.has(1, 150, 0, 2), Has::Yes);
        assert_eq!(g.has(1, 150, 0, 0), Has::No, "homozygous for the other allele");
        assert_eq!(g.has(1, 160, 1, 1), Has::Yes, "heterozygous keeps the reference");
        assert_eq!(g.has(1, 170, 0, 2), Has::No, "callable, reference");
        assert_eq!(g.has(1, 170, 0, 0), Has::Yes);
        assert_eq!(g.has(1, 300, 0, 2), Has::NoData);
        assert_eq!(judge(6, 5).0, Reliability::Good);
        assert_eq!(judge(3, 2).0, Reliability::Fair);
        assert_eq!(judge(1, 1).0, Reliability::Poor);
    }
}
