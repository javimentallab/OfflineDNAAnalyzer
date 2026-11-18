import { describe, expect, it } from "vitest";
import type { AncestryReport } from "@/lib/api";
import { regionFromAncestry } from "@/lib/worldRegions";

const report = (refs: Record<string, [string, number][]>): AncestryReport =>
  ({
    references: Object.entries(refs).map(([id, comps]) => ({ id, components: comps.map(([code, share]) => ({ code, share })) })),
  }) as unknown as AncestryReport;

describe("regionFromAncestry", () => {
  it("adds up the components of each region (public sample of M. Sporny, SGDP)", () => {
    const r = regionFromAncestry(
      report({
        sgdp: [
          ["sgdp_south_asia", 0.276],
          ["sgdp_nw_south_asia", 0.161],
          ["sgdp_ne_europe", 0.154],
          ["sgdp_nw_europe", 0.129],
          ["sgdp_caucasus", 0.095],
          ["sgdp_italy_balkans", 0.084],
          ["sgdp_iberia", 0.018],
        ],
      }),
    );
    expect(r?.region).toBe("south_asia");
    expect(r?.share).toBeCloseTo(0.437, 3);
  });

  it("prefers SGDP, then HGDP, then 1000 Genomes", () => {
    const r = regionFromAncestry(report({ imputation_panel: [["kg_iberia", 0.9]], hgdp: [["hgdp_italy", 0.6], ["hgdp_basque", 0.4]] }));
    expect(r).toMatchObject({ region: "italy", reference: "hgdp" });
  });

  it("uses the reference by country only when there is no other", () => {
    const ho = {
      references: [
        {
          id: "aadr_ho",
          components: [
            { code: "ES_catalonia", share: 0.4, world_region: "iberia" },
            { code: "IT", share: 0.3, world_region: "italy" },
            { code: "ES", share: 0.2, world_region: "iberia" },
          ],
        },
      ],
    } as unknown as AncestryReport;
    expect(regionFromAncestry(ho)).toMatchObject({ region: "iberia", reference: "aadr_ho" });
    const both = { references: [...ho.references, ...report({ hgdp: [["hgdp_italy", 0.6]] }).references] } as AncestryReport;
    expect(regionFromAncestry(both)).toMatchObject({ region: "italy", reference: "hgdp" });
  });

  it("gives nothing without Ancestry", () => {
    expect(regionFromAncestry(null)).toBeNull();
    expect(regionFromAncestry(report({ sgdp: [] }))).toBeNull();
  });
});
