//! Neanderthal and Denisovan section: approximate share of archaic ancestry, the archaic
//! regions you carry (Sprime), what the archaic genomes say about them (Vindija 33.19,
//! Denisova 3), studied archaic variants with their effect, their frequencies in 1000
//! Genomes and the genes involved (RefSeq). Everything on GRCh37; files on other builds
//! are moved with the UCSC chains.

pub mod effects;
pub mod estimate;
pub mod geno;
pub mod genomes;
pub mod reference;
pub mod sprime;

use dna_core::Genome;
use dna_db::Store;
use serde::Serialize;
use sprime::{Class, Read, Sprime};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, thiserror::Error)]
pub enum ArchaicError {
    #[error("Sprime is not installed")]
    MissingSprime,
    #[error("the build equivalences for this file are not installed")]
    NoLiftover,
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

impl Reliability {
    pub fn lower(self) -> Reliability {
        match self {
            Reliability::Good => Reliability::Fair,
            _ => Reliability::Poor,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Reliability::Good => "good",
            Reliability::Fair => "fair",
            Reliability::Poor => "poor",
        }
    }
}

/// One of your archaic alleles (or its absence) at a Sprime site.
#[derive(Clone, Debug, Serialize)]
pub struct SiteCall {
    pub rsid: Option<u32>,
    pub pos: u32,
    pub archaic_allele: String,
    pub genotype: String,
    pub copies: u8,
    pub imputed: bool,
    /// The Altai Neanderthal / Denisovan genome carries the archaic allele: `match`,
    /// `mismatch` or `notcomp` (as Sprime gives it).
    pub altai_neanderthal: String,
    pub altai_denisovan: String,
}

/// An archaic region (Sprime segments of one class merged across populations) that you carry.
#[derive(Clone, Debug, Serialize)]
pub struct RegionResult {
    pub id: String,
    #[serde(skip)]
    pub index: usize,
    pub class: Class,
    pub chrom: u8,
    pub start: u32,
    pub end: u32,
    /// From your first to your last archaic allele in the region: the stretch your file shows.
    pub your_start: u32,
    pub your_end: u32,
    /// Genes in your stretch (RefSeq).
    pub genes: Vec<String>,
    /// Populations where Sprime found it.
    pub populations: Vec<String>,
    pub max_score: u32,
    /// Sites of the region in Sprime; read in your file and with the archaic allele (only
    /// the deduced ones when none was read); deduced by imputation.
    pub sites_total: u32,
    pub sites_read: u32,
    pub sites_archaic: u32,
    pub sites_imputed: u32,
    /// Copies of the archaic segment you seem to carry (1 or 2).
    pub copies: u8,
    /// Share of the region's archaic alleles carried by the Altai Neanderthal and Denisovan.
    pub neanderthal_match: Option<f64>,
    pub denisovan_match: Option<f64>,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
    pub imputed: bool,
    pub sites: Vec<SiteCall>,
}

/// Frequency of an archaic allele in 1000 Genomes (all, East Asia, Americas, Africa, Europe, South Asia).
#[derive(Clone, Debug, Serialize)]
pub struct AlleleFrequency {
    pub rsid: Option<String>,
    pub chrom: u8,
    pub pos: u32,
    pub archaic_allele: String,
    pub frequencies: Vec<(String, f64)>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FrequencyItem {
    /// `effect` or `region`, and its id.
    pub kind: String,
    pub id: String,
    pub genes: Vec<String>,
    /// Effect title, or empty for a region.
    pub title: String,
    pub class: Option<Class>,
    pub alleles: Vec<AlleleFrequency>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GeneItem {
    pub symbol: String,
    pub chrom: u8,
    pub start: u32,
    pub end: u32,
    /// Your archaic regions that overlap the gene: id, class, copies.
    pub regions: Vec<(String, Class, u8)>,
    /// Studied variants in the gene: effect id and title.
    pub effects: Vec<(String, String)>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BaseUse {
    pub id: String,
    pub version: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Coverage {
    pub sprime_sites: u32,
    pub sites_read: u32,
    pub sites_imputed: u32,
    /// Regions per class (Neanderthal, Denisovan, unattributed): in Sprime, with data in your file, carried.
    pub regions_total: [u32; 3],
    pub regions_read: [u32; 3],
    pub regions_carried: [u32; 3],
    pub effects_read: u32,
    pub effects_total: u32,
    /// Studied effects that no file position reads.
    pub effects_unread: Vec<String>,
    /// Calls of the file placed on GRCh37.
    pub placed: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct ArchaicReport {
    pub sprime_version: String,
    pub chip: bool,
    /// The file was moved from another build with a UCSC chain.
    pub lifted: bool,
    pub imputed_positions: u64,
    pub estimates: Vec<estimate::Estimate>,
    pub reference: Option<reference::Reference>,
    pub regions: Vec<RegionResult>,
    pub effects: Vec<effects::EffectResult>,
    /// The studied effects about health: shown in Health (tab «Archaic variants»), only named
    /// here.
    pub in_health: Vec<effects::Elsewhere>,
    pub vindija: genomes::GenomeResult,
    pub denisova: genomes::GenomeResult,
    pub frequencies: Vec<FrequencyItem>,
    pub thousand_genomes_installed: bool,
    pub genes: Vec<GeneItem>,
    pub genes_installed: bool,
    pub coverage: Coverage,
    pub bases_used: Vec<BaseUse>,
}

/// Sites of a region listed on its card.
const MAX_SITES_SHOWN: usize = 40;

/// A region is carried when at least one site read has the archaic allele and at least
/// half of the sites read have it.
/// Fiable: 5 or more sites read, 80 % with the archaic allele, attributed to Neanderthals or
/// Denisovans. Con dudas: 2 or more and 60 %. Otherwise Poco fiable. Mostly deduced by
/// imputation: one level lower.
pub fn judge_region(read: u32, archaic: u32, imputed: u32, class: Class) -> (Reliability, Vec<String>) {
    let rate = if read > 0 { archaic as f64 / read as f64 } else { 0.0 };
    let mut reasons = Vec::new();
    let mut r = if read >= 5 && rate >= 0.8 && class != Class::Unattributed {
        reasons.extend(["many_sites".to_string(), "consistent".to_string(), "attributed".to_string()]);
        Reliability::Good
    } else if read >= 2 && rate >= 0.6 {
        reasons.push(if read >= 5 { "many_sites" } else { "some_sites" }.into());
        reasons.push(if rate >= 0.8 { "consistent" } else { "partly_consistent" }.into());
        if class == Class::Unattributed {
            reasons.push("unattributed".into());
        }
        Reliability::Fair
    } else {
        reasons.push(if read < 2 { "one_site" } else { "inconsistent" }.into());
        if class == Class::Unattributed {
            reasons.push("unattributed".into());
        }
        Reliability::Poor
    };
    if read > 0 && imputed * 2 > read {
        // Imputation keeps only the deduced positions where you carry the alternative
        // allele, so deduced evidence alone overstates how often the archaic allele appears.
        reasons.push("mostly_imputed".into());
        r = Reliability::Poor;
    }
    (r, reasons)
}

fn match_name(code: u8) -> String {
    match code {
        dna_db::archaic::MATCH => "match".into(),
        dna_db::archaic::MISMATCH => "mismatch".into(),
        _ => "notcomp".into(),
    }
}

fn region_id(class: Class, chrom: u8, start: u32) -> String {
    let c = match class {
        Class::Neanderthal => "N",
        Class::Denisovan => "D",
        Class::Unattributed => "U",
    };
    format!("{c}-{chrom}-{start}")
}

/// Genes (RefSeq) by chromosome, sorted by start.
fn load_genes(store: &Store) -> Option<HashMap<u8, Vec<(u32, u32, String)>>> {
    let c = store.open("genes_grch37").ok().flatten()?;
    let mut st = c.prepare("SELECT chrom, start, end, symbol FROM gene ORDER BY chrom, start").ok()?;
    let mut out: HashMap<u8, Vec<(u32, u32, String)>> = HashMap::new();
    let rows = st.query_map([], |r| Ok((r.get::<_, u8>(0)?, r.get::<_, u32>(1)?, r.get::<_, u32>(2)?, r.get::<_, String>(3)?))).ok()?;
    for (c, s, e, g) in rows.flatten() {
        out.entry(c).or_default().push((s, e, g));
    }
    Some(out)
}

fn genes_in(genes: &HashMap<u8, Vec<(u32, u32, String)>>, chrom: u8, start: u32, end: u32) -> Vec<String> {
    let mut v: Vec<String> = genes.get(&chrom).map(|l| l.iter().filter(|(s, e, _)| *s <= end && *e >= start).map(|(_, _, g)| g.clone()).collect()).unwrap_or_default();
    // Gene symbols that are only numbers of uncharacterised loci go last.
    v.sort_by_key(|g| (g.starts_with("LOC") || g.starts_with("LINC") || g.contains('-'), g.clone()));
    v.dedup();
    v
}

pub fn analyse(g: &Genome, store: &Store, lang: &str) -> Result<ArchaicReport, ArchaicError> {
    let conn = store.open("sprime")?.ok_or(ArchaicError::MissingSprime)?;
    let sp = Sprime::load(&conn)?;
    let mut calls = geno::Calls::new(g, store).ok_or(ArchaicError::NoLiftover)?;
    if let Some(a) = dna_db::assumed::AssumedReference::new(g, store) {
        calls.add_reference(&a, sp.sites.iter().map(|s| (s.chrom, s.pos, s.reference)));
        let table = effects::table();
        calls.add_reference(&a, table.iter().flat_map(|e| e.snps.iter().map(|s| (s.chrom, s.pos, s.reference))));
    }
    let reads = sprime::read_sites(&sp, &calls);

    // The 1000 Genomes people at the same sites (imputation panel), and the estimate on
    // the sites both have, so the comparison is like with like.
    // Only positions read count for the percentage: imputation keeps just the deduced
    // positions where you carry the alternative allele, which would inflate it.
    let typed: Vec<Read> = reads.iter().copied().filter(|r| !r.imputed).collect();
    let wanted: Vec<usize> = typed.iter().map(|r| r.site).collect();
    let scan = reference::scan(store, &sp, &wanted);
    let mut estimates: Vec<estimate::Estimate> = [Class::Neanderthal, Class::Denisovan]
        .into_iter()
        .map(|c| match &scan {
            Some(s) => estimate::estimate(&sp, &typed, c, &|i| s.found[i], true),
            None => estimate::estimate(&sp, &typed, c, &|_| true, false),
        })
        .collect();
    // Correction for the sites read: (anchor populations over every site) / (over yours).
    let full = reference::full_mean();
    let (k, with): ([f64; 2], &str) = match (&scan, full) {
        (Some(s), Some(full)) => {
            let m = reference::anchor_mean(&sp, s);
            ([full[0] / m[0], full[1] / m[1]], "panel")
        }
        _ => {
            let used: Vec<usize> = typed.iter().map(|r| r.site).collect();
            match (reference::freq_mean(), reference::anchor_freq_mean(store, &sp, &used)) {
                (Some(all), Some(mine)) => ([all[0] / mine[0], all[1] / mine[1]], "thousand_genomes"),
                _ => ([f64::NAN; 2], "none"),
            }
        }
    };
    for (i, e) in estimates.iter_mut().enumerate() {
        e.correct(k[i], with);
        if g.imputed_count() > 0 {
            e.reasons.push("imputed_excluded".into());
        }
    }
    let reference = match &scan {
        Some(s) => {
            // A correction that could not be worked out (no anchor site read: 0 / 0) is none,
            // as for your own estimate (`Estimate::correct`).
            let usable = |x: f64| if x.is_finite() && x > 0.0 { x } else { 1.0 };
            let kk = if with == "panel" { [usable(k[0]), usable(k[1])] } else { [1.0, 1.0] };
            Some(reference::Reference {
                source: "panel".into(),
                sites: [s.sites[0] as u32, s.sites[1] as u32],
                pops: reference::summarise(&sp, s, kk),
                percentile_neanderthal: Some(reference::percentile(&sp, s, estimates[0].raw_percent)),
            })
        }
        None => reference::builtin(),
    };

    // Regions you carry.
    let genes_db = load_genes(store);
    let mut by_region: BTreeMap<usize, Vec<&Read>> = BTreeMap::new();
    for r in &reads {
        by_region.entry(sp.sites[r.site].region).or_default().push(r);
    }
    let mut coverage = Coverage {
        sprime_sites: sp.sites.len() as u32,
        sites_read: reads.len() as u32,
        sites_imputed: reads.iter().filter(|r| r.imputed).count() as u32,
        placed: calls.placed as u32,
        ..Default::default()
    };
    for r in &sp.regions {
        coverage.regions_total[r.class.index()] += 1;
    }
    let mut regions = Vec::new();
    for (&ri, rs) in &by_region {
        let reg = &sp.regions[ri];
        coverage.regions_read[reg.class.index()] += 1;
        // Judged on the positions read; deduced ones (imputation keeps only those where you
        // carry the alternative allele) decide alone only when nothing was read.
        let typed: Vec<&&Read> = rs.iter().filter(|r| !r.imputed).collect();
        let imputed = rs.iter().filter(|r| r.imputed).count() as u32;
        let (read, archaic, two) = if typed.is_empty() {
            (imputed, rs.iter().filter(|r| r.copies > 0).count() as u32, rs.iter().filter(|r| r.copies == 2).count() as u32)
        } else {
            (typed.len() as u32, typed.iter().filter(|r| r.copies > 0).count() as u32, typed.iter().filter(|r| r.copies == 2).count() as u32)
        };
        if archaic == 0 || archaic * 2 < read {
            continue;
        }
        coverage.regions_carried[reg.class.index()] += 1;
        let (reliability, reasons) = judge_region(read, archaic, if typed.is_empty() { imputed } else { 0 }, reg.class);
        let rate = |m: [u32; 2]| (m[0] + m[1] > 0).then(|| m[0] as f64 / (m[0] + m[1]) as f64);
        let sites = rs
            .iter()
            .take(MAX_SITES_SHOWN)
            .map(|r| {
                let s = &sp.sites[r.site];
                let c = calls.get(s.chrom, s.pos).unwrap();
                SiteCall {
                    rsid: s.rsid,
                    pos: s.pos,
                    archaic_allele: dna_db::postable::code_base(s.allele).into(),
                    genotype: geno::genotype_text(c.a, c.b),
                    copies: r.copies,
                    imputed: r.imputed,
                    altai_neanderthal: match_name(s.nmatch),
                    altai_denisovan: match_name(s.dmatch),
                }
            })
            .collect();
        let your_start = rs.iter().filter(|r| r.copies > 0).map(|r| sp.sites[r.site].pos).min().unwrap_or(reg.start);
        let your_end = rs.iter().filter(|r| r.copies > 0).map(|r| sp.sites[r.site].pos).max().unwrap_or(reg.end);
        regions.push(RegionResult {
            id: region_id(reg.class, reg.chrom, reg.start),
            index: ri,
            class: reg.class,
            chrom: reg.chrom,
            start: reg.start,
            end: reg.end,
            your_start,
            your_end,
            genes: genes_db.as_ref().map(|gd| genes_in(gd, reg.chrom, your_start, your_end)).unwrap_or_default(),
            populations: sprime::pop_names(reg.pops),
            max_score: reg.max_score,
            sites_total: reg.sites,
            sites_read: read,
            sites_archaic: archaic,
            sites_imputed: imputed,
            copies: if two * 2 >= read { 2 } else { 1 },
            neanderthal_match: rate(reg.n),
            denisovan_match: rate(reg.d),
            reliability,
            reasons,
            imputed: typed.is_empty(),
            sites,
        });
    }

    let effects = effects::evaluate(&calls, lang, false);
    coverage.effects_total = effects.len() as u32;
    coverage.effects_read = effects.iter().filter(|e| e.copies.is_some()).count() as u32;
    coverage.effects_unread = effects.iter().filter(|e| e.copies.is_none()).map(|e| e.id.clone()).collect();

    let vindija = genomes::analyse(store, "archaic_vindija", &sp, &reads, &regions, &effects);
    let denisova = genomes::analyse(store, "archaic_denisova", &sp, &reads, &regions, &effects);
    let (frequencies, kg_installed) = frequencies(store, &sp, &reads, &regions, &effects);
    let genes = gene_items(&genes_db, &regions, &effects);

    let mut bases_used = Vec::new();
    let mut used = |id: &str| {
        if store.is_current(id) {
            bases_used.push(BaseUse { id: id.into(), version: store.installed(id).map(|i| i.version).unwrap_or_default() });
        }
    };
    used("sprime");
    used("archaic_vindija");
    used("archaic_denisova");
    used("thousand_genomes");
    used("genes_grch37");
    if scan.is_some() || g.imputed_count() > 0 {
        used("imputation_panel");
    }
    match g.build {
        dna_core::Build::GRCh36 => used("liftover_grch36"),
        dna_core::Build::GRCh38 => used("liftover_grch38"),
        _ => {}
    }
    Ok(ArchaicReport {
        sprime_version: store.installed("sprime").map(|i| i.version).unwrap_or_default(),
        chip: g.format.is_chip(),
        lifted: calls.lifted,
        imputed_positions: g.imputed_count() as u64,
        estimates,
        reference,
        regions,
        effects,
        in_health: effects::in_health(lang),
        vindija,
        denisova,
        frequencies,
        thousand_genomes_installed: kg_installed,
        genes,
        genes_installed: genes_db.is_some(),
        coverage,
        bases_used,
    })
}

/// Frequencies in 1000 Genomes of the archaic alleles of the studied variants and, for each
/// region you carry, of the archaic allele found in most populations.
fn frequencies(store: &Store, sp: &Sprime, reads: &[Read], regions: &[RegionResult], effects: &[effects::EffectResult]) -> (Vec<FrequencyItem>, bool) {
    let Ok(Some(table)) = store.table("thousand_genomes") else { return (Vec::new(), false) };
    // Region -> representative site (an archaic allele you carry, found in most populations).
    let mut rep: HashMap<usize, usize> = HashMap::new();
    for r in reads.iter().filter(|r| r.copies > 0) {
        let s = &sp.sites[r.site];
        let e = rep.entry(s.region).or_insert(r.site);
        if sp.sites[*e].pops.count_ones() < s.pops.count_ones() {
            *e = r.site;
        }
    }
    let mut wanted: Vec<(u8, u32)> = effects.iter().flat_map(|e| e.snps.iter().map(|s| (s.chrom, s.pos))).collect();
    for r in regions {
        if let Some(&si) = rep.get(&r.index) {
            wanted.push((sp.sites[si].chrom, sp.sites[si].pos));
        }
    }
    wanted.sort();
    wanted.dedup();
    let recs = table.lookup(&wanted).unwrap_or_default();
    let pops = dna_db::big::KG_POPS;
    let freq = |chrom: u8, pos: u32, reference: u8, archaic: u8| -> Option<Vec<(String, f64)>> {
        let at: Vec<_> = recs.iter().filter(|r| r.chrom == chrom && r.pos == pos && r.reference == reference).collect();
        if at.is_empty() {
            return None;
        }
        // A population without a figure in 1000 Genomes is left out (not 0, not NaN).
        Some(
            pops.iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let label = p.trim_end_matches("_AF").trim_end_matches("AF");
                    let label = if label.is_empty() { "ALL" } else { label };
                    let value = |r: &&dna_db::postable::Record| Some(r.values.get(i).copied()? as f64).filter(|x| x.is_finite());
                    let f = if archaic == reference {
                        1.0 - at.iter().map(value).sum::<Option<f64>>()?
                    } else {
                        match at.iter().find(|r| r.alt == archaic) {
                            Some(r) => value(r)?,
                            None => 0.0,
                        }
                    };
                    Some((label.to_string(), f.clamp(0.0, 1.0)))
                })
                .collect(),
        )
    };
    let mut out = Vec::new();
    for e in effects {
        let alleles: Vec<AlleleFrequency> = e
            .snps
            .iter()
            .filter_map(|s| {
                let (r, a) = (dna_db::postable::base_code(&s.reference)?, dna_db::postable::base_code(&s.archaic_allele)?);
                Some(AlleleFrequency { rsid: Some(s.rsid.clone()), chrom: s.chrom, pos: s.pos, archaic_allele: s.archaic_allele.clone(), frequencies: freq(s.chrom, s.pos, r, a)? })
            })
            .collect();
        if !alleles.is_empty() {
            out.push(FrequencyItem { kind: "effect".into(), id: e.id.clone(), genes: e.genes.clone(), title: e.title.clone(), class: None, alleles });
        }
    }
    for r in regions {
        let Some(&si) = rep.get(&r.index) else { continue };
        let s = &sp.sites[si];
        if let Some(f) = freq(s.chrom, s.pos, s.reference, s.allele) {
            out.push(FrequencyItem {
                kind: "region".into(),
                id: r.id.clone(),
                genes: r.genes.clone(),
                title: String::new(),
                class: Some(r.class),
                alleles: vec![AlleleFrequency { rsid: s.rsid.map(|x| format!("rs{x}")), chrom: s.chrom, pos: s.pos, archaic_allele: dna_db::postable::code_base(s.allele).into(), frequencies: f }],
            });
        }
    }
    (out, true)
}

fn gene_items(genes_db: &Option<HashMap<u8, Vec<(u32, u32, String)>>>, regions: &[RegionResult], effects: &[effects::EffectResult]) -> Vec<GeneItem> {
    let Some(gd) = genes_db else { return Vec::new() };
    let mut items: BTreeMap<String, GeneItem> = BTreeMap::new();
    // On the chromosome of the effect's own variants first, then in chromosome order (a gene
    // listed on two, the X and the Y, would otherwise depend on the order of a map).
    let locate = |sym: &str, near: Option<u8>| -> Option<(u8, u32, u32)> {
        let mut chroms: Vec<u8> = gd.keys().copied().collect();
        chroms.sort_by_key(|c| (Some(*c) != near, *c));
        chroms.into_iter().find_map(|c| gd[&c].iter().find(|(_, _, g)| g == sym).map(|(s, e, _)| (c, *s, *e)))
    };
    for r in regions {
        for g in &r.genes {
            let Some(l) = gd.get(&r.chrom) else { continue };
            let Some((s, e, _)) = l.iter().find(|(s, e, x)| x == g && *s <= r.your_end && *e >= r.your_start) else { continue };
            let it = items.entry(g.clone()).or_insert_with(|| GeneItem { symbol: g.clone(), chrom: r.chrom, start: *s, end: *e, regions: Vec::new(), effects: Vec::new() });
            it.regions.push((r.id.clone(), r.class, r.copies));
        }
    }
    for e in effects {
        for g in &e.genes {
            if !items.contains_key(g) {
                let Some((c, s, end)) = locate(g, e.snps.first().map(|x| x.chrom)) else { continue };
                items.insert(g.clone(), GeneItem { symbol: g.clone(), chrom: c, start: s, end, regions: Vec::new(), effects: Vec::new() });
            }
            if let Some(it) = items.get_mut(g) {
                it.effects.push((e.id.clone(), e.title.clone()));
            }
        }
    }
    items.into_values().collect()
}

#[cfg(test)]
mod tests;
