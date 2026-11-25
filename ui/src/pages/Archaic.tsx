// Neanderthal and Denisovan: approximate share of archaic ancestry, the archaic regions you
// carry (Sprime), what the archaic genomes say (Vindija 33.19, Denisova 3), studied archaic
// variants with their effect, their frequencies (1000 Genomes) and the genes (RefSeq).
// The page follows the common skeleton: one tab per database, inside it Fiable / Con dudas /
// Poco fiable; everything else is a tag on the card.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import {
  type ArchaicEffect,
  type ArchaicEstimate,
  type ArchaicFrequency,
  type ArchaicGene,
  type ArchaicGenomeEffect,
  type ArchaicGenomeRegion,
  type ArchaicGenomeResult,
  type ArchaicReference,
  type ArchaicRegion,
  type ArchaicReport,
  type Reliability,
} from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { BaseCard, family } from "@/pages/Bases";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "sprime" | "studies" | "vindija" | "denisova" | "thousand_genomes" | "genes";
const TABS: { tab: Tab; base: string | null; label: string }[] = [
  { tab: "sprime", base: "sprime", label: "Sprime" },
  { tab: "studies", base: null, label: "" },
  { tab: "vindija", base: "archaic_vindija", label: "Vindija 33.19" },
  { tab: "denisova", base: "archaic_denisova", label: "Denisova 3" },
  { tab: "thousand_genomes", base: "thousand_genomes", label: "1000 Genomes" },
  { tab: "genes", base: "genes_grch37", label: "RefSeq" },
];

/// `3:45.86–45.96 Mb`
function span(chrom: number, start: number, end: number, lng: string): string {
  const mb = (x: number) => new Intl.NumberFormat(lng, { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(x / 1e6);
  return start === end ? `${chrom}:${formatNumber(start, lng)}` : `${chrom}:${mb(start)}–${mb(end)} Mb`;
}

/// A value already in percent (1.9 -> "1.9 %" in the interface language).
function pct(x: number, lng: string, digits = 2): string {
  return formatPercent(x / 100, lng, digits);
}

export default function ArchaicPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, archaic, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.archaic;
  const printing = usePrinting();
  const imputing = running.archaic === "imputed" ? imputingAll : null;
  const err = analysisErrors.archaic;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<string>("sprime");

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const needed = bases.filter((b) => b.source.id === "sprime" || b.source.id === liftId);
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("archaic", mode);
  };

  const q = query.trim().toLowerCase();
  const geneHit = (genes: string[]) => (!followed || genes.includes(followed)) && (!q || genes.some((g) => g.toLowerCase().includes(q)));
  const regions = (archaic?.regions ?? []).filter(
    (r) => (!followed || r.genes.includes(followed)) && (!q || r.genes.some((g) => g.toLowerCase().includes(q)) || r.sites.some((s) => `rs${s.rsid}` === q)),
  );
  const estimates = !followed && !q ? (archaic?.estimates ?? []) : [];
  const effects = (archaic?.effects ?? []).filter(
    (e) => e.copies !== null && (!followed || e.genes.includes(followed)) && (!q || e.genes.some((g) => g.toLowerCase().includes(q)) || e.title.toLowerCase().includes(q) || e.snps.some((s) => s.rsid === q)),
  );
  const genomeOf = (tab: Tab): ArchaicGenomeResult | null => (tab === "vindija" ? archaic?.vindija ?? null : tab === "denisova" ? archaic?.denisova ?? null : null);
  const genomeRegions = (g: ArchaicGenomeResult | null) => (g?.regions ?? []).filter((r) => geneHit(r.genes) || (!q && !followed));
  const genomeEffects = (g: ArchaicGenomeResult | null) => (g?.effects ?? []).filter((e) => geneHit(e.genes) || (!q && !followed));
  const freqs = (archaic?.frequencies ?? []).filter((f) => geneHit(f.genes) || (!q && !followed));
  const genes = (archaic?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)));
  const regionsById = React.useMemo(() => new Map((archaic?.regions ?? []).map((r) => [r.id, r])), [archaic]);

  const label = (tab: Tab) => (tab === "studies" ? t("archaic.tab_studies") : TABS.find((x) => x.tab === tab)!.label);
  const count = (tab: Tab): number => {
    switch (tab) {
      case "sprime":
        return estimates.length + regions.length;
      case "studies":
        return effects.length;
      case "vindija":
      case "denisova": {
        const g = genomeOf(tab);
        return genomeRegions(g).length + genomeEffects(g).length;
      }
      case "thousand_genomes":
        return freqs.length;
      case "genes":
        return genes.length;
    }
  };

  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const a = archaic;
    const has = (g: string, tab: Tab): boolean => {
      if (!a) return false;
      switch (tab) {
        case "sprime":
          return a.regions.some((r) => r.genes.includes(g));
        case "studies":
          return a.effects.some((e) => e.copies !== null && e.genes.includes(g));
        case "vindija":
        case "denisova": {
          const gr = tab === "vindija" ? a.vindija : a.denisova;
          return gr.regions.some((r) => r.genes.includes(g)) || gr.effects.some((e) => e.genes.includes(g));
        }
        case "thousand_genomes":
          return a.frequencies.some((f) => f.genes.includes(g));
        case "genes":
          return a.genes.some((x) => x.symbol === g);
      }
    };
    const tabs = TABS.map((x) => ({ tab: x.tab as string, label: x.tab === "studies" ? t("archaic.tab_studies") : x.label }));
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab as Tab)) };
  }, [archaic, follow, t]);

  const optionalIds = ["archaic_vindija", "archaic_denisova", "thousand_genomes", "genes_grch37", "imputation_panel"];
  const newBases = archaic ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && !archaic.bases_used.some((u) => u.id === b.source.id)) : [];
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);
  const neanderthal = archaic?.estimates.find((e) => e.class === "neanderthal");
  const sprimeDefault = neanderthal?.reliability ?? "good";

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.archaic")}
        subtitle={t("archaic.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!archaic}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!archaic} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {archaic && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("archaic.search")} />
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {TABS.map(({ tab, base }) => {
                  const n = count(tab);
                  return (
                    <TabsTrigger key={tab} value={tab} tip={baseTip(t, base ?? "studies")} className={followed && !n ? "opacity-50" : undefined}>
                      <Hl on={!!followed && n > 0}>{label(tab)}</Hl>
                      {followed && <Count n={n} />}
                    </TabsTrigger>
                  );
                })}
              </TabsList>

              <TabsContent value="sprime" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.sprime")}</p>
                <ReliabilityTabs
                  defaultValue={sprimeDefault}
                  followed={!!followed}
                  count={(r) => estimates.filter((e) => e.reliability === r).length + regions.filter((x) => x.reliability === r).length}
                  render={(r) => (
                    <>
                      <p className="text-sm text-muted-foreground">{t(`archaic.sprime_${r}`)}</p>
                      {estimates
                        .filter((e) => e.reliability === r)
                        .map((e) => (
                          <EstimateCard key={e.class} e={e} reference={archaic.reference} />
                        ))}
                      <PagedList items={regions.filter((x) => x.reliability === r)} render={(x) => <RegionCard key={x.id} r={x} />} />
                    </>
                  )}
                />
              </TabsContent>

              <TabsContent value="studies" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.archaic_studies")}</p>
                <ReliabilityTabs
                  followed={!!followed}
                  count={(r) => effects.filter((e) => e.reliability === r).length}
                  render={(r) => (
                    <>
                      <p className="text-sm text-muted-foreground">{t(`archaic.studies_${r}`)}</p>
                      <PagedList items={effects.filter((e) => e.reliability === r)} render={(e) => <EffectCard key={e.id} e={e} />} />
                    </>
                  )}
                />
              </TabsContent>

              {(["vindija", "denisova"] as const).map((tab) => {
                const g = genomeOf(tab)!;
                const id = tab === "vindija" ? "archaic_vindija" : "archaic_denisova";
                const rs = genomeRegions(g);
                const es = genomeEffects(g);
                return (
                  <TabsContent key={tab} value={tab} className="space-y-3">
                    <p className="text-sm text-muted-foreground">{t(`base_tab.${id}`)}</p>
                    {!g.installed ? (
                      <NeedBase id={id} />
                    ) : (
                      <>
                        {g.chromosomes.length < 22 && <p className="text-sm text-fair">{t("archaic.genome_partial", { list: g.chromosomes.join(", ") })}</p>}
                        {g.compared > 0 && (
                          <p className="text-sm">{t("archaic.genome_summary", { name: label(tab), matched: formatNumber(g.matched, lng), compared: formatNumber(g.compared, lng), pct: formatPercent(g.matched / g.compared, lng, 0) })}</p>
                        )}
                        <ReliabilityTabs
                          followed={!!followed}
                          count={(r) => rs.filter((x) => x.reliability === r).length + es.filter((x) => x.reliability === r).length}
                          render={(r) => (
                            <>
                              <p className="text-sm text-muted-foreground">{t(`archaic.genome_${r}`)}</p>
                              {es
                                .filter((x) => x.reliability === r)
                                .map((x) => (
                                  <GenomeEffectCard key={x.effect} e={x} name={label(tab)} tab={tab} />
                                ))}
                              <PagedList items={rs.filter((x) => x.reliability === r)} render={(x) => <GenomeRegionCard key={x.region} g={x} region={regionsById.get(x.region)} name={label(tab)} tab={tab} />} />
                            </>
                          )}
                        />
                      </>
                    )}
                  </TabsContent>
                );
              })}

              <TabsContent value="thousand_genomes" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.archaic_thousand_genomes")}</p>
                {!archaic.thousand_genomes_installed ? <NeedBase id="thousand_genomes" /> : <PagedList items={freqs} render={(f) => <FrequencyCard key={`${f.kind}-${f.id}`} f={f} region={regionsById.get(f.id)} />} />}
              </TabsContent>

              <TabsContent value="genes" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("base_tab.archaic_genes")}</p>
                {!archaic.genes_installed ? <NeedBase id="genes_grch37" /> : <PagedList items={genes} render={(g) => <GeneItemCard key={g.symbol} g={g} regions={regionsById} />} />}
              </TabsContent>
            </Tabs>
            {printing && <ArchaicPrint a={archaic} label={label} />}
          </FollowContext.Provider>

          <Fold title={t("archaic.coverage_title")}>
            <Coverage a={archaic} />
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {archaic.bases_used.map((u) => (
                <p key={u.id}>
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_archaic.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              <p>
                <Tip text={baseTip(t, "studies")}>
                  <span className="font-medium">{t("archaic.tab_studies")}</span>
                </Tip>
                {": "}
                {t("base_role_archaic.studies")}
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
}: {
  defaultValue?: Reliability;
  followed: boolean;
  count: (r: Reliability) => number;
  render: (r: Reliability) => React.ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <Tabs defaultValue={defaultValue}>
      <TabsList className="no-print">
        {RELIABILITY.map((r) => {
          const n = count(r);
          return (
            <TabsTrigger key={r} value={r} tip={t(`tip.level_tab.${r}`)}>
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
      <p className="text-sm">{t("archaic.adds", { what: t(`base_role_archaic.${family(id)}`, { defaultValue: t(`base_role.${family(id)}`) }) })}</p>
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

function ClassBadge({ c }: { c: string }) {
  const { t } = useTranslation();
  return <Badge variant="secondary">{t(`archaic.class.${c}`)}</Badge>;
}

function Reasons({ reasons }: { reasons: string[] }) {
  const { t } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`archaic.reason.${r}`)}</li>
      ))}
    </ul>
  );
}

function EstimateCard({ e, reference }: { e: ArchaicEstimate; reference: ArchaicReference | null }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const deduced = e.sites_read > 0 && e.sites_imputed * 2 > e.sites_read;
  return (
    <ResultCard
      title={t(`archaic.estimate_title.${e.class}`, { pct: pct(e.percent, lng) })}
      badges={
        <>
          <ReliabilityBadge r={e.reliability} />
          <ClassBadge c={e.class} />
          <Badge variant="outline" tip={t("tip.archaic_approximate")}>
            {t("archaic.approximate")}
          </Badge>
          {deduced && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={t("archaic.estimate_sub", { se: pct(e.se, lng), sites: formatNumber(e.sites_read, lng), total: formatNumber(e.sites_total, lng) })}
      headline={t(`archaic.estimate_headline.${e.class}`, { pct: pct(e.percent, lng) })}
      rows={[]}
      details={
        <>
          {reference && <PopulationChart e={e} reference={reference} />}
          {e.class === "neanderthal" && reference?.percentile_neanderthal != null && (
            <p className="text-xs">{t("archaic.percentile", { pct: formatPercent(reference.percentile_neanderthal, lng, 0) })}</p>
          )}
          <p className="text-xs text-muted-foreground">
            {t("archaic.estimate_method", {
              copies: formatNumber(e.archaic_copies, lng),
              sites: formatNumber(e.sites_read, lng),
              covered: pct(e.covered_percent, lng, 1),
              raw: pct(e.raw_percent, lng),
            })}{" "}
            {t(`archaic.corrected.${e.corrected_with}`, { k: new Intl.NumberFormat(lng, { maximumFractionDigits: 2 }).format(e.correction) })}
          </p>
          <Reasons reasons={e.reasons} />
        </>
      }
    />
  );
}

/// Your value against each 1000 Genomes population (median, middle half, 10-90 %).
function PopulationChart({ e, reference }: { e: ArchaicEstimate; reference: ArchaicReference }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const key = e.class === "denisovan" ? "denisovan" : "neanderthal";
  const pops = reference.pops;
  const build = React.useCallback(
    (c: ChartTheme) => {
      const lo = Math.min(e.percent, ...pops.map((p) => p[key].p10));
      const hi = Math.max(e.percent, ...pops.map((p) => p[key].p90));
      const digits = hi - lo < 1 ? 2 : 1;
      // Dashed lines between continents.
      const breaks = pops.flatMap((p, i) => (i > 0 && pops[i - 1].superpop !== p.superpop ? [[i]] : []));
      type Api = { value: (i: number) => number; coord: (v: number[]) => number[]; size: (v: number[]) => number[]; getWidth: () => number };
      return {
        grid: { left: 170, right: 16, top: 24, bottom: 28 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        xAxis: {
          type: "value",
          scale: true,
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => pct(v, lng, digits) },
          axisLine: { show: false },
          axisTick: { show: false },
          splitLine: { lineStyle: { color: c.axis } },
        },
        yAxis: {
          type: "category",
          inverse: true,
          data: pops.map((p) => t(`archaic.pop.${p.pop}`)),
          axisLabel: { color: c.text, fontSize: 10, width: 160, overflow: "truncate" },
          axisLine: { show: false },
          axisTick: { show: false },
        },
        series: [
          {
            type: "boxplot",
            boxWidth: [6, 8],
            itemStyle: { color: alpha(c.primary, 0.3), borderColor: c.primary, borderWidth: 1 },
            emphasis: { itemStyle: { color: alpha(c.primary, 0.5), borderColor: c.primary, borderWidth: 1.5 } },
            data: pops.map((p) => [p[key].p10, p[key].p25, p[key].p50, p[key].p75, p[key].p90]),
            tooltip: {
              formatter: (x: { dataIndex: number }) => {
                const p = pops[x.dataIndex];
                const d = p[key];
                return tooltipHtml(`${t(`archaic.pop.${p.pop}`)} · ${t(`pop.${p.superpop.toLowerCase()}`)}`, [
                  [t("chart.median"), pct(d.p50, lng)],
                  [t("chart.middle_half"), `${pct(d.p25, lng)} – ${pct(d.p75, lng)}`],
                  [t("chart.p10_p90"), `${pct(d.p10, lng)} – ${pct(d.p90, lng)}`],
                  [t("chart.people"), formatNumber(p.n, lng)],
                  [t("chart.you"), pct(e.percent, lng)],
                ]);
              },
            },
            markLine: {
              symbol: "none",
              silent: true,
              label: { formatter: t("archaic.chart_you", { pct: pct(e.percent, lng) }), color: c.you, fontSize: 10, fontWeight: 500, position: "start" },
              lineStyle: { color: c.you, width: 2, type: "solid" },
              data: [{ xAxis: e.percent }],
            },
          },
          {
            type: "custom",
            silent: true,
            data: breaks,
            encode: { y: 0 },
            renderItem: (_: unknown, api: Api) => {
              const y = api.coord([lo, api.value(0)])[1] - api.size([0, 1])[1] / 2;
              return { type: "line", shape: { x1: 0, y1: y, x2: api.getWidth(), y2: y }, style: { stroke: c.axis, lineDash: [2, 3], lineWidth: 1 } };
            },
          },
        ],
      };
    },
    [e, pops, key, lng, t],
  );
  return (
    <figure className="space-y-1">
      <figcaption className="text-xs font-medium">
        {t(reference.source === "panel" ? "archaic.chart_panel" : "archaic.chart_builtin", { sites: formatNumber(reference.sites[key === "neanderthal" ? 0 : 1], lng) })}
      </figcaption>
      <EChart build={build} height={pops.length * 16 + 52} label={t("archaic.chart_label")} className="max-w-3xl" />
      <p className="text-xs text-muted-foreground">{t("archaic.chart_legend")}</p>
    </figure>
  );
}

function regionTitle(r: { genes: string[]; chrom: number; your_start: number; your_end: number }, lng: string) {
  return r.genes.length > 0 ? r.genes.slice(0, 6).join(", ") + (r.genes.length > 6 ? "…" : "") : span(r.chrom, r.your_start, r.your_end, lng);
}

function RegionCard({ r }: { r: ArchaicRegion }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const top = r.sites.find((s) => s.copies > 0) ?? r.sites[0];
  const genes = r.genes.slice(0, 6);
  return (
    <ResultCard
      title={genes.length ? "" : span(r.chrom, r.your_start, r.your_end, lng)}
      genes={genes}
      mono
      badges={
        <>
          <ReliabilityBadge r={r.reliability} />
          <ClassBadge c={r.class} />
          <Badge variant="outline">{t(r.copies === 2 ? "archaic.copies_two" : "archaic.copies_one")}</Badge>
          {r.imputed && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={t("archaic.region_where", { span: span(r.chrom, r.your_start, r.your_end, lng), region: span(r.chrom, r.start, r.end, lng) })}
      headline={t("archaic.region_headline", { archaic: r.sites_archaic, read: r.sites_read, cls: t(`archaic.class_of.${r.class}`) })}
      rows={
        top
          ? [
              {
                genotype: top.genotype,
                zygosity: t(top.copies === 2 ? "archaic.copies_two" : top.copies === 1 ? "archaic.copies_one" : "archaic.copies_none"),
                variant: `${top.rsid ? `rs${top.rsid} · ` : ""}${r.chrom}:${formatNumber(top.pos, lng)}`,
                scoreLabel: t("archaic.col_archaic"),
                score: top.archaic_allele,
              },
            ]
          : []
      }
      details={
        <>
          {r.genes.length > 6 && <p className="text-xs text-muted-foreground">{t("archaic.more_genes", { list: r.genes.slice(6).join(", ") })}</p>}
          {r.sites_imputed > 0 && !r.imputed && <p className="text-xs text-muted-foreground">{t("archaic.region_imputed", { count: r.sites_imputed })}</p>}
          <p className="text-xs">{t("archaic.found_in", { list: r.populations.map((p) => t(`archaic.pop.${p}`)).join(", ") })}</p>
          <p className="text-xs text-muted-foreground">{t("archaic.sprime_score_line", { score: formatNumber(r.max_score, lng) })}</p>
          <p className="text-xs text-muted-foreground">
            {t("archaic.altai_match", {
              n: r.neanderthal_match === null ? "—" : formatPercent(r.neanderthal_match, lng, 0),
              d: r.denisovan_match === null ? "—" : formatPercent(r.denisovan_match, lng, 0),
              sites: formatNumber(r.sites_total, lng),
            })}
          </p>
          <SiteList r={r} />
          <Reasons reasons={r.reasons} />
          <AlsoIn genes={r.genes} current="sprime" />
        </>
      }
    />
  );
}

/// Every archaic site of the region your file reads (closed; open when printing).
function SiteList({ r }: { r: ArchaicRegion }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const ref = React.useRef<HTMLDetailsElement>(null);
  React.useEffect(() => {
    const open = () => ref.current?.setAttribute("open", "");
    window.addEventListener("beforeprint", open);
    return () => window.removeEventListener("beforeprint", open);
  }, []);
  return (
    <details ref={ref} className="rounded-md border p-2 text-xs">
      <summary className="cursor-pointer">{t("archaic.sites_title", { count: r.sites.length })}</summary>
      <div className="mt-1 overflow-x-auto">
        <table className="w-full">
          <thead>
            <tr className="text-left text-muted-foreground">
              <th className="py-0.5 pr-3 font-normal">{t("health.variant")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("archaic.col_archaic")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("health.your_genotype")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("archaic.col_altai_n")}</th>
              <th className="py-0.5 pr-3 font-normal">{t("archaic.col_altai_d")}</th>
            </tr>
          </thead>
          <tbody>
            {r.sites.map((s) => (
              <tr key={s.pos} className="border-t">
                <td className="py-0.5 pr-3 font-mono">
                  {s.rsid ? `rs${s.rsid} · ` : ""}
                  {r.chrom}:{formatNumber(s.pos, lng)}
                </td>
                <td className="py-0.5 pr-3 font-mono">{s.archaic_allele}</td>
                <td className="py-0.5 pr-3 font-mono">
                  {s.genotype}
                  {s.imputed ? ` (${t("health.deduced").toLowerCase()})` : ""}
                </td>
                <td className="py-0.5 pr-3">{t(`archaic.match.${s.altai_neanderthal}`)}</td>
                <td className="py-0.5 pr-3">{t(`archaic.match.${s.altai_denisovan}`)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </details>
  );
}

function EffectCard({ e }: { e: ArchaicEffect }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const headline = e.copies === 0 ? t("archaic.effect_none") : e.copies === 2 ? t("archaic.effect_two") : t("archaic.effect_one");
  return (
    <ResultCard
      title={e.title}
      genes={e.genes.slice(0, 1)}
      badges={
        <>
          <ReliabilityBadge r={e.reliability} />
          <ClassBadge c={e.archaic} />
          {e.categories.map((c) => (
            <Badge key={c} variant="outline">
              {t(`archaic.category.${c}`)}
            </Badge>
          ))}
          {e.imputed && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
          {e.untranslated && <Badge variant="outline">{t("condition.english")}</Badge>}
        </>
      }
      subtitle={e.effect}
      headline={headline}
      rows={e.snps
        .filter((s) => s.genotype)
        .map((s) => ({
          genotype: s.genotype!,
          zygosity: t(s.copies === 2 ? "archaic.copies_two" : s.copies === 1 ? "archaic.copies_one" : "archaic.copies_none"),
          variant: `${s.rsid} · ${s.chrom}:${formatNumber(s.pos, lng)} ${s.reference}>${s.alt}`,
          scoreLabel: t("archaic.col_archaic"),
          score: s.archaic_allele,
        }))}
      details={
        <>
          <p className="text-xs">{e.detail}</p>
          <p className="text-xs text-muted-foreground">{e.note}</p>
          {e.genes.length > 1 && <p className="text-xs text-muted-foreground">{t("archaic.genes_nearby", { list: e.genes.join(", ") })}</p>}
          <Reasons reasons={e.reasons} />
          <div className="no-print flex flex-wrap gap-x-3">
            {e.references.map((r) => (
              <Button key={r.url} variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(r.url)}>
                <ExternalLink /> {r.label}
              </Button>
            ))}
          </div>
          <p className="print-only text-xs">{e.references.map((r) => `${r.label} (${r.url})`).join("; ")}</p>
          <AlsoIn genes={e.genes} current="studies" />
        </>
      }
    />
  );
}

function GenomeRegionCard({ g, region, name, tab }: { g: ArchaicGenomeRegion; region?: ArchaicRegion; name: string; tab: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const genes = g.genes.slice(0, 6);
  return (
    <ResultCard
      title={genes.length || !region ? "" : span(region.chrom, region.your_start, region.your_end, lng)}
      genes={genes}
      mono
      badges={
        <>
          <ReliabilityBadge r={g.reliability} />
          {region && <ClassBadge c={region.class} />}
          {g.imputed && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={region ? span(region.chrom, region.your_start, region.your_end, lng) : undefined}
      headline={t("archaic.genome_region_headline", { matched: g.matched, compared: g.compared, name })}
      rows={[]}
      details={
        <>
          {g.no_data > 0 && <p className="text-xs text-muted-foreground">{t("archaic.genome_no_data", { count: g.no_data, name })}</p>}
          <Reasons reasons={g.reasons} />
          <AlsoIn genes={g.genes} current={tab} />
        </>
      }
    />
  );
}

function GenomeEffectCard({ e, name, tab }: { e: ArchaicGenomeEffect; name: string; tab: string }) {
  const { t } = useTranslation();
  return (
    <ResultCard
      title={e.title}
      genes={e.genes.slice(0, 1)}
      badges={<ReliabilityBadge r={e.reliability} />}
      headline={t(e.snps.some((s) => s.carries) ? "archaic.genome_effect_has" : "archaic.genome_effect_not", { name })}
      rows={e.snps
        .filter((s) => s.genotype)
        .map((s) => ({
          genotype: s.genotype!,
          variant: `${s.rsid} · ${t("archaic.archaic_allele", { allele: s.archaic_allele })}`,
          scoreLabel: t("archaic.genome_col", { name }),
          score: s.carries ? t("archaic.carries_yes") : t("archaic.carries_no"),
        }))}
      details={<AlsoIn genes={e.genes} current={tab} />}
    />
  );
}

function FrequencyCard({ f, region }: { f: ArchaicFrequency; region?: ArchaicRegion }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const title = f.kind === "effect" ? f.title : region ? regionTitle(region, lng) : f.genes.join(", ");
  return (
    <ResultCard
      title={f.kind === "effect" ? title : f.genes.length ? "" : title}
      genes={f.genes.slice(0, f.kind === "effect" ? 1 : 6)}
      mono={f.kind !== "effect"}
      badges={f.class ? <ClassBadge c={f.class} /> : undefined}
      headline={t(f.kind === "effect" ? "archaic.freq_effect" : "archaic.freq_region")}
      rows={[]}
      details={
        <>
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <thead>
                <tr className="text-left text-muted-foreground">
                  <th className="py-1 pr-3 font-normal">{t("health.variant")}</th>
                  {(f.alleles[0]?.frequencies ?? []).map(([p]) => (
                    <th key={p} className="py-1 pr-3 font-normal">
                      {t(`pop.${p.toLowerCase()}`)}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {f.alleles.map((a) => (
                  <tr key={a.pos} className="border-t">
                    <td className="py-1 pr-3 font-mono">
                      {a.rsid ? `${a.rsid} · ` : ""}
                      {a.chrom}:{formatNumber(a.pos, lng)} · {t("archaic.archaic_allele", { allele: a.archaic_allele })}
                    </td>
                    {a.frequencies.map(([p, v]) => (
                      <td key={p} className="py-1 pr-3">
                        {formatPercent(v, lng, 1)}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <AlsoIn genes={f.genes} current="thousand_genomes" />
        </>
      }
    />
  );
}

function GeneItemCard({ g, regions }: { g: ArchaicGene; regions: Map<string, ArchaicRegion> }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title=""
      genes={[g.symbol]}
      mono
      headline={t("gene.location", {
        chrom: g.chrom,
        start: formatNumber(g.start, lng),
        end: formatNumber(g.end, lng),
        size: formatNumber(Math.max(1, Math.round((g.end - g.start) / 1000)), lng),
      })}
      rows={[]}
      details={
        <>
          {g.regions.map(([id, cls, copies]) => {
            const r = regions.get(id);
            return (
              <p key={id} className="text-xs">
                {t("archaic.gene_region", { cls: t(`archaic.class_m.${cls}`), copies: t(copies === 2 ? "archaic.copies_two" : "archaic.copies_one").toLowerCase(), span: r ? span(r.chrom, r.your_start, r.your_end, lng) : id })}
              </p>
            );
          })}
          {g.effects.map(([id, title]) => (
            <p key={id} className="text-xs">
              {t("archaic.gene_effect", { title })}
            </p>
          ))}
          <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(`https://www.ncbi.nlm.nih.gov/gene/?term=${encodeURIComponent(g.symbol)}%5Bsym%5D+AND+human%5Borgn%5D`)}>
            <ExternalLink /> {t("gene.ncbi")}
          </Button>
          <AlsoIn genes={[g.symbol]} current="genes" />
        </>
      }
    />
  );
}

/// What the file can and cannot say.
function Coverage({ a }: { a: ArchaicReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const c = a.coverage;
  const cls = ["neanderthal", "denisovan", "unattributed"];
  return (
    <>
      <CardHeader>
        <CardDescription>
          {t("archaic.coverage", { read: formatNumber(c.sites_read, lng), total: formatNumber(c.sprime_sites, lng), pct: formatPercent(c.sites_read / Math.max(1, c.sprime_sites), lng, 2) })}
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        <ul className="list-disc space-y-0.5 pl-5">
          {cls.map((k, i) => (
            <li key={k}>
              {t("archaic.coverage_regions", {
                cls: t(`archaic.class.${k}`),
                total: formatNumber(c.regions_total[i], lng),
                read: formatNumber(c.regions_read[i], lng),
                carried: formatNumber(c.regions_carried[i], lng),
              })}
            </li>
          ))}
        </ul>
        <p className="font-medium">{t("archaic.coverage_absence")}</p>
        {c.effects_unread.length > 0 && (
          <p>{t("archaic.coverage_unread", { list: a.effects.filter((e) => e.copies === null).map((e) => e.title).join("; ") })}</p>
        )}
        <p>{t("archaic.coverage_unreadable")}</p>
        {a.chip && <p className="text-muted-foreground">{t("archaic.coverage_chip")}</p>}
        {a.lifted && <p className="text-muted-foreground">{t("archaic.coverage_lifted", { placed: formatNumber(c.placed, lng) })}</p>}
        {a.imputed_positions > 0 && <p className="text-muted-foreground">{t("archaic.coverage_imputed", { count: c.sites_imputed })}</p>}
      </CardContent>
    </>
  );
}

/// The whole analysis, base by base and level by level, for printing or saving as PDF.
function ArchaicPrint({ a, label }: { a: ArchaicReport; label: (t: Tab) => string }) {
  const { t } = useTranslation();
  const regionsById = new Map(a.regions.map((r) => [r.id, r]));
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
  const effects = a.effects.filter((e) => e.copies !== null);
  return (
    <div className="print-only space-y-4">
      {section(
        "Sprime",
        t("base_tab.sprime"),
        RELIABILITY.map((r) => {
          const es = a.estimates.filter((e) => e.reliability === r);
          const rs = a.regions.filter((x) => x.reliability === r);
          return (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                es.length + rs.length,
                <>
                  {es.map((e) => (
                    <EstimateCard key={e.class} e={e} reference={a.reference} />
                  ))}
                  {rs.map((x) => (
                    <RegionCard key={x.id} r={x} />
                  ))}
                </>,
              )}
            </React.Fragment>
          );
        }),
      )}
      {section(
        label("studies"),
        t("base_tab.archaic_studies"),
        RELIABILITY.map((r) => {
          const list = effects.filter((e) => e.reliability === r);
          return (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                list.length,
                list.map((e) => <EffectCard key={e.id} e={e} />),
              )}
            </React.Fragment>
          );
        }),
      )}
      {(["vindija", "denisova"] as const).map((tab) => {
        const g = tab === "vindija" ? a.vindija : a.denisova;
        const id = tab === "vindija" ? "archaic_vindija" : "archaic_denisova";
        return (
          <React.Fragment key={tab}>
            {section(
              label(tab),
              t(`base_tab.${id}`),
              !g.installed ? (
                <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
              ) : (
                RELIABILITY.map((r) => {
                  const es = g.effects.filter((x) => x.reliability === r);
                  const rs = g.regions.filter((x) => x.reliability === r);
                  return (
                    <React.Fragment key={r}>
                      {sub(
                        t(`reliability.${r}`),
                        es.length + rs.length,
                        <>
                          {es.map((x) => (
                            <GenomeEffectCard key={x.effect} e={x} name={label(tab)} tab={tab} />
                          ))}
                          {rs.map((x) => (
                            <GenomeRegionCard key={x.region} g={x} region={regionsById.get(x.region)} name={label(tab)} tab={tab} />
                          ))}
                        </>,
                      )}
                    </React.Fragment>
                  );
                })
              ),
            )}
          </React.Fragment>
        );
      })}
      {section(
        "1000 Genomes",
        t("base_tab.archaic_thousand_genomes"),
        !a.thousand_genomes_installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : a.frequencies.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
        ) : (
          a.frequencies.map((f) => <FrequencyCard key={`${f.kind}-${f.id}`} f={f} region={regionsById.get(f.id)} />)
        ),
      )}
      {section(
        "RefSeq",
        t("base_tab.archaic_genes"),
        !a.genes_installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : a.genes.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
        ) : (
          a.genes.map((g) => <GeneItemCard key={g.symbol} g={g} regions={regionsById} />)
        ),
      )}
    </div>
  );
}
