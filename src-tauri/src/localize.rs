//! A result in another language without analysing it again. What was analysed stays analysed
//! (decided by the author): when the person changes the language, the interface asks here for
//! the texts of the saved results in the new one, from what each result keeps of them (an id
//! of the program's own tables, the English original, the codes of a disease) and the same
//! tables and databases an analysis in that language uses.

use crate::{AppState, UiError, R};
use dna_health::names::{ConditionName, Namer};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tauri::State;

/// The texts of one key in the language asked for. `untranslated`: the program has no table in
/// that language yet and they are the English ones.
#[derive(Serialize)]
pub struct LocalText {
    texts: Vec<String>,
    untranslated: bool,
}

fn text(texts: Vec<String>, untranslated: bool) -> Option<LocalText> {
    Some(LocalText { texts, untranslated })
}

/// The texts of the program's own tables in `lang`, one per key (`None`: the table has no such
/// key). `table`:
/// * `defences` (id → title, what, none, one, two, trade-off, population, infections, level note),
/// * `archaic_effects` (id → title, effect, detail, note),
/// * `history` (id → title, trait, history, note),
/// * `gwas` (group → name, and `automatic`, `official` or `english`),
/// * `polygenic_trait` (English name → name, `official` or `automatic`, Orphanet code; empty
///   when there is no translation),
/// * `haplo_mt`, `haplo_y` (branch → place, story, age written),
/// * the texts of Medicines by their English original (`dna_health::drugs::translate`).
#[tauri::command]
pub fn localized_texts(lang: String, table: String, keys: Vec<String>) -> Vec<Option<LocalText>> {
    let lang = lang.split('-').next().unwrap_or(&lang).to_string();
    match table.as_str() {
        "defences" => keys
            .iter()
            .map(|id| {
                let (t, untranslated) = dna_health::defences::texts(&lang, id);
                if t[0].is_empty() { None } else { text(t.to_vec(), untranslated) }
            })
            .collect(),
        "archaic_effects" => keys.iter().map(|id| dna_archaic::effects::text_of(&lang, id).and_then(|(t, u)| text(t.to_vec(), u))).collect(),
        "history" => keys
            .iter()
            .map(|id| {
                let (t, untranslated) = dna_history::variants::text_of(&lang, id);
                if t[0].is_empty() { None } else { text(t.to_vec(), untranslated) }
            })
            .collect(),
        "gwas" => {
            let groups = dna_traits::gwas::whitelist();
            let local = dna_traits::gwas::local_names(&lang);
            keys.iter()
                .map(|id| {
                    let group = groups.values().find(|g| g.id == id.as_str())?;
                    let (name, origin) = match local.get(id.as_str()) {
                        Some(n) => (n.to_string(), "automatic"),
                        None if lang == "en" => (group.en.to_string(), "official"),
                        None => (group.en.to_string(), "english"),
                    };
                    text(vec![name, origin.into()], false)
                })
                .collect()
        }
        "polygenic_trait" => keys
            .iter()
            .map(|en| {
                let n = dna_polygenic::traits::name(en, &lang);
                let origin = match n.origin {
                    Some(dna_polygenic::traits::NameOrigin::Official) => "official",
                    Some(dna_polygenic::traits::NameOrigin::Automatic) => "automatic",
                    None => "",
                };
                text(vec![n.local.unwrap_or_default(), origin.into(), n.orpha_code.unwrap_or_default()], false)
            })
            .collect(),
        "haplo_mt" | "haplo_y" => {
            let origins = dna_haplo::origins::Origins::load(&lang);
            keys.iter()
                .map(|name| {
                    let o = if table == "haplo_mt" { origins.mt(name) } else { origins.y(name) }?;
                    text(vec![o.place, o.story, o.when.unwrap_or_default()], false)
                })
                .collect()
        }
        kind => dna_health::drugs::translate(&lang, kind, &keys).into_iter().map(|t| text(vec![t], false)).collect(),
    }
}

/// A disease name of a saved result: its English name and its codes (`OMIM:…`, `Orphanet:…`,
/// `MONDO:…`; the Orphanet code alone in results saved before the codes were kept).
#[derive(Deserialize)]
pub struct NameAsked {
    en: String,
    #[serde(default)]
    ids: Vec<String>,
    #[serde(default)]
    orpha_code: Option<String>,
}

#[derive(Serialize)]
pub struct Names {
    /// One per name asked, as an analysis in `lang` names it.
    names: Vec<ConditionName>,
    /// Orphanet has official names in `lang` but its database is not installed (as
    /// `HealthReport::orphanet_available`).
    orphanet_available: Option<String>,
}

/// Disease names in `lang`, as an analysis in that language gives them: the official Orphanet
/// name when its database in that language is installed, then the program's automatic
/// translations, otherwise the English name.
#[tauri::command]
pub async fn condition_names(st: State<'_, AppState>, lang: String, items: Vec<NameAsked>) -> R<Names> {
    let store = st.store();
    let lang = lang.split('-').next().unwrap_or(&lang).to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let orpha_id = format!("orphanet_{lang}");
        let orpha_exists = dna_db::catalog::source(&orpha_id).is_some();
        let orpha = if orpha_exists { store.open(&orpha_id).ok().flatten() } else { None };
        let namer = Namer::new(&lang, orpha);
        let names = items
            .iter()
            .map(|n| {
                let ids = if n.ids.is_empty() { n.orpha_code.iter().map(|c| format!("Orphanet:{c}")).collect::<Vec<_>>().join(",") } else { n.ids.join(",") };
                namer.name(&n.en, &ids)
            })
            .collect();
        Names { names, orphanet_available: (orpha_exists && !namer.has_official()).then_some(orpha_id) }
    })
    .await
    .map_err(|e| UiError::new("analysis", e))
}

#[derive(Serialize)]
pub struct HpoNames {
    /// The official translation used (`hpo_es`), or `None` (English, or not installed).
    translation: Option<String>,
    /// Term -> its name in `lang`, for the terms the translation has.
    names: BTreeMap<String, String>,
}

/// The names of HPO terms in `lang`, as an analysis in that language gives them.
#[tauri::command]
pub async fn hpo_names(st: State<'_, AppState>, lang: String, ids: Vec<String>) -> R<HpoNames> {
    let store = st.store();
    tauri::async_runtime::spawn_blocking(move || dna_health::phenotypes::translated_names(&store, &lang, &ids))
        .await
        .map_err(|e| UiError::new("analysis", e))?
        .map(|(translation, names)| HpoNames { translation, names })
        .map_err(|e| UiError::new("analysis", e))
}

/// A MedlinePlus text of a Health result: its page and its English text.
#[derive(Deserialize)]
pub struct MedlineAsked {
    url: String,
    text: String,
}

/// The MedlinePlus texts of a Health result with their first two sentences in `lang`, as an
/// analysis in that language gives them (`dna_health::medline_lead`), one per text asked; `None`
/// when the program has no translation of that beginning.
#[tauri::command]
pub fn medline_leads(lang: String, items: Vec<MedlineAsked>) -> Vec<Option<dna_health::medline_lead::Lead>> {
    let leads = dna_health::medline_lead::Leads::load(&lang);
    items.iter().map(|i| leads.get(&i.url, &i.text)).collect()
}
