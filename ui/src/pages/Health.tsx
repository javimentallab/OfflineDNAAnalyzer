import * as React from "react";
import { useTranslation } from "react-i18next";
import { RELIABILITY_LEVELS, type ClassicResult, type Finding, type GeneInfo, type HealthArchaic, type HealthArchaicVariant, type HealthReport, type Level, type Opened, type Prediction, type Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp, type Mode } from "@/state";
import {
  Badge,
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
import { baseTip, family } from "@/lib/tips";
import { ConditionLabel, ConditionList, ReliabilityBadge, ResultCard, conditionLabel, levelKey } from "@/components/ResultCard";
import { PrintLevels, PrintRows, printSection, printSub } from "@/components/PrintRows";
import { ArchaicEffectCard } from "@/components/ArchaicEffectCard";
import { UnreadNote, unreadOf } from "@/components/UnreadNote";
import { DefencesCoverage, DefencesPrint, DefencesTab, defencesShown } from "@/components/DefencesCard";
import { BaseCard } from "@/pages/Bases";
import { AlsoIn, FollowContext } from "@/components/ResultCard";
import { CLINGEN_GROUPS, GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Fold, FollowBanner, Hl, SearchBox, SectionHeader, SectionIntro, PagedList, ReliabilityTabs, usePrinting, useLevelTab, useSectionRun, BaseUsedLine, OptionalMissing, LevelTabs, NeedBase } from "@/components/Section";
import { ActionabilityTab, GeneBasesPrint, GenccTab, actionGenes, genccGenes } from "@/components/HealthGeneBases";
import { DiseaseInfoPrint, HpoCoverage, HpoTab, MedlineTab, hpoAt, hpoCount, hpoShown, medlineAt, medlineCount, medlineShown } from "@/components/DiseaseInfo";
import { RepeatsPrint, RepeatsTab, repeatsShown } from "@/components/RepeatsTab";
import { useRepeats } from "@/lib/repeats";
import { byReliable, useFirstTab } from "@/lib/tabOrder";
import { tabTipOf, tabTitle } from "@/lib/tabTip";
import { OrganActivityPrint, OrganActivityTab, organShown } from "@/components/OrganActivity";
import { PgsTraitPrint, PgsTraitTab, pgsTabReady, pgsTabReliable, pgsTabScores } from "@/components/PgsTraitTab";

const INTERPRETATION_ORDER = ["at_risk", "both_copies", "possible_compound_heterozygous", "carrier", "unknown_inheritance", "informational"];
const DISEASE = ["pathogenic", "likely_pathogenic", "conflicting"];
/// The database tabs in their written order (the order of a tie: see `byReliable`).
const HEALTH_TABS = ["clinvar", "alphamissense", "cadd", "clingen", "gencc", "actionability", "orphanet", "thousand_genomes", "gnomad", "genes", "medlineplus", "hpo", "archaic", "defences", "organ_activity", "blood_tests", "repeats"];
/// Population data, not yours: always last, in their written order (decided by the author, 1-dic).
const POPULATION_TABS = ["thousand_genomes", "gnomad"];
/// Databases of genes, not of your variants: their «Fiable» says the link between the gene and
/// the disease is well proven, not that you have it. They go after the tabs of your variants,
/// in their written order, whatever they count (decided by the author, 1-dic).
const GENE_CATALOGUE_TABS = ["clingen", "gencc", "actionability", "orphanet", "genes", "medlineplus", "hpo"];
/// Where a tab goes: first the tabs of your variants by their «Fiable» results, then the gene
/// databases, then the population ones.
const rankOf = (reliable: Record<string, number>, tab: string) =>
  POPULATION_TABS.includes(tab) ? -2 : GENE_CATALOGUE_TABS.includes(tab) ? -1 : (reliable[tab] ?? 0);

/** Above the tabs of the gene databases with levels: their «Fiable» is the link between the
 *  gene and the disease, not that you have it (decided by the author, 1-dic). */
function GeneLevelNote() {
  const { t } = useTranslation();
  return <p className="text-sm text-muted-foreground">{t("health.gene_level_note")}</p>;
}

/// The ClinGen classes of a level (Fiable / Con dudas / Poco fiable, as GenCC).
const clingenClasses = (r: Reliability) => CLINGEN_GROUPS.find((x) => x.rel === r)?.classes ?? [];
/// The genes with a ClinGen class of that level.
const clingenAt = (list: GeneInfo[], r: Reliability) => list.filter((g) => g.clingen.some((c) => clingenClasses(r).includes(c.classification)));
/// The cards of a tab with level sub-tabs: one per gene and level it has items at (the sum of its
/// sub-tabs).
const perLevel = <G,>(genes: G[], items: (g: G) => { reliability: Reliability }[]) =>
  RELIABILITY_LEVELS.reduce((n, r) => n + genes.filter((g) => items(g).some((x) => x.reliability === r)).length, 0);

/// AlphaMissense by level: it rates its predictions likely pathogenic at most (Con dudas).
function AlphaMissenseLevels({ fairP, poorP, followed }: { fairP: Prediction[]; poorP: Prediction[]; followed: string | null }) {
  const { t } = useTranslation();
  const [open, setOpen] = useLevelTab(["fair", "poor"] as const, (k) => (k === "fair" ? fairP : poorP).length);
  return (
    <Tabs value={open} onValueChange={setOpen}>
      <TabsList className="no-print">
        <TabsTrigger value="fair" tip={t("tip.rel.alphamissense.fair")}>
          <Hl on={!!followed && fairP.length > 0}>{t("reliability.fair")}</Hl> <Count n={Number(fairP.length)} />
        </TabsTrigger>
        <TabsTrigger value="poor" tip={t("tip.rel.health.poor")}>
          <Hl on={!!followed && poorP.length > 0}>{t("reliability.poor")}</Hl> <Count n={Number(poorP.length)} />
        </TabsTrigger>
      </TabsList>
      <TabsContent value="fair" className="space-y-3">
        <PagedList items={fairP} render={(p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />} />
      </TabsContent>
      <TabsContent value="poor" className="space-y-3">
        <PagedList items={poorP} render={(p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />} />
      </TabsContent>
    </Tabs>
  );
}

export default function HealthPage() {
  const { t, i18n } = useTranslation();
  const { opened, bases, health, polygenic, analyse: run } = useApp();
  const lng = i18n.language;
  const { busy, imputing, error, panelReady } = useSectionRun("health");
  const printing = usePrinting();
  const [query, setQuery] = React.useState("");
  // A gene followed across every database tab.
  const [followed, setFollowed] = React.useState<string | null>(null);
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

  // Nothing runs until the user chooses how to analyse.
  const analyse = (mode: Mode) => {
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
    (g) =>
      (!followed || g.symbol === followed) &&
      // By gene, or by the name of one of its ClinGen or Orphanet diseases (as GenCC and Actionability).
      (!q ||
        g.symbol.toLowerCase().includes(q) ||
        g.clingen.some((c) => c.disease.en.toLowerCase().includes(q) || conditionLabel(c.disease, t).text.toLowerCase().includes(q)) ||
        g.orphanet.some((o) => o.name.toLowerCase().includes(q)) ||
        findings.some((f) => f.genes.includes(g.symbol))) &&
      acmgGene(g.symbol),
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
    { tab: "clingen", base: "clingen_validity", label: t("health.tab_name.clingen") },
    { tab: "orphanet", base: `orphanet_${lng.split("-")[0]}`, label: t("health.tab_name.orphanet") },
    { tab: "thousand_genomes", base: "thousand_genomes", label: t("health.tab_name.thousand_genomes") },
    { tab: "gnomad", base: "gnomad_exomes", label: t("health.tab_name.gnomad") },
    { tab: "genes", base: `genes_${build === "GRCh38" ? "grch38" : "grch37"}`, label: t("health.tab_name.genes") },
  ];
  // The cards of a gene tab: none while its database is not installed (it shows its download).
  const geneTabCount = (tab: GeneTab, baseId: string): number => {
    const base = bases.find((b) => b.source.id === baseId);
    if (base && !base.current) return 0;
    const list = genesFor(tab, geneList);
    return tab === "clingen" ? RELIABILITY_LEVELS.reduce((n, r) => n + clingenAt(list, r).length, 0) : list.length;
  };
  // What each tab shows in its «Fiable» sub-tab, on the whole analysis (not the search, the
  // followed gene nor the ACMG switch): the tabs go by it, most first (decided by the author,
  // 1-dic). A tab without that sub-tab (CADD, AlphaMissense, frequencies, positions…) or whose
  // database is not installed counts 0.
  const clingenReady = !bases.some((b) => b.source.id === "clingen_validity" && !b.current);
  // Blood tests: polygenic scores, from the Polygenic risk analysis (components/PgsTraitTab).
  const pgsReady = pgsTabReady(bases, build, lng);
  const reliable = React.useMemo((): Record<string, number> => {
    if (!health) return {};
    const good = (r: Level) => r === "good";
    return {
      // Its «Fiable» sub-tab: the ClinVar results; the classics have a sub-tab of their own.
      clinvar: health.findings.filter((f) => good(f.reliability)).length,
      clingen: clingenReady ? clingenAt(genesFor("clingen", health.genes), "good").length : 0,
      gencc: health.gencc?.installed ? health.gencc.genes.filter((g) => g.diseases.some((d) => good(d.reliability))).length : 0,
      actionability: health.actionability?.installed ? health.actionability.genes.filter((g) => g.items.some((x) => good(x.reliability))).length : 0,
      medlineplus: health.medlineplus ? medlineAt(health.medlineplus, "good").length : 0,
      hpo: health.hpo ? hpoAt(hpoShown(health, null, ""), "good").length : 0,
      archaic: health.archaic && !health.archaic.missing_base ? archaicShown(health, null, "").filter((v) => good(v.reliability)).length : 0,
      defences: health.defences ? defencesShown(health, null, "").filter((v) => good(v.reliability)).length : 0,
      // GTEx gives no classification: never «Fiable».
      organ_activity: organShown(health, null, "", t).filter((g) => good(g.reliability)).length,
      repeats: repeatsShown(repeats.report, repeats.shown, null, "").filter((x) => good(x.reliability)).length,
      blood_tests: pgsTabReliable(polygenic, "blood_tests", pgsReady),
    };
  }, [health, clingenReady, repeats.report, repeats.shown, polygenic, pgsReady]);
  const goodIn = (tab: string) => rankOf(reliable, tab);
  const [topTab, setTopTab] = useFirstTab(byReliable(HEALTH_TABS, goodIn));
  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const repeatsList = repeatsShown(repeats.report, repeats.shown, followed, q);
  const archaicList = archaicShown(health, followed, q);
  const defencesList = defencesShown(health, followed, q);
  const organList = organShown(health, followed, q, t);
  const CLINVAR_TABS = ["good", "fair", "poor", "classic"] as const;
  const [clinvarTab, setClinvarTab] = useLevelTab(CLINVAR_TABS, (k) => ({ good, fair, poor, classic })[k].length);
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
      if (tab === "hpo") return hpoShown(all, g, "").length > 0;
      if (tab === "archaic") return archaicShown(all, g, "").length > 0;
      if (tab === "defences") return defencesShown(all, g, "").length > 0;
      if (tab === "organ_activity") return organShown(all, g, "", t).length > 0;
      if (tab === "repeats") return repeatsShown(repeats.report, repeats.shown, g, "").length > 0;
      if (tab === "blood_tests") return pgsTabScores(polygenic, "blood_tests", g, "").length > 0;
      return genesFor(tab as GeneTab, all.genes).some((x) => x.symbol === g);
    };
    const tabs = [
      { tab: "clinvar", label: t("health.tab_name.clinvar") },
      { tab: "alphamissense", label: t("health.tab_name.alphamissense") },
      { tab: "cadd", label: t("health.tab_name.cadd") },
      ...GENE_TABS.slice(0, 1).map((g) => ({ tab: g.tab as string, label: g.label })),
      { tab: "gencc", label: t("health.tab_name.gencc") },
      { tab: "actionability", label: t("health.tab_name.actionability") },
      ...GENE_TABS.slice(1).map((g) => ({ tab: g.tab as string, label: g.label })),
      { tab: "medlineplus", label: t("health.tab_name.medlineplus") },
      { tab: "hpo", label: t("health.tab_name.hpo") },
      { tab: "archaic", label: t("health.tab_name.archaic") },
      { tab: "defences", label: t("health.tab_name.defences") },
      { tab: "organ_activity", label: t("health.tab_name.organ_activity") },
      { tab: "repeats", label: t("health.tab_name.repeats") },
      { tab: "blood_tests", label: t("health.tab_name.blood_tests") },
    ];
    // In the order of the tabs: the most «Fiable» results first.
    const inOrder = byReliable(tabs, (x) => rankOf(reliable, x.tab));
    return { follow, tabsFor: (g: string) => inOrder.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [health, follow, lng, build, repeats.report, repeats.shown, reliable, polygenic]);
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
  optionalIds.push("medlineplus_genetics", "hpo", `hpo_${lng.split("-")[0]}`, "gtex_eqtl");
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
              {/* Each database tab with the cards it shows (0 when its database is not installed);
                  where a gene has items at two levels, it counts once per sub-tab, so the number
                  is the sum of its sub-tabs. */}
              {byReliable([
                ["clinvar", t("health.tab_name.clinvar"), findings.length + classic.length],
                ["alphamissense", t("health.tab_name.alphamissense"), health.alphamissense.installed ? predictionsShown.filter((p) => p.source === "alpha_missense" && matchPrediction(p)).length : 0],
                ["cadd", t("health.tab_name.cadd"), health.cadd.installed ? predictionsShown.filter((p) => p.source === "cadd" && matchPrediction(p)).length : 0],
                ...GENE_TABS.slice(0, 1).map((g) => [g.tab, g.label, geneTabCount(g.tab, g.base)] as const),
                ["gencc", t("health.tab_name.gencc"), health.gencc?.installed ? perLevel(genccShown, (g) => g.diseases) : 0],
                ["actionability", t("health.tab_name.actionability"), health.actionability?.installed ? perLevel(actionShown, (g) => g.items) : 0],
                ...GENE_TABS.slice(1).map((g) => [g.tab, g.label, geneTabCount(g.tab, g.base)] as const),
                ["medlineplus", t("health.tab_name.medlineplus"), medlineCount(medlineShown(health, followed, q))],
                ["hpo", t("health.tab_name.hpo"), hpoCount(hpoShown(health, followed, q))],
                ["archaic", t("health.tab_name.archaic"), health.archaic && !health.archaic.missing_base ? archaicList.length : 0],
                ["defences", t("health.tab_name.defences"), health.defences ? defencesList.length : 0],
                ["organ_activity", t("health.tab_name.organ_activity"), organList.length],
                ["repeats", t("health.tab_name.repeats"), repeatsList.length],
                ["blood_tests", t("health.tab_name.blood_tests"), pgsReady ? pgsTabScores(polygenic, "blood_tests", followed, q).length : 0],
              ], ([tab]) => goodIn(tab as string)).map(([tab, label, n]) => (
                <TabsTrigger key={tab} value={tab as string} tip={tabTipOf(t, tab as string, t(`tip.tab.${tab}`))} className={(followed || acmgOnly) && !n ? "opacity-50" : undefined}>
                  <Hl on={!!followed && Number(n) > 0}>{label}</Hl>
                  <Count n={Number(n)} />
                </TabsTrigger>
              ))}
            </TabsList>
            <TabsContent value="clinvar">
              <Tabs value={clinvarTab} onValueChange={setClinvarTab}>
                <TabsList className="no-print">
                  <TabsTrigger value="good" tip={t("tip.rel.health.good")}>
                    <Hl on={!!followed && good.length > 0}>{t("reliability.good")}</Hl> <Count n={Number(good.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="fair" tip={t("tip.rel.health.fair")}>
                    <Hl on={!!followed && fair.length > 0}>{t("reliability.fair")}</Hl> <Count n={Number(fair.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="poor" tip={t("tip.rel.health.poor")}>
                    <Hl on={!!followed && poor.length > 0}>{t("reliability.poor")}</Hl> <Count n={Number(poor.length)} />
                  </TabsTrigger>
                  <TabsTrigger value="classic" tip={t("health.classic_intro")}>
                    <Hl on={!!followed && classic.length > 0}>{t("health.tab_classic")}</Hl> <Count n={Number(classic.length)} />
                  </TabsTrigger>
                </TabsList>
                <TabsContent value="classic" className="space-y-3">
                  {health.listing === "variants_only" && <p className="rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">{t("health.listing_variants_only")}</p>}
                  {(health.listing === "whole_genome" || health.listing === "reference_blocks") && <p className="text-sm text-muted-foreground">{t("health.listing_absent_reference")}</p>}
                  {classic.map((c) => (
                    <ClassicCard key={c.id} c={c} />
                  ))}
                </TabsContent>
                <TabsContent value="good" className="space-y-3">
                  <PagedList items={good} render={(f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />} />
                </TabsContent>
                <TabsContent value="fair" className="space-y-3">
                  <PagedList items={fair} render={(f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />} />
                </TabsContent>
                <TabsContent value="poor" className="space-y-3">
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
                    <AlphaMissenseLevels fairP={fairP} poorP={poorP} followed={followed} />
                  )}
                </TabsContent>
              );
            })}
            <TabsContent value="gencc" className="space-y-3">
              {health.gencc?.installed && <GeneLevelNote />}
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
              {health.actionability?.installed && <GeneLevelNote />}
              <ActionabilityTab section={health.actionability} genes={actionShown} acmg={acmgSet} followed={followed} />
            </TabsContent>
            {GENE_TABS.map(({ tab, base: baseId }) => {
              const base = bases.find((b) => b.source.id === baseId);
              const list = genesFor(tab, geneList);
              return (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  {base && !base.current ? (
                    <>
                      <p className="text-sm">{t("health.tab_needs_base")}</p>
                      <BaseCard b={base} compact />
                    </>
                  ) : (
                    tab === "clingen" ? (
                      <>
                        <GeneLevelNote />
                        {/* Fiable / Con dudas / Poco fiable from ClinGen's classes, as GenCC. */}
                        <ReliabilityTabs
                          followed={!!followed}
                          count={(r) => clingenAt(list, r).length}
                          tip={(r) => t(`tip.rel.clingen.${r}`)}
                          render={(r) => (
                            <PagedList
                              items={clingenAt(list, r)}
                              render={(g) => <GeneCard key={g.symbol} g={g} tab={tab} level={clingenClasses(r)} onFollow={(y) => follow(y)} interpretations={interpretations} />}
                            />
                          )}
                        />
                      </>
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
              {health.medlineplus && <GeneLevelNote />}
              <MedlineTab health={health} followed={followed} q={q} />
            </TabsContent>
            <TabsContent value="hpo" className="space-y-3">
              {health.hpo && <GeneLevelNote />}
              <HpoTab health={health} followed={followed} q={q} />
            </TabsContent>
            <TabsContent value="archaic" className="space-y-3">
              <ArchaicTab a={health.archaic} list={archaicList} unread={archaicShown(health, followed, q, false)} followed={!!followed} />
            </TabsContent>
            <TabsContent value="defences" className="space-y-3">
              <DefencesTab d={health.defences} list={defencesList} unread={defencesShown(health, followed, q, false)} followed={!!followed} />
            </TabsContent>
            <TabsContent value="organ_activity" className="space-y-3">
              <OrganActivityTab health={health} list={organList} followed={!!followed} />
            </TabsContent>
            <TabsContent value="repeats" className="space-y-3">
              <RepeatsTab opened={opened} followed={followed} q={q} />
            </TabsContent>
            <TabsContent value="blood_tests" className="space-y-3">
              <PgsTraitTab tab="blood_tests" followed={followed} q={q} onFollow={(id) => follow(id)} />
            </TabsContent>
          </Tabs>
          {/* The printed report: the whole analysis, database by database, whatever tab is open. */}
          {printing && <PrintReport health={health} interpretations={interpretations} geneTabs={GENE_TABS} acmg={acmgSet} opened={opened} good={goodIn} />}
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
              <ArchaicCoverage a={health.archaic} />
              <DefencesCoverage d={health.defences} />
              <HpoCoverage health={health} />
            </CardContent>
          </Fold>

          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 text-sm">
              {health.bases_used.map((u) => (
                <BaseUsedLine key={u.id} id={u.id} version={u.version} role={t(`base_role.${family(u.id)}`)} />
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
              {health.archaic && (
                <p>
                  <span className="font-medium">{t("health.tab_archaic")}</span>
                  {": "}
                  {t("health.archaic_base_role")}
                </p>
              )}
              {health.defences && (
                <p>
                  <span className="font-medium">{t("health.tab_name.defences")}</span>
                  {": "}
                  {t("health.defences_base_role")}
                </p>
              )}
              <OptionalMissing ids={optionalMissing.map((b) => b.source.id)} />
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

/// The archaic variants read in your file, with the gene followed and the search.
function archaicShown(health: HealthReport | null, followed: string | null, q: string, read = true): HealthArchaicVariant[] {
  return (health?.archaic?.variants ?? []).filter(
    (v) =>
      v.copies !== null === read &&
      (!followed || v.genes.includes(followed)) &&
      (!q || v.genes.some((g) => g.toLowerCase().includes(q)) || v.title.toLowerCase().includes(q) || v.snps.some((s) => s.rsid === q)),
  );
}

/// Tab «Archaic variants»: no database gives them a level, so one list «Unrated» (sub-tabs only
/// when one was deduced by imputation: Poco fiable).
function ArchaicTab({ a, list, unread, followed }: { a: HealthArchaic | undefined; list: HealthArchaicVariant[]; unread: HealthArchaicVariant[]; followed: boolean }) {
  const { t } = useTranslation();
  if (!a) return <p className="text-sm">{t("health.archaic_old_report")}</p>;
  if (a.missing_base) return <NeedBase id={a.missing_base} adds={t("health.archaic_needs_lift")} />;
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("health.archaic_intro")}</p>
      <UnreadNote items={unreadOf(unread)} />
      <LevelTabs
        levels={list.map((v) => v.reliability)}
        followed={followed}
        render={(k) => <PagedList items={list.filter((v) => levelKey(v.reliability) === k)} render={(v) => <ArchaicEffectCard key={v.id} e={v} health current="archaic" />} />}
      />
    </>
  );
}

function ArchaicPrint({ a }: { a: HealthArchaic | undefined }) {
  const { t } = useTranslation();
  if (!a) return <p className="text-sm text-muted-foreground">{t("health.archaic_old_report")}</p>;
  if (a.missing_base) return <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>;
  const list = a.variants.filter((v) => v.copies !== null);
  return (
    <>
      <UnreadNote items={unreadOf(a.variants.filter((v) => v.copies === null))} />
      <PrintLevels levels={list.map((v) => v.reliability)}>
        {(k) => list.filter((v) => levelKey(v.reliability) === k).map((v) => <ArchaicEffectCard key={v.id} e={v} health current="archaic" />)}
      </PrintLevels>
    </>
  );
}

/// What the file reads of the archaic variants.
function ArchaicCoverage({ a }: { a: HealthArchaic | undefined }) {
  const { t } = useTranslation();
  if (!a || a.missing_base) return null;
  const unread = a.variants.filter((v) => v.copies === null);
  return (
    <>
      <p>{t("health.archaic_coverage", { read: a.variants.length - unread.length, total: a.variants.length })}</p>
      {unread.length > 0 && <p className="text-muted-foreground">{t("archaic.coverage_unread", { list: unread.map((v) => v.title).join("; ") })}</p>}
    </>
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
  good,
}: {
  opened: Opened | null;
  health: HealthReport;
  interpretations: Map<string, { interpretation: string; zygosity: string; label: string }>;
  geneTabs: { tab: GeneTab; base: string; label: string }[];
  acmg: Set<string>;
  /** Where each tab goes (see `rankOf`): the databases go in the order of the tabs. */
  good: (tab: string) => number;
}) {
  const { t } = useTranslation();
  const order = (f: Finding) => (DISEASE.includes(f.category) ? 0 : 10) + INTERPRETATION_ORDER.indexOf(f.interpretation);
  const level = (r: string) => health.findings.filter((f) => f.reliability === r).sort((a, b) => order(a) - order(b));
  const preds = (src: "alpha_missense" | "cadd") => health.predictions.filter((p) => p.source === src);
  const geneBases = (only: "gencc" | "actionability") => (
    <GeneBasesPrint gencc={health.gencc} actionability={health.actionability} geneInfos={health.genes} interpretations={interpretations} acmg={acmg} only={only} />
  );
  // Each database with its tab, in the written order of the tabs.
  const sections: [string, React.ReactNode][] = [
      ["clinvar", printSection(
        tabTitle(t, "clinvar", t("health.tab_name.clinvar")),
        t("base_tab.clinvar"),
        <>
          {RELIABILITY_LEVELS.map((r) => (
            <React.Fragment key={r}>{printSub(
              t(`reliability.${r}`),
              level(r).length,
              r === "poor" ? (
                // Unreliable: one line each (chosen by the user, 25-nov), the full card is on screen.
                <>
                  <p className="print-keep-next text-xs text-muted-foreground">{t("print.poor_rows")}</p>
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
            )}</React.Fragment>
          ))}
          {printSub(
            t("health.tab_classic"),
            health.classic.length,
            health.classic.map((c) => <ClassicCard key={c.id} c={c} />),
          )}
        </>,
      )],
      ...(["alpha_missense", "cadd"] as const).map((src): [string, React.ReactNode] => {
        const key = src === "cadd" ? "cadd" : "alphamissense";
        const summary = health[key];
        const items = preds(src);
        return [key, (
          <React.Fragment key={src}>
            {printSection(
              tabTitle(t, key, t(`health.tab_name.${key}`)),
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
                  {(["fair", "poor"] as const).map((r) => (
                    <React.Fragment key={r}>{printSub(
                      t(`reliability.${r}`),
                      items.filter((p) => p.reliability === r).length,
                      items.filter((p) => p.reliability === r).map((p) => <PredictionCard key={`${p.chrom}-${p.pos}-${p.alternate}`} p={p} />),
                    )}</React.Fragment>
                  ))}
                </>
                )
              ),
            )}
          </React.Fragment>
        )];
      }),
      ...geneTabs.slice(0, 1).map((g): [string, React.ReactNode] => [g.tab, geneSection(g)]),
      ["gencc", geneBases("gencc")],
      ["actionability", geneBases("actionability")],
      ...geneTabs.slice(1).map((g): [string, React.ReactNode] => [g.tab, geneSection(g)]),
      ["medlineplus", <DiseaseInfoPrint health={health} only="medlineplus" />],
      ["hpo", <DiseaseInfoPrint health={health} only="hpo" />],
      ["archaic", printSection(tabTitle(t, "archaic", t("health.tab_name.archaic")), t("health.archaic_intro"), <ArchaicPrint a={health.archaic} />)],
      ["defences", printSection(tabTitle(t, "defences", t("health.tab_name.defences")), t("defences.intro"), <DefencesPrint d={health.defences} />)],
      ["organ_activity", printSection(tabTitle(t, "organ_activity", t("health.tab_name.organ_activity")), t("base_tab.organ_activity"), <OrganActivityPrint health={health} />)],
      ["repeats", <RepeatsPrint opened={opened} />],
      ["blood_tests", <PgsTraitPrint tab="blood_tests" name={t("health.tab_name.blood_tests")} />],
  ];
  return (
    <div className="print-only space-y-4">
      {byReliable(sections, ([tab]) => good(tab)).map(([tab, node]) => (
        <React.Fragment key={tab}>{node}</React.Fragment>
      ))}
    </div>
  );
  // One database that describes genes (ClinGen, Orphanet, frequencies, positions).
  function geneSection({ tab, label }: { tab: GeneTab; label: string }) {
    const list = genesFor(tab, health.genes);
    const used = health.bases_used.some((b) => family(b.id) === family(geneTabs.find((g) => g.tab === tab)!.base));
    return (
      <React.Fragment key={tab}>
        {printSection(
          tabTitle(t, tab, label),
          t(`base_tab.${tab}`),
          !used ? (
            <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
          ) : tab === "clingen" ? (
            <>
              {CLINGEN_GROUPS.map((x) => {
                const genes = list.filter((g) => g.clingen.some((c) => x.classes.includes(c.classification)));
                return (
                  <React.Fragment key={x.rel}>
                    {printSub(
                      t(`reliability.${x.rel}`),
                      genes.length,
                      genes.map((g) => <GeneCard key={g.symbol} g={g} tab={tab} level={x.classes} onFollow={() => {}} interpretations={interpretations} />),
                    )}
                  </React.Fragment>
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


