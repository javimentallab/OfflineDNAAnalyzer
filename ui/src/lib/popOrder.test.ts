import { describe, expect, it } from "vitest";
import { byShownName, superpopOf } from "@/lib/popOrder";

describe("byShownName", () => {
  it("sorts by continent, then by population, by the names shown", () => {
    const names: Record<string, string> = { IBS: "Ibéricos", TSI: "Toscanos", YRI: "Yoruba", ESN: "Esan", JPT: "Japoneses" };
    const groups: Record<string, string> = { EUR: "Europa", AFR: "África", EAS: "Asia oriental" };
    const pops = ["IBS", "TSI", "JPT", "YRI", "ESN"];
    const out = byShownName(pops, "es", (p) => names[p], (p) => groups[superpopOf(p)]);
    // África before Asia (the accent does not count), Europa last; Esan before Yoruba.
    expect(out).toEqual(["ESN", "YRI", "JPT", "IBS", "TSI"]);
  });

  it("leaves the input as it was", () => {
    const pops = ["b", "a"];
    byShownName(pops, "en", (p) => p);
    expect(pops).toEqual(["b", "a"]);
  });
});
