// Polygenic risk: PGS Catalog scores and where you fall among the people of 1000 Genomes.
// Same skeleton as Health and Medicines: one tab per database, inside them the
// reliability (Reliable / Doubtful / Unreliable), everything else as tags on the cards.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import i18n from "@/i18n";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink } from "lucide-react";
import type { PgsEvaluation, PgsMetric, PgsName, PgsScore, PolygenicReport, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { PercentileChart } from "@/components/PercentileChart";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { family } from "@/pages/Bases";
import { BaseCard } from "@/pages/Bases";
import { ShortNote } from "@/components/ShortNote";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "pgs" | "kg";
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
                  <TabsTrigger key={tab} value={tab} tip={t(`tip.tab.${tab === "kg" ? "polygenic_kg" : "pgs"}`)} className={followed && scores.length === 0 ? "opacity-50" : undefined}>
                    <Hl on={!!followed && scores.length > 0}>{tab === "pgs" ? "PGS Catalog" : "1000 Genomes"}</Hl>
                    {followed && <Count n={scores.length} />}
                  </TabsTrigger>
                ))}
              </TabsList>
              {(["pgs", "kg"] as Tab[]).map((tab) => {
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
                        {tab === "kg" && <AncestryCard r={polygenic} />}
                        {/* Opens on the first level with results. */}
                        <Tabs defaultValue={RELIABILITY.find((rel) => scores.some((s) => s.reliability === rel)) ?? "good"}>
                          <TabsList className="no-print">
                            {RELIABILITY.map((rel) => {
                              const n = scores.filter((s) => s.reliability === rel).length;
                              return (
                                <TabsTrigger key={rel} value={rel} tip={t(`tip.rel.polygenic.${rel}`)}>
                                  <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                                </TabsTrigger>
                              );
                            })}
                          </TabsList>
                          {RELIABILITY.map((rel) => (
                            <TabsContent key={rel} value={rel} className="space-y-3">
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
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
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
        <Badge variant="outline" tip={t("polygenic.deduced_help")}>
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
            // Shares 0-1 (panel coverage, part of your ancestry).
            pct: x.value === null ? "" : formatPercent(x.value, lng, 0),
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
  const single = singlePop(r);
  const pop = single ? t(`pop.${single.toLowerCase()}`) : "";
  const evals = bestEvaluations(s, r);
  const used = s.read + s.deduced;
  const headline = single ? t("polygenic.headline", { pct: pct(s.percentile, lng), pop }) : t("polygenic.headline_mix", { pct: pct(s.percentile, lng), ref: refText(r, t, lng) });
  return (
    <ResultCard
      lowered={{ from: s.source_level, to: s.reliability }}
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
            <div className="col-span-2">
              <dt className="text-muted-foreground">{t("polygenic.dev_match")}</dt>
              <dd>{formatPercent(s.dev_share / 100, lng, 0)}</dd>
            </div>
          </dl>
          {evals.length > 0 ? (
            <div className="text-xs">
              <p className="font-medium">{t("polygenic.performance", { count: s.evaluations.length })}</p>
              <ul className="list-disc space-y-0.5 pl-5">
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

/// What 1000 Genomes says of the score: your place against your blend and in each population.
function PopulationCard({ s, r, onFollow }: { s: PgsScore; r: PolygenicReport; onFollow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const printing = usePrinting();
  // The curve shown: your blend, or one population on its own.
  const [curve, setCurve] = React.useState<string>("mix");
  const shown = curve === "mix" ? null : s.by_population.find((p) => p.code === curve);
  const top = [...r.ancestry.components].sort((a, b) => b.share - a.share)[0]?.code;
  return (
    <ResultCard
      lowered={{ from: s.source_level, to: s.reliability }}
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
              <span className="mr-1 text-muted-foreground">{t("polygenic.curve_of")}:</span>
              {["mix", ...s.by_population.filter((p) => p.density.length).map((p) => p.code)].map((c) => (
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
                <tr className="text-left text-muted-foreground">
                  <th className="py-1 pr-3 font-normal">{t("polygenic.col.population")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.col.share")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.col.people")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.percentile")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.z")}</th>
                  <th className="py-1 pr-3 font-normal">{t("polygenic.agreement")}</th>
                </tr>
              </thead>
              <tbody>
                <tr className="border-t font-medium">
                  <td className="py-1 pr-3">{t("polygenic.your_mix")}</td>
                  <td className="py-1 pr-3">{formatPercent(1, lng, 0)}</td>
                  <td className="py-1 pr-3">—</td>
                  <td className="py-1 pr-3">{s.density.length ? pct(s.percentile, lng) : "—"}</td>
                  <td className="py-1 pr-3">{s.density.length ? (s.z > 0 ? "+" : "") + dec(s.z, lng) : "—"}</td>
                  <td className="py-1 pr-3">{s.density.length ? dec(s.agreement, lng) : "—"}</td>
                </tr>
                {s.by_population.map((p) => (
                  <tr key={p.code} className={p.code === top ? "border-t font-medium" : "border-t"}>
                    <td className="py-1 pr-3">{t(`pop.${p.code.toLowerCase()}`)}</td>
                    <td className="py-1 pr-3">{formatPercent(shareOf(r, p.code.toLowerCase()), lng, 0)}</td>
                    <td className="py-1 pr-3">{formatNumber(p.samples, lng)}</td>
                    <td className="py-1 pr-3">{p.density.length ? pct(p.percentile, lng) : "—"}</td>
                    <td className="py-1 pr-3">{p.density.length ? (p.z > 0 ? "+" : "") + dec(p.z, lng) : "—"}</td>
                    <td className="py-1 pr-3">{p.density.length ? dec(p.agreement, lng) : "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="text-xs text-muted-foreground">{t("polygenic.kg_pops_note")}</p>
          <p className="text-xs text-muted-foreground">{t("polygenic.kg_note", { panel: formatNumber(s.in_panel, lng), total: formatNumber(s.variants, lng) })}</p>
          <AlsoIn genes={[s.id]} current="kg" />
        </>
      }
    />
  );
}

/// Your ancestry proportions: the blend every percentile and reliability level use.
function AncestryCard({ r }: { r: PolygenicReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const a = r.ancestry;
  const top = [...a.components].sort((x, y) => y.share - x.share)[0];
  const name = (code: string) => t(`polygenic.component.${code.toLowerCase()}`);
  const share = (x: number) => formatPercent(x, lng, x > 0 && x < 0.1 ? 1 : 0);
  const build = React.useCallback(
    (c: ChartTheme) => {
      const comps = a.components;
      type Api = { value: (i: number) => number; coord: (v: number[]) => number[]; size: (v: number[]) => number[] };
      return {
        grid: { left: 150, right: 120, top: 8, bottom: 24 },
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
            data: comps.map((x) => name(x.code)),
            axisLabel: { color: c.text, fontSize: 11 },
            axisLine: { show: false },
            axisTick: { show: false },
          },
          {
            // On the right, the share and its interval, clear of the bars.
            type: "category",
            inverse: true,
            position: "right",
            // "47 %  (43–51 %)": the lower end without its own % sign.
            data: comps.map((x) => (x.high > 0 ? `${share(x.share)}  (${share(x.low).replace(/\s*%$/, "")}–${share(x.high)})` : share(x.share))),
            axisLabel: { color: c.muted, fontSize: 10 },
            axisLine: { show: false },
            axisTick: { show: false },
          },
        ],
        series: [
          {
            type: "bar",
            barWidth: 14,
            data: comps.map((x) => ({ value: x.share, itemStyle: { color: x.code === top?.code ? c.primary : alpha(c.primary, 0.55) } })),
            tooltip: {
              formatter: (x: { dataIndex: number }) => {
                const p = comps[x.dataIndex];
                return tooltipHtml(name(p.code), [
                  [t("polygenic.chart_share"), formatPercent(p.share, lng, 1)],
                  [t("polygenic.chart_interval"), `${formatPercent(p.low, lng, 1)} – ${formatPercent(p.high, lng, 1)}`],
                  [t("polygenic.chart_people"), formatNumber(p.samples, lng)],
                ]);
              },
            },
          },
          {
            // 95 % interval: a thin line with end ticks.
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
    [a, top, lng, t],
  );
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardTitle className="flex flex-wrap items-center gap-2">
          {t("polygenic.ancestry_title")}
          {a.estimated && top && <Badge variant={a.mixed ? "default" : "secondary"}>{a.mixed ? t("polygenic.mixed_tag") : t("polygenic.mostly_tag", { pop: name(top.code) })}</Badge>}
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {a.estimated ? (
          <>
            <p>{t("polygenic.ancestry_desc", { n: formatNumber(a.sites, lng), kb: formatNumber(a.spacing / 1000, lng) })}</p>
            <EChart build={build} height={a.components.length * 28 + 32} label={t("polygenic.chart_label")} className="max-w-2xl" />
            <p className="text-xs text-muted-foreground">{t("polygenic.ancestry_interval", { chromosomes: a.chromosomes })}</p>
            <p>
              {a.mixed
                ? t("polygenic.ancestry_mixed", { threshold: formatPercent(a.threshold, lng, 0) })
                : t("polygenic.ancestry_single", { pop: name(top.code), pct: formatPercent(top.share, lng, 0) })}
            </p>
          </>
        ) : (
          <p>{t("polygenic.ancestry_none")}</p>
        )}
        <ShortNote plain short={t("polygenic.ancestry_notes_short")} more={t("note.detail")} detail={t("polygenic.ancestry_notes")} />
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
          {tab === "kg" && <AncestryCard r={r} />}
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
