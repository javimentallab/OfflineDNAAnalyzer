import { describe, expect, it } from "vitest";
import type { PgsScore, PolygenicReport } from "@/lib/api";
import { scoreTab, withTab } from "@/lib/pgsTabs";

const score = (id: string, tab?: PgsScore["tab"]) => ({ id, tab }) as PgsScore;
const report = (scores: PgsScore[]) => ({ scores }) as PolygenicReport;

describe("withTab", () => {
  it("keeps each score in its own tab only", () => {
    const r = report([score("A"), score("B", "polygenic"), score("C", "mind"), score("D", "blood_tests")]);
    expect(withTab(r, "polygenic")!.scores.map((s) => s.id)).toEqual(["A", "B"]);
    expect(withTab(r, "mind")!.scores.map((s) => s.id)).toEqual(["C"]);
    expect(withTab(r, "blood_tests")!.scores.map((s) => s.id)).toEqual(["D"]);
  });

  it("takes analyses saved before the tabs as Polygenic risk, unchanged", () => {
    const r = report([score("A"), score("B")]);
    expect(withTab(r, "polygenic")).toBe(r);
    expect(withTab(r, "mind")!.scores).toEqual([]);
    expect(scoreTab(score("A"))).toBe("polygenic");
    expect(withTab(null, "mind")).toBeNull();
  });
});
