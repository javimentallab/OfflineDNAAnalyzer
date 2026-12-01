import { describe, expect, it } from "vitest";
import type { Finding, HealthReport, HpoAnnotation, HpoDisease, Reliability } from "./api";
import { byFrequency, frequencyOf, hpoNamed, recessiveCarrier } from "./hpo";

const name = (en: string, ids: string[] = []) => ({ en, local: null, origin: null, orpha_code: null, ids });

function finding(gene: string, condition: ReturnType<typeof name>, reliability: Reliability, extra: Partial<Finding> = {}): Finding {
  return { genes: [gene], conditions: [condition], reliability, imputed: null, ...extra } as Finding;
}

function sign(term: string, frequency: string | null = null, negated = false): HpoAnnotation {
  return { term, evidence: "PCS", reliability: "good", negated, frequency, onset: null, sex: null };
}

function disease(id: string, en: string, in_results: boolean): HpoDisease {
  return { id, name: name(en), in_results, annotations: [sign("HP:1")] };
}

function report(findings: Finding[], genes: { symbol: string; diseases: HpoDisease[]; more?: number }[]): HealthReport {
  return { findings, hpo: { release: null, translation: null, terms: {}, genes: genes.map((g) => ({ more: 0, ...g })) } } as unknown as HealthReport;
}

describe("hpoNamed", () => {
  it("keeps only the diseases a ClinVar result of the gene names, by code or by name", () => {
    const r = report(
      [finding("CFTR", name("Cystic fibrosis", ["OMIM:219700"]), "good"), finding("GJB2", name("Deafness, autosomal recessive 1A"), "fair")],
      [
        { symbol: "CFTR", diseases: [disease("OMIM:219700", "Cystic fibrosis", true), disease("ORPHA:1", "Something else", false)] },
        { symbol: "GJB2", diseases: [disease("OMIM:220290", "DEAFNESS, AUTOSOMAL RECESSIVE 1A", false)] },
        // Named only by a prediction or by ClinGen: no ClinVar result, out.
        { symbol: "BRCA1", diseases: [disease("OMIM:604370", "Breast-ovarian cancer, familial, 1", true)], more: 3 },
      ],
    );
    const { genes, hidden } = hpoNamed(r);
    expect(genes.map((g) => [g.symbol, g.diseases.map((d) => [d.ids, d.level])])).toEqual([
      ["CFTR", [[["OMIM:219700"], "good"]]],
      ["GJB2", [[["OMIM:220290"], "fair"]]],
    ]);
    expect(hidden).toBe(5);
  });

  it("shows a disease once with all its entries and their signs without repeating any", () => {
    const c = name("Familial adenomatous polyposis 2", ["OMIM:608456", "Orphanet:220460"]);
    const omim = { ...disease("OMIM:608456", c.en, true), annotations: [sign("HP:1"), sign("HP:2", null, false)] };
    const orpha = { ...disease("ORPHA:220460", c.en, true), annotations: [{ ...sign("HP:1", "HP:0040281"), evidence: "TAS" }, sign("HP:3")] };
    const r = report([finding("MUTYH", c, "good")], [{ symbol: "MUTYH", diseases: [omim, orpha, disease("ORPHA:9", "Other", false), disease("OMIM:9", "OTHER", false)] }]);
    const { genes, hidden } = hpoNamed(r);
    const d = genes[0].diseases;
    expect(d.map((x) => x.ids)).toEqual([["OMIM:608456", "ORPHA:220460"]]);
    // The sign HPO gives a frequency keeps it; the others once each.
    expect(d[0].annotations.map((a) => [a.term, a.frequency])).toEqual([["HP:1", "HP:0040281"], ["HP:2", null], ["HP:3", null]]);
    expect(hidden).toBe(1);
  });

  it("takes the best level of the results, says ClinVar's when the reading lowered it, and marks the deduced", () => {
    const c = name("Cystic fibrosis", ["Orphanet:586"]);
    const r = report(
      [finding("CFTR", c, "poor", { source_level: "good", imputed: 0.95 }), finding("CFTR", c, "poor", { imputed: 0.92 })],
      [{ symbol: "CFTR", diseases: [disease("ORPHA:586", "Cystic fibrosis", true)] }],
    );
    const d = hpoNamed(r).genes[0].diseases[0];
    expect([d.level, d.source, d.deduced]).toEqual(["poor", "good", true]);
  });

  it("does not take a result of another gene", () => {
    const r = report([finding("BRCA2", name("Fanconi anemia"), "good")], [{ symbol: "FANCA", diseases: [disease("OMIM:227650", "Fanconi anemia", true)] }]);
    expect(hpoNamed(r).genes).toEqual([]);
  });
});

describe("byFrequency", () => {
  it("reads HPO's terms, counts and percentages", () => {
    expect(frequencyOf(sign("HP:1", "HP:0040281"))).toBe(0.9);
    expect(frequencyOf(sign("HP:1", "3/4"))).toBe(0.75);
    expect(frequencyOf(sign("HP:1", "12.5%"))).toBe(0.125);
    expect(frequencyOf(sign("HP:1"))).toBeNull();
  });

  it("puts the most frequent first, those without frequency after in their order, and the absent last", () => {
    const list = [sign("a"), sign("b", "HP:0040283"), sign("c", null, true), sign("d"), sign("e", "HP:0040280"), sign("f", "HP:0040285"), sign("g", "1/2")];
    expect(byFrequency(list).map((a) => a.term)).toEqual(["e", "g", "b", "a", "d", "c", "f"]);
  });
});

describe("recessiveCarrier", () => {
  const map = name("Familial adenomatous polyposis 2", ["MONDO:0012041", "OMIM:608456"]);
  const breast = name("Familial cancer of breast", ["MONDO:0016419"]);
  const validity = (disease: ReturnType<typeof name>, moi: string, classification: string) => ({ gene: "MUTYH", disease, moi, classification, report: "" });
  const carrier = (extra: Partial<Finding> = {}) =>
    ({
      ...finding("MUTYH", map, "good"),
      conditions: [map, breast],
      interpretation: "carrier",
      gene_validity: [validity(map, "AR", "Definitive"), validity(breast, "AR", "Disputed"), validity(breast, "AD", "Refuted")],
      ...extra,
    }) as Finding;
  const medline = (inheritance: string[], matches = map) => [{ symbol: "MUTYH", summary: null, reliability: "good", conditions: [{ inheritance, matches, reliability: "good", summary: {} }] }];
  const r = (f: Finding[], med: unknown = null) => ({ ...report(f, []), medlineplus: med }) as HealthReport;
  const isMap = (c: { en: string }) => c.en === map.en;
  const isBreast = (c: { en: string }) => c.en === breast.en;

  it("says it for a recessive disease (ClinGen and MedlinePlus agree) and one copy", () => {
    expect(recessiveCarrier(r([carrier()], medline(["Autosomal recessive"])), "MUTYH", isMap)).toBe(true);
    expect(recessiveCarrier(r([carrier()]), "MUTYH", isMap)).toBe(true);
  });

  it("says nothing when the inheritance of the disease is not known or not only recessive", () => {
    // Only disputed or refuted curations, and no MedlinePlus: not known.
    expect(recessiveCarrier(r([carrier()]), "MUTYH", isBreast)).toBe(false);
    expect(recessiveCarrier(r([carrier()], medline(["Autosomal dominant", "Pattern unknown"], breast)), "MUTYH", isBreast)).toBe(false);
    expect(recessiveCarrier(r([carrier()], medline(["Autosomal recessive", "Autosomal dominant"])), "MUTYH", isMap)).toBe(false);
  });

  it("says nothing with two copies, two variants or a dominant reading", () => {
    for (const interpretation of ["both_copies", "possible_compound_heterozygous", "at_risk"] as const)
      expect(recessiveCarrier(r([carrier({ interpretation })]), "MUTYH", isMap)).toBe(false);
  });
});
