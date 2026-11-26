// Haplogroups, tab "1000 Genomes" (base kg_haplogroups): in which populations of today your
// mitochondrial and Y haplogroups appear, and how often, from the present-day people of
// 1000 Genomes. One row of sub-tabs, Fiable / Con dudas / Poco fiable, by how close each
// person's branch is to yours (provisional scale); a globe with the populations of the open
// level. Everything of this base lives in this file; Haplogroups.tsx only places it.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { BaseView, HaploReport, KgHaploItem, KgHaploLine, KgHaploReport, Reliability } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, InfoTip, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { AlsoIn, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Hl, PagedList, useLevelTab } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";
import { Globe, type GlobePoint } from "@/components/Globe";

export const KG_BASE = "kg_haplogroups";
export const KG_TAB = { tab: "kg", base: KG_BASE, label: "1000 Genomes" } as const;

const COLOR = { mt: "#be185d", y: "#1d4ed8" } as const;

/// The report of the base, or nothing (base not installed, or a report saved before it).
export function kgOf(r: HaploReport | null | undefined): KgHaploReport | null {
  return r?.kg && !r.kg.error ? r.kg : null;
}

function lineOf(kg: KgHaploReport, kind: "mt" | "y"): KgHaploLine {
  return kind === "mt" ? kg.mt : kg.y;
}

/// Does an item belong to a followed branch (`mt:H1`, `y:R-DF27`)?
function followsBranch(kg: KgHaploReport, i: KgHaploItem, followed: string): boolean {
  const k = followed.slice(0, followed.indexOf(":"));
  const b = followed.slice(followed.indexOf(":") + 1);
  if (k !== i.kind) return false;
  const line = lineOf(kg, i.kind);
  if (i.branches.some((x) => x.name === b)) return true;
  if (b === line.haplogroup) return i.level === "same";
  if (b === line.near) return i.level !== "major";
  return b === line.major;
}

/// The items shown with the search and the followed branch.
export function kgItems(r: HaploReport | null | undefined, followed: string | null, q: string, popName: (p: string) => string): KgHaploItem[] {
  const kg = kgOf(r);
  if (!kg) return [];
  return kg.items.filter(
    (i) =>
      (!followed || followsBranch(kg, i, followed)) &&
      (!q ||
        i.pop.toLowerCase().includes(q) ||
        popName(i.pop).toLowerCase().includes(q) ||
        i.branches.some((b) => b.name.toLowerCase().includes(q)) ||
        i.isogg.some((b) => b.name.toLowerCase().includes(q))),
  );
}

/// Whether the tab has something for a followed branch.
export function kgHas(r: HaploReport | null | undefined, followed: string): boolean {
  const kg = kgOf(r);
  return !!kg && kg.items.some((i) => followsBranch(kg, i, followed));
}

/// Installed after the last analysis: "Analyse" is highlighted.
export function kgNewBases(bases: BaseView[], r: HaploReport | null): BaseView[] {
  if (!r || r.kg) return [];
  return bases.filter((b) => b.source.id === KG_BASE && b.current);
}

function usePopName() {
  const { t } = useTranslation();
  return React.useCallback((p: string) => t(`ancestry.pop.${p}`, { defaultValue: p }), [t]);
}

/// The branch an item is measured against: yours, the near one or the main one.
function levelBranch(line: KgHaploLine, i: KgHaploItem): string {
  return i.level === "same" ? line.haplogroup : i.level === "near" ? line.near : line.major;
}

/// What the tab shows when the base is missing, or a line has no result.
function KgStatus({ kg }: { kg: KgHaploReport | null | undefined }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  if (kg?.error) return <p className="rounded-lg border border-dashed p-6 text-sm">{t("kg_hg.error", { detail: kg.error })}</p>;
  const b = bases.find((x) => x.source.id === KG_BASE);
  return (
    <div className="space-y-3">
      <p className="text-sm">{t("base_desc.kg_haplogroups")}</p>
      <p className="text-sm">{b?.current ? t("kg_hg.press_analyse") : t("health.tab_needs_base")}</p>
      {b && !b.current && <BaseCard b={b} compact />}
    </div>
  );
}

function lineNote(line: KgHaploLine, kind: "mt" | "y", t: (k: string, o?: Record<string, unknown>) => string): string | null {
  if (line.status === "ok") return null;
  if (line.status === "not_in_tree") return t("kg_hg.not_in_tree", { hg: line.haplogroup });
  if (kind === "y" && line.reason === "female") return t("kg_hg.y_female");
  return t(kind === "mt" ? "kg_hg.mt_unknown" : "kg_hg.y_unknown");
}

/// One sentence per line: how many people share it at each level.
function Summary({ kg }: { kg: KgHaploReport }) {
  const { t, i18n } = useTranslation();
  const n = (x: number) => formatNumber(x, i18n.language);
  return (
    <div className="space-y-1 text-sm">
      {(["mt", "y"] as const).map((kind) => {
        const line = lineOf(kg, kind);
        const note = lineNote(line, kind, t);
        if (note) return <p key={kind} className="text-muted-foreground">{note}</p>;
        return (
          <p key={kind}>
            {t(`kg_hg.summary_${kind}`, { hg: line.haplogroup, people: n(line.people), same: n(line.same), near: n(line.near_count), near_branch: line.near, major: n(line.major_count), major_branch: line.major || "—" })}
          </p>
        );
      })}
    </div>
  );
}

function pct(i: { carriers: number; total: number }, lng: string, n = i.carriers): string {
  return formatPercent(i.total ? n / i.total : 0, lng);
}

/// The populations of one level on the globe: mitochondria in pink, Y in blue.
function KgGlobe({ items }: { items: KgHaploItem[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const popName = usePopName();
  const [selected, setSelected] = React.useState<string | null>(null);
  const points: GlobePoint[] = React.useMemo(
    () =>
      items.map((i) => ({
        id: `${i.kind}-${i.pop}`,
        // Both lines of one population side by side.
        lat: i.lat,
        lon: i.lon + (i.kind === "mt" ? -0.9 : 0.9),
        label: `${popName(i.pop)} · ${t(i.kind === "mt" ? "kg_hg.short_mt" : "kg_hg.short_y")} · ${pct(i, lng)}`,
        detail: t(i.kind === "mt" ? "kg_hg.headline_mt" : "kg_hg.headline_y", { n: formatNumber(i.carriers, lng), total: formatNumber(i.total, lng), pct: pct(i, lng) }),
        color: COLOR[i.kind],
        size: 4 + 14 * Math.sqrt(i.total ? i.carriers / i.total : 0),
      })),
    [items, lng, t, popName],
  );
  if (items.length === 0) return null;
  return (
    <figure className="space-y-1">
      <Globe points={points} selectedId={selected} onSelect={setSelected} height={380} center={[20, 25]} />
      {/* The colours as a legend; what the dots are, on the «i» (in full on paper). */}
      <figcaption className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {(["mt", "y"] as const)
          .filter((k) => items.some((i) => i.kind === k))
          .map((k) => (
            <span key={k} className="inline-flex items-center gap-1">
              <span className="inline-block size-2.5 rounded-full" style={{ background: COLOR[k] }} />
              {t(k === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}
            </span>
          ))}
        <InfoTip text={t("kg_hg.globe_tip")} />
        <span className="print-only">{t("kg_hg.globe_caption")}</span>
      </figcaption>
    </figure>
  );
}

function KgCard({ i, kg }: { i: KgHaploItem; kg: KgHaploReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const popName = usePopName();
  const line = lineOf(kg, i.kind);
  const branch = levelBranch(line, i);
  const list = (xs: { name: string; count: number }[]) => xs.map((x) => `${x.name} (${formatNumber(x.count, lng)})`).join(" · ");
  const source = t(i.kind === "mt" ? "kg_hg.source_mt" : "kg_hg.source_y");
  return (
    <ResultCard
      title={`${popName(i.pop)} (${i.pop})`}
      badges={
        <>
          <ReliabilityBadge r={i.reliability} />
          <Badge variant="secondary">{t(i.kind === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}</Badge>
          <Badge variant="outline">{t(`pop.${i.super_pop.toLowerCase()}`, { defaultValue: i.super_pop })}</Badge>
        </>
      }
      subtitle={t(`kg_hg.sub_${i.level}`, { branch, hg: line.haplogroup })}
      headline={<Tip text={source}>{t(i.kind === "mt" ? "kg_hg.headline_mt" : "kg_hg.headline_y", { n: formatNumber(i.carriers, lng), total: formatNumber(i.total, lng), pct: pct(i, lng) })}</Tip>}
      rows={[]}
      details={
        <>
          {i.level !== "same" && <p className="text-xs">{t("kg_hg.cumulative", { n: formatNumber(i.cumulative, lng), pct: pct(i, lng, i.cumulative) })}</p>}
          {i.branches.length > 0 && (
            <p className="text-xs">
              <span className="text-muted-foreground">{t("kg_hg.their_branches")}:</span> <span className="font-mono">{list(i.branches)}</span>
            </p>
          )}
          {i.kind === "y" && i.isogg.length > 0 && (
            <p className="text-xs">
              <span className="text-muted-foreground">{t("kg_hg.isogg_names")}:</span> <span className="font-mono">{list(i.isogg)}</span>
            </p>
          )}
          {/* On screen, on hover over the headline. */}
          <p className="print-only text-xs text-muted-foreground">{source}</p>
          {branch && <AlsoIn genes={[`${i.kind}:${branch}`]} current={KG_TAB.tab} />}
        </>
      }
    />
  );
}

/// The content of the tab.
export function KgTab({ report, items, followed }: { report: HaploReport; items: KgHaploItem[]; followed: boolean }) {
  const { t } = useTranslation();
  const kg = kgOf(report);
  const of = (r: Reliability) => items.filter((i) => i.reliability === r);
  // The globe shows the level open: the first one with results to begin with.
  const [level, setLevel] = useLevelTab(RELIABILITY_LEVELS, (r) => of(r).length);
  if (!kg) return <KgStatus kg={report.kg} />;
  return (
    <div className="space-y-3">
      <Summary kg={kg} />
      <KgGlobe items={of(level)} />
      <Tabs value={level} onValueChange={setLevel}>
        <TabsList className="no-print">
          {RELIABILITY_LEVELS.map((r) => {
            const n = of(r).length;
            return (
              <TabsTrigger key={r} value={r} tip={t(`tip.rel.kg_hg.${r}`)}>
                <Hl on={followed && n > 0}>{t(`reliability.${r}`)}</Hl> <Count n={n} />
              </TabsTrigger>
            );
          })}
        </TabsList>
        {RELIABILITY_LEVELS.map((r) => (
          <TabsContent key={r} value={r} className="space-y-3">
            {of(r).length === 0 ? <Empty /> : <PagedList items={of(r)} render={(i) => <KgCard key={`${i.kind}-${i.pop}-${i.level}`} i={i} kg={kg} />} />}
          </TabsContent>
        ))}
      </Tabs>
    </div>
  );
}

/// The whole tab for printing: level by level, each with its globe as a flat map.
export function KgPrint({ report }: { report: HaploReport }) {
  const { t } = useTranslation();
  const kg = kgOf(report);
  return (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{KG_TAB.label}</h2>
      <p className="text-sm">{t("base_tab.kg_haplogroups")}</p>
      {!kg ? (
        <KgStatus kg={report.kg} />
      ) : (
        <>
          <Summary kg={kg} />
          {RELIABILITY_LEVELS.map((r) => {
            const list = kg.items.filter((i) => i.reliability === r);
            return (
              <div key={r} className="space-y-2">
                <h3 className="text-base font-semibold">
                  {t(`reliability.${r}`)} ({list.length})
                </h3>
                <p className="text-sm text-muted-foreground">{t(`kg_hg.level_${r}`)}</p>
                {list.length === 0 ? (
                  <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
                ) : (
                  <>
                    <KgGlobe items={list} />
                    {list.map((i) => (
                      <KgCard key={`${i.kind}-${i.pop}-${i.level}`} i={i} kg={kg} />
                    ))}
                  </>
                )}
              </div>
            );
          })}
          <p className="text-xs text-muted-foreground">{t("kg_hg.provisional")}</p>
        </>
      )}
    </section>
  );
}

/// Lines of "What your file can tell" about this base.
export function KgCoverage({ report }: { report: HaploReport }) {
  const { t, i18n } = useTranslation();
  const kg = kgOf(report);
  if (!kg) return null;
  const n = (x: number) => formatNumber(x, i18n.language);
  return (
    <>
      <p>{t("kg_hg.cov", { mt: n(kg.mt.people), y: n(kg.y.people) })}</p>
      {(kg.y.coarse > 0 || kg.y.unplaced > 0) && <p className="text-muted-foreground">{t("kg_hg.cov_y_placed", { coarse: n(kg.y.coarse), unplaced: n(kg.y.unplaced) })}</p>}
      <p className="text-muted-foreground">{t("kg_hg.cov_limits")}</p>
    </>
  );
}
