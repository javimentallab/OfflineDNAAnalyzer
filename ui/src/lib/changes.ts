// "What changed for you": a new analysis of a section compared with the one it replaces.
// Every result by variant or gene gets a stable key (the same in any language) and a
// classification (reliability, type of result, stars, level…). Same key with another
// classification = reclassified; only in the new one = new; only in the old one = gone.
// Old saved reports may lack fields: everything here reads them defensively.
import i18n from "@/i18n";
import { capitalise } from "@/lib/utils";
import type {
  ConditionName,
  DrugsReport,
  Finding,
  HealthReport,
  PolygenicReport,
  Reliability,
  ArchaicReport,
  TraitsReport,
  HistoryReport,
} from "@/lib/api";

/// What a database says of one result. Codes, not texts: drawn in the reader's language.
export interface ChangeClass {
  reliability?: Reliability;
  /// ClinVar type of result (`pathogenic`, `risk_factor`…), texts `category.*`.
  category?: string;
  stars?: number;
  /// Level or strength given by the database (CPIC "Strong", ClinPGx "1A"…), as it gives it.
  level?: string;
  /// How to read `level`: strength of a recommendation or level of evidence.
  levelKind?: "strength" | "evidence";
  /// The result itself when it is a word or a code (phenotype, predicted colour…).
  value?: string;
  /// Text key that names `value` in the reader's language, if there is one.
  valueKey?: string;
}

export interface ChangeItem {
  /// Database (or tab) the result comes from, as its name is written.
  base: string;
  key: string;
  title: string;
  /// Text key for the title, when it has one (shown instead of `title`).
  titleKey?: string;
  detail: string | null;
  before: ChangeClass | null;
  after: ChangeClass | null;
}

export interface SectionChanges {
  /// When the new analysis was made (ISO date).
  at: string;
  /// Databases whose version changed, appeared (`before` null) or went (`after` null).
  versions: { id: string; before: string | null; after: string | null }[];
  changed: ChangeItem[];
  added: ChangeItem[];
  removed: ChangeItem[];
  /// Totals before trimming the lists (a very long list is kept only in part).
  totals: { changed: number; added: number; removed: number };
}

/// Items kept per list: an imputed analysis can add thousands, and the save must stay small.
export const MAX_ITEMS = 300;

type Entry = Omit<ChangeItem, "before" | "after"> & { cls: ChangeClass };

const arr = <T>(x: T[] | null | undefined): T[] => (Array.isArray(x) ? x : []);
/// The disease name as the analysis gave it, marked when it is not an official name in the
/// interface language (same marks as `ConditionLabel`).
const cond = (c: ConditionName | undefined) => {
  if (!c) return null;
  if (c.local && !i18n.language.startsWith("en")) {
    const auto = c.origin === "automatic" && c.local.toLowerCase() !== c.en.toLowerCase();
    return auto ? `${c.local} (${i18n.t("condition.automatic")})` : c.local;
  }
  return i18n.language.startsWith("en") ? c.en : `${c.en} (${i18n.t("condition.english")})`;
};
const where = (x: { rsid: number | null; chrom: string; pos: number; reference: string; alternate: string }) =>
  `${x.rsid ? `rs${x.rsid}` : `${x.chrom}:${x.pos}`} ${x.reference}>${x.alternate}`;
const join = (...parts: (string | null | undefined)[]) => parts.filter((p) => p).join(" · ") || null;

function clinvar(findings: Finding[], base: string): Entry[] {
  return arr(findings).map((f) => ({
    base,
    key: `clinvar:${f.variation_id ?? `${f.chrom}:${f.pos}:${f.reference}:${f.alternate}`}`,
    title: arr(f.genes).join(", ") || `${f.chrom}:${f.pos}`,
    detail: join(where(f), cond(arr(f.conditions)[0])),
    cls: { reliability: f.reliability, category: f.category, stars: f.stars },
  }));
}

function health(r: HealthReport): Entry[] {
  const out = clinvar(r.findings, "ClinVar");
  for (const c of arr(r.classic))
    out.push({ base: "ClinVar", key: `classic:${c.id}`, title: c.gene, detail: null, cls: { reliability: c.reliability ?? undefined, value: c.result } });
  for (const p of arr(r.predictions))
    out.push({
      base: p.source === "cadd" ? "CADD" : "AlphaMissense",
      key: `${p.source}:${p.chrom}:${p.pos}:${p.reference}:${p.alternate}`,
      title: arr(p.genes).join(", ") || `${p.chrom}:${p.pos}`,
      detail: join(where(p), cond(arr(p.conditions)[0])),
      cls: { reliability: p.reliability ?? undefined },
    });
  for (const g of arr(r.gencc?.genes))
    for (const d of arr(g.diseases))
      out.push({ base: "GenCC", key: `gencc:${g.symbol}:${d.mondo}`, title: g.symbol, detail: cond(d.disease), cls: { reliability: d.reliability, value: d.best, valueKey: `gencc.class.${d.best}` } });
  for (const g of arr(r.actionability?.genes))
    for (const a of arr(g.items))
      out.push({
        base: "ClinGen Actionability",
        key: `action:${g.symbol}:${a.mondo ?? a.omim ?? a.disease?.en}:${a.context}`,
        title: g.symbol,
        detail: cond(a.disease),
        cls: { reliability: a.reliability, value: a.assertion, valueKey: `actionability.assertion.${a.assertion}` },
      });
  // Archaic variants: no level (null), or Poco fiable when deduced; the copies you carry.
  for (const v of arr(r.archaic?.variants))
    if (v.copies !== null)
      out.push({
        base: "archaic_effects",
        key: `archaic:${v.id}`,
        title: v.genes[0] ?? v.id,
        detail: v.title,
        cls: { reliability: v.reliability ?? undefined, value: String(v.copies), valueKey: `archaic.copies_${["none", "one", "two"][v.copies]}` },
      });
  return out;
}

function drugs(r: DrugsReport): Entry[] {
  const out = clinvar(r.findings, "ClinVar");
  for (const c of arr(r.cpic?.calls))
    out.push({
      base: "CPIC",
      key: `cpic:${c.gene}`,
      title: c.gene,
      detail: c.diplotype,
      cls: { reliability: c.reliability ?? undefined, value: c.phenotype ?? c.diplotype ?? undefined, valueKey: c.phenotype ? `cpic_pheno.${c.phenotype}` : undefined },
    });
  for (const d of arr(r.cpic?.recommendations))
    out.push({
      base: "CPIC",
      key: `cpic:${d.drug}:${arr(d.genes).join("+")}:${d.population}`,
      title: capitalise(d.drug),
      detail: arr(d.genes).join(", "),
      cls: { reliability: d.reliability ?? undefined, level: d.classification, levelKind: "strength" },
    });
  for (const f of arr(r.clinpgx?.findings))
    out.push({ base: "ClinPGx", key: `clinpgx:${f.id}`, title: `${f.gene} · ${f.variant}`, detail: arr(f.drugs).join(", ") || null, cls: { reliability: f.reliability ?? undefined, level: f.level, levelKind: "evidence" } });
  for (const f of arr(r.dpwg?.findings))
    out.push({ base: "DPWG", key: `dpwg:${f.guideline}:${f.gene}:${f.drug}`, title: capitalise(f.drug), detail: f.gene, cls: { reliability: f.reliability ?? undefined, value: f.phenotype ?? f.yours, valueKey: f.phenotype ? `cpic_pheno.${f.phenotype}` : undefined } });
  for (const f of arr(r.fda?.findings))
    out.push({
      base: "FDA",
      key: `fda:${f.section}:${f.drug}:${arr(f.genes).join("+")}:${f.subgroup}`,
      title: capitalise(f.drug),
      detail: arr(f.genes).join(", "),
      cls: { reliability: f.reliability },
    });
  return out;
}

function traits(r: TraitsReport): Entry[] {
  const out: Entry[] = [];
  for (const p of [r.eye, r.hair, r.skin])
    if (p)
      out.push({
        base: "hirisplex_s",
        key: `hirisplex:${p.model}`,
        title: p.model,
        titleKey: `traits.${p.model}.title`,
        detail: null,
        cls: { reliability: p.reliability, value: p.predicted, valueKey: `traits.cat.${p.model}.${p.predicted}` },
      });
  for (const x of arr(r.traits))
    out.push({ base: "traits_table", key: `trait:${x.id}`, title: x.gene, detail: `rs${x.rsid}`, cls: { reliability: x.reliability } });
  for (const f of arr(r.gwas?.findings))
    out.push({ base: "gwas_catalog", key: `gwas:${f.rsid}:${f.group}`, title: f.name, detail: join(`rs${f.rsid}`, arr(f.genes).join(", ")), cls: { reliability: f.reliability } });
  return out;
}

function polygenic(r: PolygenicReport): Entry[] {
  return arr(r.scores).map((s) => ({
    base: "pgs_catalog",
    key: `pgs:${s.id}`,
    title: s.trait_name ? s.trait_name.local ?? s.trait_name.en : s.name,
    detail: s.id,
    cls: { reliability: s.reliability },
  }));
}

function archaic(r: ArchaicReport): Entry[] {
  return arr(r.effects).map((e) => ({ base: "archaic", key: `archaic:${e.id}`, title: e.title, detail: arr(e.genes).join(", ") || null, cls: { reliability: e.reliability } }));
}

function history(r: HistoryReport): Entry[] {
  return arr(r.variants).map((v) => ({ base: "history_table", key: `history:${v.id}`, title: v.title, detail: join(v.gene, `rs${v.rsid}`), cls: { reliability: v.study_reliability } }));
}

/// Sections with results by variant or gene, and how to list them.
const EXTRACT: Record<string, (r: never) => Entry[]> = { health, drugs, traits, polygenic, archaic, history };

const sameClass = (a: ChangeClass, b: ChangeClass) =>
  a.reliability === b.reliability && a.category === b.category && (a.stars ?? null) === (b.stars ?? null) && (a.level ?? null) === (b.level ?? null) && (a.value ?? null) === (b.value ?? null);

const imputedOf = (r: unknown) => ((r as { imputed_positions?: number }).imputed_positions ?? 0) > 0;
const basesOf = (r: unknown) => arr((r as { bases_used?: { id: string; version: string }[] }).bases_used);

/// Compare the new report of a section with the one it replaces. Null when there is nothing
/// to say: no previous analysis, another kind of analysis (with and without imputation give
/// different results by design), a section without results by variant, or no change at all.
export function compareReports(section: string, before: unknown, after: unknown, now: Date = new Date()): SectionChanges | null {
  const extract = EXTRACT[section];
  if (!extract || !before || !after) return null;
  try {
    if (imputedOf(before) !== imputedOf(after)) return null;
    const old = new Map(extract(before as never).map((e) => [e.key, e]));
    // The archaic variants about health went to Health (30-nov): in an older analysis of
    // Neanderthal and Denisovan they are not results that went away.
    if (section === "archaic") for (const x of arr((after as ArchaicReport).in_health)) old.delete(`archaic:${x.id}`);
    const neu = new Map(extract(after as never).map((e) => [e.key, e]));
    const changed: ChangeItem[] = [];
    const added: ChangeItem[] = [];
    const removed: ChangeItem[] = [];
    for (const [k, e] of neu) {
      const o = old.get(k);
      const { cls, ...rest } = e;
      if (!o) added.push({ ...rest, before: null, after: cls });
      else if (!sameClass(o.cls, cls)) changed.push({ ...rest, before: o.cls, after: cls });
    }
    for (const [k, o] of old) {
      if (neu.has(k)) continue;
      const { cls, ...rest } = o;
      removed.push({ ...rest, before: cls, after: null });
    }
    const v0 = new Map(basesOf(before).map((b) => [b.id, b.version]));
    const v1 = new Map(basesOf(after).map((b) => [b.id, b.version]));
    const versions = [...new Set([...v0.keys(), ...v1.keys()])]
      .filter((id) => v0.get(id) !== v1.get(id))
      .map((id) => ({ id, before: v0.get(id) ?? null, after: v1.get(id) ?? null }));
    if (!changed.length && !added.length && !removed.length && !versions.length) return null;
    return {
      at: now.toISOString(),
      versions,
      changed: changed.slice(0, MAX_ITEMS),
      added: added.slice(0, MAX_ITEMS),
      removed: removed.slice(0, MAX_ITEMS),
      totals: { changed: changed.length, added: added.length, removed: removed.length },
    };
  } catch {
    // An unexpected shape (a very old save) must never spoil the new analysis.
    return null;
  }
}
