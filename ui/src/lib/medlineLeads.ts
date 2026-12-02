// The beginning of each MedlinePlus Genetics text in the interface language. MedlinePlus is
// published only in English: the program carries an automatic translation of the first two
// sentences of each text (decided by the author, 2-dic), and the rest stays in English. The
// Rust side (crates/dna-health/src/medline_lead.rs) cuts each text and checks that its
// translation is of that same beginning; here they are asked for once per report and language.
// Nothing is analysed again: a saved report gets them too, and changing the language only asks
// again.
import * as React from "react";
import { api, type HealthReport, type MedlineLead } from "@/lib/api";

export const baseLang = (l: string) => l.split("-")[0];

/// Every MedlinePlus text of a report (genes and conditions), each page once.
export function medlineItems(health: HealthReport): { url: string; text: string }[] {
  const out = new Map<string, string>();
  for (const g of health.medlineplus ?? []) {
    if (g.summary) out.set(g.summary.url, g.summary.text);
    for (const c of g.conditions) out.set(c.summary.url, c.summary.text);
  }
  return [...out].map(([url, text]) => ({ url, text }));
}

/// The translated beginnings of a report in `lang`, by page (only those the program has).
export async function loadLeads(
  a: Pick<typeof api, "medlineLeads">,
  lang: string,
  health: HealthReport,
): Promise<Map<string, MedlineLead>> {
  const out = new Map<string, MedlineLead>();
  if (baseLang(lang) === "en") return out;
  const items = medlineItems(health);
  if (items.length === 0) return out;
  const res = await a.medlineLeads(baseLang(lang), items);
  items.forEach((it, i) => {
    const r = res[i];
    if (r) out.set(it.url, r);
  });
  return out;
}

type State = { report: HealthReport | null; lang: string; leads: Map<string, MedlineLead> };
let state: State = { report: null, lang: "", leads: new Map() };
const listeners = new Set<() => void>();
const subscribe = (f: () => void) => {
  listeners.add(f);
  return () => listeners.delete(f);
};

/// Asks for the beginnings of `health` in `lang` whenever either changes. Used once, by the
/// Health page, so that the tab and the printed report have them.
export function useLoadMedlineLeads(health: HealthReport | null, lang: string) {
  React.useEffect(() => {
    if (!health?.medlineplus) return;
    let stale = false;
    loadLeads(api, lang, health)
      .then((leads) => {
        if (stale) return;
        state = { report: health, lang: baseLang(lang), leads };
        listeners.forEach((f) => f());
      })
      // Without them the texts stay in English, as before.
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [health, lang]);
}

/// The translated beginning of each page of `health` in `lang`; null: the text is shown in
/// English (an English interface, no translation of it, or not received yet).
export function useMedlineLeads(health: HealthReport, lang: string): (url: string) => MedlineLead | null {
  const s = React.useSyncExternalStore(subscribe, () => state);
  const ok = s.report === health && s.lang === baseLang(lang);
  return (url) => (ok ? (s.leads.get(url) ?? null) : null);
}
