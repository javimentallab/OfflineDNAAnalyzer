// Every chart of the program goes through here (Apache ECharts, modular import, SVG renderer).
// On screen: a live chart that follows the light/dark theme, resizes with its box and has
// tooltips. When printing or saving as PDF: a static SVG drawn in the light colours, which
// scales to the page (a live chart inside the hidden report would have no size).
import * as React from "react";
import * as echarts from "echarts/core";
import { BarChart, BoxplotChart, CustomChart, LineChart } from "echarts/charts";
import { GridComponent, LegendComponent, MarkLineComponent, TooltipComponent } from "echarts/components";
import { SVGRenderer } from "echarts/renderers";
import { usePrinting } from "@/components/Section";
import { cn } from "@/lib/utils";

echarts.use([BarChart, BoxplotChart, CustomChart, LineChart, GridComponent, LegendComponent, MarkLineComponent, TooltipComponent, SVGRenderer]);

export type ChartOption = echarts.EChartsCoreOption;

/// The theme colours (from index.css), as rgb() strings ECharts understands.
export interface ChartTheme {
  text: string;
  muted: string;
  axis: string;
  /// Background of an empty bar or chromosome.
  track: string;
  primary: string;
  /// Your value.
  you: string;
  good: string;
  fair: string;
  poor: string;
  tooltip: { backgroundColor: string; borderColor: string; textStyle: { color: string; fontSize: number }; extraCssText: string };
  print: boolean;
}

let probe: CanvasRenderingContext2D | null = null;
/// Any CSS colour (oklch included) as rgb(): painted on a 1×1 canvas and read back.
function rgb(colour: string): string {
  probe ??= document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!probe) return colour;
  probe.clearRect(0, 0, 1, 1);
  probe.fillStyle = "#000";
  probe.fillStyle = colour;
  probe.fillRect(0, 0, 1, 1);
  const [r, g, b] = probe.getImageData(0, 0, 1, 1).data;
  return `rgb(${r}, ${g}, ${b})`;
}

function cssVar(name: string): string {
  return rgb(getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim() || "#888");
}

const dark = () => !!window.matchMedia?.("(prefers-color-scheme: dark)").matches;

function theme(print: boolean): ChartTheme {
  // The report is printed black on white whatever the screen theme: light values of index.css.
  const c = print
    ? {
        text: "rgb(0, 0, 0)",
        muted: "rgb(85, 85, 85)",
        axis: "rgb(204, 204, 204)",
        track: "rgb(232, 232, 232)",
        primary: rgb("oklch(0.5 0.09 190)"),
        you: "#ca8a04",
        good: rgb("oklch(0.62 0.15 150)"),
        fair: rgb("oklch(0.75 0.15 75)"),
        poor: rgb("oklch(0.6 0.2 27)"),
        bg: "#fff",
      }
    : {
        text: cssVar("foreground"),
        muted: cssVar("muted-foreground"),
        axis: cssVar("border"),
        track: cssVar("muted"),
        primary: cssVar("primary"),
        you: dark() ? "#fde047" : "#ca8a04",
        good: cssVar("good"),
        fair: cssVar("fair"),
        poor: cssVar("poor"),
        bg: cssVar("popover"),
      };
  return {
    ...c,
    tooltip: {
      backgroundColor: c.bg,
      borderColor: c.axis,
      textStyle: { color: c.text, fontSize: 12 },
      extraCssText: "box-shadow: 0 2px 8px rgba(0,0,0,.15); max-width: 22rem; white-space: normal;",
    },
    print,
  };
}

/// Redraw when the system switches between light and dark.
function useScheme(): boolean {
  const [isDark, setDark] = React.useState(dark);
  React.useEffect(() => {
    const m = window.matchMedia?.("(prefers-color-scheme: dark)");
    if (!m) return;
    const on = () => setDark(m.matches);
    m.addEventListener("change", on);
    return () => m.removeEventListener("change", on);
  }, []);
  return isDark;
}

/// Width the printed charts are drawn at (they then scale to the page).
const PRINT_WIDTH = 720;

/// The nearest box that scrolls vertically (the page's `main`), or null for the window.
function scrollParent(el: HTMLElement): HTMLElement | null {
  for (let p = el.parentElement; p; p = p.parentElement) {
    const o = getComputedStyle(p).overflowY;
    if ((o === "auto" || o === "scroll") && p.scrollHeight > p.clientHeight) return p;
  }
  return null;
}

/// True once the box is on screen or near it (and from then on). A page with a dozen charts,
/// one per card, made them all at once when it opened: most of its opening time.
function useNearScreen(ref: React.RefObject<HTMLDivElement | null>, enabled: boolean): boolean {
  const [near, setNear] = React.useState(false);
  React.useEffect(() => {
    const el = ref.current;
    if (!enabled || near || !el) return;
    if (typeof IntersectionObserver === "undefined") {
      setNear(true);
      return;
    }
    // A screen ahead, so that scrolling down finds the chart already drawn.
    const io = new IntersectionObserver((es) => es.some((e) => e.isIntersecting) && setNear(true), { root: scrollParent(el), rootMargin: "100% 0px" });
    io.observe(el);
    return () => io.disconnect();
  }, [ref, enabled, near]);
  return near;
}

/// `build` turns the theme into the ECharts option; `height` in pixels.
export function EChart({ build, height, label, className }: { build: (c: ChartTheme) => ChartOption; height: number; label: string; className?: string }) {
  const printing = usePrinting();
  const isDark = useScheme();
  const ref = React.useRef<HTMLDivElement>(null);
  const chart = React.useRef<echarts.ECharts | null>(null);
  // On screen the chart is made when its box comes near the screen; its box keeps its height
  // meanwhile, so nothing moves. On paper every chart is drawn (below).
  const near = useNearScreen(ref, !printing);

  const option = React.useMemo(() => (printing || !near ? null : { animation: false, ...build(theme(false)) }), [build, printing, near, isDark]);
  const optionRef = React.useRef(option);
  optionRef.current = option;
  const applied = React.useRef<ChartOption | null>(null);
  const svg = React.useMemo(() => {
    if (!printing) return "";
    const c = echarts.init(null, undefined, { renderer: "svg", ssr: true, width: PRINT_WIDTH, height });
    c.setOption({ animation: false, ...build(theme(true)) });
    const s = c.renderToSVGString({ useViewBox: true });
    c.dispose();
    return s;
  }, [build, printing, height]);

  React.useEffect(() => {
    const el = ref.current;
    if (printing || !near || !el) return;
    const c = echarts.init(el, undefined, { renderer: "svg" });
    chart.current = c;
    if (optionRef.current) c.setOption(optionRef.current, { notMerge: true });
    applied.current = optionRef.current;
    // Redrawn only when the box really changes size (the observer also calls once at the start,
    // with the size the chart was just drawn at).
    let size = `${el.clientWidth}x${el.clientHeight}`;
    const ro = new ResizeObserver(() => {
      const now = `${el.clientWidth}x${el.clientHeight}`;
      if (now === size) return;
      size = now;
      c.resize();
    });
    ro.observe(el);
    return () => {
      ro.disconnect();
      c.dispose();
      chart.current = null;
    };
  }, [printing, near]);

  React.useEffect(() => {
    // Not again the option the chart was just made with.
    if (option && chart.current && applied.current !== option) chart.current.setOption(option, { notMerge: true });
    applied.current = option;
  }, [option]);

  if (printing) {
    return <div className={cn("w-full [&>svg]:h-auto [&>svg]:w-full", className)} role="img" aria-label={label} dangerouslySetInnerHTML={{ __html: svg }} />;
  }
  return <div ref={ref} className={cn("w-full", className)} style={{ height }} role="img" aria-label={label} />;
}

/// A theme colour with transparency.
export function alpha(colour: string, a: number): string {
  const m = colour.match(/^rgb\((\d+), (\d+), (\d+)\)$/);
  return m ? `rgba(${m[1]}, ${m[2]}, ${m[3]}, ${a})` : colour;
}

/// Tooltip lines: a bold title and then `label: value` rows (texts escaped).
export function tooltipHtml(title: string, rows: [string, string][] = []): string {
  const esc = (s: string) => s.replace(/[&<>"]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[ch] as string);
  return [`<div style="font-weight:600;margin-bottom:2px">${esc(title)}</div>`, ...rows.map(([k, v]) => `<div>${esc(k)}: <b>${esc(v)}</b></div>`)].join("");
}
