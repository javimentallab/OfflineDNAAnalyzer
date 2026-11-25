import * as React from "react";
import { useTranslation } from "react-i18next";
import { type ClassicResult, type Finding, type HealthReport, type Prediction } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import {
  Badge,
  Button,
  CardContent,
  CardDescription,
  CardHeader,
  Switch,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  Tip,
} from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { ConditionLabel, ConditionList, ReliabilityBadge, ResultCard, conditionLabel } from "@/components/ResultCard";
import { PrintRows } from "@/components/PrintRows";
import { BaseCard, family } from "@/pages/Bases";
import { AlsoIn, FollowContext } from "@/components/ResultCard";
import { CLINGEN_LEVELS, GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Fold, FollowBanner, Hl, SearchBox, SectionHeader, SectionIntro, PagedList, usePrinting, firstLevel } from "@/components/Section";
import { ActionabilityTab, GeneBasesPrint, GenccTab, actionGenes, genccGenes } from "@/components/HealthGeneBases";
import { DiseaseInfoPrint, HpoTab, MedlineTab, hpoShown, medlineShown } from "@/components/DiseaseInfo";
import { RepeatsPrint, RepeatsTab, repeatsShown } from "@/components/RepeatsTab";
import { useRepeats } from "@/lib/repeats";
import type { Opened } from "@/lib/api";

const INTERPRETATION_ORDER = ["at_risk", "both_copies", "possible_compound_heterozygous", "carrier", "unknown_inheritance", "informational"];
const DISEASE = ["pathogenic", "likely_pathogenic", "conflicting"];

export default function HealthPage() {
  const { t, i18n } = useTranslation();
  const { opened, setPage, bases, health, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const lng = i18n.language;
  const busy = !!running.health;
  const printing = usePrinting();
  const imputing = running.health === "imputed" ? imputingAll : null;
  const err = analysisErrors.health;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  // A gene followed across every database tab.
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState("clinvar");
  // Only the ACMG SF genes of the results (in its recessive genes, only two copies).
  const [acmgOnly, setAcmgOnly] = React.useState(false);
  // Repeat expansions: their own analysis, asked for apart and hidden until the person chooses.
  const repeats = useRepeats(opened?.path ?? null);

  const build = opened?.summary.build;
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  // Orphanet gives the official disease names where the interface language has them.
  const orphanetId = `orphanet_${lng.split("-")[0]}`;
  const needed = bases.filter((b) => b.source.id === clinvarId || b.source.id === "clingen_validity" || b.source.id === orphanetId);
  const ready = bases.some((b) => b.source.id.startsWith("clinvar") && b.current) && needed.every((b) => b.current || b.source.id.startsWith("clinvar"));

  const panel = bases.find((b) => b.source.id === "imputation_panel");
  const panelReady = !!panel?.current;
  // Nothing runs until the user chooses how to analyse.
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("health", mode);
  };

  const q = query.trim().toLowerCase();
  const match = (f: Finding) =>
    !q ||
    f.genes.some((g) => g.toLowerCase().includes(q)) ||
    f.conditions.some((c) => c.en.toLowerCase().includes(q) || conditionLabel(c, t).text.toLowerCase().includes(q)) ||
    `rs${f.rsid}` === q;
  // Analyses saved before the ACMG filter: the tagged ClinVar findings.
  const acmgSet = React.useMemo(
    () => new Set(health?.acmg_in_results ?? (health?.findings ?? []).filter((f) => f.acmg).flatMap((f) => f.genes)),
    [health],
  );
  const acmgGene = (g: string) => !acmgOnly || acmgSet.has(g);
  const findings = (health?.findings ?? [])
    .filter(match)
    .filter((f) => !followed || f.genes.includes(followed))
    .filter((f) => !acmgOnly || f.acmg);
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
    .filter((c) => !followed || c.gene.split("/").includes(followed))
    .filter((c) => c.gene.split("/").some(acmgGene));
  const geneList = (health?.genes ?? []).filter(
    (g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)) && acmgGene(g.symbol),
  );
  const predictionsShown = (health?.predictions ?? []).filter((p) => (!followed || p.genes.includes(followed)) && p.genes.some(acmgGene));
  // GenCC and ClinGen Actionability: by gene, or by the name of one of its diseases.
  const keepGene = (symbol: string, diseases: string[]) =>
    (!followed || symbol === followed) &&
    acmgGene(symbol) &&
    (!q || symbol.toLowerCase().includes(q) || diseases.some((d) => d.toLowerCase().includes(q)));
  const genccShown = genccGenes(health?.gencc, keepGene);
  const actionShown = actionGenes(health?.actionability, keepGene);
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
  const repeatsList = repeatsShown(repeats.report, repeats.shown, followed, q);
  const followApi = React.useMemo(() => {
    const all = health;
    const has = (g: string, tab: string): boolean => {
      if (!all) return false;
      if (tab === "clinvar") return all.findings.some((f) => f.genes.includes(g)) || all.classic.some((c) => c.gene.split("/").includes(g));
      if (tab === "alphamissense") return all.predictions.some((p) => p.source === "alpha_missense" && p.genes.includes(g));
      if (tab === "cadd") return all.predictions.some((p) => p.source === "cadd" && p.genes.includes(g));
      if (tab === "gencc") return !!all.gencc?.genes.some((x) => x.symbol === g);
      if (tab === "actionability") return !!all.actionability?.genes.some((x) => x.symbol === g);
      if (tab === "medlineplus") return (all.medlineplus ?? []).some((x) => x.symbol === g);
      if (tab === "hpo") return (all.hpo?.genes ?? []).some((x) => x.symbol === g);
      if (tab === "repeats") return repeatsShown(repeats.report, repeats.shown, g, "").length > 0;
      return genesFor(tab as GeneTab, all.genes).some((x) => x.symbol === g);
    };
    const tabs = [
      { tab: "clinvar", label: "ClinVar" },
      { tab: "alphamissense", label: "AlphaMissense" },
      { tab: "cadd", label: "CADD" },
      ...GENE_TABS.slice(0, 1).map((g) => ({ tab: g.tab as string, label: g.label })),
      { tab: "gencc", label: "GenCC" },
      { tab: "actionability", label: "ClinGen Actionability" },
      ...GENE_TABS.slice(1).map((g) => ({ tab: g.tab as string, label: g.label })),
      { tab: "medlineplus", label: "MedlinePlus" },
      { tab: "hpo", label: "HPO" },
      { tab: "repeats", label: t("repeats.tab") },
    ];
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [health, follow, lng, build, repeats.report, repeats.shown]);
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
        label: `${t("category.prediction")}, ${t(`reliability.${p.reliability ?? "none"}`).toLowerCase()}`,
      });
    return m;
  }, [health, t]);
  const orphanetBase = health?.orphanet_available ? bases.find((b) => b.source.id === health.orphanet_available) : undefined;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const optionalIds = ["gencc", "clingen_actionability", "thousand_genomes", "gnomad_exomes", `alphamissense_${suffix}`, `cadd_${suffix}`, `genes_${suffix}`, "imputation_panel"];
  optionalIds.push("medlineplus_genetics", "hpo", `hpo_${lng.split("-")[0]}`);
  // Files on another build need the position equivalences to use the GRCh37 databases.
  if (build === "GRCh36") optionalIds.push("liftover_grch36");
  if (build === "GRCh38") optionalIds.push("liftover_grch38");
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);
  // Databases installed after the last analysis that it would use. Not the imputation panel:
  // only "Analyse with imputation" uses it (crates/dna-health), and then it is in `bases_used`.
  const newBases = health
    ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && b.source.id !== "imputation_panel" && !health.bases_used.some((u) => u.id === b.source.id))
    : [];
  // Not the imputation panel: "Analyse with imputation", Ancestry and Polygenic need it.
  const unusedInstalled = bases.filter(
    (b) => b.installed && b.source.used_in.includes("health") && b.source.id !== "imputation_panel" && !health?.bases_used.some((u) => u.id === b.source.id) && !b.source.language,
  );

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.health")}
        subtitle={t("health.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!health}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro
        hasResults={!!health}
        newBases={newBases}
        ready={ready}
        needed={needed}
        busy={busy}
        imputing={imputing}
        panelReady={panelReady}
        error={error}
      />

      {health && (
        <>
          <div className="no-print flex flex-wrap items-center justify-end gap-4">
            <label className="flex items-center gap-2 text-sm" title={t("health.acmg_only_help")}>
              <Switch checked={acmgOnly} onCheckedChange={setAcmgOnly} />
              {t("health.acmg_only")} <Count n={acmgSet.size} />
            </label>
            <SearchBox value={query} onChange={setQuery} placeholder={t("health.search")} />
          </div>
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
          <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
            <TabsList className="no-print">
              {/* While a gene is followed, each database tab shows how much it says about it. */}
              {[
                ["clinvar", "ClinVar", findings.length + classic.length],
                ["alphamissense", "AlphaMissense", predictionsShown.filter((p) => p.source === "alpha_missense").length],
                ["cadd", "CADD", predictionsShown.filter((p) => p.source === "cadd").length],
                ...GENE_TABS.slice(0, 1).map((g) => [g.tab, g.label, genesFor(g.tab, geneList).length] as const),
                ["gencc", "GenCC", genccShown.length],
                ["actionability", "ClinGen Actionability", actionShown.length],
                ...GENE_TABS.slice(1).map((g) => [g.tab, g.label, genesFor(g.tab, geneList).length] as const),
                ["medlineplus", "MedlinePlus", medlineShown(health, followed, q).length],
                ["hpo", "HPO", hpoShown(health, followed, q).length],
                ["repeats", t("repeats.tab"), repeatsList.length],
              ].map(([tab, label, n]) => (
                <TabsTrigger key={tab} value={tab as string} tip={baseTip(t, tab as string)} className={(followed || acmgOnly) && !n ? "opacity-50" : undefined}>
                  <Hl on={!!followed && Number(n) > 0}>{label}</Hl>
                  {(followed || acmgOnly) && <Count n={Number(n)} />}
                </TabsTrigger>
              ))}
            </TabsList>
            <TabsContent value="clinvar">
              <p className="mb-3 text-sm text-muted-foreground">{t("base_tab.clinvar")}</p>
              <Tabs defaultValue={firstLevel((r) => ({ good, fair, poor })[r].length)}>
                <TabsList className="no-print">
                  <TabsTrigger value="good" tip={t("tip.level_tab.good")}>
                    <Hl on={!!followed && good.length > 0}>{t("reliability.good")}</Hl> <Count n={Number(good.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="fair" tip={t("tip.level_tab.fair")}>
                    <Hl on={!!followed && fair.length > 0}>{t("reliability.fair")}</Hl> <Count n={Number(fair.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="poor" tip={t("tip.level_tab.poor")}>
                    <Hl on={!!followed && poor.length > 0}>{t("reliability.poor")}</Hl> <Count n={Number(poor.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="classic" tip={t("health.classic_intro")}>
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
                  <PagedList items={good} render={(f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />} />
                </TabsContent>
                <TabsContent value="fair" className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t("health.fair_intro")}</p>
                  <PagedList items={fair} render={(f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />} />
                </TabsContent>
                <TabsContent value="poor" className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t("health.poor_intro")}</p>
                  <PagedList items={poor} render={(f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />} />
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
                  {src === "cadd" ? (
                    // CADD has no classes of its own: no level (decided by the author, 25-nov).
                    <>
                      <p className="text-sm text-muted-foreground">{t("prediction.cadd_none")}</p>
                      <PagedList items={items} render={(p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />} />
                    </>
                  ) : (
                  <Tabs defaultValue="fair">
                    <TabsList className="no-print">
                      <TabsTrigger value="fair" tip={t("tip.level_tab.fair")}>
                        <Hl on={!!followed && fairP.length > 0}>{t("reliability.fair")}</Hl> <Count n={Number(fairP.length)} />
                      </TabsTrigger>
                      <TabsTrigger value="poor" tip={t("tip.level_tab.poor")}>
                        <Hl on={!!followed && poorP.length > 0}>{t("reliability.poor")}</Hl> <Count n={Number(poorP.length)} />
                      </TabsTrigger>
                    </TabsList>
                    <TabsContent value="fair" className="space-y-3">
                      <p className="text-sm text-muted-foreground">{t("prediction.fair_intro")}</p>
                      <PagedList items={fairP} render={(p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />} />
                    </TabsContent>
                    <TabsContent value="poor" className="space-y-3">
                      <p className="text-sm text-muted-foreground">{t("health.poor_intro")}</p>
                      <PagedList items={poorP} render={(p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />} />
                    </TabsContent>
                  </Tabs>
                  )}
                </TabsContent>
              );
            })}
            <TabsContent value="gencc" className="space-y-3">
              <GenccTab
                section={health.gencc}
                genes={genccShown}
                geneInfos={health.genes}
                interpretations={interpretations}
                acmg={acmgSet}
                followed={followed}
              />
            </TabsContent>
            <TabsContent value="actionability" className="space-y-3">
              <ActionabilityTab section={health.actionability} genes={actionShown} acmg={acmgSet} followed={followed} />
            </TabsContent>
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
                            <TabsTrigger key={lv} value={lv} tip={t(`tip.clingen.${lv}`, { defaultValue: "" })}>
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
                              <PagedList items={genes} render={(g) => <GeneCard key={g.symbol} g={g} tab={tab} level={lv} onFollow={(x) => follow(x)} interpretations={interpretations} />} />
                            </TabsContent>
                          );
                        })}
                      </Tabs>
                    ) : (
                      <>
                        <PagedList items={list} render={(g) => <GeneCard key={g.symbol} g={g} tab={tab} onFollow={(x) => follow(x)} interpretations={interpretations} />} />
                      </>
                    )
                  )}
                </TabsContent>
              );
            })}
            <TabsContent value="medlineplus" className="space-y-3">
              <MedlineTab health={health} followed={followed} q={q} />
            </TabsContent>
            <TabsContent value="hpo" className="space-y-3">
              <HpoTab health={health} followed={followed} q={q} />
            </TabsContent>
            <TabsContent value="repeats" className="space-y-3">
              <RepeatsTab opened={opened} followed={followed} q={q} />
            </TabsContent>
          </Tabs>
          {/* The printed report: the whole analysis, database by database, whatever tab is open. */}
          {printing && <PrintReport health={health} interpretations={interpretations} geneTabs={GENE_TABS} acmg={acmgSet} opened={opened} />}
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
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role.${family(u.id)}`)}
                </p>
              ))}
              <p>
                <Tip text={baseTip(t, "acmg")}>
                  <span className="font-medium">ACMG SF v3.3</span>
                </Tip>
                {": "}
                {t("base_role.acmg")}
              </p>
              <p>
                <Tip text={baseTip(t, "strchive")}>
                  <span className="font-medium">STRchive</span>
                </Tip>
                {": "}
                {t("repeats.base_role")}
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
          {health.medlineplus && <p className="text-xs text-muted-foreground">{t("medlineplus.credit")}</p>}
          {health.hpo && <p className="text-xs text-muted-foreground">{t("hpo.credit", { version: health.hpo.release ?? "" })}</p>}
        </>
      )}
    </div>
  );
}


export function FindingCard({ f }: { f: Finding }) {
  const { t } = useTranslation();
  // Only what ClinVar says; ClinGen, frequencies and predictions are in their own tabs.
  return (
    <ResultCard
      title={f.genes.join(", ") || "—"}
      genes={f.genes}
      mono
      lowered={{ from: f.source_level, to: f.reliability }}
      badges={
        <>
          {f.acmg && (
            <Badge variant="outline" tip={t("tip.acmg_badge")}>
              ACMG SF
            </Badge>
          )}
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="secondary" tip={t(`tip.category.${f.category}`, { defaultValue: "" })}>
            {t(`category.${f.category}`)}
          </Badge>
          {f.imputed !== null && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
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
          {f.lifted_from && <p className="text-xs text-muted-foreground">{t("clinvar_card.lifted_from", { build: f.lifted_from })}</p>}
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
      lowered={{ from: c.source_level, to: c.reliability }}
      badges={
        <>
          <span className="font-mono text-xs text-muted-foreground">{c.gene}</span>
          {c.result !== "not_tested" && <ReliabilityBadge r={c.reliability} />}
          <Badge variant="secondary" tip={t("tip.category.classic")}>
            {t("category.classic")}
          </Badge>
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
      lowered={{ from: p.source_level, to: p.reliability }}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary" tip={t("tip.category.prediction")}>
            {t("category.prediction")}
          </Badge>
          {p.in_clinvar && (
            <Badge variant="outline" tip={t("tip.in_clinvar")}>
              {t("prediction.in_clinvar")}
            </Badge>
          )}
          {p.imputed !== null && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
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
          scoreTip: t(am ? "tip.score.alphamissense" : "tip.score.cadd"),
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


/// Everything the Health analysis found, database by database, for printing or saving
/// as PDF. 🛑 Add every new database of the Health section here too.
function PrintReport({
  health,
  interpretations,
  geneTabs,
  acmg,
  opened,
}: {
  opened: Opened | null;
  health: HealthReport;
  interpretations: Map<string, { interpretation: string; zygosity: string; label: string }>;
  geneTabs: { tab: GeneTab; base: string; label: string }[];
  acmg: Set<string>;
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
      {count === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : children}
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
              r === "poor" ? (
                // Unreliable: one line each (chosen by the user, 25-nov), the full card is on screen.
                <>
                  <p className="text-xs text-muted-foreground">{t("print.poor_rows")}</p>
                  <PrintRows
                    all
                    headers={[t("print.col_gene"), t("print.col_variant"), t("print.col_genotype"), t("print.col_disease"), t("print.col_classification")]}
                    rows={level(r).map((f) => [
                      f.genes.join(", ") || "—",
                      `${f.rsid ? `rs${f.rsid} · ` : ""}${f.chrom}:${f.pos} ${f.reference}>${f.alternate}`,
                      `${f.genotype} · ${t(`zygosity.${f.zygosity}`)}`,
                      f.conditions.length > 0 ? <ConditionLabel c={f.conditions[0]} /> : "—",
                      `${t(`category.${f.category}`)} · ${"★".repeat(f.stars)}${"☆".repeat(Math.max(0, 4 - f.stars))} (${f.stars}/4)`,
                    ])}
                  />
                </>
              ) : (
                level(r).map((f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />)
              ),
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
                src === "cadd" ? (
                  // CADD: no level (no classes of its own), one list.
                  <>
                    <p className="text-sm">{t("prediction.cadd_none")}</p>
                    {items.length === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : items.map((p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />)}
                  </>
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
                )
              ),
            )}
          </React.Fragment>
        );
      })}
      {geneTabs.slice(0, 1).map(geneSection)}
      <GeneBasesPrint
        gencc={health.gencc}
        actionability={health.actionability}
        geneInfos={health.genes}
        interpretations={interpretations}
        acmg={acmg}
        section={section}
      />
      {geneTabs.slice(1).map(geneSection)}
      <DiseaseInfoPrint health={health} section={section} sub={sub} />
      <RepeatsPrint opened={opened} section={section} sub={sub} />
    </div>
  );
  // One database that describes genes (ClinGen, Orphanet, frequencies, positions).
  function geneSection({ tab, label }: { tab: GeneTab; label: string }) {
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
            <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
          ) : (
            list.map((g) => <GeneCard key={g.symbol} g={g} tab={tab} onFollow={() => {}} interpretations={interpretations} />)
          ),
        )}
      </React.Fragment>
    );
  }
}


