// The rest of a long list in a printed report: the first results go as full cards, the next
// ones here in one short row each, and the farthest ones only as a count ("and N more, in the
// program"), so the report stays readable instead of becoming tens of thousands of pixels long.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { formatNumber } from "@/lib/utils";
import type { Level } from "@/lib/api";
import { levelKey, levelTabs, type LevelKey } from "@/components/ResultCard";

/// Results printed as full cards before the short rows.
export const PRINT_CARDS = 5;
/// Short rows printed after the cards; the rest are only counted.
export const PRINT_ROWS = 50;

/// One database in a printed report: its title, what it is (left out when null) and its parts.
export function printSection(title: string, intro: string | null, children: React.ReactNode) {
  return (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{title}</h2>
      {intro !== null && <p className="text-sm">{intro}</p>}
      {children}
    </section>
  );
}

/// One part of a database in a printed report (a reliability level…), with its count.
export function printSub(title: string, count: number, children: React.ReactNode) {
  return (
    <div className="space-y-2">
      <h3 className="text-base font-semibold">
        {title} ({count})
      </h3>
      {count === 0 ? <PrintEmpty /> : children}
    </div>
  );
}

/// A list by level in a printed report, as on screen (`LevelTabs`): one part per level, with
/// "Unrated" when some item has no level; one list without parts when none has a level.
export function PrintLevels({ levels, children }: { levels: Level[]; children: (rel: LevelKey) => React.ReactNode }) {
  const { t } = useTranslation();
  const tabs = levelTabs(levels);
  if (tabs.length === 0) return levels.length === 0 ? <PrintEmpty /> : <>{children("none")}</>;
  return (
    <>
      {tabs.map((rel) => (
        <React.Fragment key={rel}>{printSub(t(`reliability.${rel}`), levels.filter((l) => levelKey(l) === rel).length, children(rel))}</React.Fragment>
      ))}
    </>
  );
}

function PrintEmpty() {
  const { t } = useTranslation();
  return <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>;
}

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
          <tr className="border-b text-start">
            {headers.map((h, j) => (
              // The first column (genes, a name) as narrow as its longest word: it took half the page.
              <th key={h} className={j === 0 ? "w-px whitespace-nowrap py-0.5 pe-2 font-semibold" : "py-0.5 pe-2 font-semibold"}>
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {shown.map((r, i) => (
            <tr key={i} className="border-b border-border/50 align-top" style={{ breakInside: "avoid" }}>
              {r.map((c, j) => (
                <td key={j} className="py-0.5 pe-2">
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
