// The countries of the world for maps coloured by country: Natural Earth 1:110m admin 0
// (public domain), made by tools/globe/make_assets.py. Small countries (Singapore, Malta,
// Barbados…) are not in this scale: a page that colours them shows a dot instead.
import raw from "@/assets/globe/countries.json";

export interface CountryShape {
  /** ISO 3166-1 alpha-2. */
  iso: string;
  /** eu, as, af, na, sa, oc, an. */
  continent: string;
  /** Where Natural Earth places its name, [lon, lat]. */
  label: [number, number];
  /** Rings as [lon, lat] lists; drawn together with the even-odd rule (holes stay empty). */
  rings: [number, number][][];
}

function pairs(l: number[]): [number, number][] {
  const out: [number, number][] = [];
  for (let i = 0; i + 1 < l.length; i += 2) out.push([l[i], l[i + 1]]);
  return out;
}

let cache: CountryShape[] | null = null;

export function countryShapes(): CountryShape[] {
  if (!cache) {
    // Antarctica has nobody: it is left uncoloured.
    cache = (raw as { i: string; k: string; c: number[]; r: number[][] }[]).filter((x) => x.i !== "AQ").map((x) => ({
      iso: x.i,
      continent: x.k,
      label: [x.c[0], x.c[1]],
      rings: x.r.map(pairs),
    }));
  }
  return cache;
}

/// Whether the map has a shape for a country (otherwise it needs a dot).
export function hasShape(iso: string): boolean {
  return countryShapes().some((c) => c.iso === iso);
}
