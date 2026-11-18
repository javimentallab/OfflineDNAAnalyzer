//! The period and the culture of an AADR group, from the words of its label
//! (`Spain_EBA_Argar`, `Italy_Lazio_ImperialRoman`…) and, when the label says nothing, from
//! the date and the world region. The date gives the European chronology in Europe, the Near
//! East and North Africa; elsewhere in Asia the Roman period and Late Antiquity are just
//! "Antiquity"; and in the Americas, Africa south of the Sahara and Oceania, which had no
//! Bronze or Iron Age of their own, the divisions of the Holocene until European contact (as
//! the AADR labels of those places do: `LateHolocene`, `EarlyHolocene`…). The date is always
//! shown next to the period.

/// Periods, oldest first (keys of the interface texts).
pub const PERIODS: &[&str] = &[
    "upper_paleolithic",
    "pleistocene",
    "mesolithic",
    "early_holocene",
    "neolithic",
    "middle_holocene",
    "chalcolithic",
    "bronze_age",
    "late_holocene",
    "iron_age",
    "roman",
    "antiquity",
    "late_antiquity",
    "medieval",
    "modern",
];

/// World regions where the date gives the European chronology.
const EUROPEAN_CHRONOLOGY: &[&str] = &["iberia", "british_isles", "west_central_europe", "north_europe", "italy", "balkans", "east_europe", "near_east", "north_africa"];
/// World regions where the date gives the divisions of the Holocene.
const HOLOCENE_REGIONS: &[&str] = &["north_america", "central_south_america", "east_africa", "west_central_africa", "southern_africa", "oceania"];

/// Hunter-gatherer words: Upper Palaeolithic or Mesolithic depending on the date.
const HUNTER: &[&str] = &["hg", "epipaleolithic", "epigravettian", "azilian", "natufian", "iberomaurusian", "whg", "ehg", "shg", "lsa"];

/// Words naming a division of the Holocene (or the end of the Pleistocene).
const HOLOCENE_WORDS: &[(&str, &str)] = &[
    ("pleistocene", "pleistocene"),
    ("latepleistocene", "pleistocene"),
    ("earlyholocene", "early_holocene"),
    ("middleholocene", "middle_holocene"),
    ("midholocene", "middle_holocene"),
    ("lateholocene", "late_holocene"),
];

const WORDS: &[(&str, &[&str])] = &[
    ("upper_paleolithic", &["up", "paleolithic", "upperpaleolithic", "gravettian", "aurignacian", "magdalenian", "solutrean"]),
    ("mesolithic", &["mesolithic", "latemesolithic", "earlymesolithic"]),
    (
        "neolithic",
        &[
            "n", "en", "mn", "ln", "emn", "mln", "lnba", "neolithic", "earlyneolithic", "middleneolithic", "lateneolithic", "ppn", "ppna",
            "ppnb", "ppnc", "lbk", "cardial", "impressa", "funnelbeaker", "trb", "starcevo", "koros", "vinca", "cucuteni", "trypillia",
            "globularamphora", "gac", "megalithic", "pwc",
        ],
    ),
    ("chalcolithic", &["c", "ec", "mc", "lc", "chl", "chalcolithic", "eneolithic", "copperage", "bellbeaker", "beaker", "cordedware", "cw", "remedello"]),
    (
        "bronze_age",
        &[
            "ba", "eba", "mba", "lba", "emba", "mlba", "bronzeage", "argar", "unetice", "sintashta", "andronovo", "srubnaya", "minoan",
            "mycenaean", "nuragic", "talayotic", "tumulus", "urnfield", "wessex", "catacomb", "afanasievo", "yamnaya", "okunevo", "fatyanovo",
        ],
    ),
    (
        "iron_age",
        &[
            "ia", "eia", "lia", "mia", "ironage", "celtiberian", "iberian", "hallstatt", "latene", "scythian", "sarmatian", "punic",
            "latepunic", "phoenician", "etruscan", "hellenistic", "classical", "latearchaic", "greek", "celtic", "xiongnu", "saka",
            "tartessian", "talayotic",
        ],
    ),
    ("roman", &["roman", "imperialroman", "republicanroman", "lateroman", "romanperiod"]),
    (
        "late_antiquity",
        &[
            "lateantiquity", "visigothic", "visigoth", "lombard", "langobard", "migrationperiod", "migration", "avar", "hun", "hunnic",
            "ostrogothic", "merovingian", "suebi", "vandal", "alemanni", "gepid", "sassanid", "earlymiddleages",
        ],
    ),
    (
        "medieval",
        &[
            "medieval", "earlymedieval", "latemedieval", "highmedieval", "middleages", "viking", "vikingage", "anglosaxon", "saxon",
            "slavic", "earlyslavic", "islamic", "muslim", "nazari", "nazariperiod", "andalusi", "umayyad", "caliphate", "crusader",
            "mongol", "goldenhorde", "byzantine",
        ],
    ),
    ("modern", &["earlymodern", "postmedieval", "modern", "colonial"]),
];

/// Cultures and peoples worth naming in the interface (keys of `ancient.culture.*`).
const CULTURES: &[(&str, &str)] = &[
    ("argar", "argar"),
    ("bellbeaker", "bell_beaker"),
    ("beaker", "bell_beaker"),
    ("cordedware", "corded_ware"),
    ("yamnaya", "yamnaya"),
    ("celtiberian", "celtiberian"),
    ("iberian", "iberian"),
    ("punic", "punic"),
    ("latepunic", "punic"),
    ("phoenician", "phoenician"),
    ("roman", "roman"),
    ("imperialroman", "roman"),
    ("republicanroman", "roman"),
    ("lateroman", "roman"),
    ("visigothic", "visigothic"),
    ("visigoth", "visigothic"),
    ("islamic", "islamic"),
    ("muslim", "islamic"),
    ("andalusi", "islamic"),
    ("nazari", "nasrid"),
    ("nazariperiod", "nasrid"),
    ("christian", "christian"),
    ("jewish", "jewish"),
    ("greek", "greek"),
    ("hellenistic", "greek"),
    ("etruscan", "etruscan"),
    ("lombard", "lombard"),
    ("langobard", "lombard"),
    ("viking", "viking"),
    ("vikingage", "viking"),
    ("anglosaxon", "anglo_saxon"),
    ("avar", "avar"),
    ("hun", "hun"),
    ("hunnic", "hun"),
    ("scythian", "scythian"),
    ("sarmatian", "sarmatian"),
    ("hallstatt", "hallstatt"),
    ("latene", "la_tene"),
    ("lbk", "lbk"),
    ("cardial", "cardial"),
    ("magdalenian", "magdalenian"),
    ("gravettian", "gravettian"),
    ("aurignacian", "aurignacian"),
    ("epigravettian", "epigravettian"),
    ("azilian", "azilian"),
    ("natufian", "natufian"),
    ("minoan", "minoan"),
    ("mycenaean", "mycenaean"),
    ("unetice", "unetice"),
    ("sintashta", "sintashta"),
    ("andronovo", "andronovo"),
    ("funnelbeaker", "funnel_beaker"),
    ("trb", "funnel_beaker"),
    ("globularamphora", "globular_amphora"),
    ("tartessian", "tartessian"),
    ("talayotic", "talayotic"),
    ("nuragic", "nuragic"),
    ("byzantine", "byzantine"),
    ("xiongnu", "xiongnu"),
    ("swifterbant", "swifterbant"),
    ("iberomaurusian", "iberomaurusian"),
];

fn words(label: &str) -> impl Iterator<Item = String> + '_ {
    label.split(['_', '-', '.', ' ']).filter(|w| !w.is_empty()).map(|w| w.to_ascii_lowercase())
}

/// Archaic humans (Neanderthals, Denisovans): they have their own section.
pub fn is_archaic(label: &str) -> bool {
    let l = label.to_ascii_lowercase();
    l.contains("neanderthal") || l.contains("denisova") || l.contains("chimp") || l.contains("gorilla") || l.contains("href") || l.starts_with("ancestor")
}

/// Period by date alone (years before 1950) in a world region (see the module notes).
pub fn by_date_in(bp: u32, region: Option<&str>) -> &'static str {
    match region {
        Some(r) if HOLOCENE_REGIONS.contains(&r) => match bp {
            b if b > 11_700 => "pleistocene",
            b if b > 8_200 => "early_holocene",
            b if b > 4_200 => "middle_holocene",
            b if b > 450 => "late_holocene",
            _ => "modern",
        },
        Some(r) if !EUROPEAN_CHRONOLOGY.contains(&r) => match by_date(bp) {
            "roman" | "late_antiquity" => "antiquity",
            p => p,
        },
        _ => by_date(bp),
    }
}

/// Period by date alone in the European chronology.
pub fn by_date(bp: u32) -> &'static str {
    match bp {
        b if b > 11_700 => "upper_paleolithic",
        b if b > 7_500 => "mesolithic",
        b if b > 5_000 => "neolithic",
        b if b > 4_200 => "chalcolithic",
        b if b > 2_750 => "bronze_age",
        b if b > 2_150 => "iron_age",
        b if b > 1_550 => "roman",
        b if b > 1_250 => "late_antiquity",
        b if b > 450 => "medieval",
        _ => "modern",
    }
}

/// Period of a group in a world region: the first word of the label that names one (the
/// country goes first and names none); otherwise the date.
pub fn period(label: &str, date_bp: Option<u32>, region: Option<&str>) -> &'static str {
    let holocene = region.is_some_and(|r| HOLOCENE_REGIONS.contains(&r));
    let european = region.is_none_or(|r| EUROPEAN_CHRONOLOGY.contains(&r));
    for w in words(label).skip(1) {
        // "XiongnuPeriod", "NazariPeriod": the name before "period" counts too.
        let stem = w.strip_suffix("period").filter(|s| !s.is_empty()).map(String::from);
        for w in [Some(w.clone()), stem].into_iter().flatten() {
            if HUNTER.contains(&w.as_str()) {
                return match date_bp {
                    Some(b) if holocene => by_date_in(b, region),
                    Some(b) if b > 11_700 => "upper_paleolithic",
                    _ if holocene => "late_holocene",
                    _ => "mesolithic",
                };
            }
            if let Some((_, p)) = HOLOCENE_WORDS.iter().find(|(k, _)| *k == w) {
                return p;
            }
            if w == "antiquity" {
                return if european { "roman" } else { "antiquity" };
            }
            if let Some((p, _)) = WORDS.iter().find(|(_, ws)| ws.contains(&w.as_str())) {
                return p;
            }
        }
    }
    date_bp.map(|b| by_date_in(b, region)).unwrap_or("modern")
}

/// Cultures named in the label.
pub fn cultures(label: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in words(label).skip(1) {
        if let Some((_, c)) = CULTURES.iter().find(|(k, _)| *k == w) {
            if !out.iter().any(|x| x == c) {
                out.push(c.to_string());
            }
        }
    }
    out
}

/// AADR marks people that do not fit their group with `-o…` (outlier) in the label.
pub fn is_outlier(label: &str) -> bool {
    label.split('_').any(|w| w.contains("-o") || w == "o") || label.ends_with("_o")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_from_labels() {
        let es = Some("iberia");
        assert_eq!(period("Spain_EBA_Argar", Some(3900), es), "bronze_age");
        assert_eq!(period("Turkey_N", Some(8200), Some("near_east")), "neolithic");
        assert_eq!(period("Spain_C-oSteppe", Some(4500), es), "chalcolithic");
        assert_eq!(period("Spain_LateArchaic_Classical_Hellenistic", Some(2400), es), "iron_age");
        assert_eq!(period("Italy_Lazio_ImperialRoman", Some(1800), Some("italy")), "roman");
        assert_eq!(period("Spain_LateAntiquity_Christian", Some(1450), es), "late_antiquity");
        assert_eq!(period("Spain_Medieval_Islamic", Some(1000), es), "medieval");
        assert_eq!(period("Spain_Mesolithic", Some(7800), es), "mesolithic");
        assert_eq!(period("Italy_Veneto_Epigravettian", Some(14000), Some("italy")), "upper_paleolithic");
        assert_eq!(period("Russia_Samara_EBA_Yamnaya", Some(4900), Some("east_europe")), "bronze_age");
        // Nothing in the label: the date decides.
        assert_eq!(period("Bichon", Some(13600), Some("west_central_europe")), "upper_paleolithic");
        assert_eq!(period("Spain_LaBastida", Some(3600), es), "bronze_age");
        assert_eq!(period("Spain_LaBastida", Some(3600), None), "bronze_age");
    }

    #[test]
    fn periods_outside_europe() {
        // Asia: no Roman period; "Historic" is no period by itself; "XiongnuPeriod".
        assert_eq!(period("China_Xinjiang_Hetian_Antiquity", Some(1650), Some("east_asia")), "antiquity");
        assert_eq!(period("China_Xinjiang_Somewhere", Some(1800), Some("east_asia")), "antiquity");
        assert_eq!(period("Pakistan_Historic", Some(2250), Some("south_asia")), "iron_age");
        assert_eq!(period("Mongolia_Selenge_XiongnuPeriod-2", Some(1950), Some("siberia_mongolia")), "iron_age");
        assert_eq!(period("China_Henan_Wanggousite_MN", Some(5367), Some("east_asia")), "neolithic");
        // The Americas, Africa south of the Sahara, Oceania: the Holocene.
        assert_eq!(period("Argentina_SantaFe_800BP_GoyaMalabrigo", Some(786), Some("central_south_america")), "late_holocene");
        assert_eq!(period("Brazil_SouthSantaCatarina_LateHolocene_2400BP_HG", Some(2414), Some("central_south_america")), "late_holocene");
        assert_eq!(period("Brazil_CentralMinasGerais_EarlyHolocene_HG", Some(9600), Some("central_south_america")), "early_holocene");
        assert_eq!(period("Malawi_LSA_6000BP", Some(5449), Some("east_africa")), "middle_holocene");
        assert_eq!(period("Malawi_LSA_15500BP", Some(15500), Some("east_africa")), "pleistocene");
        assert_eq!(period("Kenya_IA_Pastoral", Some(808), Some("east_africa")), "iron_age");
        assert_eq!(period("Vanuatu_2900BP", Some(2880), Some("oceania")), "late_holocene");
        assert_eq!(period("Mexico_Colonial_Maya", Some(365), Some("central_south_america")), "modern");
    }

    #[test]
    fn cultures_and_outliers() {
        assert_eq!(cultures("Spain_EBA_BA_Argar"), vec!["argar"]);
        assert_eq!(cultures("Spain_NazariPeriod_Muslim"), vec!["nasrid", "islamic"]);
        assert!(cultures("Spain_IA").is_empty());
        assert!(is_outlier("Spain_C-oSteppe") && is_outlier("Turkey_N-o") && !is_outlier("Spain_C"));
        assert!(is_archaic("Altai_Neanderthal.DG") && !is_archaic("Spain_BA"));
    }
}
