//! The period and the culture of an AADR group, from the words of its label
//! (`Spain_EBA_Argar`, `Italy_Lazio_ImperialRoman`…) and, when the label says nothing, from
//! the date. The periods follow the usual European chronology; elsewhere they are only a
//! rough guide, and the date is always shown next to them.

/// Periods, oldest first (keys of the interface texts).
pub const PERIODS: &[&str] = &[
    "upper_paleolithic",
    "mesolithic",
    "neolithic",
    "chalcolithic",
    "bronze_age",
    "iron_age",
    "roman",
    "late_antiquity",
    "medieval",
    "modern",
];

/// Hunter-gatherer words: Upper Palaeolithic or Mesolithic depending on the date.
const HUNTER: &[&str] = &["hg", "epipaleolithic", "epigravettian", "azilian", "natufian", "iberomaurusian", "whg", "ehg", "shg"];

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
    ("modern", &["earlymodern", "postmedieval", "modern", "colonial", "historic", "historical"]),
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

/// Period by date alone (years before 1950).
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

/// Period of a group: the first word of the label that names one (the country goes first
/// and names none); otherwise the date.
pub fn period(label: &str, date_bp: Option<u32>) -> &'static str {
    for w in words(label).skip(1) {
        if HUNTER.contains(&w.as_str()) {
            return match date_bp {
                Some(b) if b > 11_700 => "upper_paleolithic",
                _ => "mesolithic",
            };
        }
        if let Some((p, _)) = WORDS.iter().find(|(_, ws)| ws.contains(&w.as_str())) {
            return p;
        }
    }
    date_bp.map(by_date).unwrap_or("modern")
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
        assert_eq!(period("Spain_EBA_Argar", Some(3900)), "bronze_age");
        assert_eq!(period("Turkey_N", Some(8200)), "neolithic");
        assert_eq!(period("Spain_C-oSteppe", Some(4500)), "chalcolithic");
        assert_eq!(period("Spain_LateArchaic_Classical_Hellenistic", Some(2400)), "iron_age");
        assert_eq!(period("Italy_Lazio_ImperialRoman", Some(1800)), "roman");
        assert_eq!(period("Spain_LateAntiquity_Christian", Some(1450)), "late_antiquity");
        assert_eq!(period("Spain_Medieval_Islamic", Some(1000)), "medieval");
        assert_eq!(period("Spain_Mesolithic", Some(7800)), "mesolithic");
        assert_eq!(period("Italy_Veneto_Epigravettian", Some(14000)), "upper_paleolithic");
        assert_eq!(period("Russia_Samara_EBA_Yamnaya", Some(4900)), "bronze_age");
        // Nothing in the label: the date decides.
        assert_eq!(period("Bichon", Some(13600)), "upper_paleolithic");
        assert_eq!(period("Spain_LaBastida", Some(3600)), "bronze_age");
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
