//! Peoples of history: your genome as a mixture of the peoples of the Iron Age to the Middle
//! Ages (and their equivalents in the rest of the world: the last 3,000 years or so) of your
//! part of the world, such as "40 % Celtiberians, 25 % Romans, 20 % Visigoths, 15 % Vikings".
//!
//! # Method
//!
//! qpAdm in its "rotating" form (Harney et al. 2021, Genetics 217:iyaa045, which studies how
//! qpAdm performs with it): for each part of the world (`AREAS`) a list of candidate peoples; every combination of one to
//! three of them is fitted as your sources, and the candidates left out of a combination join
//! the outgroups, so a model with the wrong peoples is rejected by the right ones. The model
//! kept is always a mixture when one fits (decided by the author, 25-nov: people expect a mix,
//! as in other services): the mixture of the fewest peoples, two or else three, that is not
//! rejected (p ≥ 0.01) and gives each people at least `MIN_SHARE`; among those, the one with
//! the highest p. Only when no mixture fits is a single people shown (saying so), and four
//! peoples are only tried when no model of up to three fits. When none fits, the one that comes
//! closest (highest p with shares between 0 and 1) is shown as Poco fiable, saying so.
//!
//! The fixed outgroups of each part of the world are those of this section's published model
//! for it (`models`, where each list is explained with its paper): in Europe the ancient
//! outgroups usual in the qpAdm studies of Europe (those of the models of Europe and of
//! Olalde et al. 2019), Almarri et al. 2021 for the Middle East, Narasimhan et al. 2019 for
//! South and Central Asia (that paper also covers Central Asia), Sikora et al. 2019 for
//! Siberia and Mongolia, Wang et al. 2021 for East Asia, Yang et al. 2020 for Southeast Asia,
//! Lazaridis et al. 2016 and Skoglund et al. 2017 for eastern and southern Africa, Fernandes
//! et al. 2021 for the Americas and Skoglund et al. 2016 for Oceania. The Caucasus, North
//! Africa and West and Central Africa have no such model: they get no shares (their peoples
//! can still be candidates for their neighbours).
//!
//! All the positions of a part of the world are those read in you and in every one of its
//! groups (the same positions for all its models, as ADMIXTOOLS does with a fixed set of
//! populations), and the f4 statistics of every combination are added up per jackknife block
//! from the products of allele frequencies, computed once.
//!
//! # Peoples
//!
//! Each people is a list of AADR v66 labels (`PEOPLES`): the groups that the papers name after
//! it, from its own homeland when it spread (the Vikings of Denmark, Sweden and Norway, not
//! those of England or Iceland), leaving out the labels the AADR marks as outliers ("-o…")
//! and people of critical or failed quality, as the rest of the section does. A people needs
//! at least `MIN_PEOPLE` usable people in the installed AADR; otherwise it is left out and the
//! coverage says so (Kofun Japan, Xianbei, Egyptians and Polynesians in v66). At most
//! `MAX_PER_PEOPLE` are used, taken in turns from each of its labels (those with most
//! positions read first) so one big site does not stand for the whole people.
//!
//! The zone of each people on the map is where its people were found: the convex hull of
//! their sites, widened by `MARGIN` degrees.
//!
//! Peoples this close to each other are hard to tell apart (the Celts of Iberia from those of
//! Gaul, the Anglo-Saxons from the Franks…): the shares are approximate, the margins of error
//! say how much, and looking like a people is not descending from it.

use crate::calls::Calls;
use crate::qpadm::{self, Pop};
use crate::{judge_model, source_group, usable, Reliability};
use dna_db::aadr::{Aadr, Sample};
use serde::Serialize;

/// Usable people a people needs to be a candidate.
pub const MIN_PEOPLE: usize = 5;
/// People of a people used in the fits, at most.
pub const MAX_PER_PEOPLE: usize = 20;
/// Peoples per model, tried in this order; the last only when none of the others fits.
pub const MAX_SOURCES: usize = 4;
pub const USUAL_SOURCES: usize = 3;
/// A model fits from this p-value up (as in Harney et al. 2021 and the papers that use it).
pub const FITS: f64 = 0.01;
/// Least share of each people for a model to count as a mixture.
pub const MIN_SHARE: f64 = 0.05;
/// Other models listed with the one kept.
const ALTERNATIVES: usize = 5;
/// Widening of the zone of a people around its sites, in degrees.
const MARGIN: f64 = 1.5;

#[derive(Clone, Copy, Debug)]
pub struct PeopleDef {
    /// Key of the interface texts (`ancient.peoples.name.<key>`).
    pub key: &'static str,
    pub labels: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct AreaDef {
    pub id: &'static str,
    /// World regions (`dna_core::world`) whose people get this area's shares.
    pub regions: &'static [&'static str],
    /// Model of `models::MODELS` whose outgroups (and paper) are used.
    pub model: &'static str,
    /// Candidate peoples (keys of `PEOPLES`).
    pub peoples: &'static [&'static str],
}

const fn p(key: &'static str, labels: &'static [&'static str]) -> PeopleDef {
    PeopleDef { key, labels }
}

pub const PEOPLES: &[PeopleDef] = &[
    // Iberia. Iberians: the Iron Age people of the Iberian culture of Catalonia and Valencia
    // (Ullastret, Puig de Sant Andreu…; Olalde et al. 2019). Celtiberians and other Celts of
    // the peninsula: La Hoya (Álava) and Monte Bernorio (Palencia).
    p("iberians", &["Spain_IA"]),
    p("celtiberians", &["Spain_IA_CeltIberian", "Spain_LIA"]),
    // Gauls: Iron Age France (Fischer et al. 2022, Brunel et al. 2020, Patterson et al. 2022).
    p(
        "gauls",
        &[
            "France_GrandEst_IA2",
            "France_Bucy_le_Long_IA_LaTene",
            "France_GrandEst_Aube_IA",
            "France_Occitanie_Gard_IA",
            "France_SouthEast_IA2",
            "France_HautsdeFrance_IA",
            "France_HautsdeFrance_Oise_IA",
            "France_Yonne_IA",
            "France_Occitanie_IA",
            "France_Occitanie_Aude_IA",
            "France_GrandEst_HautRhin_IA",
            "France_GrandEst_BasRhin_IA",
            "France_Vix_Les_Tillies_IA_LaTene",
            "France_Manche_IA",
        ],
    ),
    // Celts of central Europe: the La Tène culture of Bohemia, Hungary, Slovakia and Austria.
    p("celts_central", &["Czechia_IA_LaTene", "Hungary_IA_LaTene", "Czechia_Radovesice_II_IA_LaTene", "Slovakia_LIA_LaTene", "Austria_IA_LaTene"]),
    // Britons: Iron Age Britain (Patterson et al. 2022).
    p(
        "britons",
        &[
            "England_IA",
            "England_EIA",
            "England_MIA",
            "England_LIA_MIA",
            "England_LIA",
            "England_LIA_MIA_Arras",
            "England_EastYorkshire_LIA_MIA_Arras",
            "Scotland_IA",
            "Scotland_LIA",
            "Scotland_LIA_MIA",
        ],
    ),
    // Romans of imperial Rome and Lazio (Antonio et al. 2019).
    p("romans", &["Italy_Lazio_ImperialRoman_Roman", "Italy_Lazio_LateAntiquity_ImperialRoman_Roman"]),
    // Etruscans of Tuscany and Lazio (Posth et al. 2021, Antonio et al. 2019).
    p(
        "etruscans",
        &[
            "Italy_Lazio_IA_Etruscan",
            "Italy_Lazio_IA_a_Etruscan",
            "Italy_Lazio_IA_c_Etruscan",
            "Italy_Lazio_IA_c_IA_d_Etruscan",
            "Italy_Monteriggioni_IA_Etruscan",
            "Italy_Tuscany_IA_a_IA_b_Etruscan",
            "Italy_Tuscany_IA_b_IA_c_Etruscan",
        ],
    ),
    // Greeks: the colonies of Himera (Sicily), Emporion (Empúries) and Chersonesus (Crimea),
    // and Classical-Hellenistic Macedonia. The AADR has almost no Iron Age people of Greece.
    p("greeks", &["Italy_Sicily_Himera_IA_b_Greek", "Spain_Classical_Greek", "Spain_LateArchaic_Classical_Hellenistic", "NorthMacedonia_Classical_Hellenistic", "Crimea_Chersonesus_City_IA"]),
    // Punic people of Carthage, Sicily, Sardinia and Iberia (Ringbauer et al. 2025).
    p(
        "punic",
        &[
            "Tunisia_Punic",
            "Italy_Sicily_IA_a_IA_b_Punic",
            "Italy_Sicily_IA_b_IA_c_Punic",
            "Italy_Sicily_IA_b_Punic",
            "Italy_Sicily_IA_c_Punic",
            "Italy_Sicily_IA_c_Punic_IA_d",
            "Spain_Punic",
            "Spain_LatePunic",
            "Italy_Sardinia_IA_a_IA_b_Punic_Nuragic",
        ],
    ),
    // Visigoths of Hispania (Olalde et al. 2019 and later papers).
    p(
        "visigoths",
        &[
            "Spain_Camino_de_las_Yeseras_MigrationPeriod_Visigoth",
            "Spain_Estevillas_Virgen_de_la_Torre_MigrationPeriod_Visigoth",
            "Spain_Los_Berrocales_MigrationPeriod_Visigoth",
            "Spain_Medieval_Visigoth",
            "Spain_MonterreyEstiviel_MigrationPeriod_Visigoth",
            "Portugal_Gruta_do_Caldeirao_Medieval_Visigoth",
        ],
    ),
    // Franks: Merovingian graves of Belgium.
    p("franks", &["Belgium_EarlyMedieval_Merovingian", "Belgium_Merovingian"]),
    // Other Germanic peoples: Lombards (Amorim et al. 2018), Alamanni (Niederstotzingen),
    // Bavarians (Straubing, Altenerding), Thuringians (Hassleben) and Goths (Wielbark culture
    // and Crimea).
    p(
        "germanic",
        &[
            "Hungary_Lombards",
            "Italy_Piedmont_North_EarlyMedieval_Lombards-1",
            "Czechia_Holubice_MigrationPeriod_Lombards",
            "Germany_Niederstotzingen_EarlyMedieval",
            "Germany_Straubing_EarlyMedieval",
            "Germany_AltenerdingKlettham_EarlyMedieval",
            "Germany_Hassleben",
            "Poland_IA_Wielbark",
            "Poland_Roman_Wielbark",
            "Crimea_SuvluKhaye_MigrationPeriod_Goth",
        ],
    ),
    // Anglo-Saxons of England (Gretzinger et al. 2022).
    p("anglosaxons", &["England_Saxon", "England_EarlyMedieval_Saxon", "England_Anglian"]),
    // Vikings of their homeland (Margaryan et al. 2020).
    p("vikings", &["Denmark_Viking", "Sweden_Viking", "Norway_Viking"]),
    // Early Slavs of Poland and Serbia.
    p("slavs", &["Poland_EarlyMedieval_Slav", "Poland_EarlySlav", "Serbia_EarlyMedieval_Byzantine_Slav", "Serbia_Medieval_Byzantine_Slav"]),
    // Finnic and Baltic peoples of the tarand graves (Estonia, north-western Russia).
    p("tarand", &["Estonia_EIA_TarandGraves", "Russia_Roman_TarandGraves"]),
    // Berbers: the ancient Canary Islanders (Serrano et al. 2023, Fregel et al. 2019) and
    // Numidians of Algeria; the AADR has almost no North Africans of these periods.
    p(
        "berbers",
        &[
            "Canary_Guanche",
            "Algeria_Numidia_Roman_Berber",
            "Algeria_KhenchelaCave_IA",
            "Spain_Angostura_LateMiddleAges",
            "Spain_Antoncojo_EarlyMiddleAges",
            "Spain_Arenas_MiddleAges",
            "Spain_BarrancoMajona_LateMiddleAges",
            "Spain_Cascajo_LateMiddleAges",
            "Spain_Cuermeja_LateMiddleAges",
            "Spain_ElAgujero_LateMiddleAges",
            "Spain_ElHormiguero_LateAntiquity",
            "Spain_ElHormiguero_MiddleAges",
            "Spain_ElPortillo_LateMiddleAges",
            "Spain_Gerian_MiddleAges",
            "Spain_Guayadeque_EarlyMiddleAges",
            "Spain_Guayadeque_LateAntiquity",
            "Spain_HuertodelosMorales_LateAntiquity",
            "Spain_LaFortaleza_LateAntiquity",
            "Spain_LosPasitos_MiddleAges",
            "Spain_MontanaMina_MiddleAges",
            "Spain_PuntaAzul_LateMiddleAges",
            "Spain_PuntaAzul_MiddleAges",
            "Spain_Salitre_MiddleAges",
            "Spain_SaltoCasimiro_MiddleAges",
        ],
    ),
    // Muslims of al-Andalus (Olalde et al. 2019).
    p(
        "andalusi",
        &[
            "Spain_Medieval_Islamic",
            "Spain_Medieval_Almohade_Islamic",
            "Spain_Medieval_Islamic_Zira",
            "Spain_Emirate_Islamic",
            "Spain_Islamic",
            "Spain_NazariPeriod_Muslim",
            "Portugal_Islamic",
        ],
    ),
    // Byzantines of Anatolia (Lazaridis et al. 2022).
    p("byzantines", &["Turkey_Medieval_Byzantine", "Turkey_LateAntiquity_Byzantine", "Turkey_EarlyMedieval_Byzantine"]),
    // Illyrians and Thracians: Iron Age Croatia and Albania; Iron Age Bulgaria and the
    // "Thracian Hallstatt" of Ukraine.
    p("illyrians", &["Croatia_EIA", "Albania_Cinamak_IA"]),
    p("thracians", &["Bulgaria_KapitanAndreevo_EIA", "Ukraine_IA_Hallstatt_Thracian"]),
    // Avars of the Carpathian Basin.
    p(
        "avars",
        &["Hungary_EarlyAvar", "Hungary_MiddleAvar", "Hungary_LateAvar", "Hungary_Avar", "Austria_Avar", "Hungary_EarlyMiddleAvar", "Hungary_MiddleLateAvar", "Croatia_EarlyMedieval_Avar"],
    ),
    // Peoples of the steppe.
    p("scythians", &["Ukraine_LIA_Scythian", "Ukraine_MIA_Scythian", "Ukraine_EIA_Scythian", "Moldova_Scythian", "Hungary_IA_Scythian"]),
    p("sarmatians", &["Russia_Sarmatian", "Russia_EarlySarmatian", "Russia_LateSarmatian", "Kazakhstan_IA_Sarmatian", "Hungary_Madaras_MigrationPeriod_Sarmatian"]),
    p("alans", &["Russia_Alan", "Russia_Zaragizh_MigrationPeriod_Alan"]),
    p("huns", &["Hungary_Hun", "Hungary_EHun", "Hungary_Transtisza_EHun", "Kazakhstan_Berel_Hunnic", "Hungary_HajdunanasFurjhalomdulo2M340A_Hunnic"]),
    // Hungarians of the conquest of the 10th century.
    p("magyars", &["Hungary_Conqueror", "Hungary_Elite_Conqueror"]),
    p("sakas", &["Kazakhstan_IA_Saka", "Kazakhstan_Saka", "Kyrgyzstan_BozBarmak_IA_Saka", "Kyrgyzstan_IA_Saka", "Kyrgyzstan_TianShan_Saka", "Russia_Aymyrlyg_IA_Saka"]),
    p("turks", &["Mongolia_Arkhangai_EarlyMedieval", "Mongolia_Khentii_EarlyMedieval_FirstTurkicKhaganatePeriod", "Kazakhstan_Turkic", "Kazakhstan_TurkicPeriod", "Kyrgyzstan_Turkic"]),
    p("steppe_medieval", &["Kazakhstan_Medieval_Nomad"]),
    // Xiongnu of Mongolia and Transbaikalia (Jeong et al. 2020).
    p(
        "xiongnu",
        &[
            "Mongolia_Khovsgol_XiongnuPeriod-1",
            "Mongolia_Khovsgol_XiongnuPeriod-2",
            "Mongolia_Arkhangai_XiongnuPeriod",
            "Mongolia_Khentii_XiongnuPeriod",
            "Russia_Buryatia_XiongnuPeriod",
            "Mongolia_Khovd_XiongnuPeriod",
            "Mongolia_Bulgan_XiongnuPeriod",
            "Mongolia_XiongnuPeriod",
            "Mongolia_Omnogovi_XiongnuPeriod",
            "Mongolia_Sukhbaatar_XiongnuPeriod",
        ],
    ),
    p("xianbei", &["China_InnerMongolia_MogushanXianbeisite_IA_Xianbei", "Mongolia_IA_Xianbei"]),
    // Mongols of the Mongol Empire and after (Jeong et al. 2020).
    p(
        "mongols",
        &[
            "Mongolia_Dornod_LateMedieval",
            "Mongolia_Khentii_LateMedieval",
            "Mongolia_Khovsgol_LateMedieval",
            "Mongolia_Omnogovi_LateMedieval",
            "Mongolia_Selenge_LateMedieval",
            "Mongolia_Sukhbaatar_LateMedieval",
            "Mongolia_Tov_LateMedieval",
        ],
    ),
    p("slab_grave", &["Mongolia_EIA_SlabGrave-1"]),
    p("sagly", &["Mongolia_EIA_Sagly-4"]),
    p("tagar", &["Russia_Tagar"]),
    p("sargat", &["Russia_EIA_IA_Sargatka"]),
    p("old_bering_sea", &["Russia_Chukotka_OldBeringSea", "Russia_Chukotka_EarlyModern_OldBeringSea", "Russia_Chukotka_Antiquity_OldBeringSea"]),
    // The Middle East.
    p("levant_ia", &["Israel_Phoenician", "Lebanon_IA3"]),
    p("levant_medieval", &["Lebanon_Medieval"]),
    p("anatolians", &["Turkey_Ancient", "Turkey_IA"]),
    p("urartians", &["Armenia_Brardzryal_IA_Urartian", "Armenia_Harjis_Urartian_LIA", "Armenia_KarmirBlur_IA_Urartian", "Armenia_Pidjut_IA_Urartian", "Turkey_Urartian"]),
    p("iran_ia", &["Iran_Hasanlu_IA"]),
    // Persians of the Achaemenid, Parthian and Sasanian periods.
    p("persians", &["Unknown_Achaemenid", "Iran_LiarsangBon_Parthian", "Iran_Vestemin_MiddlePeriod_Sasanian", "Turkey_Ancient_Persian"]),
    p("soqotri", &["Yemen_Medieval_Soqotri"]),
    p("egyptians", &["Egypt_AbusirelMeleq_ThirdIntermediatePeriod"]),
    // Central and South Asia.
    p("bactrians", &["Uzbekistan_Antiquity"]),
    p("kushans", &["Tajikistan_Khatlon_KushanPeriod"]),
    p("swat", &["Pakistan_IA", "Pakistan_Historic", "Pakistan_Historic_H"]),
    p("roopkund", &["India_Roopkund-A"]),
    p("nepal", &["Nepal_IA", "Nepal_LIA", "Nepal_LIA_EMiddleKingdoms", "Nepal_1500BP", "Nepal_Mustang_SamdzongTomb_MiddleKingdom"]),
    // East and Southeast Asia.
    p(
        "shang_zhou",
        &["China_Henan_Xisima_LShang", "China_Jinan_LiuJiaZhuang_Shang", "China_Weifang_XinZhi_Zhou", "China_Zibo_TongLin_Jin", "China_Zibo_YiXi", "China_Baligang_BA_EasternZhou"],
    ),
    p("yunnan", &["China_IA", "China_Roman", "China_Roman_LateAntiquity"]),
    p("tibet", &["China_Tibet_Sangdalongguo_IA", "China_Tibet_Gebusailu_IA", "China_Tibet_Qulongsazha_IA", "China_Tibet_Pulanduowa_IA"]),
    p("korea", &["RepublicofKorea_ThreeKingdoms"]),
    p("japan_kofun", &["Japan_KofunPeriod", "Japan_Yayoi"]),
    p("taiwan_ia", &["Taiwan_IA"]),
    p("ming_south", &["China_Guangxi_HuatuyanCave_MingDynasty", "China_Guizhou_Dasongshan_MingDynasty", "China_Guangxi_BalongCave_NorthernAndSouthernDynasties"]),
    p("thailand_ia", &["Thailand_IA_LogCoffin", "Thailand_IA"]),
    p("dongson", &["Vietnam_BA_DongSon", "Vietnam_BA"]),
    // Africa.
    p("swahili", &["Kenya_Medieval_Swahili", "Kenya_Swahili", "Tanzania_Swahili"]),
    p("nubians", &["Sudan_KulubnartiS_Christian", "Sudan_KulubnartiR_Christian", "Sudan_Kulubnarti21R2_KulubnartiR_Christian", "Sudan_Kulubnarti21S46_KulubnartiS_Christian"]),
    p("pastoral_n", &["Kenya_PastoralN", "Kenya_PastoralN_Elmenteitan", "Tanzania_PastoralN"]),
    p("bantu_ia", &["Botswana_EIA", "SouthAfrica_Springbokvlakte_Ceramic", "Kenya_LIA", "Uganda_LIA"]),
    p("southern_foragers", &["SouthAfrica_400BP", "SouthAfrica_1200BP", "SouthAfrica_LateHolocene", "SouthAfrica_OakhurstRockshelter_LateHolocene"]),
    // The Americas. Taínos: the Ceramic Age people of the Antilles and the Bahamas (Fernandes
    // et al. 2021, Nägele et al. 2020), the same groups as the model of the Americas.
    p(
        "taino",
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
    // Maya of Chichén Itzá, Copán and colonial Yucatán.
    p("maya", &["Mexico_LateClassic", "Honduras_Copan_Classic_Maya", "Mexico_Colonial_Maya"]),
    p("mexico_nw", &["Mexico_Tayopa_1000BP", "Mexico_600BP_TradicionTrincheras"]),
    p("panama", &["Panama_PreColonial"]),
    // Andean peoples of Tiwanaku to the Inca.
    p(
        "andes",
        &[
            "Peru_ChinchaValley_LateHorizon",
            "Peru_LIP_650BP",
            "Peru_900BP",
            "Peru_LateHolocene_Inca",
            "Argentina_500BP_Inca_Aconcagua",
            "Argentina_Catamarca_700BP_Inca",
            "Bolivia_Akapana_1000BP_Tiwanaku",
            "Bolivia_MHorizon",
        ],
    ),
    p("argentina", &["Argentina_SantiagodelEstero_400BP", "Argentina_SantiagodelEstero_500BP", "Argentina_Cordoba_600BP", "Argentina_Cordoba_700BP", "Argentina_Cordoba_800BP"]),
    p("pueblo", &["USA_NewMexico_Chaco"]),
    p("california", &["USA_California_LateHolocene_Chumash_Barbareno", "USA_California_600BP", "USA_California_800BP", "USA_California_900BP"]),
    p("aleut", &["USA_Alaska_NeoAleut", "USA_Alaska_PaleoAleut"]),
    // Oceania.
    p("lapita", &["Vanuatu_3000BP", "Vanuatu_2900BP", "Tonga_2700BP", "Tonga_2500BP"]),
    p("polynesians", &["FrenchPolynesia_200BP", "FrenchPolynesia_400BP", "Tonga_800BP"]),
    p("latte", &["Guam_Latte", "USA_NorthernMariana_Latte_Chamoru", "Guam_LateLattePeriod"]),
    p("papua_south", &["PapuaNewGuinea_Nebira_LateMedieval", "PapuaNewGuinea_Nebira_EarlyModern", "PapuaNewGuinea_Eriama_EarlyModern"]),
    p("australia", &["Australia_PreEuropean"]),
    p("saudeleur", &["FederatedStatesofMicronesia_SaudeleurDynasty"]),
    p("palau", &["Palau_KororQuarry_1500BP"]),
];

const EUROPE: &str = "europe";
const SOUTH_EUROPE: &str = "europe_north_africa";

pub const AREAS: &[AreaDef] = &[
    AreaDef {
        id: "iberia",
        regions: &["iberia"],
        model: SOUTH_EUROPE,
        peoples: &["iberians", "celtiberians", "gauls", "romans", "greeks", "punic", "visigoths", "franks", "andalusi", "berbers"],
    },
    AreaDef {
        id: "italy",
        regions: &["italy"],
        model: SOUTH_EUROPE,
        peoples: &["romans", "etruscans", "greeks", "punic", "gauls", "celts_central", "germanic", "byzantines", "berbers"],
    },
    AreaDef { id: "british_isles", regions: &["british_isles"], model: EUROPE, peoples: &["britons", "anglosaxons", "vikings", "gauls", "romans", "franks", "celts_central"] },
    AreaDef {
        id: "west_central_europe",
        regions: &["west_central_europe"],
        model: EUROPE,
        peoples: &["gauls", "celts_central", "franks", "germanic", "romans", "anglosaxons", "vikings", "slavs", "britons"],
    },
    AreaDef { id: "north_europe", regions: &["north_europe"], model: EUROPE, peoples: &["vikings", "anglosaxons", "germanic", "slavs", "tarand", "britons", "celts_central"] },
    AreaDef {
        id: "balkans",
        regions: &["balkans"],
        model: EUROPE,
        peoples: &["illyrians", "thracians", "greeks", "romans", "slavs", "avars", "byzantines", "celts_central", "scythians"],
    },
    AreaDef {
        id: "east_europe",
        regions: &["east_europe"],
        model: EUROPE,
        peoples: &["slavs", "scythians", "sarmatians", "alans", "huns", "vikings", "tarand", "avars", "germanic", "magyars"],
    },
    AreaDef {
        id: "near_east",
        regions: &["near_east"],
        model: "near_east",
        peoples: &["levant_ia", "levant_medieval", "anatolians", "byzantines", "urartians", "iran_ia", "persians", "soqotri", "egyptians", "romans", "greeks"],
    },
    AreaDef {
        id: "iran_central_asia",
        regions: &["iran_central_asia"],
        model: "south_asia",
        peoples: &["persians", "iran_ia", "sakas", "sarmatians", "huns", "bactrians", "kushans", "swat", "steppe_medieval", "turks", "xiongnu"],
    },
    AreaDef { id: "south_asia", regions: &["south_asia"], model: "south_asia", peoples: &["swat", "roopkund", "nepal", "sakas", "bactrians", "kushans", "persians", "tibet"] },
    AreaDef {
        id: "siberia_mongolia",
        regions: &["siberia_mongolia"],
        model: "siberia",
        peoples: &["xiongnu", "xianbei", "mongols", "turks", "slab_grave", "sagly", "tagar", "sargat", "old_bering_sea", "sakas", "huns"],
    },
    AreaDef {
        id: "east_asia",
        regions: &["east_asia"],
        model: "east_asia",
        peoples: &["shang_zhou", "yunnan", "tibet", "korea", "japan_kofun", "taiwan_ia", "mongols", "xiongnu", "xianbei", "ming_south"],
    },
    AreaDef { id: "southeast_asia", regions: &["southeast_asia"], model: "southeast_asia", peoples: &["thailand_ia", "dongson", "taiwan_ia", "yunnan", "ming_south", "shang_zhou"] },
    AreaDef {
        id: "east_africa",
        regions: &["east_africa"],
        model: "east_africa",
        peoples: &["swahili", "nubians", "pastoral_n", "bantu_ia", "soqotri", "levant_medieval", "persians", "egyptians"],
    },
    AreaDef { id: "southern_africa", regions: &["southern_africa"], model: "southern_africa", peoples: &["bantu_ia", "southern_foragers", "swahili", "pastoral_n"] },
    AreaDef {
        id: "americas",
        regions: &["north_america", "central_south_america"],
        model: "americas",
        peoples: &["taino", "maya", "mexico_nw", "panama", "andes", "argentina", "pueblo", "california", "aleut", "iberians", "andalusi"],
    },
    AreaDef {
        id: "oceania",
        regions: &["oceania"],
        model: "oceania",
        peoples: &["lapita", "polynesians", "latte", "papua_south", "australia", "saudeleur", "palau", "taiwan_ia"],
    },
];

pub fn people(key: &str) -> Option<&'static PeopleDef> {
    PEOPLES.iter().find(|p| p.key == key)
}

#[derive(Clone, Debug, Serialize)]
pub struct PeopleShare {
    /// Key of the people (`PEOPLES`).
    pub key: String,
    pub share: f64,
    pub se: Option<f64>,
}

/// Another model that also fits, with the same number of peoples.
#[derive(Clone, Debug, Serialize)]
pub struct PeopleAlt {
    pub parts: Vec<PeopleShare>,
    pub p_value: f64,
}

/// The peoples of one part of the world fitted to you.
#[derive(Clone, Debug, Serialize)]
pub struct PeopleFit {
    /// Area id (`AREAS`).
    pub id: String,
    pub regions: Vec<String>,
    /// Model whose outgroups are used, and its paper.
    pub model: String,
    pub paper: String,
    pub doi: String,
    /// Candidate peoples with enough people in the installed AADR, and those without.
    pub candidates: Vec<String>,
    pub missing: Vec<String>,
    /// Only in the world fit (see `world_model`): every people with enough people in the
    /// installed AADR, of which `candidates` are the preselected ones that were rotated.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pool: Vec<String>,
    /// The fixed outgroups, one per group: its AADR labels joined with " + ".
    pub right: Vec<String>,
    /// The model kept, largest share first; empty when nothing could be fitted.
    pub parts: Vec<PeopleShare>,
    pub alternatives: Vec<PeopleAlt>,
    /// Models tried, and of them those that fit.
    pub tried: u32,
    pub fitting: u32,
    pub snps: u32,
    pub snps_imputed: u32,
    pub blocks: u32,
    pub chisq: Option<f64>,
    pub dof: u32,
    pub p_value: Option<f64>,
    pub reliability: Reliability,
    pub reasons: Vec<String>,
}

/// A people as found in the installed AADR.
#[derive(Clone, Debug, Serialize)]
pub struct PeopleInfo {
    pub key: String,
    /// Its AADR labels that have usable people.
    pub groups: Vec<String>,
    /// Usable people, and of them those used in the fits (0 when it has too few).
    pub people: u32,
    pub used: u32,
    /// Centre of its sites and its dates (years before 1950: oldest, newest).
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub date_from: u32,
    pub date_to: u32,
    /// Period of most of its usable people (`periods::PERIODS`; empty when it has none): the
    /// mixtures of one period use only the peoples of that period.
    pub period: String,
    /// Zone on the map: a closed ring of [lon, lat], clockwise (longitudes may pass ±180 so
    /// that a zone across the Pacific is not drawn the long way round).
    pub area: Vec<[f64; 2]>,
}

/// The mixtures of one period: the same fits as the report's, with only the peoples of that
/// period as candidates (decided by the author, 26-nov: choosing a period changes the mixture).
#[derive(Clone, Debug, Serialize)]
pub struct PeriodPeoples {
    /// Key of `periods::PERIODS`.
    pub period: String,
    /// The peoples of the period with enough people in the installed AADR.
    pub peoples: Vec<String>,
    pub fits: Vec<PeopleFit>,
    pub world: Option<PeopleFit>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PeoplesReport {
    pub fits: Vec<PeopleFit>,
    pub peoples: Vec<PeopleInfo>,
    pub min_people: u32,
    /// The mixture of the peoples of the whole world at once (see `world_model`); absent in
    /// reports saved before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world: Option<PeopleFit>,
    /// The mixtures of each period that has peoples, oldest first; absent in reports saved
    /// before them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub by_period: Vec<PeriodPeoples>,
}

/// The period of most of `people` (the first of the most common on a tie); empty when none.
fn main_period(people: &[&Sample]) -> String {
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    for s in people {
        let region = dna_core::world::world_region_of(&s.country, s.lat, s.lon);
        let p = crate::periods::period(&s.group_id, s.date_bp, region);
        match counts.iter_mut().find(|c| c.0 == p) {
            Some(c) => c.1 += 1,
            None => counts.push((p, 1)),
        }
    }
    counts.iter().fold(None::<(&str, usize)>, |best, &c| match best {
        Some(b) if b.1 >= c.1 => Some(b),
        _ => Some(c),
    })
    .map(|c| c.0.to_string())
    .unwrap_or_default()
}

/// The periods (oldest first) of the peoples with members.
pub fn periods_of(found: &[Found]) -> Vec<&'static str> {
    crate::periods::PERIODS.iter().copied().filter(|p| found.iter().any(|f| !f.members.is_empty() && f.info.period == *p)).collect()
}

/// A people of `PEOPLES` with its usable people and those chosen for the fits (empty when
/// it has fewer than `MIN_PEOPLE`).
pub struct Found {
    pub def: &'static PeopleDef,
    pub members: Vec<u32>,
    pub info: PeopleInfo,
}

/// Every people of `PEOPLES` as found in the AADR; `exclude` leaves one person out.
pub fn find(aadr: &Aadr, exclude: Option<&str>) -> Vec<Found> {
    PEOPLES
        .iter()
        .map(|def| {
            let mut by_label: Vec<Vec<&Sample>> = def
                .labels
                .iter()
                .map(|l| aadr.samples.iter().filter(|s| usable(s) && s.group_id == *l && exclude != Some(s.individual_id.as_str())).collect::<Vec<_>>())
                .collect();
            for v in &mut by_label {
                v.sort_by(|a, b| b.snps.cmp(&a.snps).then(a.idx.cmp(&b.idx)));
            }
            let all: Vec<&Sample> = by_label.iter().flatten().copied().collect();
            // In turns from each label, those with most positions first.
            let mut members = Vec::new();
            if all.len() >= MIN_PEOPLE {
                let mut round = 0;
                while members.len() < MAX_PER_PEOPLE && members.len() < all.len() {
                    for s in by_label.iter().filter_map(|v| v.get(round)) {
                        if members.len() < MAX_PER_PEOPLE {
                            members.push(s.idx);
                        }
                    }
                    round += 1;
                }
            }
            let sites: Vec<(f64, f64)> = all.iter().filter_map(|s| Some((s.lon?, s.lat?))).collect();
            let dates: Vec<u32> = all.iter().filter_map(|s| s.date_bp).collect();
            let info = PeopleInfo {
                key: def.key.into(),
                groups: def.labels.iter().zip(&by_label).filter(|(_, v)| !v.is_empty()).map(|(l, _)| l.to_string()).collect(),
                people: all.len() as u32,
                used: members.len() as u32,
                lat: crate::mean(sites.iter().map(|s| s.1)),
                lon: crate::mean(sites.iter().map(|s| s.0)),
                date_from: dates.iter().copied().max().unwrap_or(0),
                date_to: dates.iter().copied().min().unwrap_or(0),
                period: main_period(&all),
                area: if members.is_empty() { Vec::new() } else { outline(&sites) },
            };
            Found { def, members, info }
        })
        .collect()
}

/// The zone of a people: the convex hull of its sites, each widened by a circle of `MARGIN`
/// degrees, as a closed clockwise ring of [lon, lat] rounded to 0.01°.
pub fn outline(sites: &[(f64, f64)]) -> Vec<[f64; 2]> {
    if sites.is_empty() {
        return Vec::new();
    }
    // Continuous longitudes: a people on both sides of the 180th meridian (Tonga and Vanuatu)
    // is drawn across it, not round the other side of the Earth.
    let (lo, hi) = sites.iter().fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s.0), b.max(s.0)));
    let shift = hi - lo > 180.0;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for &(lon, lat) in sites {
        let lon = if shift && lon < 0.0 { lon + 360.0 } else { lon };
        let stretch = 1.0 / lat.to_radians().cos().max(0.2);
        for i in 0..16 {
            let a = i as f64 * std::f64::consts::PI / 8.0;
            pts.push((lon + MARGIN * stretch * a.cos(), (lat + MARGIN * a.sin()).clamp(-89.0, 89.0)));
        }
    }
    let mut hull = convex_hull(pts);
    // Andrew's monotone chain gives it anticlockwise (north up): the map fills the inside of
    // a clockwise ring.
    hull.reverse();
    let mut ring: Vec<[f64; 2]> = hull.iter().map(|&(x, y)| [(x * 100.0).round() / 100.0, (y * 100.0).round() / 100.0]).collect();
    if let Some(&first) = ring.first() {
        ring.push(first);
    }
    ring
}

fn convex_hull(mut pts: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut lower: Vec<(f64, f64)> = Vec::new();
    for &q in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<(f64, f64)> = Vec::new();
    for &q in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Products of allele frequencies added up per jackknife block, for you (index 0) and every
/// group of an area (index 1…), at the positions read in all of them: the f4 statistics of any
/// model of the area come out of them by sums (`stats`).
pub(crate) struct Gram {
    /// Groups + 1.
    pub(crate) n: usize,
    /// Per block: positions and the symmetric `n × n` sums of `f_a · f_b`.
    pub(crate) blocks: Vec<(f64, Vec<f64>)>,
    pub(crate) snps: usize,
    pub(crate) imputed: usize,
    /// Per group, the sum over positions of the sampling variance of its frequency estimate,
    /// `f (1 − f) / (alleles − 1)` (0 where it has one allele): what makes `f²` biased upwards,
    /// so the world models can correct the diagonal when they preselect candidates.
    pub(crate) bias: Vec<f64>,
}

impl Gram {
    pub(crate) fn new(calls: &Calls, block: &[u32], groups: &[&Pop]) -> Gram {
        let n = groups.len() + 1;
        let mut blocks: Vec<(f64, Vec<f64>)> = Vec::new();
        let mut current = u32::MAX;
        let mut f = vec![0f64; n];
        let mut bias = vec![0f64; n];
        let (mut snps, mut imputed) = (0, 0);
        'site: for (s, c) in calls.list.iter().enumerate() {
            f[0] = c.copies as f64 / 2.0;
            for (i, g) in groups.iter().enumerate() {
                let a = g.alleles[s];
                if a == 0 {
                    continue 'site;
                }
                f[i + 1] = g.copies[s] as f64 / a as f64;
            }
            // Passed all the groups: this position counts.
            bias[0] += f[0] * (1.0 - f[0]);
            for (i, g) in groups.iter().enumerate() {
                let a = g.alleles[s];
                if a > 1 {
                    bias[i + 1] += f[i + 1] * (1.0 - f[i + 1]) / (a - 1) as f64;
                }
            }
            if block[s] != current || blocks.is_empty() {
                current = block[s];
                blocks.push((0.0, vec![0.0; n * n]));
            }
            let (count, sums) = blocks.last_mut().expect("a block");
            *count += 1.0;
            for a in 0..n {
                let fa = f[a];
                let row = &mut sums[a * n..(a + 1) * n];
                for b in a..n {
                    row[b] += fa * f[b];
                }
            }
            snps += 1;
            imputed += c.imputed as usize;
        }
        // Blocks with very few positions are merged into the previous one (as `qpadm` does),
        // and the lower triangle filled in.
        let mut merged: Vec<(f64, Vec<f64>)> = Vec::with_capacity(blocks.len());
        for (c, v) in blocks {
            match merged.last_mut() {
                Some((pc, pv)) if c < 20.0 => {
                    *pc += c;
                    pv.iter_mut().zip(&v).for_each(|(x, y)| *x += y);
                }
                _ => merged.push((c, v)),
            }
        }
        for (_, v) in &mut merged {
            for a in 0..n {
                for b in 0..a {
                    v[a * n + b] = v[b * n + a];
                }
            }
        }
        Gram { n, blocks: merged, snps, imputed, bias }
    }

    /// The `n × n` sums of products over all positions.
    pub(crate) fn totals(&self) -> Vec<f64> {
        let mut t = vec![0f64; self.n * self.n];
        for (_, g) in &self.blocks {
            t.iter_mut().zip(g).for_each(|(a, b)| *a += b);
        }
        t
    }

    /// Block sums of `f4(You, S_j; R_0, R_i)` for sources `src` and outgroups `right` (indices
    /// of the groups, `right[0]` the base one): `m × k` per block, row `i`, column `j`.
    pub(crate) fn stats(&self, src: &[usize], right: &[usize]) -> Vec<(f64, Vec<f64>)> {
        let n = self.n;
        let (m, k) = (right.len() - 1, src.len());
        let r0 = right[0] + 1;
        self.blocks
            .iter()
            .map(|(c, g)| {
                let at = |a: usize, b: usize| g[a * n + b];
                let mut v = vec![0f64; m * k];
                for i in 0..m {
                    let ri = right[i + 1] + 1;
                    let you = at(0, r0) - at(0, ri);
                    for (j, &s) in src.iter().enumerate() {
                        let s = s + 1;
                        v[i * k + j] = you - at(s, r0) + at(s, ri);
                    }
                }
                (*c, v)
            })
            .collect()
    }
}

/// Every combination of `k` of `0..n`, in order.
pub(crate) fn combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    if k == 0 || k > n {
        return out;
    }
    let mut c: Vec<usize> = (0..k).collect();
    loop {
        out.push(c.clone());
        let mut i = k;
        while i > 0 && c[i - 1] == n - k + i - 1 {
            i -= 1;
        }
        if i == 0 {
            return out;
        }
        c[i - 1] += 1;
        for j in i..k {
            c[j] = c[j - 1] + 1;
        }
    }
}

/// One model tried: its sources (indices of the candidates) and its fit.
pub(crate) struct Tried {
    pub(crate) src: Vec<usize>,
    pub(crate) fit: qpadm::Fit,
}

impl Tried {
    pub(crate) fn feasible(&self) -> bool {
        self.fit.weights.iter().all(|w| (-1e-9..=1.0 + 1e-9).contains(w))
    }
    pub(crate) fn fits(&self) -> bool {
        self.feasible() && self.fit.p >= FITS
    }
    /// Fits, and is a mixture of two or more peoples with a real share each.
    pub(crate) fn mix(&self) -> bool {
        self.fits() && self.src.len() >= 2 && self.fit.weights.iter().all(|&w| w >= MIN_SHARE)
    }
    pub(crate) fn parts(&self, keys: &[&str]) -> Vec<PeopleShare> {
        let mut v: Vec<PeopleShare> = self
            .src
            .iter()
            .zip(self.fit.weights.iter().zip(&self.fit.se))
            .map(|(&j, (&w, &se))| PeopleShare { key: keys[j].into(), share: w.clamp(0.0, 1.0), se: se.is_finite().then_some(se) })
            .collect();
        v.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.key.cmp(&b.key)));
        v
    }
}

/// Run `f` on every item, on up to `threads` threads, and give the results in the order of the
/// items (`None` for those not reached because `cancelled` said so).
fn par_map<T: Sync, R: Send>(items: &[T], threads: usize, cancelled: &(dyn Fn() -> bool + Sync), f: &(dyn Fn(&T) -> R + Sync)) -> Vec<Option<R>> {
    let out: Vec<std::sync::Mutex<Option<R>>> = items.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if i >= items.len() || cancelled() {
            break;
        }
        *out[i].lock().unwrap() = Some(f(&items[i]));
    };
    if threads <= 1 {
        work();
    } else {
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(work);
            }
        });
    }
    out.into_iter().map(|m| m.into_inner().unwrap()).collect()
}

/// Every model of a rotation over some candidates, as far as it went, and the size of the
/// mixtures kept (the rule is the section's: see the module comment).
pub(crate) struct Search {
    pub(crate) all: Vec<Tried>,
    /// Models tried (some could not be fitted and are not in `all`).
    pub(crate) tried: u32,
    /// Size of the mixtures kept: the fewest peoples (two or more) with a mixture that fits.
    pub(crate) kept: Option<usize>,
}

/// What the rule picks out of a search.
pub(crate) enum Kind {
    /// The simplest mixture that fits.
    Mixture,
    /// No mixture fits: the simplest model that fits (one source, as a rule).
    Simple,
    /// Nothing fits: the one that comes closest.
    Nearest,
}

pub(crate) struct Pick<'a> {
    pub(crate) kind: Kind,
    pub(crate) chosen: Option<&'a Tried>,
    /// Models of the chosen size that fit, and the best of the others (highest p first).
    pub(crate) fitting: u32,
    pub(crate) others: Vec<&'a Tried>,
}

impl Search {
    /// Rotate: every combination of one to `MAX_SOURCES` of the `c` candidates (groups `0..c`
    /// of the Gram) is fitted as your sources, the candidates left out joining the outgroups
    /// `base` (indices of groups after the candidates, the base one first). Four sources only
    /// when no model of up to three fits. `None` when cancelled.
    pub(crate) fn run(gram: &Gram, c: usize, base: &[usize], threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<Search> {
        let mut all: Vec<Tried> = Vec::new();
        let mut kept: Option<usize> = None;
        let mut tried = 0u32;
        for k in 1..=MAX_SOURCES.min(c) {
            if k > USUAL_SOURCES && all.iter().any(Tried::fits) {
                break;
            }
            let from = all.len();
            let combos = combinations(c, k);
            let fits = par_map(&combos, threads, cancelled, &|src: &Vec<usize>| {
                // Rotation: the candidates left out join the outgroups.
                let right: Vec<usize> = base.iter().copied().chain((0..c).filter(|j| !src.contains(j))).collect();
                qpadm::fit_blocks(right.len() - 1, k, gram.stats(src, &right))
            });
            if cancelled() {
                return None;
            }
            tried += combos.len() as u32;
            for (src, fit) in combos.into_iter().zip(fits) {
                if let Some(fit) = fit.flatten() {
                    all.push(Tried { src, fit });
                }
            }
            if all[from..].iter().any(Tried::mix) {
                kept = Some(k);
                break;
            }
        }
        Some(Search { all, tried, kept })
    }

    pub(crate) fn pick(&self) -> Pick<'_> {
        let by_p = |a: &&Tried, b: &&Tried| b.fit.p.total_cmp(&a.fit.p);
        // Without a mixture that fits, the simplest model that fits (one people, as a rule).
        let single = self.kept.is_none().then(|| self.all.iter().filter(|t| t.fits()).map(|t| t.src.len()).min()).flatten();
        match self.kept.or(single) {
            Some(k) => {
                let mut ok: Vec<&Tried> = self.all.iter().filter(|t| t.src.len() == k && if self.kept.is_some() { t.mix() } else { t.fits() }).collect();
                ok.sort_by(by_p);
                Pick { kind: if self.kept.is_some() { Kind::Mixture } else { Kind::Simple }, chosen: ok.first().copied(), fitting: ok.len() as u32, others: ok.into_iter().skip(1).collect() }
            }
            None => {
                let mut near: Vec<&Tried> = self.all.iter().filter(|t| t.feasible()).collect();
                near.sort_by(by_p);
                Pick { kind: Kind::Nearest, chosen: near.first().copied(), fitting: 0, others: Vec::new() }
            }
        }
    }
}

/// The input of one area: its candidates (key and counts) and its fixed outgroups (name and
/// counts, the base one first).
pub struct AreaInput<'a> {
    pub def: &'static AreaDef,
    pub candidates: Vec<(&'static str, &'a Pop)>,
    pub missing: Vec<String>,
    pub right: Vec<(String, &'a Pop)>,
}

/// Fit one area to your calls (`block`: the jackknife block of each call).
pub fn fit_area(input: &AreaInput, calls: &Calls, block: &[u32], cancelled: &(dyn Fn() -> bool + Sync)) -> PeopleFit {
    let model = crate::models::model(input.def.model).expect("model of an area");
    let keys: Vec<&str> = input.candidates.iter().map(|c| c.0).collect();
    let mut out = PeopleFit {
        id: input.def.id.into(),
        regions: input.def.regions.iter().map(|r| r.to_string()).collect(),
        model: model.id.into(),
        paper: model.paper.into(),
        doi: model.doi.into(),
        candidates: keys.iter().map(|k| k.to_string()).collect(),
        missing: input.missing.clone(),
        pool: Vec::new(),
        right: input.right.iter().map(|r| r.0.clone()).collect(),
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
    let c = input.candidates.len();
    if c == 0 || input.right.len() < 2 {
        out.reasons.push("missing_sources".into());
        return out;
    }
    let groups: Vec<&Pop> = input.candidates.iter().map(|x| x.1).chain(input.right.iter().map(|x| x.1)).collect();
    let gram = Gram::new(calls, block, &groups);
    out.snps = gram.snps as u32;
    out.snps_imputed = gram.imputed as u32;
    let base: Vec<usize> = (c..groups.len()).collect();

    let Some(search) = Search::run(&gram, c, &base, 1, cancelled) else { return out };
    out.tried = search.tried;
    let pick = search.pick();
    out.fitting = pick.fitting;
    out.alternatives = pick.others.iter().take(ALTERNATIVES).map(|t| PeopleAlt { parts: t.parts(&keys), p_value: t.fit.p }).collect();
    let Some(t) = pick.chosen else {
        out.reasons.push(if search.all.is_empty() { "too_few_snps" } else { "no_model_fits" }.into());
        return out;
    };
    let (reliability, mut reasons) = judge_model(gram.snps as u32, gram.imputed as u32, &t.fit.se, t.fit.p, false);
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
    out
}

/// The counts and the people of a group of the models, by its labels.
pub type ModelGroup<'a> = dyn Fn(&[&str]) -> Option<(&'a Pop, &'a [u32])> + 'a;

/// The counts of every people of `found` (`None` for those without people), given those of
/// the peoples with members in order.
pub fn pops_of<'a>(found: &[Found], pops: &'a [Pop]) -> Vec<Option<&'a Pop>> {
    let mut it = pops.iter();
    found.iter().map(|f| if f.members.is_empty() { None } else { it.next() }).collect()
}

/// Fit every area, on several threads. `found` are the peoples (`find`) with their counts in
/// `pops` (one per people with members, in the same order); `model_group` gives the counts of
/// a group of the models. With `period`, only the peoples of that period are candidates (and
/// only they are listed as missing); the report then has no `peoples`.
pub fn fit_all<'a>(
    aadr: &Aadr,
    calls: &Calls,
    found: &[Found],
    pops: &'a [Pop],
    model_group: &ModelGroup<'a>,
    period: Option<&str>,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> PeoplesReport {
    let of = pops_of(found, pops);
    let inputs: Vec<AreaInput> = AREAS
        .iter()
        .map(|def| {
            let model = crate::models::model(def.model).expect("model of an area");
            let mut candidates = Vec::new();
            let mut missing = Vec::new();
            for key in def.peoples {
                let i = found.iter().position(|f| f.def.key == *key).expect("people of an area");
                if period.is_some_and(|p| found[i].info.period != p) {
                    continue;
                }
                match of[i] {
                    Some(pop) => candidates.push((found[i].def.key, pop)),
                    None => missing.push(key.to_string()),
                }
            }
            let right = model
                .right
                .iter()
                .filter_map(|r| {
                    let (pop, who) = model_group(r.labels)?;
                    (!who.is_empty()).then(|| (source_group(aadr, r.key, r.labels, who).groups.join(" + "), pop))
                })
                .collect();
            AreaInput { def, candidates, missing, right }
        })
        .collect();
    let block: Vec<u32> = calls.list.iter().map(|c| c.snp / crate::QP_BLOCK).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<PeopleFit>>> = inputs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 4);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= inputs.len() || cancelled() {
                    break;
                }
                let fit = fit_area(&inputs[i], calls, &block, cancelled);
                *results[i].lock().unwrap() = Some(fit);
            });
        }
    });
    PeoplesReport {
        fits: results.into_iter().filter_map(|r| r.into_inner().unwrap()).collect(),
        peoples: if period.is_some() { Vec::new() } else { found.iter().map(|f| f.info.clone()).collect() },
        min_people: MIN_PEOPLE as u32,
        world: None,
        by_period: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calls::Calls;

    #[test]
    fn areas_and_peoples_are_well_formed() {
        let regions: Vec<&str> = dna_core::world::world_regions().iter().map(|r| r.id).collect();
        let mut keys = std::collections::HashSet::new();
        let mut labels = std::collections::HashSet::new();
        for p in PEOPLES {
            assert!(keys.insert(p.key), "duplicate people {}", p.key);
            for l in p.labels {
                assert!(labels.insert(*l), "{l} is in two peoples");
                assert!(!crate::periods::is_outlier(l), "{l} is an outlier label");
            }
        }
        let mut ids = std::collections::HashSet::new();
        for a in AREAS {
            assert!(ids.insert(a.id), "duplicate area {}", a.id);
            let m = crate::models::model(a.model).unwrap_or_else(|| panic!("{}: no model {}", a.id, a.model));
            for r in a.regions {
                assert!(regions.contains(r), "{}: unknown region {r}", a.id);
            }
            assert!(a.peoples.len() <= 11, "{}: too many candidates", a.id);
            for k in a.peoples {
                let p = people(k).unwrap_or_else(|| panic!("{}: no people {k}", a.id));
                // A candidate is never one of the fixed outgroups.
                for r in m.right {
                    assert!(p.labels.iter().all(|l| !r.labels.contains(l)), "{}: {k} is an outgroup", a.id);
                }
            }
        }
        for r in &regions {
            assert!(AREAS.iter().filter(|a| a.regions.contains(r)).count() <= 1, "{r}");
        }
        // Every people is a candidate somewhere.
        for p in PEOPLES {
            assert!(AREAS.iter().any(|a| a.peoples.contains(&p.key)), "{} is in no area", p.key);
        }
    }

    #[test]
    fn combinations_of_peoples() {
        assert_eq!(combinations(4, 2), vec![vec![0, 1], vec![0, 2], vec![0, 3], vec![1, 2], vec![1, 3], vec![2, 3]]);
        assert_eq!(combinations(10, 3).len(), 120);
        assert!(combinations(2, 3).is_empty());
    }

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

    /// Four peoples split from a root, outgroups related to one of them each or to none, and a
    /// person descended from the second: the rotation keeps that people alone, and it fits.
    #[test]
    fn rotation_finds_the_people_you_come_from() {
        let n = 80_000;
        let mut r = Lcg(3);
        let mut cands = vec![Pop::new(n); 4];
        let mut right = vec![Pop::new(n); 6];
        let mut calls = Calls::default();
        for s in 0..n {
            let root = 0.05 + 0.9 * r.next();
            let lin: Vec<f64> = (0..4).map(|_| r.drift(root, 0.2)).collect();
            let you = r.drift(lin[1], 0.05);
            calls.list.push(crate::calls::Call { snp: (s * 6) as u32, copies: (r.next() < you) as u8 + (r.next() < you) as u8, imputed: false });
            for (j, c) in cands.iter_mut().enumerate() {
                let f = r.drift(lin[j], 0.05);
                for _ in 0..12 {
                    c.copies[s] += (r.next() < f) as u8;
                }
                c.alleles[s] = 12;
            }
            let outs = [r.drift(root, 0.5), r.drift(lin[0], 0.2), r.drift(lin[1], 0.2), r.drift(lin[2], 0.2), r.drift(lin[3], 0.2), r.drift(root, 0.3)];
            for (o, f) in right.iter_mut().zip(outs) {
                for _ in 0..20 {
                    o.copies[s] += (r.next() < f) as u8;
                }
                o.alleles[s] = 20;
            }
        }
        let block: Vec<u32> = calls.list.iter().map(|c| c.snp / crate::QP_BLOCK).collect();
        let keys = ["a", "b", "c", "d"];
        let input = AreaInput {
            def: &AREAS[0],
            candidates: keys.iter().zip(&cands).map(|(k, p)| (*k, p)).collect(),
            missing: vec!["e".into()],
            right: right.iter().enumerate().map(|(i, p)| (format!("R{i}"), p)).collect(),
        };
        let f = fit_area(&input, &calls, &block, &|| false);
        assert_eq!(f.parts[0].key, "b", "{f:?}");
        assert!(f.p_value.unwrap() >= FITS, "{f:?}");
        if f.parts.len() == 1 {
            assert_eq!(f.reasons[0], "no_mixture_fits", "{f:?}");
        } else {
            assert!(f.parts.iter().all(|p| p.share >= MIN_SHARE), "{f:?}");
        }
        assert!(f.tried > 4, "pairs are always tried");
        assert_eq!(f.missing, vec!["e".to_string()]);
        assert!(f.snps as usize == n && f.blocks >= 10);
        // Without its people, nothing of one people fits and pairs are tried.
        let input = AreaInput { candidates: input.candidates.iter().filter(|c| c.0 != "b").copied().collect(), ..input };
        let f = fit_area(&input, &calls, &block, &|| false);
        assert!(f.tried > 3, "{f:?}");
        assert!(f.parts.iter().all(|p| p.key != "b"));
    }

    #[test]
    fn zones_of_peoples() {
        // One site: a ring around it, clockwise, closed.
        let r = outline(&[(-3.7, 40.4)]);
        assert_eq!(r.first(), r.last());
        assert!(r.len() > 8);
        let area: f64 = r.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f64>() / 2.0;
        assert!(area < 0.0, "clockwise");
        for q in &r {
            assert!((q[1] - 40.4).abs() <= MARGIN + 0.01);
        }
        // Both sides of the 180th meridian: drawn across it.
        let r = outline(&[(168.3, -17.7), (-175.2, -21.1)]);
        assert!(r.iter().all(|q| q[0] > 160.0 && q[0] < 190.0), "{r:?}");
        assert!(outline(&[]).is_empty());
    }
}
