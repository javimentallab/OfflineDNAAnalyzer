// The HPO tab of Health (decided by the author, 30-nov): only the diseases that a ClinVar
// result of yours names, at the level of that result, with the most frequent signs first.
// Computed from what the report already has (`hpo` and `findings`), so saved analyses show it
// the same way without analysing again.
import type { ConditionName, Finding, HealthReport, HpoAnnotation, HpoDisease, Reliability } from "@/lib/api";

const RANK: Record<Reliability, number> = { good: 2, fair: 1, poor: 0 };
const better = (a: Reliability, b: Reliability): Reliability => (RANK[a] >= RANK[b] ? a : b);

/// An HPO disease named by ClinVar results of yours, with their level: the best of them after
/// the reading of your file (`source`: ClinVar's own, only when the reading lowered it), as
/// MedlinePlus does. `deduced`: every one of those results was deduced by imputation.
export type HpoNamed = HpoDisease & { level: Reliability; source?: Reliability; deduced: boolean };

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
export function namedLevel(findings: Finding[], d: HpoDisease): Omit<HpoNamed, keyof HpoDisease> | null {
  const mine = findings.filter((f) => names(f, d));
  if (mine.length === 0) return null;
  const level = mine.map((f) => f.reliability).reduce(better);
  const source = mine.map((f) => f.source_level ?? f.reliability).reduce(better);
  return { level, source: source !== level ? source : undefined, deduced: mine.every((f) => f.imputed !== null) };
}

/// The genes of the HPO tab, with only the diseases named by your ClinVar results of that gene;
/// `hidden`: the diseases HPO describes for the genes of your results that none of them names
/// (those the report has; the analysis does not count every disease of a gene).
export function hpoNamed(health: HealthReport): { genes: HpoNamedGene[]; hidden: number } {
  const byGene = new Map<string, Finding[]>();
  for (const f of health.findings) for (const g of f.genes) byGene.set(g, [...(byGene.get(g) ?? []), f]);
  const genes: HpoNamedGene[] = [];
  let hidden = 0;
  for (const g of health.hpo?.genes ?? []) {
    const diseases: HpoNamed[] = [];
    for (const d of g.diseases) {
      const lv = namedLevel(byGene.get(g.symbol) ?? [], d);
      if (lv) diseases.push({ ...d, ...lv });
      else hidden++;
    }
    hidden += g.more;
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
