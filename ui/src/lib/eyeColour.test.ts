import { describe, expect, it } from "vitest";
import type { HistoryReport, TraitsReport } from "@/lib/api";
import { historyWithoutEyeColour, traitsWithoutEyeColour } from "@/lib/eyeColour";

describe("analyses saved before eye colour was removed (patent EP2195448)", () => {
  it("lose the eye model and the GWAS eye colour group in Traits", () => {
    const old = {
      eye: { model: "eye" },
      hair: null,
      skin: null,
      blocked: [{ model: "eye", missing: [1] }, { model: "skin", missing: [2] }],
      gwas: { installed: true, findings: [{ group: "eye_color" }, { group: "hair_color" }], associations: 0, variants: 0, variants_read: 0 },
    } as unknown as TraitsReport;
    const r = traitsWithoutEyeColour(old)!;
    expect("eye" in r).toBe(false);
    expect(r.blocked.map((b) => b.model)).toEqual(["skin"]);
    expect(r.gwas.findings.map((f) => f.group)).toEqual(["hair_color"]);
  });

  it("lose the HERC2 blue-eyes variant in History", () => {
    const old = {
      variants: [{ id: "herc2_eyes" }, { id: "lct_lactase" }],
      unread: ["oca2_eyes", "herc2_eyes"],
      unread_titles: ["OCA2", "HERC2"],
      unread_snps: [{ id: "oca2_eyes" }, { id: "herc2_eyes" }],
      genes: [{ symbol: "HERC2", variants: ["herc2_eyes"] }, { symbol: "MCM6", variants: ["lct_lactase"] }],
    } as unknown as HistoryReport;
    const r = historyWithoutEyeColour(old)!;
    expect(r.variants.map((v) => v.id)).toEqual(["lct_lactase"]);
    expect(r.unread).toEqual(["oca2_eyes"]);
    expect(r.unread_titles).toEqual(["OCA2"]);
    expect(r.unread_snps?.map((s) => s.id)).toEqual(["oca2_eyes"]);
    expect(r.genes.map((g) => g.symbol)).toEqual(["MCM6"]);
  });
});
