import * as React from "react";
import { useTranslation } from "react-i18next";
import { FileUp, Loader2, Printer, RefreshCw, Search, Sparkles } from "lucide-react";
import { api, isUiError, type ClassicResult, type Finding, type HealthReport, type Prediction } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  Input,
  Progress,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/components/ui";
import { NoticeBanner, NoticeText } from "@/components/Notice";
import { ConditionList, ReliabilityBadge, ResultCard, conditionLabel } from "@/components/ResultCard";
import { BaseCard, family } from "@/pages/Bases";
import { AlsoIn, FollowContext } from "@/components/ResultCard";
import { CLINGEN_LEVELS, GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Crosshair, X } from "lucide-react";

const INTERPRETATION_ORDER = ["at_risk", "both_copies", "possible_compound_heterozygous", "carrier", "unknown_inheritance", "informational"];
const DISEASE = ["pathogenic", "likely_pathogenic", "conflicting"];

export default function HealthPage() {
  const { t, i18n } = useTranslation();
  const { opened, setPage, bases, health, setHealth, healthMode, setHealthMode } = useApp();
  const [imputing, setImputing] = React.useState<{ done: number; total: number } | null>(null);
  React.useEffect(() => {
    const un = api.onImputeProgress((p) => setImputing(p));
    return () => {
      void un.then((f) => f());
    };
  }, []);
  const lng = i18n.language;
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [query, setQuery] = React.useState("");
  // A gene followed across every database tab.
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState("clinvar");
  const [analysedLang, setAnalysedLang] = React.useState(lng);

  const build = opened?.summary.build;
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  // Orphanet gives the official disease names where the interface language has them.
  const orphanetId = `orphanet_${lng.split("-")[0]}`;
  const needed = bases.filter((b) => b.source.id === clinvarId || b.source.id === "clingen_validity" || b.source.id === orphanetId);
  const ready = bases.some((b) => b.source.id.startsWith("clinvar") && b.current) && needed.every((b) => b.current || b.source.id.startsWith("clinvar"));

  React.useEffect(() => {
    // Disease names depend on the language: the old results go away until the user analyses again.
    if (health && analysedLang !== lng) setHealth(null);
  }, [lng, analysedLang, health, setHealth]);

  const panel = bases.find((b) => b.source.id === "imputation_panel");
  const panelReady = !!panel?.current;
  // Nothing runs until the user chooses how to analyse.
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    setHealthMode(mode);
    setHealth(null);
    setBusy(true);
    setError(null);
    const lang = lng;
    const imputed = mode === "imputed";
    if (imputed) setImputing({ done: 0, total: 22 });
    api
      .analyseHealth(lang, imputed)
      .then((h) => {
        setAnalysedLang(lang);
        setHealth(h);
      })
      .catch((e) => {
        if (!(isUiError(e) && e.code === "cancelled")) setError(isUiError(e) ? t(`error.${e.code}`) : String(e));
      })
      .finally(() => {
        setBusy(false);
        setImputing(null);
      });
  };
  void healthMode;

  const q = query.trim().toLowerCase();
  const match = (f: Finding) =>
    !q ||
    f.genes.some((g) => g.toLowerCase().includes(q)) ||
    f.conditions.some((c) => c.en.toLowerCase().includes(q) || conditionLabel(c, t).text.toLowerCase().includes(q)) ||
    `rs${f.rsid}` === q;
  const findings = (health?.findings ?? []).filter(match).filter((f) => !followed || f.genes.includes(followed));
  const matchPrediction = (p: Prediction) =>
    !q ||
    p.genes.some((g) => g.toLowerCase().includes(q)) ||
    p.conditions.some((c) => c.en.toLowerCase().includes(q) || conditionLabel(c, t).text.toLowerCase().includes(q)) ||
    `rs${p.rsid}` === q;
  // One tab per reliability level; what kind of result it is goes in a tag on the card.
  const order = (f: Finding) => (DISEASE.includes(f.category) ? 0 : 10) + INTERPRETATION_ORDER.indexOf(f.interpretation);
  const byReliability = (r: string) => findings.filter((f) => f.reliability === r).sort((a, b) => order(a) - order(b));
  const good = byReliability("good");
  const fair = byReliability("fair");
  const poor = byReliability("poor");
  const classic = (health?.classic ?? [])
    .filter((c) => !q || c.gene.toLowerCase().includes(q) || t(`classic.${c.id}.title`).toLowerCase().includes(q))
    .filter((c) => !followed || c.gene.split("/").includes(followed));
  const geneList = (health?.genes ?? []).filter(
    (g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)),
  );
  const predictionsShown = (health?.predictions ?? []).filter((p) => !followed || p.genes.includes(followed));
  const GENE_TABS: { tab: GeneTab; base: string; label: string }[] = [
    { tab: "clingen", base: "clingen_validity", label: "ClinGen" },
    { tab: "orphanet", base: `orphanet_${lng.split("-")[0]}`, label: "Orphanet" },
    { tab: "thousand_genomes", base: "thousand_genomes", label: "1000 Genomes" },
    { tab: "gnomad", base: "gnomad_exomes", label: "gnomAD" },
    { tab: "genes", base: `genes_${build === "GRCh38" ? "grch38" : "grch37"}`, label: "RefSeq" },
  ];
  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const all = health;
    const has = (g: string, tab: string): boolean => {
      if (!all) return false;
      if (tab === "clinvar") return all.findings.some((f) => f.genes.includes(g)) || all.classic.some((c) => c.gene.split("/").includes(g));
      if (tab === "alphamissense") return all.predictions.some((p) => p.source === "alpha_missense" && p.genes.includes(g));
      if (tab === "cadd") return all.predictions.some((p) => p.source === "cadd" && p.genes.includes(g));
      return genesFor(tab as GeneTab, all.genes).some((x) => x.symbol === g);
    };
    const tabs = [
      { tab: "clinvar", label: "ClinVar" },
      { tab: "alphamissense", label: "AlphaMissense" },
      { tab: "cadd", label: "CADD" },
      ...GENE_TABS.map((g) => ({ tab: g.tab as string, label: g.label })),
    ];
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [health, follow, lng, build]);
  // Interpretation of each of your variants (it comes from ClinGen's inheritance).
  const interpretations = React.useMemo(() => {
    const m = new Map<string, { interpretation: string; zygosity: string; label: string }>();
    for (const f of health?.findings ?? [])
      m.set(`${f.pos}-${f.alternate}-clinvar`, {
        interpretation: f.interpretation,
        zygosity: f.zygosity,
        // The reliability travels with the reading, so it is not taken for more than it is.
        label: `${t(`category.${f.category}`)}, ${t(`reliability.${f.reliability}`).toLowerCase()}`,
      });
    for (const p of health?.predictions ?? [])
      m.set(`${p.pos}-${p.alternate}-${p.source === "cadd" ? "cadd" : "alphamissense"}`, {
        interpretation: p.interpretation,
        zygosity: p.zygosity,
        label: `${t("category.prediction")}, ${t(`reliability.${p.reliability}`).toLowerCase()}`,
      });
    return m;
  }, [health, t]);
  const orphanetBase = health?.orphanet_available ? bases.find((b) => b.source.id === health.orphanet_available) : undefined;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const optionalIds = ["thousand_genomes", "gnomad_exomes", `alphamissense_${suffix}`, `cadd_${suffix}`, `genes_${suffix}`, "imputation_panel"];
  // Files on another build need the position equivalences to use the GRCh37 databases.
  if (build === "GRCh36") optionalIds.push("liftover_grch36");
  if (build === "GRCh38") optionalIds.push("liftover_grch38");
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);
  // Databases installed after the last analysis that it would use.
  const newBases = health ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && !health.bases_used.some((u) => u.id === b.source.id)) : [];
  const unusedInstalled = bases.filter(
    (b) => b.installed && b.source.used_in.includes("health") && !health?.bases_used.some((u) => u.id === b.source.id) && !b.source.language,
  );

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-2xl font-semibold">{t("section.health")}</h1>
          <p className="max-w-3xl text-muted-foreground">{t("health.subtitle")}</p>
        </div>
        {opened && ready && (
          <div className="no-print flex flex-wrap gap-2">
            <Button variant={!health || newBases.length > 0 ? "default" : "outline"} disabled={busy} onClick={() => analyse("normal")}>
              <RefreshCw /> {t("health.analyse")}
            </Button>
            <Button
              variant="outline"
              disabled={busy || !panelReady}
              title={panelReady ? t("health.analyse_imputed_help") : t("health.need_panel")}
              onClick={() => analyse("imputed")}
            >
              <Sparkles /> {t("health.analyse_imputed")}
            </Button>
            {health && (
              <Button variant="outline" onClick={() => window.print()}>
                <Printer /> {t("health.print")}
              </Button>
            )}
          </div>
        )}
      </div>

      <div className="print-only space-y-2 text-sm">
        <p>
          {t("health.report_for", { file: opened?.file_name ?? "" })} · {new Date().toLocaleDateString(lng)}
        </p>
        <NoticeText />
      </div>

      {/* Once analysed, the results take the space; the full notice stays in the printed report. */}
      {!health && <NoticeBanner className="no-print" />}
      {health && newBases.length > 0 && (
        <p className="no-print rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">
          {t("health.new_bases", { list: newBases.map((b) => t(`base_name.${b.source.id}`)).join(", ") })}
        </p>
      )}

      {!opened && (
        <Card>
          <CardContent className="flex flex-col items-start gap-3 p-6">
            <p>{t("health.need_file")}</p>
            <Button onClick={() => setPage("home")}>
              <FileUp /> {t("home.choose")}
            </Button>
          </CardContent>
        </Card>
      )}

      {opened && !ready && (
        <div className="space-y-3">
          <p className="text-sm">{t("health.need_bases")}</p>
          {needed.map((b) => (
            <BaseCard key={b.source.id} b={b} compact />
          ))}
        </div>
      )}

      {opened && ready && !health && !busy && (
        <Card className="no-print">
          <CardContent className="space-y-2 p-6 text-sm">
            <p className="font-medium">{t("health.choose_title")}</p>
            <p>
              <span className="font-medium">{t("health.analyse")}:</span> {t("health.choose_normal")}
            </p>
            <p>
              <span className="font-medium">{t("health.analyse_imputed")}:</span> {t("health.analyse_imputed_help")}{" "}
              {!panelReady && <span className="text-muted-foreground">{t("health.need_panel")}</span>}
            </p>
            <p className="text-muted-foreground">{t("health.choose_imputed_why")}</p>
          </CardContent>
        </Card>
      )}
      {busy && imputing && (
        <Card className="no-print">
          <CardContent className="space-y-2 p-4 text-sm">
            <div className="flex items-center justify-between gap-3">
              <span className="flex items-center gap-2">
                <Loader2 className="size-4 animate-spin" />
                {t("health.imputing", { done: imputing.done, total: imputing.total })}
              </span>
              <Button variant="outline" size="sm" onClick={() => void api.cancelImputation()}>
                {t("bases.cancel")}
              </Button>
            </div>
            <Progress value={(imputing.done / Math.max(1, imputing.total)) * 100} />
          </CardContent>
        </Card>
      )}
      {busy && !imputing && (
        <div className="flex items-center gap-2 text-muted-foreground">
          <Loader2 className="size-4 animate-spin" /> {t("health.analysing")}
        </div>
      )}

      {error && <p className="text-destructive">{error}</p>}

      {health && (
        <>

          <div className="no-print flex justify-end">
            <div className="relative w-64">
              <Search className="absolute left-2.5 top-2.5 size-4 text-muted-foreground" />
              <Input className="pl-8" placeholder={t("health.search")} value={query} onChange={(e) => setQuery(e.target.value)} />
            </div>
          </div>
          {/* One tab per database that produces results; each one has its own sub-tabs. */}
          {followed && (
            <div className="no-print flex flex-wrap items-center gap-2 rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">
              <Crosshair className="size-4 text-primary" />
              <span className="font-medium">{t("follow.following", { gene: followed })}</span>
              <Button variant="ghost" size="sm" onClick={() => setFollowed(null)}>
                <X /> {t("follow.stop")}
              </Button>
            </div>
          )}
          <FollowContext.Provider value={followApi}>
          <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
            <TabsList className="no-print">
              {/* While a gene is followed, each database tab shows how much it says about it. */}
              {[
                ["clinvar", "ClinVar", findings.length + classic.length],
                ["alphamissense", "AlphaMissense", predictionsShown.filter((p) => p.source === "alpha_missense").length],
                ["cadd", "CADD", predictionsShown.filter((p) => p.source === "cadd").length],
                ...GENE_TABS.map((g) => [g.tab, g.label, genesFor(g.tab, geneList).length] as const),
              ].map(([tab, label, n]) => (
                <TabsTrigger key={tab} value={tab as string} className={followed && !n ? "opacity-50" : undefined}>
                  <Hl on={!!followed && Number(n) > 0}>{label}</Hl>
                  {followed && <Count n={Number(n)} />}
                </TabsTrigger>
              ))}
            </TabsList>
            <TabsContent value="clinvar">
              <p className="mb-3 text-sm text-muted-foreground">{t("base_tab.clinvar")}</p>
              <Tabs defaultValue="good">
                <TabsList className="no-print">
                  <TabsTrigger value="good">
                    <Hl on={!!followed && good.length > 0}>{t("reliability.good")}</Hl> <Count n={Number(good.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="fair">
                    <Hl on={!!followed && fair.length > 0}>{t("reliability.fair")}</Hl> <Count n={Number(fair.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="poor">
                    <Hl on={!!followed && poor.length > 0}>{t("reliability.poor")}</Hl> <Count n={Number(poor.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="classic">
                    <Hl on={!!followed && classic.length > 0}>{t("health.tab_classic")}</Hl> <Count n={Number(classic.length)} />
                  </TabsTrigger>
                </TabsList>
                <TabsContent value="classic" className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t("health.classic_intro")}</p>
                  {classic.map((c) => (
                    <ClassicCard key={c.id} c={c} />
                  ))}
                </TabsContent>
                <TabsContent value="good" className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t("health.good_intro")}</p>
                  {good.length === 0 && <Empty />}
                  {good.map((f) => (
                    <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
                  ))}
                </TabsContent>
                <TabsContent value="fair" className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t("health.fair_intro")}</p>
                  {fair.length === 0 && <Empty />}
                  {fair.map((f) => (
                    <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
                  ))}
                </TabsContent>
                <TabsContent value="poor" className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t("health.poor_intro")}</p>
                  {poor.length === 0 && <Empty />}
                  {poor.map((f) => (
                    <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
                  ))}
                </TabsContent>
              </Tabs>
            </TabsContent>
            {(["alphamissense", "cadd"] as const).map((src) => {
              const summary = health[src];
              if (!summary.installed) {
                // Not downloaded yet: say what it adds and offer it here, with its progress.
                const base = bases.find((b) => b.source.id === `${src}_${suffix}`);
                return (
                  <TabsContent key={src} value={src} className="space-y-3">
                    <p className="text-sm text-muted-foreground">{t(`base_tab.${src}`)}</p>
                    <p className="text-sm">{t("health.tab_needs_base")}</p>
                    {base && <BaseCard b={base} compact />}
                  </TabsContent>
                );
              }
              const items = predictionsShown.filter(
                (p) => (src === "cadd" ? p.source === "cadd" : p.source === "alpha_missense") && matchPrediction(p),
              );
              const fairP = items.filter((p) => p.reliability !== "poor");
              const poorP = items.filter((p) => p.reliability === "poor");
              return (
                <TabsContent key={src} value={src} className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t(`base_tab.${src}`)}</p>
                  <p className="text-sm">
                    {t("prediction.summary", {
                      sites: formatNumber(summary.sites, lng),
                      flagged: formatNumber(summary.flagged, lng),
                      discarded: formatNumber(summary.discarded, lng),
                      shown: formatNumber(items.length, lng),
                    })}
                  </p>
                  <Tabs defaultValue="fair">
                    <TabsList className="no-print">
                      <TabsTrigger value="fair">
                        <Hl on={!!followed && fairP.length > 0}>{t("reliability.fair")}</Hl> <Count n={Number(fairP.length)} />
                      </TabsTrigger>
                      <TabsTrigger value="poor">
                        <Hl on={!!followed && poorP.length > 0}>{t("reliability.poor")}</Hl> <Count n={Number(poorP.length)} />
                      </TabsTrigger>
                    </TabsList>
                    <TabsContent value="fair" className="space-y-3">
                      <p className="text-sm text-muted-foreground">{t("prediction.fair_intro")}</p>
                      {fairP.length === 0 && <Empty />}
                      {fairP.map((p) => (
                        <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />
                      ))}
                    </TabsContent>
                    <TabsContent value="poor" className="space-y-3">
                      <p className="text-sm text-muted-foreground">{t("health.poor_intro")}</p>
                      {poorP.length === 0 && <Empty />}
                      {poorP.map((p) => (
                        <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />
                      ))}
                    </TabsContent>
                  </Tabs>
                </TabsContent>
              );
            })}
            {GENE_TABS.map(({ tab, base: baseId }) => {
              const base = bases.find((b) => b.source.id === baseId);
              const list = genesFor(tab, geneList);
              return (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t(`base_tab.${tab}`)}</p>
                  {base && !base.current ? (
                    <>
                      <p className="text-sm">{t("health.tab_needs_base")}</p>
                      <BaseCard b={base} compact />
                    </>
                  ) : (
                    tab === "clingen" ? (
                      // One sub-tab per evidence level.
                      <Tabs defaultValue={CLINGEN_LEVELS.find((lv) => list.some((g) => g.clingen.some((c) => c.classification === lv))) ?? "Definitive"}>
                        <TabsList className="no-print">
                          {CLINGEN_LEVELS.map((lv) => (
                            <TabsTrigger key={lv} value={lv}>
                              <Hl on={!!followed && list.some((g) => g.clingen.some((c) => c.classification === lv))}>{t(`clingen_tab.${lv}`)}</Hl>{" "}
                              <Count n={Number(list.filter((g) => g.clingen.some((c) => c.classification === lv)).length)} />
                            </TabsTrigger>
                          ))}
                        </TabsList>
                        {CLINGEN_LEVELS.map((lv) => {
                          const genes = list.filter((g) => g.clingen.some((c) => c.classification === lv));
                          return (
                            <TabsContent key={lv} value={lv} className="space-y-3">
                              <p className="text-sm text-muted-foreground">{t(`clingen_level.${lv}`)}</p>
                              {genes.length === 0 && <Empty />}
                              {genes.map((g) => (
                                <GeneCard key={g.symbol} g={g} tab={tab} level={lv} onFollow={(x) => follow(x)} interpretations={interpretations} />
                              ))}
                            </TabsContent>
                          );
                        })}
                      </Tabs>
                    ) : (
                      <>
                        {list.length === 0 && <Empty />}
                        {list.map((g) => (
                          <GeneCard key={g.symbol} g={g} tab={tab} onFollow={(x) => follow(x)} interpretations={interpretations} />
                        ))}
                      </>
                    )
                  )}
                </TabsContent>
              );
            })}
          </Tabs>
          {/* The printed report: the whole analysis, database by database, whatever tab is open. */}
          <PrintReport health={health} interpretations={interpretations} geneTabs={GENE_TABS} />
          </FollowContext.Provider>
          <Fold title={t("health.coverage_title")}>
            <CardHeader>
              <CardDescription>
                {t("health.coverage", {
                  tested: formatNumber(health.coverage.pathogenic_tested, lng),
                  total: formatNumber(health.coverage.pathogenic_total, lng),
                  pct: formatPercent(health.coverage.pathogenic_tested / Math.max(1, health.coverage.pathogenic_total), lng, 2),
                })}
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-2 text-sm">
              {health.sparse ? <p>{t("health.sparse")}</p> : <p className="font-medium">{t("health.no_findings_warning")}</p>}
              <p>
                {t("health.acmg_coverage", {
                  tested: formatNumber(health.coverage.acmg_tested, lng),
                  total: formatNumber(health.coverage.acmg_total, lng),
                })}
              </p>
              {health.matched_by_rsid && <p className="text-muted-foreground">{t("health.by_rsid")}</p>}
              {health.coverage.chip_indel_sites > 0 && (
                <p className="text-muted-foreground">
                  {t("health.chip_indels", { count: health.coverage.chip_indel_sites })}{" "}
                  <span className="break-words font-mono text-xs">{health.coverage.chip_indel_genes.join(", ")}</span>
                </p>
              )}
            </CardContent>
          </Fold>

          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 text-sm">
              {health.bases_used.map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`base_name.${u.id}`)}</span> <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role.${family(u.id)}`)}
                </p>
              ))}
              <p>
                <span className="font-medium">ACMG SF v3.3</span>
                {": "}
                {t("base_role.acmg")}
              </p>
              {optionalMissing.length > 0 && (
                <p className="no-print text-muted-foreground">
                  {t("health.optional_missing", { list: optionalMissing.map((b) => t(`base_name.${b.source.id}`)).join(", ") })}{" "}
                  <Button variant="link" size="sm" className="h-auto" onClick={() => setPage("bases")}>
                    {t("nav.bases")}
                  </Button>
                </p>
              )}
              {unusedInstalled.map((b) => (
                <p key={b.source.id} className="text-muted-foreground">
                  {t("health.base_unused", { name: t(`base_name.${b.source.id}`), build: build ?? "" })}
                </p>
              ))}
              {orphanetBase && (
                <div className="no-print space-y-2 pt-2">
                  <p>{t("health.orphanet_offer")}</p>
                  <BaseCard b={orphanetBase} compact />
                </div>
              )}
            </CardContent>
          </Fold>
          <p className="text-xs text-muted-foreground">{t("health.sources_note")}</p>
        </>
      )}
    </div>
  );
}

function Empty() {
  const { t } = useTranslation();
  return <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">{t("health.empty")}</p>;
}

function FindingCard({ f }: { f: Finding }) {
  const { t } = useTranslation();
  // Only what ClinVar says; ClinGen, frequencies and predictions are in their own tabs.
  return (
    <ResultCard
      title={f.genes.join(", ") || "—"}
      genes={f.genes}
      mono
      badges={
        <>
          {f.acmg && (
            <Badge variant="outline" title={t("health.acmg_help")}>
              ACMG SF
            </Badge>
          )}
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="secondary">{t(`category.${f.category}`)}</Badge>
          {f.imputed !== null && <Badge variant="poor">{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={<ConditionList conditions={f.conditions} />}
      headline={t("clinvar_card.headline", { category: t(`category.${f.category}`), zygosity: t(`zygosity.${f.zygosity}`) })}
      rows={[
        {
          genotype: f.genotype,
          zygosity: t(`zygosity.${f.zygosity}`),
          variant: `${f.rsid ? `rs${f.rsid} · ` : ""}${f.chrom}:${f.pos} ${f.reference}>${f.alternate}`,
          stars: f.stars,
        },
      ]}
      details={
        <>
          {f.reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
              {f.reasons.map((r) => (
                <li key={r}>{t(`reason.${r}`)}</li>
              ))}
            </ul>
          )}
          <AlsoIn genes={f.genes} current="clinvar" />
        </>
      }
      clinvarIds={f.variation_id ? [f.variation_id] : []}
    />
  );
}

function ClassicCard({ c }: { c: ClassicResult }) {
  const { t } = useTranslation();
  const partial = c.result === "not_tested" && c.observed.length > 0;
  const result = partial
    ? t("classic_generic.partial")
    : t(`classic.${c.id}.r.${c.result}`, { defaultValue: t(`classic_generic.${c.result}`, { defaultValue: c.result }) });
  const rows = c.observed.map((o) => {
    const cv = c.clinvar.find((x) => x.rsid === o.rsid);
    return {
      genotype: o.genotype,
      variant: cv ? `rs${o.rsid} · ${cv.chrom}:${cv.pos} · ${t("health.allele", { allele: cv.allele })}` : `rs${o.rsid}`,
      stars: cv ? cv.stars : null,
      // No figure is "no data" here, not "very rare": these markers are common.
      frequency: cv?.allele_frequency ?? undefined,
    };
  });
  return (
    <ResultCard
      title={t(`classic.${c.id}.title`)}
      genes={c.gene.split("/")}
      badges={
        <>
          <span className="font-mono text-xs text-muted-foreground">{c.gene}</span>
          {c.result !== "not_tested" && <ReliabilityBadge r={c.reliability} />}
          <Badge variant="secondary">{t("category.classic")}</Badge>
        </>
      }
      subtitle={t(`classic.${c.id}.about`)}
      headline={result}
      rows={rows}
      details={
        <>
          {c.missing.length > 0 && (
            <p className="text-xs text-muted-foreground">{t("health.missing_markers", { list: c.missing.map((m) => `rs${m}`).join(", ") })}</p>
          )}
          <AlsoIn genes={c.gene.split("/")} current="clinvar" />
        </>
      }
      clinvarIds={c.clinvar.map((x) => x.variation_id).filter((x): x is number => x !== null)}
    />
  );
}

function PredictionCard({ p }: { p: Prediction }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const am = p.source === "alpha_missense";
  // Only what this predictor says.
  return (
    <ResultCard
      title={p.genes.join(", ")}
      genes={p.genes}
      mono
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary">{t("category.prediction")}</Badge>
          {p.in_clinvar && <Badge variant="outline">{t("prediction.in_clinvar")}</Badge>}
          {p.imputed !== null && <Badge variant="poor">{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={am && p.protein_change ? t("prediction.protein_change", { change: p.protein_change.replace(":", " · ") }) : undefined}
      headline={
        am
          ? t("prediction.am_headline", { score: formatNumber(p.alphamissense ?? 0, lng) })
          : t("prediction.cadd_headline", { score: formatNumber(p.cadd ?? 0, lng) })
      }
      rows={[
        {
          genotype: p.genotype,
          zygosity: t(`zygosity.${p.zygosity}`),
          variant: `${p.rsid ? `rs${p.rsid} · ` : ""}${p.chrom}:${p.pos} ${p.reference}>${p.alternate}`,
          scoreLabel: am ? "AlphaMissense" : "CADD PHRED",
          score: am ? `${formatNumber(p.alphamissense ?? 0, lng)} / 1` : formatNumber(p.cadd ?? 0, lng),
        },
      ]}
      details={
        <>
          <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
            <li>{t("prediction.not_clinical")}</li>
            {p.reasons.map((r) => (
              <li key={r}>{t(`reason.${r}`)}</li>
            ))}
          </ul>
          <AlsoIn genes={p.genes} current={am ? "alphamissense" : "cadd"} />
        </>
      }
    />
  );
}

/// A section closed by default, at the bottom of the page; open when printing.
function Fold({ title, children }: { title: string; children: React.ReactNode }) {
  const ref = React.useRef<HTMLDetailsElement>(null);
  React.useEffect(() => {
    const open = () => ref.current?.setAttribute("open", "");
    window.addEventListener("beforeprint", open);
    return () => window.removeEventListener("beforeprint", open);
  }, []);
  return (
    <details ref={ref} className="print-break group rounded-xl border bg-card text-card-foreground shadow-sm">
      <summary className="flex cursor-pointer list-none items-center justify-between gap-3 p-5 font-semibold">
        {title}
        <span className="no-print text-muted-foreground transition-transform group-open:rotate-180">▾</span>
      </summary>
      <div className="-mt-3">{children}</div>
    </details>
  );
}

/// Everything the Health analysis found, database by database, for printing or saving
/// as PDF. 🛑 Add every new database of the Health section here too.
function PrintReport({
  health,
  interpretations,
  geneTabs,
}: {
  health: HealthReport;
  interpretations: Map<string, { interpretation: string; zygosity: string; label: string }>;
  geneTabs: { tab: GeneTab; base: string; label: string }[];
}) {
  const { t } = useTranslation();
  const order = (f: Finding) => (DISEASE.includes(f.category) ? 0 : 10) + INTERPRETATION_ORDER.indexOf(f.interpretation);
  const level = (r: string) => health.findings.filter((f) => f.reliability === r).sort((a, b) => order(a) - order(b));
  const section = (title: string, intro: string | null, children: React.ReactNode) => (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{title}</h2>
      {intro && <p className="text-sm">{intro}</p>}
      {children}
    </section>
  );
  const sub = (title: string, count: number, children: React.ReactNode) => (
    <div className="space-y-2">
      <h3 className="text-base font-semibold">
        {title} ({count})
      </h3>
      {count === 0 ? <p className="text-sm text-muted-foreground">{t("health.empty")}</p> : children}
    </div>
  );
  const preds = (src: "alpha_missense" | "cadd") => health.predictions.filter((p) => p.source === src);
  return (
    <div className="print-only space-y-4">
      {section(
        "ClinVar",
        t("base_tab.clinvar"),
        <>
          {(["good", "fair", "poor"] as const).map((r) =>
            sub(
              t(`reliability.${r}`),
              level(r).length,
              level(r).map((f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />),
            ),
          )}
          {sub(
            t("health.tab_classic"),
            health.classic.length,
            health.classic.map((c) => <ClassicCard key={c.id} c={c} />),
          )}
        </>,
      )}
      {(["alpha_missense", "cadd"] as const).map((src) => {
        const key = src === "cadd" ? "cadd" : "alphamissense";
        const summary = health[key];
        const items = preds(src);
        return (
          <React.Fragment key={src}>
            {section(
              src === "cadd" ? "CADD" : "AlphaMissense",
              t(`base_tab.${key}`),
              !summary.installed ? (
                <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
              ) : (
                <>
                  {(["fair", "poor"] as const).map((r) =>
                    sub(
                      t(`reliability.${r}`),
                      items.filter((p) => p.reliability === r).length,
                      items.filter((p) => p.reliability === r).map((p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />),
                    ),
                  )}
                </>
              ),
            )}
          </React.Fragment>
        );
      })}
      {geneTabs.map(({ tab, label }) => {
        const list = genesFor(tab, health.genes);
        const used = health.bases_used.some((b) => family(b.id) === family(geneTabs.find((g) => g.tab === tab)!.base));
        return (
          <React.Fragment key={tab}>
            {section(
              label,
              t(`base_tab.${tab}`),
              !used ? (
                <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
              ) : tab === "clingen" ? (
                <>
                  {CLINGEN_LEVELS.map((lv) => {
                    const genes = list.filter((g) => g.clingen.some((c) => c.classification === lv));
                    return sub(
                      t(`clingen_tab.${lv}`),
                      genes.length,
                      genes.map((g) => <GeneCard key={g.symbol} g={g} tab={tab} level={lv} onFollow={() => {}} interpretations={interpretations} />),
                    );
                  })}
                </>
              ) : list.length === 0 ? (
                <p className="text-sm text-muted-foreground">{t("health.empty")}</p>
              ) : (
                list.map((g) => <GeneCard key={g.symbol} g={g} tab={tab} onFollow={() => {}} interpretations={interpretations} />)
              ),
            )}
          </React.Fragment>
        );
      })}
    </div>
  );
}

/// Tab name in yellow when the followed gene has results there.
function Hl({ on, children }: { on: boolean; children: React.ReactNode }) {
  return <span className={on ? "font-semibold text-yellow-600 dark:text-yellow-300" : undefined}>{children}</span>;
}

/// Result count on a tab: yellow digits, zero without colour.
function Count({ n }: { n: number }) {
  return <span className={n > 0 ? "px-1 font-bold text-yellow-600 dark:text-yellow-300" : "px-1 text-muted-foreground"}>{n}</span>;
}
