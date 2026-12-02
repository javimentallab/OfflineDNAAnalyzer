//! The beginning of each MedlinePlus Genetics text in the interface language. MedlinePlus is
//! published only in English; the program carries, for each language, an automatic translation
//! of the first two sentences of each text (what is seen before «read more", decided by the
//! author, 2-dic), and the rest stays in English.
//!
//! The tables are `data/medlineplus/<lang>.tsv`, one line per text:
//! `key<TAB>fingerprint<TAB>translation`, where the key is the page of the text
//! (`condition/cystic-fibrosis`, `gene/cftr`) and the fingerprint that of the English beginning
//! it translates (`fingerprint`). When a newer MedlinePlus changes that beginning, the
//! fingerprint no longer matches and the English is shown instead of an old translation.
//! Adding a language is adding its file to `table`.
//!
//! The beginnings to translate are written by the test `write_leads_to_translate` (ignored), with
//! the same `split_lead` the program uses, so that both cut each text in the same place.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Translations shipped with the program.
fn table(lang: &str) -> &'static str {
    match lang {
        "es" => include_str!("../data/medlineplus/es.tsv"),
        _ => "",
    }
}

/// Whether the program has translated beginnings in `lang`.
pub fn has_table(lang: &str) -> bool {
    !table(lang).is_empty()
}

/// Words that end with a full stop without ending the sentence. Compared in lower case, without
/// the full stop.
const NEVER_END: &[&str] = &[
    "e.g", "i.e", "vs", "cf", "al", "approx", "ca", "dr", "mr", "mrs", "ms", "prof", "st", "jr", "sr", "mt", "inc", "ltd", "co", "corp", "dept",
    "univ", "spp", "sp", "subsp", "var", "resp", "viz", "ph.d", "m.d", "b.sc", "m.sc",
];
/// Words that end with a full stop without ending the sentence when a number follows
/// (`No. 5`, `Fig. 2`, `p. 12`).
const BEFORE_NUMBER: &[&str] = &["no", "nos", "fig", "figs", "vol", "p", "pp", "ref", "refs", "ch", "sec", "eq"];
/// Words that end the sentence only when a capital letter follows.
const END_IF_CAPITAL: &[&str] = &["etc"];

const OPENERS: &[char] = &['(', '[', '"', '\'', '“', '‘', '«'];
const CLOSERS: &[char] = &[')', ']', '"', '\'', '”', '’', '»'];

/// Whether the full stop after `word` (the word as written, without it) ends a sentence, when
/// `next` is the word that follows.
fn ends_sentence(word: &str, next: &str) -> bool {
    let w = word.trim_start_matches(OPENERS);
    let lower = w.to_lowercase();
    let next_first = next.trim_start_matches(OPENERS).chars().next();
    if NEVER_END.contains(&lower.as_str()) {
        return false;
    }
    if BEFORE_NUMBER.contains(&lower.as_str()) && next_first.is_some_and(|c| c.is_ascii_digit()) {
        return false;
    }
    if END_IF_CAPITAL.contains(&lower.as_str()) {
        return next_first.is_some_and(char::is_uppercase);
    }
    // Letters with full stops between them: U.S., e.g., Ph.D., U.S.A.
    let parts: Vec<&str> = w.split('.').collect();
    if parts.len() > 1 && parts.iter().all(|p| p.chars().count() == 1 && p.chars().all(char::is_alphabetic)) {
        return false;
    }
    // An initial: E. coli, S. aureus, J. R. Smith. «Factor X. Coagulation» does end.
    let mut chars = w.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && c.is_alphabetic()
    {
        let next_is_initial = {
            let n = next.trim_end_matches(CLOSERS);
            let mut nc = n.chars();
            matches!((nc.next(), nc.next(), nc.next()), (Some(a), Some('.'), None) if a.is_uppercase())
        };
        return !(next_first.is_some_and(char::is_lowercase) || next_is_initial);
    }
    true
}

/// The byte position where each sentence of `p` ends (after its full stop and any closing
/// quote or bracket), at most `max` of them; the last one is the end of `p`.
fn sentence_ends(p: &str, max: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = p.char_indices().collect();
    let mut i = 0;
    while i < chars.len() && out.len() < max {
        let (at, c) = chars[i];
        i += 1;
        if !matches!(c, '.' | '!' | '?') {
            continue;
        }
        // An ellipsis or `?!`: only the last mark counts.
        if i < chars.len() && matches!(chars[i].1, '.' | '!' | '?') {
            continue;
        }
        let mut j = i;
        while j < chars.len() && CLOSERS.contains(&chars[j].1) {
            j += 1;
        }
        let end = chars.get(j).map_or(p.len(), |x| x.0);
        if j == chars.len() {
            out.push(end);
            break;
        }
        // `1.5`, `NaV1.8`, `q13.3`, `poly(A).`: a mark not followed by a space ends nothing.
        if !chars[j].1.is_whitespace() {
            continue;
        }
        let word_start = p[..at].rfind(char::is_whitespace).map_or(0, |k| k + p[k..].chars().next().unwrap().len_utf8());
        let word = &p[word_start..at];
        let rest = p[end..].trim_start();
        let next = rest.split(char::is_whitespace).next().unwrap_or("");
        if c != '.' || ends_sentence(word, next) {
            out.push(end);
        }
    }
    if out.len() < max && out.last() != Some(&p.len()) {
        out.push(p.len());
    }
    out
}

/// The first two sentences of a MedlinePlus text (never past its first paragraph), and the rest
/// of it from the next word on: `lead + " " + rest`, or `lead + "\n\n" + rest` when the lead is the
/// whole first paragraph, gives the text back.
pub fn split_lead(text: &str) -> (&str, &str) {
    let text = text.trim();
    let first = text.split("\n\n").next().unwrap_or("");
    let ends = sentence_ends(first, 2);
    let cut = ends.last().copied().unwrap_or(0);
    (&text[..cut], text[cut..].trim_start())
}

/// The fingerprint of an English beginning: 64-bit FNV-1a of its UTF-8 bytes, in hexadecimal.
pub fn fingerprint(lead: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in lead.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The key of a MedlinePlus page in the tables: its last two parts (`condition/cystic-fibrosis`).
pub fn key(url: &str) -> Option<String> {
    let mut parts = url.trim_end_matches('/').rsplit('/');
    let slug = parts.next().filter(|s| !s.is_empty())?;
    let kind = parts.next().filter(|k| matches!(*k, "condition" | "gene"))?;
    Some(format!("{kind}/{}", slug.to_lowercase()))
}

/// A text with its beginning in another language.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Lead {
    /// The first two sentences, translated automatically.
    pub lead: String,
    /// The rest of the text, in English as MedlinePlus publishes it (empty: there is no more).
    pub rest: String,
}

/// The translations of one language: key -> (fingerprint, translation).
pub struct Leads(HashMap<&'static str, (&'static str, &'static str)>);

impl Leads {
    pub fn load(lang: &str) -> Leads {
        Leads::parse(table(lang.split('-').next().unwrap_or(lang)))
    }

    fn parse(table: &'static str) -> Leads {
        Leads(
            table
                .lines()
                .filter_map(|l| {
                    let mut f = l.splitn(3, '\t');
                    Some((f.next()?, (f.next()?, f.next().filter(|t| !t.trim().is_empty())?)))
                })
                .collect(),
        )
    }

    /// The text of the page `url` with its beginning translated; `None` when there is no
    /// translation of this beginning (none at all, or one of another version of the text).
    pub fn get(&self, url: &str, text: &str) -> Option<Lead> {
        let (fp, tr) = self.0.get(key(url)?.as_str())?;
        let (lead, rest) = split_lead(text);
        (!lead.is_empty() && fingerprint(lead) == *fp).then(|| Lead { lead: tr.to_string(), rest: rest.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lead(t: &str) -> &str {
        split_lead(t).0
    }

    #[test]
    fn two_sentences_of_the_first_paragraph() {
        let t = "One sentence here. Two sentences here. Three here.\n\nSecond paragraph.";
        assert_eq!(split_lead(t), ("One sentence here. Two sentences here.", "Three here.\n\nSecond paragraph."));
        // A first paragraph of one sentence: the lead stops there.
        assert_eq!(split_lead("Only one.\n\nNext paragraph. More."), ("Only one.", "Next paragraph. More."));
        assert_eq!(split_lead("No full stop at all"), ("No full stop at all", ""));
        assert_eq!(split_lead("A. B."), ("A. B.", ""));
        assert_eq!(split_lead(""), ("", ""));
    }

    #[test]
    fn abbreviations_numbers_and_names_do_not_cut() {
        assert_eq!(lead("It affects many organs (e.g. the lungs). It is rare. Third."), "It affects many organs (e.g. the lungs). It is rare.");
        assert_eq!(lead("Found in the U.S. and Europe, i.e. widely. Common. Third."), "Found in the U.S. and Europe, i.e. widely. Common.");
        assert_eq!(lead("Described by Dr. Smith in 1950. About approx. 5 cases. Third."), "Described by Dr. Smith in 1950. About approx. 5 cases.");
        assert_eq!(lead("It occurs in 1.5 per 1,000 people. Treatment varies. Third."), "It occurs in 1.5 per 1,000 people. Treatment varies.");
        assert_eq!(lead("Part of a channel called NaV1.8. NaV1.8 channels are in nerves. Third."), "Part of a channel called NaV1.8. NaV1.8 channels are in nerves.");
        assert_eq!(lead("It is at position q13.3 on 15. The deletion varies. Third."), "It is at position q13.3 on 15. The deletion varies.");
        assert_eq!(lead("Infection by E. coli is common. Sepsis may follow. Third."), "Infection by E. coli is common. Sepsis may follow.");
        assert_eq!(lead("See Fig. 2 and No. 5 below. It ends. Third."), "See Fig. 2 and No. 5 below. It ends.");
        assert_eq!(lead("Smith et al. described it. It is rare. Third."), "Smith et al. described it. It is rare.");
        assert_eq!(lead("Tired, sore, etc. and more. It ends. Third."), "Tired, sore, etc. and more. It ends.");
        assert_eq!(lead("Tired, sore, etc. Then it ends. Third."), "Tired, sore, etc. Then it ends.");
        assert_eq!(lead("Studied at the Univ. of Utah by Ph.D. students. Done. Third."), "Studied at the Univ. of Utah by Ph.D. students. Done.");
    }

    #[test]
    fn what_medlineplus_writes_does_cut() {
        // A letter or a number ends the sentence when a sentence follows.
        assert_eq!(
            lead("It makes a protein called coagulation factor X. Coagulation factors are related. Third."),
            "It makes a protein called coagulation factor X. Coagulation factors are related."
        );
        assert_eq!(lead("It is called connexin 43. Connexins form channels. Third."), "It is called connexin 43. Connexins form channels.");
        assert_eq!(lead("This is type 1. Type 2 is milder. Third."), "This is type 1. Type 2 is milder.");
        // Sentences that start with a small letter (gene and molecule names).
        assert_eq!(lead("Made into molecules. mRNA carries it. Third."), "Made into molecules. mRNA carries it.");
        assert_eq!(lead("It is in the glands. 3β-HSD makes it. Third."), "It is in the glands. 3β-HSD makes it.");
        // Closing brackets and quotes go with their sentence.
        assert_eq!(lead("It is made (in the liver.) \"Alopecia\" means hair loss. Third."), "It is made (in the liver.) \"Alopecia\" means hair loss.");
        assert_eq!(lead("It is a \"lock.\" The key fits. Third."), "It is a \"lock.\" The key fits.");
        assert_eq!(lead("Is it rare? Yes! Third."), "Is it rare? Yes!");
        assert_eq!(lead("It waits... Then it acts. Third."), "It waits... Then it acts.");
    }

    #[test]
    fn rest_gives_the_text_back() {
        for t in [
            "One. Two. Three.\n\nFour.",
            "One.\n\nTwo. Three.",
            "One. Two.\n\nThree.",
            "One. Two.",
            "Única frase con acentos, β y α. Otra más. Fin.",
        ] {
            let (l, r) = split_lead(t);
            let joined = if r.is_empty() { l.to_string() } else if t[l.len()..].starts_with("\n\n") { format!("{l}\n\n{r}") } else { format!("{l} {r}") };
            assert_eq!(joined, t);
        }
    }

    #[test]
    fn fingerprint_and_key() {
        // FNV-1a 64 of the empty text and of "a" (published test values).
        assert_eq!(fingerprint(""), "cbf29ce484222325");
        assert_eq!(fingerprint("a"), "af63dc4c8601ec8c");
        assert_eq!(key("https://medlineplus.gov/genetics/condition/cystic-fibrosis").as_deref(), Some("condition/cystic-fibrosis"));
        assert_eq!(key("https://medlineplus.gov/genetics/gene/CFTR/").as_deref(), Some("gene/cftr"));
        assert_eq!(key("https://medlineplus.gov/genetics/chromosome/7"), None);
        assert_eq!(key(""), None);
    }

    #[test]
    fn a_changed_beginning_shows_the_english() {
        let text = "The CFTR gene provides instructions. The protein is a channel. It moves chloride.\n\nMore.";
        let row = format!("gene/cftr\t{}\tEl gen CFTR da instrucciones. La proteína es un canal.", fingerprint("The CFTR gene provides instructions. The protein is a channel."));
        let leads = Leads::parse(Box::leak(row.into_boxed_str()));
        let url = "https://medlineplus.gov/genetics/gene/cftr";
        assert_eq!(
            leads.get(url, text),
            Some(Lead { lead: "El gen CFTR da instrucciones. La proteína es un canal.".into(), rest: "It moves chloride.\n\nMore.".into() })
        );
        assert_eq!(leads.get(url, "The CFTR gene gives instructions. The protein is a channel. It moves chloride."), None);
        assert_eq!(leads.get("https://medlineplus.gov/genetics/gene/abcd1", text), None);
    }

    /// Every line of the shipped tables: a known kind of page, a fingerprint, a translation
    /// without English left over from the original.
    #[test]
    fn shipped_tables_are_well_formed() {
        for lang in ["es"] {
            let mut keys = std::collections::HashSet::new();
            for l in table(lang).lines() {
                let f: Vec<&str> = l.split('\t').collect();
                assert_eq!(f.len(), 3, "{lang}: {l}");
                assert!(f[0].starts_with("condition/") || f[0].starts_with("gene/"), "{lang}: {l}");
                assert!(f[1].len() == 16 && f[1].bytes().all(|b| b.is_ascii_hexdigit()), "{lang}: {l}");
                assert!(!f[2].trim().is_empty(), "{lang}: {l}");
                assert!(keys.insert(f[0]), "{lang}: {} twice", f[0]);
            }
        }
    }

    /// Every text of the MedlinePlus database `MEDLINE_DB` (read only) finds its translation in
    /// the table of `LEADS_LANG` the way the program looks for it:
    /// `MEDLINE_DB=… LEADS_LANG=es cargo test -p dna-health every_text_has_its_translation -- --ignored`
    #[test]
    #[ignore]
    fn every_text_has_its_translation() {
        let db = std::env::var("MEDLINE_DB").expect("MEDLINE_DB");
        let lang = std::env::var("LEADS_LANG").unwrap_or_else(|_| "es".into());
        let c = rusqlite::Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let mut st = c.prepare("SELECT url, description FROM condition UNION ALL SELECT url, function FROM gene").unwrap();
        let rows: Vec<(String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        let leads = Leads::load(&lang);
        let missing: Vec<&str> = rows.iter().filter(|(u, t)| leads.get(u, t).is_none()).map(|(u, _)| u.as_str()).collect();
        eprintln!("{lang}: {} of {} texts translated", rows.len() - missing.len(), rows.len());
        assert!(missing.is_empty(), "{lang}: {} without translation: {:?}", missing.len(), &missing[..missing.len().min(20)]);
    }

    /// Writes the English beginnings of the MedlinePlus database `MEDLINE_DB` (read only) to
    /// `LEADS_OUT`, one `key<TAB>fingerprint<TAB>english` line each, to translate them:
    /// `MEDLINE_DB=… LEADS_OUT=… cargo test -p dna-health write_leads_to_translate -- --ignored`
    #[test]
    #[ignore]
    fn write_leads_to_translate() {
        let db = std::env::var("MEDLINE_DB").expect("MEDLINE_DB");
        let out = std::env::var("LEADS_OUT").expect("LEADS_OUT");
        let c = rusqlite::Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let mut st = c.prepare("SELECT url, description FROM condition UNION ALL SELECT url, function FROM gene").unwrap();
        let rows: Vec<(String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        let mut lines = Vec::new();
        for (url, text) in rows {
            let (lead, _) = split_lead(&text);
            let Some(k) = key(&url) else { continue };
            if lead.is_empty() {
                continue;
            }
            assert!(!lead.contains(['\t', '\n']), "{k}");
            lines.push(format!("{k}\t{}\t{lead}", fingerprint(lead)));
        }
        lines.sort();
        std::fs::write(&out, lines.join("\n") + "\n").unwrap();
        eprintln!("{} beginnings -> {out}", lines.len());
    }
}
