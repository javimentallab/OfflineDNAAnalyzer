// The HPO tab of Health (decided by the author, 30-nov): only the diseases that a ClinVar
// result of yours names, at the level of that result, with the most frequent signs first.
// Computed from what the report already has (`hpo` and `findings`), so saved analyses show it
// the same way without analysing again.
import type { ConditionName, Finding, HealthReport, HpoAnnotation, HpoDisease, Reliability } from "@/lib/api";

const RANK: Record<Reliability, number> = { good: 2, fair: 1, poor: 0 };
const better = (a: Reliability, b: Reliability): Reliability => (RANK[a] >= RANK[b] ? a : b);

/// A disease named by ClinVar results of yours, with their level: the best of them after the
/// reading of your file (`source`: ClinVar's own, only when the reading lowered it), as
/// MedlinePlus does. `deduced`: every one of those results was deduced by imputation. `ids`:
/// its HPO entries (OMIM and Orphanet often describe the same disease), with their signs
/// together and without repeating any.
export interface HpoNamed {
  ids: string[];
  name: ConditionName;
  annotations: HpoAnnotation[];
  level: Reliability;
  source?: Reliability;
  deduced: boolean;
  /// You carry one copy and the disease is recessive (`recessiveCarrier`): the card says that
  /// this makes you a carrier and that its signs are those of people with both copies.
  carrier: boolean;
}

export interface HpoNamedGene {
  symbol: string;
  diseases: HpoNamed[];
}

/// OMIM and Orphanet codes of a disease as HPO writes them (`OMIM:219700`, `ORPHA:586`).
function codes(c: ConditionName): string[] {
  const out = (c.ids ?? []).flatMap((id) => (id.startsWith("OMIM:") ? [id] : id.startsWith("Orphanet:") ? [`ORPHA:${id.slice(9)}`] : []));
  if (c.orpha_code) out.push(`ORPHA:${c.orpha_code}`);
  return out;
}

/// A result names the disease as MedlinePlus decides it: same code or same name.
function names(f: Finding, d: HpoDisease): boolean {
  const name = d.name.en.toLowerCase();
  return f.conditions.some((c) => c.en.toLowerCase() === name || codes(c).includes(d.id));
}

/// The level of what your ClinVar results of this gene say about the disease; `null` when
/// none of them names it.
export function namedLevel(findings: Finding[], d: HpoDisease): Pick<HpoNamed, "level" | "source" | "deduced"> | null {
  const mine = findings.filter((f) => names(f, d));
  if (mine.length === 0) return null;
  const level = mine.map((f) => f.reliability).reduce(better);
  const source = mine.map((f) => f.source_level ?? f.reliability).reduce(better);
  return { level, source: source !== level ? source : undefined, deduced: mine.every((f) => f.imputed !== null) };
}

/// What identifies a disease name across the databases of the report: its codes (`MONDO:…`,
/// `OMIM:…`, `Orphanet:…`) and its English name.
function diseaseKeys(c: ConditionName): string[] {
  const out = [...(c.ids ?? []), `name:${c.en.toLowerCase()}`];
  if (c.orpha_code) out.push(`Orphanet:${c.orpha_code}`);
  return out;
}

/// Two names of the same disease (same code or same English name).
export function sameDisease(a: ConditionName, b: ConditionName): boolean {
  const keys = new Set(diseaseKeys(a));
  return diseaseKeys(b).some((k) => keys.has(k));
}

/// ClinGen curations of a gene and a disease that count for its inheritance: from Moderate up.
const CLINGEN_VALID = new Set(["Definitive", "Strong", "Moderate"]);

/// You carry one copy of a disease variant of this gene and the disease is recessive, so that
/// copy makes you a carrier. Your copies: the reading of your ClinVar results that name the
/// disease (`carrier`: one copy, gene with recessive inheritance and no second variant of
/// yours in it; any other reading, nothing). The disease: whatever ClinGen (curations from
/// Moderate up) and MedlinePlus say of its inheritance must be autosomal recessive, and at
/// least one of them must say it; otherwise it is not known well enough and nothing is said.
/// It never changes a level.
export function recessiveCarrier(health: HealthReport, symbol: string, named: (c: ConditionName) => boolean): boolean {
  const mine = (health.findings ?? []).filter((f) => f.genes.includes(symbol) && f.interpretation !== "informational" && f.conditions.some(named));
  if (mine.length === 0 || mine.some((f) => f.interpretation !== "carrier")) return false;
  const names = mine.flatMap((f) => f.conditions.filter(named));
  const same = (c: ConditionName | null | undefined) => !!c && names.some((n) => sameDisease(n, c));
  const modes: boolean[] = [];
  for (const f of mine) for (const v of f.gene_validity ?? []) if (CLINGEN_VALID.has(v.classification) && same(v.disease)) modes.push(v.moi === "AR");
  for (const g of health.medlineplus ?? [])
    if (g.symbol === symbol) for (const c of g.conditions) if (same(c.matches)) for (const h of c.inheritance) modes.push(h === "Autosomal recessive");
  return modes.length > 0 && modes.every(Boolean);
}

const EVIDENCE: Record<string, number> = { PCS: 2, TAS: 1 };

/// The signs of two entries of the same disease, each once: the one that says its frequency,
/// otherwise the better documented one.
export function mergeSigns(a: HpoAnnotation[], b: HpoAnnotation[]): HpoAnnotation[] {
  const out = [...a];
  for (const x of b) {
    const i = out.findIndex((y) => y.term === x.term && y.negated === x.negated);
    if (i < 0) out.push(x);
    else {
      const y = out[i];
      const gain = (!y.frequency && !!x.frequency) || (!y.frequency === !x.frequency && (EVIDENCE[x.evidence] ?? 0) > (EVIDENCE[y.evidence] ?? 0));
      if (gain) out[i] = x;
    }
  }
  return out;
}

/// The genes of the HPO tab, with only the diseases named by your ClinVar results of that gene,
/// each disease once per level; `hidden`: the other diseases HPO describes for the genes of
/// your results, by name (analyses saved before 30-nov do not count all of them).
export function hpoNamed(health: HealthReport): { genes: HpoNamedGene[]; hidden: number } {
  const byGene = new Map<string, Finding[]>();
  for (const f of health.findings) for (const g of f.genes) byGene.set(g, [...(byGene.get(g) ?? []), f]);
  const genes: HpoNamedGene[] = [];
  let hidden = 0;
  for (const g of health.hpo?.genes ?? []) {
    const byName = new Map<string, HpoNamed>();
    const left = new Set<string>();
    for (const d of g.diseases) {
      const name = d.name.en.toLowerCase();
      const lv = namedLevel(byGene.get(g.symbol) ?? [], d);
      if (!lv) {
        left.add(name);
        continue;
      }
      const key = `${lv.level}\t${name}`;
      const same = byName.get(key);
      if (!same) byName.set(key, { ids: [d.id], name: d.name, annotations: d.annotations, ...lv, carrier: false });
      else {
        same.ids.push(d.id);
        same.annotations = mergeSigns(same.annotations, d.annotations);
        if (lv.source && (!same.source || better(lv.source, same.source) === lv.source)) same.source = lv.source;
        same.deduced &&= lv.deduced;
      }
    }
    const diseases = [...byName.values()];
    for (const d of diseases) {
      const name = d.name.en.toLowerCase();
      d.carrier = recessiveCarrier(health, g.symbol, (c) => c.en.toLowerCase() === name || codes(c).some((x) => d.ids.includes(x)));
    }
    const shown = new Set(diseases.map((d) => d.name.en.toLowerCase()));
    hidden += [...left].filter((n) => !shown.has(n)).length + g.more;
    if (diseases.length > 0) genes.push({ symbol: g.symbol, diseases });
  }
  return { genes, hidden };
}

/// HPO's frequency terms, by the middle of their range.
const FREQUENCY: Record<string, number> = {
  "HP:0040280": 1, // Obligate (100 %)
  "HP:0040281": 0.9, // Very frequent (80-99 %)
  "HP:0040282": 0.55, // Frequent (30-79 %)
  "HP:0040283": 0.17, // Occasional (5-29 %)
  "HP:0040284": 0.025, // Very rare (1-4 %)
  "HP:0040285": 0, // Excluded (0 %)
};

/// How often a sign appears in the disease (0 to 1), when HPO says it.
export function frequencyOf(a: HpoAnnotation): number | null {
  const f = a.frequency;
  if (!f) return null;
  if (f in FREQUENCY) return FREQUENCY[f];
  const count = /^(\d+)\/(\d+)$/.exec(f);
  if (count) return Number(count[2]) > 0 ? Number(count[1]) / Number(count[2]) : null;
  const pct = /^(\d+(?:\.\d+)?)%$/.exec(f);
  return pct ? Number(pct[1]) / 100 : null;
}

/// The signs of a disease, most frequent first; those without a frequency keep HPO's order
/// after them, and those the disease does not have (or never has) go last.
export function byFrequency(list: HpoAnnotation[]): HpoAnnotation[] {
  const key = (a: HpoAnnotation): [number, number] => {
    const f = frequencyOf(a);
    if (a.negated || f === 0) return [2, 0];
    return f === null ? [1, 0] : [0, -f];
  };
  return list
    .map((a, i) => ({ a, i, k: key(a) }))
    .sort((x, y) => x.k[0] - y.k[0] || x.k[1] - y.k[1] || x.i - y.i)
    .map((x) => x.a);
}

/// Signs of each disease shown before «See all».
export const HPO_SIGNS_SHOWN = 8;
