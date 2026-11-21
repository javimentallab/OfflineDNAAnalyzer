//! The published models of present-day people as mixtures of ancient populations, one per
//! part of the world, each with the paper it comes from. Every model is fitted for everyone
//! (see `qpadm`); the interface shows the one of your reference region and lets you see the
//! others.
//!
//! Sources and outgroups ("right" populations) are AADR labels of release v66: the groups
//! of the papers under their current names (the AADR renames groups between releases).
//! Several labels in one group are pooled; a label starting with `@` is one person (AADR
//! "Individual ID"), as when a paper uses a single genome. A source the installed AADR does
//! not have makes the model unavailable (it is listed as such, not fitted with another
//! source); a missing outgroup is left out.
//!
//! Where the 1240K release lacks a group of the paper the nearest available one is used and
//! the interface says so (`ancient.model_note.<id>`): the Onge (Andamanese) are only in the
//! "Human Origins" release, so the Great Andamanese genome of about 100 years ago
//! (Moreno-Mayar et al. 2018) stands in for them; the Mursi outgroup of the Americas model is
//! missing and left out.
//!
//! Regions without a defensible published model (no qpAdm model of present-day people with
//! ancient sources in a peer-reviewed paper): North Africa, West and Central Africa, the
//! Caucasus, Iran and Central Asia. They only get the ancient people most like you.

/// A group of the model: a key for the interface texts (`ancient.component.<key>`) and the
/// AADR labels pooled in it.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub key: &'static str,
    pub labels: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct ModelDef {
    pub id: &'static str,
    /// World regions (`dna_core::world`) whose people this model is meant for.
    pub regions: &'static [&'static str],
    /// The paper, short ("Haak et al. 2015, Nature 522:207–211"), and its DOI.
    pub paper: &'static str,
    pub doi: &'static str,
    pub sources: &'static [Group],
    /// Outgroups; the first is the base one (the fit does not depend on which).
    pub right: &'static [Group],
}

const fn g(key: &'static str, labels: &'static [&'static str]) -> Group {
    Group { key, labels }
}

// Groups used by several models (as sources or outgroups).
const MBUTI: Group = g("mbuti", &["Mbuti"]);
const YORUBA: Group = g("yoruba", &["Yoruba"]);
const UST_ISHIM: Group = g("ust_ishim", &["Russia_UstIshim_IUP"]);
const KOSTENKI: Group = g("kostenki", &["Russia_Kostenki_UP"]);
const SUNGHIR: Group = g("sunghir", &["Russia_Sunghir_UP"]);
const MA1: Group = g("ma1", &["Russia_Malta_UP"]);
const YANA: Group = g("yana", &["Russia_YanaRiver_UP"]);
const TIANYUAN: Group = g("tianyuan", &["China_TianyuanCave_UP"]);
const HAN: Group = g("han", &["Han"]);
const DAI: Group = g("dai", &["Dai"]);
const AMI: Group = g("ami", &["Ami"]);
const PAPUAN: Group = g("papuan", &["Papuan"]);
const KARITIANA: Group = g("karitiana", &["Karitiana"]);
const MIXE: Group = g("mixe", &["Mixe"]);
const CHUKCHI: Group = g("chukchi", &["Chukchi"]);
const YAKUT: Group = g("yakut", &["Yakut"]);
const ULCHI: Group = g("ulchi", &["Ulchi"]);
const JU_HOAN: Group = g("ju_hoan", &["Ju_hoan_North"]);
/// The Great Andamanese genome of about 100 years ago, for the Andamanese (Onge) of the
/// papers, absent from the 1240K release.
const ANDAMANESE: Group = g("aasi", &["@Andaman"]);
const NATUFIAN: Group = g("natufian", &["Israel_Natufian"]);
const LEVANT_N: Group = g("levant_n", &["Jordan_PPNB", "Israel_PPNB_LN", "Jordan_PPNB_LN"]);
const IRAN_N: Group = g("iran_n", &["Iran_GanjDareh_N"]);
const CHG: Group = g("chg", &["Georgia_KotiasKlde_Mesolithic", "Georgia_Satsurblia_LateUP"]);
const MOTA: Group = g("mota", &["@mota"]);
const EHG: Group = g("ehg", &["Russia_Karelia_Mesolithic", "Russia_Karelia_Mesolithic_HG", "Russia_Sidelkino2_Mesolithic-Dup"]);
const ANATOLIA_N: Group = g("anatolia_n", &["Turkey_N"]);
const LOSCHBOUR: Group = g("loschbour", &["Luxembourg_Loschbour_Mesolithic"]);
/// Western hunter-gatherers: Mesolithic and late Upper Palaeolithic people of western and
/// central Europe (Loschbour, La Braña, Bichon, Villabruna…).
const WHG: Group = g(
    "whg",
    &[
        "Luxembourg_Loschbour_Mesolithic",
        "Spain_Mesolithic",
        "France_Mesolithic",
        "Belgium_Mesolithic",
        "England_Mesolithic",
        "Switzerland_Epipaleolithic",
        "Italy_Veneto_Epigravettian",
        "Germany_FalkensteinHohle_Mesolithic",
        "Germany_BadDurrenberg_Mesolithic",
        "Germany_Ofnet_Mesolithic",
        "Germany_Bottendorf_Mesolithic",
    ],
);
/// Liangdao 2: an early Neolithic woman from Liang Island, off the coast of Fujian (about
/// 7,600 years ago), the southern East Asian source of Yang et al. 2020 and Wang et al. 2021.
const LIANGDAO: Group = g("liangdao", &["@LD2"]);
const KOLYMA: Group = g("kolyma", &["@Kolyma1"]);

pub const MODELS: &[ModelDef] = &[
    // Europe: western hunter-gatherers, early farmers from Anatolia (as in Mathieson et al.
    // 2015, Nature 528:499) and Yamnaya herders of the steppe. The paper fits the shares with
    // 15 present-day outgroups from outside Europe ("World Foci 15", Supplementary Information
    // 9), which for a single genome leave margins of error of 10 to 16 points; these are the
    // ancient outgroups usual in the qpAdm studies of Europe (Ust'-Ishim, MA1, Caucasus and
    // eastern European hunter-gatherers, El Mirón, Vestonice 16, Natufians and Pre-Pottery
    // Neolithic Levant), which bring them down to 2-3 points.
    ModelDef {
        id: "europe",
        regions: &["british_isles", "west_central_europe", "north_europe", "balkans", "east_europe"],
        paper: "Haak et al. 2015, Nature 522:207–211",
        doi: "10.1038/nature14317",
        sources: &[WHG, ANATOLIA_N, g("steppe", &["Russia_Samara_EBA_Yamnaya"])],
        right: &[MBUTI, UST_ISHIM, CHG, EHG, g("el_miron", &["@ElMiron"]), g("vestonice16", &["@Vestonice16"]), MA1, NATUFIAN, LEVANT_N],
    },
    // Southern Europe and the western Mediterranean: the three sources of the European model
    // and a fourth, North Africa. In Olalde et al. 2019 (Science 363:1230–1234) the ancestry
    // that reached Iberia from North Africa, from the Copper Age and widely from Roman times,
    // is modelled as Late Pleistocene North Africans (the Iberomaurusian people of Taforalt,
    // Morocco: van de Loosdrecht et al. 2018, Science 360:548) mixed with early Neolithic
    // Europeans, and present-day Iberians carry 0 to 11 % of it. The paper fits its individuals
    // and sites, not a single model of present-day people with these four groups: this is that
    // reading applied to everybody with the same outgroups as the model of Europe. It is the
    // model of the regions whose people most often carry that ancestry (Iberia, Italy), and the
    // page also proposes it where the model of Europe does not fit.
    ModelDef {
        id: "europe_north_africa",
        regions: &["iberia", "italy"],
        paper: "Olalde et al. 2019, Science 363:1230–1234",
        doi: "10.1126/science.aav4040",
        sources: &[WHG, ANATOLIA_N, g("steppe", &["Russia_Samara_EBA_Yamnaya"]), g("north_africa", &["Morocco_Iberomaurusian"])],
        right: &[MBUTI, UST_ISHIM, CHG, EHG, g("el_miron", &["@ElMiron"]), g("vestonice16", &["@Vestonice16"]), MA1, NATUFIAN, LEVANT_N],
    },
    // South Asia: Andamanese hunter-gatherers for the ancient South Asian hunter-gatherers
    // (AASI), the least AASI-admixed individual of the Indus Periphery Cline (I8726, Shahr-i
    // Sokhta) and the Middle-Late Bronze Age herders of the central steppe (Table S5 and the
    // "Right South Asia" outgroups of the paper's supplement).
    ModelDef {
        id: "south_asia",
        regions: &["south_asia"],
        paper: "Narasimhan et al. 2019, Science 365:eaat7487",
        doi: "10.1126/science.aat7487",
        sources: &[
            ANDAMANESE,
            g("indus_periphery", &["@I8726"]),
            g(
                "steppe_mlba",
                &["Russia_KrasnoyarskKrai_MLBA", "Russia_KrasnoyarskKrai_MLBA_Andronovo", "Kazakhstan_MLBA", "Kazakhstan_MLBA_Fedorovo", "Kazakhstan_MLBA1-1"],
            ),
        ],
        right: &[
            MOTA,
            WHG,
            EHG,
            IRAN_N,
            ANATOLIA_N,
            g("wshg", &["Russia_Tyumen_EN_Mesolithic", "Russia_Tyumen_N_HG"]),
            g("eshg", &["Russia_Irkutsk_EN"]),
            DAI,
        ],
    },
    // East Asia: Late Neolithic farmers of the upper Yellow River (Lajia, Jinchankou) and the
    // southern coastal hunter-gatherer of Liangdao (Online Table 22 of the paper).
    ModelDef {
        id: "east_asia",
        regions: &["east_asia"],
        paper: "Wang et al. 2021, Nature 591:413–419",
        doi: "10.1038/s41586-021-03336-2",
        sources: &[g("yellow_river", &["China_Qinghai_Lajiasite_LN", "China_Qinghai_Jinchankousite_LN"]), LIANGDAO],
        right: &[
            MBUTI,
            MA1,
            LOSCHBOUR,
            TIANYUAN,
            PAPUAN,
            ANDAMANESE,
            g("amur_en", &["China_AmurRiverBasin_N"]),
            g("qihe", &["China_Fujian_Qihedong_EN"]),
            g("mongolia_n", &["Mongolia_N"]),
        ],
    },
    // Mainland Southeast Asia: early Neolithic northern East Asians (Boshan, Shandong), the
    // southern coastal East Asian of Liangdao and the Hòabìnhian hunter-gatherers of Laos and
    // Malaysia (Table S6 and outgroups on p. S13 of the supplement).
    ModelDef {
        id: "southeast_asia",
        regions: &["southeast_asia"],
        paper: "Yang et al. 2020, Science 369:282–288",
        doi: "10.1126/science.aba0909",
        sources: &[g("boshan", &["China_Shandong_BoshanMountain_EN"]), LIANGDAO, g("hoabinhian", &["Laos_Hoabinhian", "Malaysia_Hoabinhian"])],
        right: &[
            MOTA,
            UST_ISHIM,
            KOSTENKI,
            IRAN_N,
            YANA,
            EHG,
            g("okunevo", &["Russia_BA_Okunevo"]),
            g("indus_periphery_pool", &["Turkmenistan_BA2-2", "Iran_ShahriSokhta_BA2-2"]),
            PAPUAN,
            ANDAMANESE,
            g("usr1", &["USA_AncientBeringian"]),
            TIANYUAN,
            KOLYMA,
            g("ikawazu", &["Japan_Ikawazu_Jomon"]),
            g("qihe", &["China_Fujian_Qihedong_EN"]),
            g("bianbian", &["China_Shandong_Bianbian_EN"]),
        ],
    },
    // Middle East: Neolithic Levant, Neolithic Iran (Ganj Dareh), eastern European
    // hunter-gatherers and an East African of 4,500 years ago (Mota; Table 1 of the paper).
    ModelDef {
        id: "near_east",
        regions: &["near_east"],
        paper: "Almarri et al. 2021, Cell 184:4612–4625",
        doi: "10.1016/j.cell.2021.07.013",
        sources: &[LEVANT_N, IRAN_N, EHG, MOTA],
        right: &[MBUTI, UST_ISHIM, KOSTENKI, WHG, CHG, NATUFIAN, PAPUAN],
    },
    // East Africa: the Mota forager of 4,500 years ago and Neolithic Levantine farmers
    // (Supplementary Information 8 of the paper).
    ModelDef {
        id: "east_africa",
        regions: &["east_africa"],
        paper: "Lazaridis et al. 2016, Nature 536:419–424",
        doi: "10.1038/nature19310",
        sources: &[MOTA, LEVANT_N],
        right: &[
            UST_ISHIM,
            KOSTENKI,
            MA1,
            HAN,
            PAPUAN,
            ANDAMANESE,
            CHUKCHI,
            KARITIANA,
            EHG,
            NATUFIAN,
            g("switzerland_hg", &["Switzerland_Epipaleolithic"]),
            LOSCHBOUR,
        ],
    },
    // Southern Africa: southern African foragers of about 2,000 years ago, West African-related
    // ancestry (Mende, present-day, as in the paper) and the eastern African pastoralist of
    // Luxmanda, Tanzania (3,100 years ago; Table S3 and STAR Methods of the paper).
    ModelDef {
        id: "southern_africa",
        regions: &["southern_africa"],
        paper: "Skoglund et al. 2017, Cell 171:59–71",
        doi: "10.1016/j.cell.2017.08.049",
        sources: &[
            g("south_africa_forager", &["SouthAfrica_2000BP", "SouthAfrica_1900BP", "SouthAfrica_2200BP"]),
            g("mende", &["Mende"]),
            g("luxmanda", &["Tanzania_3000BP"]),
        ],
        right: &[
            MBUTI,
            g("dinka", &["Dinka"]),
            MOTA,
            LEVANT_N,
            ANATOLIA_N,
            IRAN_N,
            g("denisova", &["Russia_Denisova"]),
            LOSCHBOUR,
            UST_ISHIM,
            g("georgian", &["Georgian"]),
            g("iranian", &["Iranian"]),
            g("greek", &["Greek", "Greek_1", "Greek_Crete"]),
            g("punjabi", &["Punjabi"]),
            g("orcadian", &["Orcadian"]),
            AMI,
            MIXE,
        ],
    },
    // The Americas: Indigenous people of the Caribbean Ceramic Age (about 1,700 to 400 years
    // ago) and the present-day European (CEU) and West African (YRI) sources of 1000 Genomes,
    // as in the paper (Extended Data Table 3).
    ModelDef {
        id: "americas",
        regions: &["north_america", "central_south_america"],
        paper: "Fernandes et al. 2021, Nature 590:103–110",
        doi: "10.1038/s41586-020-03053-2",
        sources: &[
            g(
                "caribbean_ceramic",
                &[
                    "Bahamas_Abaco_Ceramic",
                    "Bahamas_Andros_Ceramic",
                    "Bahamas_Crooked_Ceramic",
                    "Bahamas_Eleuthera_Ceramic",
                    "Bahamas_Long_Ceramic",
                    "Cuba_Ceramic",
                    "DominicanRepublic_Ceramic",
                    "DominicanRepublic_LateCeramic",
                    "DominicanRepublic_Samana_Ceramic",
                    "Haiti_Ceramic",
                    "PuertoRico_Ceramic",
                    "Guadeloupe_Ceramic",
                    "SaintLucia_Ceramic",
                    "Curacao_Ceramic",
                    "Bahamas_Moores_Ceramic",
                    "Bahamas_RaggedIslandRange_Ceramic",
                    "DominicanRepublic_DynastyII_LateCeramic",
                ],
            ),
            g("ceu", &["CEU"]),
            g("yri", &["YRI"]),
        ],
        right: &[MBUTI, KARITIANA, MIXE, YAKUT, ULCHI, PAPUAN],
    },
    // Oceania: First Remote Oceanians (the Ami of Taiwan, as in the paper, whose ancestry the
    // Lapita genomes of Vanuatu and Tonga share) and Papuans (Extended Data Table 4).
    ModelDef {
        id: "oceania",
        regions: &["oceania"],
        paper: "Skoglund et al. 2016, Nature 538:510–513",
        doi: "10.1038/nature19844",
        sources: &[g("first_remote_oceanian", &["Ami"]), g("papuan_src", &["Papuan"])],
        right: &[
            MBUTI,
            g("denisova", &["Russia_Denisova"]),
            g("sardinian", &["Sardinian"]),
            g("english", &["English"]),
            YAKUT,
            CHUKCHI,
            g("mala", &["Mala"]),
            g("japanese", &["Japanese"]),
            JU_HOAN,
            MIXE,
            ANDAMANESE,
            YORUBA,
        ],
    },
    // Siberia and Mongolia: Neolithic people of the Amur and Primorye (Devil's Gate), Early
    // Bronze Age Afanasievo herders of the Altai and the Mesolithic Palaeo-Siberian of the
    // Kolyma (Supplementary Information 6.5 and Table SD5 of the paper).
    ModelDef {
        id: "siberia",
        regions: &["siberia_mongolia"],
        paper: "Sikora et al. 2019, Nature 570:182–188",
        doi: "10.1038/s41586-019-1279-z",
        sources: &[g("devils_gate", &["Russia_PrimorskyKrai_AmurRiver_N"]), g("afanasievo", &["Russia_Altai_Afanasievo"]), KOLYMA],
        right: &[MBUTI, YORUBA, MOTA, ANDAMANESE, PAPUAN, UST_ISHIM, KOSTENKI, SUNGHIR, IRAN_N, YANA, g("usr1", &["USA_AncientBeringian"]), KARITIANA],
    },
];

/// Sources marked "Con dudas" (model, source): when one has a share in a fit, the model is at
/// most Con dudas. The Indigenous Caribbean source is made of the Ceramic Age people of the
/// Antilles and the Bahamas (Fernandes et al. 2021, Nature 590:103; Nägele et al. 2020,
/// Science 369:456), a few dozen genomes, mostly of three islands, that stand for every
/// Indigenous ancestry of the Americas in the model: someone whose Indigenous ancestors were
/// from Mexico or the Andes is only approximately explained by it. The Archaic Age groups of
/// the same papers (Cuba_PreCeramic, DominicanRepublic_PreCeramic) were tried as a separate
/// source and cannot be told apart from the Ceramic Age ones (shares of ± 28 points), so they
/// are not used.
pub const DOUBTFUL: &[(&str, &str)] = &[("americas", "caribbean_ceramic")];

/// Models that only make sense for someone with some of certain sources (model, sources,
/// minimum summed share): the model of the Americas also has European and West African
/// sources, with which anyone of those origins is explained (p of 0.3 to 0.9), so it is only
/// proposed, and only counts as fitting, when the Indigenous share reaches 5 %.
pub const NEEDS: &[(&str, &[&str], f64)] = &[("americas", &["caribbean_ceramic"], 0.05)];

pub fn model(id: &str) -> Option<&'static ModelDef> {
    MODELS.iter().find(|m| m.id == id)
}

/// Whether an AADR record belongs to one of the labels of a group (its group, or the person
/// named with `@`).
pub fn belongs(labels: &[&str], group_id: &str, individual_id: &str) -> bool {
    labels.iter().any(|l| match l.strip_prefix('@') {
        Some(id) => id == individual_id,
        None => *l == group_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_well_formed() {
        let regions: Vec<&str> = dna_core::world::world_regions().iter().map(|r| r.id).collect();
        let mut ids = std::collections::HashSet::new();
        for m in MODELS {
            assert!(ids.insert(m.id), "duplicate model {}", m.id);
            assert!(m.right.len() > m.sources.len() + 1, "{}: too few outgroups", m.id);
            for r in m.regions {
                assert!(regions.contains(r), "{}: unknown region {r}", m.id);
            }
            assert!(m.doi.starts_with("10."));
            // A group is never both a source and an outgroup.
            for s in m.sources {
                for r in m.right {
                    assert!(s.labels.iter().all(|l| !r.labels.contains(l)), "{}: {} is also an outgroup", m.id, s.key);
                }
            }
        }
        // No region has two models.
        for r in &regions {
            assert!(MODELS.iter().filter(|m| m.regions.contains(r)).count() <= 1, "{r}");
        }
    }

    #[test]
    fn people_and_groups() {
        assert!(belongs(&["@LD2"], "Taiwan_EN", "LD2"));
        assert!(!belongs(&["@LD2"], "Taiwan_EN", "LD1"));
        assert!(belongs(&["Turkey_N", "@x"], "Turkey_N", "I0707"));
    }
}
