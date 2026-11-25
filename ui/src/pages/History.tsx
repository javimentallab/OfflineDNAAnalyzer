// Your traits in history: for well-studied variants (eye and skin colour, lactase, diet,
// immunity), what you carry, where and when each allele appeared and spread according to the
// articles, how common it was in each world region and period in the ancient genomes of the
// AADR, and how common it is today (1000 Genomes, HGDP, SGDP).
// Everything is shown for a reference region (from your Ancestry result, changeable with the
// selector) or for the whole world: the report holds every region, so changing it does not
// analyse again. The page follows the common skeleton (one tab per database, inside it
// Fiable / Con dudas / Poco fiable) and adds a globe above the tabs.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink, Globe2 } from "lucide-react";
import type { HistoryArrival, HistoryCarrier, HistoryEpoch, HistoryRegionSummary, HistoryReport, HistoryTodayPop, HistoryVariant, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { BaseCard, family } from "@/pages/Bases";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArc, type GlobePoint } from "@/components/Globe";
import { RegionSelect, useReferenceRegion, type RegionChoice } from "@/components/RegionSelect";
import { WORLD_REGIONS, worldRegion } from "@/lib/worldRegions";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "aadr" | "studies" | "thousand_genomes" | "hgdp" | "sgdp" | "genes";
const TABS: Tab[] = ["aadr", "studies", "thousand_genomes", "hgdp", "sgdp", "genes"];
/// The present-day tabs and the source of their populations.
const TODAY_SOURCE: Partial<Record<Tab, string>> = { thousand_genomes: "imputation_panel", hgdp: "hgdp", sgdp: "sgdp" };
const WORLD = "world";
/// Where the globe looks with "the whole world" ([lon, lat]).
const WORLD_VIEW: [number, number] = [25, 30];
/// The report layout this page draws (see `REPORT_FORMAT` in crates/dna-history).
const FORMAT = 2;
/// Inside the printed report: tables open, chart legends without buttons. (`usePrinting` cannot
/// tell, because the report is drawn after the "beforeprint" event.)
const InPrint = React.createContext(false);
const PEOPLE_COLOURS: Record<string, string> = {
  farmers: "#16a34a",
  iberian_farmers: "#65a30d",
  steppe: "#dc2626",
  hunter_gatherers: "#0891b2",
  west_eurasians: "#9333ea",
  east_african_herders: "#ca8a04",
  north_africans: "#db2777",
};

/// Line colours of the regions on the chart: one colour per part of the world (light, dark),
/// and inside it a different dash and symbol per region. The reference region is drawn in the
/// accent colour and the world in grey, whatever their part of the world.
const AREAS: [string, string, string[]][] = [
  ["#2a78d6", "#3987e5", ["iberia", "british_isles", "west_central_europe", "north_europe", "italy", "balkans", "east_europe"]],
  ["#1baf7a", "#199e70", ["caucasus", "near_east", "iran_central_asia"]],
  ["#eb6834", "#d95926", ["south_asia"]],
  ["#6250d6", "#9085e9", ["siberia_mongolia", "east_asia", "southeast_asia"]],
  ["#e87ba4", "#d55181", ["oceania"]],
  ["#008300", "#0ca30c", ["north_africa", "east_africa", "west_central_africa", "southern_africa"]],
  ["#e34948", "#e66767", ["north_america", "central_south_america"]],
];
const DASHES = ["solid", "dashed", "dotted"] as const;
const SYMBOLS = ["circle", "rect", "triangle", "diamond", "roundRect", "pin", "arrow"];

function lineStyleOf(region: string, dark: boolean): { color: string; type: (typeof DASHES)[number]; symbol: string } {
  for (const [light, darkColour, list] of AREAS) {
    const i = list.indexOf(region);
    if (i >= 0) return { color: dark ? darkColour : light, type: DASHES[i % DASHES.length], symbol: SYMBOLS[i % SYMBOLS.length] };
  }
  return { color: "#888", type: "solid", symbol: "circle" };
}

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

/// A period in years before present, inside a sentence: "hace 7000-5000 años".
export function epochName(e: HistoryEpoch | undefined, t: TFunction, lng: string): string {
  if (!e) return "";
  const n = (x: number) => formatNumber(x, lng);
  if (e.older === null) return t("history.band_before", { n: n(e.younger) });
  if (e.younger === 0) return t("history.band_last", { n: n(e.older) });
  return t("history.band", { a: n(e.older), b: n(e.younger) });
}

/// Short label of a period for the axis and the buttons of the globe: "7000-5000".
function epochShort(e: HistoryEpoch, t: TFunction, lng: string): string {
  const n = (x: number) => formatNumber(x, lng);
  if (e.older === null) return t("history.band_short_before", { n: n(e.younger) });
  if (e.younger === 0) return t("history.band_short_last", { n: n(e.older) });
  return t("history.band_short", { a: n(e.older), b: n(e.younger) });
}

/// The same period in calendar years: "5000 a. C. – 3000 a. C.".
function epochCalendar(e: HistoryEpoch, t: TFunction, lng: string): string {
  if (e.start === null && e.end !== null) return t("history.before", { y: yearLabel(e.end, t, lng) });
  if (e.end === null && e.start !== null) return t("history.after", { y: yearLabel(e.start, t, lng) });
  return `${yearLabel(e.start ?? 0, t, lng)} – ${yearLabel(e.end ?? 0, t, lng)}`;
}

function cap(s: string): string {
  return s.charAt(0).toLocaleUpperCase() + s.slice(1);
}

export function regionName(region: string, t: TFunction): string {
  return region === WORLD ? t("world_region.world") : t(`world_region.${region}`);
}

function copiesText(v: HistoryVariant, t: TFunction): string {
  return t(v.copies === 2 ? "history.copies_two" : v.copies === 1 ? "history.copies_one" : "history.copies_none", { allele: v.allele });
}

/// What the AADR says of one region (or the world) for a variant.
function summaryOf(v: HistoryVariant, region: string): HistoryRegionSummary | null {
  return v.aadr?.regions.find((r) => r.region === region) ?? null;
}

/// Reliability of the AADR curve of the chosen region.
function aadrReliability(v: HistoryVariant, region: string): Reliability {
  return summaryOf(v, region)?.reliability ?? "poor";
}

/// The report has the layout of this page (older saved reports were centred on the peninsula).
export function isWorldReport(r: HistoryReport | null | undefined): r is HistoryReport {
  return !!r && (r.format ?? 0) >= FORMAT && Array.isArray(r.places);
}

export default function HistoryPage() {
  const { t } = useTranslation();
  const { opened, setPage, bases, history: saved, analyse: run, running, waitingAncestry, analysisErrors, imputing: imputingAll } = useApp();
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
  const { region, auto, setRegion } = useReferenceRegion();
  // A report saved by an older version: only a notice, until "Analyse" is pressed.
  const legacy = !!saved && !isWorldReport(saved);
  const history = isWorldReport(saved) ? saved : null;

  const needed = bases.filter((b) => b.source.id === "aadr");
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("history", mode);
  };

  const all = history?.variants ?? [];
  const q = query.trim().toLowerCase();
  const hit = (v: HistoryVariant) =>
    (!followed || v.gene === followed) && (!q || v.gene.toLowerCase().includes(q) || v.title.toLowerCase().includes(q) || `rs${v.rsid}` === q);
  const list = all.filter(hit);
  const withAadr = list.filter((v) => v.aadr?.found);
  const todayOf = (tab: Tab) => (tab === "thousand_genomes" ? list.filter((v) => v.today && (v.today.continents || v.today.pops.some((p) => p.source === "imputation_panel"))) : list.filter((v) => v.today?.pops.some((p) => p.source === TODAY_SOURCE[tab])));
  const genes = (history?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)));

  const label = React.useCallback(
    (tab: Tab) => (tab === "aadr" ? "AADR" : tab === "studies" ? t("history.tab_studies") : tab === "thousand_genomes" ? "1000 Genomes" : tab === "hgdp" ? "HGDP" : tab === "sgdp" ? "SGDP" : "RefSeq"),
    [t],
  );
  const count = (tab: Tab): number => (tab === "aadr" ? withAadr.length : tab === "studies" ? list.length : tab === "genes" ? genes.length : todayOf(tab).length);

  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const has = (g: string, tab: Tab): boolean => {
      const vs = (history?.variants ?? []).filter((v) => v.gene === g);
      if (tab === "aadr") return vs.some((v) => v.aadr?.found);
      if (tab === "studies") return vs.length > 0;
      if (tab === "genes") return (history?.genes ?? []).some((x) => x.symbol === g);
      return vs.some((v) => v.today?.pops.some((p) => p.source === TODAY_SOURCE[tab]) || (tab === "thousand_genomes" && v.today?.continents));
    };
    return { follow, tabsFor: (g: string) => TABS.filter((x) => has(g, x)).map((x) => ({ tab: x as string, label: label(x) })) };
  }, [history, follow, label]);

  const showOnGlobe = React.useCallback((id: string) => {
    setGlobeVariant(id);
    globeRef.current?.scrollIntoView({ behavior: "smooth", block: "start" });
  }, []);

  const optionalIds = ["thousand_genomes", "imputation_panel", "hgdp", "sgdp", "genes_grch37"];
  const newBases = history ? bases.filter((b) => b.current && [...optionalIds, "aadr"].includes(b.source.id) && !history.bases_used.some((u) => u.id === b.source.id)) : [];
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);
  const installed: Record<string, boolean> = history
    ? { thousand_genomes: history.thousand_genomes_installed || history.panel_installed, hgdp: history.hgdp_installed, sgdp: history.sgdp_installed, genes: history.genes_installed }
    : {};
  const baseOf: Record<string, string> = { thousand_genomes: "imputation_panel", hgdp: "hgdp", sgdp: "sgdp", genes: "genes_grch37" };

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

      {legacy && (
        <Card className="border-primary/40">
          <CardHeader>
            <CardTitle className="text-base">{t("history.legacy_title")}</CardTitle>
            <CardDescription>{t("history.legacy")}</CardDescription>
          </CardHeader>
        </Card>
      )}

      {history && (
        <>
          <div className="no-print">
            <RegionSelect region={region} auto={auto} onChange={setRegion} />
          </div>
          <p className="print-only text-sm font-medium">{t("history.print_region", { region: regionName(region, t) })}</p>
          <SearchBox value={query} onChange={setQuery} placeholder={t("history.search")} />
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          {!printing && (
            <div ref={globeRef} className="no-print">
              <HistoryGlobe report={history} region={region} variantId={globeVariant ?? withAadr[0]?.id ?? all.find((v) => v.aadr?.found)?.id ?? null} onVariant={setGlobeVariant} />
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
                <FirstRule variants={withAadr} region={region} />
                <ReliabilityTabs
                  followed={!!followed}
                  count={(r) => withAadr.filter((v) => aadrReliability(v, region) === r).length}
                  render={(r) => (
                    <>
                      <p className="text-sm text-muted-foreground">{t(`history.aadr_${r}`, { region: regionName(region, t) })}</p>
                      <PagedList items={withAadr.filter((v) => aadrReliability(v, region) === r)} render={(v) => <AadrCard key={v.id} v={v} report={history} region={region} onGlobe={showOnGlobe} />} />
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
                      <PagedList items={list.filter((v) => v.study_reliability === r)} render={(v) => <StudyCard key={v.id} v={v} region={region} onGlobe={v.aadr?.found ? showOnGlobe : undefined} />} />
                    </>
                  )}
                />
              </TabsContent>

              {(["thousand_genomes", "hgdp", "sgdp"] as const).map((tab) => (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t(`base_tab.history_${tab}`)}</p>
                  {!installed[tab] ? (
                    <NeedBase id={baseOf[tab]} />
                  ) : (
                    <>
                      {todayOf(tab).length === 0 && <Empty />}
                      <PagedList items={todayOf(tab)} render={(v) => <TodayCard key={v.id} v={v} tab={tab} region={region} label={label(tab)} />} />
                    </>
                  )}
                </TabsContent>
              ))}

              <TabsContent value="genes" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.history_genes")}</p>
                {!history.genes_installed ? <NeedBase id="genes_grch37" /> : <PagedList items={genes} render={(g) => <GeneLocCard key={g.symbol} g={g} report={history} />} />}
              </TabsContent>
            </Tabs>
            {printing && <HistoryPrint r={history} region={region} label={label} />}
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

function Reasons({ reasons, s, region }: { reasons: string[]; s?: HistoryRegionSummary | null; region?: string }) {
  const { t, i18n } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`history.reason.${r}`, { n: formatNumber(s?.n ?? 0, i18n.language), epochs: s?.epochs ?? 0, region: region ? regionName(region, t) : "" })}</li>
      ))}
    </ul>
  );
}

function variantText(v: HistoryVariant, lng: string): string {
  return `rs${v.rsid} · ${v.chrom}:${formatNumber(v.pos37, lng)} ${v.reference}>${v.alt}`;
}

/// Frequency in one region: from the first period with 5 people with data to the last one.
function regionSpan(v: HistoryVariant, region: string) {
  const cells = (v.aadr?.cells ?? []).filter((c) => c.region === region && c.n >= 5);
  return { from: cells[0], to: cells[cells.length - 1] };
}

function epochById(report: HistoryReport, id: string | null | undefined): HistoryEpoch | undefined {
  return report.epochs.find((e) => e.id === id);
}

/// "First genome with the allele", the program's criterion (`FIRST_*` in crates/dna-history
/// ancient.rs): only people with enough positions read, and only when another one of the region
/// carries the allele within the following years. Reports made before it have only the oldest
/// carrier (`rule` false).
const FIRST_MIN_SNPS = 30000;
const FIRST_WINDOW_YEARS = 1000;
function firstOf(s: HistoryRegionSummary | null | undefined): { carrier: HistoryCarrier | null; rule: boolean } {
  if (s && s.first_confirmed !== undefined) return { carrier: s.first_confirmed, rule: true };
  return { carrier: s?.first ?? null, rule: false };
}

/// The lines of the AADR card about the first genome with the allele: the confirmed one, an
/// older one left out, the rule, and the oldest of the whole world.
function FirstLines({ s, world, region }: { s: HistoryRegionSummary | null; world: HistoryRegionSummary | null; region: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = regionName(region, t);
  const y = (c: HistoryCarrier) => yearLabel(c.year, t, lng);
  const { carrier: first, rule } = firstOf(s);
  const wFirst = firstOf(world).carrier;
  const lines: string[] = [];
  if (!rule) {
    if (first) lines.push(t("history.first_line", { region: name, id: first.id, group: first.group, year: y(first) }));
  } else {
    const window = formatNumber(FIRST_WINDOW_YEARS, lng);
    const oldest = s?.first ?? null;
    if (first) lines.push(t("history.first_confirmed_line", { region: name, id: first.id, group: first.group, year: y(first), window, n: formatNumber(s?.first_carriers ?? 0, lng), carriers: formatNumber(s?.carriers ?? 0, lng) }));
    else if (oldest) lines.push(t("history.first_unconfirmed_line", { count: s?.carriers ?? 1, region: name, id: oldest.id, group: oldest.group, year: y(oldest), window }));
    if (first && oldest && oldest.id !== first.id) lines.push(t("history.first_isolated_line", { id: oldest.id, group: oldest.group, year: y(oldest), window }));
    // The criterion itself is said once, above the cards (`FirstRule`).
  }
  if (region !== WORLD && wFirst && wFirst.id !== first?.id) {
    lines.push(t(rule ? "history.first_any_confirmed_line" : "history.first_any_line", { id: wFirst.id, group: wFirst.group, year: y(wFirst) }));
  }
  return (
    <>
      {lines.map((l) => (
        <p key={l} className="text-xs text-muted-foreground">
          {l}
        </p>
      ))}
    </>
  );
}

/// The criterion of "first genome with the allele", once above the AADR cards (it was repeated
/// in every card). Only for reports that apply it.
function FirstRule({ variants, region }: { variants: HistoryVariant[]; region: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  if (!variants.some((v) => firstOf(summaryOf(v, region)).rule)) return null;
  return <p className="text-sm text-muted-foreground">{t("history.first_rule", { snps: formatNumber(FIRST_MIN_SNPS, lng), window: formatNumber(FIRST_WINDOW_YEARS, lng) })}</p>;
}

function AadrCard({ v, report, region, onGlobe }: { v: HistoryVariant; report: HistoryReport; region: string; onGlobe: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const a = v.aadr!;
  const s = summaryOf(v, region);
  const world = summaryOf(v, WORLD);
  const name = regionName(region, t);
  const { from, to } = regionSpan(v, region);
  const { carrier: first, rule } = firstOf(s);
  const ep = (id: string) => epochName(epochById(report, id), t, lng);
  const headline =
    from && to && from !== to
      ? t("history.aadr_headline", { copies: copiesText(v, t), region: name, from: formatPercent(from.freq, lng, 0), from_epoch: ep(from.epoch), to: formatPercent(to.freq, lng, 0), to_epoch: ep(to.epoch) })
      : from
        ? t("history.aadr_headline_single", { copies: copiesText(v, t), region: name, pct: formatPercent(from.freq, lng, 0), epoch: ep(from.epoch) })
        : t("history.aadr_headline_none", { copies: copiesText(v, t), region: name });
  return (
    <ResultCard
      title={v.title}
      genes={[v.gene]}
      badges={
        <>
          <ReliabilityBadge r={s?.reliability ?? "poor"} />
          <Badge variant="outline">{t(`history.category.${v.category}`)}</Badge>
          {v.imputed && <Badge variant="poor">{t("health.deduced")}</Badge>}
          {v.untranslated && <Badge variant="outline">{t("condition.english")}</Badge>}
        </>
      }
      subtitle={t("history.allele_of", { allele: v.allele, rsid: v.rsid })}
      headline={headline}
      printLoose
      rows={[
        {
          genotype: v.genotype,
          zygosity: t(v.copies === 2 ? "history.zyg_two" : v.copies === 1 ? "history.zyg_one" : "history.zyg_none"),
          variant: variantText(v, lng),
          scoreLabel: t("history.col_first", { region: name }),
          score: first ? `${first.group} · ${yearLabel(first.year, t, lng)}` : rule && s?.first ? t("history.no_confirmed") : t("history.no_carrier"),
        },
      ]}
      details={
        <>
          <FrequencyChart v={v} report={report} region={region} />
          <RegionTable v={v} report={report} region={region} />
          {s?.common_from && <p className="text-xs">{t("history.common_from", { region: name, epoch: ep(s.common_from) })}</p>}
          <FirstLines s={s} world={world} region={region} />
          <p className="text-xs text-muted-foreground">
            {region === WORLD ? t("history.people_line_world", { total: formatNumber(a.total_n, lng) }) : t("history.people_line", { region: name, n: formatNumber(s?.n ?? 0, lng), total: formatNumber(a.total_n, lng) })}
          </p>
          <Reasons reasons={s?.reasons ?? []} s={s} region={region} />
          <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => onGlobe(v.id)}>
            <Globe2 /> {t("history.see_globe")}
          </Button>
          <AlsoIn genes={[v.gene]} current="aadr" />
        </>
      }
    />
  );
}

/// Frequency of the allele by period: one line per region with data. The reference region is
/// drawn thick in the accent colour and the world in grey; the other regions are in the legend,
/// off at first, and thin when turned on.
function FrequencyChart({ v, report, region }: { v: HistoryVariant; report: HistoryReport; region: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const epochs = report.epochs;
  const inPrint = React.useContext(InPrint);
  const build = React.useCallback(
    (c: ChartTheme) => {
      const print = c.print || inPrint;
      const dark = !print && !!window.matchMedia?.("(prefers-color-scheme: dark)").matches;
      const cells = v.aadr?.cells ?? [];
      const selected: Record<string, boolean> = {};
      // The reference region and the world first, so they lead the legend.
      const order = [...new Set([region, WORLD, ...report.regions])];
      const series = order
        .map((reg) => {
          const data = epochs.map((e) => {
            const cell = cells.find((x) => x.region === reg && x.epoch === e.id);
            // Fewer than 3 people say nothing about a period: the line jumps over it.
            return cell && cell.n >= 3 ? { value: Math.round(cell.freq * 1000) / 10, n: cell.n, low: cell.low, high: cell.high } : null;
          });
          if (!data.some(Boolean)) return null;
          const main = reg === region;
          const isWorld = reg === WORLD;
          const name = regionName(reg, t);
          selected[name] = main || isWorld;
          const style = lineStyleOf(reg, dark);
          const colour = main ? c.you : isWorld ? c.muted : style.color;
          return {
            type: "line",
            name,
            data,
            connectNulls: true,
            symbol: isWorld ? "emptyCircle" : style.symbol,
            symbolSize: main ? 8 : isWorld ? 6 : 5,
            z: main ? 10 : isWorld ? 6 : 2,
            lineStyle: { width: main ? 3.5 : isWorld ? 2.5 : 1.3, color: colour, type: main || isWorld ? "solid" : style.type, opacity: main || isWorld ? 1 : 0.8 },
            itemStyle: { color: colour },
            emphasis: { focus: "series" },
          };
        })
        .filter(Boolean);
      const today = v.today?.by_region.find((x) => x.region === region);
      const todayName = t("history.today_series", { region: regionName(region, t) });
      if (today) selected[todayName] = true;
      return {
        grid: { left: 44, right: 16, top: 56, bottom: 64 },
        // On paper only the lines drawn are in the legend (nothing there can be turned on).
        legend: print
          ? { type: "plain", top: 0, selected, data: Object.keys(selected).filter((k) => selected[k]), textStyle: { color: c.text, fontSize: 10 }, itemWidth: 18, itemHeight: 8 }
          : {
              type: "scroll",
              top: 0,
              selected,
              textStyle: { color: c.text, fontSize: 10 },
              // The regions turned off, dim in both themes (the ECharts default is a fixed light grey).
              inactiveColor: dark ? alpha(c.muted, 0.55) : alpha(c.muted, 0.45),
              itemWidth: 18,
              itemHeight: 8,
              pageTextStyle: { color: c.muted },
              pageIconColor: c.text,
              pageIconInactiveColor: c.axis,
            },
        tooltip: c.print
          ? undefined
          : {
              trigger: "item",
              confine: true,
              ...c.tooltip,
              formatter: (x: { seriesName: string; dataIndex: number; data: { value: number; n: number; low: number; high: number } }) =>
                tooltipHtml(`${x.seriesName} · ${epochName(epochs[x.dataIndex], t, lng)}`, [
                  [t("history.chart_freq"), formatPercent(x.data.value / 100, lng, 0)],
                  [t("history.chart_interval"), `${formatPercent(x.data.low, lng, 0)} – ${formatPercent(x.data.high, lng, 0)}`],
                  [t("chart.people"), formatNumber(x.data.n, lng)],
                ]),
            },
        xAxis: {
          type: "category",
          data: epochs.map((e) => epochShort(e, t, lng)),
          name: t("history.axis_years_ago"),
          nameLocation: "middle",
          nameGap: 46,
          nameTextStyle: { color: c.muted, fontSize: 10 },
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
          ...(today
            ? [
                {
                  type: "line",
                  name: todayName,
                  data: [],
                  markLine: {
                    symbol: "none",
                    silent: true,
                    lineStyle: { color: alpha(c.muted, 0.9), type: "dashed", width: 1.5 },
                    label: {
                      formatter:
                        today.source === "thousand_genomes" && region !== WORLD
                          ? t("history.today_short_continent", { pct: formatPercent(today.freq, lng, 0), continent: t(`pop.${(today.pops[0] ?? "all").toLowerCase()}`) })
                          : t("history.today_short", { pct: formatPercent(today.freq, lng, 0) }),
                      color: c.muted,
                      fontSize: 10,
                      position: "insideEndTop",
                    },
                    data: [{ yAxis: Math.round(today.freq * 1000) / 10 }],
                  },
                  itemStyle: { color: c.muted },
                  lineStyle: { color: c.muted, type: "dashed" },
                },
              ]
            : []),
        ],
      };
    },
    [v, epochs, report.regions, region, inPrint, lng, t],
  );
  return (
    <figure className="print-whole space-y-1">
      <figcaption className="text-xs font-medium">{t("history.chart_title", { allele: v.allele })}</figcaption>
      <EChart build={build} height={320} label={t("history.chart_title", { allele: v.allele })} className="max-w-3xl" />
      <p className="text-xs text-muted-foreground">
        {t(`history.chart_legend${region === WORLD ? "_world" : ""}${inPrint ? "_print" : ""}`, { region: regionName(region, t) })}
      </p>
    </figure>
  );
}

/// The chosen region, period by period (also in the printed report, where the chart has no tooltips).
function RegionTable({ v, report, region }: { v: HistoryVariant; report: HistoryReport; region: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const printing = React.useContext(InPrint);
  const cells = (v.aadr?.cells ?? []).filter((c) => c.region === region);
  const name = regionName(region, t);
  if (cells.length === 0) return <p className="text-xs text-muted-foreground">{t("history.no_region", { region: name })}</p>;
  return (
    <details className="rounded-md border p-2 text-xs" open={printing || undefined}>
      <summary className="cursor-pointer">{t("history.table_title", { region: name })}</summary>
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
            {report.epochs.map((e) => {
              const c = cells.find((x) => x.epoch === e.id);
              if (!c) return null;
              return (
                <tr key={e.id} className="border-t">
                  <td className="py-0.5 pr-3">
                    {cap(epochName(e, t, lng))} <span className="text-muted-foreground">({epochCalendar(e, t, lng)})</span>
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

function refsText(a: HistoryArrival): string {
  return a.references.map((r) => r.label.replace(/, [^,]+$/, "")).join("; ");
}

/// What the articles say of the arrival of the allele in one region, as a sentence.
function arrivalSentence(a: HistoryArrival, t: TFunction, lng: string): string {
  const base = { region: regionName(a.region, t), people: t(`history.people.${a.people}`), refs: refsText(a) };
  if (a.people === "hunter_gatherers") return t("history.arrival_before_farming", base);
  return a.year !== null ? t("history.arrival_line", { ...base, year: yearLabel(a.year, t, lng) }) : t("history.arrival_line_undated", base);
}

function StudyCard({ v, region, onGlobe }: { v: HistoryVariant; region: string; onGlobe?: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = regionName(region, t);
  const arrivals = v.arrivals ?? [];
  const here = arrivals.filter((a) => a.region === region);
  const others = arrivals.filter((a) => a.region !== region);
  const { carrier: first, rule } = firstOf(summaryOf(v, region));
  const anyCarrier = !!summaryOf(v, region)?.first;
  const score =
    region === WORLD
      ? arrivals.length
        ? [...new Set(arrivals.map((a) => regionName(a.region, t)))].join(", ")
        : t("history.arrival_none_world")
      : here.length
        ? here.map((a) => `${t(`history.people.${a.people}`)}${a.year !== null ? ` · ${t("history.around", { y: yearLabel(a.year, t, lng) })}` : a.people === "hunter_gatherers" ? ` · ${t("history.already_there")}` : ""}`).join("; ")
        : t("history.arrival_unknown");
  return (
    <ResultCard
      title={v.title}
      genes={[v.gene]}
      badges={
        <>
          <ReliabilityBadge r={v.study_reliability} />
          <Badge variant="outline">{t(`history.category.${v.category}`)}</Badge>
          {here.map((a) => (
            <Badge key={a.people} variant="secondary">
              {t(`history.people.${a.people}`)}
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
          scoreLabel: region === WORLD ? t("history.col_arrival_world") : t("history.col_arrival", { region: name }),
          score,
        },
      ]}
      details={
        <>
          <p className="text-xs">{v.history}</p>
          {here.map((a) => (
            <p key={a.people} className="text-xs font-medium">
              {arrivalSentence(a, t, lng)}
            </p>
          ))}
          {region !== WORLD && here.length === 0 && (
            <p className="text-xs">
              {t("history.arrival_from_aadr", { region: name })}{" "}
              {first
                ? t(rule ? "history.arrival_first_confirmed" : "history.arrival_first", { id: first.id, group: first.group, year: yearLabel(first.year, t, lng) })
                : rule && anyCarrier
                  ? t("history.arrival_unconfirmed")
                  : v.aadr?.found
                    ? t("history.arrival_no_carrier")
                    : t("history.arrival_not_in_aadr")}
            </p>
          )}
          {(region === WORLD ? arrivals : others).length > 0 && (
            <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
              {(region === WORLD ? arrivals : others).map((a) => (
                <li key={`${a.region}-${a.people}`}>{arrivalSentence(a, t, lng)}</li>
              ))}
            </ul>
          )}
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

/// Frequency of a group of populations, weighted by their people.
function pooled(pops: HistoryTodayPop[]): { freq: number; people: number } | null {
  const people = pops.reduce((s, p) => s + p.people, 0);
  if (people === 0) return null;
  return { freq: pops.reduce((s, p) => s + p.freq * p.people, 0) / people, people };
}

/// Continent of the 1000 Genomes sites table for a region (when the phased genotypes are not installed).
const CONTINENT: Record<string, string> = {
  iberia: "EUR",
  british_isles: "EUR",
  west_central_europe: "EUR",
  north_europe: "EUR",
  italy: "EUR",
  balkans: "EUR",
  east_europe: "EUR",
  south_asia: "SAS",
  east_asia: "EAS",
  southeast_asia: "EAS",
  west_central_africa: "AFR",
  east_africa: "AFR",
  southern_africa: "AFR",
  central_south_america: "AMR",
  world: "ALL",
};

/// Today, in one present-day base (1000 Genomes, HGDP or SGDP): the chosen region first.
function TodayCard({ v, tab, region, label }: { v: HistoryVariant; tab: "thousand_genomes" | "hgdp" | "sgdp"; region: string; label: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const printing = React.useContext(InPrint);
  const source = TODAY_SOURCE[tab]!;
  const name = regionName(region, t);
  const pops = (v.today?.pops ?? []).filter((p) => p.source === source);
  const here = region === WORLD ? pops : pops.filter((p) => p.region === region);
  const total = pooled(here);
  const cont = tab === "thousand_genomes" ? (v.today?.continents ?? null) : null;
  const contHere = cont?.find((x) => x[0] === CONTINENT[region]);
  const popName = (code: string) => t(`ancestry.pop.${code}`, { defaultValue: code });
  const headline = total
    ? t("history.today_headline", { region: name, allele: v.allele, pct: formatPercent(total.freq, lng, 0), n: formatNumber(total.people, lng), base: label })
    : contHere
      ? t("history.today_headline_continent", { region: name, allele: v.allele, pct: formatPercent(contHere[1], lng, 0), continent: t(`pop.${contHere[0].toLowerCase()}`) })
      : t("history.today_none", { region: name, base: label });
  // Every population of the base, the chosen region's first, then in the order of the regions.
  const order = (p: HistoryTodayPop) => (p.region === region ? -1 : p.region ? WORLD_REGIONS.findIndex((r) => r.id === p.region) : 99);
  const sorted = [...pops].sort((a, b) => order(a) - order(b) || a.code.localeCompare(b.code));
  return (
    <ResultCard
      title={v.title}
      genes={[v.gene]}
      headline={headline}
      rows={[{ genotype: v.genotype, variant: variantText(v, lng), scoreLabel: t("history.col_allele"), score: v.allele }]}
      details={
        <>
          {region !== WORLD && here.length > 0 && (
            <p className="text-xs">
              {t("history.today_pops", {
                region: name,
                list: here.map((p) => t("history.today_pop_item", { pop: popName(p.code), pct: formatPercent(p.freq, lng, 0), n: formatNumber(p.people, lng) })).join("; "),
              })}
            </p>
          )}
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
          {sorted.length > 0 && (
            <details className="rounded-md border p-2 text-xs" open={printing || undefined}>
              <summary className="cursor-pointer">{t("history.today_all", { base: label, n: sorted.length })}</summary>
              <div className="mt-1 overflow-x-auto">
                <table className="w-full">
                  <thead>
                    <tr className="text-left text-muted-foreground">
                      <th className="py-0.5 pr-3 font-normal">{t("history.col_population")}</th>
                      <th className="py-0.5 pr-3 font-normal">{t("history.col_region")}</th>
                      <th className="py-0.5 pr-3 font-normal">{t("history.col_freq")}</th>
                      <th className="py-0.5 pr-3 font-normal">{t("chart.people")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {sorted.map((p) => (
                      <tr key={p.code} className={`border-t ${p.region === region ? "font-medium" : ""}`}>
                        <td className="py-0.5 pr-3">
                          {popName(p.code)} <span className="text-muted-foreground">({p.code})</span>
                        </td>
                        <td className="py-0.5 pr-3">{p.region ? regionName(p.region, t) : t("history.region_mixed")}</td>
                        <td className="py-0.5 pr-3">{formatPercent(p.freq, lng, 0)}</td>
                        <td className="py-0.5 pr-3">{formatNumber(p.people, lng)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </details>
          )}
          <AlsoIn genes={[v.gene]} current={tab} />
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

/// The globe: the chosen allele in every place of the world with ancient genomes in the chosen
/// period, and the arrows of the peoples who brought it to the reference region according to the
/// articles (to every region with an article, for the whole world). It flies to the region.
function HistoryGlobe({ report, region, variantId, onVariant }: { report: HistoryReport; region: RegionChoice; variantId: string | null; onVariant: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const variants = report.variants.filter((v) => v.aadr?.found);
  const v = variants.find((x) => x.id === variantId) ?? variants[0];
  const epochs = report.epochs;
  const placeEpoch = (p: number) => report.places[p]?.epoch;
  const has = (id: string) => !!v?.aadr?.points.some((p) => placeEpoch(p[0]) === id);
  // The first period with data in the region, else anywhere.
  const inRegion = (id: string) => (v?.aadr?.cells ?? []).some((c) => c.region === region && c.epoch === id);
  const firstWithData = epochs.find((e) => inRegion(e.id))?.id ?? epochs.find((e) => has(e.id))?.id ?? epochs[0]?.id;
  const [epoch, setEpoch] = React.useState<string | null>(null);
  const [selected, setSelected] = React.useState<string | null>(null);
  const ep = epoch ?? firstWithData ?? null;
  const name = regionName(region, t);
  const points: GlobePoint[] = React.useMemo(() => {
    if (!v?.aadr || !ep) return [];
    return v.aadr.points
      .filter(([p]) => report.places[p]?.epoch === ep)
      .map(([p, n, freq]) => {
        const place = report.places[p];
        return {
          id: `p${p}`,
          lat: place.lat,
          lon: place.lon,
          label: place.groups.join(", "),
          detail: t("history.globe_point", { pct: formatPercent(freq, lng, 0), n: formatNumber(n, lng), region: regionName(place.region, t) }),
          color: freqColour(freq),
          size: 4 + Math.min(10, Math.sqrt(n) * 2.2),
        };
      });
  }, [v, ep, report.places, t, lng]);
  const arcs: GlobeArc[] = React.useMemo(() => {
    if (!v) return [];
    return (v.arrivals ?? [])
      .filter((a) => a.people !== "hunter_gatherers" && (region === WORLD || a.region === region))
      .map((a): GlobeArc | null => {
        const to = worldRegion(a.region);
        const from = report.peoples.find((x) => x.id === a.people)?.from;
        if (!to || !from) return null;
        return {
          id: `arc-${a.region}-${a.people}`,
          from,
          to: [to.lon, to.lat],
          color: PEOPLE_COLOURS[a.people] ?? "#f97316",
          label: a.year !== null
            ? t("history.globe_arc", { people: cap(t(`history.people.${a.people}`)), region: regionName(a.region, t), year: yearLabel(a.year, t, lng) })
            : t("history.globe_arc_undated", { people: cap(t(`history.people.${a.people}`)), region: regionName(a.region, t) }),
        };
      })
      .filter((a): a is GlobeArc => a !== null);
  }, [v, region, report.peoples, t, lng]);
  const centre = React.useMemo<[number, number]>(() => {
    const r = worldRegion(region);
    return r ? [r.lon, r.lat] : WORLD_VIEW;
  }, [region]);
  if (!v) return null;
  const e = epochs.find((x) => x.id === ep);
  const cell = (v.aadr?.cells ?? []).find((c) => c.region === region && c.epoch === ep);
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardDescription>{t("history.globe_intro")}</CardDescription>
        <div className="flex flex-wrap items-center gap-2 pt-1">
          <select
            className="h-9 rounded-md border bg-background px-2 text-sm"
            value={v.id}
            onChange={(ev) => {
              onVariant(ev.target.value);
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
        <div className="flex flex-wrap items-center gap-1 pt-1" role="group" aria-label={t("history.globe_epoch")}>
          <span className="mr-1 text-xs text-muted-foreground">{t("history.axis_years_ago")}:</span>
          {epochs.map((x) => (
            <button
              key={x.id}
              type="button"
              aria-pressed={ep === x.id}
              disabled={!has(x.id)}
              title={`${cap(epochName(x, t, lng))} (${epochCalendar(x, t, lng)})`}
              onClick={() => {
                setEpoch(x.id);
                setSelected(null);
              }}
              className={`rounded-md border px-2 py-1 text-xs transition-colors ${ep === x.id ? "border-primary bg-primary text-primary-foreground" : "hover:border-primary"} ${has(x.id) ? "" : "opacity-40"}`}
            >
              {epochShort(x, t, lng)}
            </button>
          ))}
        </div>
      </CardHeader>
      <CardContent className="space-y-2">
        <Globe points={points} arcs={arcs} selectedId={selected} onSelect={setSelected} height={440} center={centre} />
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
        {e && (
          <p className="text-xs">
            {cell
              ? t("history.globe_summary", { epoch: cap(epochName(e, t, lng)), range: epochCalendar(e, t, lng), region: name, pct: formatPercent(cell.freq, lng, 0), n: formatNumber(cell.n, lng), allele: v.allele })
              : t("history.globe_no_region", { epoch: cap(epochName(e, t, lng)), region: name })}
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
  const total = r.variants.length + r.unread.length;
  return (
    <>
      <CardHeader>
        <CardDescription>{t("history.coverage", { read: r.variants.length, total })}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {r.unread_titles.length > 0 && <p>{t("history.coverage_unread", { list: r.unread_titles.join("; ") })}</p>}
        <p>{t("history.coverage_aadr", { n: formatNumber(r.aadr_samples, lng) })}</p>
        <p>{t("history.coverage_regions")}</p>
        <p>{t("history.coverage_today")}</p>
        <p className="font-medium">{t("history.coverage_not_ancestry")}</p>
        <p>{t("history.coverage_sampling")}</p>
        {r.chip && <p className="text-muted-foreground">{t("history.coverage_chip")}</p>}
        {r.imputed_positions > 0 && <p className="text-muted-foreground">{t("history.coverage_imputed")}</p>}
      </CardContent>
    </>
  );
}

/// The whole analysis for the chosen region, base by base and level by level, for printing or
/// saving as PDF.
function HistoryPrint({ r, region, label }: { r: HistoryReport; region: string; label: (t: Tab) => string }) {
  const { t } = useTranslation();
  const vs = r.variants;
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
  const installed: Record<string, boolean> = { thousand_genomes: r.thousand_genomes_installed || r.panel_installed, hgdp: r.hgdp_installed, sgdp: r.sgdp_installed };
  return (
    <InPrint.Provider value={true}>
      <div className="print-only space-y-4">
        {section(
          label("aadr"),
          `${t("base_tab.aadr_history")} ${t("history.print_region", { region: regionName(region, t) })}`,
          <>
            <FirstRule variants={withAadr} region={region} />
            {RELIABILITY.map((rel) => {
              const l = withAadr.filter((v) => aadrReliability(v, region) === rel);
              return <React.Fragment key={rel}>{sub(t(`reliability.${rel}`), l.length, l.map((v) => <AadrCard key={v.id} v={v} report={r} region={region} onGlobe={() => {}} />))}</React.Fragment>;
            })}
          </>,
        )}
        {section(
          label("studies"),
          t("base_tab.history_studies"),
          RELIABILITY.map((rel) => {
            const l = vs.filter((v) => v.study_reliability === rel);
            return <React.Fragment key={rel}>{sub(t(`reliability.${rel}`), l.length, l.map((v) => <StudyCard key={v.id} v={v} region={region} />))}</React.Fragment>;
          }),
        )}
        {(["thousand_genomes", "hgdp", "sgdp"] as const).map((tab) => (
          <React.Fragment key={tab}>
            {section(
              label(tab),
              t(`base_tab.history_${tab}`),
              !installed[tab] ? (
                <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
              ) : (
                vs.filter((v) => v.today && (v.today.pops.some((p) => p.source === TODAY_SOURCE[tab]) || (tab === "thousand_genomes" && v.today.continents))).map((v) => <TodayCard key={v.id} v={v} tab={tab} region={region} label={label(tab)} />)
              ),
            )}
          </React.Fragment>
        ))}
        {section(
          label("genes"),
          t("base_tab.history_genes"),
          !r.genes_installed ? <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p> : r.genes.map((g) => <GeneLocCard key={g.symbol} g={g} report={r} />),
        )}
      </div>
    </InPrint.Provider>
  );
}
