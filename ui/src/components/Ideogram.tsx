// Chromosome ideogram: the autosomes as bars to scale (GRCh37) with stretches marked on
// them, coloured by reliability. Plain SVG: crisp on screen and in the printed report.
import { useTranslation } from "react-i18next";
import type { Reliability } from "@/lib/api";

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

const COLOR: Record<Reliability, string> = { good: "var(--good)", fair: "var(--fair)", poor: "var(--poor)" };

export function Ideogram({ marks, chromosomes = 22 }: { marks: IdeogramMark[]; chromosomes?: number }) {
  const { t } = useTranslation();
  const rowH = 16;
  const labelW = 28;
  const width = 1000;
  const barW = width - labelW - 8;
  const max = CHROM_LEN_37[0];
  const rows = Array.from({ length: chromosomes }, (_, i) => i + 1);
  const height = rows.length * rowH + 30;
  return (
    <figure className="space-y-2">
      <svg viewBox={`0 0 ${width} ${height}`} className="w-full" role="img" aria-label={t("extras.ideogram")}>
        {rows.map((c, i) => {
          const y = i * rowH + 4;
          const w = (CHROM_LEN_37[c - 1] / max) * barW;
          return (
            <g key={c}>
              <text x={labelW - 6} y={y + 9} textAnchor="end" fontSize="10" fill="currentColor" opacity={0.7}>
                {c === 23 ? "X" : c}
              </text>
              <rect x={labelW} y={y} width={w} height={10} rx={5} fill="currentColor" opacity={0.12} />
              {marks
                .filter((m) => m.chrom === c)
                .map((m, k) => {
                  const x = labelW + (m.start / max) * barW;
                  const mw = Math.max(1.5, ((m.end - m.start) / max) * barW);
                  return (
                    <rect key={k} x={x} y={m.inner ? y + 3 : y} width={mw} height={m.inner ? 4 : 10} fill={COLOR[m.reliability]} stroke={m.inner ? "currentColor" : undefined} strokeWidth={m.inner ? 0.6 : 0}>
                      <title>{m.title}</title>
                    </rect>
                  );
                })}
            </g>
          );
        })}
        <g transform={`translate(${labelW}, ${rows.length * rowH + 14})`} fontSize="10" fill="currentColor">
          {(["good", "fair", "poor"] as const).map((r, i) => (
            <g key={r} transform={`translate(${i * 120}, 0)`}>
              <rect width={12} height={8} y={-7} fill={COLOR[r]} />
              <text x={16} y={0}>
                {t(`reliability.${r}`)}
              </text>
            </g>
          ))}
        </g>
      </svg>
    </figure>
  );
}
