// The globe on paper: a flat map of the whole world (Equal Earth projection, Šavrič, Patterson
// & Jenny 2018) drawn as SVG, so that every point is visible at once and the printed report or
// PDF does not depend on a live 3D view. Land and borders: Natural Earth 1:110m (public domain).
import flat from "@/assets/globe/flat.json";
import type { GlobeProps } from "@/components/Globe";
import { countryShapes } from "./countries";
import { features, greatCircle } from "./geo";

const A1 = 1.340264;
const A2 = -0.081106;
const A3 = 0.000893;
const A4 = 0.003796;
const M = Math.sqrt(3) / 2;
const X_MAX = (2 * Math.sqrt(3) * Math.PI) / (3 * A1);
const Y_MAX = (() => {
  const t = Math.PI / 3;
  return A4 * t ** 9 + A3 * t ** 7 + A2 * t ** 3 + A1 * t;
})();
const W = 1000;
const S = W / (2 * X_MAX);
const H = Math.ceil(2 * Y_MAX * S);

function project(lon: number, lat: number): [number, number] {
  // 180° stays on the right edge (a shape that reaches it, such as Russia, is not torn across).
  const l = lon >= -180 && lon <= 180 ? lon : (((lon + 180) % 360) + 360) % 360 - 180;
  const lam = (l * Math.PI) / 180;
  const th = Math.asin(M * Math.sin((lat * Math.PI) / 180));
  const t2 = th * th;
  const t6 = t2 * t2 * t2;
  const x = (2 * Math.sqrt(3) * lam * Math.cos(th)) / (3 * (9 * A4 * t6 * t2 + 7 * A3 * t6 + 3 * A2 * t2 + A1));
  const y = A4 * t6 * t2 * th + A3 * t6 * th + A2 * t2 * th + A1 * th;
  return [W / 2 + x * S, H / 2 - y * S];
}

/// A path through [lon, lat] points, broken where it jumps across the edge of the map.
function path(pts: [number, number][], close = false): string {
  let d = "";
  let prev: [number, number] | null = null;
  for (const [lon, lat] of pts) {
    const p = project(lon, lat);
    d += prev && Math.abs(p[0] - prev[0]) < W / 3 ? `L${p[0].toFixed(1)} ${p[1].toFixed(1)}` : `M${p[0].toFixed(1)} ${p[1].toFixed(1)}`;
    prev = p;
  }
  return close ? d + "Z" : d;
}

function flatPairs(l: number[]): [number, number][] {
  const out: [number, number][] = [];
  for (let i = 0; i + 1 < l.length; i += 2) out.push([l[i], l[i + 1]]);
  return out;
}

const OUTLINE = (() => {
  const pts: [number, number][] = [];
  for (let lat = -90; lat <= 90; lat += 2) pts.push([-180, lat]);
  for (let lat = 90; lat >= -90; lat -= 2) pts.push([180 - 1e-9, lat]);
  let d = "";
  pts.forEach(([lon, lat], i) => {
    const [x, y] = project(lon, lat);
    d += `${i ? "L" : "M"}${x.toFixed(1)} ${y.toFixed(1)}`;
  });
  return d + "Z";
})();

const LAND = flat.land.map((poly) => poly.map((r) => path(flatPairs(r), true)).join("")).join("");
let countryPaths: { iso: string; d: string }[] | null = null;
function countries(): { iso: string; d: string }[] {
  countryPaths ??= countryShapes().map((c) => ({ iso: c.iso, d: c.rings.map((r) => path(r, true)).join("") }));
  return countryPaths;
}
const BORDERS = flat.borders.map((l) => path(flatPairs(l))).join("");

function geometryPath(g: GeoJSON.Geometry | null): string {
  if (!g) return "";
  switch (g.type) {
    case "Polygon":
      return g.coordinates.map((r) => path(r as [number, number][], true)).join("");
    case "MultiPolygon":
      return g.coordinates.map((p) => p.map((r) => path(r as [number, number][], true)).join("")).join("");
    case "LineString":
      return path(g.coordinates as [number, number][]);
    case "MultiLineString":
      return g.coordinates.map((l) => path(l as [number, number][])).join("");
    default:
      return "";
  }
}

const LABEL_LIMIT = 40;

export function GlobePrint(p: GlobeProps) {
  const points = p.points ?? [];
  // Names next to the points, the biggest first, never on top of one already written.
  const order = [...points].sort((a, b) => (a.id === p.selectedId ? -1 : b.id === p.selectedId ? 1 : (b.size ?? 6) - (a.size ?? 6)));
  const boxes: [number, number, number, number][] = [];
  const labels: { x: number; y: number; text: string }[] = [];
  for (const pt of order) {
    if (labels.length >= LABEL_LIMIT) break;
    const [x, y] = project(pt.lon, pt.lat);
    const w = pt.label.length * 5.2 + 4;
    const b: [number, number, number, number] = [x + 6, y - 6, x + 6 + w, y + 5];
    if (boxes.some((o) => !(b[2] < o[0] || b[0] > o[2] || b[3] < o[1] || b[1] > o[3]))) continue;
    boxes.push(b);
    labels.push({ x: x + 7, y: y + 3, text: pt.label });
  }
  return (
    <svg viewBox={`0 0 ${W} ${H}`} className="w-full" style={{ maxHeight: p.height ? p.height * 1.2 : undefined }} role="img">
      <path d={OUTLINE} fill="#eef5f8" stroke="#9fb3bd" strokeWidth={0.8} />
      <path d={LAND} fill="#dde3d5" stroke="#9aa58f" strokeWidth={0.4} fillRule="evenodd" />
      {p.choropleth &&
        countries().map((c) => {
          const v = p.choropleth!.values[c.iso];
          const fill = v === undefined ? (p.choropleth!.noDataPrint ?? null) : p.choropleth!.color(v);
          return fill ? <path key={c.iso} d={c.d} fill={fill} fillRule="evenodd" stroke={c.iso === p.selectedId?.slice(8) ? "#000" : "none"} strokeWidth={0.8} /> : null;
        })}
      <path d={BORDERS} fill="none" stroke="#a7ad9f" strokeWidth={0.35} strokeDasharray="2 1.5" />
      {(p.areas ?? []).map((a) => (
        <path
          key={a.id}
          d={features(a.geojson).map((f) => geometryPath(f.geometry)).join("")}
          fill={a.color}
          fillOpacity={a.opacity ?? 0.35}
          stroke={a.color}
          strokeWidth={0.8}
          fillRule="evenodd"
        />
      ))}
      {(p.arcs ?? []).map((a) => (
        <path key={a.id} d={path(greatCircle(a.from, a.to))} fill="none" stroke={a.color ?? "#d97706"} strokeWidth={1.4} strokeLinecap="round" />
      ))}
      {points.map((pt) => {
        const [x, y] = project(pt.lon, pt.lat);
        const r = Math.max(2, Math.min(14, (pt.size ?? 6) * 0.7));
        if (pt.hollow)
          return (
            <g key={pt.id}>
              <circle cx={x} cy={y} r={r} fill="none" stroke={pt.id === p.selectedId ? "#000" : "#fff"} strokeWidth={0.6} />
              <circle cx={x} cy={y} r={Math.max(1, r - 1.2)} fill="none" stroke={pt.color ?? "#ca8a04"} strokeWidth={1.8} />
            </g>
          );
        return (
          <circle
            key={pt.id}
            cx={x}
            cy={y}
            r={r}
            fill={pt.color ?? "#ca8a04"}
            fillOpacity={0.9}
            stroke={pt.id === p.selectedId ? "#000" : "#fff"}
            strokeWidth={pt.id === p.selectedId ? 1.6 : 0.8}
          />
        );
      })}
      {labels.map((l, i) => (
        <text key={i} x={l.x} y={l.y} fontSize={9} fill="#111" stroke="#fff" strokeWidth={2.5} paintOrder="stroke" style={{ fontFamily: "system-ui, sans-serif" }}>
          {l.text}
        </text>
      ))}
    </svg>
  );
}
