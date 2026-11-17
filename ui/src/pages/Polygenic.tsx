// Polygenic risk: PGS Catalog scores and where you fall among the people of 1000 Genomes.
// Same skeleton as Health and Medicines: one tab per database, inside them the
// reliability (Reliable / Doubtful / Unreliable), everything else as tags on the cards.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink } from "lucide-react";
import type { PgsEvaluation, PgsMetric, PgsName, PgsScore, PolygenicReport, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { PercentileChart } from "@/components/PercentileChart";
import { family } from "@/pages/Bases";
import { BaseCard } from "@/pages/Bases";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "pgs" | "kg";
const TAB_BASE: Record<Tab, string> = { pgs: "pgs_catalog", kg: "imputation_panel" };

/// Name in the interface language, and whether it is an automatic translation.
export function traitLabel(n: PgsName): { text: string; automatic: boolean } {
  if (n.local) return { text: n.local, automatic: n.origin === "automatic" && n.local.toLowerCase() !== n.en.toLowerCase() };
  return { text: n.en, automatic: false };
}

function pct(x: number, lng: string) {
  return formatNumber(Math.round(x), lng);
}

/// Fixed decimals (z, agreement) or up to `digits` (published metrics, as written).
function dec(x: number, lng: string, digits = 2, fixed = true) {
  return new Intl.NumberFormat(lng, { maximumFractionDigits: digits, minimumFractionDigits: fixed ? digits : 0 }).format(x);
}

function metricText(m: PgsMetric, t: TFunction, lng: string) {
  const ci = m.low !== null && m.high !== null ? ` [${dec(m.low, lng, 3, false)}–${dec(m.high, lng, 3, false)}]` : "";
  return `${t(`polygenic.metric.${m.kind}`)} ${dec(m.value, lng, 3, false)}${ci}`;
}

/// Where the score sits, in words: low, middle or high part of the population.
function band(p: number): "low" | "mid" | "high" {
  return p < 20 ? "low" : p > 80 ? "high" : "mid";
}

/// Evaluations to show first: in your population, then the largest.
function bestEvaluations(s: PgsScore, closest: string): PgsEvaluation[] {
  const mine = closest.toLowerCase();
  return [...s.evaluations].sort((a, b) => Number(b.ancestry === mine) - Number(a.ancestry === mine) || (b.individuals ?? 0) - (a.individuals ?? 0));
}

export default function PolygenicPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, polygenic, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.polygenic;
  const printing = usePrinting();
  const imputing = running.polygenic === "imputed" ? imputingAll : null;
  const err = analysisErrors.polygenic;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<Tab>("pgs");

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  // The scores, the reference people and, for files on another build, the equivalences.
  const neededIds = ["pgs_catalog", "imputation_panel", ...(liftId ? [liftId] : [])];
  const needed = bases.filter((b) => neededIds.includes(b.source.id));
  const ready = needed.length === neededIds.length && needed.every((b) => b.current);
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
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
    if (tab) setTopTab(tab as Tab);
  }, []);
  // Every score is in both tabs: the PGS Catalog gives it, 1000 Genomes places it.
  const followApi = React.useMemo(
    () => ({
      follow,
      tabsFor: (id: string) =>
        polygenic?.scores.some((s) => s.id === id)
          ? [
              { tab: "pgs", label: "PGS Catalog" },
              { tab: "kg", label: "1000 Genomes" },
            ]
          : [],
    }),
    [polygenic, follow],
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
            <Tabs value={topTab} onValueChange={(v) => setTopTab(v as Tab)} className="no-print">
              <TabsList className="no-print">
                {(["pgs", "kg"] as Tab[]).map((tab) => (
                  <TabsTrigger key={tab} value={tab} className={followed && scores.length === 0 ? "opacity-50" : undefined}>
                    <Hl on={!!followed && scores.length > 0}>{tab === "pgs" ? "PGS Catalog" : "1000 Genomes"}</Hl>
                    {followed && <Count n={scores.length} />}
                  </TabsTrigger>
                ))}
              </TabsList>
              {(["pgs", "kg"] as Tab[]).map((tab) => {
                const base = bases.find((b) => b.source.id === TAB_BASE[tab]);
                return (
                  <TabsContent key={tab} value={tab} className="space-y-3">
                    <p className="text-sm text-muted-foreground">{t(`polygenic.tab.${tab}`)}</p>
                    {base && !base.current ? (
                      <>
                        <p className="text-sm">{t("health.tab_needs_base")}</p>
                        <BaseCard b={base} compact />
                      </>
                    ) : (
                      <>
                        {tab === "kg" && <ClosestCard r={polygenic} />}
                        {/* Opens on the first level with results. */}
                        <Tabs defaultValue={RELIABILITY.find((rel) => scores.some((s) => s.reliability === rel)) ?? "good"}>
                          <TabsList className="no-print">
                            {RELIABILITY.map((rel) => {
                              const n = scores.filter((s) => s.reliability === rel).length;
                              return (
                                <TabsTrigger key={rel} value={rel}>
                                  <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                                </TabsTrigger>
                              );
                            })}
                          </TabsList>
                          {RELIABILITY.map((rel) => (
                            <TabsContent key={rel} value={rel} className="space-y-3">
                              <p className="text-sm text-muted-foreground">{t(`polygenic.rel_intro.${rel}`)}</p>
                              <PagedList
                                items={scores.filter((s) => s.reliability === rel)}
                                render={(s) =>
                                  tab === "pgs" ? <ScoreCard key={s.id} s={s} r={polygenic} onFollow={follow} /> : <PopulationCard key={s.id} s={s} r={polygenic} onFollow={follow} />
                                }
                              />
                            </TabsContent>
                          ))}
                        </Tabs>
                      </>
                    )}
                  </TabsContent>
                );
              })}
            </Tabs>
          </FollowContext.Provider>
          {printing && <PolygenicPrint r={polygenic} />}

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
                <p key={u.id}>
                  <span className="font-medium">{t(`base_name.${u.id}`)}</span> <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_polygenic.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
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
    <button className="inline-flex items-center gap-1 text-left hover:text-primary hover:underline" title={t("polygenic.follow_this", { name })} onClick={() => onFollow(s.id)}>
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
        <Badge variant="outline" title={t("polygenic.deduced_help")}>
          {t("polygenic.deduced_tag", { pct: formatPercent(s.deduced / Math.max(1, used), lng, 0) })}
        </Badge>
      )}
    </>
  );
}

function NameNote({ s }: { s: PgsScore }) {
  const { t } = useTranslation();
  return traitLabel(s.trait_name).automatic ? <span className="ml-1.5 text-xs font-normal text-muted-foreground">({t("condition.automatic")})</span> : null;
}

function Reasons({ s }: { s: PgsScore }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  if (s.reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {s.reasons.map((x) => (
        <li key={x.code}>
          {t(`polygenic.reason.${x.code}`, {
            r: x.value === null ? "" : dec(x.value, lng),
            pct: x.value === null ? "" : formatPercent(x.code.startsWith("panel") ? x.value : x.value / 100, lng, 0),
          })}
        </li>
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
function ScoreCard({ s, r, onFollow }: { s: PgsScore; r: PolygenicReport; onFollow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const pop = t(`pop.${r.closest.toLowerCase()}`);
  const mine = s.by_population.find((p) => p.code === r.closest);
  const evals = bestEvaluations(s, r.closest);
  const used = s.read + s.deduced;
  return (
    <ResultCard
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
      headline={`${t("polygenic.headline", { pct: pct(s.percentile, lng), pop })} ${t(`polygenic.band${s.measure ? "_measure" : ""}.${band(s.percentile)}`)}`}
      rows={[]}
      details={
        <>
          {mine && <PercentileChart density={mine.density} z={s.z} label={t("polygenic.chart_you", { pct: pct(s.percentile, lng) })} axisLabel={t("polygenic.chart_axis", { pop })} />}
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
            <div className="col-span-2">
              <dt className="text-muted-foreground">{t("polygenic.method_label")}</dt>
              <dd>{t(`polygenic.method.${s.method}`)}</dd>
            </div>
            <div className="col-span-2">
              <dt className="text-muted-foreground">{t("polygenic.developed_in")}</dt>
              <dd>
                <Shares list={s.dev_ancestry.length ? s.dev_ancestry : s.gwas_ancestry} />
              </dd>
            </div>
          </dl>
          {evals.length > 0 ? (
            <div className="text-xs">
              <p className="font-medium">{t("polygenic.performance", { count: s.evaluations.length })}</p>
              <ul className="list-disc space-y-0.5 pl-5">
                {evals.slice(0, 3).map((e, i) => (
                  <li key={i}>
                    {e.metrics.map((m) => metricText(m, t, lng)).join(" · ")} —{" "}
                    {e.individuals && e.individuals >= 10
                      ? t("polygenic.eval_in", { ancestry: t(`polygenic.ancestry.${e.ancestry}`), n: formatNumber(e.individuals, lng) })
                      : t("polygenic.eval_anc", { ancestry: t(`polygenic.ancestry.${e.ancestry}`) })}
                    {e.independent ? ` (${t("polygenic.independent")})` : ""}
                  </li>
                ))}
              </ul>
              <p className="text-muted-foreground">{t("polygenic.metrics_help")}</p>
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
          <AlsoIn genes={[s.id]} current="pgs" />
        </>
      }
    />
  );
}

/// What 1000 Genomes says of the score: your place in each of its populations.
function PopulationCard({ s, r, onFollow }: { s: PgsScore; r: PolygenicReport; onFollow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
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
      headline={t("polygenic.kg_headline", { pop: t(`pop.${r.closest.toLowerCase()}`), pct: pct(s.percentile, lng) })}
      rows={[]}
      details={
        <>
          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <thead>
                <tr className="text-left text-muted-foreground">
                  <th className="py-1 pr-3 font-normal">{t("polygenic.col.population")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.col.people")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.percentile")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.z")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.agreement")}</th>
                </tr>
              </thead>
              <tbody>
                {s.by_population.map((p) => (
                  <tr key={p.code} className={p.code === r.closest ? "border-t font-medium" : "border-t"}>
                    <td className="py-1 pr-3">
                      {t(`pop.${p.code.toLowerCase()}`)}
                      {p.code === r.closest ? ` (${t("polygenic.closest_short")})` : ""}
                    </td>
                    <td className="py-1 pr-3">{formatNumber(p.samples, lng)}</td>
                    <td className="py-1 pr-3">{p.density.length ? pct(p.percentile, lng) : "—"}</td>
                    <td className="py-1 pr-3">{p.density.length ? (p.z > 0 ? "+" : "") + dec(p.z, lng) : "—"}</td>
                    <td className="py-1 pr-3">{p.density.length ? dec(p.agreement, lng) : "—"}</td>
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
}

/// The population of 1000 Genomes closest to the file: the one every percentile uses.
function ClosestCard({ r }: { r: PolygenicReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const others = [...r.populations].sort((a, b) => b.log_likelihood - a.log_likelihood);
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardTitle>{t("polygenic.closest_title", { pop: t(`pop.${r.closest.toLowerCase()}`) })}</CardTitle>
      </CardHeader>
      <CardContent className="space-y-1 text-sm">
        <p>{r.ancestry_sites > 0 ? t("polygenic.closest_desc", { n: formatNumber(r.ancestry_sites, lng) }) : t("polygenic.closest_none")}</p>
        <p className="text-xs text-muted-foreground">
          {t("polygenic.closest_order")}: {others.map((p) => t(`pop.${p.code.toLowerCase()}`)).join(" > ")}
        </p>
        <p className="text-xs text-muted-foreground">{t("polygenic.not_ancestry")}</p>
      </CardContent>
    </Card>
  );
}

function CoverageTable({ r }: { r: PolygenicReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <thead>
          <tr className="text-left text-muted-foreground">
            <th className="py-1 pr-3 font-normal">{t("polygenic.col.score")}</th>
            <th className="py-1 pr-3 font-normal">{t("polygenic.col.variants")}</th>
            <th className="py-1 pr-3 font-normal">{t("polygenic.col.in_panel")}</th>
            <th className="py-1 pr-3 font-normal">{t("polygenic.col.read")}</th>
            <th className="py-1 pr-3 font-normal">{t("polygenic.col.deduced")}</th>
            <th className="py-1 pr-3 font-normal">{t("polygenic.agreement")}</th>
          </tr>
        </thead>
        <tbody>
          {r.scores.map((s) => (
            <tr key={s.id} className="border-t">
              <td className="py-1 pr-3">
                {traitLabel(s.trait_name).text} <span className="text-muted-foreground">({s.id})</span>
              </td>
              <td className="py-1 pr-3">{formatNumber(s.variants, lng)}</td>
              <td className="py-1 pr-3">{formatNumber(s.in_panel, lng)}</td>
              <td className="py-1 pr-3">{formatNumber(s.read, lng)}</td>
              <td className="py-1 pr-3">{formatNumber(s.deduced, lng)}</td>
              <td className="py-1 pr-3">{dec(s.agreement, lng)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/// The whole analysis, base by base and level by level, for printing or saving as PDF.
function PolygenicPrint({ r }: { r: PolygenicReport }) {
  const { t } = useTranslation();
  const tabs: Tab[] = ["pgs", "kg"];
  return (
    <div className="print-only space-y-4">
      {tabs.map((tab) => (
        <section key={tab} className="space-y-3 pt-4">
          <h2 className="border-b pb-1 text-xl font-semibold">{tab === "pgs" ? "PGS Catalog" : "1000 Genomes"}</h2>
          <p className="text-sm">{t(`polygenic.tab.${tab}`)}</p>
          {tab === "kg" && <ClosestCard r={r} />}
          {RELIABILITY.map((rel) => {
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
