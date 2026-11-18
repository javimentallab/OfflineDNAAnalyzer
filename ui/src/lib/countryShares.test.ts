import { describe, expect, it } from "vitest";
import type { AncestryReference } from "@/lib/api";
import { countriesWithout, countryName, countryValues, presentCountries, shareColor, SHARE_CLASSES } from "./countryShares";

const country = (code: string, share: number) => ({ code, continent: "europe", components: [code], samples: 10, share, se: 0, low: share, high: share, lat: 0, lon: 0, reliability: "good" as const, reasons: [] });

const ref = {
  id: "aadr_ho",
  tab: "ho",
  version: "v66.p1",
  sites: 1000,
  deduced_sites: 0,
  chromosomes: 22,
  spacing: 20000,
  people: 100,
  components: [],
  populations: [],
  countries: [country("ES", 0.55), country("FR", 0.2), country("IT", 0)],
} as AncestryReference;

describe("reference by country", () => {
  it("colours shares by class and leaves almost nothing unfilled", () => {
    expect(shareColor(0)).toBeNull();
    expect(shareColor(0.004)).toBeNull();
    expect(shareColor(0.01)).toBe(SHARE_CLASSES[0].color);
    expect(shareColor(0.3)).toBe(SHARE_CLASSES[4].color);
    expect(shareColor(0.9)).toBe(SHARE_CLASSES[5].color);
  });

  it("names countries in the interface language", () => {
    expect(countryName("ES", "es")).toBe("España");
    expect(countryName("DE", "en")).toBe("Germany");
  });

  it("gives every country of the reference a value and lists the ones without people", () => {
    expect(countryValues(ref)).toEqual({ ES: 0.55, FR: 0.2, IT: 0 });
    expect(presentCountries(ref).map((c) => c.code)).toEqual(["ES", "FR"]);
    const shapes = [
      { iso: "ES", continent: "eu" },
      { iso: "PT", continent: "eu" },
      { iso: "DE", continent: "eu" },
      { iso: "IT", continent: "eu" },
      { iso: "AQ", continent: "an" },
      { iso: "BR", continent: "sa" },
    ];
    expect(countriesWithout(ref, shapes, "es")).toEqual({ eu: ["Alemania", "Portugal"], sa: ["Brasil"] });
  });

  it("reads a reference without countries (other references, older reports)", () => {
    const old = { ...ref, countries: undefined };
    expect(countryValues(old)).toEqual({});
    expect(presentCountries(old)).toEqual([]);
  });
});
