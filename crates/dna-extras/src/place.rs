//! The read single-base genotypes of a file, on GRCh37 when possible (the genetic map and
//! 1000 Genomes are on GRCh37), as compact markers.

use dna_core::{Allele, Build, Genome, Genotype};
use dna_db::Store;

/// One read genotype: chromosome (1-22, 23 X, 24 Y), position and the two alleles as
/// base codes (A 0, C 1, G 2, T 3). Haploid calls repeat the allele and are marked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub chrom: u8,
    pub pos: u32,
    pub a: u8,
    pub b: u8,
    pub haploid: bool,
}

impl Marker {
    pub fn het(&self) -> bool {
        self.a != self.b
    }
}

pub struct Placed {
    pub markers: Vec<Marker>,
    /// Positions are on GRCh37 (the file was there or was moved there).
    pub on_grch37: bool,
    /// Of `markers`, how many the file does not list and were taken as the reference
    /// (`add_reference`): a whole genome in VCF lists only its differences.
    pub assumed: u64,
}

pub fn code(a: &Allele) -> Option<u8> {
    match a {
        Allele::A => Some(0),
        Allele::C => Some(1),
        Allele::G => Some(2),
        Allele::T => Some(3),
        _ => None,
    }
}

fn marker(chrom: u8, pos: u32, g: &Genotype) -> Option<Marker> {
    match g {
        Genotype::Diploid(x, y) => Some(Marker { chrom, pos, a: code(x)?, b: code(y)?, haploid: false }),
        Genotype::Haploid(x) => {
            let c = code(x)?;
            Some(Marker { chrom, pos, a: c, b: c, haploid: true })
        }
        Genotype::NoCall => None,
    }
}

/// Only what the file read: positions deduced by imputation are left out, because they
/// copy the reference haplotypes and would make stretches look more alike than they are.
pub fn place(g: &Genome, store: &Store) -> Placed {
    let read = |i: usize| g.variants[i].imputed.is_none();
    let lifted = if g.build == Build::GRCh37 { Vec::new() } else { dna_health::extra::sites_on(g, store, Build::GRCh37) };
    let (mut markers, on_grch37): (Vec<Marker>, bool) = if g.build == Build::GRCh37 || lifted.is_empty() {
        let m = g
            .variants
            .iter()
            .enumerate()
            .filter(|(i, v)| read(*i) && v.chrom.index() <= 24)
            .filter_map(|(_, v)| marker(v.chrom.index(), v.pos, &v.genotype))
            .collect();
        (m, g.build == Build::GRCh37)
    } else {
        let m = lifted
            .into_iter()
            .filter(|(c, _, i)| read(*i) && *c <= 24)
            .filter_map(|(c, p, i)| marker(c, p, &g.variants[i].genotype))
            .collect();
        (m, true)
    };
    // The pseudo-autosomal regions of the X are inherited as autosomes, from both parents: not
    // as the X (a son's X from his mother only).
    let build = if on_grch37 { Build::GRCh37 } else { g.build };
    markers.retain(|m| m.chrom != 23 || !dna_core::sex::in_par(build, m.pos));
    markers.sort_by_key(|m| (m.chrom, m.pos));
    markers.dedup_by_key(|m| (m.chrom, m.pos));
    Placed { markers, on_grch37, assumed: 0 }
}

/// Whether a position the file does not list can be taken as the reference: a gVCF, or a
/// VCF of the differences of a whole genome (`Genome::absent_is_reference`). Chips, VCFs
/// made from a chip, exomes and panels: never.
pub fn assumes_reference(g: &Genome) -> bool {
    g.sparse && matches!(g.listing, dna_core::Listing::WholeGenome | dna_core::Listing::ReferenceBlocks)
}

/// A GRCh37 position where the reference base is known (base code), and whether that base is
/// also safe on GRCh38 or GRCh36: 1000 Genomes gives the alternative under 50 %, so the base
/// of GRCh37 is the common one, the one the newer build kept (GRCh38 changed the reference
/// at some positions where GRCh37 had the rare allele).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefSite {
    pub chrom: u8,
    pub pos: u32,
    pub base: u8,
    pub other_builds: bool,
}

/// The GRCh37 reference base at each position of `wanted` (sorted, autosomes): from the
/// GRCh37 VCFs among `genomes` (each listed record says its reference) and from 1000
/// Genomes; where they disagree, nothing.
pub fn reference_sites(genomes: &[&Genome], store: &Store, wanted: &[(u8, u32)]) -> Vec<RefSite> {
    let mut from_files: Vec<(u8, u32, u8)> = Vec::new();
    for g in genomes.iter().filter(|g| g.format == dna_core::Format::Vcf && g.build == Build::GRCh37) {
        for v in &g.variants {
            let c = v.chrom.index();
            if !(1..=22).contains(&c) {
                continue;
            }
            if let Some(b) = v.reference.as_deref().filter(|r| r.len() == 1).and_then(dna_db::postable::base_code) {
                from_files.push((c, v.pos, b));
            }
        }
    }
    from_files.sort();
    from_files.dedup();
    // The same position with two different bases: not used.
    let mut file_ref: Vec<(u8, u32, u8)> = Vec::with_capacity(from_files.len());
    let mut k = 0;
    while k < from_files.len() {
        let e = k + from_files[k..].partition_point(|x| (x.0, x.1) == (from_files[k].0, from_files[k].1));
        if e == k + 1 {
            file_ref.push(from_files[k]);
        }
        k = e;
    }
    // 1000 Genomes: reference and the summed frequency of its alternatives.
    let mut kg: Vec<(u8, u32, u8, f32)> = Vec::new();
    if let Ok(Some(t)) = store.table("thousand_genomes") {
        for r in t.lookup(wanted).unwrap_or_default() {
            let af = r.values.first().copied().filter(|x| x.is_finite()).unwrap_or(0.0);
            match kg.last_mut() {
                Some(l) if (l.0, l.1) == (r.chrom, r.pos) => {
                    if l.2 == r.reference {
                        l.3 += af;
                    } else {
                        l.2 = u8::MAX;
                    }
                }
                _ => kg.push((r.chrom, r.pos, r.reference, af)),
            }
        }
    }
    let mut out = Vec::with_capacity(wanted.len());
    for &(c, p) in wanted {
        let f = file_ref.binary_search_by(|x| (x.0, x.1).cmp(&(c, p))).ok().map(|i| file_ref[i].2);
        let t = kg.binary_search_by(|x| (x.0, x.1).cmp(&(c, p))).ok().map(|i| kg[i]).filter(|x| x.2 < 4);
        let base = match (f, t) {
            (Some(a), Some(b)) if a != b.2 => continue,
            (Some(a), _) => a,
            (None, Some(b)) => b.2,
            (None, None) => continue,
        };
        out.push(RefSite { chrom: c, pos: p, base, other_builds: t.is_some_and(|x| x.3 < 0.5) });
    }
    out
}

/// Where each GRCh37 position is on the file's build: itself on GRCh37; on GRCh36 and GRCh38,
/// back through the chain that placed the file (only where it maps forward to the same
/// position). None when the chain is not installed.
fn file_positions(g: &Genome, store: &Store) -> Option<Box<dyn Fn(u8, u32) -> Option<u32>>> {
    if g.build == Build::GRCh37 {
        return Some(Box::new(|_, p| Some(p)));
    }
    let chain = match g.build {
        Build::GRCh36 => "liftover_grch36",
        Build::GRCh38 => "liftover_grch38",
        _ => return None,
    };
    let forward = store.open(chain).ok().flatten().and_then(|c| dna_db::liftover::Liftover::load(&c).ok())?;
    let inverse = forward.inverse();
    Some(Box::new(move |c, p| inverse.map_back(&forward, c, p).filter(|x| x.0 == c).map(|x| x.1)))
}

/// Adds to `p` (the placed markers of `g`) the reference genotype at the positions of `sites`
/// the file does not list, where it says such a position is the reference
/// (`Genome::absent_is_reference`). Only autosomes. Returns how many were added.
pub fn add_reference(p: &mut Placed, g: &Genome, store: &Store, sites: &[RefSite]) -> usize {
    if !assumes_reference(g) || !p.on_grch37 || sites.is_empty() {
        return 0;
    }
    let Some(at_file) = file_positions(g, store) else { return 0 };
    let same_build = g.build == Build::GRCh37;
    let listed: std::collections::HashSet<(u8, u32)> = p.markers.iter().map(|m| (m.chrom, m.pos)).collect();
    let mut added = 0;
    for s in sites {
        if !(1..=22).contains(&s.chrom) || (!same_build && !s.other_builds) || listed.contains(&(s.chrom, s.pos)) {
            continue;
        }
        let (Some(chrom), Some(pos)) = (dna_core::Chrom::autosome(s.chrom), at_file(s.chrom, s.pos)) else { continue };
        if g.absent_is_reference(chrom, pos) {
            p.markers.push(Marker { chrom: s.chrom, pos: s.pos, a: s.base, b: s.base, haploid: false });
            added += 1;
        }
    }
    if added > 0 {
        p.markers.sort_by_key(|m| (m.chrom, m.pos));
        p.assumed += added as u64;
    }
    added
}

/// Several files placed to be compared with each other (kinship, Family). A whole genome in
/// VCF lists only where the person differs from the reference: compared only where both
/// files list something, two such files would look alike almost everywhere (the positions
/// where both have a variant). So each file that says a position it does not list is the
/// reference (`assumes_reference`) gets the reference genotype at the positions the others
/// list.
pub fn place_all(genomes: &[&Genome], store: &Store) -> Vec<Placed> {
    let mut placed: Vec<Placed> = genomes.iter().map(|g| place(g, store)).collect();
    let fill: Vec<usize> = (0..genomes.len()).filter(|&i| assumes_reference(genomes[i]) && placed[i].on_grch37).collect();
    if genomes.len() < 2 || fill.is_empty() {
        return placed;
    }
    let listed: Vec<Vec<(u8, u32)>> = placed
        .iter()
        .map(|p| if p.on_grch37 { p.markers.iter().filter(|m| (1..=22).contains(&m.chrom) && !m.haploid).map(|m| (m.chrom, m.pos)).collect() } else { Vec::new() })
        .collect();
    let mut all: Vec<(u8, u32)> = listed.iter().flatten().copied().collect();
    all.sort_unstable();
    all.dedup();
    let sites = reference_sites(genomes, store, &all);
    for &i in &fill {
        let mut others: Vec<(u8, u32)> = (0..genomes.len()).filter(|&j| j != i).flat_map(|j| listed[j].iter().copied()).collect();
        others.sort_unstable();
        others.dedup();
        let wanted: Vec<RefSite> = sites.iter().copied().filter(|s| others.binary_search(&(s.chrom, s.pos)).is_ok()).collect();
        add_reference(&mut placed[i], genomes[i], store, &wanted);
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn genome(text: &str) -> Genome {
        let mut g = Genome::from_parsed(dna_core::reader::read_text(std::io::Cursor::new(text.as_bytes().to_vec())).unwrap());
        g.build = Build::GRCh37;
        g
    }

    /// A gVCF says which positions it read as the reference: only those get it.
    #[test]
    fn reference_only_where_the_file_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("data")).unwrap();
        let head = "##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS1\n";
        let g = genome(&format!(
            "{head}1\t1000\t.\tA\t<NON_REF>\t.\t.\tEND=1999\tGT\t0/0\n1\t2000\t.\tC\tT,<NON_REF>\t50\tPASS\t.\tGT\t0/1\n1\t2001\t.\tA\t<NON_REF>\t.\t.\tEND=3000\tGT\t0/0\n"
        ));
        assert!(assumes_reference(&g));
        let mut p = place(&g, &store);
        assert_eq!(p.markers.len(), 1);
        let site = |pos, base| RefSite { chrom: 1, pos, base, other_builds: true };
        let added = add_reference(&mut p, &g, &store, &[site(1500, 0), site(2000, 1), site(2500, 2), site(3500, 0)]);
        assert_eq!(added, 2, "1500 and 2500, inside blocks; 2000 is listed; 3500 was not read");
        assert_eq!(p.assumed, 2);
        let at = |pos| p.markers.iter().find(|m| m.pos == pos).copied();
        assert_eq!(at(1500).map(|m| (m.a, m.b)), Some((0, 0)));
        assert_eq!(at(2000).map(|m| (m.a, m.b)), Some((1, 3)), "the listed genotype stays");
        assert_eq!(at(2500).map(|m| (m.a, m.b)), Some((2, 2)));
        // A chip never gets the reference.
        let chip = genome("# This data file generated by 23andMe\nrs1\t1\t1000\tAG\nrs2\t1\t60000\tGG\n");
        let mut pc = place(&chip, &store);
        assert!(!assumes_reference(&chip));
        assert_eq!(add_reference(&mut pc, &chip, &store, &[site(1500, 0)]), 0);
        // Placed together, nothing outside the blocks.
        let both = place_all(&[&chip, &g], &store);
        assert_eq!(both[0].assumed, 0);
        assert!(both[1].markers.iter().all(|m| m.pos != 60000), "outside the blocks");
    }
}
