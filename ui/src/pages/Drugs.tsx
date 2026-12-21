import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import { RELIABILITY_LEVELS, type ClinPgxFinding, type DpwgFinding, type DrugRecommendation, type DrugsReport, type GeneCall, type Level } from "@/lib/api";
import { byReliable, useFirstTab } from "@/lib/tabOrder";
import { drugsLangStuck } from "@/lib/relocalize";
import { tabTipOf, tabTitle } from "@/lib/tabTip";
import { capitalise, formatNumber } from "@/lib/utils";
import { useApp, type Mode } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { AlsoIn, FollowContext, GeneCallsContext, LoweredNotice, ReliabilityBadge, ResultCard, conditionLabel, levelKey, useReadingReasons } from "@/components/ResultCard";
import { GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Empty, Fold, FollowBanner, Hl, LevelTabs, ReliabilityTabs, SearchBox, SectionHeader, SectionIntro, PagedList, usePrinting, useSectionRun, BaseUsedLine, NeedBase } from "@/components/Section";
import { family } from "@/lib/tips";
import { PrintLevels, PrintRows, printSection, printSub } from "@/components/PrintRows";
import { FindingCard } from "@/pages/Health";
import { alleleName } from "@/lib/alleleName";
import { FdaCoverage, FdaPrint, FdaTab, fdaFilter } from "@/pages/DrugsFda";
import { HlaPrint, HlaTab, ReadsCoverage, hlaFilter, hlaPhenotypeText } from "@/pages/DrugsReads";

/// CPIC population labels and their translation keys.
const POPULATION: Record<string, string> = {
  "adults": "adults",
  "pediatrics": "pediatrics",
  "child >40kg_adult": "child40_adult",
  "<= 1g per day": "upto1g",
  "CBZ naive": "cbz_naive",
  "CBZ use >3mos": "cbz_3m",
  "CBZ-no alternatives": "cbz_no_alt",
  "CVI ACS PCI": "cvi_acs_pci",
  "CVI non-ACS non-PCI": "cvi_other",
  "NVI": "nvi",
  "OXC naive": "oxc_naive",
  "OXC use >3 mos": "oxc_3m",
  "PHT naive": "pht_naive",
  "PHT use >3mos": "pht_3m",
};

const STRENGTHS = ["Strong", "Moderate", "Optional", "No Recommendation"];

/// Some annotations name two genes: "IFNL3;IFNL4".
function genesOf(g: string): string[] {
  return g.split(";").map((x) => x.trim()).filter(Boolean);
}

/// Guideline texts come from HTML lists and paragraphs: no leading dashes, and a space
/// after each full stop.
/// The list items of DPWG come glued too (9-dic), in English and in the translations:
/// «desmethylvenlafaxine2. if necessary», «(… ezetimiba)3. indicar», «alternativeConsider»:
/// «; 2. if», «); 3. indicar», «alternative. Consider». Gene names («CYP2D6. ») are left alone:
/// only a single digit after a lower-case letter or «)» and before a lower-case word. Only for
/// DPWG: in ClinPGx it would split names like «PharmVar».
function tidy(s: string): string {
  return s
    .replace(/(^|[.:])\s*-\s+/g, "$1 ")
    .replace(/\.(?=[A-ZÁÉÍÓÚÑ¿¡])/g, ". ")
    .replace(/:(\d)\. (?=[A-Za-zÁÉÍÓÚÑáéíóúñü])/g, ": $1. ")
    .replace(/([a-záéíóúñü)])(\d)\. (?=[a-záéíóúñü])/g, "$1; $2. ")
    .replace(/([a-záéíóúñü])([A-ZÁÉÍÓÚÑ][a-záéíóúñü])/g, "$1. $2")
    .trim();
}

/// Allele names, with "Reference" (no change from the reference sequence) translated.
function alleleLabel(n: string | null, t: (k: string, o?: Record<string, unknown>) => string): string {
  return alleleName(n, t);
}

function phenotypeLabel(p: string | null, t: (k: string, o?: Record<string, unknown>) => string): string {
  if (!p) return "—";
  return t(`cpic_pheno.${p}`, { defaultValue: p });
}

/// The phenotype of a gene call: HLA genes say which alleles CPIC asks about are there.
function callPhenotype(c: GeneCall, t: (k: string, o?: Record<string, unknown>) => string): string {
  return c.gene.startsWith("HLA-") ? hlaPhenotypeText(c, t) : phenotypeLabel(c.phenotype, t);
}

/// "Positions read: 5 of 9", or that the gene was read from the reads of the file.
function readingOf(c: GeneCall, t: (k: string, o?: Record<string, unknown>) => string): string {
  return c.notes.includes("from_reads") ? t("drugs.positions_reads") : t("drugs.positions", { read: c.positions_read, total: c.positions_total });
}

/// The database tabs in their written order (the order of a tie: see `byReliable`).
const DRUGS_TABS = ["clinvar", "clinpgx", "cpic", "dpwg", "fda", "hla", "thousand_genomes", "gnomad", "genes"];
/// Population data, not yours: always last, in their written order (decided by the author, 1-dic).
const POPULATION_TABS = ["thousand_genomes", "gnomad"];
/// Where a tab goes: by its «Fiable» results, the population tabs after every other one.
const rankOf = (reliable: Record<string, number>, tab: string) => (POPULATION_TABS.includes(tab) ? -1 : (reliable[tab] ?? 0));

/// The results of each tab in its «Fiable» sub-tab, on the whole analysis; 0 while its database
/// is not installed (the tab shows its download). The gene tabs have no levels: 0.
function drugsReliable(drugs: DrugsReport | null | undefined): Record<string, number> {
  if (!drugs) return {};
  const good = (xs: { reliability: Level }[]) => xs.filter((x) => x.reliability === "good").length;
  return {
    clinvar: good(drugs.findings),
    clinpgx: drugs.clinpgx.installed ? good(drugs.clinpgx.findings) : 0,
    cpic: drugs.cpic_installed ? good(drugs.cpic.recommendations) : 0,
    dpwg: drugs.dpwg.installed ? good(drugs.dpwg.findings) : 0,
    fda: drugs.fda?.installed ? good(drugs.fda.findings) : 0,
    hla: drugs.from_reads && !drugs.from_reads.hla_base_missing ? good(drugs.from_reads.hla) : 0,
  };
}

export default function DrugsPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, drugs, analyse: run } = useApp();
  const { busy, imputing, error, panelReady } = useSectionRun("drugs");
  const printing = usePrinting();
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  // Saved before 2-dic in another language: those texts cannot change language (lib/relocalize.ts).
  const stuckLang = drugsLangStuck(drugs, lng);
  // What each tab shows in its «Fiable» sub-tab, on the whole analysis (not the search nor the
  // followed gene): the tabs go by it, most first (decided by the author, 1-dic). A tab without
  // levels (frequencies, positions) or whose database is not installed counts 0.
  const reliable = React.useMemo(() => drugsReliable(drugs), [drugs]);
  const goodIn = (tab: string) => rankOf(reliable, tab);
  const [topTab, setTopTab] = useFirstTab(byReliable(DRUGS_TABS, goodIn));

  const build = opened?.summary.build;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  const needed = bases.filter((b) => b.source.id === clinvarId || b.source.id === "cpic");
  const ready = needed.every((b) => b.current || (b.source.id.startsWith("clinvar") && bases.some((x) => x.source.id.startsWith("clinvar") && x.current)));

  const analyse = (mode: Mode) => {
    if (!opened || !ready || busy) return;
    run("drugs", mode);
  };

  const q = query.trim().toLowerCase();
  const hasGene = (genes: string[]) => !followed || genes.includes(followed);
  const findings = (drugs?.findings ?? []).filter((f) => hasGene(f.genes) && (!q || f.genes.some((g) => g.toLowerCase().includes(q)) || f.conditions.some((c) => c.en.toLowerCase().includes(q) || conditionLabel(c, t).text.toLowerCase().includes(q))));
  const recs = (drugs?.cpic.recommendations ?? []).filter((r) => hasGene(r.genes) && (!q || r.drug.toLowerCase().includes(q) || r.genes.some((g) => g.toLowerCase().includes(q))));
  const dpwg = (drugs?.dpwg.findings ?? []).filter((f) => hasGene([f.gene]) && (!q || f.gene.toLowerCase().includes(q) || f.drug.toLowerCase().includes(q)));
  const fda = fdaFilter(drugs?.fda, followed, q);
  const hla = hlaFilter(drugs?.from_reads, followed, q);
  const pgx = (drugs?.clinpgx.findings ?? []).filter(
    (f) => hasGene(genesOf(f.gene)) && (!q || f.gene.toLowerCase().includes(q) || f.drugs.some((d) => d.toLowerCase().includes(q)) || f.phenotypes.some((p) => p.toLowerCase().includes(q))),
  );
  // The gene tabs: by gene, or the genes of what the search found in the other tabs ("warfarina").
  const foundGenes = new Set([...findings.flatMap((f) => f.genes), ...recs.flatMap((r) => r.genes), ...dpwg.map((f) => f.gene), ...pgx.flatMap((f) => genesOf(f.gene))]);
  const geneList = (drugs?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q) || foundGenes.has(g.symbol)));
  const GENE_TABS: { tab: GeneTab; base: string; label: string }[] = [
    { tab: "thousand_genomes", base: "thousand_genomes", label: t("drugs.tab_name.thousand_genomes") },
    { tab: "gnomad", base: "gnomad_exomes", label: t("drugs.tab_name.gnomad") },
    { tab: "genes", base: `genes_${suffix}`, label: t("drugs.tab_name.genes") },
  ];
  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const has = (g: string, tab: string): boolean => {
      if (!drugs) return false;
      if (tab === "clinvar") return drugs.findings.some((f) => f.genes.includes(g));
      if (tab === "cpic") return drugs.cpic.recommendations.some((r) => r.genes.includes(g));
      if (tab === "clinpgx") return drugs.clinpgx.findings.some((f) => genesOf(f.gene).includes(g));
      if (tab === "dpwg") return drugs.dpwg.findings.some((f) => f.gene === g);
      if (tab === "fda") return !!drugs.fda?.findings.some((f) => f.genes.includes(g));
      if (tab === "hla") return !!drugs.from_reads?.hla.some((h) => h.gene === g);
      return genesFor(tab as GeneTab, drugs.genes).some((x) => x.symbol === g);
    };
    const tabs = [...["clinvar", "clinpgx", "cpic", "dpwg", "fda", "hla"].map((tab) => ({ tab, label: t(`drugs.tab_name.${tab}`) })), ...GENE_TABS.map((x) => ({ tab: x.tab as string, label: x.label }))];
    // In the order of the tabs: the most «Fiable» results first.
    const inOrder = byReliable(tabs, (x) => rankOf(reliable, x.tab));
    return { follow, tabsFor: (g: string) => inOrder.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [drugs, follow, suffix, reliable, t]);
  const optionalIds = ["thousand_genomes", "gnomad_exomes", `genes_${suffix}`, "imputation_panel", "fda_pgx", "imgt_hla"];
  // Not the imputation panel: only "Analyse with imputation" uses it (crates/dna-health drugs.rs).
  const newBases = drugs
    ? bases.filter(
        (b) =>
          b.current &&
          optionalIds.includes(b.source.id) &&
          b.source.id !== "imputation_panel" &&
          // IPD-IMGT/HLA only types the HLA from the reads of a BAM or CRAM: a chip never uses it.
          !(b.source.id === "imgt_hla" && !opened?.sequencing) &&
          !drugs.bases_used.some((u) => u.id === b.source.id),
      )
    : [];

  // The database with the most «Fiable» results first, the population ones last; a tie keeps
  // this order.
  const tabsTop: [string, string, number][] = byReliable<[string, string, number]>([
    ["clinvar", t("drugs.tab_name.clinvar"), findings.length],
    ["clinpgx", t("drugs.tab_name.clinpgx"), pgx.length],
    ["cpic", t("drugs.tab_name.cpic"), recs.length],
    ["dpwg", t("drugs.tab_name.dpwg"), dpwg.length],
    ["fda", t("drugs.tab_name.fda"), fda.length],
    ["hla", t("drugs.tab_name.hla"), hla.length],
    // None while the database is not installed: the tab shows its download.
    ...GENE_TABS.map((g) => [g.tab, g.label, bases.some((b) => b.source.id === g.base && !b.current) ? 0 : genesFor(g.tab, geneList).length] as [string, string, number]),
  ], ([tab]) => goodIn(tab));

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.drugs")}
        subtitle={t("drugs.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!drugs}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!drugs} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {drugs && (
        <GeneCallsContext.Provider value={drugs.cpic.calls}>
          <SearchBox value={query} onChange={setQuery} placeholder={t("drugs.search")} />
          {drugs.listing === "variants_only" && <p className="rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">{t("drugs.listing_variants_only")}</p>}
          {(drugs.listing === "whole_genome" || drugs.listing === "reference_blocks") && <p className="text-sm text-muted-foreground">{t("drugs.listing_absent_reference")}</p>}
          {stuckLang && (
            <p className="rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">
              {t("drugs.legacy_language", { lang: new Intl.DisplayNames([i18n.language], { type: "language" }).of(stuckLang) ?? stuckLang })}
            </p>
          )}
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {tabsTop.map(([tab, label, n]) => (
                  <TabsTrigger key={tab} value={tab} tip={tabTipOf(t, tab, t(`tip.tab.${tab === "clinvar" ? "drugs_clinvar" : tab}`))} className={followed && !n ? "opacity-50" : undefined}>
                    <Hl on={!!followed && n > 0}>{label}</Hl>
                    <Count n={n} />
                  </TabsTrigger>
                ))}
              </TabsList>

              <TabsContent value="cpic" className="space-y-3">
                {!drugs.cpic_installed ? (
                  <NeedBase id="cpic" />
                ) : (
                  <LevelTabs
                    levels={recs.map((r) => r.reliability)}
                    followed={!!followed}
                    tip={(rel) => t(rel === "none" ? "tip.rel.cpic.none" : `tip.level_tab.${rel}`)}
                    render={(rel) => <CpicList recs={recs} reliability={rel} calls={drugs.cpic.calls} />}
                  />
                )}
              </TabsContent>

              <TabsContent value="clinvar" className="space-y-3">
                <ReliabilityTabs
                  followed={!!followed}
                  count={(r) => findings.filter((f) => f.reliability === r).length}
                  render={(r) =>
                    findings
                      .filter((f) => f.reliability === r)
                      .map((f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />)
                  }
                />
              </TabsContent>

              <TabsContent value="dpwg" className="space-y-3">
                {drugs.dpwg.installed && dpwg.length > 0 && <p className="text-xs text-muted-foreground">{t("drugs.dpwg_own_words")}</p>}
                {!drugs.dpwg.installed ? (
                  <NeedBase id="dpwg" />
                ) : (
                  <LevelTabs
                    levels={dpwg.map((f) => f.reliability)}
                    followed={!!followed}
                    tip={(rel) => t(rel === "none" ? "tip.rel.dpwg.none" : `tip.level_tab.${rel}`)}
                    render={(rel) => (
                      <PagedList items={dpwg.filter((f) => levelKey(f.reliability) === rel)} render={(f) => <DpwgCard key={`${f.guideline}-${f.label}-${f.recommendation.slice(0, 20)}`} f={f} />} />
                    )}
                  />
                )}
              </TabsContent>

              <TabsContent value="fda" className="space-y-3">
                <FdaTab fda={drugs.fda} list={fda} followed={followed} />
              </TabsContent>

              <TabsContent value="hla" className="space-y-3">
                <HlaTab reads={drugs.from_reads} list={hla} followed={followed} calls={drugs.cpic.calls} />
              </TabsContent>

              <TabsContent value="clinpgx" className="space-y-3">
                {!drugs.clinpgx.installed ? (
                  <NeedBase id="clinpgx_clinical" />
                ) : (
                  <LevelTabs
                    levels={pgx.map((f) => f.reliability)}
                    followed={!!followed}
                    tip={(rel) => t(`tip.rel.clinpgx.${rel}`)}
                    render={(rel) => <PagedList items={pgx.filter((f) => levelKey(f.reliability) === rel)} render={(f) => <ClinPgxCard key={f.id} f={f} />} />}
                  />
                )}
              </TabsContent>

              {GENE_TABS.map(({ tab, base: baseId }) => {
                const base = bases.find((b) => b.source.id === baseId);
                const list = genesFor(tab, geneList);
                return (
                  <TabsContent key={tab} value={tab} className="space-y-3">
                    {base && !base.current ? (
                      <NeedBase id={baseId} />
                    ) : (
                      <PagedList items={list} render={(g) => <GeneCard key={g.symbol} g={g} tab={tab} onFollow={(x) => follow(x)} interpretations={new Map()} />} />
                    )}
                  </TabsContent>
                );
              })}
            </Tabs>
          </FollowContext.Provider>
          {printing && <DrugsPrint drugs={drugs} geneTabs={GENE_TABS} good={goodIn} />}

          <Fold title={t("drugs.coverage_title")}>
            <CardHeader>
              <CardDescription>{t("drugs.coverage", { total: formatNumber(drugs.drug_total, lng), found: formatNumber(drugs.findings.length, lng) })}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              {drugs.cpic_installed && <CpicCoverage calls={drugs.cpic.calls} recs={drugs.cpic.recommendations} />}
              {drugs.dpwg.installed && drugs.dpwg.no_change.length > 0 && (
                <p>
                  <span className="font-medium">{t("drugs.dpwg_no_change")}</span> {drugs.dpwg.no_change.join(", ")}.
                </p>
              )}
              {drugs.dpwg.installed && drugs.dpwg.unreadable.length > 0 && <p>{t("drugs.dpwg_unreadable", { genes: drugs.dpwg.unreadable.join(", ") })}</p>}
              {drugs.dpwg.installed && (drugs.dpwg.not_read ?? []).length > 0 && <p>{t("drugs.dpwg_not_read", { genes: (drugs.dpwg.not_read ?? []).join(", ") })}</p>}
              <FdaCoverage fda={drugs.fda} />
              <ReadsCoverage reads={drugs.from_reads} />
              {drugs.clinpgx.installed && (
                <p>{t("drugs.clinpgx_coverage", { total: formatNumber(drugs.clinpgx.total, lng), found: formatNumber(drugs.clinpgx.findings.length, lng) })}</p>
              )}
              {!drugs.from_reads && <p>{t("drugs.chip_limits")}</p>}
              {drugs.matched_by_rsid && <p className="text-muted-foreground">{t("health.by_rsid")}</p>}
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {drugs.bases_used.map((u) => (
                <BaseUsedLine key={u.id} id={u.id} version={u.version} role={t(`base_role_drugs.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })} />
              ))}
              <Button variant="link" size="sm" className="no-print h-auto" onClick={() => setPage("bases")}>
                {t("nav.bases")}
              </Button>
            </CardContent>
          </Fold>
        </GeneCallsContext.Provider>
      )}
    </div>
  );
}


/// Recommendations at one reliability level, strongest first.
function CpicList({ recs, reliability, calls }: { recs: DrugRecommendation[]; reliability: string; calls: GeneCall[] }) {
  const rank = (c: string) => (STRENGTHS.indexOf(c) < 0 ? 99 : STRENGTHS.indexOf(c));
  const list = recs.filter((r) => levelKey(r.reliability) === reliability).sort((a, b) => rank(a.classification) - rank(b.classification) || a.drug.localeCompare(b.drug));
  return (
    <>
      {list.length === 0 && <Empty />}
      {list.map((r, i) => (
        <RecommendationCard key={`${r.drug}-${r.population}-${i}`} r={r} calls={calls} />
      ))}
    </>
  );
}

/// What your file says of each CPIC gene, including the ones a chip cannot read.
function CpicCoverage({ calls, recs }: { calls: GeneCall[]; recs: DrugRecommendation[] }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-1">
      <p className="font-medium">{t("drugs.cpic_genes")}</p>
      <ul className="space-y-1">
        {calls.map((c) => {
          const used = recs.some((r) => r.genes.includes(c.gene));
          return (
            <li key={c.gene} className="text-xs">
              <span className="font-mono font-medium">{c.gene}</span>
              {": "}
              {c.diplotype ? (
                <>
                  {callPhenotype(c, t)} ({alleleLabel(c.diplotype, t)}) · {readingOf(c, t)}
                  {!used && <span className="text-muted-foreground"> · {t("drugs.no_recommendation_for_result")}</span>}
                </>
              ) : (
                <span className="text-muted-foreground">{t(`call_note.${c.notes[0] ?? "no_positions_read"}`)}</span>
              )}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/// La fuerza de la evidencia de CPIC como clave de texto: la tabla la escribe con mayúsculas o
/// sin ellas y con la errata «Definitve».
function evidenceKey(e: string): string {
  const k = e.trim().toLowerCase();
  if (k === "definitve") return "definitive";
  if (k === "inadequate evidence") return "inadequate";
  return k.replace(/\s+/g, "_");
}

/// How a gene was read: its alleles, the positions read and why it may be doubtful.
function GeneReading({ c }: { c: GeneCall }) {
  const { t } = useTranslation();
  // Open when printing, so the report has everything.
  const ref = React.useRef<HTMLDetailsElement>(null);
  React.useEffect(() => {
    const open = () => ref.current?.setAttribute("open", "");
    window.addEventListener("beforeprint", open);
    return () => window.removeEventListener("beforeprint", open);
  }, []);
  return (
    <details ref={ref} className="rounded-md border p-2 text-xs">
      <summary className="cursor-pointer">
        <span className="font-mono font-medium">{c.gene}</span> · {t("drugs.diplotype", { diplotype: alleleLabel(c.diplotype, t) })} · {callPhenotype(c, t)}
        {c.activity_score ? ` · ${t("drugs.activity", { score: c.activity_score })}` : ""} · {readingOf(c, t)}{" "}
        <span className="text-muted-foreground">({t("drugs.how_read")})</span>
      </summary>
      <div className="mt-1 space-y-1">
      <ul className="list-disc ps-5">
      {c.alleles.map((a, i) => (
          <li key={i}>
            <span className="font-mono">{alleleLabel(a.name, t)}</span>: {t(`allele_function.${a.function}`, { defaultValue: a.function })}
            {a.evidence && (
              <span className="text-muted-foreground">
                {" · "}
                {t("drugs.allele_evidence", { level: t(`cpic_evidence.${evidenceKey(a.evidence)}`, { defaultValue: a.evidence }) })}
              </span>
            )}
          </li>
        ))}
      </ul>
      {/* Un informe de antes del 26-nov no trae la evidencia de CPIC y su nivel lo puso el
          programa según la lectura: no se enseña como nivel de CPIC. */}
      {c.diplotype && (c.alleles.some((a) => a.evidence) || !c.reliability) && (
        <p>{c.reliability ? t("drugs.gene_level", { level: t(`reliability.${c.reliability}`) }) : t("drugs.gene_level_none")}</p>
      )}
      {/* Un alelo que CPIC no gradúa es neutral: manda el otro (decidido por el autor, 26-nov). */}
      {c.reliability && c.alleles.some((a) => a.evidence) && c.alleles.some((a) => !a.evidence) && (
        <p className="text-muted-foreground">
          {t("drugs.gene_level_neutral", {
            alleles: [...new Set(c.alleles.filter((a) => !a.evidence).map((a) => alleleLabel(a.name, t)))].join(", "),
          })}
        </p>
      )}
      <LoweredNotice from={c.source_level} to={c.reliability} />
      {c.notes.map((n) => (
        <p key={n} className="text-muted-foreground">
          {t(`call_note.${n}`)}
        </p>
      ))}
      {c.alternatives && c.alternatives.length > 0 && (
        <p className="text-muted-foreground">{t("drugs.alternatives", { list: c.alternatives.map((p) => phenotypeLabel(p, t)).join(", ") })}</p>
      )}
      {c.missing.length > 0 && (
        <p className="text-muted-foreground">
          {t("drugs.missing", { count: c.missing.length })}{" "}
          <span className="font-mono">
            {c.missing.slice(0, 12).join(", ")}
            {c.missing.length > 12 ? "…" : ""}
          </span>
        </p>
      )}
      {c.consultation && <p>{c.consultation}</p>}
      </div>
    </details>
  );
}

/// The whole analysis, base by base, for printing or saving as PDF.
/// The databases go in the order of the tabs (`good`: where each tab goes, see `rankOf`).
function DrugsPrint({ drugs, geneTabs, good }: { drugs: DrugsReport; geneTabs: { tab: GeneTab; base: string; label: string }[]; good: (tab: string) => number }) {
  const { t } = useTranslation();
  const recs = drugs.cpic.recommendations;
  // Each database with its tab, in the written order of the tabs.
  const sections: [string, React.ReactNode][] = [
      ["clinvar", printSection(
        tabTitle(t, "clinvar", t("drugs.tab_name.clinvar")),
        t("drugs.clinvar_intro"),
        RELIABILITY_LEVELS.map((r) => {
          const list = drugs.findings.filter((f) => f.reliability === r);
          return (
            <React.Fragment key={r}>
              {printSub(
                t(`reliability.${r}`),
                list.length,
                list.map((f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />),
              )}
            </React.Fragment>
          );
        }),
      )],
      ["clinpgx", printSection(
        tabTitle(t, "clinpgx", t("drugs.tab_name.clinpgx")),
        t("drugs.clinpgx_intro"),
        !drugs.clinpgx.installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          <PrintLevels levels={drugs.clinpgx.findings.map((f) => f.reliability)}>
            {(rel) => {
              const list = drugs.clinpgx.findings.filter((f) => levelKey(f.reliability) === rel);
              // Thousands of level 3 and 4 annotations: one line each, as Health does with
              // its unreliable results (a full card each made a PDF of 940 pages).
              return rel === "poor" && list.length > 0 ? (
                <>
                  <p className="print-keep-next text-xs text-muted-foreground">{t("print.poor_rows")}</p>
                  <PrintRows
                    all
                    headers={[t("print.col_gene"), t("print.col_variant"), t("print.col_genotype"), t("print.col_drugs"), t("drugs.evidence_col")]}
                    // Genes come as «UGT1A1;UGT1A10;…»: with spaces they can wrap.
                    // Drug names in lower case, as most come («Antiinflamatorios…» among «warfarina, …»);
                    // acronyms («TNF», «ACE») stay as they are.
                    rows={list.map((f) => [genesOf(f.gene).join(", "), f.variant, f.genotype || "—", f.drugs.map((d) => (/^\p{Lu}\p{Ll}/u.test(d) ? d[0].toLocaleLowerCase() + d.slice(1) : d)).join(", ") || "—", f.level])}
                  />
                </>
              ) : (
                list.map((f) => <ClinPgxCard key={f.id} f={f} />)
              );
            }}
          </PrintLevels>
        ),
      )],
      ["cpic", printSection(
        tabTitle(t, "cpic", t("drugs.tab_name.cpic")),
        t("drugs.cpic_intro"),
        !drugs.cpic_installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          <PrintLevels levels={recs.map((r) => r.reliability)}>{(rel) => <CpicList recs={recs} reliability={rel} calls={drugs.cpic.calls} />}</PrintLevels>
        ),
      )],
      ["dpwg", printSection(
        tabTitle(t, "dpwg", t("drugs.tab_name.dpwg")),
        t("drugs.dpwg_intro"),
        !drugs.dpwg.installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          <PrintLevels levels={drugs.dpwg.findings.map((f) => f.reliability)}>
            {(rel) =>
              drugs.dpwg.findings
                .filter((f) => levelKey(f.reliability) === rel)
                .map((f, i) => <DpwgCard key={`${f.guideline}-${i}`} f={f} />)
            }
          </PrintLevels>
        ),
      )],
      ["fda", <FdaPrint fda={drugs.fda} />],
      ["hla", <HlaPrint reads={drugs.from_reads} calls={drugs.cpic.calls} />],
      ...geneTabs.map(({ tab, label, base }): [string, React.ReactNode] => {
        const list = genesFor(tab, drugs.genes);
        // Not used by the analysis: not installed then (as Health says it).
        const used = drugs.bases_used.some((b) => family(b.id) === family(base));
        return [tab, (
          <React.Fragment key={tab}>
            {printSection(
              tabTitle(t, tab, label),
              t(`base_tab.${tab}`),
              !used ? (
                <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
              ) : list.length === 0 ? (
                <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
              ) : (
                list.map((g) => <GeneCard key={g.symbol} g={g} tab={tab} onFollow={() => {}} interpretations={new Map()} />)
              ),
            )}
          </React.Fragment>
        )];
      }),
  ];
  return (
    <div className="print-only space-y-4">
      {byReliable(sections, ([tab]) => good(tab)).map(([tab, node]) => (
        <React.Fragment key={tab}>{node}</React.Fragment>
      ))}
    </div>
  );
}

/** DPWG's relevance with its codes in words: «(NS)» not significant, «(S)» significant, and
 *  the clinical and the kinetic effect as two sentences. */
function dpwgRelevance(s: string, t: (k: string) => string): string {
  return s
    .replace(/\((N?S)\)/g, (_, c: string) => `(${t(c === "NS" ? "drugs.dpwg_ns" : "drugs.dpwg_s")})`)
    .replace(/\) (?=\p{Lu})/gu, "). ");
}

/** DPWG's own English wording of a row, as the user's download gives it, closed under the
 *  program's summary (decided by the author, 21-dic: the program's texts are summaries in its
 *  own words; the original is the guideline's). Only when it says something else. */
function DpwgOriginal({ f }: { f: DpwgFinding }) {
  const { t } = useTranslation();
  const en = f.en;
  if (!en) return null;
  const all: [string | null, string][] = [[null, en.recommendation], [null, en.description], ...(en.alt ? [en.alt] : [])];
  const texts = all.filter(([, x]) => x.trim() !== "" && x.trim() !== "-");
  const shown = [f.recommendation, f.description, f.alt?.[1] ?? ""];
  if (texts.length === 0 || texts.every(([, x]) => shown.includes(x))) return null;
  return (
    <details className="no-print rounded-md border p-2 text-xs">
      <summary className="cursor-pointer">{t("drugs.dpwg_original")}</summary>
      <div lang="en" className="mt-1 space-y-1">
        {texts.map(([head, x], i) => (
          <p key={i}>
            {head && <span className="font-medium">{capitalise(head)}: </span>}
            {tidy(x)}
          </p>
        ))}
      </div>
    </details>
  );
}

function DpwgCard({ f }: { f: DpwgFinding }) {
  const { t } = useTranslation();
  const reasons = useReadingReasons([f.gene]);
  return (
    <ResultCard
      // Long cards may continue on the next page of the PDF (decided by the author, as History).
      printLoose
      title={capitalise(f.drug)}
      genes={[f.gene]}
      lowered={{ from: f.source_level, to: f.reliability, reasons }}
      badges={
        <>
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="outline" tip={t(f.action ? "tip.dpwg_action" : "tip.dpwg_no_action")}>
            {f.action ? t("drugs.dpwg_action") : t("drugs.dpwg_no_action")}
          </Badge>
        </>
      }
      subtitle={t("drugs.dpwg_yours", { yours: f.phenotype ? `${phenotypeLabel(f.phenotype, t)} (${alleleLabel(f.yours, t)})` : f.yours })}
      // With no change, DPWG's text is often just «None»: say it in words, and keep its
      // text below only when it says more.
      headline={f.action ? tidy(f.recommendation) : t("drugs.dpwg_no_action_headline")}
      rows={[]}
      details={
        <>
          {!f.action && tidy(f.recommendation).length > 40 && <p className="text-xs">{tidy(f.recommendation)}</p>}
          {f.description && <p className="text-xs">{tidy(f.description)}</p>}
          {f.alt && (
            <p className="text-xs">
              <span className="font-medium">{capitalise(f.alt[0])}:</span> {tidy(f.alt[1])}
            </p>
          )}
          {f.evidence && (
            <p className="text-xs text-muted-foreground">
              <Tip text={t("tip.dpwg_evidence")}>
                <span className="font-medium">{t("drugs.dpwg_evidence")}:</span>
              </Tip>{" "}
              {f.evidence.replace(/\*/g, "")}
            </p>
          )}
          {f.relevance && (
            <p className="text-xs text-muted-foreground">
              <Tip text={t("tip.dpwg_relevance")}>
                <span className="font-medium">{t("drugs.dpwg_relevance")}:</span>
              </Tip>{" "}
              {dpwgRelevance(f.relevance, t)}
            </p>
          )}
          <DpwgOriginal f={f} />
          <Button variant="link" size="sm" className="no-print h-auto" onClick={() => void openUrl(f.url)}>
            <ExternalLink /> {t("drugs.dpwg_link")}
          </Button>
          <AlsoIn genes={[f.gene]} current="dpwg" />
        </>
      }
    />
  );
}

function ClinPgxCard({ f }: { f: ClinPgxFinding }) {
  const { t } = useTranslation();
  const star = f.variant.includes("*");
  // A star allele rests on the reading of the gene; a single position, only on imputation.
  const geneReasons = useReadingReasons(star ? genesOf(f.gene) : []);
  const reasons = star ? geneReasons : f.imputed ? [t("tip.deduced")] : [];
  return (
    <ResultCard
      printLoose
      title={f.drugs.map(capitalise).join(", ")}
      genes={genesOf(f.gene)}
      lowered={{ from: f.source_level, to: f.reliability, reasons }}
      badges={
        <>
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="outline" tip={t(`tip.clinpgx.${f.level}`, { defaultValue: "" })}>
            {t("drugs.level_tag", { level: f.level })}
          </Badge>
          {f.categories.map((c) => (
            <Badge key={c} variant="outline" tip={t(`tip.pgx_category.${c}`, { defaultValue: "" })}>
              {t(`pgx_category.${c}`, { defaultValue: c })}
            </Badge>
          ))}
          {f.imputed && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
          {f.population && <Badge variant="outline">{t(`pgx_population.${f.population}`, { defaultValue: f.population })}</Badge>}
        </>
      }
      subtitle={f.phenotypes.length > 0 ? f.phenotypes.join(" · ") : undefined}
      headline={f.texts[0]?.text ?? ""}
      rows={[
        {
          genotype: f.genotype,
          variant: star ? f.gene : f.variant,
          variantLabel: star ? t("drugs.gene_col") : undefined,
          scoreLabel: t("drugs.evidence_col"),
          score: f.level,
          scoreTip: t(`tip.clinpgx.${f.level}`, { defaultValue: "" }),
        },
      ]}
      details={
        <>
          {f.texts.slice(1).map((x) => (
            <p key={x.allele} className="text-xs">
              <span className="font-mono">{x.allele}</span>: {x.text}
            </p>
          ))}
          <p className="text-xs text-muted-foreground">{t(`clinpgx_level.${f.level}`, { defaultValue: "" })}</p>
          <Button variant="link" size="sm" className="no-print h-auto" onClick={() => void openUrl(f.url)}>
            <ExternalLink /> {t("drugs.clinpgx_link")}
          </Button>
          <AlsoIn genes={genesOf(f.gene)} current="clinpgx" />
        </>
      }
    />
  );
}

function RecommendationCard({ r, calls }: { r: DrugRecommendation; calls: GeneCall[] }) {
  const { t } = useTranslation();
  const readings = r.genes.map((g) => calls.find((c) => c.gene === g)).filter((c): c is GeneCall => !!c && !!c.diplotype);
  const reasons = useReadingReasons(r.genes);
  return (
    <ResultCard
      printLoose
      title={r.drug.charAt(0).toUpperCase() + r.drug.slice(1)}
      genes={r.genes}
      lowered={{ from: r.source_level, to: r.reliability, reasons }}
      badges={
        <>
          <ReliabilityBadge r={r.reliability} />
          {r.classification && r.classification !== "n/a" && (
            <Badge variant="outline" tip={t(`tip.cpic.${r.classification}`, { defaultValue: "" })}>
              {r.classification === "No Recommendation"
                ? t("drugs.no_rec_tag")
                : t("drugs.strength_tag", { strength: t(`strength.${r.classification}`, { defaultValue: r.classification }) })}
            </Badge>
          )}
          {r.population && r.population !== "general" && (
            <Badge variant="outline">{POPULATION[r.population.trim()] ? t(`population.${POPULATION[r.population.trim()]}`) : r.population}</Badge>
          )}
        </>
      }
      subtitle={Object.entries(r.applies_to)
        .map(([g, p]) => `${g}: ${phenotypeLabel(p, t)}`)
        .join(" · ")}
      headline={r.recommendation}
      rows={[]}
      details={
        <>
          {Object.entries(r.implications).map(([g, txt]) => (
            <p key={g} className="text-xs text-muted-foreground">
              <span className="font-mono">{g}</span>: {txt}
            </p>
          ))}
          {r.comments && <p className="text-xs text-muted-foreground">{r.comments}</p>}
          {readings.map((c) => (
            <GeneReading key={c.gene} c={c} />
          ))}
          {r.guideline_url && (
            <Button variant="link" size="sm" className="no-print h-auto" title={r.guideline ?? undefined} onClick={() => void openUrl(r.guideline_url!)}>
              <ExternalLink /> {t("drugs.guideline_link")}
            </Button>
          )}
          <AlsoIn genes={r.genes} current="cpic" />
        </>
      }
    />
  );
}
