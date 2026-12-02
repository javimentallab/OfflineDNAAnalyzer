// The fields of an ancient person as the AADR writes them (in English, with its own codes), in
// the interface language (asked by the author, 2-dic). Only the closed vocabularies are
// translated (quality, sex, «n/a» haplogroups, «BCE»/«CE» dates, the publication key), and the
// places with the program's table of them (ui/src/i18n/places.ts): proper names stay as the AADR
// writes them. Whatever does not follow the known forms is shown as it comes, never guessed. Done
// in the interface, so the analyses saved before show it too without analysing again.
import type { TFunction } from "i18next";
import { capitaliseLocale, formatNumber } from "@/lib/utils";

/// The quality assessment of the AADR: `Pass`, `Questionable`, `CRITICAL`, `FAIL`, with the
/// prefixes `PROVISIONAL_` and `MERGE_` (v66: `PROVISIONAL_PASS`, `MERGE_QUESTIONABLE`…).
const QUALITY = ["pass", "questionable", "critical", "fail"];
export function aadrQuality(raw: string, t: TFunction): string {
  const parts = raw.trim().toLowerCase().split(/[_\s]+/).filter(Boolean);
  const base = parts.pop() ?? "";
  if (!QUALITY.includes(base) || parts.length > 1 || (parts.length === 1 && !["provisional", "merge"].includes(parts[0]))) return raw;
  const q = t(`ancient.quality_value.${base}`);
  return parts.length === 1 ? t(`ancient.quality_${parts[0]}`, { q }) : q;
}

/// Molecular sex: `M`, `F` or `U`, and the karyotype when it is not the usual one (`U (XXY)`,
/// `M (XYY)`); `null` when empty.
export function aadrSex(raw: string, t: TFunction): string | null {
  const s = raw.trim();
  if (!s) return null;
  const m = /^([MFU])\s*(?:\(\s*([^)]+?)\s*\))?$/i.exec(s);
  if (!m) return s;
  const sex = t(`ancient.sex_${m[1].toLowerCase()}`);
  return m[2] ? `${sex} (${m[2]})` : sex;
}

/// The Y haplogroup of a woman (`n/a (female)`): she has no Y chromosome, so the field is not
/// shown at all (chosen by the user, 2-dic).
export function aadrNoY(raw: string): boolean {
  return /^n\/?a\b[.\s]*\(\s*female\s*\)$/i.test(raw.trim());
}

/// A haplogroup; the AADR writes «n/a» with the reason when it has none: `n/a (female)`,
/// `n/a (sex unknown)`, `n/a (<2x)` (mitochondrial coverage below 2×), also with dots for spaces.
export function aadrHaplogroup(raw: string, t: TFunction): string {
  const s = raw.trim();
  const m = /^n\/?a\b[.\s]*(?:\(([^)]*)\))?$/i.exec(s);
  if (!m) return s;
  const why = (m[1] ?? "").replace(/\./g, " ").replace(/\s+/g, " ").trim().toLowerCase();
  if (why === "female") return t("ancient.hg_na.female");
  if (why === "sex unknown") return t("ancient.hg_na.sex_unknown");
  if (/^<\s*2\s*x$/.test(why)) return t("ancient.hg_na.low_coverage");
  return why ? `${t("ancient.hg_na.none")} (${m[1].trim()})` : t("ancient.hg_na.none");
}

/// A year of the AADR in the interface language, as `calendar` writes them («2350 a. C.»).
function year(n: number, era: string, t: TFunction, lng: string): string {
  return t(era.toUpperCase() === "BCE" ? "ancient.bce" : "ancient.ce", { year: formatNumber(n, lng) });
}

/// The «Full Date» of the AADR, which has two forms: a calibrated radiocarbon range with its
/// measurement (`2624-2350 calBCE (3990±40 BP, Ua-35016)`) or an archaeological context range
/// (`650-800 CE`, `100 BCE - 200 CE`). Gives the range in the interface language and how it was
/// dated; the measurement and the laboratory stay in the original text (on hover). `null` when
/// the text does not start with one of these forms.
export function aadrDate(raw: string, t: TFunction, lng: string): { range: string; how: string } | null {
  const s = raw.trim().replace(/^"|"$/g, "").trim();
  if (/^present$/i.test(s)) return { range: t("ancient.present"), how: "" };
  const range = /^(\d+)\s*(cal)?\s*(BCE|CE)?\s*[-–]\s*(\d+)\s*(cal)?\s*(BCE|CE)\b/i.exec(s);
  const single = range ? null : /^(\d+)\s*(cal)?\s*(BCE|CE)\b/i.exec(s);
  if (!range && !single) return null;
  const cal = !!(range ? range[2] || range[5] : single![2]);
  const how = t(cal ? "ancient.dated_radiocarbon" : "ancient.dated_context");
  if (single) return { range: year(Number(single[1]), single[3], t, lng), how };
  const [, a, , eraA, b, , eraB] = range!;
  return { range: `${year(Number(a), eraA ?? eraB, t, lng)} – ${year(Number(b), eraB, t, lng)}`, how };
}

/// Journals of the AADR publication keys (v66), compact as the key writes them, and their
/// usual abbreviation. A key with a journal not listed here is shown as it comes.
const JOURNALS: Record<string, string> = {
  Nature: "Nature",
  Science: "Science",
  Cell: "Cell",
  PNAS: "PNAS",
  PNASNexus: "PNAS Nexus",
  CurrBiol: "Curr Biol",
  SciAdv: "Sci Adv",
  ScienceAdvances: "Sci Adv",
  NatComm: "Nat Commun",
  NatCommun: "Nat Commun",
  SciRep: "Sci Rep",
  MolBiolEvol: "Mol Biol Evol",
  MolBioEvol: "Mol Biol Evol",
  NatEcolEvol: "Nat Ecol Evol",
  NatHumBehav: "Nat Hum Behav",
  NatGenet: "Nat Genet",
  CommunBiol: "Commun Biol",
  GenomeBiol: "Genome Biol",
  GenomeBiolEvol: "Genome Biol Evol",
  GenomeRes: "Genome Res",
  CellGenom: "Cell Genom",
  CellRep: "Cell Rep",
  eLife: "eLife",
  iScience: "iScience",
  PLoSOne: "PLoS One",
  PLosOne: "PLoS One",
  PLoSBiol: "PLoS Biol",
  PLoSGenet: "PLoS Genet",
  PLosGenet: "PLoS Genet",
  ProcBiolSci: "Proc Biol Sci",
  AJHG: "Am J Hum Genet",
  AmJHumGenet: "Am J Hum Genet",
  AJBA: "Am J Biol Anthropol",
  Antiquity: "Antiquity",
  BioRxiv: "bioRxiv",
  bioRxiv: "bioRxiv",
  BMCBiol: "BMC Biol",
  BioTechniques: "BioTechniques",
  FrontGenet: "Front Genet",
  Genes: "Genes",
  HumBiol: "Hum Biol",
  JHumGenet: "J Hum Genet",
  HPGG: "Hum Popul Genet Genom",
  EJHG: "Eur J Hum Genet",
  AdvGenet: "Adv Genet",
  ArchaeolAnthropolSci: "Archaeol Anthropol Sci",
  JArchSci: "J Archaeol Sci",
  Levant: "Levant",
  NEA: "Near East Archaeol",
  ResSq: "Research Square",
  SciBull: "Sci Bull",
  Biology: "Biology",
  JournalModernHellenism: "Journal of Modern Hellenism",
};
const BY_LENGTH = Object.keys(JOURNALS).sort((a, b) => b.length - a.length);
/// Surname particles written in lower case and together in the keys (`delaFuente`).
const PARTICLES = ["della", "del", "de", "la", "van", "den", "der", "von", "di", "da", "le", "du"];

/// The surnames of a key, as written together: a new one starts at a capital after a lower-case
/// letter (`Agranat-TamirReich`, `O’SullivanMaixner`); particles go with the next one.
function surnames(s: string): string[] {
  const words = s.split(/(?<=\p{Ll})(?=\p{Lu})/u).filter(Boolean);
  const out: string[] = [];
  let pending: string[] = [];
  let glue = "";
  for (const w of words) {
    // `Mc` and `Mac` go with the rest of the surname (`McColl`, `McVean`).
    if (w === "Mc" || w === "Mac") {
      glue += w;
      continue;
    }
    // `dela`, `vanden`, `Di`, `De`: only particles, one after the other, before the surname
    // (`delaFuente`, `LindoDiRienzo`, `VanDeLoosdrecht`).
    const parts = particles(w.toLowerCase());
    if (parts && !glue) {
      pending.push(...(w === w.toLowerCase() ? parts : [w]));
      continue;
    }
    out.push([...pending, glue + w].join(" "));
    pending = [];
    glue = "";
  }
  if (glue) pending.push(glue);
  if (pending.length) out.push(pending.join(" "));
  return out;
}

/// A word made only of particles, split (`dela` → `de la`); `null` when it is not.
function particles(w: string): string[] | null {
  if (w === "") return [];
  for (const p of PARTICLES) {
    if (!w.startsWith(p)) continue;
    const rest = particles(w.slice(p.length));
    if (rest) return [p, ...rest];
  }
  return null;
}

/// The publication key of the AADR, first and last author, journal and year written together
/// (`WangHofmanováNature2025`), as a short citation: «Wang, Hofmanová et al., Nature 2025».
/// `Unpublished` in the interface language. A key that does not end in a known journal (and an
/// optional year) is shown as it comes.
export function aadrPublication(raw: string, t: TFunction): string {
  const key = raw.trim();
  if (/^unpublished$/i.test(key)) return t("ancient.unpublished");
  const unpublished = /^(.+?)_?Unpublished$/i.exec(key);
  if (unpublished) return t("ancient.unpublished_named", { name: unpublished[1] });
  const y = /^(.*?)(\d{4}[a-z]?)$/.exec(key);
  const rest = y ? y[1] : key;
  const journal = BY_LENGTH.find((j) => rest.endsWith(j) && rest.length > j.length);
  if (!journal) return key;
  const who = rest.slice(0, -journal.length);
  // A consortium is one author: its words apart (`The1000GenomesProjectConsortium`).
  const consortium = /Consortium$/.test(who);
  const names = consortium ? [who.split(/(?<=\p{Ll})(?=\p{Lu}|\d)|(?<=\d)(?=\p{Lu})/u).join(" ")] : surnames(who);
  if (names.length === 0) return key;
  const authors = names.length === 1 ? names[0] : [names.slice(0, -1).join(" "), names[names.length - 1]].join(", ");
  const text = t(consortium ? "ancient.pub_cite_group" : "ancient.pub_cite", { authors, journal: JOURNALS[journal], year: y ? y[2] : "" });
  return text.replace(/\s+$/, "");
}

/// The place of the AADR, «site (region, district…)»: the site, and what is in brackets apart.
/// The country, when the brackets repeat it, goes (it is in its own field). A bare «unknown» (the
/// AADR's word for a site with no name: «unknown, Alagirsky») goes too. With `names`, the places
/// in the interface language (ui/src/i18n/places.ts): the translation splits as the English,
/// so the part left out as the country is the same; a text not in the table, or whose translation
/// would split otherwise, is shown in English.
export function aadrPlace(locality: string, country: string, names?: Record<string, string> | null): { site: string; area: string } {
  const en = splitPlace(locality);
  const tr = names?.[locality];
  const t = tr ? splitPlace(tr) : null;
  const same = t && (t.parts === null) === (en.parts === null) && (t.parts?.length ?? 0) === (en.parts?.length ?? 0);
  const shown = same && t ? t : en;
  const up = (s: string) => (same ? capitaliseLocale(s) : s);
  if (!shown.parts) return { site: up(known(shown.site)), area: "" };
  const c = country.trim().toLowerCase();
  const last = en.parts!.length - 1;
  const area = shown.parts.filter((_, i) => !(i === last && c && en.parts![i].toLowerCase() === c));
  return { site: up(known(shown.site)), area: up(known(area.join(", "))) };
}

/// «site (a, b, c)» → the site and the parts in brackets (none when the text has no brackets at
/// the end, or brackets inside them: then all of it is the site).
function splitPlace(text: string): { site: string; parts: string[] | null } {
  const s = text.trim().replace(/^"|"$/g, "").trim();
  const m = /^(.+?)\s*\(([^()]*)\)\s*$/.exec(s);
  if (!m) return { site: s, parts: null };
  return { site: m[1], parts: m[2].split(",").map((x) => x.trim()).filter(Boolean) };
}

/// A list of names without the ones that are only «unknown».
function known(s: string): string {
  return s.split(",").map((x) => x.trim()).filter((x) => x && !/^unknown$/i.test(x)).join(", ");
}
