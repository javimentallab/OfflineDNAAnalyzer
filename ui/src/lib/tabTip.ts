// Tabs of a section named by the information they give, with the database in their tooltip
// (decided by the author, 1-dic, for Health, Drugs, Polygenic risk and Traits): «Base: ClinVar.
// Variants classified by laboratories…».
import type { TFunction } from "i18next";

/** The tooltip of a tab: its database (or databases), then what it shows. */
export function tabTip(t: TFunction, base: string, text: string, several = false): string {
  return t(several ? "tab_tip_several" : "tab_tip", { base, text });
}

/// The database of each tab of Health, Drugs, Polygenic risk and Traits, by tab id (an id is the
/// same database in every section). 🛑 Add here the database of every new tab of those sections.
const TAB_BASES: Record<string, string> = {
  clinvar: "ClinVar",
  alphamissense: "AlphaMissense",
  cadd: "CADD",
  clingen: "ClinGen",
  gencc: "GenCC",
  actionability: "ClinGen Actionability",
  orphanet: "Orphanet",
  thousand_genomes: "1000 Genomes",
  gnomad: "gnomAD",
  genes: "RefSeq",
  medlineplus: "MedlinePlus Genetics",
  hpo: "HPO",
  organ_activity: "GTEx",
  repeats: "STRchive",
  clinpgx: "ClinPGx",
  cpic: "CPIC",
  dpwg: "DPWG",
  fda: "FDA",
  hla: "IPD-IMGT/HLA",
  pgs: "PGS Catalog",
  kg: "1000 Genomes",
  hirisplex_s: "HIrisPlex-S",
  gwas_catalog: "GWAS Catalog",
  blood_tests: "PGS Catalog",
};
/// Tabs whose database is a table of the program: its name is a text (`tab_base.*`).
const TAB_BASE_TEXTS: Record<string, string> = {
  archaic: "tab_base.program_table",
  defences: "tab_base.program_table",
  traits_table: "tab_base.program_table",
  blood_groups: "tab_base.isbt",
  // Polygenic scores and, in «Unrated», the Big Five variants of the GWAS Catalog (2-dic).
  mind: "tab_base.pgs_gwas",
};
/// Tabs with more than one database: «Bases: …».
const SEVERAL_BASES = new Set(["mind"]);

/** The database of a tab; "" when it has none listed. */
export function tabBase(t: TFunction, tab: string): string {
  return TAB_BASE_TEXTS[tab] ? t(TAB_BASE_TEXTS[tab]) : (TAB_BASES[tab] ?? "");
}

/** The tooltip of a tab by its id: «Base: X. text», or the text alone if it has no database listed. */
export function tabTipOf(t: TFunction, tab: string, text: string): string {
  const base = tabBase(t, tab);
  return base ? tabTip(t, base, text, SEVERAL_BASES.has(tab)) : text;
}

/** A tab's title in the printed report, where there is no tooltip: «Variantes clínicas (ClinVar)». */
export function tabTitle(t: TFunction, tab: string, name: string): string {
  const base = tabBase(t, tab);
  return base ? `${name} (${base})` : name;
}
