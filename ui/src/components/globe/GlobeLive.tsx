// The interactive globe: a realistic Earth that turns under the mouse, without any network and
// light enough to move smoothly.
//
// Two layers in the same box: below, the picture of the Earth drawn by the graphics card in a
// single pass (earthGl.ts); on top, a transparent canvas with the borders, the lines and the
// points, drawn with d3-geo's orthographic projection, which is the same projection the picture
// uses, so both always match. Nothing is drawn unless something changes (a drag, the wheel, a
// flight to what is selected) and nothing turns by itself.
//
// Drag with the mouse or a finger to turn it, Ctrl + wheel or the buttons to zoom (the plain
// wheel scrolls the page; a line says so while the mouse is over the globe), click a point or a
// line to open its card. Without WebGL 2 the picture is replaced by a plain map (land and sea).
// With `choropleth`, countries are filled by their value under the borders (and can be clicked).
import * as React from "react";
import { useTranslation } from "react-i18next";
import { Minus, Plus, X } from "lucide-react";
import { geoArea, geoContains, geoDistance, geoInterpolate, geoOrthographic, geoPath, type GeoProjection } from "d3-geo";
import flat from "@/assets/globe/flat.json";
import type { GlobeProps } from "@/components/Globe";
import { createEarthGl, type EarthGl } from "./earthGl";
import { countryShapes } from "./countries";
import { features, findSelected } from "./geo";

const MIN_ZOOM = 1;
const MAX_ZOOM = 8;
const HALF_PI = Math.PI / 2;

function pairs(l: number[]): [number, number][] {
  const out: [number, number][] = [];
  for (let i = 0; i + 1 < l.length; i += 2) out.push([l[i], l[i + 1]]);
  return out;
}

/// Natural Earth 1:110m (public domain), the same data as the printed map: the land, only used
/// for the plain map, and the borders between countries.
const LAND: GeoJSON.FeatureCollection = {
  type: "FeatureCollection",
  features: (flat.land as number[][][]).map((poly) => {
    const f: GeoJSON.Feature<GeoJSON.Polygon> = { type: "Feature", properties: {}, geometry: { type: "Polygon", coordinates: poly.map(pairs) } };
    // d3 fills the side of a ring that winds clockwise: a polygon that would cover more than
    // half the Earth is the wrong way round.
    if (geoArea(f) > 2 * Math.PI) f.geometry.coordinates = f.geometry.coordinates.map((r) => [...r].reverse());
    return f;
  }),
};
const BORDERS: GeoJSON.MultiLineString = { type: "MultiLineString", coordinates: (flat.borders as number[][]).map(pairs) };
const SPHERE = { type: "Sphere" } as const;

/// The countries for the choropleth: each ring a polygon of its own, wound the way d3 fills its
/// inside (drawn together with the even-odd rule, a hole such as Lesotho stays empty).
interface CountryGeo {
  iso: string;
  polygons: GeoJSON.Feature<GeoJSON.Polygon>[];
  all: GeoJSON.FeatureCollection;
}
let countryGeo: CountryGeo[] | null = null;
function countries(): CountryGeo[] {
  if (!countryGeo) {
    countryGeo = countryShapes().map((c) => {
      const polygons = c.rings.map((ring) => {
        const f: GeoJSON.Feature<GeoJSON.Polygon> = { type: "Feature", properties: {}, geometry: { type: "Polygon", coordinates: [ring] } };
        if (geoArea(f) > 2 * Math.PI) f.geometry.coordinates = [[...ring].reverse()];
        return f;
      });
      return { iso: c.iso, polygons, all: { type: "FeatureCollection", features: polygons } };
    });
  }
  return countryGeo;
}

/// Inside a country: inside an odd number of its rings.
function inCountry(c: CountryGeo, ll: [number, number]): boolean {
  return c.polygons.filter((f) => geoContains(f, ll)).length % 2 === 1;
}

function useDark(): boolean {
  const q = React.useMemo(() => window.matchMedia?.("(prefers-color-scheme: dark)"), []);
  const [dark, setDark] = React.useState(!!q?.matches);
  React.useEffect(() => {
    if (!q) return;
    const on = () => setDark(q.matches);
    q.addEventListener("change", on);
    return () => q.removeEventListener("change", on);
  }, [q]);
  return dark;
}

/// A faint starry sky behind the globe, in the dark theme.
const STARS = [
  [12, 18, 0.7],
  [24, 72, 0.5],
  [37, 33, 0.6],
  [8, 55, 0.4],
  [64, 12, 0.6],
  [78, 64, 0.5],
  [88, 28, 0.7],
  [93, 82, 0.4],
  [55, 88, 0.5],
  [70, 40, 0.3],
  [18, 90, 0.5],
  [44, 8, 0.4],
  [96, 50, 0.5],
  [4, 34, 0.6],
  [83, 92, 0.3],
  [30, 52, 0.3],
]
  .map(([x, y, a]) => `radial-gradient(1.2px 1.2px at ${x}% ${y}%, rgba(255,255,255,${a}), transparent)`)
  .join(", ");

/// Colours that are not the data's own.
function palette(dark: boolean) {
  return dark
    ? {
        bg: `${STARS}, radial-gradient(ellipse at 50% 50%, #10263c 0%, #07111d 55%, #02050a 100%)`,
        glow: "0 0 28px 6px rgba(90, 170, 255, 0.45), 0 0 90px 30px rgba(40, 110, 220, 0.22)",
        bright: 0.86,
        sea: "#0a1f33",
        land: "#2b3a4a",
        border: "rgba(230, 240, 255, 0.40)",
        point: "#fde047",
        stroke: "#0b1622",
        halo: "rgba(253, 224, 71, 0.38)",
        arc: "#fde047",
      }
    : {
        bg: "radial-gradient(ellipse at 50% 50%, #ffffff 0%, #eaf3f6 55%, #d3e3ea 100%)",
        glow: "0 0 24px 5px rgba(110, 175, 235, 0.55), 0 0 70px 22px rgba(120, 180, 230, 0.3)",
        bright: 1,
        sea: "#1d4a73",
        land: "#c9c3ae",
        border: "rgba(255, 255, 255, 0.55)",
        point: "#ca8a04",
        stroke: "#ffffff",
        halo: "rgba(202, 138, 4, 0.38)",
        arc: "#f59e0b",
      };
}

const clampLat = (lat: number) => Math.max(-85, Math.min(85, lat));
/// `x` kept between `lo` and `hi`; `lo` when there is no room at all.
const clamp = (x: number, lo: number, hi: number) => (hi < lo ? lo : Math.max(lo, Math.min(hi, x)));

/// Distance from (x, y) to the segment a-b, in pixels.
function segDist(x: number, y: number, a: [number, number], b: [number, number]): number {
  const dx = b[0] - a[0];
  const dy = b[1] - a[1];
  const l2 = dx * dx + dy * dy;
  const t = l2 ? Math.max(0, Math.min(1, ((x - a[0]) * dx + (y - a[1]) * dy) / l2)) : 0;
  return Math.hypot(x - (a[0] + t * dx), y - (a[1] + t * dy));
}

interface View {
  lon: number;
  lat: number;
  zoom: number;
  w: number;
}

export default function GlobeLive(props: GlobeProps) {
  const { height = 420, center, selectedId } = props;
  const { t } = useTranslation();
  const dark = useDark();
  const colours = palette(dark);
  const box = React.useRef<HTMLDivElement>(null);
  const earthCanvas = React.useRef<HTMLCanvasElement>(null);
  const overlay = React.useRef<HTMLCanvasElement>(null);
  const glow = React.useRef<HTMLDivElement>(null);
  const card = React.useRef<HTMLDivElement>(null);
  const earth = React.useRef<EarthGl | null>(null);
  const [plain, setPlain] = React.useState(false);
  const [ready, setReady] = React.useState(false);
  const [hover, setHover] = React.useState<{ label: string; x: number; y: number } | null>(null);
  const view = React.useRef<View>({ lon: center?.[0] ?? 10, lat: clampLat(center?.[1] ?? 30), zoom: 1, w: 0 });
  const selected = React.useMemo(() => findSelected(props, selectedId), [props.points, props.areas, props.arcs, props.choropleth, selectedId]);
  const latest = React.useRef({ props, selected, colours, height, plain });
  latest.current = { props, selected, colours, height, plain };
  const frame = React.useRef(0);
  const flight = React.useRef(0);

  const projection = React.useCallback((): GeoProjection => {
    const v = view.current;
    const h = latest.current.height;
    const base = Math.min(0.43 * h, 0.46 * v.w);
    return geoOrthographic()
      .clipAngle(90)
      .precision(0.3)
      .rotate([-v.lon, -v.lat])
      .translate([v.w / 2, h / 2])
      .scale(base * v.zoom);
  }, []);

  const draw = React.useCallback(() => {
    frame.current = 0;
    const c = overlay.current;
    const v = view.current;
    if (!c || !v.w) return;
    const { props: p, selected: s, colours: col, height: h, plain: isPlain } = latest.current;
    const dpr = window.devicePixelRatio || 1;
    const pr = projection();
    const radius = pr.scale();

    const pictured = !isPlain && !!earth.current?.draw({ cx: v.w / 2, cy: h / 2, radius, lon: v.lon, lat: v.lat, bright: col.bright }, v.w, h, dpr);

    const W = Math.round(v.w * dpr);
    const H = Math.round(h * dpr);
    if (c.width !== W || c.height !== H) {
      c.width = W;
      c.height = H;
    }
    const ctx = c.getContext("2d");
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, v.w, h);
    const path = geoPath(pr, ctx);
    if (!pictured) {
      // Plain map: while the picture loads, or for good without WebGL 2.
      ctx.beginPath();
      path(SPHERE);
      ctx.fillStyle = col.sea;
      ctx.fill();
      ctx.beginPath();
      path(LAND);
      ctx.fillStyle = col.land;
      ctx.fill();
    }
    const selId = p.selectedId ?? null;
    if (p.choropleth) {
      const ch = p.choropleth;
      for (const c of countries()) {
        const v = ch.values[c.iso];
        const fill = v === undefined ? (ch.noData ?? null) : ch.color(v);
        if (!fill) continue;
        ctx.beginPath();
        path(c.all);
        ctx.fillStyle = fill;
        ctx.fill("evenodd");
      }
      const sel = selId?.startsWith("country:") ? countries().find((c) => `country:${c.iso}` === selId) : undefined;
      if (sel) {
        ctx.beginPath();
        path(sel.all);
        ctx.lineWidth = 2.2;
        ctx.strokeStyle = col.point;
        ctx.stroke();
      }
    }
    // Solid, not dashed: a dashed line of thousands of pieces is slow to paint.
    ctx.beginPath();
    path(BORDERS);
    ctx.lineWidth = 0.6;
    ctx.strokeStyle = col.border;
    ctx.stroke();

    for (const a of p.areas ?? []) {
      ctx.beginPath();
      path({ type: "FeatureCollection", features: features(a.geojson) });
      ctx.globalAlpha = a.opacity ?? 0.35;
      ctx.fillStyle = a.color;
      ctx.fill();
      ctx.globalAlpha = 0.9;
      ctx.lineWidth = a.id === selId ? 2.4 : 1.2;
      ctx.strokeStyle = a.color;
      ctx.stroke();
      ctx.globalAlpha = 1;
    }
    ctx.lineCap = "round";
    for (const a of p.arcs ?? []) {
      ctx.beginPath();
      path({ type: "LineString", coordinates: [a.from, a.to] });
      ctx.lineWidth = a.id === selId ? 3.6 : 2.2;
      ctx.strokeStyle = a.color ?? col.arc;
      ctx.globalAlpha = 0.92;
      ctx.stroke();
      ctx.globalAlpha = 1;
    }

    const centre: [number, number] = [v.lon, v.lat];
    const pts = [...(p.points ?? [])].sort((a, b) => Number(a.id === selId) - Number(b.id === selId));
    for (const pt of pts) {
      if (geoDistance([pt.lon, pt.lat], centre) > HALF_PI - 0.01) continue;
      const xy = pr([pt.lon, pt.lat]);
      if (!xy) continue;
      const r = pt.size ?? 6;
      if (pt.id === selId) {
        ctx.beginPath();
        ctx.arc(xy[0], xy[1], r + 8, 0, 2 * Math.PI);
        ctx.fillStyle = col.halo;
        ctx.fill();
      }
      if (pt.hollow) {
        // A ring in the point's colour between two thin outlines, so that it shows on any ground.
        ctx.beginPath();
        ctx.arc(xy[0], xy[1], r, 0, 2 * Math.PI);
        ctx.lineWidth = 1;
        ctx.strokeStyle = col.stroke;
        ctx.stroke();
        ctx.beginPath();
        ctx.arc(xy[0], xy[1], r - 2, 0, 2 * Math.PI);
        ctx.lineWidth = 3;
        ctx.strokeStyle = pt.color ?? col.point;
        ctx.stroke();
        ctx.beginPath();
        ctx.arc(xy[0], xy[1], Math.max(1, r - 4), 0, 2 * Math.PI);
        ctx.lineWidth = 1;
        ctx.strokeStyle = col.stroke;
        ctx.stroke();
        continue;
      }
      ctx.beginPath();
      ctx.arc(xy[0], xy[1], r, 0, 2 * Math.PI);
      ctx.fillStyle = pt.color ?? col.point;
      ctx.fill();
      ctx.lineWidth = 1.4;
      ctx.strokeStyle = col.stroke;
      ctx.stroke();
    }

    // The glow of the atmosphere, only while the whole globe is in view.
    if (glow.current) {
      const g = glow.current.style;
      g.display = radius < 0.55 * h ? "" : "none";
      g.width = g.height = `${2 * radius}px`;
      g.left = `${v.w / 2 - radius}px`;
      g.top = `${h / 2 - radius}px`;
    }

    // The card of what is selected: beside its point, inside the box; hidden behind the Earth.
    const el = card.current;
    if (el) {
      let shown = false;
      if (s && geoDistance(s.center, centre) < HALF_PI - 0.01) {
        const xy = pr(s.center);
        if (xy && xy[0] >= 0 && xy[0] <= v.w && xy[1] >= 0 && xy[1] <= h) {
          const cw = el.offsetWidth;
          const ch = el.offsetHeight;
          const gap = 18;
          let x: number;
          let y: number;
          if (v.w - xy[0] - gap >= cw + 8) [x, y] = [xy[0] + gap, xy[1] - ch / 2];
          else if (xy[0] - gap >= cw + 8) [x, y] = [xy[0] - gap - cw, xy[1] - ch / 2];
          else [x, y] = [xy[0] - cw / 2, xy[1] - gap - ch < 8 ? xy[1] + gap : xy[1] - gap - ch];
          el.style.transform = `translate(${Math.round(clamp(x, 8, v.w - cw - 8))}px, ${Math.round(clamp(y, 8, h - ch - 8))}px)`;
          shown = true;
        }
      }
      el.style.visibility = shown ? "visible" : "hidden";
    }
  }, [projection]);

  const schedule = React.useCallback(() => {
    if (!frame.current) frame.current = requestAnimationFrame(draw);
  }, [draw]);

  const flyTo = React.useCallback(
    (to: [number, number]) => {
      cancelAnimationFrame(flight.current);
      const v = view.current;
      const from: [number, number] = [v.lon, v.lat];
      const target: [number, number] = [to[0], clampLat(to[1])];
      const d = geoDistance(from, target);
      const reduced = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
      if (d < 1e-4 || reduced || !v.w) {
        [v.lon, v.lat] = target;
        schedule();
        return;
      }
      const along = geoInterpolate(from, target);
      const duration = 380 + 520 * Math.min(1, d / Math.PI);
      const t0 = performance.now();
      const step = (now: number) => {
        const k = Math.min(1, (now - t0) / duration);
        const e = k < 0.5 ? 4 * k * k * k : 1 - (-2 * k + 2) ** 3 / 2;
        [v.lon, v.lat] = along(e);
        draw();
        flight.current = k < 1 ? requestAnimationFrame(step) : 0;
      };
      flight.current = requestAnimationFrame(step);
    },
    [draw, schedule],
  );

  // The picture of the Earth (or the plain map), and the size of the box.
  React.useEffect(() => {
    const c = earthCanvas.current;
    const b = box.current;
    if (!c || !b) return;
    const gl = createEarthGl(c, () => {
      setReady(true);
      schedule();
    });
    earth.current = gl;
    if (!gl) {
      setPlain(true);
      setReady(true);
    }
    view.current.w = b.clientWidth;
    const ro = new ResizeObserver(() => {
      view.current.w = b.clientWidth;
      schedule();
    });
    ro.observe(b);
    schedule();
    return () => {
      ro.disconnect();
      cancelAnimationFrame(frame.current);
      cancelAnimationFrame(flight.current);
      frame.current = 0;
      gl?.dispose();
      earth.current = null;
    };
  }, [schedule]);

  // Anything shown changed: draw again (the card may have changed size too).
  React.useLayoutEffect(() => schedule(), [schedule, props.points, props.areas, props.arcs, props.choropleth, selectedId, dark, height, plain, selected]);

  // Fly to what is selected, and to a new centre asked for by the page. Only when the selection
  // changes (its id or its place): pages that build their points again on each render
  // (Ancestry, Ancient populations) would otherwise bring the globe back to it after the
  // person turned it.
  const selectedAt = selected ? `${selectedId}|${selected.center[0]}|${selected.center[1]}` : null;
  React.useEffect(() => {
    const s = latest.current.selected;
    if (s) flyTo(s.center);
  }, [selectedAt, flyTo]);
  React.useEffect(() => {
    if (center) flyTo(center);
  }, [center?.[0], center?.[1], flyTo]);

  // What is under the pointer: a point (nearest first), a line, or an area.
  const pick = React.useCallback(
    (x: number, y: number): { id: string; label?: string } | null => {
      const p = latest.current.props;
      const v = view.current;
      const pr = projection();
      const centre: [number, number] = [v.lon, v.lat];
      let best: { id: string; label?: string; d: number } | null = null;
      for (const pt of p.points ?? []) {
        if (geoDistance([pt.lon, pt.lat], centre) > HALF_PI - 0.01) continue;
        const xy = pr([pt.lon, pt.lat]);
        if (!xy) continue;
        const d = Math.hypot(x - xy[0], y - xy[1]);
        if (d <= (pt.size ?? 6) + 4 && (!best || d < best.d)) best = { id: pt.id, label: pt.label, d };
      }
      if (best) return best;
      for (const a of p.arcs ?? []) {
        const along = geoInterpolate(a.from, a.to);
        let prev: [number, number] | null = null;
        for (let i = 0; i <= 48; i++) {
          const ll = along(i / 48);
          const xy = geoDistance(ll, centre) < HALF_PI ? pr(ll) : null;
          if (xy && prev && segDist(x, y, prev, xy) <= 5) return { id: a.id, label: a.label };
          prev = xy;
        }
      }
      const ll = pr.invert?.([x, y]);
      if (ll && geoDistance(ll, centre) < HALF_PI) {
        for (const a of p.areas ?? []) {
          if (features(a.geojson).some((f) => geoContains(f, ll))) return { id: a.id, label: a.label };
        }
        if (p.choropleth) {
          const c = countries().find((x) => inCountry(x, ll as [number, number]));
          if (c) return { id: `country:${c.iso}`, label: p.choropleth.label?.(c.iso) ?? c.iso };
        }
      }
      return null;
    },
    [projection],
  );

  // Turning with the mouse or a finger; a press that does not move is a click.
  const drag = React.useRef<{ x: number; y: number; lon: number; lat: number; moved: boolean } | null>(null);
  const local = (e: React.PointerEvent) => {
    const r = overlay.current!.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top] as const;
  };
  const onPointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (e.button !== 0) return;
    cancelAnimationFrame(flight.current);
    const [x, y] = local(e);
    drag.current = { x, y, lon: view.current.lon, lat: view.current.lat, moved: false };
    e.currentTarget.setPointerCapture(e.pointerId);
    setHover(null);
  };
  const onPointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const [x, y] = local(e);
    const d = drag.current;
    if (d) {
      if (!d.moved && Math.hypot(x - d.x, y - d.y) < 3) return;
      d.moved = true;
      e.currentTarget.style.cursor = "grabbing";
      // The spot under the pointer follows it: one radius of movement = one radian.
      const k = 180 / Math.PI / projection().scale();
      view.current.lon = d.lon - (x - d.x) * k;
      view.current.lat = clampLat(d.lat + (y - d.y) * k);
      schedule();
      return;
    }
    const hit = pick(x, y);
    e.currentTarget.style.cursor = hit ? "pointer" : "grab";
    setHover(hit && hit.id !== latest.current.props.selectedId && hit.label ? { label: hit.label, x, y } : null);
  };
  const onPointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const d = drag.current;
    drag.current = null;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) e.currentTarget.releasePointerCapture(e.pointerId);
    e.currentTarget.style.cursor = "grab";
    if (d && !d.moved) {
      const [x, y] = local(e);
      latest.current.props.onSelect?.(pick(x, y)?.id ?? null);
    }
  };

  const zoomBy = React.useCallback(
    (f: number) => {
      const v = view.current;
      v.zoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, v.zoom * f));
      schedule();
    },
    [schedule],
  );
  // The plain wheel scrolls the page (the globe is half the screen high and trapped it); Ctrl +
  // wheel zooms, and so does a touchpad pinch, which arrives with ctrlKey (decided by the
  // author, 25-nov). A listener of its own: React's is passive and cannot stop the page zoom.
  const [wheelHint, setWheelHint] = React.useState(false);
  const [inside, setInside] = React.useState(false);
  const hintTimer = React.useRef<number | undefined>(undefined);
  React.useEffect(() => {
    const c = overlay.current;
    if (!c) return;
    const onWheel = (e: WheelEvent) => {
      if (!e.ctrlKey) {
        setWheelHint(true);
        window.clearTimeout(hintTimer.current);
        hintTimer.current = window.setTimeout(() => setWheelHint(false), 1500);
        return;
      }
      e.preventDefault();
      zoomBy(Math.exp(-e.deltaY * 0.0015));
    };
    c.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      c.removeEventListener("wheel", onWheel);
      window.clearTimeout(hintTimer.current);
    };
  }, [zoomBy]);

  return (
    <div
      ref={box}
      className="globe relative w-full touch-none select-none overflow-hidden rounded-lg border"
      style={{ height, background: colours.bg }}
      data-globe-ready={ready ? "1" : "0"}
    >
      <div ref={glow} aria-hidden className="pointer-events-none absolute rounded-full" style={{ boxShadow: colours.glow }} />
      <canvas ref={earthCanvas} aria-hidden className="absolute inset-0 h-full w-full" />
      <canvas
        ref={overlay}
        className="absolute inset-0 h-full w-full cursor-grab"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={() => (drag.current = null)}
        onPointerEnter={() => setInside(true)}
        onPointerLeave={() => {
          setInside(false);
          if (!drag.current) setHover(null);
        }}
        onDoubleClick={() => zoomBy(1.8)}
      />
      <div className="absolute top-2 right-2 flex flex-col overflow-hidden rounded-md border bg-background/90 shadow-sm">
        <button type="button" className="grid size-7 place-items-center hover:bg-muted" onClick={() => zoomBy(1.6)} aria-label={t("globe.zoom_in")} title={t("globe.zoom_in")}>
          <Plus className="size-4" />
        </button>
        <button type="button" className="grid size-7 place-items-center border-t hover:bg-muted" onClick={() => zoomBy(1 / 1.6)} aria-label={t("globe.zoom_out")} title={t("globe.zoom_out")}>
          <Minus className="size-4" />
        </button>
      </div>
      {wheelHint && (
        <div className="no-print pointer-events-none absolute top-1/2 left-1/2 z-10 -translate-x-1/2 -translate-y-1/2 rounded-md bg-black/75 px-3 py-1.5 text-sm text-white">
          {t("globe.wheel_hint")}
        </div>
      )}
      {inside && !wheelHint && (
        <div className="no-print pointer-events-none absolute top-2 left-2 z-10 max-w-[70%] rounded bg-background/85 px-2 py-0.5 text-xs text-muted-foreground">
          {t("globe.help")}
        </div>
      )}
      <div className="pointer-events-none absolute right-2 bottom-1 text-[10px] text-muted-foreground">
        {plain ? "Natural Earth" : "NASA Blue Marble · Natural Earth"}
      </div>
      {hover && (
        <div
          className="pointer-events-none absolute z-10 max-w-[260px] rounded-md border bg-popover px-2 py-1 text-xs font-semibold [overflow-wrap:anywhere] text-popover-foreground shadow-md"
          style={{ top: Math.max(4, hover.y - 30), ...(hover.x > view.current.w - 240 ? { right: view.current.w - hover.x + 14 } : { left: hover.x + 14 }) }}
        >
          {hover.label}
        </div>
      )}
      <div
        ref={card}
        className="absolute top-0 left-0 z-20 w-[min(280px,calc(100%-16px))] overflow-y-auto rounded-lg border bg-popover px-3 py-2 text-popover-foreground shadow-lg"
        style={{ visibility: "hidden", maxHeight: height - 16 }}
      >
        {selected && (
          <>
            <button
              type="button"
              className="absolute top-1 right-1 grid size-6 place-items-center rounded text-muted-foreground hover:bg-muted"
              onClick={() => props.onSelect?.(null)}
              aria-label={t("globe.close")}
              title={t("globe.close")}
            >
              <X className="size-3.5" />
            </button>
            <div className="pr-6 text-[13px] font-semibold [overflow-wrap:anywhere]">{selected.label}</div>
            {selected.detail && <div className="mt-0.5 text-xs whitespace-pre-line text-muted-foreground [overflow-wrap:anywhere]">{selected.detail}</div>}
          </>
        )}
      </div>
    </div>
  );
}
