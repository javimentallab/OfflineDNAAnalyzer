//! Sprime: archaic segments of the 1000 Genomes non-African populations and Papuans
//! (Browning et al. 2018). Segments are attributed to Neanderthals or Denisovans by how
//! many of their archaic alleles the Altai genomes carry, merged across populations into
//! regions, and read against the file.

use crate::geno::{dosage, Calls};
use dna_db::archaic::{MATCH, MISMATCH, SPRIME_POPS};
use dna_db::postable::base_code;
use serde::Serialize;

/// Autosomes 1-22 of GRCh37, in bases.
pub const GRCH37_AUTOSOMES: f64 = 2_881_033_286.0;

/// Fewer comparable positions than this in either Altai genome: the segment is not attributed.
pub const MIN_COMPARABLE: u32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    Neanderthal,
    Denisovan,
    /// Archaic, but neither Altai genome fits clearly (or too few positions to compare).
    Unattributed,
}

impl Class {
    pub const ALL: [Class; 3] = [Class::Neanderthal, Class::Denisovan, Class::Unattributed];

    pub fn index(self) -> usize {
        match self {
            Class::Neanderthal => 0,
            Class::Denisovan => 1,
            Class::Unattributed => 2,
        }
    }
}

/// Neanderthal when most comparable archaic alleles are in the Altai Neanderthal and more
/// than in the Denisovan; Denisovan when many are in the Denisovan and few in the
/// Neanderthal. The thresholds follow the two clusters of Browning et al. 2018 (Fig. 4).
pub fn classify(nm: u32, nmis: u32, dm: u32, dmis: u32) -> Class {
    let (nc, dc) = (nm + nmis, dm + dmis);
    if nc < MIN_COMPARABLE || dc < MIN_COMPARABLE {
        return Class::Unattributed;
    }
    let n = nm as f64 / nc as f64;
    let d = dm as f64 / dc as f64;
    if n >= 0.6 && n > d {
        Class::Neanderthal
    } else if d >= 0.4 && n <= 0.3 {
        Class::Denisovan
    } else {
        Class::Unattributed
    }
}

pub struct Segment {
    pub pop: u8,
    pub chrom: u8,
    pub start: u32,
    pub end: u32,
    pub score: u32,
    pub class: Class,
}

pub struct Site {
    pub chrom: u8,
    pub pos: u32,
    pub reference: u8,
    pub alt: u8,
    /// The putatively archaic allele (A=0, C=1, G=2, T=3).
    pub allele: u8,
    pub nmatch: u8,
    pub dmatch: u8,
    pub pops: u32,
    pub segment: usize,
    pub rsid: Option<u32>,
    pub region: usize,
}

/// Overlapping segments of one class, merged across populations.
pub struct Region {
    pub class: Class,
    pub chrom: u8,
    pub start: u32,
    pub end: u32,
    pub pops: u32,
    pub max_score: u32,
    /// Archaic alleles of the region's sites in the Altai genomes: match, mismatch.
    pub n: [u32; 2],
    pub d: [u32; 2],
    pub sites: u32,
}

pub struct Sprime {
    pub segments: Vec<Segment>,
    /// Sorted by chromosome and position.
    pub sites: Vec<Site>,
    pub regions: Vec<Region>,
    /// Bases covered by the regions of each class.
    pub covered: [u64; 3],
}

impl Sprime {
    pub fn load(c: &rusqlite::Connection) -> rusqlite::Result<Sprime> {
        let mut segments = Vec::new();
        let mut st = c.prepare("SELECT pop, chrom, start, end, score, nmatch, nmismatch, dmatch, dmismatch FROM segment ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, u8>(1)?,
                r.get::<_, u32>(2)?,
                r.get::<_, u32>(3)?,
                r.get::<_, u32>(4)?,
                r.get::<_, u32>(5)?,
                r.get::<_, u32>(6)?,
                r.get::<_, u32>(7)?,
                r.get::<_, u32>(8)?,
            ))
        })?;
        for row in rows {
            let (pop, chrom, start, end, score, nm, nmis, dm, dmis) = row?;
            // A population the program does not know: in no population (not in the first).
            let pop = SPRIME_POPS.iter().position(|p| *p == pop).map_or(u8::MAX, |i| i as u8);
            segments.push(Segment { pop, chrom, start, end, score, class: classify(nm, nmis, dm, dmis) });
        }
        let mut sites = Vec::new();
        let mut st = c.prepare("SELECT chrom, pos, ref, alt, allele, nmatch, dmatch, pops, segment, rsid FROM site")?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, u8>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, u8>(5)?,
                r.get::<_, u8>(6)?,
                r.get::<_, u32>(7)?,
                r.get::<_, i64>(8)?,
                r.get::<_, Option<i64>>(9)?,
            ))
        })?;
        for row in rows {
            let (chrom, pos, re, al, allele, nmatch, dmatch, pops, segment, rsid) = row?;
            let (Some(reference), Some(alt), Some(allele)) = (base_code(&re), base_code(&al), base_code(&allele)) else { continue };
            let segment = segment as usize;
            if segment >= segments.len() {
                continue;
            }
            sites.push(Site { chrom, pos, reference, alt, allele, nmatch, dmatch, pops, segment, rsid: rsid.map(|x| x as u32), region: 0 });
        }
        sites.sort_by_key(|s| (s.chrom, s.pos, s.allele));
        Ok(Sprime::build(segments, sites))
    }

    pub fn build(segments: Vec<Segment>, mut sites: Vec<Site>) -> Sprime {
        // Merge each class's segments into regions.
        let mut regions: Vec<Region> = Vec::new();
        let mut covered = [0u64; 3];
        for class in Class::ALL {
            let mut iv: Vec<(u8, u32, u32, u8, u32)> = segments.iter().filter(|s| s.class == class).map(|s| (s.chrom, s.start, s.end, s.pop, s.score)).collect();
            iv.sort();
            for (chrom, start, end, pop, score) in iv {
                match regions.last_mut() {
                    Some(r) if r.class == class && r.chrom == chrom && start <= r.end => {
                        r.end = r.end.max(end);
                        r.pops |= pop_bit(pop);
                        r.max_score = r.max_score.max(score);
                    }
                    _ => regions.push(Region { class, chrom, start, end, pops: pop_bit(pop), max_score: score, n: [0; 2], d: [0; 2], sites: 0 }),
                }
            }
        }
        for r in &regions {
            covered[r.class.index()] += (r.end - r.start + 1) as u64;
        }
        // Regions are sorted by class, then position: find each site's.
        let by_class: Vec<(Class, usize, usize)> = Class::ALL
            .iter()
            .map(|c| {
                let from = regions.iter().position(|r| r.class == *c).unwrap_or(regions.len());
                let to = regions.iter().rposition(|r| r.class == *c).map(|i| i + 1).unwrap_or(from);
                (*c, from, to)
            })
            .collect();
        for s in &mut sites {
            let class = segments[s.segment].class;
            let (_, from, to) = by_class[class.index()];
            let slice = &regions[from..to];
            let i = slice.partition_point(|r| (r.chrom, r.start) <= (s.chrom, s.pos));
            let i = i.saturating_sub(1);
            s.region = from + i;
            if let Some(r) = regions.get_mut(from + i) {
                r.sites += 1;
                match s.nmatch {
                    MATCH => r.n[0] += 1,
                    MISMATCH => r.n[1] += 1,
                    _ => {}
                }
                match s.dmatch {
                    MATCH => r.d[0] += 1,
                    MISMATCH => r.d[1] += 1,
                    _ => {}
                }
            }
        }
        Sprime { segments, sites, regions, covered }
    }

    pub fn class_of(&self, site: &Site) -> Class {
        self.segments[site.segment].class
    }

    /// Fraction of the autosomes covered by the regions of a class.
    pub fn covered_fraction(&self, class: Class) -> f64 {
        self.covered[class.index()] as f64 / GRCH37_AUTOSOMES
    }
}

/// The bit of a population in a mask; none for one not in `SPRIME_POPS`.
fn pop_bit(pop: u8) -> u32 {
    if (pop as usize) < SPRIME_POPS.len() { 1 << pop } else { 0 }
}

/// The file at one Sprime site: archaic copies and whether it was deduced.
#[derive(Clone, Copy, Debug)]
pub struct Read {
    pub site: usize,
    pub copies: u8,
    pub imputed: bool,
}

/// Every Sprime site the file reads, in site order.
pub fn read_sites(sp: &Sprime, calls: &Calls) -> Vec<Read> {
    let mut out = Vec::new();
    for (i, s) in sp.sites.iter().enumerate() {
        let Some(c) = calls.get(s.chrom, s.pos) else { continue };
        let Some(d) = dosage(c.a, c.b, s.reference, s.alt) else { continue };
        let copies = if s.allele == s.alt { d } else if s.allele == s.reference { 2 - d } else { continue };
        out.push(Read { site: i, copies, imputed: c.imputed });
    }
    out
}

pub fn pop_names(mask: u32) -> Vec<String> {
    SPRIME_POPS.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, p)| p.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribution() {
        assert_eq!(classify(40, 5, 8, 30), Class::Neanderthal);
        assert_eq!(classify(3, 30, 25, 10), Class::Denisovan);
        assert_eq!(classify(15, 15, 15, 15), Class::Unattributed);
        assert_eq!(classify(9, 0, 9, 0), Class::Unattributed, "too few positions");
    }

    #[test]
    fn regions_merge_across_populations() {
        let seg = |pop, start, end, class| Segment { pop, chrom: 1, start, end, score: 200_000, class };
        let segments = vec![
            seg(0, 100, 200, Class::Neanderthal),
            seg(1, 150, 300, Class::Neanderthal),
            seg(2, 500, 600, Class::Neanderthal),
            seg(3, 120, 180, Class::Denisovan),
        ];
        let site = |pos, segment| Site { chrom: 1, pos, reference: 0, alt: 2, allele: 2, nmatch: MATCH, dmatch: MISMATCH, pops: 1, segment, rsid: None, region: 0 };
        let sp = Sprime::build(segments, vec![site(110, 0), site(250, 1), site(550, 2), site(130, 3)]);
        assert_eq!(sp.regions.len(), 3);
        assert_eq!((sp.regions[0].start, sp.regions[0].end, sp.regions[0].pops), (100, 300, 0b11));
        assert_eq!(sp.covered[0], 201 + 101);
        assert_eq!(sp.sites[0].region, 0);
        assert_eq!(sp.sites[1].region, 0);
        assert_eq!(sp.sites[2].region, 1);
        assert_eq!(sp.regions[sp.sites[3].region].class, Class::Denisovan);
        assert_eq!(sp.regions[0].sites, 2);
        // A population the program does not know adds none.
        let sp = Sprime::build(vec![seg(u8::MAX, 100, 200, Class::Neanderthal)], vec![]);
        assert_eq!(sp.regions[0].pops, 0);
    }
}
