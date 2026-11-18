// The Ancestry reference by country (AADR Human Origins): names of countries and regions,
// the colour scale of the map and which countries have nobody in the reference.
import type { AncestryCountry, AncestryReference } from "@/lib/api";

/// Classes of the map, from "almost nothing" to "half or more" (share 0-1), and the colour of
/// each: one hue (orange), light to dark, readable on the picture of the Earth and on paper.
export const SHARE_CLASSES: { from: number; color: string }[] = [
  { from: 0.005, color: "#fde3c8" },
  { from: 0.02, color: "#fbc08a" },
  { from: 0.05, color: "#f59a55" },
  { from: 0.1, color: "#e8702e" },
  { from: 0.25, color: "#c4501b" },
  { from: 0.5, color: "#8f3410" },
];
/// Below this share a country with people of reference is left unfilled ("nothing").
export const SHARE_MIN = SHARE_CLASSES[0].from;
/// Countries with nobody of reference: a grey veil on the globe, grey on paper.
export const NO_REFERENCE = "rgba(150, 158, 168, 0.72)";
export const NO_REFERENCE_PRINT = "#b9bec3";

/// Colour of a share on the map, or null when it is (almost) nothing.
export function shareColor(share: number): string | null {
  let c: string | null = null;
  for (const x of SHARE_CLASSES) if (share >= x.from) c = x.color;
  return c;
}

/// Name of a country in the interface language, from its ISO code (the browser's own list).
export function countryName(iso: string, lng: string): string {
  try {
    return new Intl.DisplayNames([lng], { type: "region" }).of(iso) ?? iso;
  } catch {
    return iso;
  }
}

/// Code of a country's own component (its ISO code) as opposed to a region or people.
export const isCountryCode = (code: string) => /^[A-Z]{2}$/.test(code);

/// Your share of each country with people of reference (0 when you have nothing of it).
export function countryValues(r: AncestryReference): Record<string, number> {
  const out: Record<string, number> = {};
  for (const c of r.countries ?? []) out[c.code] = c.share;
  return out;
}

/// The countries you have something of (that does not round to 0 %), the largest first.
export function presentCountries(r: AncestryReference): AncestryCountry[] {
  return [...(r.countries ?? [])].filter((c) => c.share >= 0.0005).sort((a, b) => b.share - a.share);
}

/// Countries of the map with nobody of reference, by continent of the map (eu, as, af, na, sa,
/// oc), named and sorted in the interface language. Antarctica is left out.
export function countriesWithout(r: AncestryReference, shapes: { iso: string; continent: string }[], lng: string): Record<string, string[]> {
  const have = new Set((r.countries ?? []).map((c) => c.code));
  const out: Record<string, string[]> = {};
  for (const s of shapes) {
    if (have.has(s.iso) || s.continent === "an") continue;
    (out[s.continent] ??= []).push(countryName(s.iso, lng));
  }
  for (const k of Object.keys(out)) out[k].sort((a, b) => a.localeCompare(b, lng));
  return out;
}
