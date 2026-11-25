// Haplogroups: the mother's line (mitochondria, PhyloTree Build 17) and the father's line (Y
// chromosome, YFull YTree placed with YBrowse), from the root of each tree to your branch,
// with the markers for and against each branch, a tree and a globe with where and when the
// main branches arose. Common skeleton: one tab per database, inside it Fiable / Con dudas /
// Poco fiable; everything else is a tag on the card. The imputation is only autosomal, so
// this section has a single "Analyse".
import * as React from "react";
import { useTranslation } from "react-i18next";
import * as echarts from "echarts/core";
import { TreeChart } from "echarts/charts";
import { Crosshair, MapPin } from "lucide-react";
import type { HaploBranch, HaploMarker, HaploReport, HaploTree, HaploYMarker, Reliability } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, InfoTip, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArc, type GlobePoint } from "@/components/Globe";
import { AadrCoverage, AadrPrint, AadrTab, aadrHas, aadrShown } from "@/pages/HaploAadr";
import { KG_TAB, KgCoverage, KgPrint, KgTab, kgHas, kgItems, kgNewBases } from "@/pages/HaplogroupsKg";

echarts.use([TreeChart]);

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "phylotree" | "yfull" | "ybrowse" | "aadr" | "kg";
const TABS: { tab: Tab; base: string; label: string }[] = [
  { tab: "phylotree", base: "phylotree", label: "PhyloTree" },
  { tab: "yfull", base: "yfull_ytree", label: "YFull" },
  { tab: "ybrowse", base: "ybrowse_snps", label: "YBrowse" },
  { tab: "aadr", base: "aadr_haplogroups", label: "AADR" },
  KG_TAB,
];

/// Name shown for a branch: YFull's root has no name, PhyloTree leaves some unnamed.
function branchLabel(b: { name: string; depth?: number; written?: string }, t: (k: string, o?: Record<string, unknown>) => string, kind: "mt" | "y"): string {
  if (b.name) return b.name === "mt-MRCA" ? t("haplo.root_mt") : b.name;
  if (kind === "y" && (b.depth ?? 0) === 0) return t("haplo.root_y");
  return t("haplo.unnamed", { muts: b.written ?? "" });
}

function ageText(a: { years: number; low: number | null; high: number | null } | null, lng: string, t: (k: string, o?: Record<string, unknown>) => string): string | null {
  if (!a) return null;
  const n = (x: number) => formatNumber(x, lng);
  return a.low != null && a.high != null ? t("haplo.years_ago_range", { n: n(a.years), low: n(a.low), high: n(a.high) }) : t("haplo.years_ago", { n: n(a.years) });
}

/// When a branch arose: the written age (mitochondria) or YFull's estimates (Y).
function whenText(b: HaploBranch, lng: string, t: (k: string, o?: Record<string, unknown>) => string): string | null {
  if (b.origin?.when) return b.origin.when;
  const parts = [];
  const f = ageText(b.formed, lng, t);
  const m = ageText(b.tmrca, lng, t);
  if (f) parts.push(t("haplo.formed", { when: f }));
  if (m) parts.push(t("haplo.tmrca", { when: m }));
  return parts.length ? parts.join(" · ") : null;
}

function matches(q: string, b: HaploBranch): boolean {
  if (!q) return true;
  return b.name.toLowerCase().includes(q) || b.markers.some((m) => m.name.toLowerCase().includes(q) || m.synonyms.some((s) => s.toLowerCase().includes(q)) || (m.rsid != null && `rs${m.rsid}` === q));
}

function markerMatches(q: string, m: HaploMarker): boolean {
  return !q || m.name.toLowerCase().includes(q) || m.synonyms.some((s) => s.toLowerCase().includes(q)) || (m.rsid != null && `rs${m.rsid}` === q);
}

export default function HaplogroupsPage() {
  const { t } = useTranslation();
  const { opened, setPage, bases, haplogroups: report, analyse: run, running, analysisErrors } = useApp();
  const busy = !!running.haplogroups;
  const printing = usePrinting();
  const err = analysisErrors.haplogroups;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<string>("phylotree");

  const needed = bases.filter((b) => b.source.id === "phylotree");
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const analyse = () => {
    if (!opened || !ready || busy) return;
    run("haplogroups", "normal");
  };

  const q = query.trim().toLowerCase();
  // A followed branch is `mt:<name>` or `y:<name>`: both trees use the same letters (M, N, R…).
  const mtPath = (report?.mt.path ?? []).slice(1).filter((b) => (!followed || followed === `mt:${b.name}`) && matches(q, b));
  const yPath = (report?.y.path ?? []).slice(1).filter((b) => (!followed || followed === `y:${b.name}`) && matches(q, b));
  const yMarkers = (report?.y_markers ?? []).filter((m) => (!followed || followed === `y:${m.branch}`) && markerMatches(q, m.marker));
  const showMtResult = !!report && report.mt.status === "ok" && (!followed || report.mt.path.some((b) => followed === `mt:${b.name}`)) && (!q || report.mt.haplogroup.toLowerCase().includes(q));
  const showYResult = !!report && report.y.status === "ok" && (!followed || report.y.path.some((b) => followed === `y:${b.name}`)) && (!q || report.y.haplogroup.toLowerCase().includes(q));
  const kgList = kgItems(report, followed, q, (p) => t(`ancestry.pop.${p}`, { defaultValue: p }));

  const label = (tab: Tab) => TABS.find((x) => x.tab === tab)!.label;
  const count = (tab: Tab): number => {
    switch (tab) {
      case "phylotree":
        return mtPath.length + (showMtResult ? 1 : 0);
      case "yfull":
        return yPath.length + (showYResult ? 1 : 0);
      case "ybrowse":
        return yMarkers.length;
      case "aadr":
        return report ? aadrShown(report, q, followed).length : 0;
      case "kg":
        return kgList.length;
    }
  };

  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const has = (g: string, tab: Tab): boolean => {
      if (!report) return false;
      if (tab === "phylotree") return report.mt.path.some((b) => g === `mt:${b.name}`);
      if (tab === "yfull") return report.y.path.some((b) => g === `y:${b.name}`);
      if (tab === "aadr") return aadrHas(report, g);
      if (tab === "kg") return kgHas(report, g);
      return (report.y_markers ?? []).some((m) => g === `y:${m.branch}`);
    };
    return { follow, tabsFor: (g: string) => TABS.filter((x) => has(g, x.tab)).map((x) => ({ tab: x.tab as string, label: x.label })) };
  }, [report, follow]);

  const optionalIds = ["yfull_ytree", "ybrowse_snps", "chain_grch37_38", "liftover_grch36", "aadr_haplogroups", KG_TAB.base];
  const newBases = report
    ? [...bases.filter(
        (b) =>
          b.current &&
          ((["yfull_ytree", "ybrowse_snps", "chain_grch37_38"].includes(b.source.id) && !report.bases_used.some((u) => u.id === b.source.id) && report.y.status === "missing_bases") ||
            (b.source.id === "aadr_haplogroups" && !report.aadr)),
      ), ...kgNewBases(bases, report)]
    : [];
  const build = opened?.summary.build;
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current && (b.source.id !== "liftover_grch36" || build === "GRCh36") && (b.source.id !== "chain_grch37_38" || build !== "GRCh38"));

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.haplogroups")}
        subtitle={t("haplo.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!report}
        highlight={newBases.length > 0}
        panelReady={false}
        onAnalyse={analyse}
        noImputation={t("haplo.no_imputation")}
      />
      <SectionIntro hasResults={!!report} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={null} panelReady={false} error={error} noImputation={t("haplo.no_imputation")} />

      {report && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("haplo.search")} />
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} text={followed ? t("haplo.following", { branch: followed.slice(followed.indexOf(":") + 1) }) : undefined} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {TABS.map(({ tab, base }) => {
                  const n = count(tab);
                  return (
                    <TabsTrigger key={tab} value={tab} tip={t(`tip.tab.${base}`)} className={followed && !n ? "opacity-50" : undefined}>
                      <Hl on={!!followed && n > 0}>{label(tab)}</Hl>
                      {followed && <Count n={n} />}
                    </TabsTrigger>
                  );
                })}
              </TabsList>

              <TabsContent value="phylotree" className="space-y-3">
                <TreeTab tree={report.mt} kind="mt" report={report} path={mtPath} showResult={showMtResult} />
              </TabsContent>

              <TabsContent value="yfull" className="space-y-3">
                <TreeTab tree={report.y} kind="y" report={report} path={yPath} showResult={showYResult} />
              </TabsContent>

              <TabsContent value="ybrowse" className="space-y-3">
                {report.y.status !== "ok" && report.y.status !== "no_data" ? (
                  <YStatus tree={report.y} />
                ) : (
                  <ReliabilityTabs
                    followed={!!followed}
                    count={(r) => yMarkers.filter((m) => m.reliability === r).length}
                    tip={(r) => t(`tip.rel.ybrowse.${r}`)}
                    render={(r) => (
                      <>
                        <PagedList items={yMarkers.filter((m) => m.reliability === r)} render={(m) => <YMarkerCard key={`${m.marker.pos}-${m.marker.name}-${m.marker.derived}`} m={m} />} />
                      </>
                    )}
                  />
                )}
              </TabsContent>

              <TabsContent value="aadr" className="space-y-3">
                <AadrTab report={report} query={q} followed={followed} />
              </TabsContent>

              <TabsContent value="kg" className="space-y-3">
                <KgTab report={report} items={kgList} followed={!!followed} />
              </TabsContent>
            </Tabs>
            {printing && <HaploPrint r={report} />}
            {printing && <AadrPrint report={report} />}
            {printing && (
              <div className="print-only">
                <KgPrint report={report} />
              </div>
            )}
          </FollowContext.Provider>

          <Fold title={t("haplo.coverage_title")}>
            <Coverage r={report} />
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {report.bases_used.map((u) => (
                <p key={u.id}>
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_haplo.${u.id}`, { defaultValue: t(`base_role.${u.id}`, { defaultValue: "" }) })}
                </p>
              ))}
              <p>
                <span className="font-medium">{t("haplo.origins_table")}</span>
                {": "}
                {t("base_role_haplo.origins")}
              </p>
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
function ReliabilityTabs({
  defaultValue = "good",
  followed,
  count,
  render,
  tip,
}: {
  defaultValue?: Reliability;
  followed: boolean;
  count: (r: Reliability) => number;
  render: (r: Reliability) => React.ReactNode;
  /** What each level means here, on hover. */
  tip?: (r: Reliability) => string;
}) {
  const { t } = useTranslation();
  return (
    <Tabs defaultValue={defaultValue}>
      <TabsList className="no-print">
        {RELIABILITY.map((r) => {
          const n = count(r);
          return (
            <TabsTrigger key={r} value={r} tip={tip ? tip(r) : t(`tip.level_tab.${r}`)}>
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

/// What a tree tab shows when there is no result: woman, missing bases, too few positions.
function YStatus({ tree }: { tree: HaploTree }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  if (tree.status === "female") return <p className="rounded-lg border border-dashed p-6 text-sm">{t("haplo.y_female")}</p>;
  if (tree.status === "unknown_build") return <p className="rounded-lg border border-dashed p-6 text-sm">{t("haplo.y_unknown_build")}</p>;
  if (tree.status === "no_data") return <p className="rounded-lg border border-dashed p-6 text-sm">{t("haplo.y_no_data", { n: tree.positions_read })}</p>;
  if (tree.status === "missing_bases") {
    return (
      <div className="space-y-3">
        <p className="text-sm">{t("haplo.y_missing")}</p>
        <p className="text-sm">{t("health.tab_needs_base")}</p>
        {tree.missing.map((id) => {
          const b = bases.find((x) => x.source.id === id);
          return b ? <BaseCard key={id} b={b} compact /> : null;
        })}
      </div>
    );
  }
  return null;
}

function TreeTab({ tree, kind, report, path, showResult }: { tree: HaploTree; kind: "mt" | "y"; report: HaploReport; path: HaploBranch[]; showResult: boolean }) {
  const { t } = useTranslation();
  const [selected, setSelected] = React.useState<string | null>(null);
  if (kind === "y" && tree.status !== "ok") return <YStatus tree={tree} />;
  if (tree.status !== "ok") return <p className="rounded-lg border border-dashed p-6 text-sm">{t("haplo.mt_no_data", { n: tree.positions_read })}</p>;
  return (
    <>
      <LineGlobe tree={tree} kind={kind} selected={selected} onSelect={setSelected} />
      <ReliabilityTabs
        defaultValue={tree.reliability}
        followed={false}
        count={(r) => path.filter((b) => b.reliability === r).length + (showResult && tree.reliability === r ? 1 : 0)}
        tip={(r) => t(`tip.rel.branches.${r}`)}
        render={(r) => (
          <>
            {showResult && tree.reliability === r && <ResultCardFor tree={tree} kind={kind} report={report} />}
            <PagedList
              items={path.filter((b) => b.reliability === r)}
              render={(b) => <BranchCard key={`${b.depth}-${b.name}`} b={b} kind={kind} last={b.depth === tree.path.length - 1} lifted={report.lifted} onMap={b.origin ? () => setSelected(b.name || "root") : undefined} />}
            />
          </>
        )}
      />
    </>
  );
}

/// The globe with the places of your line, in order, and the list of stops under it.
function LineGlobe({ tree, kind, selected, onSelect }: { tree: HaploTree; kind: "mt" | "y"; selected: string | null; onSelect: (id: string | null) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const stops = React.useMemo(() => tree.path.filter((b) => b.origin), [tree]);
  const points: GlobePoint[] = React.useMemo(
    () =>
      stops.map((b, i) => {
        const when = whenText(b, lng, t);
        const name = branchLabel(b, t, kind);
        return {
          id: b.name || "root",
          lat: b.origin!.lat,
          lon: b.origin!.lon,
          label: `${i + 1}. ${name} · ${b.origin!.place}`,
          detail: [when, b.origin!.story, `${t("haplo.source")}: ${b.origin!.source}`].filter(Boolean).join("\n"),
          color: i === stops.length - 1 ? "#ca8a04" : kind === "mt" ? "#be185d" : "#1d4ed8",
          size: i === stops.length - 1 ? 9 : 6,
        };
      }),
    [stops, lng, t, kind],
  );
  const arcs: GlobeArc[] = React.useMemo(
    () =>
      stops.slice(1).map((b, i) => ({
        id: `arc-${i}`,
        from: [stops[i].origin!.lon, stops[i].origin!.lat],
        to: [b.origin!.lon, b.origin!.lat],
        color: kind === "mt" ? "#db2777" : "#2563eb",
        label: branchLabel(b, t, kind),
      })),
    [stops, kind, t],
  );
  if (stops.length === 0) return null;
  const last = stops[stops.length - 1];
  return (
    <div className="space-y-2">
      <div className="grid gap-3 lg:grid-cols-[3fr_2fr]">
        <figure className="space-y-1">
          <FigureTitle title={t("haplo.globe_title")} tip={t("haplo.globe_tip")} />
          <Globe points={points} arcs={arcs} selectedId={selected} onSelect={onSelect} height={440} center={[last.origin!.lon, Math.max(-50, Math.min(50, last.origin!.lat))]} />
        </figure>
        <LineChart tree={tree} kind={kind} />
      </div>
      <ol className="no-print flex flex-wrap gap-1.5 text-xs">
        {stops.map((b, i) => (
          <li key={b.name || "root"}>
            <button
              className={`rounded border px-1.5 py-0.5 hover:border-primary hover:text-primary ${selected === (b.name || "root") ? "border-primary text-primary" : ""}`}
              onClick={() => onSelect(b.name || "root")}
            >
              {i + 1}. {branchLabel(b, t, kind)} · {b.origin!.place}
            </button>
          </li>
        ))}
      </ol>
    </div>
  );
}

/// The tree from the root to your branch, with the branches just below yours.
function LineChart({ tree, kind }: { tree: HaploTree; kind: "mt" | "y" }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const nextShown = tree.next.slice(0, 8);
  const build = React.useCallback(
    (c: ChartTheme) => {
      const colour = (r: Reliability) => (r === "good" ? c.good : r === "fair" ? c.fair : c.poor);
      type Node = { name: string; value: string; itemStyle: object; symbolSize: number; label?: object; children: Node[] };
      const leaves: Node[] = nextShown.map((n) => ({
        name: n.name,
        value: t("haplo.chart_next", { read: n.markers_read, total: n.markers_total, derived: n.derived, ancestral: n.ancestral }),
        itemStyle: { color: c.track, borderColor: c.muted },
        symbolSize: 6,
        label: { position: "bottom", rotate: -60, align: "left", verticalAlign: "middle", color: c.muted, fontSize: 9 },
        children: [],
      }));
      let node: Node | null = null;
      for (let i = tree.path.length - 1; i >= 0; i--) {
        const b = tree.path[i];
        const last = i === tree.path.length - 1;
        node = {
          name: branchLabel(b, t, kind),
          value: t("haplo.chart_branch", { derived: b.derived, ancestral: b.ancestral, total: b.markers_total }),
          itemStyle: { color: last ? c.you : colour(b.reliability), borderColor: last ? c.you : colour(b.reliability) },
          symbolSize: last ? 11 : 7,
          label: last ? { fontWeight: 600, color: c.text } : undefined,
          children: node ? [node] : last ? leaves : [],
        };
      }
      return {
        tooltip: c.print
          ? undefined
          : {
              trigger: "item",
              confine: true,
              ...c.tooltip,
              formatter: (x: { name: string; value: string }) => tooltipHtml(x.name, [[t("haplo.chart_markers"), x.value]]),
            },
        series: [
          {
            type: "tree",
            data: node ? [node] : [],
            orient: "TB",
            top: 12,
            bottom: nextShown.length ? 70 : 16,
            left: 12,
            right: 150,
            symbol: "circle",
            expandAndCollapse: false,
            initialTreeDepth: -1,
            roam: false,
            lineStyle: { color: alpha(c.muted, 0.6), width: 1.2, curveness: 0.4 },
            label: { position: "right", verticalAlign: "middle", align: "left", fontSize: 10, color: c.text, distance: 6 },
            leaves: { label: { position: "bottom", rotate: -60, align: "left", verticalAlign: "middle" } },
          },
        ],
      };
    },
    [tree, kind, t, nextShown],
  );
  const height = Math.max(260, tree.path.length * 20 + (nextShown.length ? 90 : 30));
  void lng;
  return (
    <figure className="space-y-1">
      <FigureTitle title={t("haplo.chart_title")} tip={t("haplo.chart_caption")} />
      <EChart build={build} height={height} label={t("haplo.chart_label")} />
      <p className="print-only text-xs text-muted-foreground">{t("haplo.chart_caption")}</p>
    </figure>
  );
}

/// The title of a figure, with what it shows on an «i» (on paper the page prints it in full).
function FigureTitle({ title, tip }: { title: string; tip: string }) {
  return (
    <figcaption className="flex items-center gap-1.5 text-sm font-medium">
      {title}
      <InfoTip text={tip} />
    </figcaption>
  );
}

function Reasons({ reasons }: { reasons: string[] }) {
  const { t } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`haplo.reason.${r}`)}</li>
      ))}
    </ul>
  );
}

function stateLabel(m: HaploMarker, t: (k: string) => string): string {
  const notes = [];
  if (m.unstable) notes.push(t("haplo.unstable"));
  if (m.reverted_later) notes.push(t("haplo.reverted_later"));
  if (m.recurrent) notes.push(t("haplo.recurrent"));
  return `${t(`haplo.state.${m.state}`)}${notes.length ? ` (${notes.join(", ")})` : ""}`;
}

/// Markers of a branch: what each one changes and what your file reads.
function MarkerTable({ markers, kind, lifted }: { markers: HaploMarker[]; kind: "mt" | "y"; lifted: boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const printing = usePrinting();
  const [all, setAll] = React.useState(false);
  if (markers.length === 0) return null;
  const shown = all || printing ? markers : markers.slice(0, 20);
  const colour = (m: HaploMarker) => (m.state === "derived" ? "text-good" : m.state === "ancestral" ? "text-poor" : "text-muted-foreground");
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <thead className="text-left text-muted-foreground">
          <tr>
            <th className="py-1 pr-3 font-normal">{t("haplo.col_marker")}</th>
            <th className="py-1 pr-3 font-normal">{kind === "mt" ? t("haplo.col_pos_mt") : t("haplo.col_pos_y")}</th>
            <th className="py-1 pr-3 font-normal">{t("haplo.col_change")}</th>
            <th className="py-1 pr-3 font-normal">{t("haplo.col_yours")}</th>
            <th className="py-1 font-normal">{t("haplo.col_state")}</th>
          </tr>
        </thead>
        <tbody>
          {shown.map((m) => (
            <tr key={`${m.pos}-${m.name}-${m.derived}`} className="border-t">
              <td className="py-1 pr-3 font-mono">
                {m.name}
                {m.synonyms.length > 0 && <span className="ml-1 font-sans text-muted-foreground">({m.synonyms.slice(0, 3).join(", ")})</span>}
              </td>
              <td className="py-1 pr-3 font-mono">
                {formatNumber(m.pos, lng)}
                {lifted && m.file_pos != null && <span className="ml-1 font-sans text-muted-foreground">({t("haplo.in_file", { pos: formatNumber(m.file_pos, lng) })})</span>}
                {m.rsid != null && <span className="ml-1 font-sans text-muted-foreground">rs{m.rsid}</span>}
              </td>
              <td className="py-1 pr-3 font-mono">
                {m.ancestral}→{m.derived}
              </td>
              <td className="py-1 pr-3 font-mono">{m.yours ?? "—"}</td>
              <td className={`py-1 ${colour(m)}`}>{stateLabel(m, t)}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {!printing && markers.length > 20 && (
        <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => setAll(!all)}>
          {all ? t("health.less") : t("health.more", { count: markers.length - 20 })}
        </Button>
      )}
    </div>
  );
}

function OriginBlock({ b, onMap }: { b: HaploBranch; onMap?: () => void }) {
  const { t, i18n } = useTranslation();
  const when = whenText(b, i18n.language, t);
  if (!b.origin && !when) return null;
  return (
    <div className="space-y-1 rounded-md border bg-muted/30 p-2 text-xs">
      {b.origin && (
        <p className="flex flex-wrap items-center gap-1">
          <MapPin className="size-3.5 text-primary" />
          <span className="font-medium">{b.origin.place}</span>
          {onMap && (
            <Button variant="link" size="sm" className="no-print h-auto px-1 text-xs" onClick={onMap}>
              {t("haplo.see_on_globe")}
            </Button>
          )}
        </p>
      )}
      {when && <p>{when}</p>}
      {b.origin && <p>{b.origin.story}</p>}
      {b.origin && (
        <p className="text-muted-foreground">
          {t("haplo.source")}: {b.origin.source}
        </p>
      )}
    </div>
  );
}

function BranchCard({ b, kind, last, lifted, onMap }: { b: HaploBranch; kind: "mt" | "y"; last: boolean; lifted: boolean; onMap?: () => void }) {
  const { t } = useTranslation();
  const name = branchLabel(b, t, kind);
  const tab = kind === "mt" ? "phylotree" : "yfull";
  return (
    <ResultCard
      title={b.name ? <BranchTitle label={name} followKey={`${kind}:${b.name}`} /> : name}
      mono
      badges={
        <>
          <ReliabilityBadge r={b.reliability} />
          <Badge variant="secondary">{t(kind === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}</Badge>
          {last && <Badge variant="outline">{t("haplo.your_branch")}</Badge>}
          {b.origin && <Badge variant="outline">{t("haplo.major_branch")}</Badge>}
        </>
      }
      subtitle={t("haplo.branch_sub", { depth: b.depth, children: b.children })}
      headline={
        b.markers_read === 0
          ? t(b.markers_total === 0 ? "haplo.branch_no_markers" : "haplo.branch_unread", { total: b.markers_total })
          : t("haplo.branch_headline", { read: b.markers_read, total: b.markers_total, derived: b.derived, ancestral: b.ancestral })
      }
      rows={[]}
      details={
        <>
          <OriginBlock b={b} onMap={onMap} />
          {kind === "mt" && b.written && (
            <p className="text-xs text-muted-foreground">
              {t("haplo.written")}: <span className="font-mono">{b.written}</span>
            </p>
          )}
          {kind === "y" && b.markers_total > b.markers.length && <p className="text-xs text-muted-foreground">{t("haplo.y_markers_unread", { count: b.markers_total - b.markers_read })}</p>}
          <MarkerTable markers={b.markers} kind={kind} lifted={lifted} />
          <Reasons reasons={b.reasons.map((r) => `branch_${r}`)} />
          {b.name && <AlsoIn genes={[`${kind}:${b.name}`]} current={tab} />}
        </>
      }
    />
  );
}

/// Your haplogroup: how far the file gets and why it stops there.
function ResultCardFor({ tree, kind, report }: { tree: HaploTree; kind: "mt" | "y"; report: HaploReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const lastBranch = tree.path[tree.path.length - 1];
  const major = tree.path.find((b) => b.name === tree.major && b.origin);
  const hidden = tree.next_total - tree.next.length;
  const lineNote = t(kind === "mt" ? "haplo.mother_line" : "haplo.father_line");
  const chipNote = t(kind === "mt" ? "haplo.chip_note_mt" : "haplo.chip_note_y");
  return (
    <ResultCard
      title={<Tip text={lineNote}>{t(kind === "mt" ? "haplo.result_title_mt" : "haplo.result_title_y", { hg: tree.haplogroup || branchLabel(lastBranch, t, kind) })}</Tip>}
      badges={
        <>
          <ReliabilityBadge r={tree.reliability} />
          <Badge variant="secondary">{t(kind === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}</Badge>
          {report.chip && (
            <Badge variant="outline" tip={chipNote}>
              {t("haplo.chip_badge")}
            </Badge>
          )}
        </>
      }
      subtitle={major ? t("haplo.result_major", { branch: branchLabel(major, t, kind), place: major.origin!.place }) : undefined}
      headline={t("haplo.result_headline", { for: tree.path_for, against: tree.path_against, read: formatNumber(tree.positions_read, lng) })}
      rows={[]}
      details={
        <>
          <p className="text-xs">{t(`haplo.stop.${tree.stop}`, { hg: tree.haplogroup })}</p>
          {tree.next.length > 0 && (
            <div className="overflow-x-auto">
              <p className="text-xs font-medium">{t("haplo.next_title")}</p>
              <table className="w-full text-xs">
                <thead className="text-left text-muted-foreground">
                  <tr>
                    <th className="py-1 pr-3 font-normal">{t("haplo.col_branch")}</th>
                    <th className="py-1 pr-3 font-normal">{t("haplo.col_markers")}</th>
                    <th className="py-1 pr-3 font-normal">{t("haplo.col_read")}</th>
                    <th className="py-1 pr-3 font-normal">{t("haplo.col_for")}</th>
                    <th className="py-1 font-normal">{t("haplo.col_against")}</th>
                  </tr>
                </thead>
                <tbody>
                  {tree.next.map((n) => (
                    <tr key={n.name} className="border-t">
                      <td className="py-1 pr-3 font-mono">{n.name}</td>
                      <td className="py-1 pr-3">{n.markers_total}</td>
                      <td className="py-1 pr-3">{n.markers_read}</td>
                      <td className="py-1 pr-3 text-good">{n.derived}</td>
                      <td className="py-1 text-poor">{n.ancestral}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              {hidden > 0 && <p className="text-xs text-muted-foreground">{t("haplo.next_more", { count: hidden })}</p>}
            </div>
          )}
          {/* On screen, on hover over the chip tag. */}
          {report.chip && <p className="print-only text-xs text-muted-foreground">{chipNote}</p>}
          {tree.alternatives.length > 0 && (
            <p className="text-xs text-muted-foreground">
              {t("haplo.alternatives", {
                list: tree.alternatives.map((a) => `${a.name}${a.under ? ` (${a.under})` : ""}: ${t("haplo.behind", { count: a.behind })}`).join(" · "),
              })}
            </p>
          )}
          {tree.unexplained_total > 0 && (
            <div className="text-xs">
              <p>{t(kind === "mt" ? "haplo.unexplained_mt" : "haplo.unexplained_y", { count: tree.unexplained_total })}</p>
              <p className="font-mono text-muted-foreground">
                {tree.unexplained.map((m) => m.name).join(" ")}
                {tree.unexplained_total > tree.unexplained.length ? " …" : ""}
              </p>
            </div>
          )}
          <Reasons reasons={tree.reasons} />
          {/* On screen, on hover over the title. */}
          <p className="print-only text-xs text-muted-foreground">{lineNote}</p>
        </>
      }
    />
  );
}

function YMarkerCard({ m }: { m: HaploYMarker }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const k = m.marker;
  return (
    <ResultCard
      title={k.name}
      mono
      badges={
        <>
          <ReliabilityBadge r={m.reliability} />
          <Badge variant="outline">{t(`haplo.fit_tag.${m.fit}`)}</Badge>
        </>
      }
      subtitle={k.synonyms.length ? t("haplo.also_named", { list: k.synonyms.join(", ") }) : undefined}
      headline={t(`haplo.fit.${m.fit}`, { branch: m.branch, name: k.name })}
      rows={[
        {
          genotype: k.yours ?? "—",
          zygosity: t(`haplo.state.${k.state}`),
          variant: `${k.name} · Y:${formatNumber(k.pos, lng)} (GRCh38)${k.file_pos != null ? ` · ${t("haplo.in_file", { pos: formatNumber(k.file_pos, lng) })}` : ""}${k.rsid != null ? ` · rs${k.rsid}` : ""}`,
          scoreLabel: t("haplo.col_change"),
          score: `${k.ancestral}→${k.derived}`,
        },
      ]}
      details={m.branch ? <FollowBranch branch={m.branch} /> : undefined}
    />
  );
}

/// The YFull branch of a marker: pressing it follows the branch in every tab.
function FollowBranch({ branch }: { branch: string }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap items-center gap-2 text-xs">
      <span className="text-muted-foreground">{t("haplo.yfull_branch")}:</span>
      <BranchTitle label={branch} followKey={`y:${branch}`} />
      <AlsoIn genes={[`y:${branch}`]} current="ybrowse" />
    </div>
  );
}

/// A branch name that follows the branch across the tabs when pressed.
function BranchTitle({ label, followKey }: { label: string; followKey: string }) {
  const { t } = useTranslation();
  const api = React.useContext(FollowContext);
  if (!api) return <span className="font-mono">{label}</span>;
  return (
    <button className="inline-flex items-center gap-1 font-mono hover:text-primary hover:underline" title={t("haplo.follow_this", { branch: label })} onClick={() => api.follow(followKey)}>
      {label}
      <Crosshair className="size-3.5 opacity-60" />
    </button>
  );
}

function Coverage({ r }: { r: HaploReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const c = r.coverage;
  const n = (x: number | undefined) => formatNumber(x ?? 0, lng);
  return (
    <CardContent className="space-y-2 pt-6 text-sm">
      <p>{t("haplo.cov_mt", { calls: n(c.mt_calls), read: n(r.mt.positions_read), total: n(r.mt.positions_total) })}</p>
      {c.mt_yoruba && <p className="text-muted-foreground">{t("haplo.cov_yoruba")}</p>}
      {(c.mt_turned ?? 0) > 0 && <p className="text-muted-foreground">{t("haplo.cov_turned", { count: c.mt_turned })}</p>}
      {c.mt_mixed > 0 && <p className="text-muted-foreground">{t("haplo.cov_mixed", { count: c.mt_mixed })}</p>}
      {r.y.status === "female" ? (
        <p>{t("haplo.cov_y_female")}</p>
      ) : (
        <p>{t("haplo.cov_y", { calls: n(c.y_calls), placed: n(c.y_placed), ybrowse: n(c.y_in_ybrowse), yfull: n(c.y_in_yfull) })}</p>
      )}
      {r.lifted && <p className="text-muted-foreground">{t("haplo.cov_lifted", { build: r.build })}</p>}
      {(c.y_turned ?? 0) > 0 && <p className="text-muted-foreground">{t("haplo.cov_turned_y", { count: c.y_turned })}</p>}
      {r.chip ? <p className="text-muted-foreground">{t("haplo.cov_chip")}</p> : <p className="text-muted-foreground">{t("haplo.cov_vcf")}</p>}
      <KgCoverage report={r} />
      <p className="text-muted-foreground">{t("haplo.cov_imputation")}</p>
      <p className="text-muted-foreground">{t("haplo.cov_not_found")}</p>
      <AadrCoverage report={r} />
    </CardContent>
  );
}

/// The whole analysis, base by base and level by level, for printing or saving as PDF.
function HaploPrint({ r }: { r: HaploReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const section = (title: string, intro: string, children: React.ReactNode) => (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{title}</h2>
      <p className="text-sm">{intro}</p>
      {children}
    </section>
  );
  const sub = (title: string, count: number, children: React.ReactNode) => (
    <div className="space-y-2">
      <h3 className="text-base font-semibold">
        {title} ({count})
      </h3>
      {count === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : children}
    </div>
  );
  const treeSection = (tree: HaploTree, kind: "mt" | "y", title: string, intro: string) =>
    section(
      title,
      intro,
      tree.status !== "ok" ? (
        kind === "y" ? <YStatus tree={tree} /> : <p className="text-sm">{t("haplo.mt_no_data", { n: tree.positions_read })}</p>
      ) : (
        <>
          <LineChart tree={tree} kind={kind} />
          {RELIABILITY.map((rel) => {
            const list = tree.path.slice(1).filter((b) => b.reliability === rel);
            const withResult = tree.reliability === rel;
            return (
              <React.Fragment key={rel}>
                {sub(
                  t(`reliability.${rel}`),
                  list.length + (withResult ? 1 : 0),
                  <>
                    {withResult && <ResultCardFor tree={tree} kind={kind} report={r} />}
                    {list.map((b) => (
                      <BranchCard key={`${b.depth}-${b.name}`} b={b} kind={kind} last={b.depth === tree.path.length - 1} lifted={r.lifted} />
                    ))}
                  </>,
                )}
              </React.Fragment>
            );
          })}
        </>
      ),
    );
  const markers = r.y_markers ?? [];
  return (
    <div className="print-only space-y-4">
      {treeSection(r.mt, "mt", "PhyloTree", t("base_tab.phylotree"))}
      {treeSection(r.y, "y", "YFull", t("base_tab.yfull_ytree"))}
      {section(
        "YBrowse",
        t("base_tab.ybrowse_snps"),
        r.y.status !== "ok" && r.y.status !== "no_data" ? (
          <YStatus tree={r.y} />
        ) : (
          RELIABILITY.map((rel) => {
            const list = markers.filter((m) => m.reliability === rel);
            return (
              <React.Fragment key={rel}>
                {sub(
                  t(`reliability.${rel}`),
                  list.length,
                  <table className="w-full text-xs">
                    <thead className="text-left">
                      <tr>
                        <th className="pr-2">{t("haplo.col_marker")}</th>
                        <th className="pr-2">{t("haplo.col_pos_y")}</th>
                        <th className="pr-2">{t("haplo.col_change")}</th>
                        <th className="pr-2">{t("haplo.col_yours")}</th>
                        <th className="pr-2">{t("haplo.col_branch")}</th>
                        <th>{t("haplo.col_fit")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {list.map((m) => (
                        <tr key={`${m.marker.pos}-${m.marker.name}-${m.marker.derived}`} className="border-t">
                          <td className="pr-2 font-mono">{m.marker.name}</td>
                          <td className="pr-2 font-mono">{formatNumber(m.marker.pos, lng)}</td>
                          <td className="pr-2 font-mono">
                            {m.marker.ancestral}→{m.marker.derived}
                          </td>
                          <td className="pr-2 font-mono">{m.marker.yours ?? "—"}</td>
                          <td className="pr-2 font-mono">{m.branch || "—"}</td>
                          <td>{t(`haplo.fit_tag.${m.fit}`)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>,
                )}
              </React.Fragment>
            );
          })
        ),
      )}
    </div>
  );
}
