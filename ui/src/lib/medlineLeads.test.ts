import { describe, expect, it } from "vitest";
import type { HealthReport, MedlineLead } from "./api";
import { loadLeads, medlineItems } from "./medlineLeads";

const text = (url: string, t: string) => ({ name: url, url, text: t, reviewed: null });

function report(): HealthReport {
  return {
    medlineplus: [
      {
        symbol: "CFTR",
        summary: text("gene/cftr", "The CFTR gene. More."),
        conditions: [{ summary: text("condition/cf", "Cystic fibrosis. More."), inheritance: [], reliability: "good", matches: null }],
        reliability: "good",
      },
      // The same condition under another gene is asked for once.
      { symbol: "X", summary: null, conditions: [{ summary: text("condition/cf", "Cystic fibrosis. More."), inheritance: [], reliability: null, matches: null }], reliability: null },
    ],
  } as unknown as HealthReport;
}

describe("MedlinePlus beginnings", () => {
  it("asks for each page once", () => {
    expect(medlineItems(report()).map((i) => i.url)).toEqual(["gene/cftr", "condition/cf"]);
    expect(medlineItems({ medlineplus: null } as unknown as HealthReport)).toEqual([]);
  });

  it("keeps only the translated ones, and asks nothing in English", async () => {
    const asked: string[] = [];
    const a = {
      medlineLeads: async (lang: string, items: { url: string; text: string }[]) => {
        asked.push(lang);
        return items.map((i): MedlineLead | null => (i.url === "gene/cftr" ? { lead: "El gen CFTR.", rest: "More." } : null));
      },
    };
    const m = await loadLeads(a, "es-ES", report());
    expect(asked).toEqual(["es"]);
    expect([...m]).toEqual([["gene/cftr", { lead: "El gen CFTR.", rest: "More." }]]);
    expect((await loadLeads(a, "en", report())).size).toBe(0);
    expect(asked).toEqual(["es"]);
  });
});
