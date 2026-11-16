import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import { api, isUiError, type DrugRecommendation, type DrugsReport, type GeneCall } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Empty, Fold, FollowBanner, Hl, SearchBox, SectionHeader, SectionIntro, useImputeProgress } from "@/components/Section";
import { BaseCard, family } from "@/pages/Bases";
import { FindingCard } from "@/pages/Health";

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

/// CPIC phenotype names, translated when known.
/// Allele names, with "Reference" (no change from the reference sequence) translated.
function alleleLabel(n: string | null, t: (k: string) => string): string {
  return (n ?? "").replace(/Reference/g, t("drugs.reference_allele"));
}

function phenotypeLabel(p: string | null, t: (k: string, o?: Record<string, unknown>) => string): string {
  if (!p) return "—";
  return t(`cpic_pheno.${p}`, { defaultValue: p });
}

export default function DrugsPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, drugs, setDrugs } = useApp();
  const [imputing, setImputing] = useImputeProgress();
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState("cpic");
  const [analysedLang, setAnalysedLang] = React.useState(lng);

  const build = opened?.summary.build;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  const needed = bases.filter((b) => b.source.id === clinvarId || b.source.id === "cpic");
  const ready = needed.every((b) => b.current || (b.source.id.startsWith("clinvar") && bases.some((x) => x.source.id.startsWith("clinvar") && x.current)));
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;

  React.useEffect(() => {
    if (drugs && analysedLang !== lng) setDrugs(null);
  }, [lng, analysedLang, drugs, setDrugs]);

  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    setDrugs(null);
    setBusy(true);
    setError(null);
    const imputed = mode === "imputed";
    if (imputed) setImputing({ done: 0, total: 22 });
    const lang = lng;
    api
      .analyseDrugs(lang, imputed)
      .then((d) => {
        setAnalysedLang(lang);
        setDrugs(d);
      })
      .catch((e) => {
        if (!(isUiError(e) && e.code === "cancelled")) setError(isUiError(e) ? t(`error.${e.code}`) : String(e));
      })
      .finally(() => {
        setBusy(false);
        setImputing(null);
      });
  };

  const q = query.trim().toLowerCase();
  const hasGene = (genes: string[]) => !followed || genes.includes(followed);
  const findings = (drugs?.findings ?? []).filter((f) => hasGene(f.genes) && (!q || f.genes.some((g) => g.toLowerCase().includes(q)) || f.conditions.some((c) => c.en.toLowerCase().includes(q))));
  const recs = (drugs?.cpic.recommendations ?? []).filter((r) => hasGene(r.genes) && (!q || r.drug.toLowerCase().includes(q) || r.genes.some((g) => g.toLowerCase().includes(q))));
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
      return genesFor(tab as GeneTab, drugs.genes).some((x) => x.symbol === g);
    };
    const tabs = [{ tab: "cpic", label: "CPIC" }, { tab: "clinvar", label: "ClinVar" }, ...GENE_TABS.map((x) => ({ tab: x.tab as string, label: x.label }))];
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [drugs, follow, suffix]);
  const optionalIds = ["thousand_genomes", "gnomad_exomes", `genes_${suffix}`, "imputation_panel"];
  const newBases = drugs ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && !drugs.bases_used.some((u) => u.id === b.source.id)) : [];

  const tabsTop: [string, string, number][] = [
    ["cpic", "CPIC", recs.length],
    ["dpwg", "DPWG", 0],
    ["clinpgx", "ClinPGx", 0],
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
          <FollowBanner gene={followed} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={setTopTab} className="no-print">
              <TabsList className="no-print">
                {tabsTop.map(([tab, label, n]) => (
                  <TabsTrigger key={tab} value={tab} className={followed && !n ? "opacity-50" : undefined}>
                    <Hl on={!!followed && n > 0}>{label}</Hl>
                    {followed && <Count n={n} />}
                  </TabsTrigger>
                ))}
              </TabsList>

              <TabsContent value="cpic" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("drugs.cpic_intro")}</p>
                {!drugs.cpic_installed ? (
                  <NeedBase id="cpic" />
                ) : (
                  <Tabs defaultValue="Strong">
                    <TabsList className="no-print">
                      {STRENGTHS.map((s) => {
                        const n = recs.filter((r) => r.classification === s).length;
                        return (
                          <TabsTrigger key={s} value={s}>
                            <Hl on={!!followed && n > 0}>{t(`strength.${s}`)}</Hl> <Count n={n} />
                          </TabsTrigger>
                        );
                      })}
                    </TabsList>
                    {STRENGTHS.map((s) => (
                      <TabsContent key={s} value={s} className="space-y-3">
                        <CpicList recs={recs} strength={s} calls={drugs.cpic.calls} />
                      </TabsContent>
                    ))}
                  </Tabs>
                )}
              </TabsContent>

              <TabsContent value="clinvar" className="space-y-3">
                <p className="text-sm text-muted-foreground">{t("drugs.clinvar_intro")}</p>
                <Tabs defaultValue="good">
                  <TabsList className="no-print">
                    {RELIABILITY.map((r) => {
                      const n = findings.filter((f) => f.reliability === r).length;
                      return (
                        <TabsTrigger key={r} value={r}>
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

              {(["dpwg", "clinpgx"] as const).map((tab) => (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t(`drugs.${tab}_intro`)}</p>
                  <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">{t("drugs.coming")}</p>
                </TabsContent>
              ))}

              {GENE_TABS.map(({ tab, base: baseId }) => {
                const base = bases.find((b) => b.source.id === baseId);
                const list = genesFor(tab, geneList);
                return (
                  <TabsContent key={tab} value={tab} className="space-y-3">
                    <p className="text-sm text-muted-foreground">{t(`base_tab.${tab}`)}</p>
                    {base && !base.current ? (
                      <NeedBase id={baseId} />
                    ) : (
                      <>
                        {list.length === 0 && <Empty />}
                        {list.map((g) => (
                          <GeneCard key={g.symbol} g={g} tab={tab} onFollow={(x) => follow(x)} interpretations={new Map()} />
                        ))}
                      </>
                    )}
                  </TabsContent>
                );
              })}
            </Tabs>
          </FollowContext.Provider>
          <DrugsPrint drugs={drugs} geneTabs={GENE_TABS} />

          <Fold title={t("drugs.coverage_title")}>
            <CardHeader>
              <CardDescription>{t("drugs.coverage", { total: formatNumber(drugs.drug_total, lng), found: formatNumber(drugs.findings.length, lng) })}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              {drugs.cpic_installed && <CpicCoverage calls={drugs.cpic.calls} recs={drugs.cpic.recommendations} />}
              <p>{t("drugs.chip_limits")}</p>
              {drugs.matched_by_rsid && <p className="text-muted-foreground">{t("health.by_rsid")}</p>}
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {drugs.bases_used.map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`base_name.${u.id}`)}</span> <span className="text-muted-foreground">({u.version})</span>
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
      <p className="text-sm">{t("analysis.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

/// Recommendations of one CPIC strength, most reliable readings first.
function CpicList({ recs, strength, calls }: { recs: DrugRecommendation[]; strength: string; calls: GeneCall[] }) {
  const { t } = useTranslation();
  const rank = { good: 0, fair: 1, poor: 2 } as const;
  const list = recs.filter((r) => r.classification === strength).sort((a, b) => rank[a.reliability] - rank[b.reliability]);
  return (
    <>
      <p className="text-sm text-muted-foreground">{t(`strength_intro.${strength}`)}</p>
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
                  {phenotypeLabel(c.phenotype, t)} ({alleleLabel(c.diplotype, t)}) · {t("drugs.positions", { read: c.positions_read, total: c.positions_total })}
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
        <span className="font-mono font-medium">{c.gene}</span> · {t("drugs.diplotype", { diplotype: alleleLabel(c.diplotype, t) })} · {phenotypeLabel(c.phenotype, t)}
        {c.activity_score ? ` · ${t("drugs.activity", { score: c.activity_score })}` : ""} · {t("drugs.positions", { read: c.positions_read, total: c.positions_total })}{" "}
        <span className="text-muted-foreground">({t("drugs.how_read")})</span>
      </summary>
      <div className="mt-1 space-y-1">
      <ul className="list-disc pl-5">
      {c.alleles.map((a, i) => (
          <li key={i}>
            <span className="font-mono">{alleleLabel(a.name, t)}</span>: {t(`allele_function.${a.function}`, { defaultValue: a.function })}
          </li>
        ))}
      </ul>
      {c.notes.map((n) => (
        <p key={n} className="text-muted-foreground">
          {t(`call_note.${n}`)}
        </p>
      ))}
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
          STRENGTHS.map((s) => (
            <React.Fragment key={s}>
              {sub(
                t(`strength.${s}`),
                recs.filter((r) => r.classification === s).length,
                <CpicList recs={recs} strength={s} calls={drugs.cpic.calls} />,
              )}
            </React.Fragment>
          ))
        ),
      )}
      {(["dpwg", "clinpgx"] as const).map((tab) => (
        <React.Fragment key={tab}>{section(tab === "dpwg" ? "DPWG" : "ClinPGx", t(`drugs.${tab}_intro`), <p className="text-sm text-muted-foreground">{t("drugs.coming")}</p>)}</React.Fragment>
      ))}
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

function RecommendationCard({ r, calls }: { r: DrugRecommendation; calls: GeneCall[] }) {
  const { t } = useTranslation();
  const readings = r.genes.map((g) => calls.find((c) => c.gene === g)).filter((c): c is GeneCall => !!c && !!c.diplotype);
  return (
    <ResultCard
      title={r.drug.charAt(0).toUpperCase() + r.drug.slice(1)}
      genes={r.genes}
      badges={
        <>
          <ReliabilityBadge r={r.reliability} />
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
