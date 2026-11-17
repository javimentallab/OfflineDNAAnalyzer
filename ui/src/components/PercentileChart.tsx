// Where you fall in a reference population: its distribution as a curve, the part below
// you shaded, and a line at your score (Apache ECharts, drawn as SVG so it prints sharply).
import * as React from "react";
import * as echarts from "echarts/core";
import { LineChart } from "echarts/charts";
import { GridComponent, MarkLineComponent } from "echarts/components";
import { SVGRenderer } from "echarts/renderers";

echarts.use([LineChart, GridComponent, MarkLineComponent, SVGRenderer]);

function colours() {
  const dark = window.matchMedia?.("(prefers-color-scheme: dark)").matches;
  return dark
    ? { line: "#5eead4", you: "#fde047", text: "#9ca3af", axis: "#4b5563" }
    : { line: "#0f766e", you: "#ca8a04", text: "#6b7280", axis: "#d1d5db" };
}

/** `density`: values at z = -4, -3.9 … 4. `z`: your score in standard deviations. */
export function PercentileChart({ density, z, label, axisLabel }: { density: number[]; z: number; label: string; axisLabel: string }) {
  const ref = React.useRef<HTMLDivElement>(null);
  React.useEffect(() => {
    if (!ref.current || density.length === 0) return;
    const c = colours();
    const chart = echarts.init(ref.current, undefined, { renderer: "svg" });
    const data = density.map((d, i) => [Math.round((-4 + i * 0.1) * 10) / 10, d]);
    const you = Math.max(-3.95, Math.min(3.95, z));
    // The curve up to your score, with its height at your score interpolated.
    const i = Math.floor((you + 4) * 10);
    const f = (you + 4) * 10 - i;
    const at = density[i] + (density[Math.min(i + 1, density.length - 1)] - density[i]) * f;
    const below = [...data.slice(0, i + 1), [you, at]];
    chart.setOption({
      animation: false,
      grid: { left: 8, right: 8, top: 24, bottom: 34 },
      xAxis: {
        type: "value",
        min: -4,
        max: 4,
        interval: 1,
        name: axisLabel,
        nameLocation: "middle",
        nameGap: 20,
        nameTextStyle: { color: c.text, fontSize: 10 },
        axisLabel: { color: c.text, fontSize: 10, formatter: (v: number) => (v > 0 ? `+${v}` : `${v}`).replace("-", "−") },
        axisLine: { lineStyle: { color: c.axis } },
        axisTick: { show: false },
        splitLine: { show: false },
      },
      yAxis: { type: "value", show: false, min: 0 },
      series: [
        {
          type: "line",
          data,
          smooth: true,
          showSymbol: false,
          silent: true,
          lineStyle: { color: c.line, width: 1.5 },
          areaStyle: { color: c.line, opacity: 0.07 },
          markLine: {
            symbol: "none",
            silent: true,
            label: { formatter: label, color: c.you, fontSize: 11, position: "end" },
            lineStyle: { color: c.you, width: 2, type: "solid" },
            data: [{ xAxis: you }],
          },
        },
        { type: "line", data: below, smooth: true, showSymbol: false, silent: true, lineStyle: { width: 0 }, areaStyle: { color: c.line, opacity: 0.25 } },
      ],
    });
    const ro = new ResizeObserver(() => chart.resize());
    ro.observe(ref.current);
    return () => {
      ro.disconnect();
      chart.dispose();
    };
  }, [density, z, label, axisLabel]);
  if (density.length === 0) return null;
  return <div ref={ref} className="h-36 w-full" role="img" aria-label={label} />;
}
