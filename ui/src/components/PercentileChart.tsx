// Where you fall in a reference population: its distribution as a curve, the part below
// you shaded, and a line at your score.
import * as React from "react";
import { EChart, type ChartTheme } from "@/components/EChart";

/** `density`: values at z = -4, -3.9 … 4. `z`: your score in standard deviations. */
export function PercentileChart({ density, z, label, axisLabel }: { density: number[]; z: number; label: string; axisLabel: string }) {
  const build = React.useCallback(
    (c: ChartTheme) => {
      const data = density.map((d, i) => [Math.round((-4 + i * 0.1) * 10) / 10, d]);
      const you = Math.max(-3.95, Math.min(3.95, z));
      // The curve up to your score, with its height at your score interpolated.
      const i = Math.floor((you + 4) * 10);
      const f = (you + 4) * 10 - i;
      const at = density[i] + (density[Math.min(i + 1, density.length - 1)] - density[i]) * f;
      const below = [...data.slice(0, i + 1), [you, at]];
      return {
        grid: { left: 8, right: 8, top: 24, bottom: 34 },
        xAxis: {
          type: "value",
          min: -4,
          max: 4,
          interval: 1,
          name: axisLabel,
          nameLocation: "middle",
          nameGap: 20,
          nameTextStyle: { color: c.muted, fontSize: 10 },
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => (v > 0 ? `+${v}` : `${v}`).replace("-", "−") },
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
            lineStyle: { color: c.primary, width: 1.5 },
            areaStyle: { color: c.primary, opacity: 0.07 },
            markLine: {
              symbol: "none",
              silent: true,
              label: { formatter: label, color: c.you, fontSize: 11, position: "end" },
              lineStyle: { color: c.you, width: 2, type: "solid" },
              data: [{ xAxis: you }],
            },
          },
          { type: "line", data: below, smooth: true, showSymbol: false, silent: true, lineStyle: { width: 0 }, areaStyle: { color: c.primary, opacity: 0.25 } },
        ],
      };
    },
    [density, z, label, axisLabel],
  );
  if (density.length === 0) return null;
  // Whole on paper, also inside a card that may go on in the next page.
  return (
    <div className="print-whole">
      <EChart build={build} height={144} label={label} />
    </div>
  );
}
