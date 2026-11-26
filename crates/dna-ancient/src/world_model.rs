//! The world models of this section: your genome as a mixture of the ancient sources of ALL
//! the published models at once (`fit_sources`), and as a mixture of ALL the peoples of
//! history at once (`fit_peoples`). They are the program's own combination of what the
//! section already has, not published models: the method is the published one (qpAdm by
//! rotation, Harney et al. 2021, Genetics 217:iyaa045) and each source keeps the paper of the
//! model it comes from.
//!
//! # The bag of sources
//!
//! The distinct sources (by AADR labels: the same group is in several models) of the eleven
//! models of `models`: Western hunter-gatherers (WHG), Anatolian farmers, Yamnaya steppe
//! herders, the Iberomaurusian of Taforalt, Andamanese (AASI), the Indus Periphery
//! individual, Middle-Late Bronze Age steppe herders, Yellow River farmers, Liangdao,
//! Boshan, Hòabìnhian, Levantine Neolithic farmers, Iranian Neolithic farmers, Eastern
//! hunter-gatherers (EHG), Mota, southern African foragers, Mende, Luxmanda, the Indigenous
//! Caribbean of the Ceramic Age, YRI, the Ami, Papuans, the Devil's Gate people, the
//! Afanasievo herders and the Kolyma Palaeo-Siberian: 25 groups. Some are deep
//! (hunter-gatherers, early farmers, steppe) and some near (the present-day groups of the
//! models of Southern Africa and Oceania, and YRI): with the rotation someone of mixed
//! ancestry can come out with sources from several continents.
//!
//! Two changes to that bag, decided by the author (25-nov):
//!
//! * CEU, the present-day European source of the model of the Americas, is left out of the
//!   world model altogether (not even on the right; `EXCLUDED`): Europe already has ancient
//!   sources in the bag and a present-day group would absorb every European. The model of the
//!   Americas keeps it, as published.
//! * Ancient Indigenous sources of Mesoamerica and the Andes, which none of the 11 models has
//!   (`EXTRA`), added by the program with their own papers: the Caribbean of the Ceramic Age
//!   was the only Indigenous source of the Americas and stood in for all of them. They are
//!   groups of the installed AADR with enough people and good coverage, from papers that
//!   study them. They need no new outgroups: the deep Native American lineage (Ancient
//!   Beringian USR1, MA1 and Yana) is already among the fixed ones, and the rotation puts the
//!   Indigenous sources that are not in a model on the right, which is what tells the
//!   Caribbean, Mesoamerican and Andean ones apart.
//! * Ancient sources of southern Europe of the Iron Age and Roman times (`EXTRA` too, with
//!   `late`), added once CEU was out: without them a person of Iberia or Italy had no source
//!   that fitted. Iberians, Roman Iberia, Imperial Rome and its eastern Mediterranean people
//!   (Olalde et al. 2019; Antonio et al. 2019).
//!
//! # Two rounds: deep sources first
//!
//! These Iron Age and Roman groups are good proxies of much of western Europe (they carry
//! steppe, farmer and hunter-gatherer ancestry), and with them among the candidates a
//! Briton came out as "Iron Age Iberians and steppe" instead of the deep sources that explain
//! him. So (decided by the author, 25-nov: "deep ones first") the rotation runs in two
//! rounds. Round 1: the bag without those four groups (the Indigenous sources of Mesoamerica
//! and the Andes are in it). If a model is not rejected there (the same "fits" as the rule of
//! choice: p >= 0.01 and shares between 0 and 100 %: a mixture, or else the simplest model
//! that fits), that is the result, chosen with the usual rule. Only when nothing fits,
//! round 2 runs again on the whole bag, preselection included, and its result is the one
//! shown, with `stage` 2 so that the card says the Iron Age and Roman sources were needed.
//! The time of both rounds adds up.
//!
//! # Fixed outgroups
//!
//! Every model of the rotation has these on the right (`FIXED`, the base one first) and, on top of
//! them, the candidates left out of that model. They are picked from the outgroups of the
//! eleven models (and follow Harney et al. 2021, who recommend a base set of deep outgroups
//! equally related to every source, with Mbuti as the base one, to which the rotation adds
//! the other candidates): Mbuti (deep African base), Ust'-Ishim (early non-African), Kostenki 14
//! (western Eurasian Upper Palaeolithic), MA1 (Siberian Upper Palaeolithic, related to
//! Europeans and Native Americans), Tianyuan (early East Asian), Yana (Ancient North
//! Siberians), Ancient Beringian USR1 (basal to Native Americans), the Caucasus
//! hunter-gatherers, the Natufians and the Denisovan genome (the Oceanian signal).
//!
//! Left out of the fixed set on purpose: groups that are sources of some model (Papuans,
//! Andamanese, Mota, Levant Neolithic, Iran Neolithic, EHG, WHG…: an outgroup cannot be a
//! source at the same time); present-day groups that stand for a continent, such as Han,
//! Karitiana, Mixe, Yakut or Yoruba (each would be a near relative of a source of the bag and
//! reject every model that has that source); and El Mirón and Vestonice 16, deep European
//! individuals that the outgroups of the model of Europe use but that have so few positions
//! read (half of the 1240K positions) that they would cut down the positions every model
//! shares from about 98,000 to 76,000 on a 600,000-position chip, for little: the Kostenki and
//! MA1 outgroups already tell WHG from the rest.
//!
//! # Preselection (so it does not take long)
//!
//! Trying every combination of two to four of 33 sources (and of 77 peoples) with every other
//! one on the right would take minutes. First, once, the products of allele frequencies of
//! you, every group of the pool and Mbuti are added up at the positions all of them share (the
//! `Gram` of `peoples`), and from them come two scores of every candidate without fitting
//! anything:
//!
//! * the outgroup-f3 statistic `f3(You; S, Mbuti)`, the drift you share with `S` (it is not
//!   biased by how many people `S` has);
//! * a non-negative least squares of your allele frequencies on the pool (shares that add up
//!   to about one), whose non-zero shares are the candidates that explain you together; the
//!   diagonal of the products is corrected for the sampling variance of each group, so a
//!   group with few people is not penalised. This is what finds a minor ancestry (a
//!   West African in a mostly European person) that the f3 would rank below all the European
//!   groups.
//!
//! The candidates kept are those with a share in the regression, and then the ones with the
//! highest f3 up to `CANDIDATES` (16). The rest are left out of the rotation altogether (not on
//! the right): they are the least like you. Then the rotation of `peoples` runs on those 16
//! (up to 120 + 560 pairs and triples with the rule of the section, and 1,820 quadruples only
//! when no pair or triple fits), on all the cores, with the f4 statistics of every model added
//! up per jackknife block from the same products.

use crate::calls::Calls;
use crate::models::{self, Group, ModelDef};
use crate::peoples::{Found, Gram, Kind, ModelGroup, PeopleAlt, PeopleFit, Search};
use crate::qpadm::Pop;
use crate::{judge_model, source_group, Component, ModelFit, Reliability, SourceGroup};
use dna_db::aadr::Aadr;
use serde::Serialize;

pub const WORLD_ID: &str = "world";
/// Candidates rotated: the preselected ones out of the pool.
pub const CANDIDATES: usize = 16;
/// Fixed outgroups, keys of the outgroups of the models, the base one first.
pub const FIXED: &[&str] = &["mbuti", "ust_ishim", "kostenki", "ma1", "tianyuan", "yana", "usr1", "chg", "natufian", "denisova"];
/// The method, for both world models.
pub const METHOD_PAPER: &str = "Harney et al. 2021, Genetics 217:iyaa045";
pub const METHOD_DOI: &str = "10.1093/genetics/iyaa045";
/// Weight of the "shares add up to one" term of the regression.
const SUM_WEIGHT: f64 = 2.0;
/// Share from which a source of the regression is a candidate.
const SUPPORT: f64 = 0.01;

/// Sources of the models that the world model leaves out altogether (keys).
pub const EXCLUDED: &[&str] = &["ceu"];

/// A source added by the program: not a source of any of the 11 models, with the papers that
/// study its people (short reference and DOI).
pub struct ExtraSource {
    pub group: Group,
    pub papers: &'static [(&'static str, &'static str)],
    /// Only for the second round of the rotation (see the module comment): the Iron Age and
    /// Roman sources of southern Europe.
    pub late: bool,
}

const BARQUERA: (&str, &str) = ("Barquera et al. 2024, Nature 630:912–919", "10.1038/s41586-024-07509-7");
const VILLA_ISLAS: (&str, &str) = ("Villa-Islas et al. 2023, Science 380:eadd6142", "10.1126/science.add6142");
const KENNETT: (&str, &str) = ("Kennett et al. 2022, Nature Communications 13:1530", "10.1038/s41467-022-29158-y");
const NAKATSUKA: (&str, &str) = ("Nakatsuka et al. 2020, Cell 181:1131–1145", "10.1016/j.cell.2020.04.015");
const POSTH: (&str, &str) = ("Posth et al. 2018, Cell 175:1185–1197", "10.1016/j.cell.2018.10.027");
const BONGERS: (&str, &str) = ("Bongers et al. 2020, PNAS 117:18359–18368", "10.1073/pnas.2005965117");
const LINDO: (&str, &str) = ("Lindo et al. 2018, Science Advances 4:eaau4921", "10.1126/sciadv.aau4921");
const POPOVIC: (&str, &str) = ("Popović et al. 2021, Science Advances 7:eabg7261", "10.1126/sciadv.abg7261");
const OLALDE: (&str, &str) = ("Olalde et al. 2019, Science 363:1230–1234", "10.1126/science.aav4040");
const ANTONIO: (&str, &str) = ("Antonio et al. 2019, Science 366:708–714", "10.1126/science.aay6826");
const ANTONIO_2024: (&str, &str) = ("Antonio et al. 2024, eLife 12:RP79714", "10.7554/eLife.79714");
const ROCA_RADA: (&str, &str) = ("Roca-Rada et al. 2025, Genome Biology 26:248", "10.1186/s13059-025-03707-2");

/// Ancient Indigenous sources of Mesoamerica and the Andes (AADR v66 labels):
///
/// * the Maya of Chichén Itzá (Yucatán), 53 people of 850-1330 years ago (Barquera et al. 2024);
/// * pre-Hispanic Central Mexico: Querétaro, Guanajuato, Michoacán and one cave of Chihuahua,
///   600-1350 years ago (Villa-Islas et al. 2023), 11 people, the only group of the area with
///   several people from the centre of the country;
/// * the Archaic hunter-gatherers of Belize, 4,000-5,600 years ago (Kennett et al. 2022; the
///   older ones of Posth et al. 2018 have two people each and are not used), 17 people: a deep
///   Mesoamerican lineage;
/// * the Andes of the last 1,700 years (Peru and Bolivia: Late Intermediate Period, Middle
///   Horizon, Tiwanaku, Chincha and Titicaca Basin), 14 groups of the papers of Nakatsuka et al.
///   2020, Bongers et al. 2020, Posth et al. 2018, Lindo et al. 2018 and Popović et al. 2021,
///   pooled (the 40 with most positions read are used);
/// * southern Europe of the Iron Age and Roman times, so that the people of Iberia and Italy
///   have sources of their own periods (without a present-day European group in the bag, they
///   had none that fitted; decided by the author, 25-nov), as in Olalde et al. 2019 and
///   Antonio et al. 2019:
///   - the Iron Age of Iberia: the Iberians of the east coast and Catalonia, 16 people (Olalde
///     et al. 2019). The two Celtiberians of La Hoya are left out, to keep the source Iberian;
///   - Roman Iberia: the Imperial Roman graves of Granada and Tarragona (Olalde et al. 2019)
///     and Roman Idanha-a-Velha, Portugal (Roca-Rada et al. 2025), 5 + 6 people;
///   - Imperial Rome and its Late Antiquity, Lazio, 25 + 22 people (Antonio et al. 2019, 2024):
///     the people of Rome, whose ancestry shifted towards the eastern Mediterranean;
///   - the people of Imperial Rome that the paper marks as of Levantine or Anatolian and
///     Caucasus ancestry (`-oLevant`, `-oAnatoliaCaucasus`, 7 people of good coverage): the
///     eastern Mediterranean component of Roman times that Antonio et al. 2019 use.
pub const EXTRA: &[ExtraSource] = &[
    ExtraSource { group: Group { key: "mesoamerica_maya", labels: &["Mexico_LateClassic"] }, papers: &[BARQUERA], late: false },
    ExtraSource { group: Group { key: "mesoamerica_central", labels: &["Mexico_Medieval"] }, papers: &[VILLA_ISLAS], late: false },
    ExtraSource {
        group: Group {
            key: "mesoamerica_archaic",
            labels: &[
                "Belize_Archaic_4000BP_Maya",
                "Belize_Archaic_4400BP_Maya",
                "Belize_Archaic_4600BP_Maya",
                "Belize_Archaic_5000BP_Maya",
                "Belize_Archaic_5300BP_Maya",
                "Belize_5600BP_Archaic_Maya",
            ],
        },
        papers: &[KENNETT],
        late: false,
    },
    ExtraSource {
        group: Group {
            key: "andes",
            labels: &[
                "Peru_LIP",
                "Peru_LIP_550BP",
                "Peru_LIP_600BP",
                "Peru_LIP_600BP_LaGalgada",
                "Peru_LIP_650BP",
                "Peru_LIP_Chimu",
                "Peru_LIP_Ychsma",
                "Peru_900BP",
                "Peru_ChinchaValley_LateHorizon",
                "Peru_1600BP",
                "Peru_MHorizon_LIP_Lambayeque",
                "Bolivia_MirafloresTiticacaBasin_MHorizon_1100BP",
                "Bolivia_MHorizon",
                "Bolivia_Akapana_1000BP_Tiwanaku",
            ],
        },
        papers: &[NAKATSUKA, BONGERS, POSTH, LINDO, POPOVIC],
        late: false,
    },
    ExtraSource { group: Group { key: "iberia_iron_age", labels: &["Spain_IA"] }, papers: &[OLALDE], late: true },
    ExtraSource { group: Group { key: "iberia_roman", labels: &["Spain_LateAntiquity_ImperialRoman", "Portugal_Roman"] }, papers: &[OLALDE, ROCA_RADA], late: true },
    ExtraSource {
        group: Group { key: "rome_imperial", labels: &["Italy_Lazio_ImperialRoman_Roman", "Italy_Lazio_LateAntiquity_ImperialRoman_Roman"] },
        papers: &[ANTONIO, ANTONIO_2024],
        late: true,
    },
    ExtraSource {
        group: Group { key: "rome_east_mediterranean", labels: &["Italy_Lazio_ImperialRoman_Roman-oLevant", "Italy_Lazio_ImperialRoman_Roman-oAnatoliaCaucasus"] },
        papers: &[ANTONIO],
        late: true,
    },
];

/// A source of the bag: its group, the models it is a source of and, for those added by the
/// program, its own papers.
pub struct BagSource {
    pub group: &'static Group,
    pub models: Vec<&'static ModelDef>,
    pub extra: Option<&'static ExtraSource>,
}

/// The sources of the bag: the distinct ones of the eleven models (in their order) without
/// `EXCLUDED`, then those of `EXTRA`.
pub fn bag() -> Vec<BagSource> {
    let mut out: Vec<BagSource> = Vec::new();
    for m in models::MODELS {
        for s in m.sources.iter().filter(|s| !EXCLUDED.contains(&s.key)) {
            match out.iter_mut().find(|b| b.group.labels == s.labels) {
                Some(b) => b.models.push(m),
                None => out.push(BagSource { group: s, models: vec![m], extra: None }),
            }
        }
    }
    out.extend(EXTRA.iter().map(|e| BagSource { group: &e.group, models: Vec::new(), extra: Some(e) }));
    out
}

/// Whether a source is for the second round only.
pub fn is_late(key: &str) -> bool {
    EXTRA.iter().any(|e| e.late && e.group.key == key)
}

/// The groups of the extras, which `count` reads along with those of the models.
pub fn extra_groups() -> impl Iterator<Item = &'static Group> {
    EXTRA.iter().map(|e| &e.group)
}

/// The fixed outgroups, in the order of `FIXED`.
pub fn fixed_groups() -> Vec<&'static Group> {
    FIXED.iter().map(|k| models::MODELS.iter().flat_map(|m| m.right.iter()).find(|r| r.key == *k).unwrap_or_else(|| panic!("no outgroup {k} in the models"))).collect()
}

/// The paper of a source in a model.
#[derive(Clone, Debug, Serialize)]
pub struct SourcePaper {
    pub key: String,
    /// Model it is a source of.
    pub model: String,
    pub paper: String,
    pub doi: String,
}

/// The world model of ancient sources, as one more model of the report.
#[derive(Clone, Debug, Serialize)]
pub struct WorldModel {
    /// The fit in the same shape as the published models (`id` is `world`, `paper` the
    /// method; each source cites its own paper in `papers`).
    #[serde(flatten)]
    pub model: ModelFit,
    /// Keys of every source of the bag present in the installed AADR, and of those rotated.
    pub pool: Vec<String>,
    pub candidates: Vec<String>,
    /// Sources of the bag missing from the installed AADR.
    pub missing: Vec<String>,
    /// The fixed outgroups (AADR labels, one per group), on the right of every model.
    pub fixed: Vec<String>,
    /// Round of the rotation that gave the result: 1 = the deep sources, 2 = the whole bag
    /// (the Iron Age and Roman sources of `late` were needed).
    pub stage: u8,
    pub late: Vec<String>,
    /// Models tried (in both rounds), and of them those of the size kept that fit.
    pub tried: u32,
    pub fitting: u32,
    pub alternatives: Vec<PeopleAlt>,
    /// Paper of every source of the bag: one entry per model it is a source of, or per paper
    /// for the sources added by the program (`model` is then `world`).
    pub papers: Vec<SourcePaper>,
}

/// One group that takes part: key, counts and people.
struct Item<'a> {
    key: &'static str,
    labels: &'static [&'static str],
    pop: &'a Pop,
    who: &'a [u32],
}

fn items<'a>(groups: impl Iterator<Item = &'static Group>, model_group: &ModelGroup<'a>) -> Vec<Item<'a>> {
    groups
        .filter_map(|g| {
            let (pop, who) = model_group(g.labels)?;
            (!who.is_empty()).then_some(Item { key: g.key, labels: g.labels, pop, who })
        })
        .collect()
}

/// Threads of one rotation.
pub(crate) fn threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 4)
}

/// How the candidates were preselected: for every group of the pool, its f3 with you (against
/// Mbuti) and its share in the regression.
pub struct Selection {
    pub chosen: Vec<usize>,
    pub f3: Vec<f64>,
    pub share: Vec<f64>,
    /// Positions the scores come from.
    pub snps: usize,
}

/// Preselect up to `k` candidates of `pool` (see the module comment). `chosen` is in the
/// order of the pool.
pub fn select(calls: &Calls, block: &[u32], pool: &[&Pop], mbuti: &Pop, k: usize) -> Selection {
    let p = pool.len();
    let groups: Vec<&Pop> = pool.iter().copied().chain(std::iter::once(mbuti)).collect();
    let gram = Gram::new(calls, block, &groups);
    if gram.snps < 1000 {
        return Selection { chosen: (0..p.min(k)).collect(), f3: vec![0.0; p], share: vec![0.0; p], snps: gram.snps };
    }
    let n = gram.n;
    let nn = gram.snps as f64;
    let g: Vec<f64> = gram.totals().iter().map(|x| x / nn).collect();
    let at = |a: usize, b: usize| g[a * n + b];
    let m = p + 1;
    let f3: Vec<f64> = (0..p).map(|i| at(0, i + 1) - at(0, m) - at(i + 1, m) + at(m, m)).collect();
    // Non-negative least squares of your frequencies on the pool with a soft sum-to-one term,
    // by coordinate descent: minimise w'Qw - 2c'w with Q = (G - bias) + λ and c = G(you, ·) + λ.
    let mut q = vec![0f64; p * p];
    for i in 0..p {
        for j in 0..p {
            q[i * p + j] = at(i + 1, j + 1) + SUM_WEIGHT;
        }
        // Unbiased squares: the sampling variance of a group's frequency estimate is taken out
        // of its diagonal, kept positive.
        q[i * p + i] = (at(i + 1, i + 1) - gram.bias[i + 1] / nn).max(0.25 * at(i + 1, i + 1)) + SUM_WEIGHT;
    }
    let c: Vec<f64> = (0..p).map(|i| at(0, i + 1) + SUM_WEIGHT).collect();
    let mut w = vec![0f64; p];
    for _ in 0..3000 {
        let mut change = 0f64;
        for i in 0..p {
            let rest: f64 = (0..p).filter(|&j| j != i).map(|j| q[i * p + j] * w[j]).sum();
            let next = ((c[i] - rest) / q[i * p + i]).max(0.0);
            change = change.max((next - w[i]).abs());
            w[i] = next;
        }
        if change < 1e-9 {
            break;
        }
    }
    let total: f64 = w.iter().sum();
    let share: Vec<f64> = if total > 0.0 { w.iter().map(|x| x / total).collect() } else { vec![0.0; p] };
    // The regression first (largest share first), then the highest f3.
    let mut order: Vec<usize> = (0..p).filter(|&i| share[i] >= SUPPORT).collect();
    order.sort_by(|&a, &b| share[b].total_cmp(&share[a]));
    let mut by_f3: Vec<usize> = (0..p).filter(|i| !order.contains(i)).collect();
    by_f3.sort_by(|&a, &b| f3[b].total_cmp(&f3[a]));
    order.extend(by_f3);
    order.truncate(k);
    order.sort_unstable();
    Selection { chosen: order, f3, share, snps: gram.snps }
}

/// The result of rotating some candidates against the fixed outgroups.
struct Rotation {
    gram: Gram,
    search: Search,
}

/// Rotate `cands` (counts) against the fixed outgroups `fixed` (the base one first).
fn rotate(calls: &Calls, block: &[u32], cands: &[&Pop], fixed: &[&Pop], threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<Rotation> {
    let groups: Vec<&Pop> = cands.iter().chain(fixed).copied().collect();
    let gram = Gram::new(calls, block, &groups);
    let base: Vec<usize> = (cands.len()..groups.len()).collect();
    let search = Search::run(&gram, cands.len(), &base, threads, cancelled)?;
    Some(Rotation { gram, search })
}

fn blocks_of(calls: &Calls) -> Vec<u32> {
    calls.list.iter().map(|c| c.snp / crate::QP_BLOCK).collect()
}

/// One round of the world model: the candidates preselected (indices into the pool) and their
/// rotation.
struct Stage {
    cands: Vec<usize>,
    rot: Rotation,
}

/// Preselect among the sources `idx` of the pool and rotate the candidates against the fixed
/// outgroups. `None` when cancelled.
fn run_stage(calls: &Calls, block: &[u32], pool: &[Item], idx: &[usize], fixed: &[Item], cancelled: &(dyn Fn() -> bool + Sync)) -> Option<Stage> {
    let pops: Vec<&Pop> = idx.iter().map(|&i| pool[i].pop).collect();
    let sel = select(calls, block, &pops, fixed[0].pop, CANDIDATES);
    let cands: Vec<usize> = sel.chosen.iter().map(|&k| idx[k]).collect();
    let cand_pops: Vec<&Pop> = cands.iter().map(|&i| pool[i].pop).collect();
    let fixed_pops: Vec<&Pop> = fixed.iter().map(|i| i.pop).collect();
    let rot = rotate(calls, block, &cand_pops, &fixed_pops, threads(), cancelled)?;
    Some(Stage { cands, rot })
}

/// Fit the world model of ancient sources. `model_group` gives the counts of the groups of the
/// models. `None` when cancelled.
pub fn fit_sources(aadr: &Aadr, calls: &Calls, model_group: &ModelGroup<'_>, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<WorldModel> {
    let bag = bag();
    let all_keys: Vec<String> = bag.iter().map(|b| b.group.key.to_string()).collect();
    let pool = items(bag.iter().map(|b| b.group), model_group);
    let fixed = items(fixed_groups().into_iter(), model_group);
    let mut papers = Vec::new();
    for b in &bag {
        for m in &b.models {
            papers.push(SourcePaper { key: b.group.key.into(), model: m.id.into(), paper: m.paper.into(), doi: m.doi.into() });
        }
        if let Some(e) = b.extra {
            for (paper, doi) in e.papers {
                papers.push(SourcePaper { key: b.group.key.into(), model: WORLD_ID.into(), paper: paper.to_string(), doi: doi.to_string() });
            }
        }
    }
    let mut out = WorldModel {
        model: ModelFit {
            id: WORLD_ID.into(),
            regions: Vec::new(),
            paper: METHOD_PAPER.into(),
            doi: METHOD_DOI.into(),
            parts: Vec::new(),
            sources: pool.iter().map(|i| source_group(aadr, i.key, i.labels, i.who)).collect::<Vec<SourceGroup>>(),
            right: fixed.iter().map(|i| source_group(aadr, i.key, i.labels, i.who).groups.join(" + ")).collect(),
            snps: 0,
            snps_imputed: 0,
            blocks: 0,
            chisq: None,
            dof: 0,
            p_value: None,
            reliability: Reliability::Poor,
            reasons: Vec::new(),
            doubtful: Vec::new(),
            proposable: None,
        },
        pool: pool.iter().map(|i| i.key.to_string()).collect(),
        candidates: Vec::new(),
        missing: all_keys.iter().filter(|k| !pool.iter().any(|i| i.key == k.as_str())).cloned().collect(),
        fixed: fixed.iter().map(|i| source_group(aadr, i.key, i.labels, i.who).groups.join(" + ")).collect(),
        stage: 1,
        late: Vec::new(),
        tried: 0,
        fitting: 0,
        alternatives: Vec::new(),
        papers,
    };
    // Mbuti is the base outgroup: without it nothing can be fitted.
    if pool.len() < 3 || fixed.len() < 4 || fixed[0].key != FIXED[0] {
        out.model.reasons.push("missing_sources".into());
        return Some(out);
    }
    let block = blocks_of(calls);
    let all: Vec<usize> = (0..pool.len()).collect();
    let early: Vec<usize> = all.iter().copied().filter(|&i| !is_late(pool[i].key)).collect();
    // Round 1: the bag without the Iron Age and Roman sources; round 2 only if nothing fits.
    let mut stage = 1u8;
    let mut st = run_stage(calls, &block, &pool, if early.len() >= 3 { &early } else { &all }, &fixed, cancelled)?;
    let mut tried = st.rot.search.tried;
    let fits = |st: &Stage| {
        let p = st.rot.search.pick();
        p.chosen.is_some() && !matches!(p.kind, Kind::Nearest)
    };
    if early.len() >= 3 && early.len() < all.len() && !fits(&st) {
        stage = 2;
        st = run_stage(calls, &block, &pool, &all, &fixed, cancelled)?;
        tried += st.rot.search.tried;
    }
    out.stage = stage;
    out.late = pool.iter().filter(|i| is_late(i.key)).map(|i| i.key.to_string()).collect();
    let cands: Vec<&Item> = st.cands.iter().map(|&i| &pool[i]).collect();
    out.candidates = cands.iter().map(|i| i.key.to_string()).collect();
    let rot = st.rot;
    let keys: Vec<&str> = cands.iter().map(|i| i.key).collect();
    out.tried = tried;
    let pick = rot.search.pick();
    out.fitting = pick.fitting;
    out.alternatives = pick.others.iter().take(5).map(|t| PeopleAlt { parts: t.parts(&keys), p_value: t.fit.p }).collect();
    out.model.snps = rot.gram.snps as u32;
    out.model.snps_imputed = rot.gram.imputed as u32;
    let Some(t) = pick.chosen else {
        out.model.reasons.push(if rot.search.all.is_empty() { "too_few_snps" } else { "no_model_fits" }.into());
        return Some(out);
    };
    let (reliability, mut reasons) = judge_model(rot.gram.snps as u32, rot.gram.imputed as u32, &t.fit.se, t.fit.p, false);
    match pick.kind {
        Kind::Nearest => reasons.insert(0, "no_model_fits".into()),
        Kind::Simple => reasons.insert(0, "no_mixture_fits".into()),
        Kind::Mixture => {}
    }
    if !matches!(pick.kind, Kind::Nearest) && !out.alternatives.is_empty() {
        reasons.push("other_models_fit".into());
    }
    out.model.parts = t
        .parts(&keys)
        .into_iter()
        .map(|p| Component { key: p.key, share: p.share, se: p.se, dropped: false })
        .collect();
    // The outgroups of the model kept: the fixed ones and the candidates left out of it.
    out.model.right = fixed
        .iter()
        .map(|i| (i.key, i.labels, i.who))
        .chain((0..cands.len()).filter(|j| !t.src.contains(j)).map(|j| (cands[j].key, cands[j].labels, cands[j].who)))
        .map(|(k, l, w)| source_group(aadr, k, l, w).groups.join(" + "))
        .filter(|s| !s.is_empty())
        .collect();
    out.model.blocks = t.fit.blocks as u32;
    out.model.chisq = Some(t.fit.chisq);
    out.model.dof = t.fit.dof as u32;
    out.model.p_value = Some(t.fit.p);
    out.model.reliability = reliability;
    out.model.reasons = reasons;
    // Informative only (the level comes from the fit): sources the models mark "Con dudas".
    out.model.doubtful = models::DOUBTFUL.iter().filter(|(_, k)| out.model.parts.iter().any(|p| p.key == *k && p.share > 0.01)).map(|(_, k)| k.to_string()).collect();
    Some(out)
}

/// Fit the world mixture of the peoples of history: every people with enough people at once.
/// `found`, `of`, `era` and `threads` as in `peoples::fit_all` (in the mixtures of one era,
/// the peoples of that era; decided by the author, 26-nov). `None` when cancelled.
pub fn fit_peoples(
    aadr: &Aadr,
    calls: &Calls,
    found: &[Found],
    of: &[Option<&Pop>],
    model_group: &ModelGroup<'_>,
    era: bool,
    threads: usize,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<PeopleFit> {
    let fixed = items(fixed_groups().into_iter(), model_group);
    let pool: Vec<(&'static str, &Pop)> = found.iter().zip(of).filter_map(|(f, p)| p.map(|p| (f.def.key, p))).collect();
    let mut out = PeopleFit {
        id: WORLD_ID.into(),
        regions: Vec::new(),
        model: WORLD_ID.into(),
        paper: METHOD_PAPER.into(),
        doi: METHOD_DOI.into(),
        candidates: Vec::new(),
        missing: found.iter().zip(of).filter(|(f, p)| p.is_none() && (!era || f.info.people > 0)).map(|(f, _)| f.def.key.to_string()).collect(),
        pool: pool.iter().map(|p| p.0.to_string()).collect(),
        right: fixed.iter().map(|i| source_group(aadr, i.key, i.labels, i.who).groups.join(" + ")).collect(),
        parts: Vec::new(),
        alternatives: Vec::new(),
        tried: 0,
        fitting: 0,
        snps: 0,
        snps_imputed: 0,
        blocks: 0,
        chisq: None,
        dof: 0,
        p_value: None,
        reliability: Reliability::Poor,
        reasons: Vec::new(),
    };
    // An era may have only one or two peoples.
    let least = if era { 1 } else { 3 };
    if pool.len() < least || fixed.len() < 4 || fixed[0].key != FIXED[0] {
        out.reasons.push("missing_sources".into());
        return Some(out);
    }
    let block = blocks_of(calls);
    let pool_pops: Vec<&Pop> = pool.iter().map(|p| p.1).collect();
    let sel = select(calls, &block, &pool_pops, fixed[0].pop, CANDIDATES);
    let cands: Vec<(&'static str, &Pop)> = sel.chosen.iter().map(|&i| pool[i]).collect();
    out.candidates = cands.iter().map(|c| c.0.to_string()).collect();
    let fixed_pops: Vec<&Pop> = fixed.iter().map(|i| i.pop).collect();
    let cand_pops: Vec<&Pop> = cands.iter().map(|c| c.1).collect();
    let rot = rotate(calls, &block, &cand_pops, &fixed_pops, threads, cancelled)?;
    let keys: Vec<&str> = cands.iter().map(|c| c.0).collect();
    out.tried = rot.search.tried;
    let pick = rot.search.pick();
    out.fitting = pick.fitting;
    out.alternatives = pick.others.iter().take(5).map(|t| PeopleAlt { parts: t.parts(&keys), p_value: t.fit.p }).collect();
    out.snps = rot.gram.snps as u32;
    out.snps_imputed = rot.gram.imputed as u32;
    let Some(t) = pick.chosen else {
        out.reasons.push(if rot.search.all.is_empty() { "too_few_snps" } else { "no_model_fits" }.into());
        return Some(out);
    };
    let (reliability, mut reasons) = judge_model(rot.gram.snps as u32, rot.gram.imputed as u32, &t.fit.se, t.fit.p, false);
    match pick.kind {
        Kind::Nearest => reasons.insert(0, "no_model_fits".into()),
        Kind::Simple => reasons.insert(0, "no_mixture_fits".into()),
        Kind::Mixture => {}
    }
    if !matches!(pick.kind, Kind::Nearest) && !out.alternatives.is_empty() {
        reasons.push("other_models_fit".into());
    }
    out.parts = t.parts(&keys);
    out.blocks = t.fit.blocks as u32;
    out.chisq = Some(t.fit.chisq);
    out.dof = t.fit.dof as u32;
    out.p_value = Some(t.fit.p);
    out.reliability = reliability;
    out.reasons = reasons;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peoples;
    use crate::calls::Call;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        fn drift(&mut self, x: f64, d: f64) -> f64 {
            let z = (self.next() + self.next() + self.next() - 1.5) * 2.0;
            (x + z * d * (x * (1.0 - x)).sqrt()).clamp(0.01, 0.99)
        }
    }

    /// Five deep lineages with four groups each (20 in the pool), six outgroups (one at the
    /// root and one per lineage but the last), and a person who is 50 % of the first group of
    /// lineage 1, 30 % of the third of lineage 3 and 20 % of the second of lineage 4.
    fn simulate(seed: u64) -> (Calls, Vec<u32>, Vec<Pop>, Vec<Pop>, [usize; 3]) {
        let n = 60_000;
        let mut r = Lcg(seed);
        let mut calls = Calls::default();
        let mut pool = vec![Pop::new(n); 20];
        let mut fixed = vec![Pop::new(n); 6];
        let truth = [(1usize, 0usize, 0.5), (3, 2, 0.3), (4, 1, 0.2)];
        for s in 0..n {
            let root = 0.05 + 0.9 * r.next();
            let lin: Vec<f64> = (0..5).map(|_| r.drift(root, 0.3)).collect();
            let grp: Vec<f64> = (0..20).map(|i| r.drift(lin[i / 4], 0.1)).collect();
            let you: f64 = truth.iter().map(|&(l, g, w)| w * grp[l * 4 + g]).sum();
            let you = r.drift(you, 0.02);
            calls.list.push(Call { snp: (s * 6) as u32, copies: (r.next() < you) as u8 + (r.next() < you) as u8, imputed: false });
            for (i, p) in pool.iter_mut().enumerate() {
                let f = r.drift(grp[i], 0.03);
                for _ in 0..12 {
                    p.copies[s] += (r.next() < f) as u8;
                }
                p.alleles[s] = 12;
            }
            let outs = [r.drift(root, 0.6), r.drift(lin[0], 0.15), r.drift(lin[1], 0.15), r.drift(lin[2], 0.15), r.drift(lin[3], 0.15), r.drift(root, 0.4)];
            for (o, f) in fixed.iter_mut().zip(outs) {
                for _ in 0..20 {
                    o.copies[s] += (r.next() < f) as u8;
                }
                o.alleles[s] = 20;
            }
        }
        let block: Vec<u32> = calls.list.iter().map(|c| c.snp / crate::QP_BLOCK).collect();
        (calls, block, pool, fixed, [4, 3 * 4 + 2, 4 * 4 + 1])
    }

    /// The preselection keeps the lineages you descend from (also the smallest share, which no
    /// ranking by similarity alone would put first), and the rotation finds them.
    #[test]
    fn preselection_and_rotation_find_a_three_way_mixture() {
        let (calls, block, pool, fixed, truth) = simulate(5);
        let pops: Vec<&Pop> = pool.iter().collect();
        let sel = select(&calls, &block, &pops, &fixed[0], 8);
        assert_eq!(sel.chosen.len(), 8);
        // (A sibling of the same lineage may stand in for the group itself.)
        for t in truth {
            assert!(sel.chosen.iter().any(|c| c / 4 == t / 4), "{t} not kept: {:?} shares {:?}", sel.chosen, sel.share);
        }
        let cands: Vec<&Pop> = sel.chosen.iter().map(|&i| &pool[i]).collect();
        let fixed_pops: Vec<&Pop> = fixed.iter().collect();
        let rot = rotate(&calls, &block, &cands, &fixed_pops, threads(), &|| false).unwrap();
        let keys: Vec<String> = sel.chosen.iter().map(|i| format!("g{i}")).collect();
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let pick = rot.search.pick();
        let t = pick.chosen.expect("a model");
        assert!(matches!(pick.kind, Kind::Mixture), "{} models, {:?}", rot.search.all.len(), t.parts(&keys).iter().map(|p| (p.key.clone(), p.share)).collect::<Vec<_>>());
        let parts = t.parts(&keys);
        assert!(t.fit.p >= peoples::FITS, "p = {}", t.fit.p);
        assert!(parts.iter().all(|p| p.share >= peoples::MIN_SHARE));
        // The simplest mixture that fits is the true one (a lineage's own group may stand in
        // for its sibling, so compare lineages).
        let lineages: Vec<usize> = parts.iter().map(|p| p.key[1..].parse::<usize>().unwrap() / 4).collect();
        assert_eq!(parts.len(), 3, "{parts:?}");
        for l in [1, 3, 4] {
            assert!(lineages.contains(&l), "{parts:?}");
        }
        assert_eq!(rot.search.tried as usize, 8 + 28 + 56);
    }

    #[test]
    fn the_bag_and_the_outgroups_are_well_formed() {
        let bag = bag();
        // The distinct sources of the eleven models without CEU, and the extras.
        assert_eq!(bag.len(), 25 + EXTRA.len(), "{:?}", bag.iter().map(|b| b.group.key).collect::<Vec<_>>());
        assert!(bag.iter().all(|b| !EXCLUDED.contains(&b.group.key)));
        // The Iron Age and Roman sources of southern Europe are for the second round only.
        let late: Vec<&str> = bag.iter().filter(|b| is_late(b.group.key)).map(|b| b.group.key).collect();
        assert_eq!(late, ["iberia_iron_age", "iberia_roman", "rome_imperial", "rome_east_mediterranean"]);
        // An extra is no source or outgroup of any model, and no other extra has its labels.
        for e in EXTRA {
            assert!(!e.papers.is_empty());
            for m in models::MODELS {
                for g in m.sources.iter().chain(m.right) {
                    assert!(e.group.labels.iter().all(|l| !g.labels.contains(l)), "{} is also in {}", e.group.key, m.id);
                }
            }
        }
        let mut labels = std::collections::HashSet::new();
        for b in &bag {
            assert!(labels.insert(b.group.labels), "{} twice", b.group.key);
        }
        // Several models share a source.
        assert!(bag.iter().any(|b| b.models.len() > 1));
        let fixed = fixed_groups();
        assert_eq!(fixed[0].key, "mbuti");
        // No outgroup is a source of the bag (under any of its labels).
        for f in &fixed {
            for b in &bag {
                assert!(f.labels.iter().all(|l| !b.group.labels.contains(l)), "{} is also a source ({})", f.key, b.group.key);
            }
        }
        // Nor a candidate people.
        for p in peoples::PEOPLES {
            for f in &fixed {
                assert!(p.labels.iter().chain(p.later).all(|l| !f.labels.contains(l)), "{} is an outgroup", p.key);
            }
        }
    }
}
