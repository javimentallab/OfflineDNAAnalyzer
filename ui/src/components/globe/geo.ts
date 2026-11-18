// Small geometry helpers shared by the live globe and the printed map.
import type { GlobeArc, GlobeArea, GlobePoint, GlobeProps } from "@/components/Globe";
import { countryShapes } from "./countries";

const rad = Math.PI / 180;

/// Points along the great circle between two [lon, lat], with continuous longitudes (they may
/// go past ±180 so that a line across the Pacific is not drawn the long way round).
export function greatCircle(from: [number, number], to: [number, number], steps = 64): [number, number][] {
  const [l1, p1] = [from[0] * rad, from[1] * rad];
  const [l2, p2] = [to[0] * rad, to[1] * rad];
  const a = [Math.cos(p1) * Math.cos(l1), Math.cos(p1) * Math.sin(l1), Math.sin(p1)];
  const b = [Math.cos(p2) * Math.cos(l2), Math.cos(p2) * Math.sin(l2), Math.sin(p2)];
  const dot = Math.min(1, Math.max(-1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2]));
  const omega = Math.acos(dot);
  if (omega < 1e-9) return [from, to];
  const out: [number, number][] = [];
  let prev: number | null = null;
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    const s1 = Math.sin((1 - t) * omega) / Math.sin(omega);
    const s2 = Math.sin(t * omega) / Math.sin(omega);
    const v = [s1 * a[0] + s2 * b[0], s1 * a[1] + s2 * b[1], s1 * a[2] + s2 * b[2]];
    let lon = Math.atan2(v[1], v[0]) / rad;
    const lat = Math.atan2(v[2], Math.hypot(v[0], v[1])) / rad;
    if (prev !== null) {
      while (lon - prev > 180) lon -= 360;
      while (lon - prev < -180) lon += 360;
    }
    prev = lon;
    out.push([lon, lat]);
  }
  return out;
}

/// Every [lon, lat] of a GeoJSON object.
function coords(g: GeoJSON.Geometry | null, out: [number, number][]) {
  if (!g) return;
  switch (g.type) {
    case "Point":
      out.push(g.coordinates as [number, number]);
      break;
    case "MultiPoint":
    case "LineString":
      g.coordinates.forEach((c) => out.push(c as [number, number]));
      break;
    case "MultiLineString":
    case "Polygon":
      g.coordinates.forEach((r) => r.forEach((c) => out.push(c as [number, number])));
      break;
    case "MultiPolygon":
      g.coordinates.forEach((p) => p.forEach((r) => r.forEach((c) => out.push(c as [number, number]))));
      break;
    case "GeometryCollection":
      g.geometries.forEach((x) => coords(x, out));
      break;
  }
}

export function features(g: GeoJSON.Feature | GeoJSON.FeatureCollection): GeoJSON.Feature[] {
  return g.type === "FeatureCollection" ? g.features : [g];
}

/// Middle of the box around an area, as [lon, lat].
export function areaCenter(a: GlobeArea): [number, number] | null {
  const pts: [number, number][] = [];
  features(a.geojson).forEach((f) => coords(f.geometry, pts));
  if (!pts.length) return null;
  const lons = pts.map((p) => p[0]);
  const lats = pts.map((p) => p[1]);
  return [(Math.min(...lons) + Math.max(...lons)) / 2, (Math.min(...lats) + Math.max(...lats)) / 2];
}

/// Where to fly for the selected thing, and what to say about it.
export function findSelected(
  p: GlobeProps,
  id: string | null | undefined,
): { center: [number, number]; label?: string; detail?: string; kind: "point" | "area" | "arc" } | null {
  if (!id) return null;
  const pt = p.points?.find((x: GlobePoint) => x.id === id);
  if (pt) return { center: [pt.lon, pt.lat], label: pt.label, detail: pt.detail, kind: "point" };
  const ar = p.areas?.find((x: GlobeArea) => x.id === id);
  if (ar) {
    const c = areaCenter(ar);
    return c ? { center: c, label: ar.label, kind: "area" } : null;
  }
  const arc = p.arcs?.find((x: GlobeArc) => x.id === id);
  if (arc) {
    const line = greatCircle(arc.from, arc.to, 2);
    return { center: line[1], label: arc.label, kind: "arc" };
  }
  if (p.choropleth && id.startsWith("country:")) {
    const iso = id.slice("country:".length);
    const shape = countryShapes().find((c) => c.iso === iso);
    if (shape) return { center: shape.label, label: p.choropleth.label?.(iso) ?? iso, detail: p.choropleth.detail?.(iso), kind: "area" };
  }
  return null;
}
