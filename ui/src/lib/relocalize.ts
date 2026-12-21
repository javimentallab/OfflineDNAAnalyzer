// A result in the language chosen, without analysing it again. What was analysed stays
// analysed (decided by the author, 2-dic): changing the language analyses nothing. Each result
// keeps what its texts come from (the id of a row of the program's own tables, the English
// original of a text of Medicines, the codes of a disease, the HPO term) and the Rust side
// (src-tauri/src/localize.rs) gives them in the new language from the same tables and databases
// an analysis in that language uses. The interface asks for each text table once per change.
// MedlinePlus keeps its English text, and the beginning of it in the language of the texts.

import {
  api,
  type ArchaicReport,
  type ConditionName,
  type DrugsReport,
  type ExtrasReport,
  type Finding,
  type GeneInfo,
  type HaploReport,
  type HealthReport,
  type HistoryReport,
  type LocalText,
  type Localized,
  type MedlineText,
  type PolygenicReport,
  type TraitsReport,
} from "@/lib/api";
import type { FamilyReport } from "@/lib/familyApi";

/// The calls this file makes (a stand-in in the tests).
export type LocalizeApi = Pick<typeof api, "localizedTexts" | "conditionNames" | "hpoNames" | "medlineLeads">;

/// Sections whose results have texts that follow the language. Ancestry and Ancient
/// populations have none (their texts are the interface's).
export const RELOCALIZED = ["health", "drugs", "polygenic", "extras", "archaic", "traits", "haplogroups", "history", "family"] as const;
export type RelocalizedSection = (typeof RELOCALIZED)[number];

export const baseLang = (l: string) => l.split("-")[0];

/// Whether the texts of `r` are in another language than `lang`: false for a result with no
/// language (Ancestry, Ancient populations); true when `text_lang` is empty (saved before 2-dic:
/// not known for sure).
export function needsRelocalize(r: Localized | null | undefined, lang: string): boolean {
  const now = r ? (r.text_lang ?? r.lang) : undefined;
  if (now === undefined) return false;
  // Health saved before the beginnings of MedlinePlus were translated: they are put once.
  const leadsMissing = baseLang(lang) !== "en" && medlineTexts(r).some((t) => t.lead === undefined);
  return baseLang(now) !== baseLang(lang) || leadsMissing || dpwgOldTexts(r);
}

/// Medicines saved before 21-dic: its DPWG texts are DPWG's wording or its machine translation,
/// not the program's summaries. They are put once from the English originals, in any language.
function dpwgOldTexts(r: unknown): boolean {
  const d = (r as DrugsReport | null)?.dpwg;
  return !!d && Array.isArray(d.findings) && d.findings.length > 0 && !d.own_words;
}

/// Every MedlinePlus text of a Health result (genes and conditions; none in other results).
export function medlineTexts(r: unknown): MedlineText[] {
  const list = (r as HealthReport | null)?.medlineplus;
  if (!Array.isArray(list)) return [];
  return list.flatMap((g) => [...(g.summary ? [g.summary] : []), ...g.conditions.map((c) => c.summary)]);
}

/// The MedlinePlus texts with their first two sentences in `lang` (in English: none), each page
/// asked once.
async function medlineLeads(a: LocalizeApi, lang: string, r: HealthReport) {
  const texts = medlineTexts(r);
  if (texts.length === 0) return;
  const byUrl = new Map(texts.map((t) => [t.url, t.text]));
  const urls = [...byUrl.keys()];
  const res = baseLang(lang) === "en" ? [] : await a.medlineLeads(baseLang(lang), urls.map((url) => ({ url, text: byUrl.get(url)! })));
  const got = new Map(urls.map((u, i) => [u, res[i] ?? null]));
  for (const t of texts) t.lead = got.get(t.url) ?? null;
}

/// Medicines saved before 2-dic in a language other than English keep their texts (CPIC,
/// ClinPGx, DPWG, FDA) in the language of the analysis: only «Analyse again» changes them.
/// That language, when it is not `lang`; otherwise null.
export function drugsLangStuck(r: DrugsReport | null | undefined, lang: string): string | null {
  if (!r?.legacy || !r.lang) return null;
  const a = baseLang(r.lang);
  return a !== "en" && a !== baseLang(lang) ? r.lang : null;
}

/// Texts of one table for these keys (each asked once).
async function table(a: LocalizeApi, lang: string, name: string, keys: string[]): Promise<Map<string, LocalText>> {
  const unique = [...new Set(keys)];
  const out = new Map<string, LocalText>();
  if (unique.length === 0) return out;
  const res = await a.localizedTexts(lang, name, unique);
  unique.forEach((k, i) => {
    const r = res[i];
    if (r) out.set(k, r);
  });
  return out;
}

/// A translator of Medicines texts from their English originals (unknown: as they are).
async function translator(a: LocalizeApi, lang: string, kind: string, keys: string[]): Promise<(en: string) => string> {
  const m = await table(a, lang, kind, keys);
  return (en) => m.get(en)?.texts[0] ?? en;
}

function isConditionName(o: unknown): o is ConditionName {
  if (!o || typeof o !== "object" || Array.isArray(o)) return false;
  const c = o as Record<string, unknown>;
  return typeof c.en === "string" && "local" in c && "origin" in c && "orpha_code" in c;
}

/// Every disease name of a result, wherever it is (findings, ClinGen, GenCC, HPO…).
function conditionNames(root: unknown): ConditionName[] {
  const out: ConditionName[] = [];
  const stack: unknown[] = [root];
  while (stack.length > 0) {
    const o = stack.pop();
    if (!o || typeof o !== "object") continue;
    if (isConditionName(o)) out.push(o);
    else if (Array.isArray(o)) stack.push(...o);
    else stack.push(...Object.values(o));
  }
  return out;
}

/// The disease names in `lang`, as an analysis in that language gives them; the Orphanet code
/// stays when the new language has no Orphanet (English). Returns `orphanet_available`.
async function renameConditions(a: LocalizeApi, lang: string, root: unknown): Promise<string | null> {
  const names = conditionNames(root);
  if (names.length === 0) return null;
  const key = (c: ConditionName) => `${c.en}\u0000${(c.ids ?? []).join(",")}\u0000${c.orpha_code ?? ""}`;
  const asked = new Map<string, ConditionName>();
  for (const c of names) if (!asked.has(key(c))) asked.set(key(c), c);
  const list = [...asked.values()];
  const res = await a.conditionNames(
    lang,
    list.map((c) => ({ en: c.en, ids: c.ids ?? [], orpha_code: c.orpha_code })),
  );
  const got = new Map(list.map((c, i) => [key(c), res.names[i]]));
  for (const c of names) {
    const n = got.get(key(c));
    if (!n) continue;
    c.local = n.local;
    c.origin = n.origin;
    c.orpha_code = n.orpha_code ?? c.orpha_code;
  }
  return res.orphanet_available;
}

/// The Orphanet tab of each gene from its disease names, as the analysis builds it
/// (crates/dna-health/src/genes.rs): those of its ClinVar results, then those of ClinGen.
function rebuildOrphanet(genes: GeneInfo[], findings: Finding[]) {
  for (const g of genes) {
    const list: { code: string; name: string }[] = [];
    const add = (c: ConditionName) => {
      if (c.orpha_code && !list.some((o) => o.code === c.orpha_code)) list.push({ code: c.orpha_code, name: c.local ?? c.en });
    };
    for (const f of findings) if (f.genes.includes(g.symbol)) f.conditions.forEach(add);
    for (const d of g.clingen) add(d.disease);
    g.orphanet = list;
  }
}

/// The texts of the archaic variants (Neanderthal and Denisovan, and those of Health).
type EffectTexts = { id: string; title: string; effect: string; detail: string; note: string; untranslated: boolean };

async function archaicEffects(a: LocalizeApi, lang: string, list: EffectTexts[]): Promise<Map<string, LocalText>> {
  const m = await table(a, lang, "archaic_effects", list.map((e) => e.id));
  for (const e of list) {
    const x = m.get(e.id);
    if (!x) continue;
    [e.title, e.effect, e.detail, e.note] = x.texts;
    e.untranslated = x.untranslated;
  }
  return m;
}

async function health(a: LocalizeApi, lang: string, r: HealthReport) {
  if (r.defences) {
    const m = await table(a, lang, "defences", r.defences.variants.map((v) => v.id));
    for (const v of r.defences.variants) {
      const x = m.get(v.id);
      if (!x) continue;
      [v.title, v.what, v.none, v.one, v.two, v.tradeoff, v.population, v.infections, v.level_note] = x.texts;
      v.untranslated = x.untranslated;
    }
  }
  if (r.archaic) await archaicEffects(a, lang, r.archaic.variants);
  r.orphanet_available = await renameConditions(a, lang, r);
  rebuildOrphanet(r.genes, r.findings);
  if (r.hpo) {
    const ids = Object.keys(r.hpo.terms);
    const res = await a.hpoNames(lang, ids);
    for (const id of ids) {
      const term = r.hpo.terms[id];
      const english = term.en ?? term.name;
      const local = res.names[id];
      term.name = local ?? english;
      term.en = local ? english : null;
    }
    r.hpo.translation = res.translation;
  }
  await medlineLeads(a, lang, r);
}

const byText = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

async function drugs(a: LocalizeApi, lang: string, r: DrugsReport) {
  // The DPWG texts are put below from their English originals, so they become the program's
  // summaries (21-dic). One saved before 2-dic in another language has no originals and keeps
  // its texts (see below): marked too, so it is not asked again.
  r.dpwg.own_words = true;
  await renameConditions(a, lang, r);
  rebuildOrphanet(r.genes, r.findings);
  if (r.legacy) {
    // Saved before 2-dic: analysed in English or in Spanish (the only languages with tables
    // then), whatever the saved analysis says. Its medicine names tell which: in English, some
    // of them have a Spanish translation.
    const names = r.cpic.recommendations.map((x) => x.drug);
    const fdaNames = r.fda ? [...r.fda.findings.map((f) => f.drug), ...r.fda.no_change] : [];
    const cpicEs = await translator(a, "es", "cpic", names);
    const fdaEs = await translator(a, "es", "fda", fdaNames);
    if (names.some((n) => cpicEs(n) !== n) || fdaNames.some((n) => fdaEs(n) !== n)) r.lang = "en";
    else if (names.length + fdaNames.length > 0) r.lang = "es";
    // In Spanish the English originals are not there: those texts stay (the page says so).
    if (baseLang(r.lang ?? "en") !== "en") return;
  }

  // CPIC: recommendations and the consultation text of each gene.
  const recs = r.cpic.recommendations;
  const recEn = recs.map((x) => x.en ?? { drug: x.drug, implications: x.implications, recommendation: x.recommendation, comments: x.comments });
  const consultationEn: Record<string, string> = { ...(r.cpic.consultation_en ?? {}) };
  for (const c of r.cpic.calls) if (c.consultation) consultationEn[c.gene] ??= c.consultation;
  const cpic = await translator(a, lang, "cpic", [
    ...recEn.flatMap((e) => [e.drug, e.recommendation, ...Object.values(e.implications), ...(e.comments ? [e.comments] : [])]),
    ...Object.values(consultationEn),
  ]);
  recs.forEach((x, i) => {
    const e = recEn[i];
    x.drug = cpic(e.drug);
    x.implications = Object.fromEntries(Object.entries(e.implications).map(([k, v]) => [k, cpic(v)]));
    x.recommendation = cpic(e.recommendation);
    x.comments = e.comments === null ? null : cpic(e.comments);
    x.en = e;
  });
  recs.sort((x, y) => byText(x.drug, y.drug) || byText(x.population, y.population));
  for (const c of r.cpic.calls) if (c.consultation) c.consultation = cpic(consultationEn[c.gene]);
  r.cpic.consultation_en = consultationEn;

  // ClinPGx: the text of each genotype, the medicines and the diseases.
  const pgx = r.clinpgx.findings;
  for (const f of pgx) {
    f.drugs_en ??= f.drugs;
    f.phenotypes_en ??= f.phenotypes;
    for (const t of f.texts) t.text_en ??= t.text;
  }
  const pgxName = await translator(a, lang, "clinpgx_name", pgx.flatMap((f) => [...f.drugs_en!, ...f.phenotypes_en!]));
  const pgxText = await translator(a, lang, "clinpgx", pgx.flatMap((f) => f.texts.map((t) => t.text_en!)));
  for (const f of pgx) {
    f.drugs = f.drugs_en!.map(pgxName);
    f.phenotypes = f.phenotypes_en!.map(pgxName);
    for (const t of f.texts) t.text = pgxText(t.text_en!);
  }

  // DPWG.
  const dpwgEn = r.dpwg.findings.map(
    (f) =>
      f.en ?? { drugs: f.drug ? f.drug.split(", ") : [], description: f.description, recommendation: f.recommendation, alt: f.alt, evidence: f.evidence, relevance: f.relevance },
  );
  const dpwgNoChange = r.dpwg.no_change_en ?? r.dpwg.no_change;
  const dpwg = await translator(a, lang, "dpwg", [
    ...dpwgEn.flatMap((e) => [...e.drugs, e.description, e.recommendation, ...(e.alt ?? []), ...(e.evidence ? [e.evidence] : []), ...(e.relevance ? [e.relevance] : [])]),
    ...dpwgNoChange,
  ]);
  r.dpwg.findings.forEach((f, i) => {
    const e = dpwgEn[i];
    f.drug = e.drugs.map(dpwg).filter((d) => d !== "").join(", ");
    f.description = dpwg(e.description);
    f.recommendation = dpwg(e.recommendation);
    f.alt = e.alt ? [dpwg(e.alt[0]), dpwg(e.alt[1])] : null;
    f.evidence = e.evidence ? dpwg(e.evidence) || null : null;
    f.relevance = e.relevance ? dpwg(e.relevance) || null : null;
    f.en = e;
  });
  r.dpwg.findings.sort((x, y) => Number(y.action) - Number(x.action) || byText(x.drug, y.drug));
  const dpwgPairs = dpwgNoChange.map((en) => [dpwg(en), en] as const).sort((x, y) => byText(x[0], y[0]));
  r.dpwg.no_change = dpwgPairs.map((p) => p[0]);
  r.dpwg.no_change_en = dpwgPairs.map((p) => p[1]);

  // FDA (missing in reports saved before its table).
  if (r.fda) {
    const fda = r.fda;
    const fdaEn = fda.findings.map((f) => f.en ?? { drug: f.drug, subgroup: f.subgroup, description: f.description });
    const fdaNoChange = fda.no_change_en ?? fda.no_change;
    const name = await translator(a, lang, "fda", [...fdaEn.flatMap((e) => [e.drug, e.subgroup]), ...fdaNoChange]);
    const text = await translator(a, lang, "fda_text", fdaEn.map((e) => e.description));
    fda.findings.forEach((f, i) => {
      const e = fdaEn[i];
      f.drug = name(e.drug);
      f.subgroup = name(e.subgroup);
      f.description = text(e.description);
      f.translated = f.description !== e.description;
      f.en = e;
    });
    fda.findings.sort((x, y) => x.section - y.section || byText(x.drug, y.drug));
    const pairs = fdaNoChange.map((en) => [name(en), en] as const).sort((x, y) => byText(x[0], y[0]));
    fda.no_change = pairs.map((p) => p[0]);
    fda.no_change_en = pairs.map((p) => p[1]);
  }
}

async function polygenic(a: LocalizeApi, lang: string, r: PolygenicReport) {
  // The names of the traits ({en, local, origin, orpha_code}), from the program's table.
  const names = conditionNames(r);
  const m = await table(a, lang, "polygenic_trait", names.map((n) => n.en));
  for (const n of names) {
    const x = m.get(n.en);
    if (!x) continue;
    const [local, origin, orpha] = x.texts;
    n.local = local || null;
    n.origin = (origin || null) as ConditionName["origin"];
    n.orpha_code = orpha || n.orpha_code;
  }
}

async function traits(a: LocalizeApi, lang: string, r: TraitsReport) {
  const list = r.gwas.findings;
  const m = await table(a, lang, "gwas", list.map((f) => f.group));
  for (const f of list) {
    const x = m.get(f.group);
    if (!x) continue;
    f.name = x.texts[0];
    f.name_origin = x.texts[1] as typeof f.name_origin;
  }
}

async function archaic(a: LocalizeApi, lang: string, r: ArchaicReport) {
  const ids = [...r.effects.map((e) => e.id), ...(r.in_health ?? []).map((e) => e.id)];
  const m = await archaicEffects(a, lang, r.effects);
  // Those of Health: only their titles here.
  const rest = await table(a, lang, "archaic_effects", ids.filter((id) => !m.has(id)));
  const title = (id: string, old: string) => (m.get(id) ?? rest.get(id))?.texts[0] ?? old;
  for (const e of r.in_health ?? []) e.title = title(e.id, e.title);
  for (const g of [r.vindija, r.denisova]) for (const e of g.effects) e.title = title(e.effect, e.title);
  for (const f of r.frequencies) if (f.kind === "effect") f.title = title(f.id, f.title);
  for (const g of r.genes) g.effects = g.effects.map(([id, t]): [string, string] => [id, title(id, t)]);
}

async function history(a: LocalizeApi, lang: string, r: HistoryReport) {
  const m = await table(a, lang, "history", [...r.variants.map((v) => v.id), ...r.unread]);
  for (const v of r.variants) {
    const x = m.get(v.id);
    if (!x) continue;
    [v.title, v.trait, v.history, v.note] = x.texts;
    v.untranslated = x.untranslated;
  }
  r.unread_titles = r.unread.map((id, i) => m.get(id)?.texts[0] ?? r.unread_titles[i] ?? id);
}

async function haplogroups(a: LocalizeApi, lang: string, r: HaploReport) {
  for (const [tree, name] of [
    [r.mt, "haplo_mt"],
    [r.y, "haplo_y"],
  ] as const) {
    const m = await table(a, lang, name, tree.path.filter((b) => b.origin).map((b) => b.name));
    for (const b of tree.path) {
      const x = b.origin && m.get(b.name);
      if (!b.origin || !x) continue;
      [b.origin.place, b.origin.story] = x.texts;
      b.origin.when = x.texts[2] || null;
    }
  }
}

/// A copy of `r` with its texts in `lang` (and `text_lang` = `lang`).
export async function relocalize<T extends Localized>(section: RelocalizedSection, r: T, lang: string, a: LocalizeApi = api): Promise<T> {
  const out = structuredClone(r);
  switch (section) {
    case "health":
      await health(a, lang, out as unknown as HealthReport);
      break;
    case "drugs":
      await drugs(a, lang, out as unknown as DrugsReport);
      break;
    case "polygenic":
      await polygenic(a, lang, out as unknown as PolygenicReport);
      break;
    case "traits":
      await traits(a, lang, out as unknown as TraitsReport);
      break;
    case "archaic":
      await archaic(a, lang, out as unknown as ArchaicReport);
      break;
    case "history":
      await history(a, lang, out as unknown as HistoryReport);
      break;
    case "haplogroups":
      await haplogroups(a, lang, out as unknown as HaploReport);
      break;
    case "extras":
      await renameConditions(a, lang, out as unknown as ExtrasReport);
      break;
    case "family":
      await renameConditions(a, lang, out as unknown as FamilyReport);
      break;
  }
  out.text_lang = lang;
  return out;
}
