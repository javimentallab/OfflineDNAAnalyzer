import { describe, expect, it } from "vitest";
import { unreadHit, unreadOfSnps, unreadText } from "./UnreadNote";

describe("variants not read (History, Traits)", () => {
  const titles: Record<string, string> = {
    irf4_pigment: "Pigmentación (IRF4)",
    lct_lactase: "Leche en la edad adulta (lactasa)",
    coffee_cyp1a1: "Cantidad de café que se toma (CYP1A1-CYP1A2)",
  };
  const ids = Object.keys(titles);
  const snps = [
    { id: "irf4_pigment", gene: "IRF4", rsid: 12203592 },
    { id: "lct_lactase", gene: "MCM6", rsid: 4988235 },
    { id: "coffee_cyp1a1", gene: "CYP1A1", rsid: 2472297 },
  ];

  it("says the gene and rsID of each, without repeating the gene of the title", () => {
    const items = unreadOfSnps(ids, (id) => titles[id], snps);
    expect(unreadText(items)).toBe(
      "Pigmentación (IRF4: rs12203592); Leche en la edad adulta (lactasa; MCM6: rs4988235); Cantidad de café que se toma (CYP1A1: rs2472297)",
    );
  });

  it("puts the gene and rsID in the parentheses the title already has", () => {
    expect(unreadText([{ title: "Leche en la edad adulta (lactasa)", genes: ["MCM6"], rsids: ["rs4988235"] }])).toBe(
      "Leche en la edad adulta (lactasa; MCM6: rs4988235)",
    );
    // A parenthesis in the middle of the title is not its end.
    expect(unreadText([{ title: "Grupo (A) de sangre", genes: ["ABO"], rsids: ["rs1"] }])).toBe("Grupo (A) de sangre (ABO: rs1)");
    expect(unreadText([{ title: "Altura (talla)", genes: [], rsids: [] }])).toBe("Altura (talla)");
  });

  it("says only the titles of a report saved before the genes and rsIDs were kept", () => {
    const items = unreadOfSnps(ids, (id) => titles[id], undefined);
    expect(unreadText(items)).toBe("Pigmentación (IRF4); Leche en la edad adulta (lactasa); Cantidad de café que se toma (CYP1A1-CYP1A2)");
  });

  it("keeps those of the gene followed and of the search", () => {
    const items = unreadOfSnps(ids, (id) => titles[id], snps);
    expect(unreadHit(items, "MCM6", "").map((x) => x.genes[0])).toEqual(["MCM6"]);
    expect(unreadHit(items, null, "rs12203592").map((x) => x.genes[0])).toEqual(["IRF4"]);
    expect(unreadHit(items, null, "leche")).toHaveLength(1);
    expect(unreadHit(items, null, "")).toHaveLength(3);
  });
});
