// The rest of a long list in a printed report: the first results go as full cards, the next
// ones here in one short row each, and the farthest ones only as a count ("and N more, in the
// program"), so the report stays readable instead of becoming tens of thousands of pixels long.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { formatNumber } from "@/lib/utils";

/// Results printed as full cards before the short rows.
export const PRINT_CARDS = 5;
/// Short rows printed after the cards; the rest are only counted.
export const PRINT_ROWS = 50;

/// `all`: every row, none only counted (the unreliable results of Health: one line each, but all).
export function PrintRows({ title, headers, rows, all = false }: { title?: string; headers: string[]; rows: React.ReactNode[][]; all?: boolean }) {
  const { t, i18n } = useTranslation();
  if (rows.length === 0) return null;
  const shown = all ? rows : rows.slice(0, PRINT_ROWS);
  const more = rows.length - shown.length;
  return (
    <div className="space-y-1">
      {title && <h4 className="text-sm font-semibold">{title}</h4>}
      <table className="w-full border-collapse text-[11px] leading-tight">
        <thead>
          <tr className="border-b text-left">
            {headers.map((h, j) => (
              // The first column (a gene, a name) as narrow as its text: it took half the page.
              <th key={h} className={j === 0 ? "w-px whitespace-nowrap py-0.5 pr-2 font-semibold" : "py-0.5 pr-2 font-semibold"}>
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {shown.map((r, i) => (
            <tr key={i} className="border-b border-border/50 align-top" style={{ breakInside: "avoid" }}>
              {r.map((c, j) => (
                <td key={j} className={j === 0 ? "whitespace-nowrap py-0.5 pr-2" : "py-0.5 pr-2"}>
                  {c}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      {more > 0 && <p className="text-xs text-muted-foreground">{t("analysis.print_more", { count: more, n: formatNumber(more, i18n.language) })}</p>}
    </div>
  );
}
