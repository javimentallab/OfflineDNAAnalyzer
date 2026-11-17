// The interactive globe (MapLibre GL with the globe projection). Everything it shows is
// inside the program: the Earth image is cut into tiles here (earthTiles.ts), the coasts and
// borders are Natural Earth lines bundled with the code, and nothing uses text drawn by the
// map (that would need font files): names are shown in small cards on top of it.
import * as React from "react";
import maplibregl from "maplibre-gl/dist/maplibre-gl-csp.js";
import workerUrl from "maplibre-gl/dist/maplibre-gl-csp-worker.js?url";
import "maplibre-gl/dist/maplibre-gl.css";
import lines from "@/assets/globe/lines.json";
import type { GlobeProps } from "@/components/Globe";
import { EARTH_MAX_ZOOM, EARTH_PROTOCOL, earthProtocol } from "./earthTiles";
import { features, findSelected, greatCircle } from "./geo";

maplibregl.setWorkerUrl(workerUrl);
let protocolAdded = false;

type Map = maplibregl.Map;
const EMPTY: GeoJSON.FeatureCollection = { type: "FeatureCollection", features: [] };

function multiLine(flat: number[][]): GeoJSON.FeatureCollection {
  const coordinates = flat.map((l) => {
    const out: [number, number][] = [];
    for (let i = 0; i + 1 < l.length; i += 2) out.push([l[i], l[i + 1]]);
    return out;
  });
  return { type: "FeatureCollection", features: [{ type: "Feature", properties: {}, geometry: { type: "MultiLineString", coordinates } }] };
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

/// Colours that are not the data's own.
function palette(dark: boolean) {
  return dark
    ? {
        bg: `${STARS}, radial-gradient(ellipse at 50% 50%, #10263c 0%, #07111d 55%, #02050a 100%)`,
        glow: "0 0 28px 6px rgba(90, 170, 255, 0.45), 0 0 90px 30px rgba(40, 110, 220, 0.22)",
        ocean: "#0a1f33",
        coast: "rgba(190, 225, 255, 0.28)",
        border: "rgba(230, 240, 255, 0.42)",
        point: "#fde047",
        stroke: "#0b1622",
        halo: "rgba(253, 224, 71, 0.35)",
        arc: "#fde047",
        raster: { "raster-brightness-max": 0.82, "raster-saturation": -0.05, "raster-contrast": 0.08 },
        sky: { "sky-color": "#0b2a4a", "horizon-color": "#3d7fbf", "fog-color": "#1c4f80", "sky-horizon-blend": 0.6, "horizon-fog-blend": 0.6, "fog-ground-blend": 0.6 },
      }
    : {
        bg: "radial-gradient(ellipse at 50% 50%, #ffffff 0%, #eaf3f6 55%, #d3e3ea 100%)",
        glow: "0 0 24px 5px rgba(110, 175, 235, 0.55), 0 0 70px 22px rgba(120, 180, 230, 0.3)",
        ocean: "#1d4a73",
        coast: "rgba(255, 255, 255, 0.35)",
        border: "rgba(255, 255, 255, 0.55)",
        point: "#ca8a04",
        stroke: "#ffffff",
        halo: "rgba(202, 138, 4, 0.35)",
        arc: "#f59e0b",
        raster: { "raster-brightness-max": 1, "raster-saturation": 0.05, "raster-contrast": 0.04 },
        sky: { "sky-color": "#bfe3ff", "horizon-color": "#ffffff", "fog-color": "#d8ecff", "sky-horizon-blend": 0.5, "horizon-fog-blend": 0.5, "fog-ground-blend": 0.5 },
      };
}

function pointsData(p: GlobeProps, fallback: string): GeoJSON.FeatureCollection {
  return {
    type: "FeatureCollection",
    features: (p.points ?? []).map((x) => ({
      type: "Feature",
      id: undefined,
      properties: { id: x.id, color: x.color ?? fallback, size: x.size ?? 6 },
      geometry: { type: "Point", coordinates: [x.lon, x.lat] },
    })),
  };
}

function areasData(p: GlobeProps): GeoJSON.FeatureCollection {
  return {
    type: "FeatureCollection",
    features: (p.areas ?? []).flatMap((a) =>
      features(a.geojson).map((f) => ({ ...f, properties: { ...(f.properties ?? {}), id: a.id, color: a.color, opacity: a.opacity ?? 0.35 } })),
    ),
  };
}

function arcsData(p: GlobeProps, fallback: string): GeoJSON.FeatureCollection {
  return {
    type: "FeatureCollection",
    features: (p.arcs ?? []).map((a) => ({
      type: "Feature",
      properties: { id: a.id, color: a.color ?? fallback },
      geometry: { type: "LineString", coordinates: greatCircle(a.from, a.to) },
    })),
  };
}

/// On screen the globe looks this much smaller than its radius (the camera sees it in
/// perspective); measured on MapLibre 5.24 at the zooms where the whole globe is in view.
const PERSPECTIVE = 0.895;

/// Radius of the globe on screen, in pixels, at zoom `z` (estimate, before the map exists).
function globeRadius(z: number): number {
  return ((512 * 2 ** z) / (2 * Math.PI)) * PERSPECTIVE;
}

/// Radius of the globe's outline on screen, measured: the farthest from the middle of the
/// map that points going east from the centre reach (past the horizon they come back in).
function limbRadius(map: maplibregl.Map): number {
  const c = map.getCenter();
  const p1 = (c.lat * Math.PI) / 180;
  const mid = map.project(c);
  let best = 0;
  for (let deg = 40; deg <= 100; deg += 0.5) {
    const d = (deg * Math.PI) / 180;
    const lat = Math.asin(Math.sin(p1) * Math.cos(d));
    const lon = c.lng + (Math.atan2(Math.sin(d) * Math.cos(p1), Math.cos(d) - Math.sin(p1) * Math.sin(lat)) * 180) / Math.PI;
    const q = map.project([lon, (lat * 180) / Math.PI]);
    best = Math.max(best, Math.hypot(q.x - mid.x, q.y - mid.y));
  }
  return best;
}

/// Zoom at which the whole globe fills about 86 % of the box's height.
function fitZoom(h: number): number {
  return Math.max(0, Math.log2((0.43 * h * 2 * Math.PI) / (512 * PERSPECTIVE)));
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

function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c] as string);
}

function card(label?: string, detail?: string): string {
  return `<div class="globe-card"><div class="globe-card-title">${escapeHtml(label ?? "")}</div>${
    detail ? `<div class="globe-card-detail">${escapeHtml(detail)}</div>` : ""
  }</div>`;
}

export default function GlobeLive(props: GlobeProps) {
  const { height = 420, autoRotate = true, center, selectedId } = props;
  const box = React.useRef<HTMLDivElement>(null);
  const mapRef = React.useRef<Map | null>(null);
  const [ready, setReady] = React.useState(false);
  // Radius of the globe on screen, for the glow of the atmosphere.
  const [radius, setRadius] = React.useState(() => globeRadius(fitZoom(height)));
  const dark = useDark();
  const colours = palette(dark);
  const latest = React.useRef(props);
  latest.current = props;
  const spinning = React.useRef(false);
  const hover = React.useRef<maplibregl.Popup | null>(null);
  const chosen = React.useRef<maplibregl.Popup | null>(null);

  // Build the map once.
  React.useEffect(() => {
    if (!box.current) return;
    if (!protocolAdded) {
      maplibregl.addProtocol(EARTH_PROTOCOL, earthProtocol);
      protocolAdded = true;
    }
    const c = palette(window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? false);
    const h = box.current.clientHeight || height;
    const map = new maplibregl.Map({
      container: box.current,
      center: center ?? [10, 30],
      zoom: fitZoom(h),
      minZoom: 0,
      maxZoom: 7,
      renderWorldCopies: false,
      attributionControl: false,
      dragRotate: false,
      touchPitch: false,
      pitchWithRotate: false,
      // Lets the printed page and screenshots read the picture.
      canvasContextAttributes: { preserveDrawingBuffer: true, antialias: true },
      style: {
        version: 8,
        projection: { type: "globe" },
        sky: { ...c.sky, "atmosphere-blend": ["interpolate", ["linear"], ["zoom"], 0, 1, 5, 1, 7, 0] },
        sources: {
          earth: {
            type: "raster",
            tiles: [`${EARTH_PROTOCOL}://{z}/{x}/{y}`],
            tileSize: 256,
            maxzoom: EARTH_MAX_ZOOM,
            attribution: "NASA Blue Marble · Natural Earth",
          },
          coast: { type: "geojson", data: multiLine(lines.coast) },
          borders: { type: "geojson", data: multiLine(lines.borders) },
          areas: { type: "geojson", data: EMPTY },
          arcs: { type: "geojson", data: EMPTY },
          points: { type: "geojson", data: EMPTY },
        },
        layers: [
          { id: "ocean", type: "background", paint: { "background-color": c.ocean } },
          { id: "earth", type: "raster", source: "earth", paint: { ...c.raster, "raster-fade-duration": 200 } },
          { id: "coast", type: "line", source: "coast", paint: { "line-color": c.coast, "line-width": ["interpolate", ["linear"], ["zoom"], 0, 0.4, 6, 1.2] } },
          {
            id: "borders",
            type: "line",
            source: "borders",
            paint: { "line-color": c.border, "line-width": ["interpolate", ["linear"], ["zoom"], 0, 0.35, 6, 1.1], "line-dasharray": [3, 2] },
          },
          { id: "areas-fill", type: "fill", source: "areas", paint: { "fill-color": ["get", "color"], "fill-opacity": ["get", "opacity"] } },
          { id: "areas-line", type: "line", source: "areas", paint: { "line-color": ["get", "color"], "line-width": 1.2, "line-opacity": 0.9 } },
          {
            id: "arcs",
            type: "line",
            source: "arcs",
            layout: { "line-cap": "round", "line-join": "round" },
            paint: { "line-color": ["get", "color"], "line-width": 2.2, "line-opacity": 0.9 },
          },
          {
            id: "points-halo",
            type: "circle",
            source: "points",
            filter: ["==", ["get", "id"], ""],
            paint: {
              "circle-color": c.halo,
              "circle-radius": ["+", ["get", "size"], 9],
              "circle-blur": 0.4,
              "circle-pitch-alignment": "map",
            },
          },
          {
            id: "points",
            type: "circle",
            source: "points",
            paint: {
              "circle-color": ["get", "color"],
              "circle-radius": ["get", "size"],
              "circle-stroke-color": c.stroke,
              "circle-stroke-width": 1.4,
              "circle-opacity": 0.95,
              "circle-pitch-alignment": "map",
            },
          },
        ],
      },
    });
    mapRef.current = map;
    map.addControl(new maplibregl.NavigationControl({ showCompass: false }), "top-right");
    map.addControl(new maplibregl.AttributionControl({ compact: true }), "bottom-right");

    // Slow turn until the person touches the globe.
    const reduced = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    spinning.current = autoRotate && !reduced;
    const spin = () => {
      if (!spinning.current || !mapRef.current) return;
      if (map.getZoom() > 3) return;
      const ctr = map.getCenter();
      map.easeTo({ center: [ctr.lng - 4, ctr.lat], duration: 1000, easing: (t) => t, essential: false });
    };
    const stop = () => {
      spinning.current = false;
      map.stop();
    };
    map.on("mousedown", stop);
    map.on("touchstart", stop);
    map.on("wheel", stop);
    map.on("dragstart", stop);
    map.on("moveend", spin);

    const pickable = ["points", "areas-fill", "arcs"];
    map.on("mousemove", (e) => {
      const f = map.queryRenderedFeatures(e.point, { layers: pickable })[0];
      map.getCanvas().style.cursor = f ? "pointer" : "";
      const id = f?.properties?.id as string | undefined;
      if (!id || id === latest.current.selectedId) {
        hover.current?.remove();
        hover.current = null;
        return;
      }
      const s = findSelected(latest.current, id);
      if (!s) return;
      hover.current ??= new maplibregl.Popup({ closeButton: false, closeOnClick: false, offset: 12, className: "globe-popup" });
      hover.current.setLngLat(s.kind === "point" ? s.center : e.lngLat).setHTML(card(s.label)).addTo(map);
    });
    map.getCanvas().addEventListener("mouseleave", () => {
      hover.current?.remove();
      hover.current = null;
    });
    map.on("click", (e) => {
      const f = map.queryRenderedFeatures(e.point, { layers: pickable })[0];
      latest.current.onSelect?.((f?.properties?.id as string | undefined) ?? null);
    });
    map.on("load", () => {
      setReady(true);
      spin();
    });
    const measure = () => setRadius(limbRadius(map));
    map.on("zoom", measure);
    map.on("resize", measure);
    map.on("load", measure);
    const ro = new ResizeObserver(() => map.resize());
    ro.observe(box.current);
    return () => {
      ro.disconnect();
      hover.current?.remove();
      chosen.current?.remove();
      map.remove();
      mapRef.current = null;
    };
    // The map is built once; later changes go through the effects below.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Data.
  React.useEffect(() => {
    const map = mapRef.current;
    if (!map || !ready) return;
    (map.getSource("points") as maplibregl.GeoJSONSource).setData(pointsData(props, colours.point));
    (map.getSource("areas") as maplibregl.GeoJSONSource).setData(areasData(props));
    (map.getSource("arcs") as maplibregl.GeoJSONSource).setData(arcsData(props, colours.arc));
  }, [ready, props.points, props.areas, props.arcs, colours.point, colours.arc]);

  // Light or dark.
  React.useEffect(() => {
    const map = mapRef.current;
    if (!map || !ready) return;
    map.setPaintProperty("ocean", "background-color", colours.ocean);
    for (const [k, v] of Object.entries(colours.raster)) map.setPaintProperty("earth", k, v);
    map.setPaintProperty("coast", "line-color", colours.coast);
    map.setPaintProperty("borders", "line-color", colours.border);
    map.setPaintProperty("points-halo", "circle-color", colours.halo);
    map.setPaintProperty("points", "circle-stroke-color", colours.stroke);
    map.setSky({ ...colours.sky, "atmosphere-blend": ["interpolate", ["linear"], ["zoom"], 0, 1, 5, 1, 7, 0] });
  }, [ready, dark]);

  // The selected point: halo, its card and a smooth flight to it.
  React.useEffect(() => {
    const map = mapRef.current;
    if (!map || !ready) return;
    map.setFilter("points-halo", ["==", ["get", "id"], selectedId ?? ""]);
    chosen.current?.remove();
    chosen.current = null;
    const s = findSelected(latest.current, selectedId);
    if (!s) return;
    spinning.current = false;
    hover.current?.remove();
    hover.current = null;
    chosen.current = new maplibregl.Popup({ closeButton: true, closeOnClick: false, offset: 14, className: "globe-popup", maxWidth: "280px", focusAfterOpen: false })
      .setLngLat(s.center)
      .setHTML(card(s.label, s.detail))
      .addTo(map);
    chosen.current.on("close", () => {
      if (latest.current.selectedId === selectedId) latest.current.onSelect?.(null);
    });
    map.flyTo({ center: s.center, zoom: Math.max(map.getZoom(), 2.6), duration: 1800, curve: 1.3, essential: true });
  }, [ready, selectedId]);

  // A new centre asked for by the page.
  React.useEffect(() => {
    const map = mapRef.current;
    if (!map || !ready || !center) return;
    map.flyTo({ center, duration: 1400 });
  }, [ready, center?.[0], center?.[1]]);

  // The glow of the atmosphere around the globe (behind the map, which is see-through there).
  const r = radius;
  return (
    <div className="globe relative w-full overflow-hidden rounded-lg border" style={{ height, background: colours.bg }} data-globe-ready={ready ? "1" : "0"}>
      {r < 0.55 * height && (
        <div
          aria-hidden
          className="pointer-events-none absolute rounded-full"
          style={{ left: "50%", top: "50%", width: 2 * r, height: 2 * r, marginLeft: -r, marginTop: -r, boxShadow: colours.glow }}
        />
      )}
      {/* Inline position: MapLibre's own style makes its container `relative`. */}
      <div ref={box} style={{ position: "absolute", inset: 0 }} />
    </div>
  );
}
