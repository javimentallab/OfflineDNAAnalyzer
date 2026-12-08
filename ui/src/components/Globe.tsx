// The globe of the geographic sections (Ancestry, Ancient populations, Your traits in history,
// Haplogroups): a 3D Earth that can be dragged and zoomed, flies to what is selected and shows a
// small card for each point. It works without any network: the Earth image and the borders are
// inside the program.
//
// On screen: the Earth drawn by the graphics card with the points on top (globe/GlobeLive.tsx,
// loaded only when a globe is shown).
// When printing or saving as PDF: a flat map of the whole world in SVG, light colours, with
// every point and its name (a live 3D view inside the hidden report would have no size).
//
// Points: `size` is the radius of the dot in pixels (6 by default). Arcs and `center` use
// [lon, lat]. `selectedId` may name a point, an area, an arc or a country of the choropleth
// (`country:<ISO code>`).
import * as React from "react";
import { usePrinting } from "@/components/Section";
import { GlobePrint } from "@/components/globe/GlobePrint";

export interface GlobePoint {
  id: string;
  lat: number;
  lon: number;
  label: string;
  detail?: string;
  color?: string;
  size?: number;
  /** Drawn as a ring in its colour, without fill: weak evidence (e.g. a single person). */
  hollow?: boolean;
}
export interface GlobeArea {
  id: string;
  geojson: GeoJSON.Feature | GeoJSON.FeatureCollection;
  color: string;
  opacity?: number;
  label?: string;
}
export interface GlobeArc {
  id: string;
  from: [number, number];
  to: [number, number];
  color?: string;
  label?: string;
} // [lon, lat]
/// Countries filled by a value (a choropleth map), below the borders, the points and the lines.
/// Countries are named by their ISO 3166-1 alpha-2 code; a click selects `country:<code>`.
export interface GlobeChoropleth {
  /** Value of each country with data; the rest have no data. */
  values: Record<string, number>;
  /** Fill of a country with data, from its value; null leaves it unfilled. */
  color: (value: number) => string | null;
  /** Fill of the countries without data (default: none). */
  noData?: string;
  /** Fill of the countries without data on paper (default: none). */
  noDataPrint?: string;
  /** Name of a country, for the hover label and its card. */
  label?: (iso: string) => string;
  /** Text of its card. */
  detail?: (iso: string) => string | undefined;
}
export interface GlobeProps {
  points?: GlobePoint[];
  areas?: GlobeArea[];
  arcs?: GlobeArc[];
  /** Optional: countries filled by a value. Other pages leave it out and nothing changes. */
  choropleth?: GlobeChoropleth;
  selectedId?: string | null;
  onSelect?: (id: string | null) => void;
  height?: number;
  center?: [number, number];
}

const GlobeLive = React.lazy(() => import("@/components/globe/GlobeLive"));

export function Globe(props: GlobeProps): React.JSX.Element {
  const printing = usePrinting();
  const height = props.height ?? 420;
  if (printing) return <GlobePrint {...props} />;
  return (
    <>
      <div className="no-print">
        <React.Suspense fallback={<div className="w-full animate-pulse rounded-lg border bg-muted" style={{ height }} />}>
          <GlobeLive {...props} />
        </React.Suspense>
      </div>
      {/* Also inside a report printed while the page shows the live globe. */}
      <div className="print-only">
        <GlobePrint {...props} />
      </div>
    </>
  );
}
