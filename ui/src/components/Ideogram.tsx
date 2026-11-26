// Chromosome ideogram: the autosomes as bars to scale (GRCh37) with stretches marked on
// them, coloured by reliability.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { Reliability } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";

/// Length of each chromosome on GRCh37 (1-22, X).
export const CHROM_LEN_37 = [
  249250621, 243199373, 198022430, 191154276, 180915260, 171115067, 159138663, 146364022, 141213431, 135534747, 135006516, 133851895,
  115169878, 107349540, 102531392, 90354753, 81195210, 78077248, 59128983, 63025520, 48129895, 51304566, 155270560,
];

export interface IdeogramMark {
  chrom: number;
  start: number;
  end: number;
  reliability: Reliability;
  /// Drawn thinner and darker on top (both copies shared, in kinship).
  inner?: boolean;
  title: string;
}


type Api = { value: (i: number) => number; coord: (v: number[]) => number[]; size: (v: number[]) => number[] };

export function Ideogram({ marks, chromosomes = 22 }: { marks: IdeogramMark[]; chromosomes?: number }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const rows = Array.from({ length: chromosomes }, (_, i) => (i === 22 ? "X" : String(i + 1)));
  const build = React.useCallback(
    (c: ChartTheme) => {
      const mb = new Intl.NumberFormat(lng, { maximumFractionDigits: 2 });
      const barH = (api: Api) => Math.min(10, api.size([0, 1])[1] * 0.65);
      const levels = RELIABILITY_LEVELS.map((r) => ({ r, list: marks.filter((m) => m.reliability === r && m.chrom <= chromosomes) }));
      return {
        grid: { left: 28, right: 12, top: 4, bottom: 48 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        legend: {
          bottom: 0,
          left: 20,
          itemWidth: 12,
          itemHeight: 8,
          selectedMode: false,
          textStyle: { color: c.text, fontSize: 11 },
          data: RELIABILITY_LEVELS.map((r) => t(`reliability.${r}`)),
        },
        xAxis: {
          type: "value",
          min: 0,
          max: CHROM_LEN_37[0],
          interval: 50e6,
          axisLabel: { color: c.muted, fontSize: 10, showMaxLabel: false, formatter: (v: number) => `${mb.format(v / 1e6)} Mb` },
          axisLine: { show: false },
          axisTick: { show: false },
          splitLine: { show: false },
        },
        yAxis: {
          type: "category",
          data: rows,
          inverse: true,
          axisLabel: { color: c.muted, fontSize: 10 },
          axisLine: { show: false },
          axisTick: { show: false },
        },
        series: [
          {
            type: "custom",
            silent: true,
            data: rows.map((_, i) => [CHROM_LEN_37[i], i]),
            encode: { x: 0, y: 1 },
            renderItem: (_: unknown, api: Api) => {
              const y = api.value(1);
              const a = api.coord([0, y]);
              const b = api.coord([api.value(0), y]);
              const h = barH(api);
              return { type: "rect", shape: { x: a[0], y: a[1] - h / 2, width: b[0] - a[0], height: h, r: h / 2 }, style: { fill: c.track } };
            },
          },
          ...levels.map(({ r, list }) => ({
            type: "custom",
            name: t(`reliability.${r}`),
            itemStyle: { color: c[r] },
            data: list.map((m) => [m.start, m.end, m.chrom - 1, m.inner ? 1 : 0]),
            encode: { x: [0, 1], y: 2 },
            renderItem: (_: unknown, api: Api) => {
              const y = api.value(2);
              const a = api.coord([api.value(0), y]);
              const b = api.coord([api.value(1), y]);
              const inner = api.value(3) === 1;
              const h = barH(api) * (inner ? 0.4 : 1);
              return {
                type: "rect",
                shape: { x: a[0], y: a[1] - h / 2, width: Math.max(1.5, b[0] - a[0]), height: h },
                style: inner ? { fill: c[r], stroke: c.text, lineWidth: 0.6 } : { fill: c[r] },
              };
            },
            tooltip: {
              formatter: (p: { dataIndex: number }) => {
                const m = list[p.dataIndex];
                const where = `${m.chrom === 23 ? "X" : m.chrom}: ${mb.format(m.start / 1e6)}–${mb.format(m.end / 1e6)} Mb`;
                return m.title ? tooltipHtml(m.title, [[t("chart.position"), where]]) : tooltipHtml(where);
              },
            },
          })),
        ],
      };
    },
    [marks, chromosomes, lng, t],
  );
  return (
    <figure className="space-y-2">
      <EChart build={build} height={rows.length * 16 + 56} label={t("extras.ideogram")} />
    </figure>
  );
}
