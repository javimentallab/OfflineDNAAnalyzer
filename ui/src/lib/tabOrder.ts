// Order of the database tabs of a section: the one with the most «Fiable» results first
// (decided by the author, 1-dic). Counted on all the results of the analysis, not on what the
// search or the followed gene leave, so the tabs do not move while the person types. A tie keeps
// the written order; a tab whose database grades nothing counts 0 and goes after.
import * as React from "react";

/** The tabs sorted by `good` (how many «Fiable» results each has), most first; ties keep the
 *  order they came in. */
export function byReliable<T>(tabs: readonly T[], good: (tab: T) => number): T[] {
  return tabs
    .map((tab, i) => ({ tab, i, n: good(tab) }))
    .sort((a, b) => b.n - a.n || a.i - b.i)
    .map((x) => x.tab);
}

/** The tab shown: the one the person chose (or a followed gene took them to), else the first
 *  of `order`, so a section opens on its database with the most «Fiable» results. */
export function useFirstTab(order: readonly string[]): [string, (tab: string) => void] {
  const [chosen, setChosen] = React.useState<string | null>(null);
  const tab = chosen !== null && order.includes(chosen) ? chosen : (order[0] ?? "");
  return [tab, setChosen];
}
