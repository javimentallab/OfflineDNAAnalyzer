import { describe, expect, it } from "vitest";
import { alleleName } from "./alleleName";

const es: Record<string, string> = {
  "drugs.reference_allele": "Referencia",
  "drugs.rsid_reference": "{{rs}} de referencia ({{base}})",
  "drugs.rsid_variant": "{{rs}} variante ({{base}})",
  "drugs.allele_name.ivacaftor non-responsive CFTR sequence": "secuencia de CFTR sin respuesta a ivacaftor",
};
const t = (k: string, o?: Record<string, unknown>) =>
  Object.entries(o ?? {}).reduce((s, [a, b]) => s.split(`{{${a}}}`).join(String(b)), es[k] ?? String(o?.defaultValue ?? k));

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
  it("translates whole English names and leaves HLA names alone", () => {
    expect(alleleName("ivacaftor non-responsive CFTR sequence/F508del", t)).toBe("secuencia de CFTR sin respuesta a ivacaftor/F508del");
    expect(alleleName("*31:01/*1.001", t)).toBe("*31:01/*1.001");
  });
  it("copes with no name", () => {
    expect(alleleName(null, t)).toBe("");
  });
});
