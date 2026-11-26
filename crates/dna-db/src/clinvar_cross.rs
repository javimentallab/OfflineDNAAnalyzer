//! Completing each ClinVar database with the entries that only the other build's file has.
//!
//! ClinVar publishes one VCF per build (GRCh37 and GRCh38) and they do not hold the same
//! entries: a few dozen clinically relevant ones are only in one of them (DPYD c.85T>C,
//! CYP3A5 rs776746 and the drug response of F5 rs6025 only on GRCh38; several CYP2D6
//! entries only on GRCh37), so one person got different findings depending on the build of
//! their file. Each ClinVar database is therefore made from both files (and the UCSC chain
//! between them, downloaded with it): the entries of the other file whose VariationID is
//! not in its own file are moved to its build and kept only if the reference fits there.
//!
//! The reference of the database's build is known only where its own file has an entry at
//! the same position (any classification, benign included): there the moved reference must
//! agree with it. Where the reference base changed between the builds (the variant allele
//! is the reference of this build) the entry is kept as ClinVar writes it, with its alleles
//! as they are: the analyses compare alleles, not which one is the reference. Positions with
//! no entry of its own are kept when the chain places the whole reference inside one
//! aligned block: the UCSC chains are alignments of the two assemblies, and the entry is
//! marked so the card says where it comes from (`lifted_from`).
//!
//! An entry "only in the other file" may also be in the own file without an alternative
//! allele (`ALT` is `.`): ClinVar gives its position on this build, where its variant allele
//! is the reference. Those are taken as a changed reference at that position, whether the
//! chain places them or not.

use crate::import::{clinvar_line, insert_clinvar, ClinVarEntry, ImportError};
use crate::liftover::Liftover;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// What happened to the entries of the other file, written to the database's `meta`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrossStats {
    /// Kept entries (clinically relevant) in the other file.
    pub other_entries: u64,
    /// Of those, already in the database's own file (same VariationID).
    pub in_own: u64,
    /// Added: the reference agrees with an entry of the own file at that position.
    pub added_checked: u64,
    /// Added: the variant allele is this build's reference (the reference changed). Where
    /// the own file has the VariationID without an alternative allele, at its position there.
    pub added_reference_changed: u64,
    /// Added: no entry of the own file there; placed by the chain alone.
    pub added_by_chain: u64,
    /// Left out: not in the own file (with an alternative allele, or without one and this
    /// entry's variant allele as its reference) and no aligned block of the chain for the
    /// whole reference.
    pub no_chain: u64,
    /// Left out: the reference does not fit this build.
    pub reference_mismatch: u64,
    /// Left out: the reference changed and ClinVar's classification is conflicting. The
    /// variant allele is this build's reference, so almost everyone carries it (F5
    /// VariationID 226007 on GRCh38): a disputed entry would show up for nearly every file.
    pub reference_changed_conflicting: u64,
    /// Left out: without a VariationID, so whether the own file has it cannot be told.
    pub no_variation_id: u64,
}

impl CrossStats {
    pub fn added(&self) -> u64 {
        self.added_checked + self.added_reference_changed + self.added_by_chain
    }
}

/// The entries of the other build's file, already moved to the database's build.
pub(crate) struct Other {
    /// Build of the other file (`GRCh38` when completing GRCh37, and the other way round).
    pub from: &'static str,
    entries: Vec<ClinVarEntry>,
    /// The entries the chain does not place (left out unless the own file says where they
    /// are, see `at_reference`).
    unplaced: Vec<ClinVarEntry>,
    /// VariationIDs of `entries` and `unplaced`, and those also found in the own file.
    wanted: HashSet<i64>,
    in_own: HashSet<i64>,
    /// VariationIDs that the own file has without an alternative allele (`ALT` is `.`):
    /// there the variant allele is the reference of this build, at the position, with the
    /// reference, that ClinVar gives. Seven CYP2D6 entries of GRCh37 fall where the chain
    /// to GRCh38 has no block on chromosome 22, and the GRCh38 file has them this way.
    at_reference: HashMap<i64, (u8, u32, String)>,
    /// The longest reference the own file gives at each position of `entries`.
    own_ref: HashMap<(u8, u32), String>,
    pub stats: CrossStats,
}

/// Where the entry falls on the other build: the same position on the mitochondria (both
/// ClinVar files use the rCRS), otherwise the chain, with the whole reference inside one
/// aligned block of the same chromosome.
fn moved(lift: &Liftover, e: &ClinVarEntry) -> Option<u32> {
    if e.chrom == 25 {
        return Some(e.pos);
    }
    let (c, p) = lift.map(e.chrom, e.pos)?;
    if c != e.chrom {
        return None;
    }
    let len = e.reference.len() as u32;
    if len > 1 && lift.map(e.chrom, e.pos + len - 1) != Some((c, p + len - 1)) {
        return None;
    }
    Some(p)
}

/// `a` and `b` start at the same position: they fit if the shorter is the start of the longer.
fn same_start(a: &str, b: &str) -> bool {
    let n = a.len().min(b.len());
    n > 0 && a.as_bytes()[..n].eq_ignore_ascii_case(&b.as_bytes()[..n])
}

impl Other {
    /// Read the other build's ClinVar file (`vcf`) and move its entries with `chain` (UCSC
    /// `.over.chain.gz` from that build to `own_build`).
    pub fn load(vcf: &Path, chain: &Path, own_build: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<Other, ImportError> {
        let from = match own_build {
            Some("GRCh37") => "GRCh38",
            Some("GRCh38") => "GRCh37",
            _ => return Err(ImportError::Format("ClinVar")),
        };
        let lift = {
            let mut mem = rusqlite::Connection::open_in_memory()?;
            crate::liftover::import_chain(&mut mem, chain)?;
            Liftover::load(&mem)?
        };
        let mut seen_header = false;
        let mut right_build = true;
        let mut stop = false;
        let mut lines = 0u64;
        let mut stats = CrossStats::default();
        let mut entries = Vec::new();
        let mut unplaced = Vec::new();
        crate::bgzf::for_each_line(vcf, &mut |_| {}, &mut |t| {
            if t.starts_with('#') {
                if t.starts_with("##source=ClinVar") {
                    seen_header = true;
                }
                if let Some(r) = t.strip_prefix("##reference=") {
                    right_build &= r.trim().eq_ignore_ascii_case(from);
                }
                return true;
            }
            lines += 1;
            if lines.is_multiple_of(200_000) && cancelled() {
                stop = true;
                return false;
            }
            if let Some((_, _, _, _, Some(mut e))) = clinvar_line(t.trim_end()) {
                stats.other_entries += 1;
                match moved(&lift, &e) {
                    Some(p) => {
                        e.pos = p;
                        entries.push(e);
                    }
                    None => unplaced.push(e),
                }
            }
            true
        })?;
        if stop {
            return Err(ImportError::Cancelled);
        }
        if !seen_header || !right_build {
            return Err(ImportError::Format("ClinVar"));
        }
        let wanted = entries.iter().chain(&unplaced).filter_map(|e| e.vid).collect();
        let own_ref = entries.iter().map(|e| ((e.chrom, e.pos), String::new())).collect();
        Ok(Other { from, entries, unplaced, wanted, in_own: HashSet::new(), at_reference: HashMap::new(), own_ref, stats })
    }

    /// One line of the database's own file (any classification).
    pub fn saw_own(&mut self, chrom: u8, pos: u32, reference: &str, vid: Option<i64>) {
        if let Some(v) = vid.filter(|v| self.wanted.contains(v)) {
            self.in_own.insert(v);
        }
        self.saw_reference(chrom, pos, reference);
    }

    /// One line of the database's own file without an alternative allele (`ALT` is `.`).
    pub fn saw_own_reference(&mut self, chrom: u8, pos: u32, reference: &str, vid: Option<i64>) {
        if let Some(v) = vid.filter(|v| self.wanted.contains(v)) {
            self.at_reference.insert(v, (chrom, pos, reference.to_string()));
        }
        self.saw_reference(chrom, pos, reference);
    }

    fn saw_reference(&mut self, chrom: u8, pos: u32, reference: &str) {
        if let Some(r) = self.own_ref.get_mut(&(chrom, pos))
            && r.len() < reference.len()
        {
            *r = reference.to_string();
        }
    }

    /// Add the entries the own file does not have; how many.
    pub fn insert_missing(mut self, ins: &mut rusqlite::Statement) -> Result<CrossStats, ImportError> {
        let placed = std::mem::take(&mut self.entries).into_iter().map(|e| (e, true));
        let unplaced = std::mem::take(&mut self.unplaced).into_iter().map(|e| (e, false));
        let mut st = std::mem::take(&mut self.stats);
        for (mut e, by_chain) in placed.chain(unplaced) {
            let Some(vid) = e.vid else {
                st.no_variation_id += 1;
                continue;
            };
            if self.in_own.contains(&vid) {
                st.in_own += 1;
                continue;
            }
            let snv = e.reference.len() == 1 && e.alt.len() == 1;
            let conflicting = e.sig.to_ascii_lowercase().starts_with("conflicting");
            // The own file has it without an alternative allele, and its reference there is
            // this entry's variant allele: the reference changed, where ClinVar says.
            if let Some((c, p, r)) = self.at_reference.get(&vid)
                && snv
                && r.eq_ignore_ascii_case(&e.alt)
            {
                if conflicting {
                    st.reference_changed_conflicting += 1;
                    continue;
                }
                (e.chrom, e.pos) = (*c, *p);
                st.added_reference_changed += 1;
                insert_clinvar(ins, &e, Some(self.from))?;
                continue;
            }
            if !by_chain {
                st.no_chain += 1;
                continue;
            }
            let own = self.own_ref.get(&(e.chrom, e.pos)).map(String::as_str).unwrap_or("");
            if own.is_empty() {
                st.added_by_chain += 1;
            } else if same_start(own, &e.reference) {
                st.added_checked += 1;
            } else if snv && same_start(own, &e.alt) {
                if conflicting {
                    st.reference_changed_conflicting += 1;
                    continue;
                }
                st.added_reference_changed += 1;
            } else {
                st.reference_mismatch += 1;
                continue;
            }
            insert_clinvar(ins, &e, Some(self.from))?;
        }
        Ok(st)
    }
}

#[cfg(test)]
mod tests {
    use crate::catalog::source;
    use crate::import::import;
    use crate::Store;
    use std::io::Write;

    fn gz(path: &std::path::Path, text: &str) {
        let mut e = flate2::write::GzEncoder::new(std::fs::File::create(path).unwrap(), flate2::Compression::fast());
        e.write_all(text.as_bytes()).unwrap();
        e.finish().unwrap();
    }

    fn head(build: &str) -> String {
        format!("##fileformat=VCFv4.1\n##source=ClinVar\n##reference={build}\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n")
    }

    #[test]
    fn completes_with_the_other_build() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        // Own file (GRCh37): 11 in both; 20 is benign there, but gives the reference at 1050.
        let own = format!(
            "{}1\t1000\t11\tA\tG\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;GENEINFO=AAA:1;RS=111\n\
1\t1050\t20\tC\tT\t.\t.\tCLNSIG=Benign;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t1060\t21\tG\tA\t.\t.\tCLNSIG=Benign;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t1070\t22\tT\tC\t.\t.\tCLNSIG=Benign;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t2000\t30\tG\t.\t.\t.\tCLNSIG=drug_response;CLNREVSTAT=no_assertion_criteria_provided;GENEINFO=CYP2D6:1565\n\
1\t2100\t31\tT\t.\t.\t.\tCLNSIG=Conflicting_classifications_of_pathogenicity;CLNREVSTAT=criteria_provided,_conflicting_classifications\n",
            head("GRCh37")
        );
        // Other file (GRCh38, +100 inside the block): 11 again; 12 fits the reference at
        // 1050; 13 has the GRCh37 reference as its variant allele (1060: G); 14 does not fit
        // (1070 is T); 15 has no entry of its own there; 16 falls outside the chain; MT as is;
        // 19 has the GRCh37 reference as its variant allele (1070: T) but is conflicting: out.
        // 30 falls outside the chain, but the own file has it without an alternative allele
        // and its variant allele as the reference (2000: G): in, there; 31 the same but
        // conflicting: out.
        let other = format!(
            "{}1\t1100\t11\tA\tG\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;GENEINFO=AAA:1;RS=111\n\
1\t1150\t12\tC\tG\t.\t.\tCLNSIG=Likely_pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;GENEINFO=BBB:2;RS=222\n\
1\t1160\t13\tA\tG\t.\t.\tCLNSIG=drug_response;CLNREVSTAT=criteria_provided,_single_submitter;GENEINFO=DPYD:1806;RS=1801265\n\
1\t1170\t14\tG\tA\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t1175\t.\tG\tA\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t1180\t15\tCA\tC\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t5000\t16\tC\tT\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t1190\t17\tC\tT\t.\t.\tCLNSIG=Benign;CLNREVSTAT=criteria_provided,_single_submitter\n\
1\t1170\t19\tC\tT\t.\t.\tCLNSIG=Conflicting_classifications_of_pathogenicity;CLNSIGCONF=Pathogenic(2)|Benign(3);CLNREVSTAT=criteria_provided,_conflicting_classifications;GENEINFO=F5:2153\n\
MT\t1555\t18\tA\tG\t.\t.\tCLNSIG=Pathogenic;CLNREVSTAT=criteria_provided,_single_submitter;GENEINFO=MT-RNR1:1;RS=267606617\n\
1\t6000\t30\tC\tG\t.\t.\tCLNSIG=drug_response;CLNREVSTAT=no_assertion_criteria_provided;GENEINFO=CYP2D6:1565\n\
1\t6100\t31\tC\tT\t.\t.\tCLNSIG=Conflicting_classifications_of_pathogenicity;CLNSIGCONF=Pathogenic(1)|Benign(2);CLNREVSTAT=criteria_provided,_conflicting_classifications\n",
            head("GRCh38")
        );
        let (p_own, p_other, p_chain) = (dir.path().join("own.gz"), dir.path().join("other.gz"), dir.path().join("c.chain.gz"));
        gz(&p_own, &own);
        gz(&p_other, &other);
        // GRCh38 -> GRCh37: 1000..1999 on GRCh38 is 900..1899 on GRCh37.
        gz(&p_chain, "chain 1 chr1 100000 + 999 1999 chr1 100000 + 899 1899 1\n1000\n\n");
        let src = source("clinvar_grch37").unwrap();
        let info = import(&store, src, &[p_own, p_other, p_chain], "2026-11-16", &mut |_| {}, &|| false).unwrap();
        let c = store.open("clinvar_grch37").unwrap().unwrap();
        let rows: Vec<(i64, u32, String, String, Option<String>)> = c
            .prepare("SELECT vid, pos, ref, alt, lifted_from FROM variant ORDER BY vid")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let g38 = Some("GRCh38".to_string());
        assert_eq!(
            rows,
            vec![
                (11, 1000, "A".into(), "G".into(), None),
                (12, 1050, "C".into(), "G".into(), g38.clone()),
                (13, 1060, "A".into(), "G".into(), g38.clone()),
                (15, 1080, "CA".into(), "C".into(), g38.clone()),
                (18, 1555, "A".into(), "G".into(), g38.clone()),
                (30, 2000, "C".into(), "G".into(), g38.clone()),
            ]
        );
        assert_eq!(info.rows, 6);
        let meta: String = c.query_row("SELECT value FROM meta WHERE key='lifted_from'", [], |r| r.get(0)).unwrap();
        assert_eq!(meta, "GRCh38");
        let stats: String = c.query_row("SELECT value FROM meta WHERE key='lifted_stats'", [], |r| r.get(0)).unwrap();
        assert_eq!(
            stats,
            "CrossStats { other_entries: 11, in_own: 1, added_checked: 1, added_reference_changed: 2, added_by_chain: 2, no_chain: 1, reference_mismatch: 1, reference_changed_conflicting: 2, no_variation_id: 1 }"
        );
    }

    #[test]
    fn wrong_order_of_files_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path()).unwrap();
        let (p_own, p_other, p_chain) = (dir.path().join("own.gz"), dir.path().join("other.gz"), dir.path().join("c.chain.gz"));
        gz(&p_own, &head("GRCh37"));
        gz(&p_other, &head("GRCh37"));
        gz(&p_chain, "chain 1 chr1 100000 + 999 1999 chr1 100000 + 899 1899 1\n1000\n\n");
        let src = source("clinvar_grch37").unwrap();
        assert!(import(&store, src, &[p_own, p_other, p_chain], "x", &mut |_| {}, &|| false).is_err());
    }
}
