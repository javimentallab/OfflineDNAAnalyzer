// MINIMAL VERSION of the shared globe, made in the "Your traits in history" branch only to try
// that page: the Ancestry branch owns `Globe.tsx` and its version replaces this one when the
// branches are joined (same interface).
//
// MapLibre GL with the globe projection and a world map kept inside the program (Natural Earth
// countries, public domain): no tiles, no fonts, no network. The worker is a file of the
// program itself, so the window's content security policy (no network, no blob:) allows it.
import * as React from "react";
import * as maplibregl from "maplibre-gl/dist/maplibre-gl-csp";
import workerUrl from "maplibre-gl/dist/maplibre-gl-csp-worker.js?url";
import "maplibre-gl/dist/maplibre-gl.css";
import type { Feature, FeatureCollection, Geometry } from "geojson";

maplibregl.setWorkerUrl(workerUrl);

export interface GlobePoint {
  id: string;
  lat: number;
  lon: number;
  label: string;
  detail?: string;
  color?: string;
  size?: number;
}
export interface GlobeArea {
  id: string;
  geojson: Feature | FeatureCollection;
  color: string;
  opacity?: number;
  label?: string;
}
/// `from` and `to` are [lon, lat].
export interface GlobeArc {
  id: string;
  from: [number, number];
  to: [number, number];
  color?: string;
  label?: string;
}
export interface GlobeProps {
  points?: GlobePoint[];
  areas?: GlobeArea[];
  arcs?: GlobeArc[];
  selectedId?: string | null;
  onSelect?: (id: string | null) => void;
  height?: number;
  autoRotate?: boolean;
  /// [lon, lat]
  center?: [number, number];
}

const dark = () => !!window.matchMedia?.("(prefers-color-scheme: dark)").matches;

/// Great circle between two points, as a line of `n` segments.
function greatCircle(a: [number, number], b: [number, number], n = 64): [number, number][] {
  const rad = Math.PI / 180;
  const [l1, p1] = [a[0] * rad, a[1] * rad];
  const [l2, p2] = [b[0] * rad, b[1] * rad];
  const d = 2 * Math.asin(Math.sqrt(Math.sin((p2 - p1) / 2) ** 2 + Math.cos(p1) * Math.cos(p2) * Math.sin((l2 - l1) / 2) ** 2));
  if (d === 0) return [a, b];
  const out: [number, number][] = [];
  for (let i = 0; i <= n; i++) {
    const f = i / n;
    const A = Math.sin((1 - f) * d) / Math.sin(d);
    const B = Math.sin(f * d) / Math.sin(d);
    const x = A * Math.cos(p1) * Math.cos(l1) + B * Math.cos(p2) * Math.cos(l2);
    const y = A * Math.cos(p1) * Math.sin(l1) + B * Math.cos(p2) * Math.sin(l2);
    const z = A * Math.sin(p1) + B * Math.sin(p2);
    out.push([Math.atan2(y, x) / rad, Math.atan2(z, Math.sqrt(x * x + y * y)) / rad]);
  }
  return out;
}

function esc(s: string): string {
  return s.replace(/[&<>"]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[ch] as string);
}

type Fc = FeatureCollection<Geometry, Record<string, unknown>>;

export function Globe({ points = [], areas = [], arcs = [], selectedId = null, onSelect, height = 420, autoRotate = false, center = [-4, 40] }: GlobeProps) {
  const box = React.useRef<HTMLDivElement>(null);
  const map = React.useRef<maplibregl.Map | null>(null);
  const [ready, setReady] = React.useState(false);
  const popup = React.useRef<maplibregl.Popup | null>(null);
  const select = React.useRef(onSelect);
  select.current = onSelect;
  const info = React.useRef(new Map<string, { label: string; detail?: string; at: [number, number] }>());

  React.useEffect(() => {
    if (!box.current) return;
    let cancelled = false;
    const isDark = dark();
    const m = new maplibregl.Map({
      container: box.current,
      style: {
        version: 8,
        projection: { type: "globe" },
        sky: { "atmosphere-blend": ["interpolate", ["linear"], ["zoom"], 0, 1, 5, 1, 7, 0] },
        sources: {},
        layers: [{ id: "ocean", type: "background", paint: { "background-color": isDark ? "#0b2233" : "#b9d6e6" } }],
      },
      center,
      zoom: 1.6,
      attributionControl: false,
      renderWorldCopies: false,
    });
    map.current = m;
    m.addControl(new maplibregl.NavigationControl({ showCompass: false }), "top-right");
    m.on("load", () => {
      void import("@/assets/world-countries.json").then((mod) => {
        if (cancelled) return;
        m.addSource("countries", { type: "geojson", data: (mod as { default: Fc }).default });
        m.addLayer({ id: "land", type: "fill", source: "countries", paint: { "fill-color": isDark ? "#2c3e35" : "#e8e4d8" } }, undefined);
        m.addLayer({ id: "borders", type: "line", source: "countries", paint: { "line-color": isDark ? "#4b5d55" : "#b5ae9b", "line-width": 0.5 } });
        for (const id of ["areas", "arcs", "points"]) m.addSource(id, { type: "geojson", data: { type: "FeatureCollection", features: [] } });
        m.addLayer({ id: "areas", type: "fill", source: "areas", paint: { "fill-color": ["get", "color"], "fill-opacity": ["get", "opacity"] } });
        m.addLayer({ id: "arcs", type: "line", source: "arcs", layout: { "line-cap": "round" }, paint: { "line-color": ["get", "color"], "line-width": 2.5, "line-dasharray": [2, 1.5] } });
        m.addLayer({
          id: "points",
          type: "circle",
          source: "points",
          paint: {
            "circle-color": ["get", "color"],
            "circle-radius": ["get", "size"],
            "circle-opacity": 0.85,
            "circle-stroke-color": ["case", ["get", "selected"], "#facc15", isDark ? "#0b0f14" : "#ffffff"],
            "circle-stroke-width": ["case", ["get", "selected"], 3, 1],
          },
        });
        const open = (id: string) => {
          const x = info.current.get(id);
          popup.current?.remove();
          if (!x) return;
          popup.current = new maplibregl.Popup({ closeButton: true, maxWidth: "280px" })
            .setLngLat(x.at)
            .setHTML(`<div style="font-weight:600">${esc(x.label)}</div>${x.detail ? `<div>${esc(x.detail)}</div>` : ""}`)
            .addTo(m);
        };
        for (const layer of ["points", "arcs", "areas"]) {
          m.on("click", layer, (e) => {
            const id = e.features?.[0]?.properties?.id as string | undefined;
            if (!id) return;
            const x = info.current.get(id);
            if (x && layer !== "points") x.at = [e.lngLat.lng, e.lngLat.lat];
            open(id);
            select.current?.(id);
          });
          m.on("mouseenter", layer, () => (m.getCanvas().style.cursor = "pointer"));
          m.on("mouseleave", layer, () => (m.getCanvas().style.cursor = ""));
        }
        setReady(true);
      });
    });
    return () => {
      cancelled = true;
      popup.current?.remove();
      m.remove();
      map.current = null;
      setReady(false);
    };
    // The map is made once; the data follow below.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Data.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready) return;
    const inf = info.current;
    inf.clear();
    const pts: Fc = {
      type: "FeatureCollection",
      features: points.map((p) => {
        inf.set(p.id, { label: p.label, detail: p.detail, at: [p.lon, p.lat] });
        return { type: "Feature", properties: { id: p.id, color: p.color ?? "#0ea5a4", size: p.size ?? 6, selected: p.id === selectedId }, geometry: { type: "Point", coordinates: [p.lon, p.lat] } };
      }),
    };
    const ars: Fc = {
      type: "FeatureCollection",
      features: arcs.map((a) => {
        inf.set(a.id, { label: a.label ?? "", at: a.to });
        return { type: "Feature", properties: { id: a.id, color: a.color ?? "#f97316" }, geometry: { type: "LineString", coordinates: greatCircle(a.from, a.to) } };
      }),
    };
    const ars2: Fc = {
      type: "FeatureCollection",
      features: areas.flatMap((a) => {
        inf.set(a.id, { label: a.label ?? "", at: center });
        const list = a.geojson.type === "FeatureCollection" ? a.geojson.features : [a.geojson];
        return list.map((f) => ({ ...f, properties: { ...(f.properties ?? {}), id: a.id, color: a.color, opacity: a.opacity ?? 0.35 } }));
      }),
    };
    (m.getSource("points") as maplibregl.GeoJSONSource | undefined)?.setData(pts);
    (m.getSource("arcs") as maplibregl.GeoJSONSource | undefined)?.setData(ars);
    (m.getSource("areas") as maplibregl.GeoJSONSource | undefined)?.setData(ars2);
  }, [points, arcs, areas, selectedId, ready, center]);

  // Fly to the selected point.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready || !selectedId) return;
    const p = points.find((x) => x.id === selectedId);
    if (p) m.flyTo({ center: [p.lon, p.lat], zoom: Math.max(m.getZoom(), 3), speed: 0.8 });
    // Only when the selection changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectedId, ready]);

  // Slow turn until the person touches the globe.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready || !autoRotate) return;
    let stop = false;
    const halt = () => (stop = true);
    m.on("mousedown", halt);
    m.on("touchstart", halt);
    m.on("wheel", halt);
    let raf = 0;
    const step = () => {
      if (stop) return;
      const c = m.getCenter();
      m.setCenter([c.lng + 0.05, c.lat]);
      raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => {
      cancelAnimationFrame(raf);
      m.off("mousedown", halt);
      m.off("touchstart", halt);
      m.off("wheel", halt);
    };
  }, [autoRotate, ready]);

  return <div ref={box} className="w-full overflow-hidden rounded-lg border" style={{ height }} />;
}
