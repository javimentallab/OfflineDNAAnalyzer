// Polygenic risk: PGS Catalog scores and where you fall among the people of 1000 Genomes.
// Same skeleton as Health and Medicines: one tab per database, inside them the
// reliability (Reliable / Doubtful / Unreliable), everything else as tags on the cards.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import i18n from "@/i18n";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink } from "lucide-react";
import type { PgsEvaluation, PgsMetric, PgsName, PgsScore, PolygenicReport } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { formatNumber, formatPercent, numberFormat } from "@/lib/utils";
import { byShownName } from "@/lib/popOrder";
import { byReliable, useFirstTab } from "@/lib/tabOrder";
import { tabTipOf, tabTitle } from "@/lib/tabTip";
import { withTab } from "@/lib/pgsTabs";
import { useApp, type Mode } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, FollowBanner, Hl, PagedList, ReliabilityTabs, SearchBox, SectionHeader, SectionIntro, usePrinting, useSectionRun, BaseUsedLine } from "@/components/Section";
import { PercentileChart } from "@/components/PercentileChart";
import { family } from "@/lib/tips";
import { BaseCard } from "@/pages/Bases";

type Tab = "pgs" | "kg";
/// The tabs in their written order (the order of a tie: see `byReliable`).
const TABS: Tab[] = ["pgs", "kg"];
const TAB_BASE: Record<Tab, string> = { pgs: "pgs_catalog", kg: "imputation_panel" };

/// Name in the interface language, and whether it is an automatic translation.
export function traitLabel(n: PgsName): { text: string; automatic: boolean } {
  // `local` is in the language of the analysis: in English the original name is the right one.
  if (n.local && !i18n.language.startsWith("en")) return { text: n.local, automatic: n.origin === "automatic" && n.local.toLowerCase() !== n.en.toLowerCase() };
  return { text: n.en, automatic: false };
}

function pct(x: number, lng: string) {
  return formatNumber(Math.round(x), lng);
}

/// Fixed decimals (z, agreement) or up to `digits` (published metrics, as written).
function dec(x: number, lng: string, digits = 2, fixed = true) {
  return numberFormat(lng, { maximumFractionDigits: digits, minimumFractionDigits: fixed ? digits : 0 }).format(x);
}

function metricText(m: PgsMetric, t: TFunction, lng: string) {
  const ci = m.low !== null && m.high !== null ? ` [${dec(m.low, lng, 3, false)}–${dec(m.high, lng, 3, false)}]` : "";
  return `${t(`polygenic.metric.${m.kind}`)} ${dec(m.value, lng, 3, false)}${ci}`;
}

/// Where the score sits, in words: low, middle or high part of the population.
function band(p: number): "low" | "mid" | "high" {
  return p < 20 ? "low" : p > 80 ? "high" : "mid";
}

/// Your share of an ancestry (lower-case code of the PGS Catalog), 0-1.
function shareOf(r: PolygenicReport, code: string): number {
  return r.ancestry.components.find((c) => c.code.toLowerCase() === code)?.share ?? 0;
}

/// Evaluations to show first: in the ancestries you have most of, then the largest.
function bestEvaluations(s: PgsScore, r: PolygenicReport): PgsEvaluation[] {
  return [...s.evaluations].sort((a, b) => shareOf(r, b.ancestry) - shareOf(r, a.ancestry) || (b.individuals ?? 0) - (a.individuals ?? 0));
}

/// A single population when one component is (almost) everything, else null.
function singlePop(r: PolygenicReport): string | null {
  const top = [...r.ancestry.components].sort((a, b) => b.share - a.share)[0];
  return top && top.share >= 0.995 ? top.code : null;
}

/// The blended reference in words: "South Asia 53 % · Europe 47 %" (components of 5 % or more).
function refText(r: PolygenicReport, t: TFunction, lng: string): string {
  return [...r.ancestry.components]
    .filter((c) => c.share >= 0.05)
    .sort((a, b) => b.share - a.share)
    .map((c) => `${t(`polygenic.component.${c.code.toLowerCase()}`)} ${formatPercent(c.share, lng, 0)}`)
    .join(" · ");
}

export default function PolygenicPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, polygenic: whole, analyse: run } = useApp();
  // Only its own scores: those of Mind and behaviour and of Blood tests go in Traits and Health.
  const polygenic = React.useMemo(() => withTab(whole, "polygenic"), [whole]);
  const { busy, imputing, error, panelReady } = useSectionRun("polygenic");
  const printing = usePrinting();
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  // What each tab shows in its «Fiable» sub-tab, on the whole analysis (not the search nor the
  // followed score): the tabs go by it, most first (decided by the author, 1-dic). Both show
  // every score; 0 while the tab's database is not installed (it shows its download). The
  // 1000 Genomes tab is not population data apart from you: it shows your scores placed among
  // its people, so it goes in this order too.
  const reliableIn = (tab: Tab) =>
    !polygenic || bases.some((b) => b.source.id === TAB_BASE[tab] && !b.current) ? 0 : polygenic.scores.filter((s) => s.reliability === "good").length;
  const tabOrder = byReliable(TABS, reliableIn);
  const [topTab, setTopTab] = useFirstTab(tabOrder);

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  // The scores, the reference people and, for files on another build, the equivalences.
  const neededIds = ["pgs_catalog", "imputation_panel", ...(liftId ? [liftId] : [])];
  const needed = bases.filter((b) => neededIds.includes(b.source.id));
  const ready = needed.length === neededIds.length && needed.every((b) => b.current);
  const analyse = (mode: Mode) => {
    if (!opened || !ready || busy) return;
    run("polygenic", mode);
  };

  const q = query.trim().toLowerCase();
  const scores = (polygenic?.scores ?? []).filter(
    (s) =>
      (!followed || s.id === followed) &&
      (!q ||
        s.id.toLowerCase().includes(q) ||
        traitLabel(s.trait_name).text.toLowerCase().includes(q) ||
        s.trait_name.en.toLowerCase().includes(q) ||
        t(`polygenic.category.${s.category}`).toLowerCase().includes(q)),
  );
  const follow = React.useCallback((id: string, tab?: string) => {
    setFollowed(id);
    if (tab) setTopTab(tab);
  }, [setTopTab]);
  // Every score is in both tabs: the PGS Catalog gives it, 1000 Genomes places it; in the order
  // of the tabs.
  const orderKey = tabOrder.join();
  const followApi = React.useMemo(
    () => ({
      follow,
      tabsFor: (id: string) =>
        polygenic?.scores.some((s) => s.id === id)
          ? (orderKey.split(",") as Tab[]).map((tab) => ({ tab, label: t(`polygenic.tab_name.${tab}`) }))
          : [],
    }),
    [polygenic, follow, orderKey, t],
  );
  const followedScore = polygenic?.scores.find((s) => s.id === followed);
  const newBases = polygenic
    ? bases.filter((b) => b.current && (b.source.id === liftId || b.source.id === "pgs_catalog") && !polygenic.bases_used.some((u) => u.id === b.source.id))
    : [];

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.polygenic")}
        subtitle={t("polygenic.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!polygenic}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!polygenic} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {polygenic && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("polygenic.search")} />
          <FollowBanner
            gene={followed}
            text={followedScore ? t("polygenic.following", { name: traitLabel(followedScore.trait_name).text }) : undefined}
            onStop={() => setFollowed(null)}
          />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {tabOrder.map((tab) => {
                  // Every score is in both tabs; none while the tab's database is not installed.
                  const n = bases.some((b) => b.source.id === TAB_BASE[tab] && !b.current) ? 0 : scores.length;
                  return (
                    <TabsTrigger key={tab} value={tab} tip={tabTipOf(t, tab, t(`tip.tab.${tab === "kg" ? "polygenic_kg" : "pgs"}`))} className={followed && n === 0 ? "opacity-50" : undefined}>
                      <Hl on={!!followed && n > 0}>{t(`polygenic.tab_name.${tab}`)}</Hl>
                      <Count n={n} />
                    </TabsTrigger>
                  );
                })}
              </TabsList>
              {TABS.map((tab) => {
                const base = bases.find((b) => b.source.id === TAB_BASE[tab]);
                return (
                  <TabsContent key={tab} value={tab} className="space-y-3">
                    {base && !base.current ? (
                      <>
                        <p className="text-sm">{t("health.tab_needs_base")}</p>
                        <BaseCard b={base} compact />
                      </>
                    ) : (
                      <>
                        {scores.length > 0 && <TabNote tab={tab} />}
                        <ReliabilityTabs
                          followed={!!followed}
                          count={(rel) => scores.filter((s) => s.reliability === rel).length}
                          tip={(rel) => t(`tip.rel.polygenic.${rel}`)}
                          render={(rel) => (
                            <PagedList
                              items={scores.filter((s) => s.reliability === rel)}
                              render={(s) =>
                                tab === "pgs" ? <ScoreCard key={s.id} s={s} r={polygenic} onFollow={follow} /> : <PopulationCard key={s.id} s={s} r={polygenic} onFollow={follow} />
                              }
                            />
                          )}
                        />
                      </>
                    )}
                  </TabsContent>
                );
              })}
            </Tabs>
          </FollowContext.Provider>
          {printing && <PolygenicPrint r={polygenic} tabs={tabOrder} />}

          <Fold title={t("polygenic.coverage_title")}>
            <CardHeader>
              <CardDescription>{t("polygenic.coverage_intro")}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              <CoverageTable r={polygenic} />
              <p>{t("polygenic.calibration_note")}</p>
              {polygenic.imputed_positions === 0 && panelReady && <p>{t("polygenic.imputation_hint")}</p>}
              {polygenic.imputed_positions > 0 && <p>{t("polygenic.imputed_note", { count: polygenic.imputed_positions, n: formatNumber(polygenic.imputed_positions, lng) })}</p>}
              <p className="text-muted-foreground">{t("polygenic.not_destiny")}</p>
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {polygenic.bases_used.map((u) => (
                <BaseUsedLine key={u.id} id={u.id} version={u.version} role={t(`base_role_polygenic.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })} />
              ))}
              <Button variant="link" size="sm" className="no-print h-auto" onClick={() => setPage("bases")}>
                {t("nav.bases")}
              </Button>
            </CardContent>
          </Fold>
          <p className="text-xs text-muted-foreground">{t("polygenic.sources_note")}</p>
        </>
      )}
    </div>
  );
}

/// The trait as the card title: pressing it follows the score in every tab.
function FollowTitle({ s, onFollow }: { s: PgsScore; onFollow: (id: string) => void }) {
  const { t } = useTranslation();
  const name = traitLabel(s.trait_name).text;
  return (
    <button className="inline-flex items-center gap-1 text-start hover:text-primary hover:underline" title={t("polygenic.follow_this", { name })} onClick={() => onFollow(s.id)}>
      {name}
      <Crosshair className="no-print size-3.5 opacity-60" />
    </button>
  );
}

function Tags({ s }: { s: PgsScore }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const used = s.read + s.deduced;
  return (
    <>
      <ReliabilityBadge r={s.reliability} />
      <Badge variant="secondary">{t(`polygenic.category.${s.category}`)}</Badge>
      <Badge variant="outline">{t(s.measure ? "polygenic.kind.measure" : "polygenic.kind.disease")}</Badge>
      {s.sex && <Badge variant="outline">{t(`polygenic.sex.${s.sex}`)}</Badge>}
      {s.deduced > 0 && (
        <Badge variant="outline" tip={t("polygenic.deduced_help")}>
          {t("polygenic.deduced_tag", { pct: formatPercent(s.deduced / Math.max(1, used), lng, 0) })}
        </Badge>
      )}
    </>
  );
}

function NameNote({ s }: { s: PgsScore }) {
  const { t } = useTranslation();
  return traitLabel(s.trait_name).automatic ? <span className="ms-1.5 text-xs font-normal text-muted-foreground">({t("condition.automatic")})</span> : null;
}

function reasonText(x: PgsScore["reasons"][number], t: (k: string, o?: Record<string, unknown>) => string, lng: string): string {
  return t(`polygenic.reason.${x.code}`, {
    r: x.value === null ? "" : dec(x.value, lng),
    // Shares 0-1 (panel coverage, part of your ancestry).
    pct: x.value === null ? "" : formatPercent(x.value, lng, 0),
    // Percentile points (the percentile margin).
    points: x.value === null ? "" : formatNumber(Math.round(x.value), lng),
  });
}

/// The reasons that come from the reading of the file (crates/dna-polygenic `cap` and the HLA
/// region), not from what the PGS Catalog says of the score: they are what lowers its level.
// agreement_*: analyses saved before 2-dic, when the agreement set the level.
const READING_REASONS = new Set(["nothing_read", "shift_very_high", "shift_high", "agreement_very_low", "agreement_low", "panel_low", "panel_partial", "hla_heavy"]);

/** Why the reading lowered the score, for the card's warning (decided by the author, 1-dic). */
function useLoweredReasons(s: PgsScore): string[] {
  const { t, i18n } = useTranslation();
  return s.reasons.filter((x) => READING_REASONS.has(x.code)).map((x) => reasonText(x, t, i18n.language));
}

function Reasons({ s }: { s: PgsScore }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  if (s.reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 ps-5 text-xs text-muted-foreground">
      {s.reasons.map((x) => (
        <li key={x.code}>{reasonText(x, t, lng)}</li>
      ))}
    </ul>
  );
}

function Shares({ list }: { list: { code: string; pct: number }[] }) {
  const { t, i18n } = useTranslation();
  if (list.length === 0) return <>{t("polygenic.not_reported")}</>;
  return <>{list.map((x) => `${t(`polygenic.ancestry.${x.code}`)} ${formatPercent(x.pct / 100, i18n.language, 0)}`).join(" · ")}</>;
}

/// What the PGS Catalog says of the score, and where you fall with it.
/// (The cards are drawn again only when what they show changes: changing tab drew every card
/// of the page again, those of the tab being left too.)
/// Also the card of Mind and behaviour (Traits) and Blood tests (Health): `about` goes first in
/// its details, and `current` is its tab for «Also in».
export const ScoreCard = React.memo(function ScoreCard({
  s,
  r,
  onFollow,
  about,
  current = "pgs",
}: {
  s: PgsScore;
  r: PolygenicReport;
  onFollow: (id: string) => void;
  about?: React.ReactNode;
  current?: string;
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const single = singlePop(r);
  const pop = single ? t(`pop.${single.toLowerCase()}`) : "";
  const evals = bestEvaluations(s, r);
  const used = s.read + s.deduced;
  const headline = single ? t("polygenic.headline", { pct: pct(s.percentile, lng), pop }) : t("polygenic.headline_mix", { pct: pct(s.percentile, lng), ref: refText(r, t, lng) });
  const loweredReasons = useLoweredReasons(s);
  return (
    <ResultCard
      // Chart, figures and tables: more than half a page, so on paper it may go on in the next
      // page instead of leaving the rest blank (9-dic); the chart stays whole.
      printLoose
      lowered={{ from: s.source_level, to: s.reliability, reasons: loweredReasons }}
      title={
        <>
          <FollowTitle s={s} onFollow={onFollow} />
          <NameNote s={s} />
        </>
      }
      badges={<Tags s={s} />}
      subtitle={
        <span className="text-muted-foreground">
          {s.id} · {s.citation.replace(/\. doi:.*$/, "")}
        </span>
      }
      headline={`${headline} ${t(`polygenic.band${s.measure ? "_measure" : ""}.${band(s.percentile)}`)}`}
      rows={[]}
      details={
        <>
          {about}
          <PercentileChart
            density={s.density}
            z={s.z}
            label={t("polygenic.chart_you", { pct: pct(s.percentile, lng) })}
            axisLabel={single ? t("polygenic.chart_axis", { pop }) : t("polygenic.chart_axis_mix")}
          />
          <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-xs sm:grid-cols-4">
            <div>
              <dt className="text-muted-foreground">{t("polygenic.percentile")}</dt>
              <dd>{pct(s.percentile, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("polygenic.z")}</dt>
              <dd>{(s.z > 0 ? "+" : "") + dec(s.z, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("polygenic.variants_used")}</dt>
              <dd>
                {t("polygenic.used_of", { used: formatNumber(used, lng), total: formatNumber(s.variants, lng), pct: formatPercent(used / Math.max(1, s.variants), lng, 0) })}
              </dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("polygenic.agreement")}</dt>
              <dd>{dec(s.agreement, lng)}</dd>
            </div>
            {s.percentile_shift !== undefined && (
              <div className="col-span-2">
                <dt className="text-muted-foreground">{t("polygenic.shift")}</dt>
                <dd>{t("polygenic.shift_value", { points: formatNumber(Math.round(s.percentile_shift), lng) })}</dd>
              </div>
            )}
            <div className="col-span-2">
              <dt className="text-muted-foreground">{t("polygenic.method_label")}</dt>
              <dd>{t(`polygenic.method.${s.method}`)}</dd>
            </div>
            {/* The PGS Catalog gives two cohorts: the study the variants come from (GWAS) and the
                people the score was fitted with. When they differ both are shown, since the level
                weighs both (e.g. a European fit of a multi-ancestry GWAS). */}
            {s.dev_ancestry.length > 0 && s.gwas_ancestry.length > 0 && JSON.stringify(s.dev_ancestry) !== JSON.stringify(s.gwas_ancestry) ? (
              <>
                <div className="col-span-2">
                  <dt className="text-muted-foreground">{t("polygenic.gwas_in")}</dt>
                  <dd>
                    <Shares list={s.gwas_ancestry} />
                  </dd>
                </div>
                <div className="col-span-2">
                  <dt className="text-muted-foreground">{t("polygenic.fitted_in")}</dt>
                  <dd>
                    <Shares list={s.dev_ancestry} />
                  </dd>
                </div>
              </>
            ) : (
              <div className="col-span-2">
                <dt className="text-muted-foreground">{t("polygenic.developed_in")}</dt>
                <dd>
                  <Shares list={s.dev_ancestry.length ? s.dev_ancestry : s.gwas_ancestry} />
                </dd>
              </div>
            )}
            <div className="col-span-2">
              <dt className="text-muted-foreground">{t("polygenic.dev_match")}</dt>
              <dd>{formatPercent(s.dev_share / 100, lng, 0)}</dd>
            </div>
          </dl>
          {evals.length > 0 ? (
            <div className="text-xs">
              <p className="font-medium">{t("polygenic.performance", { count: s.evaluations.length })}</p>
              <ul className="list-disc space-y-0.5 ps-5">
                {evals.slice(0, 3).map((e, i) => (
                  <li key={i}>
                    {e.metrics.map((m, j) => (
                      <React.Fragment key={j}>
                        {j > 0 && " · "}
                        <Tip text={t(`tip.metric.${m.kind}`, { defaultValue: "" })}>{metricText(m, t, lng)}</Tip>
                      </React.Fragment>
                    ))}{" "}
                    —{" "}
                    {e.individuals && e.individuals >= 10
                      ? t("polygenic.eval_in", { ancestry: t(`polygenic.ancestry.${e.ancestry}`), n: formatNumber(e.individuals, lng) })
                      : t("polygenic.eval_anc", { ancestry: t(`polygenic.ancestry.${e.ancestry}`) })}
                    {e.independent ? ` (${t("polygenic.independent")})` : ""}
                  </li>
                ))}
              </ul>
            </div>
          ) : (
            <p className="text-xs">{t("polygenic.no_performance")}</p>
          )}
          <Reasons s={s} />
          {!s.licence_default && <p className="text-xs text-fair">{t("polygenic.licence_custom")}</p>}
          <div className="no-print flex flex-wrap gap-3">
            <Button variant="link" size="sm" className="h-auto" onClick={() => void openUrl(`https://www.pgscatalog.org/score/${s.id}/`)}>
              <ExternalLink /> {t("polygenic.open_pgs")}
            </Button>
            {s.doi && (
              <Button variant="link" size="sm" className="h-auto" onClick={() => void openUrl(`https://doi.org/${s.doi}`)}>
                <ExternalLink /> {t("polygenic.open_paper")}
              </Button>
            )}
          </div>
          <AlsoIn genes={[s.id]} current={current} />
        </>
      }
    />
  );
});

/// What 1000 Genomes says of the score: your place against your blend and in each population.
const PopulationCard = React.memo(function PopulationCard({ s, r, onFollow }: { s: PgsScore; r: PolygenicReport; onFollow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const printing = usePrinting();
  // The curve shown: your blend, or one population on its own.
  const [curve, setCurve] = React.useState<string>("mix");
  const shown = curve === "mix" ? null : s.by_population.find((p) => p.code === curve);
  const top = [...r.ancestry.components].sort((a, b) => b.share - a.share)[0]?.code;
  // Continents alphabetically by the names shown (the analysis gives them Europe first).
  const byPop = byShownName(s.by_population, lng, (p) => t(`pop.${p.code.toLowerCase()}`));
  const loweredReasons = useLoweredReasons(s);
  return (
    <ResultCard
      // Chart, figures and tables: more than half a page, so on paper it may go on in the next
      // page instead of leaving the rest blank (9-dic); the chart stays whole.
      printLoose
      lowered={{ from: s.source_level, to: s.reliability, reasons: loweredReasons }}
      title={
        <>
          <FollowTitle s={s} onFollow={onFollow} />
          <NameNote s={s} />
        </>
      }
      badges={<Tags s={s} />}
      subtitle={
        <span className="text-muted-foreground">{s.id}</span>
      }
      headline={t("polygenic.kg_headline", { ref: refText(r, t, lng), pct: pct(s.percentile, lng) })}
      rows={[]}
      details={
        <>
          {!printing && (
            <div className="no-print flex flex-wrap items-center gap-1 text-xs">
              <span className="me-1 text-muted-foreground">{t("polygenic.curve_of")}:</span>
              {["mix", ...byPop.filter((p) => p.density.length).map((p) => p.code)].map((c) => (
                <Button key={c} size="sm" variant={curve === c ? "secondary" : "ghost"} className="h-6 px-2 text-xs" onClick={() => setCurve(c)}>
                  {c === "mix" ? t("polygenic.your_mix") : t(`pop.${c.toLowerCase()}`)}
                </Button>
              ))}
            </div>
          )}
          {shown ? (
            <PercentileChart
              density={shown.density}
              z={shown.z}
              label={t("polygenic.chart_you", { pct: pct(shown.percentile, lng) })}
              axisLabel={t("polygenic.chart_axis", { pop: t(`pop.${shown.code.toLowerCase()}`) })}
            />
          ) : (
            <PercentileChart density={s.density} z={s.z} label={t("polygenic.chart_you", { pct: pct(s.percentile, lng) })} axisLabel={t("polygenic.chart_axis_mix")} />
          )}
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <thead>
                <tr className="text-start text-muted-foreground">
                  <th className="py-1 pe-3 font-normal">{t("polygenic.col.population")}</th>
                  <th className="py-1 pe-3 font-normal">{t("polygenic.col.share")}</th>
                  <th className="py-1 pe-3 font-normal">{t("polygenic.col.people")}</th>
                  <th className="py-1 pe-3 font-normal">{t("polygenic.percentile")}</th>
                  <th className="py-1 pe-3 font-normal">{t("polygenic.z")}</th>
                  <th className="py-1 pe-3 font-normal">{t("polygenic.agreement")}</th>
                </tr>
              </thead>
              <tbody>
                <tr className="border-t font-medium">
                  <td className="py-1 pe-3">{t("polygenic.your_mix")}</td>
                  <td className="py-1 pe-3">{formatPercent(1, lng, 0)}</td>
                  <td className="py-1 pe-3">—</td>
                  <td className="py-1 pe-3">{s.density.length ? pct(s.percentile, lng) : "—"}</td>
                  <td className="py-1 pe-3">{s.density.length ? (s.z > 0 ? "+" : "") + dec(s.z, lng) : "—"}</td>
                  <td className="py-1 pe-3">{s.density.length ? dec(s.agreement, lng) : "—"}</td>
                </tr>
                {byPop.map((p) => (
                  <tr key={p.code} className={p.code === top ? "border-t font-medium" : "border-t"}>
                    <td className="py-1 pe-3">{t(`pop.${p.code.toLowerCase()}`)}</td>
                    <td className="py-1 pe-3">{formatPercent(shareOf(r, p.code.toLowerCase()), lng, 0)}</td>
                    <td className="py-1 pe-3">{formatNumber(p.samples, lng)}</td>
                    <td className="py-1 pe-3">{p.density.length ? pct(p.percentile, lng) : "—"}</td>
                    <td className="py-1 pe-3">{p.density.length ? (p.z > 0 ? "+" : "") + dec(p.z, lng) : "—"}</td>
                    <td className="py-1 pe-3">{p.density.length ? dec(p.agreement, lng) : "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="text-xs text-muted-foreground">{t("polygenic.kg_note", { panel: formatNumber(s.in_panel, lng), total: formatNumber(s.variants, lng) })}</p>
          <AlsoIn genes={[s.id]} current="kg" />
        </>
      }
    />
  );
});

/// What is the same for every card of a tab, once above its levels (it was in each card, 9-dic):
/// how to read OR, HR, AUC… («pgs», and the tabs of Traits and Health with these scores), and
/// which 1000 Genomes people make each population («kg»).
export function TabNote({ tab }: { tab: Tab }) {
  const { t } = useTranslation();
  return <p className="text-xs text-muted-foreground">{t(tab === "pgs" ? "polygenic.metrics_help" : "polygenic.kg_pops_note")}</p>;
}

function CoverageTable({ r }: { r: PolygenicReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <thead>
          <tr className="text-start text-muted-foreground">
            <th className="py-1 pe-3 font-normal">{t("polygenic.col.score")}</th>
            <th className="py-1 pe-3 font-normal">{t("polygenic.col.variants")}</th>
            <th className="py-1 pe-3 font-normal">{t("polygenic.col.in_panel")}</th>
            <th className="py-1 pe-3 font-normal">{t("polygenic.col.read")}</th>
            <th className="py-1 pe-3 font-normal">{t("polygenic.col.deduced")}</th>
            <th className="py-1 pe-3 font-normal">{t("polygenic.agreement")}</th>
          </tr>
        </thead>
        <tbody>
          {r.scores.map((s) => (
            <tr key={s.id} className="border-t">
              <td className="py-1 pe-3">
                {traitLabel(s.trait_name).text} <span className="text-muted-foreground">({s.id})</span>
              </td>
              <td className="py-1 pe-3">{formatNumber(s.variants, lng)}</td>
              <td className="py-1 pe-3">{formatNumber(s.in_panel, lng)}</td>
              <td className="py-1 pe-3">{formatNumber(s.read, lng)}</td>
              <td className="py-1 pe-3">{formatNumber(s.deduced, lng)}</td>
              <td className="py-1 pe-3">{dec(s.agreement, lng)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/// The whole analysis, base by base and level by level, for printing or saving as PDF; the
/// databases in the order of the tabs.
function PolygenicPrint({ r, tabs }: { r: PolygenicReport; tabs: Tab[] }) {
  const { t } = useTranslation();
  return (
    <div className="print-only space-y-4">
      {tabs.map((tab) => (
        <section key={tab} className="space-y-3 pt-4">
          <h2 className="border-b pb-1 text-xl font-semibold">{tabTitle(t, tab, t(`polygenic.tab_name.${tab}`))}</h2>
          <p className="text-sm">{t(`polygenic.tab.${tab}`)}</p>
          {r.scores.length > 0 && <TabNote tab={tab} />}
          {RELIABILITY_LEVELS.map((rel) => {
            const list = r.scores.filter((s) => s.reliability === rel);
            return (
              <div key={rel} className="space-y-2">
                <h3 className="text-base font-semibold">
                  {t(`reliability.${rel}`)} ({list.length})
                </h3>
                {list.length === 0 ? (
                  <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
                ) : (
                  list.map((s) => (tab === "pgs" ? <ScoreCard key={s.id} s={s} r={r} onFollow={() => {}} /> : <PopulationCard key={s.id} s={s} r={r} onFollow={() => {}} />))
                )}
              </div>
            );
          })}
        </section>
      ))}
    </div>
  );
}
