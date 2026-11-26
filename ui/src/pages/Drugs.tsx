import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import { type ClinPgxFinding, type DpwgFinding, type DrugRecommendation, type DrugsReport, type GeneCall } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { AlsoIn, FollowContext, LoweredNotice, ReliabilityBadge, ResultCard, levelKey, levelTabs } from "@/components/ResultCard";
import { GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Empty, Fold, FollowBanner, Hl, SearchBox, SectionHeader, SectionIntro, PagedList, usePrinting, firstLevel } from "@/components/Section";
import { BaseCard, family } from "@/pages/Bases";
import { PrintRows } from "@/components/PrintRows";
import { FindingCard } from "@/pages/Health";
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
const RELIABILITY = ["good", "fair", "poor"] as const;

/// Some annotations name two genes: "IFNL3;IFNL4".
function genesOf(g: string): string[] {
  return g.split(";").map((x) => x.trim()).filter(Boolean);
}

/// Guideline texts come from HTML lists and paragraphs: no leading dashes, and a space
/// after each full stop.
function tidy(s: string): string {
  return s
    .replace(/(^|[.:])\s*-\s+/g, "$1 ")
    .replace(/\.(?=[A-ZÁÉÍÓÚÑ¿¡])/g, ". ")
    .trim();
}

/// Allele names, with "Reference" (no change from the reference sequence) translated.
function alleleLabel(n: string | null, t: (k: string) => string): string {
  return (n ?? "").split("Reference").join(t("drugs.reference_allele"));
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

export default function DrugsPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, drugs, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.drugs;
  const printing = usePrinting();
  const imputing = running.drugs === "imputed" ? imputingAll : null;
  const err = analysisErrors.drugs;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState("cpic");

  const build = opened?.summary.build;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  const needed = bases.filter((b) => b.source.id === clinvarId || b.source.id === "cpic");
  const ready = needed.every((b) => b.current || (b.source.id.startsWith("clinvar") && bases.some((x) => x.source.id.startsWith("clinvar") && x.current)));
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;

  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("drugs", mode);
  };

  const q = query.trim().toLowerCase();
  const hasGene = (genes: string[]) => !followed || genes.includes(followed);
  const findings = (drugs?.findings ?? []).filter((f) => hasGene(f.genes) && (!q || f.genes.some((g) => g.toLowerCase().includes(q)) || f.conditions.some((c) => c.en.toLowerCase().includes(q))));
  const recs = (drugs?.cpic.recommendations ?? []).filter((r) => hasGene(r.genes) && (!q || r.drug.toLowerCase().includes(q) || r.genes.some((g) => g.toLowerCase().includes(q))));
  const dpwg = (drugs?.dpwg.findings ?? []).filter((f) => hasGene([f.gene]) && (!q || f.gene.toLowerCase().includes(q) || f.drug.toLowerCase().includes(q)));
  const fda = fdaFilter(drugs?.fda, followed, q);
  const hla = hlaFilter(drugs?.from_reads, followed, q);
  const pgx = (drugs?.clinpgx.findings ?? []).filter(
    (f) => hasGene(genesOf(f.gene)) && (!q || f.gene.toLowerCase().includes(q) || f.drugs.some((d) => d.toLowerCase().includes(q)) || f.phenotypes.some((p) => p.toLowerCase().includes(q))),
  );
  const geneList = (drugs?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)));
  const GENE_TABS: { tab: GeneTab; base: string; label: string }[] = [
    { tab: "thousand_genomes", base: "thousand_genomes", label: "1000 Genomes" },
    { tab: "gnomad", base: "gnomad_exomes", label: "gnomAD" },
    { tab: "genes", base: `genes_${suffix}`, label: "RefSeq" },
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
    const tabs = [{ tab: "cpic", label: "CPIC" }, { tab: "dpwg", label: "DPWG" }, { tab: "fda", label: "FDA" }, { tab: "hla", label: "HLA" }, { tab: "clinpgx", label: "ClinPGx" }, { tab: "clinvar", label: "ClinVar" }, ...GENE_TABS.map((x) => ({ tab: x.tab as string, label: x.label }))];
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [drugs, follow, suffix]);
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

  const tabsTop: [string, string, number][] = [
    ["cpic", "CPIC", recs.length],
    ["dpwg", "DPWG", dpwg.length],
    ["fda", "FDA", fda.length],
    ["hla", "HLA", hla.length],
    ["clinpgx", "ClinPGx", pgx.length],
    ["clinvar", "ClinVar", findings.length],
    ...GENE_TABS.map((g) => [g.tab, g.label, genesFor(g.tab, geneList).length] as [string, string, number]),
  ];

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
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("drugs.search")} />
          {drugs.listing === "variants_only" && <p className="rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">{t("drugs.listing_variants_only")}</p>}
          {(drugs.listing === "whole_genome" || drugs.listing === "reference_blocks") && <p className="text-sm text-muted-foreground">{t("drugs.listing_absent_reference")}</p>}
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {tabsTop.map(([tab, label, n]) => (
                  <TabsTrigger key={tab} value={tab} tip={t(`tip.tab.${tab === "clinvar" ? "drugs_clinvar" : tab}`)} className={followed && !n ? "opacity-50" : undefined}>
                    <Hl on={!!followed && n > 0}>{label}</Hl>
                    {followed && <Count n={n} />}
                  </TabsTrigger>
                ))}
              </TabsList>

              <TabsContent value="cpic" className="space-y-3">
                {!drugs.cpic_installed ? (
                  <NeedBase id="cpic" />
                ) : (
                  <Tabs defaultValue={firstLevel((rel) => recs.filter((r) => r.reliability === rel).length)}>
                    <TabsList className="no-print">
                      {(levelTabs(recs.map((r) => r.reliability)).length ? levelTabs(recs.map((r) => r.reliability)) : RELIABILITY).map((rel) => {
                        const n = recs.filter((r) => levelKey(r.reliability) === rel).length;
                        return (
                          <TabsTrigger key={rel} value={rel} tip={t(rel === "none" ? "tip.rel.cpic.none" : `tip.level_tab.${rel}`)}>
                            <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                          </TabsTrigger>
                        );
                      })}
                    </TabsList>
                    {(levelTabs(recs.map((r) => r.reliability)).length ? levelTabs(recs.map((r) => r.reliability)) : RELIABILITY).map((rel) => (
                      <TabsContent key={rel} value={rel} className="space-y-3">
                        <CpicList recs={recs} reliability={rel} calls={drugs.cpic.calls} />
                      </TabsContent>
                    ))}
                  </Tabs>
                )}
              </TabsContent>

              <TabsContent value="clinvar" className="space-y-3">
                <Tabs defaultValue={firstLevel((r) => findings.filter((f) => f.reliability === r).length)}>
                  <TabsList className="no-print">
                    {RELIABILITY.map((r) => {
                      const n = findings.filter((f) => f.reliability === r).length;
                      return (
                        <TabsTrigger key={r} value={r} tip={t(`tip.level_tab.${r}`)}>
                          <Hl on={!!followed && n > 0}>{t(`reliability.${r}`)}</Hl> <Count n={n} />
                        </TabsTrigger>
                      );
                    })}
                  </TabsList>
                  {RELIABILITY.map((r) => (
                    <TabsContent key={r} value={r} className="space-y-3">
                      {findings.filter((f) => f.reliability === r).length === 0 && <Empty />}
                      {findings
                        .filter((f) => f.reliability === r)
                        .map((f) => (
                          <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
                        ))}
                    </TabsContent>
                  ))}
                </Tabs>
              </TabsContent>

              <TabsContent value="dpwg" className="space-y-3">
                {!drugs.dpwg.installed ? (
                  <NeedBase id="dpwg" />
                ) : (
                  <Tabs defaultValue={firstLevel((rel) => dpwg.filter((f) => f.reliability === rel).length)}>
                    <TabsList className="no-print">
                      {(levelTabs(dpwg.map((f) => f.reliability)).length ? levelTabs(dpwg.map((f) => f.reliability)) : RELIABILITY).map((rel) => {
                        const n = dpwg.filter((f) => levelKey(f.reliability) === rel).length;
                        return (
                          <TabsTrigger key={rel} value={rel} tip={t(rel === "none" ? "tip.rel.dpwg.none" : `tip.level_tab.${rel}`)}>
                            <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                          </TabsTrigger>
                        );
                      })}
                    </TabsList>
                    {(levelTabs(dpwg.map((f) => f.reliability)).length ? levelTabs(dpwg.map((f) => f.reliability)) : RELIABILITY).map((rel) => (
                      <TabsContent key={rel} value={rel} className="space-y-3">
                        <PagedList items={dpwg.filter((f) => levelKey(f.reliability) === rel)} render={(f) => <DpwgCard key={`${f.guideline}-${f.label}-${f.recommendation.slice(0, 20)}`} f={f} />} />
                      </TabsContent>
                    ))}
                  </Tabs>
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
                  <Tabs defaultValue={firstLevel((rel) => pgx.filter((f) => f.reliability === rel).length)}>
                    <TabsList className="no-print">
                      {(levelTabs(pgx.map((f) => f.reliability)).length ? levelTabs(pgx.map((f) => f.reliability)) : RELIABILITY).map((rel) => {
                        const n = pgx.filter((f) => levelKey(f.reliability) === rel).length;
                        return (
                          <TabsTrigger key={rel} value={rel} tip={t(`tip.rel.clinpgx.${rel}`)}>
                            <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                          </TabsTrigger>
                        );
                      })}
                    </TabsList>
                    {(levelTabs(pgx.map((f) => f.reliability)).length ? levelTabs(pgx.map((f) => f.reliability)) : RELIABILITY).map((rel) => (
                      <TabsContent key={rel} value={rel} className="space-y-3">
                        <PagedList items={pgx.filter((f) => levelKey(f.reliability) === rel)} render={(f) => <ClinPgxCard key={f.id} f={f} />} />
                      </TabsContent>
                    ))}
                  </Tabs>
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
          {printing && <DrugsPrint drugs={drugs} geneTabs={GENE_TABS} />}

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
                <p key={u.id}>
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_drugs.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              <Button variant="link" size="sm" className="no-print h-auto" onClick={() => setPage("bases")}>
                {t("nav.bases")}
              </Button>
            </CardContent>
          </Fold>
        </>
      )}
    </div>
  );
}

function NeedBase({ id }: { id: string }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === id);
  return (
    <>
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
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
      <ul className="list-disc pl-5">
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
function DrugsPrint({ drugs, geneTabs }: { drugs: DrugsReport; geneTabs: { tab: GeneTab; base: string; label: string }[] }) {
  const { t } = useTranslation();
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
  const recs = drugs.cpic.recommendations;
  return (
    <div className="print-only space-y-4">
      {section(
        "CPIC",
        t("drugs.cpic_intro"),
        !drugs.cpic_installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          (levelTabs(recs.map((r) => r.reliability)).length ? levelTabs(recs.map((r) => r.reliability)) : RELIABILITY).map((rel) => (
            <React.Fragment key={rel}>
              {sub(
                t(`reliability.${rel}`),
                recs.filter((r) => levelKey(r.reliability) === rel).length,
                <CpicList recs={recs} reliability={rel} calls={drugs.cpic.calls} />,
              )}
            </React.Fragment>
          ))
        ),
      )}
      {section(
        "DPWG",
        t("drugs.dpwg_intro"),
        !drugs.dpwg.installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          (levelTabs(drugs.dpwg.findings.map((f) => f.reliability)).length ? levelTabs(drugs.dpwg.findings.map((f) => f.reliability)) : RELIABILITY).map((rel) => {
            const list = drugs.dpwg.findings.filter((f) => levelKey(f.reliability) === rel);
            return (
              <React.Fragment key={rel}>
                {sub(
                  t(`reliability.${rel}`),
                  list.length,
                  list.map((f, i) => <DpwgCard key={`${f.guideline}-${i}`} f={f} />),
                )}
              </React.Fragment>
            );
          })
        ),
      )}
      <FdaPrint fda={drugs.fda} />
      <HlaPrint reads={drugs.from_reads} calls={drugs.cpic.calls} />
      {section(
        "ClinPGx",
        t("drugs.clinpgx_intro"),
        !drugs.clinpgx.installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          (levelTabs(drugs.clinpgx.findings.map((f) => f.reliability)).length ? levelTabs(drugs.clinpgx.findings.map((f) => f.reliability)) : RELIABILITY).map((rel) => {
            const list = drugs.clinpgx.findings.filter((f) => levelKey(f.reliability) === rel);
            return (
              <React.Fragment key={rel}>
                {sub(
                  t(`reliability.${rel}`),
                  list.length,
                  // Thousands of level 3 and 4 annotations: one line each, as Health does with
                  // its unreliable results (a full card each made a PDF of 940 pages).
                  rel === "poor" && list.length > 0 ? (
                    <>
                      <p className="print-keep-next text-xs text-muted-foreground">{t("print.poor_rows")}</p>
                      <PrintRows
                        all
                        headers={[t("print.col_gene"), t("print.col_variant"), t("print.col_genotype"), t("print.col_drugs"), t("drugs.evidence_col")]}
                        // Genes come as «UGT1A1;UGT1A10;…»: with spaces they can wrap.
                        rows={list.map((f) => [genesOf(f.gene).join(", "), f.variant, f.genotype || "—", f.drugs.join(", ") || "—", f.level])}
                      />
                    </>
                  ) : (
                    list.map((f) => <ClinPgxCard key={f.id} f={f} />)
                  ),
                )}
              </React.Fragment>
            );
          })
        ),
      )}
      {section(
        "ClinVar",
        t("drugs.clinvar_intro"),
        RELIABILITY.map((r) => {
          const list = drugs.findings.filter((f) => f.reliability === r);
          return (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                list.length,
                list.map((f) => <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />),
              )}
            </React.Fragment>
          );
        }),
      )}
      {geneTabs.map(({ tab, label }) => {
        const list = genesFor(tab, drugs.genes);
        return (
          <React.Fragment key={tab}>
            {section(
              label,
              t(`base_tab.${tab}`),
              list.length === 0 ? (
                <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
              ) : (
                list.map((g) => <GeneCard key={g.symbol} g={g} tab={tab} onFollow={() => {}} interpretations={new Map()} />)
              ),
            )}
          </React.Fragment>
        );
      })}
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

function DpwgCard({ f }: { f: DpwgFinding }) {
  const { t } = useTranslation();
  const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  return (
    <ResultCard
      title={cap(f.drug)}
      genes={[f.gene]}
      lowered={{ from: f.source_level, to: f.reliability }}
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
              <span className="font-medium">{cap(f.alt[0])}:</span> {tidy(f.alt[1])}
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
  const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  const star = f.variant.includes("*");
  return (
    <ResultCard
      title={f.drugs.map(cap).join(", ")}
      genes={genesOf(f.gene)}
      lowered={{ from: f.source_level, to: f.reliability }}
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
  return (
    <ResultCard
      title={r.drug.charAt(0).toUpperCase() + r.drug.slice(1)}
      genes={r.genes}
      lowered={{ from: r.source_level, to: r.reliability }}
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
