// Your traits in history: for well-studied variants (eye and skin colour, lactase, diet,
// immunity), what you carry, when and with which people each allele reached the Iberian
// Peninsula according to the articles, and how common it was in each period and region in the
// ancient genomes of the AADR. The page follows the common skeleton (one tab per database,
// inside it Fiable / Con dudas / Poco fiable) and adds a globe above the tabs.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink, Globe2 } from "lucide-react";
import type { HistoryReport, HistoryVariant, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { BaseCard, family } from "@/pages/Bases";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArc, type GlobePoint } from "@/components/Globe";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "aadr" | "studies" | "thousand_genomes" | "genes";
const TABS: Tab[] = ["aadr", "studies", "thousand_genomes", "genes"];
/// Where the arrows of the globe end: the middle of the peninsula ([lon, lat]).
const IBERIA: [number, number] = [-3.7, 40.2];
/// Line colours of the regions on the chart (the peninsula stands out).
const REGION_COLOURS: Record<string, string> = {
  iberia: "#ca8a04",
  north_africa: "#b45309",
  west_europe: "#2563eb",
  north_europe: "#0891b2",
  italy_balkans: "#7c3aed",
  steppe: "#dc2626",
  near_east: "#16a34a",
};
const PEOPLE_COLOURS: Record<string, string> = { farmers: "#16a34a", steppe: "#dc2626", hunter_gatherers: "#0891b2" };

/// A frequency as a colour: pale yellow (0 %) to dark red (100 %).
export function freqColour(f: number): string {
  const stops = [
    [0, [254, 243, 199]],
    [0.5, [234, 88, 12]],
    [1, [127, 29, 29]],
  ] as const;
  const x = Math.max(0, Math.min(1, f));
  const i = x <= 0.5 ? 0 : 1;
  const [a, ca] = stops[i];
  const [b, cb] = stops[i + 1];
  const k = (x - a) / (b - a);
  const c = ca.map((v, j) => Math.round(v + (cb[j] - v) * k));
  return `rgb(${c[0]}, ${c[1]}, ${c[2]})`;
}

/// Calendar year: "5500 a. C." / "711 d. C.".
export function yearLabel(y: number, t: TFunction, lng: string): string {
  const n = new Intl.NumberFormat(lng, { useGrouping: Math.abs(y) >= 10000 }).format(Math.abs(y));
  return y < 0 ? t("history.year_bc", { y: n }) : t("history.year_ad", { y: n });
}

function epochRange(e: { start: number | null; end: number | null }, t: TFunction, lng: string): string {
  if (e.start === null && e.end !== null) return t("history.before", { y: yearLabel(e.end, t, lng) });
  if (e.end === null && e.start !== null) return t("history.after", { y: yearLabel(e.start, t, lng) });
  return `${yearLabel(e.start ?? 0, t, lng)} – ${yearLabel(e.end ?? 0, t, lng)}`;
}

function copiesText(v: HistoryVariant, t: TFunction): string {
  return t(v.copies === 2 ? "history.copies_two" : v.copies === 1 ? "history.copies_one" : "history.copies_none", { allele: v.allele });
}

export default function HistoryPage() {
  const { t } = useTranslation();
  const { opened, setPage, bases, history, analyse: run, running, waitingAncestry, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.history;
  const printing = usePrinting();
  const imputing = running.history === "imputed" ? imputingAll : null;
  const err = analysisErrors.history;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<string>("aadr");
  const [globeVariant, setGlobeVariant] = React.useState<string | null>(null);
  const globeRef = React.useRef<HTMLDivElement>(null);

  const needed = bases.filter((b) => b.source.id === "aadr");
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("history", mode);
  };

  // Older saved reports may lack fields: everything below reads them with defaults.
  const all = history?.variants ?? [];
  const q = query.trim().toLowerCase();
  const hit = (v: HistoryVariant) =>
    (!followed || v.gene === followed) && (!q || v.gene.toLowerCase().includes(q) || v.title.toLowerCase().includes(q) || `rs${v.rsid}` === q);
  const list = all.filter(hit);
  const withAadr = list.filter((v) => v.aadr?.found);
  const withToday = list.filter((v) => v.today);
  const genes = (history?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)));

  const label = React.useCallback((tab: Tab) => (tab === "aadr" ? "AADR" : tab === "studies" ? t("history.tab_studies") : tab === "thousand_genomes" ? "1000 Genomes" : "RefSeq"), [t]);
  const count = (tab: Tab): number => (tab === "aadr" ? withAadr.length : tab === "studies" ? list.length : tab === "thousand_genomes" ? withToday.length : genes.length);

  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const has = (g: string, tab: Tab): boolean => {
      const vs = history?.variants ?? [];
      if (tab === "aadr") return vs.some((v) => v.gene === g && v.aadr?.found);
      if (tab === "studies") return vs.some((v) => v.gene === g);
      if (tab === "thousand_genomes") return vs.some((v) => v.gene === g && v.today);
      return (history?.genes ?? []).some((x) => x.symbol === g);
    };
    return { follow, tabsFor: (g: string) => TABS.filter((x) => has(g, x)).map((x) => ({ tab: x as string, label: label(x) })) };
  }, [history, follow, label]);

  const showOnGlobe = React.useCallback((id: string) => {
    setGlobeVariant(id);
    globeRef.current?.scrollIntoView({ behavior: "smooth", block: "start" });
  }, []);

  const optionalIds = ["thousand_genomes", "genes_grch37", "imputation_panel"];
  const newBases = history ? bases.filter((b) => b.current && [...optionalIds, "aadr"].includes(b.source.id) && !history.bases_used.some((u) => u.id === b.source.id)) : [];
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.history")}
        subtitle={t("history.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!history}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!history} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} waitingAncestry={!!waitingAncestry.history} />

      {history && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("history.search")} />
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          {!printing && (
            <div ref={globeRef} className="no-print">
              <HistoryGlobe report={history} variantId={globeVariant ?? withAadr[0]?.id ?? all.find((v) => v.aadr?.found)?.id ?? null} onVariant={setGlobeVariant} />
            </div>
          )}
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {TABS.map((tab) => {
                  const n = count(tab);
                  return (
                    <TabsTrigger key={tab} value={tab} className={followed && !n ? "opacity-50" : undefined}>
                      <Hl on={!!followed && n > 0}>{label(tab)}</Hl>
                      {followed && <Count n={n} />}
                    </TabsTrigger>
                  );
                })}
              </TabsList>

              <TabsContent value="aadr" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.aadr_history")}</p>
                <ReliabilityTabs
                  followed={!!followed}
                  count={(r) => withAadr.filter((v) => v.aadr_reliability === r).length}
                  render={(r) => (
                    <>
                      <p className="text-sm text-muted-foreground">{t(`history.aadr_${r}`)}</p>
                      <PagedList items={withAadr.filter((v) => v.aadr_reliability === r)} render={(v) => <AadrCard key={v.id} v={v} report={history} onGlobe={showOnGlobe} />} />
                    </>
                  )}
                />
              </TabsContent>

              <TabsContent value="studies" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.history_studies")}</p>
                <ReliabilityTabs
                  followed={!!followed}
                  count={(r) => list.filter((v) => v.study_reliability === r).length}
                  render={(r) => (
                    <>
                      <p className="text-sm text-muted-foreground">{t(`history.studies_${r}`)}</p>
                      <PagedList items={list.filter((v) => v.study_reliability === r)} render={(v) => <StudyCard key={v.id} v={v} onGlobe={v.aadr?.found ? showOnGlobe : undefined} />} />
                    </>
                  )}
                />
              </TabsContent>

              <TabsContent value="thousand_genomes" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.history_thousand_genomes")}</p>
                {!history.thousand_genomes_installed && !history.panel_installed ? <NeedBase id="thousand_genomes" /> : <PagedList items={withToday} render={(v) => <TodayCard key={v.id} v={v} />} />}
              </TabsContent>

              <TabsContent value="genes" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.history_genes")}</p>
                {!history.genes_installed ? <NeedBase id="genes_grch37" /> : <PagedList items={genes} render={(g) => <GeneLocCard key={g.symbol} g={g} report={history} />} />}
              </TabsContent>
            </Tabs>
            {printing && <HistoryPrint r={history} label={label} />}
          </FollowContext.Provider>

          <Fold title={t("history.coverage_title")}>
            <Coverage r={history} />
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {history.bases_used.map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`history.base.${u.id}`, { defaultValue: t(`base_name.${u.id}`) })}</span> <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`history.role.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              {optionalMissing.length > 0 && (
                <p className="no-print text-muted-foreground">
                  {t("health.optional_missing", { list: optionalMissing.map((b) => t(`base_name.${b.source.id}`)).join(", ") })}{" "}
                  <Button variant="link" size="sm" className="h-auto" onClick={() => setPage("bases")}>
                    {t("nav.bases")}
                  </Button>
                </p>
              )}
            </CardContent>
          </Fold>
        </>
      )}
    </div>
  );
}

/// One row of sub-tabs: Fiable / Con dudas / Poco fiable, with their counts.
function ReliabilityTabs({ followed, count, render }: { followed: boolean; count: (r: Reliability) => number; render: (r: Reliability) => React.ReactNode }) {
  const { t } = useTranslation();
  return (
    <Tabs defaultValue="good">
      <TabsList className="no-print">
        {RELIABILITY.map((r) => {
          const n = count(r);
          return (
            <TabsTrigger key={r} value={r}>
              <Hl on={followed && n > 0}>{t(`reliability.${r}`)}</Hl> <Count n={n} />
            </TabsTrigger>
          );
        })}
      </TabsList>
      {RELIABILITY.map((r) => (
        <TabsContent key={r} value={r} className="space-y-3">
          {count(r) === 0 && <Empty />}
          {render(r)}
        </TabsContent>
      ))}
    </Tabs>
  );
}

function NeedBase({ id }: { id: string }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === id);
  return (
    <>
      <p className="text-sm">{t("history.adds", { what: t(`history.role.${family(id)}`, { defaultValue: t(`base_role.${family(id)}`) }) })}</p>
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

function Reasons({ reasons, v }: { reasons: string[]; v?: HistoryVariant }) {
  const { t, i18n } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`history.reason.${r}`, { n: formatNumber(v?.aadr?.iberia_n ?? 0, i18n.language), epochs: v?.aadr?.iberia_epochs ?? 0 })}</li>
      ))}
    </ul>
  );
}

function variantText(v: HistoryVariant, lng: string): string {
  return `rs${v.rsid} · ${v.chrom}:${formatNumber(v.pos37, lng)} ${v.reference}>${v.alt}`;
}

/// Frequency in the peninsula: from the first period with data to the last one.
function iberiaSpan(v: HistoryVariant): { from?: { epoch: string; freq: number }; to?: { epoch: string; freq: number } } {
  const cells = (v.aadr?.cells ?? []).filter((c) => c.region === "iberia" && c.n >= 5);
  return { from: cells[0], to: cells[cells.length - 1] };
}

function AadrCard({ v, report, onGlobe }: { v: HistoryVariant; report: HistoryReport; onGlobe: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const a = v.aadr!;
  const { from, to } = iberiaSpan(v);
  const first = a.first_iberia;
  const headline =
    from && to
      ? t("history.aadr_headline", {
          copies: copiesText(v, t),
          from: formatPercent(from.freq, lng, 0),
          from_epoch: t(`history.epoch.${from.epoch}`),
          to: formatPercent(to.freq, lng, 0),
          to_epoch: t(`history.epoch.${to.epoch}`),
        })
      : copiesText(v, t);
  return (
    <ResultCard
      title={v.title}
      genes={[v.gene]}
      badges={
        <>
          <ReliabilityBadge r={v.aadr_reliability} />
          <Badge variant="outline">{t(`history.category.${v.category}`)}</Badge>
          {v.imputed && <Badge variant="poor">{t("health.deduced")}</Badge>}
          {v.untranslated && <Badge variant="outline">{t("condition.english")}</Badge>}
        </>
      }
      subtitle={t("history.allele_of", { allele: v.allele, rsid: v.rsid })}
      headline={headline}
      rows={[
        {
          genotype: v.genotype,
          zygosity: t(v.copies === 2 ? "history.zyg_two" : v.copies === 1 ? "history.zyg_one" : "history.zyg_none"),
          variant: variantText(v, lng),
          scoreLabel: t("history.col_first"),
          score: first ? `${first.group} · ${yearLabel(first.year, t, lng)}` : t("history.no_carrier"),
        },
      ]}
      details={
        <>
          <FrequencyChart v={v} report={report} />
          <IberiaTable v={v} report={report} />
          {a.common_from && <p className="text-xs">{t("history.common_from", { epoch: t(`history.epoch.${a.common_from}`) })}</p>}
          {first && <p className="text-xs text-muted-foreground">{t("history.first_line", { id: first.id, group: first.group, year: yearLabel(first.year, t, lng) })}</p>}
          {a.first_any && a.first_any.id !== first?.id && (
            <p className="text-xs text-muted-foreground">{t("history.first_any_line", { id: a.first_any.id, group: a.first_any.group, year: yearLabel(a.first_any.year, t, lng), region: a.first_any.country })}</p>
          )}
          <p className="text-xs text-muted-foreground">{t("history.people_line", { iberia: formatNumber(a.iberia_n, lng), total: formatNumber(a.total_n, lng) })}</p>
          <Reasons reasons={v.aadr_reasons} v={v} />
          <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => onGlobe(v.id)}>
            <Globe2 /> {t("history.see_globe")}
          </Button>
          <AlsoIn genes={[v.gene]} current="aadr" />
        </>
      }
    />
  );
}

/// Frequency of the allele by period: one line per region, the peninsula thicker.
function FrequencyChart({ v, report }: { v: HistoryVariant; report: HistoryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const epochs = report.epochs ?? [];
  const regions = report.regions ?? [];
  const build = React.useCallback(
    (c: ChartTheme) => {
      const cells = v.aadr?.cells ?? [];
      const series = regions
        .map((reg) => {
          const data = epochs.map((e) => {
            const cell = cells.find((x) => x.region === reg && x.epoch === e.id);
            // Fewer than 3 people say nothing about a period: the line jumps over it.
            return cell && cell.n >= 3 ? { value: Math.round(cell.freq * 1000) / 10, n: cell.n, low: cell.low, high: cell.high } : null;
          });
          if (!data.some(Boolean)) return null;
          const main = reg === "iberia";
          const colour = REGION_COLOURS[reg];
          return {
            type: "line",
            name: t(`history.region.${reg}`),
            data: data.map((d) => (d ? { value: d.value, n: d.n, low: d.low, high: d.high } : null)),
            connectNulls: true,
            symbolSize: main ? 7 : 4,
            z: main ? 10 : 2,
            lineStyle: { width: main ? 3.5 : 1.3, color: colour, opacity: main ? 1 : 0.75 },
            itemStyle: { color: colour },
            emphasis: { focus: "series" },
          };
        })
        .filter(Boolean);
      const eur = v.today?.populations?.find((p) => p[0] === "IBS");
      const today = eur ? eur[1] : v.today?.continents?.find((x) => x[0] === "EUR")?.[1];
      return {
        grid: { left: 44, right: 16, top: 40, bottom: 56 },
        legend: { top: 0, textStyle: { color: c.text, fontSize: 10 }, itemWidth: 14, itemHeight: 8 },
        tooltip: c.print
          ? undefined
          : {
              trigger: "item",
              confine: true,
              ...c.tooltip,
              formatter: (x: { seriesName: string; dataIndex: number; data: { value: number; n: number; low: number; high: number } }) =>
                tooltipHtml(`${x.seriesName} · ${t(`history.epoch.${epochs[x.dataIndex].id}`)}`, [
                  [t("history.chart_freq"), formatPercent(x.data.value / 100, lng, 0)],
                  [t("history.chart_interval"), `${formatPercent(x.data.low, lng, 0)} – ${formatPercent(x.data.high, lng, 0)}`],
                  [t("chart.people"), formatNumber(x.data.n, lng)],
                ]),
            },
        xAxis: {
          type: "category",
          data: epochs.map((e) => t(`history.epoch_short.${e.id}`)),
          axisLabel: { color: c.muted, fontSize: 10, interval: 0, rotate: 30 },
          axisLine: { lineStyle: { color: c.axis } },
        },
        yAxis: {
          type: "value",
          min: 0,
          max: 100,
          axisLabel: { color: c.muted, fontSize: 10, formatter: (x: number) => `${x} %` },
          splitLine: { lineStyle: { color: c.axis } },
        },
        series: [
          ...series,
          ...(today !== undefined
            ? [
                {
                  type: "line",
                  name: t(eur ? "history.today_ibs" : "history.today_eur"),
                  data: [],
                  markLine: {
                    symbol: "none",
                    silent: true,
                    lineStyle: { color: alpha(c.muted, 0.9), type: "dashed", width: 1.5 },
                    label: { formatter: t(eur ? "history.today_ibs_short" : "history.today_eur_short", { pct: formatPercent(today, lng, 0) }), color: c.muted, fontSize: 10, position: "insideEndTop" },
                    data: [{ yAxis: Math.round(today * 1000) / 10 }],
                  },
                  itemStyle: { color: c.muted },
                  lineStyle: { color: c.muted, type: "dashed" },
                },
              ]
            : []),
        ],
      };
    },
    [v, epochs, regions, lng, t],
  );
  return (
    <figure className="space-y-1">
      <figcaption className="text-xs font-medium">{t("history.chart_title", { allele: v.allele })}</figcaption>
      <EChart build={build} height={290} label={t("history.chart_title", { allele: v.allele })} className="max-w-3xl" />
      <p className="text-xs text-muted-foreground">{t("history.chart_legend")}</p>
    </figure>
  );
}

/// The peninsula, period by period (also in the printed report, where the chart has no tooltips).
function IberiaTable({ v, report }: { v: HistoryVariant; report: HistoryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const cells = (v.aadr?.cells ?? []).filter((c) => c.region === "iberia");
  if (cells.length === 0) return <p className="text-xs text-muted-foreground">{t("history.no_iberia")}</p>;
  return (
    <details className="rounded-md border p-2 text-xs" open={false}>
      <summary className="cursor-pointer">{t("history.table_title")}</summary>
      <div className="mt-1 overflow-x-auto">
        <table className="w-full">
          <thead>
            <tr className="text-left text-muted-foreground">
              <th className="py-0.5 pr-3 font-normal">{t("history.col_epoch")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("history.col_freq")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("history.chart_interval")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("chart.people")}</th>
            </tr>
          </thead>
          <tbody>
            {(report.epochs ?? []).map((e) => {
              const c = cells.find((x) => x.epoch === e.id);
              if (!c) return null;
              return (
                <tr key={e.id} className="border-t">
                  <td className="py-0.5 pr-3">
                    {t(`history.epoch.${e.id}`)} <span className="text-muted-foreground">({epochRange(e, t, lng)})</span>
                  </td>
                  <td className="py-0.5 pr-3">{formatPercent(c.freq, lng, 0)}</td>
                  <td className="py-0.5 pr-3">
                    {formatPercent(c.low, lng, 0)} – {formatPercent(c.high, lng, 0)}
                  </td>
                  <td className="py-0.5 pr-3">{formatNumber(c.n, lng)}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </details>
  );
}

function StudyCard({ v, onGlobe }: { v: HistoryVariant; onGlobe?: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={v.title}
      genes={[v.gene]}
      badges={
        <>
          <ReliabilityBadge r={v.study_reliability} />
          <Badge variant="outline">{t(`history.category.${v.category}`)}</Badge>
          {(v.peoples ?? []).map((p) => (
            <Badge key={p} variant="secondary">
              {t(`history.people.${p}`)}
            </Badge>
          ))}
          {v.imputed && <Badge variant="poor">{t("health.deduced")}</Badge>}
          {v.untranslated && <Badge variant="outline">{t("condition.english")}</Badge>}
        </>
      }
      subtitle={v.trait}
      headline={copiesText(v, t)}
      rows={[
        {
          genotype: v.genotype,
          zygosity: t(v.copies === 2 ? "history.zyg_two" : v.copies === 1 ? "history.zyg_one" : "history.zyg_none"),
          variant: variantText(v, lng),
          scoreLabel: t("history.col_arrival"),
          score: v.peoples?.length ? `${v.peoples.map((p) => t(`history.people.${p}`)).join(", ")}${v.year !== null ? ` · ${t("history.around", { y: yearLabel(v.year, t, lng) })}` : ""}` : t("history.arrival_unknown"),
        },
      ]}
      details={
        <>
          <p className="text-xs">{v.history}</p>
          <p className="text-xs text-muted-foreground">{v.note}</p>
          <Reasons reasons={v.study_reasons} />
          <div className="no-print flex flex-wrap gap-x-3">
            {v.references.map((r) => (
              <Button key={r.url} variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(r.url)}>
                <ExternalLink /> {r.label}
              </Button>
            ))}
          </div>
          <p className="print-only text-xs">{v.references.map((r) => `${r.label} (${r.url})`).join("; ")}</p>
          {onGlobe && (
            <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => onGlobe(v.id)}>
              <Globe2 /> {t("history.see_globe")}
            </Button>
          )}
          <AlsoIn genes={[v.gene]} current="studies" />
        </>
      }
    />
  );
}

function TodayCard({ v }: { v: HistoryVariant }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const cont = v.today?.continents ?? null;
  const pops = v.today?.populations ?? null;
  const eur = cont?.find((x) => x[0] === "EUR")?.[1];
  const ibs = pops?.find((x) => x[0] === "IBS")?.[1];
  return (
    <ResultCard
      title={v.title}
      genes={[v.gene]}
      headline={ibs !== undefined ? t("history.today_headline_ibs", { allele: v.allele, pct: formatPercent(ibs, lng, 0) }) : eur !== undefined ? t("history.today_headline_eur", { allele: v.allele, pct: formatPercent(eur, lng, 0) }) : t("history.allele_of", { allele: v.allele, rsid: v.rsid })}
      rows={[{ genotype: v.genotype, variant: variantText(v, lng), scoreLabel: t("history.col_allele"), score: v.allele }]}
      details={
        <>
          {cont && (
            <div className="overflow-x-auto">
              <table className="w-full text-xs">
                <thead>
                  <tr className="text-left text-muted-foreground">
                    {cont.map(([p]) => (
                      <th key={p} className="py-1 pr-3 font-normal">
                        {t(`pop.${p.toLowerCase()}`)}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  <tr className="border-t">
                    {cont.map(([p, f]) => (
                      <td key={p} className="py-1 pr-3">
                        {formatPercent(f, lng, 1)}
                      </td>
                    ))}
                  </tr>
                </tbody>
              </table>
            </div>
          )}
          {pops && pops.length > 0 && (
            <p className="text-xs">
              {t("history.today_pops", {
                list: pops.map(([p, f, n]) => t("history.today_pop_item", { pop: t(`history.kg_pop.${p}`, { defaultValue: p }), pct: formatPercent(f, lng, 0), n: formatNumber(n, lng) })).join("; "),
              })}
            </p>
          )}
          <AlsoIn genes={[v.gene]} current="thousand_genomes" />
        </>
      }
    />
  );
}

function GeneLocCard({ g, report }: { g: HistoryReport["genes"][number]; report: HistoryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title=""
      genes={[g.symbol]}
      mono
      headline={t("gene.location", { chrom: g.chrom, start: formatNumber(g.start, lng), end: formatNumber(g.end, lng), size: formatNumber(Math.max(1, Math.round((g.end - g.start) / 1000)), lng) })}
      rows={[]}
      details={
        <>
          {g.variants.map((id) => {
            const v = report.variants.find((x) => x.id === id);
            return v ? (
              <p key={id} className="text-xs">
                {t("history.gene_variant", { title: v.title, rsid: v.rsid })}
              </p>
            ) : null;
          })}
          <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(`https://www.ncbi.nlm.nih.gov/gene/?term=${encodeURIComponent(g.symbol)}%5Bsym%5D+AND+human%5Borgn%5D`)}>
            <ExternalLink /> {t("gene.ncbi")}
          </Button>
          <AlsoIn genes={[g.symbol]} current="genes" />
        </>
      }
    />
  );
}

/// The globe: the chosen allele in each place and period of the AADR, and the arrival of the
/// people who brought it to the peninsula according to the articles.
function HistoryGlobe({ report, variantId, onVariant }: { report: HistoryReport; variantId: string | null; onVariant: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const variants = (report.variants ?? []).filter((v) => v.aadr?.found);
  const v = variants.find((x) => x.id === variantId) ?? variants[0];
  const epochs = report.epochs ?? [];
  const firstWithData = epochs.find((e) => v?.aadr?.places.some((p) => p.epoch === e.id))?.id ?? epochs[0]?.id;
  const [epoch, setEpoch] = React.useState<string | null>(null);
  const [selected, setSelected] = React.useState<string | null>(null);
  const ep = epoch ?? firstWithData ?? null;
  const points: GlobePoint[] = React.useMemo(() => {
    if (!v?.aadr || !ep) return [];
    return v.aadr.places
      .filter((p) => p.epoch === ep)
      .map((p, i) => ({
        id: `${ep}-${i}`,
        lat: p.lat,
        lon: p.lon,
        label: `${p.groups.join(", ")}`,
        detail: t("history.globe_point", { pct: formatPercent(p.freq, lng, 0), n: formatNumber(p.n, lng), region: t(`history.region.${p.region}`) }),
        color: freqColour(p.freq),
        size: 4 + Math.min(10, Math.sqrt(p.n) * 2.2),
      }));
  }, [v, ep, t, lng]);
  const arcs: GlobeArc[] = React.useMemo(() => {
    if (!v) return [];
    return (v.peoples ?? [])
      .filter((p) => p !== "hunter_gatherers")
      .map((p) => {
        const from = report.peoples?.find((x) => x.id === p)?.from ?? IBERIA;
        return {
          id: `arc-${p}`,
          from,
          to: IBERIA,
          color: PEOPLE_COLOURS[p] ?? "#f97316",
          label: t("history.globe_arc", { people: t(`history.people.${p}`), year: v.year !== null ? yearLabel(v.year, t, lng) : "?" }),
        };
      });
  }, [v, report.peoples, t, lng]);
  if (!v) return null;
  const cells = (v.aadr?.cells ?? []).filter((c) => c.epoch === ep);
  const iberia = cells.find((c) => c.region === "iberia");
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardDescription>{t("history.globe_intro")}</CardDescription>
        <div className="flex flex-wrap items-center gap-2 pt-1">
          <select
            className="h-9 rounded-md border bg-background px-2 text-sm"
            value={v.id}
            onChange={(e) => {
              onVariant(e.target.value);
              setSelected(null);
            }}
            aria-label={t("history.globe_variant")}
          >
            {variants.map((x) => (
              <option key={x.id} value={x.id}>
                {x.title} · {t("history.allele_short", { allele: x.allele })}
              </option>
            ))}
          </select>
        </div>
        <div className="flex flex-wrap gap-1 pt-1" role="group" aria-label={t("history.globe_epoch")}>
          {epochs.map((e) => {
            const has = v.aadr?.places.some((p) => p.epoch === e.id);
            return (
              <button
                key={e.id}
                type="button"
                aria-pressed={ep === e.id}
                disabled={!has}
                title={epochRange(e, t, lng)}
                onClick={() => {
                  setEpoch(e.id);
                  setSelected(null);
                }}
                className={`rounded-md border px-2 py-1 text-xs transition-colors ${ep === e.id ? "border-primary bg-primary text-primary-foreground" : "hover:border-primary"} ${has ? "" : "opacity-40"}`}
              >
                {t(`history.epoch_short.${e.id}`)}
              </button>
            );
          })}
        </div>
      </CardHeader>
      <CardContent className="space-y-2">
        <Globe points={points} arcs={arcs} selectedId={selected} onSelect={setSelected} height={440} center={[2, 40]} />
        <div className="flex flex-wrap items-center gap-3 text-xs text-muted-foreground">
          <span>{t("history.globe_scale")}</span>
          <span className="inline-flex items-center gap-1">
            0 %
            <span className="inline-block h-2.5 w-28 rounded" style={{ background: `linear-gradient(to right, ${freqColour(0)}, ${freqColour(0.5)}, ${freqColour(1)})` }} />
            100 %
          </span>
          {arcs.map((a) => (
            <span key={a.id} className="inline-flex items-center gap-1">
              <span className="inline-block h-0.5 w-5" style={{ background: a.color }} /> {a.label}
            </span>
          ))}
        </div>
        {ep && (
          <p className="text-xs">
            {iberia
              ? t("history.globe_summary", { epoch: t(`history.epoch.${ep}`), range: epochRange(epochs.find((e) => e.id === ep)!, t, lng), pct: formatPercent(iberia.freq, lng, 0), n: formatNumber(iberia.n, lng), allele: v.allele })
              : t("history.globe_no_iberia", { epoch: t(`history.epoch.${ep}`) })}
          </p>
        )}
      </CardContent>
    </Card>
  );
}

/// What the file can and cannot say.
function Coverage({ r }: { r: HistoryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const total = (r.variants?.length ?? 0) + (r.unread?.length ?? 0);
  return (
    <>
      <CardHeader>
        <CardDescription>{t("history.coverage", { read: r.variants?.length ?? 0, total })}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {(r.unread_titles?.length ?? 0) > 0 && <p>{t("history.coverage_unread", { list: r.unread_titles.join("; ") })}</p>}
        <p>{t("history.coverage_aadr", { n: formatNumber(r.aadr_samples ?? 0, lng) })}</p>
        <p className="font-medium">{t("history.coverage_not_ancestry")}</p>
        <p>{t("history.coverage_sampling")}</p>
        {r.chip && <p className="text-muted-foreground">{t("history.coverage_chip")}</p>}
        {(r.imputed_positions ?? 0) > 0 && <p className="text-muted-foreground">{t("history.coverage_imputed")}</p>}
      </CardContent>
    </>
  );
}

/// The whole analysis, base by base and level by level, for printing or saving as PDF.
function HistoryPrint({ r, label }: { r: HistoryReport; label: (t: Tab) => string }) {
  const { t } = useTranslation();
  const vs = r.variants ?? [];
  const section = (title: string, intro: string, children: React.ReactNode) => (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{title}</h2>
      <p className="text-sm">{intro}</p>
      {children}
    </section>
  );
  const sub = (title: string, n: number, children: React.ReactNode) => (
    <div className="space-y-2">
      <h3 className="text-base font-semibold">
        {title} ({n})
      </h3>
      {n === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : children}
    </div>
  );
  const withAadr = vs.filter((v) => v.aadr?.found);
  return (
    <div className="print-only space-y-4">
      {section(
        label("aadr"),
        t("base_tab.aadr_history"),
        RELIABILITY.map((rel) => {
          const l = withAadr.filter((v) => v.aadr_reliability === rel);
          return <React.Fragment key={rel}>{sub(t(`reliability.${rel}`), l.length, l.map((v) => <AadrCard key={v.id} v={v} report={r} onGlobe={() => {}} />))}</React.Fragment>;
        }),
      )}
      {section(
        label("studies"),
        t("base_tab.history_studies"),
        RELIABILITY.map((rel) => {
          const l = vs.filter((v) => v.study_reliability === rel);
          return <React.Fragment key={rel}>{sub(t(`reliability.${rel}`), l.length, l.map((v) => <StudyCard key={v.id} v={v} />))}</React.Fragment>;
        }),
      )}
      {section(
        label("thousand_genomes"),
        t("base_tab.history_thousand_genomes"),
        !r.thousand_genomes_installed && !r.panel_installed ? <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p> : vs.filter((v) => v.today).map((v) => <TodayCard key={v.id} v={v} />),
      )}
      {section(
        label("genes"),
        t("base_tab.history_genes"),
        !r.genes_installed ? <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p> : (r.genes ?? []).map((g) => <GeneLocCard key={g.symbol} g={g} report={r} />),
      )}
    </div>
  );
}
