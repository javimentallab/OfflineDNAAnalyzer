import { describe, expect, it } from "vitest";
import type { TFunction } from "i18next";
import type { BigFiveVariant, TraitsReport } from "@/lib/api";
import { bigFiveCards, bigFiveGenes, bigFiveUnread } from "./bigFive";
import { unreadText } from "@/components/UnreadNote";
import { tabTipOf, tabTitle } from "@/lib/tabTip";

const NAMES: Record<string, string> = {
  "big_five.trait.extraversion": "Extraversión",
  "big_five.trait.openness": "Apertura a la experiencia",
  "big_five.trait.agreeableness": "Amabilidad",
  "big_five.trait.conscientiousness": "Responsabilidad",
  "tab_base.pgs_gwas": "PGS Catalog y GWAS Catalog",
};
const t = ((k: string, o?: Record<string, string>) =>
  k === "tab_tip_several" ? `Bases: ${o?.base}. ${o?.text}` : k === "tab_tip" ? `Base: ${o?.base}. ${o?.text}` : (NAMES[k] ?? k)) as unknown as TFunction;

const variant = (rsid: number, gene: string): BigFiveVariant => ({
  rsid,
  genes: [gene],
  genotype: "AA",
  allele: "G",
  copies: 0,
  strand: "checked",
  imputed: false,
  studies: [],
});

const report = {
  personality: {
    installed: true,
    traits: [
      { key: "extraversion", catalogue: 5, variants: [variant(2164273, "MTMR9")], unread: [{ rsid: 1426371, genes: ["WSCD2"] }] },
      { key: "openness", catalogue: 1, variants: [variant(2032794, "MIR4280HG")], unread: [] },
      { key: "agreeableness", catalogue: 0, variants: [], unread: [] },
      { key: "conscientiousness", catalogue: 2, variants: [], unread: [{ rsid: 3814424, genes: ["MIR9-2HG"] }] },
    ],
  },
} as unknown as TraitsReport;

describe("Big Five variants of Mind and behaviour", () => {
  it("has a card for each trait whose variants the file reads", () => {
    expect(bigFiveCards(report, null, "", t).map((x) => x.key)).toEqual(["extraversion", "openness"]);
  });

  it("keeps the cards of the gene followed and of the search", () => {
    expect(bigFiveCards(report, "MTMR9", "", t).map((x) => x.key)).toEqual(["extraversion"]);
    expect(bigFiveCards(report, null, "apertura", t).map((x) => x.key)).toEqual(["openness"]);
    expect(bigFiveCards(report, null, "rs2164273", t).map((x) => x.key)).toEqual(["extraversion"]);
    expect(bigFiveGenes(report)).toEqual(["MTMR9", "MIR4280HG"]);
  });

  it("says the variants the file does not read, with their trait, gene and rsID", () => {
    expect(unreadText(bigFiveUnread(report, t))).toBe("Extraversión (WSCD2: rs1426371); Responsabilidad (MIR9-2HG: rs3814424)");
  });

  it("has nothing for a report saved before them", () => {
    const old = {} as TraitsReport;
    expect(bigFiveCards(old, null, "", t)).toEqual([]);
    expect(bigFiveUnread(old, t)).toEqual([]);
  });

  it("names both databases of the tab", () => {
    expect(tabTipOf(t, "mind", "Tu tendencia…")).toBe("Bases: PGS Catalog y GWAS Catalog. Tu tendencia…");
    expect(tabTitle(t, "mind", "Mente y conducta")).toBe("Mente y conducta (PGS Catalog y GWAS Catalog)");
    expect(tabTipOf(t, "blood_tests", "x")).toBe("Base: PGS Catalog. x");
  });
});
