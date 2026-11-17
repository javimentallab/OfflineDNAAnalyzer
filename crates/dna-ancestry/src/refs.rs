//! The three references and how their populations are grouped into mixture components.
//!
//! A component needs enough people for its allele frequencies to mean something, so close
//! populations with few people are grouped (by region and by what the genetic studies of
//! each reference show: Bergström et al. 2020 for HGDP, Mallick et al. 2016 for SGDP). Every
//! population, grouped or not, is also compared on its own (closest populations).
//!
//! `continent` drives the colours and the summary: europe, middle_east, africa, south_asia,
//! central_asia, east_asia, siberia, america, oceania.

/// One mixture component: code (texts `ancestry.comp.<code>`), broad area, populations.
pub struct CompDef {
    pub code: &'static str,
    pub continent: &'static str,
    pub pops: &'static [&'static str],
}

const fn c(code: &'static str, continent: &'static str, pops: &'static [&'static str]) -> CompDef {
    CompDef { code, continent, pops }
}

/// 1000 Genomes: populations with a hundred people each. The African Americans (ASW) and
/// Afro-Caribbeans (ACB) are mixed and left out; Native American ancestry has no unmixed
/// population and is deduced from the four Latin American ones (`KG_MIXED`).
pub const KG: &[CompDef] = &[
    c("kg_nw_europe", "europe", &["CEU", "GBR"]),
    c("kg_finland", "europe", &["FIN"]),
    c("kg_iberia", "europe", &["IBS"]),
    c("kg_italy", "europe", &["TSI"]),
    c("kg_west_africa", "africa", &["GWD", "MSL"]),
    c("kg_nigeria", "africa", &["YRI", "ESN"]),
    c("kg_east_africa", "africa", &["LWK"]),
    c("kg_native_american", "america", &[]),
    c("kg_china", "east_asia", &["CHB", "CHS"]),
    c("kg_japan", "east_asia", &["JPT"]),
    c("kg_se_asia", "east_asia", &["CDX", "KHV"]),
    c("kg_punjab", "south_asia", &["PJL"]),
    c("kg_gujarat", "south_asia", &["GIH"]),
    c("kg_bengal", "south_asia", &["BEB"]),
    c("kg_south_india", "south_asia", &["STU", "ITU"]),
];
/// Component deduced from mixed people, and those people's populations.
pub const KG_FREE: &str = "kg_native_american";
pub const KG_MIXED: &[&str] = &["MXL", "PUR", "CLM", "PEL"];

/// Where the ancestors of each 1000 Genomes population lived (not always where the samples
/// were taken: CEU were sampled in Utah, GIH in Houston, ITU and STU in the United Kingdom),
/// and its broad area.
pub const KG_PLACES: &[(&str, f64, f64, &str)] = &[
    ("ACB", 13.1, -59.6, "america"),
    ("ASW", 32.5, -96.0, "america"),
    ("BEB", 23.8, 90.4, "south_asia"),
    ("CDX", 22.0, 100.8, "east_asia"),
    ("CEU", 50.5, 4.5, "europe"),
    ("CHB", 39.9, 116.4, "east_asia"),
    ("CHS", 26.5, 115.0, "east_asia"),
    ("CLM", 6.25, -75.6, "america"),
    ("ESN", 6.5, 6.2, "africa"),
    ("FIN", 61.5, 25.0, "europe"),
    ("GBR", 53.5, -2.0, "europe"),
    ("GIH", 22.5, 72.0, "south_asia"),
    ("GWD", 13.4, -16.0, "africa"),
    ("IBS", 40.4, -3.7, "europe"),
    ("ITU", 16.5, 79.5, "south_asia"),
    ("JPT", 35.7, 139.7, "east_asia"),
    ("KHV", 10.8, 106.7, "east_asia"),
    ("LWK", 0.6, 34.8, "africa"),
    ("MSL", 8.0, -11.5, "africa"),
    ("MXL", 19.4, -99.1, "america"),
    ("PEL", -12.0, -77.0, "america"),
    ("PJL", 31.5, 74.3, "south_asia"),
    ("PUR", 18.2, -66.5, "america"),
    ("STU", 9.0, 80.5, "south_asia"),
    ("TSI", 43.4, 11.0, "europe"),
    ("YRI", 7.4, 3.9, "africa"),
];

/// Population of each of the 2,504 people of 1000 Genomes, in the order of the phased
/// genotypes (the imputation panel). From the project's sample list (see data/README.txt).
pub fn kg_people() -> Vec<&'static str> {
    include_str!("../data/1000g_populations.txt").lines().filter(|l| !l.is_empty()).collect()
}

/// HGDP (Bergström et al. 2020): 54 populations, 6 to 46 people each.
pub const HGDP: &[CompDef] = &[
    c("hgdp_basque", "europe", &["Basque"]),
    c("hgdp_sardinian", "europe", &["Sardinian"]),
    c("hgdp_italy", "europe", &["BergamoItalian", "Tuscan"]),
    c("hgdp_west_europe", "europe", &["French", "Orcadian"]),
    c("hgdp_east_europe", "europe", &["Russian"]),
    c("hgdp_caucasus", "europe", &["Adygei"]),
    c("hgdp_levant", "middle_east", &["Bedouin", "Druze", "Palestinian"]),
    c("hgdp_north_africa", "middle_east", &["Mozabite"]),
    c("hgdp_west_africa", "africa", &["Yoruba", "Mandenka"]),
    c("hgdp_bantu", "africa", &["BantuKenya", "BantuSouthAfrica"]),
    c("hgdp_rainforest", "africa", &["Biaka", "Mbuti"]),
    c("hgdp_san", "africa", &["San"]),
    c("hgdp_pakistan", "south_asia", &["Balochi", "Brahui", "Makrani", "Sindhi", "Pathan", "Burusho"]),
    c("hgdp_kalash", "south_asia", &["Kalash"]),
    c("hgdp_central_asia", "central_asia", &["Hazara", "Uygur"]),
    c("hgdp_china", "east_asia", &["Han", "NorthernHan", "She", "Tujia", "Miao", "Yi", "Naxi", "Tu"]),
    c("hgdp_se_asia", "east_asia", &["Dai", "Lahu", "Cambodian"]),
    c("hgdp_japan", "east_asia", &["Japanese"]),
    c("hgdp_ne_asia", "east_asia", &["Daur", "Hezhen", "Oroqen", "Mongolian", "Xibo"]),
    c("hgdp_siberia", "siberia", &["Yakut"]),
    c("hgdp_oceania", "oceania", &["Bougainville", "PapuanHighlands", "PapuanSepik"]),
    c("hgdp_america", "america", &["Colombian", "Karitiana", "Maya", "Pima", "Surui"]),
];

/// SGDP (Mallick et al. 2016): 130 populations with the fully public genomes, mostly two
/// people each, so they are grouped in larger regions.
pub const SGDP: &[CompDef] = &[
    c("sgdp_nw_europe", "europe", &["English", "French", "Orcadian", "Icelandic", "Norwegian"]),
    c("sgdp_iberia", "europe", &["Spanish", "Basque"]),
    c("sgdp_sardinia", "europe", &["Sardinian"]),
    c("sgdp_italy_balkans", "europe", &["Tuscan", "Bergamo", "Greek", "Crete", "Albanian", "Bulgarian"]),
    c("sgdp_ne_europe", "europe", &["Polish", "Czech", "Hungarian", "Estonian", "Russian", "Finnish", "Saami"]),
    c("sgdp_caucasus", "europe", &["Abkhasian", "Adygei", "Armenian", "Chechen", "Georgian", "Lezgin", "North_Ossetian"]),
    c("sgdp_near_east", "middle_east", &["Druze", "BedouinB", "Palestinian", "Jordanian", "Samaritan", "Iraqi_Jew", "Yemenite_Jew", "Turkish", "Iranian"]),
    c("sgdp_north_africa", "middle_east", &["Mozabite", "Saharawi"]),
    c("sgdp_west_africa", "africa", &["Yoruba", "Esan", "Mandenka", "Gambian", "Mende"]),
    c("sgdp_east_africa", "africa", &["Dinka", "Somali", "Masai", "Luo", "Luhya", "BantuKenya"]),
    c("sgdp_southern_bantu", "africa", &["BantuHerero", "BantuTswana"]),
    c("sgdp_rainforest", "africa", &["Biaka", "Mbuti"]),
    c("sgdp_khoisan", "africa", &["Ju_hoan_North", "Khomani_San"]),
    c("sgdp_nw_south_asia", "south_asia", &["Balochi", "Brahui", "Makrani", "Sindhi", "Pathan", "Burusho", "Kalash", "Punjabi"]),
    c("sgdp_south_asia", "south_asia", &["Bengali", "Brahmin", "Irula", "Kapu", "Khonda_Dora", "Madiga", "Mala", "Relli", "Yadava", "Kusunda"]),
    c("sgdp_central_asia", "central_asia", &["Tajik", "Kyrgyz", "Uygur", "Hazara"]),
    c("sgdp_china", "east_asia", &["Han", "She", "Tujia", "Miao", "Yi", "Naxi", "Tu"]),
    c("sgdp_se_asia", "east_asia", &["Dai", "Lahu", "Cambodian", "Kinh", "Thai", "Burmese"]),
    c("sgdp_japan_korea", "east_asia", &["Japanese", "Korean"]),
    c("sgdp_ne_asia", "east_asia", &["Daur", "Hezhen", "Oroqen", "Xibo", "Mongola", "Ulchi"]),
    c("sgdp_siberia", "siberia", &["Yakut", "Even", "Altaian", "Tubalar", "Mansi"]),
    c("sgdp_beringia", "siberia", &["Chukchi", "Itelman", "Eskimo_Chaplin", "Eskimo_Naukan", "Eskimo_Sireniki", "Aleut", "Tlingit"]),
    c("sgdp_austronesian", "oceania", &["Ami", "Atayal", "Igorot", "Dusun", "Hawaiian", "Maori"]),
    c("sgdp_oceania", "oceania", &["Papuan", "Australian", "Bougainville"]),
    c("sgdp_america", "america", &["Chane", "Karitiana", "Mayan", "Mixe", "Mixtec", "Piapoco", "Pima", "Quechua", "Surui", "Zapotec"]),
];

/// Broad area of a population of HGDP or SGDP from its region in the source, for those in
/// no component.
pub fn continent_of_region(region: &str) -> &'static str {
    match region.to_ascii_lowercase().replace('_', "").as_str() {
        "europe" | "westeurasia" => "europe",
        "middleeast" => "middle_east",
        "africa" => "africa",
        "centralsouthasia" | "southasia" => "south_asia",
        "centralasiasiberia" => "siberia",
        "eastasia" => "east_asia",
        "america" => "america",
        "oceania" => "oceania",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_population_in_one_component_at_most() {
        for defs in [KG, HGDP, SGDP] {
            let mut all: Vec<&str> = defs.iter().flat_map(|d| d.pops.iter().copied()).collect();
            let n = all.len();
            all.sort();
            all.dedup();
            assert_eq!(all.len(), n);
        }
    }

    #[test]
    fn the_1000_genomes_list_matches_the_places() {
        let people = kg_people();
        assert_eq!(people.len(), 2504);
        for p in &people {
            assert!(KG_PLACES.iter().any(|x| x.0 == *p), "{p}");
        }
        for d in KG {
            for p in d.pops {
                assert!(KG_PLACES.iter().any(|x| x.0 == *p));
            }
        }
    }
}
