// Ancient populations (AADR): the three-component model of European prehistory and the
// ancient groups and people most like you, on a globe with their date and place. The page
// follows the common skeleton: one tab per database (here only the AADR gives results),
// inside it Fiable / Con dudas / Poco fiable; the AADR quality and the period are tags.
// Reports saved by older versions must keep working: every field read here exists since
// the first version of the section, and new ones must be optional.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink, MapPin } from "lucide-react";
import type { AncientComponents, AncientGroup, AncientPerson, AncientReport, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { family } from "@/pages/Bases";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArc, type GlobePoint } from "@/components/Globe";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
const PERIODS = ["upper_paleolithic", "mesolithic", "neolithic", "chalcolithic", "bronze_age", "iron_age", "roman", "late_antiquity", "medieval", "modern"];
/// One colour per period, oldest (cold) to newest (warm).
const PERIOD_COLOURS: Record<string, string> = {
  upper_paleolithic: "#6366f1",
  mesolithic: "#0ea5e9",
  neolithic: "#14b8a6",
  chalcolithic: "#22c55e",
  bronze_age: "#eab308",
  iron_age: "#f97316",
  roman: "#ef4444",
  late_antiquity: "#db2777",
  medieval: "#a855f7",
  modern: "#64748b",
};
const COMPONENT_COLOURS: Record<string, string> = { whg: "#0ea5e9", anatolia_n: "#22c55e", steppe: "#f59e0b" };

/// Years before 1950 as a calendar year: "1650 a. C." / "820 d. C.".
function calendar(bp: number, t: (k: string, o?: Record<string, unknown>) => string, lng: string): string {
  const year = 1950 - bp;
  const step = Math.abs(year) > 3000 ? 50 : 10;
  const rounded = Math.max(1, Math.round(Math.abs(year <= 0 ? 1 - year : year) / step) * step);
  return t(year <= 0 ? "ancient.bce" : "ancient.ce", { year: formatNumber(rounded, lng) });
}

function useRegion() {
  const { i18n } = useTranslation();
  return React.useMemo(() => {
    let names: Intl.DisplayNames | null = null;
    try {
      names = new Intl.DisplayNames([i18n.language], { type: "region" });
    } catch {
      names = null;
    }
    return (code: string | null, fallback: string) => {
      if (!code || !names) return fallback;
      try {
        return names.of(code) ?? fallback;
      } catch {
        return fallback;
      }
    };
  }, [i18n.language]);
}

/// The genetic distance, the way the page shows it.
function dist(x: number, lng: string): string {
  return new Intl.NumberFormat(lng, { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(x);
}

function periodLabel(p: string, t: (k: string) => string) {
  return t(`ancient.period.${p}`);
}

export default function AncientPage() {
  const { t } = useTranslation();
  const region = useRegion();
  const { opened, setPage, bases, ancient, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.ancient;
  const printing = usePrinting();
  const imputing = running.ancient === "imputed" ? imputingAll : null;
  const err = analysisErrors.ancient;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [period, setPeriod] = React.useState("all");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [selected, setSelected] = React.useState<string | null>(null);
  const [level, setLevel] = React.useState<Reliability>("good");

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const needed = bases.filter((b) => b.source.id === "aadr" || b.source.id === liftId);
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("ancient", mode);
  };

  const q = query.trim().toLowerCase();
  const describe = React.useCallback(
    (x: { group_id: string; period: string; cultures: string[]; country: string; country_code: string | null; locality: string }) =>
      [x.group_id, x.locality, x.country, region(x.country_code, x.country), periodLabel(x.period, t), ...x.cultures.map((c) => cultureLabel(c, x.country_code, t))].join(" ").toLowerCase(),
    [region, t],
  );
  const keep = (x: AncientGroup | AncientPerson) => (period === "all" || x.period === period) && (!followed || x.group_id === followed) && (!q || describe(x).includes(q));
  const people = (ancient?.individuals ?? []).filter(keep);
  const groups = (ancient?.groups ?? []).filter(keep);
  const components = !q && period === "all" && !followed ? (ancient?.components ?? null) : null;
  const count = (r: Reliability) => (components?.reliability === r ? 1 : 0) + groups.filter((g) => g.reliability === r).length + people.filter((p) => p.reliability === r).length;
  // The nearest and the farthest listed, for the bars of the cards.
  const near = Math.min(...(ancient?.individuals ?? []).map((p) => p.distance), Infinity);
  const far = Math.max(...(ancient?.individuals ?? []).map((p) => p.distance), 0);
  const scale = { near: Number.isFinite(near) ? near : 0, far: Math.max(far, near + 1e-9) };

  const follow = (g: string) => {
    setFollowed(g);
    setSelected(null);
  };
  const groupName = (gid: string) => {
    const g = ancient?.groups.find((x) => x.group_id === gid);
    return g ? groupTitle(g, t, region) : gid;
  };

  // Only the AADR gives results (the imputation panel is used only when asked for).
  const newBases: typeof bases = [];

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.ancient")}
        subtitle={t("ancient.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!ancient}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!ancient} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />
      {busy && !imputing && <p className="no-print text-sm text-muted-foreground">{t("ancient.slow")}</p>}

      {ancient && (
        <>
          <p className="rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">{t("ancient.not_descent")}</p>
          <div className="no-print flex flex-wrap items-center justify-end gap-2">
            <select
              className="h-9 rounded-md border bg-background px-2 text-sm"
              value={period}
              aria-label={t("ancient.period_filter")}
              onChange={(e) => {
                setPeriod(e.target.value);
                setSelected(null);
              }}
            >
              <option value="all">{t("ancient.all_periods")}</option>
              {PERIODS.map((p) => (
                <option key={p} value={p}>
                  {periodLabel(p, t)}
                </option>
              ))}
            </select>
            <SearchBox value={query} onChange={setQuery} placeholder={t("ancient.search")} />
          </div>
          <FollowBanner gene={followed} text={followed ? t("ancient.following", { group: groupName(followed) }) : undefined} onStop={() => setFollowed(null)} />

          <Tabs value="aadr" className="no-print">
            <TabsList>
              <TabsTrigger value="aadr">
                AADR <Count n={RELIABILITY.reduce((n, r) => n + count(r), 0)} />
              </TabsTrigger>
            </TabsList>
            <TabsContent value="aadr" className="space-y-3">
              <p className="text-sm text-muted-foreground">{t("base_tab.aadr")}</p>
              <Tabs value={level} onValueChange={(v) => setLevel(v as Reliability)}>
                <TabsList>
                  {RELIABILITY.map((r) => (
                    <TabsTrigger key={r} value={r}>
                      {t(`reliability.${r}`)} <Count n={count(r)} />
                    </TabsTrigger>
                  ))}
                </TabsList>
                {RELIABILITY.map((r) => {
                  const ps = people.filter((p) => p.reliability === r);
                  const gs = groups.filter((g) => g.reliability === r);
                  const comp = components?.reliability === r ? components : null;
                  return (
                    <TabsContent key={r} value={r} className="space-y-3">
                      <p className="text-sm text-muted-foreground">{t(`ancient.level_${r}`)}</p>
                      {count(r) === 0 && <Empty />}
                      {comp && <ComponentsCard c={comp} />}
                      {(ps.length > 0 || comp) && (
                        <AncientGlobe people={ps} groups={gs} components={comp} selected={selected} onSelect={setSelected} />
                      )}
                      {ps.length > 1 && <Timeline people={ps} />}
                      {(ps.length > 0 || gs.length > 0) && <p className="text-xs text-muted-foreground">{t("ancient.method")}</p>}
                      {gs.length > 0 && (
                        <h3 className="pt-2 text-base font-semibold">
                          {t("ancient.groups_title")} <Count n={gs.length} />
                        </h3>
                      )}
                      <PagedList items={gs} render={(g) => <GroupCard key={g.group_id} g={g} total={ancient.coverage.groups} onFollow={follow} />} />
                      {ps.length > 0 && (
                        <h3 className="pt-2 text-base font-semibold">
                          {t("ancient.people_title")} <Count n={ps.length} />
                        </h3>
                      )}
                      <PagedList
                        items={ps}
                        render={(p) => (
                          <PersonCard key={p.genetic_id} p={p} scale={scale} total={ancient.coverage.people} onFollow={follow} onShow={p.lat !== null ? () => setSelected(p.genetic_id) : undefined} />
                        )}
                      />
                    </TabsContent>
                  );
                })}
              </Tabs>
            </TabsContent>
          </Tabs>
          {printing && <AncientPrint a={ancient} scale={scale} />}

          <Fold title={t("ancient.coverage_title")}>
            <Coverage a={ancient} />
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {ancient.bases_used.map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`base_name.${u.id}`)}</span> <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_ancient.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              {!panelReady && (
                <p className="no-print text-muted-foreground">
                  {t("health.optional_missing", { list: t("base_name.imputation_panel") })}{" "}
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

/// Culture name; the Islamic period of the Iberian Peninsula is al-Andalus.
function cultureLabel(c: string, countryCode: string | null, t: (k: string) => string): string {
  return t(`ancient.culture.${c === "islamic" && (countryCode === "ES" || countryCode === "PT") ? "andalusi" : c}`);
}

function groupTitle(g: { period: string; cultures: string[]; country: string; country_code: string | null }, t: (k: string) => string, region: (c: string | null, f: string) => string): string {
  return [region(g.country_code, g.country), periodLabel(g.period, t), ...g.cultures.map((c) => cultureLabel(c, g.country_code, t))].filter(Boolean).join(" · ");
}

/// The people of a level on the globe, coloured by period; the three sources of the model
/// with arcs towards the group most like you.
function AncientGlobe({
  people,
  groups,
  components,
  selected,
  onSelect,
}: {
  people: AncientPerson[];
  groups: AncientGroup[];
  components: AncientComponents | null;
  selected: string | null;
  onSelect: (id: string | null) => void;
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const region = useRegion();
  const points: GlobePoint[] = React.useMemo(
    () =>
      people
        .filter((p) => p.lat !== null && p.lon !== null)
        .map((p, i) => ({
          id: p.genetic_id,
          lat: p.lat!,
          lon: p.lon!,
          label: [p.locality, region(p.country_code, p.country)].filter(Boolean).join(", "),
          detail: `${periodLabel(p.period, t)} · ${calendar(p.date_bp, t, lng)} · ${t("ancient.rank_short", { rank: formatNumber(p.rank, lng) })}`,
          color: PERIOD_COLOURS[p.period] ?? "#64748b",
          size: i < 10 ? 7 : i < 30 ? 5.5 : 4,
        })),
    [people, region, t, lng],
  );
  const arcs: GlobeArc[] = React.useMemo(() => {
    const target = groups.find((g) => g.lat !== null && g.lon !== null) ?? null;
    if (!components || !target) return [];
    return components.sources.map((s) => ({
      id: s.key,
      from: [s.lon, s.lat] as [number, number],
      to: [target.lon!, target.lat!] as [number, number],
      color: COMPONENT_COLOURS[s.key],
      label: t(`ancient.component.${s.key}`),
    }));
  }, [components, groups, t]);
  const shown = PERIODS.filter((p) => people.some((x) => x.period === p));
  const first = points[0];
  return (
    <figure className="no-print space-y-2">
      <Globe points={points} arcs={arcs} selectedId={selected} onSelect={onSelect} height={440} center={first ? [first.lon, first.lat] : [10, 40]} />
      <figcaption className="flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {shown.map((p) => (
          <span key={p} className="inline-flex items-center gap-1">
            <span className="inline-block size-2.5 rounded-full" style={{ background: PERIOD_COLOURS[p] }} />
            {periodLabel(p, t)}
          </span>
        ))}
        {arcs.length > 0 && <span>{t("ancient.globe_arcs")}</span>}
        <span>{t("ancient.globe_help")}</span>
      </figcaption>
    </figure>
  );
}

/// Distance against date: when the people most like you lived.
function Timeline({ people }: { people: AncientPerson[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const region = useRegion();
  const build = React.useCallback(
    (c: ChartTheme) => {
      const byPeriod = PERIODS.filter((p) => people.some((x) => x.period === p));
      // A few very distant people would flatten the rest: the axis stops a little past most of them.
      const sorted = people.map((x) => x.distance).sort((a, b) => a - b);
      const cut = sorted[Math.floor(sorted.length * 0.9)] ?? 0;
      const top = cut * 1.25;
      return {
        grid: { left: 56, right: 16, top: 52, bottom: 28 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        legend: { top: 0, textStyle: { color: c.muted, fontSize: 10 }, itemWidth: 10, itemHeight: 10 },
        xAxis: {
          type: "value",
          scale: true,
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => calendar(1950 - v, t, lng) },
          splitLine: { lineStyle: { color: c.axis } },
        },
        yAxis: {
          type: "value",
          scale: true,
          inverse: true,
          max: top > 0 ? top : undefined,
          nameLocation: "start",
          name: t("ancient.distance_axis"),
          nameTextStyle: { color: c.muted, fontSize: 10 },
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => dist(v, lng) },
          splitLine: { lineStyle: { color: c.axis } },
        },
        series: byPeriod.map((p) => ({
          name: periodLabel(p, t),
          type: "line",
          lineStyle: { width: 0 },
          symbol: "circle",
          symbolSize: 7,
          itemStyle: { color: alpha(c.print ? PERIOD_COLOURS[p] : PERIOD_COLOURS[p], 0.85) },
          data: people.filter((x) => x.period === p && x.distance <= top).map((x) => ({ value: [1950 - x.date_bp, x.distance], person: x })),
          tooltip: {
            formatter: (d: { data: { person: AncientPerson } }) => {
              const x = d.data.person;
              return tooltipHtml([x.locality, region(x.country_code, x.country)].filter(Boolean).join(", "), [
                [t("ancient.date"), calendar(x.date_bp, t, lng)],
                [t("ancient.distance"), dist(x.distance, lng)],
                [t("ancient.rank"), formatNumber(x.rank, lng)],
              ]);
            },
          },
        })),
      };
    },
    [people, t, lng, region],
  );
  return (
    <figure className="space-y-1">
      <figcaption className="text-xs font-medium">{t("ancient.timeline_title")}</figcaption>
      <EChart build={build} height={240} label={t("ancient.timeline_title")} />
    </figure>
  );
}

function Reasons({ reasons }: { reasons: string[] }) {
  const { t } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`ancient.reason.${r}`)}</li>
      ))}
    </ul>
  );
}

function ComponentsCard({ c }: { c: AncientComponents }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const pct = (x: number) => formatPercent(x, lng, 0);
  const part = (k: string) => c.parts.find((p) => p.key === k)?.share ?? 0;
  const deduced = c.snps_imputed * 2 > c.snps;
  const build = React.useCallback(
    (th: ChartTheme) => ({
      grid: { left: 8, right: 8, top: 8, bottom: 8 },
      tooltip: th.print ? undefined : { trigger: "item", confine: true, ...th.tooltip },
      xAxis: { type: "value", max: 1, show: false },
      yAxis: { type: "category", data: [""], show: false },
      series: c.parts.map((p) => ({
        name: t(`ancient.component.${p.key}`),
        type: "bar",
        stack: "all",
        barWidth: 34,
        itemStyle: { color: COMPONENT_COLOURS[p.key] },
        label: { show: p.share >= 0.06, color: "#111", fontSize: 12, fontWeight: 600, formatter: () => pct(p.share) },
        data: [p.share],
        tooltip: {
          formatter: () =>
            tooltipHtml(t(`ancient.component.${p.key}`), [[t("ancient.share"), `${pct(p.share)}${p.se !== null ? ` ± ${formatPercent(p.se, lng, 1)}` : ""}`]]),
        },
      })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [c, t, lng],
  );
  return (
    <ResultCard
      title={t("ancient.components_title")}
      badges={
        <>
          <ReliabilityBadge r={c.reliability} />
          <Badge variant="outline">{t("ancient.approximate")}</Badge>
          {deduced && <Badge variant="poor">{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={t("ancient.components_sub", { snps: formatNumber(c.snps, lng) })}
      headline={t("ancient.components_headline", { whg: pct(part("whg")), anatolia: pct(part("anatolia_n")), steppe: pct(part("steppe")) })}
      rows={[]}
      details={
        <>
          <EChart build={build} height={56} label={t("ancient.components_title")} className="max-w-3xl" />
          <ul className="space-y-1 text-xs">
            {c.parts.map((p) => {
              const s = c.sources.find((x) => x.key === p.key);
              return (
                <li key={p.key} className="flex items-start gap-2">
                  <span className="mt-1 inline-block size-2.5 shrink-0 rounded-sm" style={{ background: COMPONENT_COLOURS[p.key] }} />
                  <span>
                    <span className="font-medium">
                      {t(`ancient.component.${p.key}`)}: {pct(p.share)}
                      {p.se !== null && ` ± ${formatPercent(p.se, lng, 1)}`}
                    </span>
                    {" — "}
                    {t(`ancient.component_desc.${p.key}`)}
                    {s && <span className="text-muted-foreground"> {t("ancient.component_people", { count: s.people, groups: s.groups.join(", ") })}</span>}
                  </span>
                </li>
              );
            })}
          </ul>
          <p className="text-xs text-muted-foreground">{t("ancient.components_method", { blocks: c.blocks })}</p>
          <p className="text-xs text-muted-foreground">{t("ancient.components_limits")}</p>
          <Reasons reasons={c.reasons} />
        </>
      }
    />
  );
}

/// Bar: full for the nearest person listed, empty for the farthest.
function NearnessBar({ value, scale }: { value: number; scale: { near: number; far: number } }) {
  const w = Math.max(0.03, Math.min(1, 1 - (value - scale.near) / (scale.far - scale.near)));
  return (
    <span className="inline-block h-1.5 w-24 overflow-hidden rounded bg-muted align-middle">
      <span className="block h-full rounded bg-primary" style={{ width: `${w * 100}%` }} />
    </span>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div>
      <dt className="text-muted-foreground">{label}</dt>
      <dd>{children}</dd>
    </div>
  );
}

function GroupCard({ g, total, onFollow }: { g: AncientGroup; total: number; onFollow?: (g: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const region = useRegion();
  const dates = g.date_from === g.date_to ? calendar(g.date_bp, t, lng) : `${calendar(g.date_from, t, lng)} – ${calendar(g.date_to, t, lng)}`;
  return (
    <ResultCard
      title={groupTitle(g, t, region)}
      badges={
        <>
          <ReliabilityBadge r={g.reliability} />
          <Badge variant="secondary">{periodLabel(g.period, t)}</Badge>
          {g.outlier && <Badge variant="outline">{t("ancient.outlier")}</Badge>}
        </>
      }
      subtitle={[g.locality, dates].filter(Boolean).join(" · ")}
      headline={t("ancient.group_headline", { rank: formatNumber(g.rank, lng), total: formatNumber(total, lng), count: g.people })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("ancient.distance")}>{dist(g.distance, lng)}</Field>
            <Field label={t("ancient.people")}>{formatNumber(g.people, lng)}</Field>
            <Field label={t("ancient.snps")}>{formatNumber(g.snps, lng)}</Field>
            <Field label={t("ancient.aadr_label")}>
              <span className="break-all font-mono">{g.group_id}</span>
            </Field>
          </dl>
          <Reasons reasons={g.reasons} />
          {onFollow && (
            <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => onFollow(g.group_id)}>
              <Crosshair /> {t("ancient.follow_group")}
            </Button>
          )}
        </>
      }
    />
  );
}

function PersonCard({
  p,
  scale,
  total,
  onFollow,
  onShow,
}: {
  p: AncientPerson;
  scale: { near: number; far: number };
  total: number;
  onFollow?: (g: string) => void;
  onShow?: () => void;
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const region = useRegion();
  const place = [p.locality, region(p.country_code, p.country)].filter(Boolean).join(", ");
  const sex = p.sex === "M" ? t("ancient.sex_m") : p.sex === "F" ? t("ancient.sex_f") : null;
  const doi = p.doi && /^10\.|doi\.org/.test(p.doi) ? (p.doi.startsWith("http") ? p.doi : `https://doi.org/${p.doi}`) : null;
  return (
    <ResultCard
      title={place || p.genetic_id}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary">{periodLabel(p.period, t)}</Badge>
          {p.cultures.map((c) => (
            <Badge key={c} variant="outline">
              {cultureLabel(c, p.country_code, t)}
            </Badge>
          ))}
          {p.outlier && <Badge variant="outline">{t("ancient.outlier")}</Badge>}
        </>
      }
      subtitle={`${calendar(p.date_bp, t, lng)}${p.date_text ? ` (${p.date_text})` : ""}`}
      headline={t("ancient.person_headline", { rank: formatNumber(p.rank, lng), total: formatNumber(total, lng) })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("ancient.distance")}>
              <span className="mr-2">{dist(p.distance, lng)}</span>
              <NearnessBar value={p.distance} scale={scale} />
            </Field>
            <Field label={t("ancient.snps")}>{formatNumber(p.snps, lng)}</Field>
            <Field label={t("ancient.quality")}>{p.assessment || "—"}</Field>
            <Field label={t("ancient.aadr_label")}>
              <span className="break-all font-mono">{p.group_id}</span>
            </Field>
            {sex && <Field label={t("ancient.sex")}>{sex}</Field>}
            {p.y_haplogroup && <Field label={t("ancient.y")}>{p.y_haplogroup}</Field>}
            {p.mt_haplogroup && <Field label={t("ancient.mt")}>{p.mt_haplogroup}</Field>}
            <Field label={t("ancient.sample")}>
              <span className="break-all font-mono">{p.genetic_id}</span>
            </Field>
          </dl>
          {p.publication && <p className="text-xs text-muted-foreground">{t("ancient.published", { pub: p.publication })}</p>}
          <Reasons reasons={p.reasons} />
          <div className="no-print flex flex-wrap gap-x-3">
            {onShow && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={onShow}>
                <MapPin /> {t("ancient.show_on_globe")}
              </Button>
            )}
            {onFollow && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={() => onFollow(p.group_id)}>
                <Crosshair /> {t("ancient.follow_group")}
              </Button>
            )}
            {doi && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(doi)}>
                <ExternalLink /> {t("ancient.open_paper")}
              </Button>
            )}
          </div>
        </>
      }
    />
  );
}

/// What the file can and cannot say.
function Coverage({ a }: { a: AncientReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const c = a.coverage;
  const n = (x: number) => formatNumber(x, lng);
  return (
    <>
      <CardHeader>
        <CardDescription>{t("ancient.coverage", { used: n(c.snps_used), total: n(c.aadr_snps), pct: formatPercent(c.snps_used / Math.max(1, c.aadr_snps), lng, 1) })}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        <ul className="list-disc space-y-0.5 pl-5">
          <li>{t("ancient.coverage_compared", { count: c.snps_compared, n: n(c.snps_compared) })}</li>
          <li>{t("ancient.coverage_people", { people: n(c.people), groups: n(c.groups) })}</li>
          {c.people_too_few > 0 && <li>{t("ancient.coverage_too_few", { n: n(c.people_too_few) })}</li>}
          <li>{t("ancient.coverage_present", { n: n(c.present_day_skipped) })}</li>
          {c.ambiguous > 0 && <li>{t("ancient.coverage_ambiguous", { n: n(c.ambiguous) })}</li>}
          {c.mismatched > 0 && <li>{t("ancient.coverage_mismatched", { n: n(c.mismatched) })}</li>}
        </ul>
        <p className="font-medium">{t("ancient.coverage_absence")}</p>
        <p>{t("ancient.coverage_sampling")}</p>
        {a.chip && <p className="text-muted-foreground">{t("ancient.coverage_chip")}</p>}
        {a.lifted && <p className="text-muted-foreground">{t("ancient.coverage_lifted", { placed: n(c.placed) })}</p>}
        {a.imputed_positions > 0 && <p className="text-muted-foreground">{t("ancient.coverage_imputed", { n: n(c.snps_imputed) })}</p>}
      </CardContent>
    </>
  );
}

/// The whole analysis, level by level, for printing or saving as PDF.
function AncientPrint({ a, scale }: { a: AncientReport; scale: { near: number; far: number } }) {
  const { t } = useTranslation();
  const sub = (title: string, count: number, children: React.ReactNode) => (
    <div className="space-y-2">
      <h3 className="text-base font-semibold">
        {title} ({count})
      </h3>
      {count === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : children}
    </div>
  );
  return (
    <div className="print-only space-y-4">
      <section className="space-y-3 pt-4">
        <h2 className="border-b pb-1 text-xl font-semibold">AADR</h2>
        <p className="text-sm">{t("base_tab.aadr")}</p>
        {RELIABILITY.map((r) => {
          const gs = a.groups.filter((g) => g.reliability === r);
          const ps = a.individuals.filter((p) => p.reliability === r);
          const comp = a.components?.reliability === r ? a.components : null;
          return (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                gs.length + ps.length + (comp ? 1 : 0),
                <>
                  {comp && <ComponentsCard c={comp} />}
                  {ps.length > 1 && <Timeline people={ps} />}
                  {gs.length > 0 && <h4 className="font-semibold">{t("ancient.groups_title")}</h4>}
                  {gs.map((g) => (
                    <GroupCard key={g.group_id} g={g} total={a.coverage.groups} />
                  ))}
                  {ps.length > 0 && <h4 className="font-semibold">{t("ancient.people_title")}</h4>}
                  {ps.map((p) => (
                    <PersonCard key={p.genetic_id} p={p} scale={scale} total={a.coverage.people} />
                  ))}
                </>,
              )}
            </React.Fragment>
          );
        })}
      </section>
    </div>
  );
}
