// A 3D globe (MapLibre GL, globe projection) with the world drawn from a map kept inside the
// program: no tiles, no fonts, no network. MINIMAL VERSION made for the Haplogroups branch;
// the shared one comes from the Ascendancy branch with this same interface.
// The window's CSP has no `blob:` workers, so the CSP build of MapLibre runs its worker
// from a file of the program.
import * as React from "react";
import type * as GeoJSON from "geojson";
import maplibregl from "maplibre-gl/dist/maplibre-gl-csp";
import workerUrl from "maplibre-gl/dist/maplibre-gl-csp-worker?url";
import "maplibre-gl/dist/maplibre-gl.css";
import land from "@/components/globe-land-110m.json";
import { usePrinting } from "@/components/Section";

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
  geojson: GeoJSON.Feature | GeoJSON.FeatureCollection;
  color: string;
  opacity?: number;
  label?: string;
}
// [lon, lat]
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
  center?: [number, number];
}

const dark = () => !!window.matchMedia?.("(prefers-color-scheme: dark)").matches;

/// Points along the great circle between two places, so arcs follow the globe.
function greatCircle(from: [number, number], to: [number, number], steps = 48): [number, number][] {
  const rad = Math.PI / 180;
  const [l1, p1] = [from[0] * rad, from[1] * rad];
  const [l2, p2] = [to[0] * rad, to[1] * rad];
  const d = 2 * Math.asin(Math.sqrt(Math.sin((p2 - p1) / 2) ** 2 + Math.cos(p1) * Math.cos(p2) * Math.sin((l2 - l1) / 2) ** 2));
  if (d < 1e-6) return [from, to];
  const out: [number, number][] = [];
  for (let i = 0; i <= steps; i++) {
    const f = i / steps;
    const a = Math.sin((1 - f) * d) / Math.sin(d);
    const b = Math.sin(f * d) / Math.sin(d);
    const x = a * Math.cos(p1) * Math.cos(l1) + b * Math.cos(p2) * Math.cos(l2);
    const y = a * Math.cos(p1) * Math.sin(l1) + b * Math.cos(p2) * Math.sin(l2);
    const z = a * Math.sin(p1) + b * Math.sin(p2);
    out.push([Math.atan2(y, x) / rad, Math.atan2(z, Math.sqrt(x * x + y * y)) / rad]);
  }
  return out;
}

function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
}

export function Globe({ points = [], areas = [], arcs = [], selectedId = null, onSelect, height = 420, autoRotate = false, center = [10, 30] }: GlobeProps) {
  const box = React.useRef<HTMLDivElement>(null);
  const map = React.useRef<maplibregl.Map | null>(null);
  const popup = React.useRef<maplibregl.Popup | null>(null);
  const [ready, setReady] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const printing = usePrinting();
  const select = React.useRef(onSelect);
  select.current = onSelect;

  React.useEffect(() => {
    if (!box.current) return;
    const d = dark();
    let m: maplibregl.Map;
    try {
      m = new maplibregl.Map({
        container: box.current,
        center,
        zoom: 1.2,
        attributionControl: false,
        // Drawn again for printing: the canvas keeps its pixels.
        canvasContextAttributes: { preserveDrawingBuffer: true },
        style: {
          version: 8,
          projection: { type: "globe" },
          sources: { land: { type: "geojson", data: land as unknown as GeoJSON.FeatureCollection } },
          sky: { "atmosphere-blend": ["interpolate", ["linear"], ["zoom"], 0, 1, 5, 1, 7, 0] },
          layers: [
            { id: "ocean", type: "background", paint: { "background-color": d ? "#0b2236" : "#cfe3f1" } },
            { id: "land", type: "fill", source: "land", paint: { "fill-color": d ? "#3a4a3f" : "#e8e4d6" } },
            { id: "coast", type: "line", source: "land", paint: { "line-color": d ? "#5d7064" : "#b9b29a", "line-width": 0.6 } },
          ],
        },
      });
    } catch {
      setFailed(true);
      return;
    }
    m.addControl(new maplibregl.NavigationControl({ showCompass: false }), "top-right");
    m.on("load", () => setReady(true));
    m.on("error", () => {});
    map.current = m;
    return () => {
      popup.current?.remove();
      m.remove();
      map.current = null;
      setReady(false);
    };
    // The map is made once; data changes go through the effect below.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Areas, arcs and points.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready) return;
    for (const id of ["areas-fill", "arcs-line", "points-circle", "points-selected"]) if (m.getLayer(id)) m.removeLayer(id);
    for (const id of ["areas", "arcs", "points"]) if (m.getSource(id)) m.removeSource(id);
    m.addSource("areas", {
      type: "geojson",
      data: {
        type: "FeatureCollection",
        features: areas.flatMap((a) => {
          const fs = a.geojson.type === "FeatureCollection" ? a.geojson.features : [a.geojson];
          return fs.map((f) => ({ ...f, properties: { ...(f.properties ?? {}), id: a.id, color: a.color, opacity: a.opacity ?? 0.35 } }));
        }),
      },
    });
    m.addLayer({ id: "areas-fill", type: "fill", source: "areas", paint: { "fill-color": ["get", "color"], "fill-opacity": ["get", "opacity"] } });
    m.addSource("arcs", {
      type: "geojson",
      data: {
        type: "FeatureCollection",
        features: arcs.map((a) => ({ type: "Feature", properties: { id: a.id, color: a.color ?? "#d97706" }, geometry: { type: "LineString", coordinates: greatCircle(a.from, a.to) } })),
      },
    });
    m.addLayer({ id: "arcs-line", type: "line", source: "arcs", layout: { "line-cap": "round" }, paint: { "line-color": ["get", "color"], "line-width": 2.5, "line-opacity": 0.85 } });
    m.addSource("points", {
      type: "geojson",
      data: {
        type: "FeatureCollection",
        features: points.map((p) => ({ type: "Feature", properties: { id: p.id, color: p.color ?? "#0f766e", size: p.size ?? 6 }, geometry: { type: "Point", coordinates: [p.lon, p.lat] } })),
      },
    });
    m.addLayer({
      id: "points-circle",
      type: "circle",
      source: "points",
      paint: { "circle-color": ["get", "color"], "circle-radius": ["get", "size"], "circle-stroke-color": "#ffffff", "circle-stroke-width": 1.5 },
    });
    m.addLayer({
      id: "points-selected",
      type: "circle",
      source: "points",
      filter: ["==", ["get", "id"], selectedId ?? ""],
      paint: { "circle-color": "rgba(0,0,0,0)", "circle-radius": ["+", ["get", "size"], 5], "circle-stroke-color": "#eab308", "circle-stroke-width": 3 },
    });
  }, [ready, points, areas, arcs, selectedId]);

  // Pressing a point selects it; pressing elsewhere clears the selection.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready) return;
    const click = (e: maplibregl.MapMouseEvent) => {
      const f = m.queryRenderedFeatures(e.point, { layers: ["points-circle"] })[0];
      select.current?.(f ? String(f.properties?.id) : null);
    };
    const enter = () => (m.getCanvas().style.cursor = "pointer");
    const leave = () => (m.getCanvas().style.cursor = "");
    m.on("click", click);
    m.on("mouseenter", "points-circle", enter);
    m.on("mouseleave", "points-circle", leave);
    return () => {
      m.off("click", click);
      m.off("mouseenter", "points-circle", enter);
      m.off("mouseleave", "points-circle", leave);
    };
  }, [ready]);

  // The selected point: fly there and show its card.
  React.useEffect(() => {
    const m = map.current;
    popup.current?.remove();
    if (!m || !ready || !selectedId) return;
    const p = points.find((x) => x.id === selectedId);
    if (!p) return;
    m.flyTo({ center: [p.lon, p.lat], zoom: Math.max(m.getZoom(), 2), speed: 0.8 });
    popup.current = new maplibregl.Popup({ closeButton: true, maxWidth: "320px", offset: 12 })
      .setLngLat([p.lon, p.lat])
      .setHTML(`<div style="color:#111;font-size:12px;line-height:1.35"><strong>${escapeHtml(p.label)}</strong>${p.detail ? `<div style="margin-top:4px;white-space:pre-line">${escapeHtml(p.detail)}</div>` : ""}</div>`)
      .addTo(m);
    popup.current.on("close", () => select.current?.(null));
  }, [ready, selectedId, points]);

  // Slow turn while nobody touches it.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready || !autoRotate || printing) return;
    let id = 0;
    let idle = true;
    const stop = () => (idle = false);
    m.on("mousedown", stop);
    m.on("wheel", stop);
    const step = () => {
      if (idle && !selectedId) m.setCenter([m.getCenter().lng + 0.08, m.getCenter().lat]);
      id = requestAnimationFrame(step);
    };
    id = requestAnimationFrame(step);
    return () => {
      cancelAnimationFrame(id);
      m.off("mousedown", stop);
      m.off("wheel", stop);
    };
  }, [ready, autoRotate, printing, selectedId]);

  if (failed) return null;
  return <div ref={box} className="w-full overflow-hidden rounded-lg border" style={{ height }} />;
}
