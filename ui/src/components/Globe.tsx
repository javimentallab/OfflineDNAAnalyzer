// A 3D globe (MapLibre GL with the globe projection) on a world map kept inside the program
// (Natural Earth, public domain): no tiles, no fonts, nothing from the network. Points,
// areas and great-circle arcs; a click on a point selects it and shows its card, and a
// selected point is flown to.
// Minimal version made for the Ancient populations page; the shared one (same interface)
// comes from the Ancestry page.
/// <reference types="geojson" />
import * as React from "react";
import maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
// The window's CSP forbids workers made from blobs: MapLibre loads its worker from a file.
import workerUrl from "maplibre-gl/dist/maplibre-gl-csp-worker.js?url";
import land from "@/assets/ne_110m_land.json";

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
/** `from` and `to` are [lon, lat]. */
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

const DEFAULT_COLOR = "#0ea5e9";

/// Points along the great circle between two places, for a smooth arc on the globe.
function greatCircle(from: [number, number], to: [number, number], steps = 64): [number, number][] {
  const rad = Math.PI / 180;
  const [l1, p1] = [from[0] * rad, from[1] * rad];
  const [l2, p2] = [to[0] * rad, to[1] * rad];
  const d = 2 * Math.asin(Math.sqrt(Math.sin((p2 - p1) / 2) ** 2 + Math.cos(p1) * Math.cos(p2) * Math.sin((l2 - l1) / 2) ** 2));
  if (d === 0) return [from, to];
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

function dark(): boolean {
  return !!window.matchMedia?.("(prefers-color-scheme: dark)").matches;
}

function pointsData(points: GlobePoint[], selected: string | null | undefined): GeoJSON.FeatureCollection {
  return {
    type: "FeatureCollection",
    features: points.map((p) => ({
      type: "Feature",
      id: undefined,
      properties: { id: p.id, color: p.color ?? DEFAULT_COLOR, size: p.size ?? 5, selected: p.id === selected ? 1 : 0 },
      geometry: { type: "Point", coordinates: [p.lon, p.lat] },
    })),
  };
}

function arcsData(arcs: GlobeArc[]): GeoJSON.FeatureCollection {
  return {
    type: "FeatureCollection",
    features: arcs.map((a) => ({
      type: "Feature",
      properties: { id: a.id, color: a.color ?? DEFAULT_COLOR },
      geometry: { type: "LineString", coordinates: greatCircle(a.from, a.to) },
    })),
  };
}

function areasData(areas: GlobeArea[]): GeoJSON.FeatureCollection {
  const features: GeoJSON.Feature[] = [];
  for (const a of areas) {
    const list = a.geojson.type === "FeatureCollection" ? a.geojson.features : [a.geojson];
    for (const f of list) features.push({ ...f, properties: { ...(f.properties ?? {}), id: a.id, color: a.color, opacity: a.opacity ?? 0.35 } });
  }
  return { type: "FeatureCollection", features };
}

export function Globe({ points = [], areas = [], arcs = [], selectedId, onSelect, height = 420, autoRotate = false, center = [0, 30] }: GlobeProps) {
  const box = React.useRef<HTMLDivElement>(null);
  const map = React.useRef<maplibregl.Map | null>(null);
  const popup = React.useRef<maplibregl.Popup | null>(null);
  const [ready, setReady] = React.useState(false);
  const pointsRef = React.useRef(points);
  pointsRef.current = points;
  const onSelectRef = React.useRef(onSelect);
  onSelectRef.current = onSelect;

  React.useEffect(() => {
    if (!box.current) return;
    const night = dark();
    const m = new maplibregl.Map({
      container: box.current,
      attributionControl: false,
      center,
      zoom: 1.4,
      minZoom: 0.6,
      maxZoom: 9,
      style: {
        version: 8,
        projection: { type: "globe" },
        sky: { "atmosphere-blend": ["interpolate", ["linear"], ["zoom"], 0, 1, 5, 1, 7, 0] },
        sources: {
          land: { type: "geojson", data: land as unknown as GeoJSON.FeatureCollection },
          areas: { type: "geojson", data: areasData([]) },
          arcs: { type: "geojson", data: arcsData([]) },
          points: { type: "geojson", data: pointsData([], null) },
        },
        layers: [
          { id: "ocean", type: "background", paint: { "background-color": night ? "#0b1d33" : "#cfe3f3" } },
          { id: "land", type: "fill", source: "land", paint: { "fill-color": night ? "#2b3a4a" : "#eef0e6" } },
          { id: "coast", type: "line", source: "land", paint: { "line-color": night ? "#4b5f73" : "#9fb3c2", "line-width": 0.6 } },
          { id: "areas", type: "fill", source: "areas", paint: { "fill-color": ["get", "color"], "fill-opacity": ["get", "opacity"] } },
          {
            id: "arcs",
            type: "line",
            source: "arcs",
            layout: { "line-cap": "round" },
            paint: { "line-color": ["get", "color"], "line-width": 2.5, "line-dasharray": [2, 1.5], "line-opacity": 0.9 },
          },
          {
            id: "points",
            type: "circle",
            source: "points",
            paint: {
              "circle-color": ["get", "color"],
              "circle-radius": ["case", ["==", ["get", "selected"], 1], ["+", ["get", "size"], 3], ["get", "size"]],
              "circle-stroke-color": night ? "#ffffff" : "#1f2937",
              "circle-stroke-width": ["case", ["==", ["get", "selected"], 1], 2.5, 0.8],
              "circle-opacity": 0.92,
            },
          },
        ],
      },
    });
    m.addControl(new maplibregl.NavigationControl({ showCompass: false }), "top-right");
    m.on("load", () => setReady(true));
    m.on("click", "points", (e) => {
      const id = e.features?.[0]?.properties?.id as string | undefined;
      if (id) onSelectRef.current?.(id);
    });
    m.on("click", (e) => {
      if (m.queryRenderedFeatures(e.point, { layers: ["points"] }).length === 0) onSelectRef.current?.(null);
    });
    m.on("mouseenter", "points", () => (m.getCanvas().style.cursor = "pointer"));
    m.on("mouseleave", "points", () => (m.getCanvas().style.cursor = ""));
    map.current = m;
    return () => {
      popup.current?.remove();
      m.remove();
      map.current = null;
      setReady(false);
    };
    // The map is made once; the data effects below keep it up to date.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Slow spin until the person touches the globe.
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready || !autoRotate) return;
    let stop = false;
    let frame = 0;
    const halt = () => (stop = true);
    m.on("mousedown", halt);
    m.on("touchstart", halt);
    m.on("wheel", halt);
    const step = () => {
      if (stop) return;
      const c = m.getCenter();
      m.setCenter([c.lng + 0.04, c.lat]);
      frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
    return () => {
      stop = true;
      cancelAnimationFrame(frame);
      m.off("mousedown", halt);
      m.off("touchstart", halt);
      m.off("wheel", halt);
    };
  }, [ready, autoRotate]);

  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready) return;
    (m.getSource("points") as maplibregl.GeoJSONSource).setData(pointsData(points, selectedId));
  }, [ready, points, selectedId]);
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready) return;
    (m.getSource("arcs") as maplibregl.GeoJSONSource).setData(arcsData(arcs));
  }, [ready, arcs]);
  React.useEffect(() => {
    const m = map.current;
    if (!m || !ready) return;
    (m.getSource("areas") as maplibregl.GeoJSONSource).setData(areasData(areas));
  }, [ready, areas]);

  // The selected point: fly to it and show its card.
  React.useEffect(() => {
    const m = map.current;
    popup.current?.remove();
    popup.current = null;
    if (!m || !ready || !selectedId) return;
    const p = pointsRef.current.find((x) => x.id === selectedId);
    if (!p) return;
    m.flyTo({ center: [p.lon, p.lat], zoom: Math.max(m.getZoom(), 3), speed: 0.9 });
    const el = document.createElement("div");
    el.className = "text-xs text-gray-900";
    const title = document.createElement("div");
    title.className = "font-semibold";
    title.textContent = p.label;
    el.appendChild(title);
    if (p.detail) {
      const d = document.createElement("div");
      d.textContent = p.detail;
      el.appendChild(d);
    }
    popup.current = new maplibregl.Popup({ closeButton: false, offset: 10, maxWidth: "280px" }).setLngLat([p.lon, p.lat]).setDOMContent(el).addTo(m);
  }, [ready, selectedId]);

  return <div ref={box} className="no-print w-full overflow-hidden rounded-lg border" style={{ height }} />;
}
