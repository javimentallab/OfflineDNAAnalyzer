//! Where an rsid sits on the file's build, for the readings that know only the rsid
//! (ClinPGx, DPWG, the FDA table). Some files name a position with a code of their own
//! (23andMe: `i5004468` for MT-RNR1 m.1555A>G, `i3002432` for F2 G20210A) or with no name
//! at all (a VCF without ids): such a line is found at the rsid's position, taken from the
//! ClinVar of the file's build. Only lines without an rsid are taken there, so a line named
//! after another variant is never read as this one; the alleles are checked by each caller.

use dna_core::{Build, Chrom, Genome, Variant};
use dna_db::Store;
use rusqlite::Connection;

/// `Default`: by rsid only.
#[derive(Default)]
pub struct RsidSites {
    conn: Option<Connection>,
}

impl RsidSites {
    /// Without ClinVar for the file's build (or for GRCh36 and unknown builds), only the
    /// rsid is used.
    pub fn new(store: &Store, build: Build) -> RsidSites {
        let id = match build {
            Build::GRCh37 => "clinvar_grch37",
            Build::GRCh38 => "clinvar_grch38",
            _ => return RsidSites { conn: None },
        };
        RsidSites { conn: store.open(id).ok().flatten() }
    }

    /// The line of the file for `rsid`: by its rsid (called or not, as `Genome::by_rsid`),
    /// or else a called line without an rsid at one of its positions.
    pub fn find<'a>(&self, g: &'a Genome, rsid: u32) -> Option<&'a Variant> {
        if let Some(v) = g.by_rsid(rsid) {
            return Some(v);
        }
        let conn = self.conn.as_ref()?;
        let mut st = conn.prepare_cached("SELECT DISTINCT chrom, pos FROM variant WHERE rsid = ?1").ok()?;
        let sites: Vec<(u8, u32)> = st.query_map([rsid], |r| Ok((r.get(0)?, r.get(1)?))).ok()?.flatten().collect();
        sites.into_iter().find_map(|(c, p)| {
            let chrom = match c {
                1..=22 => Chrom::autosome(c),
                23 => Some(Chrom::X),
                24 => Some(Chrom::Y),
                25 => Some(Chrom::MT),
                _ => None,
            }?;
            g.at(chrom, p).iter().find(|v| v.rsid.is_none() && v.genotype.is_called())
        })
    }
}
