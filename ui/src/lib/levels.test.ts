import { describe, expect, it } from "vitest";
import { levelTabAfter } from "./levels";

const TABS = ["good", "fair", "poor"] as const;

describe("levelTabAfter", () => {
  it("opens on the first level with results", () => {
    expect(levelTabAfter(TABS, [0, 3, 1], null)).toBe("fair");
    expect(levelTabAfter(TABS, [0, 0, 2], null)).toBe("poor");
  });

  it("opens on the first tab when none has results", () => {
    expect(levelTabAfter(TABS, [0, 0, 0], null)).toBe("good");
    expect(levelTabAfter(TABS, [0, 0, 0], "poor")).toBe("good");
  });

  it("keeps the tab open while it still has results", () => {
    expect(levelTabAfter(TABS, [5, 2, 0], "fair")).toBe("fair");
  });

  it("leaves a tab left empty (a gene followed, another analysis) for the first with results", () => {
    expect(levelTabAfter(TABS, [0, 0, 4], "good")).toBe("poor");
    expect(levelTabAfter(TABS, [1, 0, 4], "fair")).toBe("good");
  });

  it("leaves a tab that is no longer there", () => {
    expect(levelTabAfter(["good", "fair", "poor", "none"], [0, 0, 0, 2], "none")).toBe("none");
    expect(levelTabAfter(TABS, [0, 1, 0], "none" as never)).toBe("fair");
  });
});
