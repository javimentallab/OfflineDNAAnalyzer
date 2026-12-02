import { describe, expect, it } from "vitest";
import { alleleName } from "./alleleName";

const es: Record<string, string> = {
  "drugs.reference_allele": "Referencia",
  "drugs.rsid_reference": "{{rs}} de referencia ({{base}})",
  "drugs.rsid_variant": "{{rs}} variante ({{base}})",
};
const t = (k: string, o?: Record<string, unknown>) =>
  Object.entries(o ?? {}).reduce((s, [a, b]) => s.split(`{{${a}}}`).join(String(b)), es[k] ?? k);

describe("alleleName", () => {
  it("translates the ABCG2 names by rsID", () => {
    expect(alleleName("rs2231142 reference (G)/rs2231142 variant (T)", t)).toBe(
      "rs2231142 de referencia (G)/rs2231142 variante (T)",
    );
  });
  it("translates a bare Reference and leaves star alleles alone", () => {
    expect(alleleName("Reference/c.520C>T", t)).toBe("Referencia/c.520C>T");
    expect(alleleName("*1/*2", t)).toBe("*1/*2");
  });
  it("copes with no name", () => {
    expect(alleleName(null, t)).toBe("");
  });
});
