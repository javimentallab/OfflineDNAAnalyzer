import { describe, expect, it } from "vitest";
import { byReliable } from "./tabOrder";

describe("byReliable", () => {
  it("puts the tab with the most «Fiable» results first", () => {
    const good: Record<string, number> = { cpic: 3, clinvar: 10, dpwg: 0, clinpgx: 7 };
    expect(byReliable(["cpic", "clinvar", "dpwg", "clinpgx"], (t) => good[t])).toEqual(["clinvar", "clinpgx", "cpic", "dpwg"]);
  });

  it("keeps the written order on a tie and leaves the input untouched", () => {
    const tabs = ["a", "b", "c", "d"];
    expect(byReliable(tabs, (t) => (t === "c" ? 2 : 0))).toEqual(["c", "a", "b", "d"]);
    expect(tabs).toEqual(["a", "b", "c", "d"]);
  });
});
