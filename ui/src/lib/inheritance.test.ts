import { describe, expect, it } from "vitest";
import { inheritanceList } from "@/lib/inheritance";

const es: Record<string, string> = {
  "medlineplus.inh_not_inherited": "no se hereda",
  "medlineplus.inh_autosomal_dominant": "autosómica dominante",
  "medlineplus.inh_autosomal_recessive": "autosómica recesiva",
  "medlineplus.inh_by_case": "según el caso: {{list}}",
};
const t = (k: string, o?: Record<string, unknown>) =>
  Object.entries(o ?? {}).reduce((s, [a, b]) => s.split(`{{${a}}}`).join(String(b)), es[k] ?? String(o?.defaultValue ?? k));

describe("inheritanceList", () => {
  it("says «depending on the case» when «not inherited» comes with another pattern", () => {
    expect(inheritanceList(["Autosomal dominant", "Not inherited"], t, "es")).toBe("según el caso: no se hereda o autosómica dominante");
    expect(inheritanceList(["Not inherited", "Autosomal dominant", "Autosomal recessive"], t, "es")).toBe(
      "según el caso: no se hereda, autosómica dominante o autosómica recesiva",
    );
  });
  it("keeps a single pattern or a list without «not inherited» as it is", () => {
    expect(inheritanceList(["Not inherited"], t, "es")).toBe("no se hereda");
    expect(inheritanceList(["Autosomal dominant", "Autosomal recessive"], t, "es")).toBe("autosómica dominante, autosómica recesiva");
  });
});
