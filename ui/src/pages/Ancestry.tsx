// Present-day ancestry: your mixture of reference populations and the populations you
// resemble most, against 1000 Genomes, HGDP and SGDP. Same skeleton as the other sections:
// one tab per database, inside them the reliability (Reliable / Doubtful / Unreliable); the
// kind of result (mixture component, closest population) is a tag. Above the tabs, the globe
// with the populations of the open tab.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { Crosshair, MapPin } from "lucide-react";
import type { AncestryComponent, AncestryPopulation, AncestryReference, AncestryReport, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobePoint } from "@/components/Globe";
import { BaseCard, family } from "@/pages/Bases";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "kg" | "hgdp" | "sgdp";
const TABS: Tab[] = ["kg", "hgdp", "sgdp"];
/// Database behind each tab.
const TAB_BASE: Record<Tab, string> = { kg: "imputation_panel", hgdp: "hgdp", sgdp: "sgdp" };
const TAB_NAME: Record<Tab, string> = { kg: "1000 Genomes", hgdp: "HGDP", sgdp: "SGDP" };
/// Closest populations shown as cards (all of them are on the globe and in the table).
const TOP_POPULATIONS = 10;
/// Components that speak of Spain: the regional warning stands out when they matter.
const SPAIN_COMPONENTS = ["kg_iberia", "hgdp_basque", "sgdp_iberia"];
const SPAIN_POPULATIONS = ["IBS", "Basque", "Spanish"];

/// Colour of each broad area, on the globe and in the charts.
export const CONTINENT_COLOUR: Record<string, string> = {
  europe: "#3b82f6",
  middle_east: "#f59e0b",
  africa: "#22c55e",
  south_asia: "#ec4899",
  central_asia: "#eab308",
  east_asia: "#ef4444",
  siberia: "#6366f1",
  america: "#a855f7",
  oceania: "#14b8a6",
  other: "#94a3b8",
};

const colour = (continent: string) => CONTINENT_COLOUR[continent] ?? CONTINENT_COLOUR.other;

/// Name of a population of any reference: translated if known, else the reference's code
/// made readable (`Khomani_San` -> "Khomani San", `BergamoItalian` -> "Bergamo Italian").
export function popName(code: string, t: TFunction): string {
  const plain = code.replace(/_/g, " ").replace(/([a-z])([A-Z])/g, "$1 $2");
  return t(`ancestry.pop.${code}`, { defaultValue: plain });
}

function compName(code: string, t: TFunction): string {
  return t(`ancestry.comp.${code}`, { defaultValue: code });
}

function pct(x: number, lng: string): string {
  return formatPercent(x, lng, x > 0 && x < 0.1 ? 1 : 0);
}

/// "41 % (37–45 %)".
function shareText(c: AncestryComponent, lng: string): string {
  return c.high > 0 ? `${pct(c.share, lng)} (${pct(c.low, lng).replace(/\s*%$/, "")}–${pct(c.high, lng)})` : pct(c.share, lng);
}

/// Components you have something of, the largest first.
function present(r: AncestryReference): AncestryComponent[] {
  return [...(r.components ?? [])].filter((c) => c.share > 0).sort((a, b) => b.share - a.share);
}

/// Shares added up by broad area.
function continents(r: AncestryReference): { code: string; share: number }[] {
  const m = new Map<string, number>();
  for (const c of r.components ?? []) m.set(c.continent, (m.get(c.continent) ?? 0) + c.share);
  return [...m.entries()].map(([code, share]) => ({ code, share })).filter((x) => x.share >= 0.005).sort((a, b) => b.share - a.share);
}

/// One result of a tab: a mixture component or one of the closest populations.
type Item = { kind: "component"; c: AncestryComponent } | { kind: "population"; p: AncestryPopulation };

function items(r: AncestryReference): Item[] {
  return [
    ...present(r).map((c) => ({ kind: "component" as const, c })),
    // Without positions in common every population is equally (un)alike: no cards.
    ...(r.sites > 0 ? (r.populations ?? []).slice(0, TOP_POPULATIONS) : []).map((p) => ({ kind: "population" as const, p })),
  ];
}

const itemReliability = (x: Item) => (x.kind === "component" ? x.c.reliability : x.p.reliability);
const itemContinent = (x: Item) => (x.kind === "component" ? x.c.continent : x.p.continent);

export default function AncestryPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, ancestry, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.ancestry;
  const printing = usePrinting();
  const imputing = running.ancestry === "imputed" ? imputingAll : null;
  const err = analysisErrors.ancestry;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<Tab>("kg");
  const [selected, setSelected] = React.useState<string | null>(null);
  const globeRef = React.useRef<HTMLDivElement>(null);

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const refIds = TABS.map((x) => TAB_BASE[x]);
  const neededIds = [...refIds, ...(liftId ? [liftId] : [])];
  const needed = bases.filter((b) => neededIds.includes(b.source.id));
  const current = (id: string) => !!bases.find((b) => b.source.id === id)?.current;
  // Any one reference is enough; files on another build also need their equivalences.
  const ready = refIds.some(current) && (!liftId || current(liftId));
  const panelReady = current("imputation_panel");
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("ancestry", mode);
  };
  const newBases = ancestry
    ? bases.filter((b) => b.current && neededIds.includes(b.source.id) && !(ancestry.bases_used ?? []).some((u) => u.id === b.source.id))
    : [];

  const refOf = (tab: Tab) => ancestry?.references?.find((r) => r.tab === tab) ?? null;
  const q = query.trim().toLowerCase();
  const matches = (x: Item) => {
    if (followed && itemContinent(x) !== followed) return false;
    if (!q) return true;
    const names =
      x.kind === "component"
        ? [x.c.code, compName(x.c.code, t), ...x.c.pops, ...x.c.pops.map((p) => popName(p, t))]
        : [x.p.code, popName(x.p.code, t), x.p.region, x.p.component ? compName(x.p.component, t) : ""];
    return names.some((n) => n.toLowerCase().includes(q)) || t(`ancestry.continent.${itemContinent(x)}`).toLowerCase().includes(q);
  };
  const shown = (tab: Tab) => {
    const r = refOf(tab);
    return r ? items(r).filter(matches) : [];
  };
  const follow = React.useCallback((code: string, tab?: string) => {
    setFollowed(code);
    if (tab) setTopTab(tab as Tab);
  }, []);
  // A broad area can be followed across the three references.
  const followApi = React.useMemo(
    () => ({
      follow,
      tabsFor: (code: string) => TABS.filter((tab) => refOf(tab) && items(refOf(tab)!).some((x) => itemContinent(x) === code)).map((tab) => ({ tab, label: TAB_NAME[tab] })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [ancestry, follow],
  );
  const showOnGlobe = (id: string) => {
    setSelected(id);
    globeRef.current?.scrollIntoView({ behavior: "smooth", block: "start" });
  };
  const active = refOf(topTab);
  const spain = (ancestry?.references ?? []).some(
    (r) => present(r).some((c) => SPAIN_COMPONENTS.includes(c.code) && c.share >= 0.1) || (r.populations ?? []).slice(0, 5).some((p) => SPAIN_POPULATIONS.includes(p.code)),
  );

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.ancestry")}
        subtitle={t("ancestry.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!ancestry}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!ancestry} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {ancestry && (
        <>
          {spain && <SpainNote />}
          <div ref={globeRef} className="no-print space-y-2">
            <Globe
              points={active ? globePoints(active, t, lng) : []}
              selectedId={selected}
              onSelect={setSelected}
              height={440}
            />
            <GlobeLegend r={active} />
          </div>
          <SearchBox value={query} onChange={setQuery} placeholder={t("ancestry.search")} />
          <FollowBanner gene={followed} text={followed ? t("ancestry.following", { name: t(`ancestry.continent.${followed}`) }) : undefined} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={(v) => setTopTab(v as Tab)} className="no-print">
              <TabsList className="no-print">
                {TABS.map((tab) => {
                  const n = shown(tab).length;
                  return (
                    <TabsTrigger key={tab} value={tab} className={followed && n === 0 ? "opacity-50" : undefined}>
                      <Hl on={!!followed && n > 0}>{TAB_NAME[tab]}</Hl>
                      {refOf(tab) && <Count n={n} />}
                    </TabsTrigger>
                  );
                })}
              </TabsList>
              {TABS.map((tab) => (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  <BaseTab tab={tab} r={refOf(tab)} list={shown(tab)} followed={followed} onFollow={follow} onShow={showOnGlobe} />
                </TabsContent>
              ))}
            </Tabs>
          </FollowContext.Provider>
          {printing && <AncestryPrint report={ancestry} />}

          <Fold title={t("ancestry.coverage_title")}>
            <CardHeader>
              <CardDescription>{t("ancestry.coverage_intro")}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              <CoverageTable report={ancestry} />
              <p>{t("ancestry.spain_body")}</p>
              <p>{t("ancestry.not_origin")}</p>
              <p>{t("ancestry.chip_note")}</p>
              {ancestry.imputed_positions === 0 && panelReady && <p>{t("ancestry.imputation_hint")}</p>}
              {ancestry.imputed_positions > 0 && <p>{t("ancestry.imputed_note")}</p>}
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {(ancestry.bases_used ?? []).map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`base_name.${u.id}`)}</span> <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_ancestry.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              {TABS.filter((tab) => !refOf(tab)).map((tab) => (
                <p key={tab} className="text-muted-foreground">
                  {t("ancestry.missing_base", { name: t(`base_name.${TAB_BASE[tab]}`) })}
                </p>
              ))}
              <Button variant="link" size="sm" className="no-print h-auto" onClick={() => setPage("bases")}>
                {t("nav.bases")}
              </Button>
            </CardContent>
          </Fold>
          <p className="text-xs text-muted-foreground">{t("ancestry.sources_note")}</p>
        </>
      )}
    </div>
  );
}

/// The populations of one reference on the globe: colour by broad area, size by your share
/// of their component.
function globePoints(r: AncestryReference, t: TFunction, lng: string): GlobePoint[] {
  const share = new Map((r.components ?? []).map((c) => [c.code, c]));
  const n = (r.populations ?? []).length;
  return (r.populations ?? [])
    .filter((p) => p.lat !== null && p.lon !== null)
    .map((p) => {
      const c = p.component ? share.get(p.component) : undefined;
      const s = c?.share ?? 0;
      const lines = [
        c ? t("ancestry.globe_component", { name: compName(c.code, t), pct: pct(c.share, lng) }) : t("ancestry.globe_no_component"),
        t("ancestry.globe_rank", { rank: p.rank, total: n }),
        t("ancestry.people", { count: p.samples, n: formatNumber(p.samples, lng) }),
      ];
      return {
        id: p.code,
        lat: p.lat as number,
        lon: p.lon as number,
        label: popName(p.code, t),
        detail: lines.join("\n"),
        color: colour(p.continent),
        size: 4 + 14 * Math.sqrt(s),
      };
    })
    .sort((a, b) => a.size - b.size);
}

function GlobeLegend({ r }: { r: AncestryReference | null }) {
  const { t, i18n } = useTranslation();
  if (!r) return null;
  const areas = continents(r);
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground">
      <span>{t("ancestry.globe_legend")}</span>
      {areas.map((a) => (
        <span key={a.code} className="inline-flex items-center gap-1">
          <span className="inline-block size-2.5 rounded-full" style={{ background: colour(a.code) }} />
          {t(`ancestry.continent.${a.code}`)} {pct(a.share, i18n.language)}
        </span>
      ))}
    </div>
  );
}

function SpainNote() {
  const { t } = useTranslation();
  return (
    <div className="rounded-lg border border-fair/50 bg-fair/10 p-3 text-sm">
      <p className="font-medium">{t("ancestry.spain_title")}</p>
      <p>{t("ancestry.spain_body")}</p>
    </div>
  );
}

/// One reference: what it is, your mixture and the cards by reliability.
function BaseTab({
  tab,
  r,
  list,
  followed,
  onFollow,
  onShow,
}: {
  tab: Tab;
  r: AncestryReference | null;
  list: Item[];
  followed: string | null;
  onFollow: (code: string) => void;
  onShow: (id: string) => void;
}) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === TAB_BASE[tab]);
  if (!r) {
    return (
      <>
        <p className="text-sm text-muted-foreground">{t(`ancestry.tab.${tab}`)}</p>
        <p className="text-sm">{t("health.tab_needs_base")}</p>
        {base && <BaseCard b={base} compact />}
      </>
    );
  }
  return (
    <>
      <p className="text-sm text-muted-foreground">{t(`ancestry.tab.${tab}`)}</p>
      <MixtureCard r={r} />
      {/* Opens on the first level with results. */}
      <Tabs defaultValue={RELIABILITY.find((rel) => list.some((x) => itemReliability(x) === rel)) ?? "good"}>
        <TabsList className="no-print">
          {RELIABILITY.map((rel) => {
            const n = list.filter((x) => itemReliability(x) === rel).length;
            return (
              <TabsTrigger key={rel} value={rel}>
                <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
              </TabsTrigger>
            );
          })}
        </TabsList>
        {RELIABILITY.map((rel) => (
          <TabsContent key={rel} value={rel} className="space-y-3">
            <p className="text-sm text-muted-foreground">{t(`ancestry.rel_intro.${rel}`)}</p>
            {list.some((x) => itemReliability(x) === rel && x.kind === "population") && <p className="text-xs text-muted-foreground">{t("ancestry.distance_help")}</p>}
            <PagedList items={list.filter((x) => itemReliability(x) === rel)} render={(x) => <ItemCard key={key(x)} x={x} r={r} tab={tab} onFollow={onFollow} onShow={onShow} />} />
          </TabsContent>
        ))}
      </Tabs>
    </>
  );
}

const key = (x: Item) => (x.kind === "component" ? `c-${x.c.code}` : `p-${x.p.code}`);

function ItemCard(props: { x: Item; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  return props.x.kind === "component" ? <ComponentCard c={props.x.c} {...props} /> : <PopulationCard p={props.x.p} {...props} />;
}

/// The broad area as a tag that follows it across the references.
function AreaTag({ code, onFollow }: { code: string; onFollow: (code: string) => void }) {
  const { t } = useTranslation();
  const name = t(`ancestry.continent.${code}`);
  return (
    <button
      className="inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-xs hover:border-primary hover:text-primary"
      title={t("ancestry.follow_this", { name })}
      onClick={() => onFollow(code)}
    >
      <span className="inline-block size-2 rounded-full" style={{ background: colour(code) }} />
      {name}
      <Crosshair className="no-print size-3 opacity-60" />
    </button>
  );
}

function Reasons({ list }: { list: string[] }) {
  const { t } = useTranslation();
  if (list.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {list.map((x) => (
        <li key={x}>{t(`ancestry.reason.${x}`)}</li>
      ))}
    </ul>
  );
}

function ShowButton({ id, onShow }: { id: string; onShow: (id: string) => void }) {
  const { t } = useTranslation();
  return (
    <Button variant="link" size="sm" className="no-print h-auto" onClick={() => onShow(id)}>
      <MapPin /> {t("ancestry.show_on_globe")}
    </Button>
  );
}

function ComponentCard({ c, r, tab, onFollow, onShow }: { c: AncestryComponent; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  // On the globe, the most alike population of the component.
  const best = (r.populations ?? []).find((p) => c.pops.includes(p.code) && p.lat !== null);
  return (
    <ResultCard
      title={compName(c.code, t)}
      badges={
        <>
          <ReliabilityBadge r={c.reliability} />
          <Badge variant="secondary">{t("ancestry.kind.component")}</Badge>
          <AreaTag code={c.continent} onFollow={onFollow} />
          {c.from_mixed && <Badge variant="outline">{t("ancestry.from_mixed_tag")}</Badge>}
        </>
      }
      subtitle={<span className="text-muted-foreground">{c.pops.map((p) => popName(p, t)).join(" · ")}</span>}
      headline={t("ancestry.component_headline", { pct: pct(c.share, lng), low: pct(c.low, lng), high: pct(c.high, lng) })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-xs sm:grid-cols-4">
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.share")}</dt>
              <dd>{pct(c.share, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.interval")}</dt>
              <dd>
                {pct(c.low, lng)} – {pct(c.high, lng)}
              </dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.people")}</dt>
              <dd>{formatNumber(c.samples, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.positions")}</dt>
              <dd>{formatNumber(r.sites, lng)}</dd>
            </div>
          </dl>
          {c.from_mixed && <p className="text-xs text-muted-foreground">{t("ancestry.from_mixed_note")}</p>}
          <Reasons list={c.reasons} />
          {best && <ShowButton id={best.code} onShow={onShow} />}
          <AlsoIn genes={[c.continent]} current={tab} />
        </>
      }
    />
  );
}

function PopulationCard({ p, r, tab, onFollow, onShow }: { p: AncestryPopulation; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const total = (r.populations ?? []).length;
  const dec = (x: number) => new Intl.NumberFormat(lng, { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(x);
  return (
    <ResultCard
      title={popName(p.code, t)}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary">{t("ancestry.kind.population")}</Badge>
          <AreaTag code={p.continent} onFollow={onFollow} />
          {p.mixed && <Badge variant="outline">{t("ancestry.mixed_tag")}</Badge>}
        </>
      }
      subtitle={
        <span className="text-muted-foreground">
          {p.component ? compName(p.component, t) : t(`ancestry.continent.${p.continent}`)} · {t("ancestry.people", { count: p.samples, n: formatNumber(p.samples, lng) })}
        </span>
      }
      headline={p.rank === 1 ? t("ancestry.population_first", { total }) : t("ancestry.population_headline", { rank: p.rank, total, d: dec(p.distance) })}
      rows={[]}
      details={
        <>
          <Reasons list={p.reasons} />
          {p.lat !== null && <ShowButton id={p.code} onShow={onShow} />}
          <AlsoIn genes={[p.continent]} current={tab} />
        </>
      }
    />
  );
}

/// Your mixture in one reference: a bar per component with its 95 % interval.
function MixtureCard({ r }: { r: AncestryReference }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const comps = present(r);
  const top = comps[0];
  const build = React.useCallback(
    (c: ChartTheme) => {
      type Api = { value: (i: number) => number; coord: (v: number[]) => number[] };
      return {
        grid: { left: 190, right: 120, top: 8, bottom: 24 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        xAxis: {
          type: "value",
          min: 0,
          max: 1,
          interval: 0.25,
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => formatPercent(v, lng, 0) },
          axisLine: { show: false },
          axisTick: { show: false },
          splitLine: { lineStyle: { color: c.axis } },
        },
        yAxis: [
          {
            type: "category",
            inverse: true,
            data: comps.map((x) => compName(x.code, t)),
            axisLabel: { color: c.text, fontSize: 11, width: 180, overflow: "truncate" },
            axisLine: { show: false },
            axisTick: { show: false },
          },
          {
            type: "category",
            inverse: true,
            position: "right",
            data: comps.map((x) => shareText(x, lng)),
            axisLabel: { color: c.muted, fontSize: 10 },
            axisLine: { show: false },
            axisTick: { show: false },
          },
        ],
        series: [
          {
            type: "bar",
            barWidth: 14,
            data: comps.map((x) => ({ value: x.share, itemStyle: { color: colour(x.continent) } })),
            tooltip: {
              formatter: (x: { dataIndex: number }) => {
                const p = comps[x.dataIndex];
                return tooltipHtml(compName(p.code, t), [
                  [t("ancestry.col.share"), formatPercent(p.share, lng, 1)],
                  [t("ancestry.col.interval"), `${formatPercent(p.low, lng, 1)} – ${formatPercent(p.high, lng, 1)}`],
                  [t("ancestry.col.people"), formatNumber(p.samples, lng)],
                ]);
              },
            },
          },
          {
            type: "custom",
            silent: true,
            data: comps.map((x, i) => [i, x.low, x.high]),
            renderItem: (_: unknown, api: Api) => {
              const y = api.value(0);
              const p0 = api.coord([api.value(1), y]);
              const p1 = api.coord([api.value(2), y]);
              const h = 5;
              const style = { stroke: c.text, lineWidth: 1.2 };
              return {
                type: "group",
                children: [
                  { type: "line", shape: { x1: p0[0], y1: p0[1], x2: p1[0], y2: p1[1] }, style },
                  { type: "line", shape: { x1: p0[0], y1: p0[1] - h, x2: p0[0], y2: p0[1] + h }, style },
                  { type: "line", shape: { x1: p1[0], y1: p1[1] - h, x2: p1[0], y2: p1[1] + h }, style },
                ],
              };
            },
          },
        ],
      };
    },
    [comps, lng, t],
  );
  return (
    <Card className="print-break">
      <CardHeader className="pb-2">
        <CardTitle className="flex flex-wrap items-center gap-2">
          {t("ancestry.mixture_title", { base: TAB_NAME[r.tab] ?? r.tab })}
          {top && <Badge variant="secondary">{t("ancestry.mostly", { name: compName(top.code, t), pct: pct(top.share, lng) })}</Badge>}
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {r.sites > 0 ? (
          <>
            <p>
              {t("ancestry.mixture_desc", {
                n: formatNumber(r.sites, lng),
                kb: formatNumber(r.spacing / 1000, lng),
                on_chromosomes: t("ancestry.on_chromosomes", { count: r.chromosomes }),
                people: formatNumber(r.people, lng),
                pops: formatNumber((r.populations ?? []).length, lng),
              })}
            </p>
            <p className="text-xs">
              {continents(r)
                .map((a) => `${t(`ancestry.continent.${a.code}`)} ${pct(a.share, lng)}`)
                .join(" · ")}
            </p>
            {comps.length > 0 && <EChart build={build} height={comps.length * 28 + 32} label={t("ancestry.chart_label")} className="max-w-3xl" />}
            <p className="text-xs text-muted-foreground">{t("ancestry.interval_note")}</p>
            {r.deduced_sites > 0 && <p className="text-xs text-muted-foreground">{t("ancestry.deduced_sites", { n: formatNumber(r.deduced_sites, lng) })}</p>}
          </>
        ) : (
          <p>{t("ancestry.no_sites")}</p>
        )}
        <p className="text-xs text-muted-foreground">{t("ancestry.not_origin")}</p>
      </CardContent>
    </Card>
  );
}

function CoverageTable({ report }: { report: AncestryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <thead>
          <tr className="text-left text-muted-foreground">
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.base")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.positions")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.deduced")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.chromosomes")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.people")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.populations")}</th>
          </tr>
        </thead>
        <tbody>
          {(report.references ?? []).map((r) => (
            <tr key={r.tab} className="border-t">
              <td className="py-1 pr-3">{TAB_NAME[r.tab] ?? r.tab}</td>
              <td className="py-1 pr-3">{formatNumber(r.sites, lng)}</td>
              <td className="py-1 pr-3">{formatNumber(r.deduced_sites, lng)}</td>
              <td className="py-1 pr-3">{r.chromosomes}</td>
              <td className="py-1 pr-3">{formatNumber(r.people, lng)}</td>
              <td className="py-1 pr-3">{formatNumber((r.populations ?? []).length, lng)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/// Every population of a reference, the most alike first (printed report).
function PopulationTable({ r }: { r: AncestryReference }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const dec = (x: number) => new Intl.NumberFormat(lng, { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(x);
  return (
    <table className="w-full text-xs">
      <thead>
        <tr className="text-left text-muted-foreground">
          <th className="py-1 pr-3 font-normal">#</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.population")}</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.component")}</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.people")}</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.distance")}</th>
        </tr>
      </thead>
      <tbody>
        {(r.populations ?? []).map((p) => (
          <tr key={p.code} className="border-t">
            <td className="py-0.5 pr-3">{p.rank}</td>
            <td className="py-0.5 pr-3">{popName(p.code, t)}</td>
            <td className="py-0.5 pr-3">{p.component ? compName(p.component, t) : "—"}</td>
            <td className="py-0.5 pr-3">{formatNumber(p.samples, lng)}</td>
            <td className="py-0.5 pr-3">{dec(p.distance)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/// The whole analysis, reference by reference and level by level, for printing or PDF.
function AncestryPrint({ report }: { report: AncestryReport }) {
  const { t, i18n } = useTranslation();
  return (
    <div className="print-only space-y-4">
      {TABS.map((tab) => {
        const r = (report.references ?? []).find((x) => x.tab === tab);
        return (
          <section key={tab} className="space-y-3 pt-4">
            <h2 className="border-b pb-1 text-xl font-semibold">{TAB_NAME[tab]}</h2>
            <p className="text-sm">{t(`ancestry.tab.${tab}`)}</p>
            {!r ? (
              <p className="text-sm text-muted-foreground">{t("ancestry.missing_base", { name: t(`base_name.${TAB_BASE[tab]}`) })}</p>
            ) : (
              <>
                <Globe points={globePoints(r, t, i18n.language)} height={420} />
                <MixtureCard r={r} />
                {RELIABILITY.map((rel) => {
                  const list = items(r).filter((x) => itemReliability(x) === rel);
                  return (
                    <div key={rel} className="space-y-2">
                      <h3 className="text-base font-semibold">
                        {t(`reliability.${rel}`)} ({list.length})
                      </h3>
                      {list.length === 0 ? (
                        <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
                      ) : (
                        list.map((x) => <ItemCard key={key(x)} x={x} r={r} tab={tab} onFollow={() => {}} onShow={() => {}} />)
                      )}
                    </div>
                  );
                })}
                <h3 className="text-base font-semibold">{t("ancestry.all_populations")}</h3>
                <PopulationTable r={r} />
              </>
            )}
          </section>
        );
      })}
      <div className="print-break space-y-2 text-sm">
        <p>{t("ancestry.spain_body")}</p>
        <p>{t("ancestry.not_origin")}</p>
      </div>
    </div>
  );
}
