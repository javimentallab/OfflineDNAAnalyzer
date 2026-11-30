import { describe, expect, it } from "vitest";
import type { DrugsReport, Finding, HealthReport } from "@/lib/api";
import { compareReports, MAX_ITEMS } from "./changes";

const finding = (id: number, over: Partial<Finding> = {}): Finding => ({
  variation_id: id,
  rsid: id,
  chrom: "1",
  pos: id,
  reference: "A",
  alternate: "G",
  genes: [`G${id}`],
  conditions: [{ en: "Some disease", local: "Una enfermedad", origin: "official", orpha_code: null }],
  gene_validity: [],
  significance: "Pathogenic",
  category: "pathogenic",
  stars: 1,
  review: "",
  consequence: [],
  allele_frequency: null,
  frequency_source: null,
  alphamissense: null,
  cadd: null,
  genotype: "AG",
  imputed: null,
  copies: 1,
  zygosity: "heterozygous",
  acmg: false,
  inheritance: [],
  interpretation: "carrier",
  reliability: "fair",
  reasons: [],
  ...over,
});

// Only what the comparison reads; the rest of the report does not matter here.
const health = (findings: Finding[], version = "2026-10", extra: Partial<HealthReport> = {}) =>
  ({ findings, classic: [], predictions: [], bases_used: [{ id: "clinvar_grch37", version }], imputed_positions: 0, ...extra }) as unknown as HealthReport;

describe("compareReports", () => {
  it("finds reclassified, new and gone results, and the versions", () => {
    const before = health([finding(1), finding(2), finding(3)]);
    const after = health([finding(1), finding(2, { reliability: "good", stars: 2 }), finding(4)], "2026-11");
    const c = compareReports("health", before, after, new Date("2026-11-21T10:00:00Z"))!;
    expect(c.at).toBe("2026-11-21T10:00:00.000Z");
    expect(c.versions).toEqual([{ id: "clinvar_grch37", before: "2026-10", after: "2026-11" }]);
    expect(c.changed.map((x) => x.key)).toEqual(["clinvar:2"]);
    expect(c.changed[0].before).toMatchObject({ reliability: "fair", stars: 1 });
    expect(c.changed[0].after).toMatchObject({ reliability: "good", stars: 2 });
    expect(c.added.map((x) => x.key)).toEqual(["clinvar:4"]);
    expect(c.removed.map((x) => x.key)).toEqual(["clinvar:3"]);
    expect(c.removed[0].detail).toContain("Una enfermedad");
    expect(c.totals).toEqual({ changed: 1, added: 1, removed: 1 });
  });

  it("says nothing changed for you when only the version moved", () => {
    const c = compareReports("health", health([finding(1)]), health([finding(1)], "2026-11"))!;
    expect(c.changed.length + c.added.length + c.removed.length).toBe(0);
    expect(c.versions).toHaveLength(1);
  });

  it("returns null when there is nothing to compare or nothing changed", () => {
    expect(compareReports("health", null, health([finding(1)]))).toBeNull();
    expect(compareReports("health", health([finding(1)]), health([finding(1)]))).toBeNull();
    expect(compareReports("ancestry", { bases_used: [] }, { bases_used: [] })).toBeNull();
  });

  it("does not compare an analysis with imputation with one without", () => {
    expect(compareReports("health", health([finding(1)]), health([finding(2)], "2026-10", { imputed_positions: 5000 }))).toBeNull();
  });

  it("survives old saved reports that lack fields", () => {
    const old = { findings: [finding(1)] };
    const c = compareReports("health", old, health([finding(1), finding(2)]))!;
    expect(c.added.map((x) => x.key)).toEqual(["clinvar:2"]);
    expect(c.versions).toEqual([{ id: "clinvar_grch37", before: null, after: "2026-10" }]);
    // A report without the lists at all gives no error.
    expect(compareReports("drugs", {}, { findings: [] })).toBeNull();
  });

  it("compares the medicines by gene, recommendation and level", () => {
    const drugs = (phenotype: string, classification: string, level: string) =>
      ({
        findings: [],
        bases_used: [],
        imputed_positions: 0,
        cpic: {
          calls: [{ gene: "CYP2C19", diplotype: "*1/*2", phenotype, reliability: "good" }],
          recommendations: [{ drug: "clopidogrel", genes: ["CYP2C19"], population: "general", classification, reliability: "good" }],
        },
        clinpgx: { installed: true, total: 1, findings: [{ id: "x1", gene: "CYP2C19", variant: "rs4244285", drugs: ["clopidogrel"], level, reliability: "good" }] },
        dpwg: { installed: false, findings: [], no_change: [], unreadable: [], not_read: [] },
      }) as unknown as DrugsReport;
    const c = compareReports("drugs", drugs("Normal Metabolizer", "Strong", "1A"), drugs("Intermediate Metabolizer", "Moderate", "1B"))!;
    expect(c.changed.map((x) => x.base).sort()).toEqual(["CPIC", "CPIC", "ClinPGx"]);
    const call = c.changed.find((x) => x.key === "cpic:CYP2C19")!;
    expect(call.after?.valueKey).toBe("cpic_pheno.Intermediate Metabolizer");
  });

  it("keeps long lists short but counts them all", () => {
    const many = Array.from({ length: MAX_ITEMS + 20 }, (_, i) => finding(i + 1));
    const c = compareReports("health", health([]), health(many))!;
    expect(c.added).toHaveLength(MAX_ITEMS);
    expect(c.totals.added).toBe(MAX_ITEMS + 20);
  });
});

describe("archaic variants moved to Health", () => {
  const effect = (id: string, copies: number | null) => ({ id, title: id, genes: [id.toUpperCase()], reliability: "good", copies });
  const variant = (id: string, copies: number | null, reliability: "poor" | null = null) => ({ id, title: id, genes: [id.toUpperCase()], reliability, copies });

  it("lists the ones read in Health, by the copies you carry", () => {
    const after = health([], "2026-10", { archaic: { missing_base: null, variants: [variant("oas1", 2), variant("pgr", null)] } } as unknown as Partial<HealthReport>);
    const c = compareReports("health", health([]), after)!;
    expect(c.added.map((x) => [x.key, x.after?.value, x.after?.reliability])).toEqual([["archaic:oas1", "2", undefined]]);
  });

  it("does not count them as gone from Neanderthal and Denisovan", () => {
    const before = { effects: [effect("oas1", 2), effect("bnc2", 1)], bases_used: [], imputed_positions: 0 };
    const after = { effects: [effect("bnc2", 1)], in_health: [{ id: "oas1", title: "OAS1" }], bases_used: [], imputed_positions: 0 };
    expect(compareReports("archaic", before, after)).toBeNull();
  });
});
