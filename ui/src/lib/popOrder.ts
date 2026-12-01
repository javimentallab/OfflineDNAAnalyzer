// Order of the 1000 Genomes populations in lists and charts: by continent, then by population,
// both alphabetically by the name shown in the interface language. No place goes first because
// of where the reader may be (the analyses give them in the order of their source files, which
// starts with Europe).

/// Continent (1000 Genomes super-population) of each population, as crates/dna-archaic
/// `reference::superpop`; the Papuans of the Sprime catalogue (SGDP) go to Oceania.
const SUPERPOP: Record<string, string> = {
  CEU: "EUR",
  GBR: "EUR",
  FIN: "EUR",
  IBS: "EUR",
  TSI: "EUR",
  CHB: "EAS",
  CHS: "EAS",
  CDX: "EAS",
  JPT: "EAS",
  KHV: "EAS",
  BEB: "SAS",
  GIH: "SAS",
  ITU: "SAS",
  PJL: "SAS",
  STU: "SAS",
  MXL: "AMR",
  PUR: "AMR",
  CLM: "AMR",
  PEL: "AMR",
  YRI: "AFR",
  LWK: "AFR",
  GWD: "AFR",
  MSL: "AFR",
  ESN: "AFR",
  ACB: "AFR",
  ASW: "AFR",
  Papuans: "OCE",
};

export function superpopOf(pop: string): string {
  return SUPERPOP[pop] ?? "";
}

/// Sorts by group, then by name, both by the text shown (`groupName`, `name`) in `lng`.
export function byShownName<T>(items: readonly T[], lng: string, name: (x: T) => string, groupName: (x: T) => string = () => ""): T[] {
  const coll = new Intl.Collator(lng, { sensitivity: "base", numeric: true });
  return [...items].sort((a, b) => coll.compare(groupName(a), groupName(b)) || coll.compare(name(a), name(b)));
}
