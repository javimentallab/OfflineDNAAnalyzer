// Which level sub-tab (Fiable / Con dudas / Poco fiable…) is open.

/// The tab to show after the counts change: the one open while it still has results;
/// otherwise the first one with results (the first tab when none has any). An empty tab open
/// while results are in another one looks like there are none.
export function levelTabAfter<K>(tabs: readonly K[], counts: readonly number[], open: K | null): K {
  const i = open === null ? -1 : tabs.indexOf(open);
  if (i >= 0 && counts[i] > 0) return tabs[i];
  const first = counts.findIndex((n) => n > 0);
  return tabs[first >= 0 ? first : 0];
}
