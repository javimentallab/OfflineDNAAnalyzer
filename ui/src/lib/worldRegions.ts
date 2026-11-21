// Regions of the world shared by the sections that compare you with places (Your traits in
// history, Ancient populations). Same ids and centres as crates/dna-core/data/world_regions.tsv,
// which also says which AADR places fall in each region. Names: `world_region.<id>`.
//
// Your reference region comes from your Ancestry result: each Ancestry component belongs to one
// region (table below), the shares are added up by region and the largest wins. If Ancestry has
// not been analysed, there is no reference region and the sections show the whole world.
import type { AncestryReport } from "@/lib/api";

export const WORLD_REGIONS = [
  { id: "iberia", lon: -4, lat: 40 },
  { id: "british_isles", lon: -3, lat: 54 },
  { id: "west_central_europe", lon: 8, lat: 49 },
  { id: "north_europe", lon: 15, lat: 60 },
  { id: "italy", lon: 12.5, lat: 42.5 },
  { id: "balkans", lon: 22, lat: 42.5 },
  { id: "east_europe", lon: 32, lat: 51 },
  { id: "caucasus", lon: 44, lat: 42 },
  { id: "near_east", lon: 38, lat: 33 },
  { id: "iran_central_asia", lon: 62, lat: 38 },
  { id: "south_asia", lon: 78, lat: 22 },
  { id: "siberia_mongolia", lon: 100, lat: 56 },
  { id: "east_asia", lon: 113, lat: 34 },
  { id: "southeast_asia", lon: 108, lat: 8 },
  { id: "oceania", lon: 147, lat: -8 },
  { id: "north_africa", lon: 8, lat: 30 },
  { id: "east_africa", lon: 37, lat: 3 },
  { id: "west_central_africa", lon: 8, lat: 6 },
  { id: "southern_africa", lon: 25, lat: -22 },
  { id: "north_america", lon: -98, lat: 45 },
  { id: "central_south_america", lon: -68, lat: -8 },
] as const;

export type WorldRegionId = (typeof WORLD_REGIONS)[number]["id"];

export function worldRegion(id: string): (typeof WORLD_REGIONS)[number] | undefined {
  return WORLD_REGIONS.find((r) => r.id === id);
}

/// Region of each Ancestry component (1000 Genomes `kg_`, HGDP `hgdp_`, SGDP `sgdp_`). A
/// component that mixes places goes where most of its people live or where its centre falls.
const COMPONENT_REGION: Record<string, WorldRegionId> = {
  kg_nw_europe: "british_isles",
  kg_finland: "north_europe",
  kg_iberia: "iberia",
  kg_italy: "italy",
  kg_west_africa: "west_central_africa",
  kg_nigeria: "west_central_africa",
  kg_east_africa: "east_africa",
  kg_native_american: "central_south_america",
  kg_china: "east_asia",
  kg_japan: "east_asia",
  kg_se_asia: "southeast_asia",
  kg_punjab: "south_asia",
  kg_gujarat: "south_asia",
  kg_bengal: "south_asia",
  kg_south_india: "south_asia",
  hgdp_basque: "iberia",
  hgdp_sardinian: "italy",
  hgdp_italy: "italy",
  hgdp_west_europe: "west_central_europe",
  hgdp_east_europe: "east_europe",
  hgdp_caucasus: "caucasus",
  hgdp_levant: "near_east",
  hgdp_north_africa: "north_africa",
  hgdp_west_africa: "west_central_africa",
  hgdp_bantu: "southern_africa",
  hgdp_rainforest: "west_central_africa",
  hgdp_san: "southern_africa",
  hgdp_pakistan: "south_asia",
  hgdp_kalash: "south_asia",
  hgdp_central_asia: "iran_central_asia",
  hgdp_china: "east_asia",
  hgdp_se_asia: "southeast_asia",
  hgdp_japan: "east_asia",
  hgdp_ne_asia: "east_asia",
  hgdp_siberia: "siberia_mongolia",
  hgdp_oceania: "oceania",
  hgdp_america: "central_south_america",
  sgdp_nw_europe: "british_isles",
  sgdp_iberia: "iberia",
  sgdp_sardinia: "italy",
  sgdp_italy_balkans: "balkans",
  sgdp_ne_europe: "east_europe",
  sgdp_caucasus: "caucasus",
  sgdp_near_east: "near_east",
  sgdp_north_africa: "north_africa",
  sgdp_west_africa: "west_central_africa",
  sgdp_east_africa: "east_africa",
  sgdp_southern_bantu: "southern_africa",
  sgdp_rainforest: "west_central_africa",
  sgdp_khoisan: "southern_africa",
  sgdp_nw_south_asia: "south_asia",
  sgdp_south_asia: "south_asia",
  sgdp_central_asia: "iran_central_asia",
  sgdp_china: "east_asia",
  sgdp_se_asia: "southeast_asia",
  sgdp_japan_korea: "east_asia",
  sgdp_ne_asia: "east_asia",
  sgdp_siberia: "siberia_mongolia",
  sgdp_beringia: "siberia_mongolia",
  sgdp_austronesian: "southeast_asia",
  sgdp_oceania: "oceania",
  sgdp_america: "central_south_america",
};

/// References in order of preference: the ones with more peoples of the world first. The
/// reference by country (aadr_ho) only when there is no other: its components carry their
/// region of the world themselves (`world_region`).
const REFERENCE_ORDER = ["sgdp", "hgdp", "imputation_panel", "aadr_ho", "estonian_biocentre"];

export interface ReferenceRegion {
  region: WorldRegionId;
  /** Share of your genome given to the region's components (0-1). */
  share: number;
  /** Ancestry reference it comes from (sgdp, hgdp, imputation_panel). */
  reference: string;
}

/// Your reference region from your Ancestry result, or null if there is none.
export function regionFromAncestry(a: AncestryReport | null | undefined): ReferenceRegion | null {
  if (!a) return null;
  const refs = [...a.references].sort((x, y) => rank(x.id) - rank(y.id));
  for (const ref of refs) {
    const sums = new Map<WorldRegionId, number>();
    for (const c of ref.components ?? []) {
      const region = COMPONENT_REGION[c.code] ?? (c.world_region as WorldRegionId | undefined);
      if (region && c.share > 0) sums.set(region, (sums.get(region) ?? 0) + c.share);
    }
    const best = [...sums].sort((x, y) => y[1] - x[1])[0];
    if (best) return { region: best[0], share: best[1], reference: ref.id };
  }
  return null;
}

function rank(id: string): number {
  const i = REFERENCE_ORDER.indexOf(id);
  return i < 0 ? REFERENCE_ORDER.length : i;
}
