// The polygenic scores by the tab that shows them (decided by the author, 1-dic): Polygenic
// risk, Traits → Mind and behaviour and Health → Blood tests. One analysis (Polygenic risk)
// computes them all; each tab shows only its own (crates/dna-polygenic, `traits::Trait::tab`).
import type { PgsScore, PolygenicReport } from "@/lib/api";

export type PgsTab = "polygenic" | "mind" | "blood_tests";

/** The tab of a score; analyses saved before 1-dic only had those of Polygenic risk. */
export const scoreTab = (s: PgsScore): PgsTab => s.tab ?? "polygenic";

/** The report with only the scores of one tab (the same object when nothing is left out). */
export function withTab(r: PolygenicReport | null, tab: PgsTab): PolygenicReport | null {
  if (!r) return null;
  const scores = r.scores.filter((s) => scoreTab(s) === tab);
  return scores.length === r.scores.length ? r : { ...r, scores };
}
