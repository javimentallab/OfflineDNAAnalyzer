//! The peoples of history era by era (decided by the author, 26-nov: "like MyHeritage: you
//! choose an era and the map paints it"): the same mixtures as `peoples` and `world_model`
//! (the 11 parts of the world and the whole world, with the same method and rule), each with
//! only the people who lived in one era.
//!
//! # Eras
//!
//! Every AADR person counts in the era of its date, with the European chronology for everyone
//! (`periods::by_date`), so that each era is "who lived then" all over the world: the Kushans
//! and the Xiongnu in Roman times, the Classic Maya where their dates fall. The eras before
//! the Iron Age have very few peoples of history and count as the Iron Age; the Modern Age
//! (the Colonial Maya, the Ming…) counts as the Middle Ages. So there are four (`ERAS`): the
//! Iron Age (before 200 BC), Roman times (200 BC to AD 400), Late Antiquity (400 to 700) and
//! the Middle Ages (from 700). A person without a date is in none. The rule is the date alone,
//! with no exceptions (decided by the author, 26-nov), even where a label puts a people in an
//! era before its time (five `Austria_Avar` people are dated AD 350-400, so the Avars are also
//! a people of Roman times).
//!
//! # Peoples
//!
//! The same people is in every era where the installed AADR has at least `MIN_PEOPLE` of its
//! usable people (the rules of `peoples::find`: outlier labels and people of critical or failed
//! quality out, at most `MAX_PER_PEOPLE` taken in turns from each label): the Britons of the
//! Iron Age and of Roman Britain, the Gauls and the Gallo-Romans… Besides its `labels`, a
//! people has `later` ones, used only here: its own people of a later era (Roman Britain for
//! the Britons) or, for the peoples that only these mixtures have (the Hispano-Romans, the
//! Romans of the Balkans, the Norse before the Vikings…), all of them. The mixtures of all eras
//! (`peoples::fit_all` and `world_model::fit_peoples` with `era` false) do not use them, and
//! stay as they were. Each area has, likewise, `later` candidates only for these mixtures.
//!
//! The dates, labels and counts of a people are those of its people of the era
//! (`PeriodPeoples::infos`). Su zona es la de su origen (`peoples::ORIGINS`), igual en todas
//! las épocas: es candidato en ella y se pinta con sus personas de la época halladas allí (o
//! con los grupos de los que viene, `peoples::ORIGIN_SITES`). The list of peoples per era and
//! the reasons are in docs/pueblos-por-epocas.md.

use crate::peoples::{gather, usable_by_group, Found, PEOPLES};
use dna_db::aadr::{Aadr, Sample};

/// The eras of the mixtures, oldest first (keys of `periods::PERIODS`).
pub const ERAS: &[&str] = &["iron_age", "roman", "late_antiquity", "medieval"];

/// The era of a date (years before 1950): the European chronology, the periods before the
/// Iron Age in the Iron Age and the Modern Age in the Middle Ages.
pub fn era(bp: u32) -> &'static str {
    match crate::periods::by_date(bp) {
        "roman" => "roman",
        "late_antiquity" => "late_antiquity",
        "medieval" | "modern" => "medieval",
        _ => "iron_age",
    }
}

/// Every people of `PEOPLES` as found among the people of one era (its `labels` and `later`
/// ones); `exclude` leaves one person out.
pub fn find(aadr: &Aadr, exclude: Option<&str>, at: &str) -> Vec<Found> {
    let by_group = usable_by_group(aadr);
    let keep = |s: &Sample| exclude != Some(s.individual_id.as_str()) && s.date_bp.is_some_and(|b| era(b) == at);
    PEOPLES.iter().map(|def| gather(&by_group, def, def.labels.iter().chain(def.later), &keep)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eras_by_date() {
        assert_eq!(era(4500), "iron_age");
        assert_eq!(era(2500), "iron_age");
        assert_eq!(era(2151), "iron_age");
        assert_eq!(era(2150), "roman");
        assert_eq!(era(1551), "roman");
        assert_eq!(era(1550), "late_antiquity");
        assert_eq!(era(1251), "late_antiquity");
        assert_eq!(era(1250), "medieval");
        assert_eq!(era(300), "medieval");
        for e in ERAS {
            assert!(crate::periods::PERIODS.contains(e));
        }
    }
}
