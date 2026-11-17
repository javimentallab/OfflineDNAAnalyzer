import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { GwasFinding, PigmentPrediction, Reliability, TraitResult, TraitsReport } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Empty, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { BaseCard, family } from "@/pages/Bases";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";

const RELIABILITY = ["good", "fair", "poor"] as const;

/// Colours of the categories in the probability bars.
const COLOURS: Record<string, string> = {
  blue: "#3b82f6",
  intermediate: "#7c9a5b",
  brown: "#7a4a24",
  blond: "#e2bf5a",
  red: "#c2410c",
  black: "#1f2937",
};

/// The databases of this section, in tab order. The first three are tables of the program.
const MODEL_TABS = ["irisplex", "hair_model", "traits_table", "gwas_catalog"] as const;
type ModelTab = (typeof MODEL_TABS)[number];

function genesOfPrediction(p: PigmentPrediction): string[] {
  return [...new Set(p.snps.filter((s) => s.genotype).map((s) => s.gene))];
}

/// p-values, given as −log10(p), written 3 × 10⁻⁸.
function formatP(mlog: number, lng: string): string {
  if (mlog <= 3) return formatNumber(10 ** -mlog, lng);
  const e = Math.floor(-mlog);
  const m = Math.min(9.9, 10 ** (-mlog - e));
  const sup = String(e).replace(/-/g, "⁻").replace(/\d/g, (d) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[Number(d)]);
  return `${new Intl.NumberFormat(lng, { maximumFractionDigits: 1 }).format(m)} × 10${sup}`;
}

function effectLabel(s: { effect: number | null; beta: boolean }, lng: string, t: TFunction): string {
  if (s.effect === null) return "";
  const n = new Intl.NumberFormat(lng, { maximumFractionDigits: 3, signDisplay: s.beta ? "always" : "auto" }).format(s.effect);
  return s.beta ? t("traits.gwas.beta", { value: n }) : t("traits.gwas.or", { value: n });
}

export default function TraitsPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, traits, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.traits;
  const printing = usePrinting();
  const imputing = running.traits === "imputed" ? imputingAll : null;
  const err = analysisErrors.traits;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<string>("irisplex");

  const build = opened?.summary.build;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || busy) return;
    run("traits", mode);
  };

  const q = query.trim().toLowerCase();
  const hasGene = (genes: string[]) => !followed || genes.includes(followed);
  const matches = (texts: string[]) => !q || texts.some((x) => x.toLowerCase().includes(q));
  const eye = traits?.eye && hasGene(genesOfPrediction(traits.eye)) && matches([t("traits.eye.title"), ...genesOfPrediction(traits.eye)]) ? traits.eye : null;
  const hair = traits?.hair && hasGene(genesOfPrediction(traits.hair)) && matches([t("traits.hair.title"), ...genesOfPrediction(traits.hair)]) ? traits.hair : null;
  const table = (traits?.traits ?? []).filter((x) => hasGene([x.gene]) && matches([x.gene, `rs${x.rsid}`, t(`traits.trait.${x.id}.name`)]));
  const gwas = (traits?.gwas.findings ?? []).filter((f) => hasGene(f.genes) && matches([f.name, `rs${f.rsid}`, ...f.genes]));
  const geneList = (traits?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && matches([g.symbol]));
  const GENE_TABS: { tab: GeneTab; base: string; label: string }[] = [
    { tab: "thousand_genomes", base: "thousand_genomes", label: "1000 Genomes" },
    { tab: "genes", base: `genes_${suffix}`, label: "RefSeq" },
  ];
  const count = (tab: ModelTab, rel?: Reliability): number => {
    const ok = (r: Reliability) => !rel || r === rel;
    if (tab === "irisplex") return eye && ok(eye.reliability) ? 1 : 0;
    if (tab === "hair_model") return hair && ok(hair.reliability) ? 1 : 0;
    if (tab === "traits_table") return table.filter((x) => ok(x.reliability)).length;
    return gwas.filter((f) => ok(f.reliability)).length;
  };

  const follow = React.useCallback((g: string, tab?: string) => {
    setFollowed(g);
    if (tab) setTopTab(tab);
  }, []);
  const followApi = React.useMemo(() => {
    const has = (g: string, tab: string): boolean => {
      if (!traits) return false;
      if (tab === "irisplex") return !!traits.eye && genesOfPrediction(traits.eye).includes(g);
      if (tab === "hair_model") return !!traits.hair && genesOfPrediction(traits.hair).includes(g);
      if (tab === "traits_table") return traits.traits.some((x) => x.gene === g);
      if (tab === "gwas_catalog") return traits.gwas.findings.some((f) => f.genes.includes(g));
      return genesFor(tab as GeneTab, traits.genes).some((x) => x.symbol === g);
    };
    const tabs = [...MODEL_TABS.map((x) => ({ tab: x as string, label: t(`traits.tab.${x}`) })), ...GENE_TABS.map((x) => ({ tab: x.tab as string, label: x.label }))];
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [traits, follow, suffix, lng]);
  // Bases that would change this analysis if installed now (the chain only for the file's build).
  const optionalIds = ["gwas_catalog", "thousand_genomes", `genes_${suffix}`, build === "GRCh36" ? "liftover_grch36" : "liftover_grch38"];
  if (traits && traits.imputed_positions > 0) optionalIds.push("imputation_panel");
  const newBases = traits ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && !traits.bases_used.some((u) => u.id === b.source.id)) : [];

  const tabsTop: [string, string, number][] = [
    ...MODEL_TABS.map((x) => [x, t(`traits.tab.${x}`), count(x)] as [string, string, number]),
    ...GENE_TABS.map((g) => [g.tab, g.label, genesFor(g.tab, geneList).length] as [string, string, number]),
  ];

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.traits")}
        subtitle={t("traits.subtitle")}
        canAnalyse={!!opened}
        busy={busy}
        hasResults={!!traits}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!traits} newBases={newBases} ready={true} needed={[]} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {traits && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("traits.search")} />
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
              {MODEL_TABS.map((tab) => (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  <p className="text-sm text-muted-foreground">{t(`traits.intro.${tab}`)}</p>
                  {tab === "gwas_catalog" && !traits.gwas.installed ? (
                    <NeedBase id="gwas_catalog" />
                  ) : (
                    <Tabs defaultValue="good">
                      <TabsList className="no-print">
                        {RELIABILITY.map((rel) => {
                          const n = count(tab, rel);
                          return (
                            <TabsTrigger key={rel} value={rel}>
                              <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                            </TabsTrigger>
                          );
                        })}
                      </TabsList>
                      {RELIABILITY.map((rel) => (
                        <TabsContent key={rel} value={rel} className="space-y-3">
                          <p className="text-sm text-muted-foreground">{t(`traits.rel.${tab}.${rel}`)}</p>
                          <TabResults tab={tab} rel={rel} eye={eye} hair={hair} table={table} gwas={gwas} sex={traits.sex} />
                        </TabsContent>
                      ))}
                    </Tabs>
                  )}
                </TabsContent>
              ))}
              {GENE_TABS.map(({ tab, base: baseId }) => {
                const base = bases.find((b) => b.source.id === baseId);
                const list = genesFor(tab, geneList);
                return (
                  <TabsContent key={tab} value={tab} className="space-y-3">
                    <p className="text-sm text-muted-foreground">{t(`traits.intro.${tab}`)}</p>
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
          {printing && <TraitsPrint traits={traits} geneTabs={GENE_TABS} />}

          <Fold title={t("traits.coverage_title")}>
            <CardHeader>
              <CardDescription>{t("traits.coverage_intro")}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              <Coverage traits={traits} />
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {traits.bases_used.map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`traits.base.${u.id}`, { defaultValue: t(`base_name.${u.id}`) })}</span>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`traits.role.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              {!traits.gwas.installed && <p className="text-muted-foreground">{t("traits.gwas_missing")}</p>}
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

function TabResults({
  tab,
  rel,
  eye,
  hair,
  table,
  gwas,
  sex,
}: {
  tab: ModelTab;
  rel: Reliability;
  eye: PigmentPrediction | null;
  hair: PigmentPrediction | null;
  table: TraitResult[];
  gwas: GwasFinding[];
  sex: string;
}) {
  if (tab === "irisplex") return eye && eye.reliability === rel ? <PigmentCard p={eye} /> : <Empty />;
  if (tab === "hair_model") return hair && hair.reliability === rel ? <PigmentCard p={hair} /> : <Empty />;
  if (tab === "traits_table") {
    const list = table.filter((x) => x.reliability === rel);
    return list.length === 0 ? <Empty /> : <>{list.map((x) => <TraitCard key={x.id} x={x} sex={sex} />)}</>;
  }
  return <PagedList items={gwas.filter((f) => f.reliability === rel)} render={(f) => <GwasCard key={`${f.rsid}-${f.group}-${f.allele}`} f={f} />} />;
}

/// Probability of each category, as horizontal bars.
function ProbBars({ p }: { p: PigmentPrediction }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = React.useCallback((c: string) => t(`traits.cat.${p.model}.${c}`), [t, p.model]);
  const build = React.useCallback(
    (c: ChartTheme) => ({
      grid: { left: 128, right: 56, top: 2, bottom: 2 },
      tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
      xAxis: { type: "value", min: 0, max: 1, show: false },
      yAxis: [
        {
          type: "category",
          inverse: true,
          data: p.probabilities.map(([k]) => k),
          axisLabel: {
            formatter: (k: string) => (k === p.predicted ? `{b|${name(k)}}` : name(k)),
            color: c.text,
            fontSize: 12,
            rich: { b: { fontWeight: 600, color: c.text, fontSize: 12 } },
          },
          axisLine: { show: false },
          axisTick: { show: false },
        },
        // The percentages, as a column on the right.
        {
          type: "category",
          inverse: true,
          position: "right",
          data: p.probabilities.map(([, x]) => formatPercent(x, lng)),
          axisLabel: { color: c.text, fontSize: 12, align: "right", margin: 52 },
          axisLine: { show: false },
          axisTick: { show: false },
        },
      ],
      series: [
        {
          type: "bar",
          barWidth: 12,
          showBackground: true,
          backgroundStyle: { color: c.track, borderRadius: 4 },
          itemStyle: { borderRadius: 4 },
          data: p.probabilities.map(([k, x]) => ({ value: Math.max(0.005, x), itemStyle: { color: COLOURS[k] ?? "#888" } })),
          tooltip: {
            formatter: (x: { dataIndex: number }) => {
              const [k, v] = p.probabilities[x.dataIndex];
              return tooltipHtml(name(k), [[t("chart.probability"), formatPercent(v, lng)]]);
            },
          },
        },
      ],
    }),
    [p, lng, name, t],
  );
  const label = p.probabilities.map(([c, x]) => `${name(c)} ${formatPercent(x, lng)}`).join(", ");
  return <EChart build={build} height={p.probabilities.length * 22 + 4} label={label} />;
}

function PigmentCard({ p }: { p: PigmentPrediction }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const tab = p.model === "eye" ? "irisplex" : "hair_model";
  const genes = genesOfPrediction(p);
  const deduced = p.snps.some((s) => s.imputed);
  return (
    <ResultCard
      title={t(`traits.${p.model}.title`)}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="outline">{t("traits.category.pigmentation")}</Badge>
          <Badge variant="outline">{t("traits.auc_tag", { auc: formatNumber(p.auc, lng) })}</Badge>
          {deduced && <Badge variant="outline">{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={t("traits.predicted", { category: t(`traits.cat.${p.model}.${p.predicted}`), pct: formatPercent(p.probability, lng) })}
      headline={t(`traits.${p.model}.headline.${p.predicted}`)}
      rows={[]}
      details={
        <>
          <ProbBars p={p} />
          {p.reasons.length > 0 && (
            <ul className="list-disc pl-5 text-xs text-muted-foreground">
              {p.reasons.map((r) => (
                <li key={r}>{t(`traits.reason.${r}`, { read: p.common_read, total: p.common_total })}</li>
              ))}
            </ul>
          )}
          <SnpTable p={p} />
          <p className="text-xs text-muted-foreground">{t(`traits.${p.model}.model`)}</p>
          <p className="text-xs text-muted-foreground">{t("traits.european_models")}</p>
          <AlsoIn genes={genes} current={tab} />
        </>
      }
    />
  );
}

/// How each SNP of a model was read; open when printing.
function SnpTable({ p }: { p: PigmentPrediction }) {
  const { t, i18n } = useTranslation();
  const ref = React.useRef<HTMLDetailsElement>(null);
  React.useEffect(() => {
    const open = () => ref.current?.setAttribute("open", "");
    window.addEventListener("beforeprint", open);
    return () => window.removeEventListener("beforeprint", open);
  }, []);
  return (
    <details ref={ref} className="rounded-md border p-2 text-xs">
      <summary className="cursor-pointer">{t("traits.snps_used", { read: p.snps.filter((s) => s.genotype).length, total: p.snps.length })}</summary>
      <table className="mt-1 w-full">
        <thead>
          <tr className="text-left text-muted-foreground">
            <th className="py-1 pr-3 font-normal">{t("health.variant")}</th>
            <th className="py-1 pr-3 font-normal">{t("health.your_genotype")}</th>
            <th className="py-1 pr-3 font-normal">{t("traits.counted")}</th>
          </tr>
        </thead>
        <tbody>
          {p.snps.map((s) => (
            <tr key={s.rsid} className="border-t">
              <td className="py-1 pr-3 font-mono">
                rs{s.rsid} · {s.gene}
                {s.group ? ` (MC1R ${s.group})` : ""}
              </td>
              <td className="py-1 pr-3 font-mono">
                {s.genotype ?? "—"}
                {s.imputed ? ` · ${t("health.deduced").toLowerCase()}` : ""}
                {s.assumed_reference ? ` · ${t("traits.assumed_reference")}` : ""}
              </td>
              <td className="py-1 pr-3">
                {s.copies !== null
                  ? t("traits.copies_of", { count: s.copies, allele: s.counted })
                  : t("traits.expected", { value: new Intl.NumberFormat(i18n.language, { maximumFractionDigits: 2 }).format(s.expected ?? 0), allele: s.counted })}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </details>
  );
}

function References({ refs }: { refs: { pmid: number | null; cite: string }[] }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-0.5 text-xs">
      <span className="font-medium">{t("traits.sources")}:</span>
      <ul className="list-disc pl-5">
        {refs.map((r) => (
          <li key={r.cite}>
            {r.cite}
            {r.pmid && (
              <Button variant="link" size="sm" className="no-print ml-1 h-auto p-0" onClick={() => void openUrl(`https://pubmed.ncbi.nlm.nih.gov/${r.pmid}/`)}>
                <ExternalLink /> PubMed {r.pmid}
              </Button>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}

function TraitCard({ x, sex }: { x: TraitResult; sex: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const size =
    x.size_kind === "none" ? "—" : t(`traits.size.${x.size_kind}`, { value: new Intl.NumberFormat(lng, { maximumFractionDigits: 2 }).format(x.size) });
  return (
    <ResultCard
      title={t(`traits.trait.${x.id}.name`).replace(` (${x.gene})`, "")}
      genes={[x.gene]}
      badges={
        <>
          <ReliabilityBadge r={x.reliability} />
          <Badge variant="outline">{t(`traits.category.${x.category}`)}</Badge>
          {x.imputed && <Badge variant="outline">{t("health.deduced")}</Badge>}
        </>
      }
      headline={t(`traits.trait.${x.id}.c${Math.min(2, x.copies)}`)}
      rows={[
        {
          genotype: x.genotype,
          zygosity: t("traits.copies_of", { count: x.copies, allele: x.effect }),
          variant: `rs${x.rsid} · ${x.reference}>${x.alt}`,
          scoreLabel: t("traits.effect_col"),
          score: size,
        },
      ]}
      details={
        <>
          <p className="text-xs">{t(`traits.trait.${x.id}.about`)}</p>
          {x.where_common && <p className="text-xs text-muted-foreground">{t(`traits.where.${x.where_common}`)}</p>}
          {x.male_only && sex !== "Male" && <p className="text-xs text-muted-foreground">{t("traits.male_only")}</p>}
          {x.assumed_reference && <p className="text-xs text-muted-foreground">{t("traits.assumed_reference_note")}</p>}
          <p className="text-xs text-muted-foreground">{t(`traits.level_note.${x.level}`)}</p>
          <References refs={x.refs} />
          <AlsoIn genes={[x.gene]} current="traits_table" />
        </>
      }
    />
  );
}

function GwasCard({ f }: { f: GwasFinding }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={f.name}
      genes={f.genes}
      badges={
        <>
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="outline">{t(`traits.category.${f.category}`)}</Badge>
          {f.imputed && <Badge variant="outline">{t("health.deduced")}</Badge>}
          {f.name_origin !== "official" && (
            <span className="text-xs text-muted-foreground">({f.name_origin === "automatic" ? t("condition.automatic") : t("condition.english")})</span>
          )}
        </>
      }
      headline={t("traits.gwas.headline", { count: f.copies, allele: f.allele, studies: f.studies.length })}
      rows={[
        {
          genotype: f.genotype,
          zygosity: t("traits.copies_of", { count: f.copies, allele: f.allele }),
          variant: `rs${f.rsid} · ${f.allele}`,
          scoreLabel: t("traits.gwas.p_col"),
          score: formatP(f.best_mlog, lng),
        },
      ]}
      details={
        <>
          <ul className="space-y-1 text-xs">
            {f.studies.map((s) => (
              <li key={`${s.pubmed}-${s.accession}`}>
                <span className="font-medium">
                  {s.author}
                  {s.year ? ` (${s.year})` : ""}
                </span>
                {s.allele && ` · ${t("traits.gwas.allele", { allele: s.allele, count: s.copies ?? 0 })}`}
                {" · "}
                {t("traits.gwas.p", { p: formatP(s.mlog, lng) })}
                {s.effect !== null && ` · ${effectLabel(s, lng, t)}`}
                {s.n ? ` · ${t("traits.gwas.n", { n: formatNumber(s.n, lng) })}` : ""}
                {s.ancestry.length > 0 && ` · ${s.ancestry.map((a) => t(`pop.${a}`)).join(", ")}`}
                {s.raf !== null && ` · ${t("traits.gwas.raf", { pct: formatPercent(s.raf, lng) })}`}
                {s.pubmed && (
                  <Button variant="link" size="sm" className="no-print ml-1 h-auto p-0" onClick={() => void openUrl(`https://pubmed.ncbi.nlm.nih.gov/${s.pubmed}/`)}>
                    <ExternalLink /> PubMed
                  </Button>
                )}
              </li>
            ))}
          </ul>
          <p className="text-xs text-muted-foreground">{t("traits.gwas.direction_note")}</p>
          <Button variant="link" size="sm" className="no-print h-auto" onClick={() => void openUrl(`https://www.ebi.ac.uk/gwas/variants/rs${f.rsid}`)}>
            <ExternalLink /> {t("traits.gwas.link")}
          </Button>
          <AlsoIn genes={f.genes} current="gwas_catalog" />
        </>
      }
    />
  );
}

/// What the file can and cannot say in this section.
function Coverage({ traits }: { traits: TraitsReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const read = traits.hirisplex.filter((c) => c.genotype).length;
  return (
    <>
      <div className="space-y-1">
        <p className="font-medium">{t("traits.cov.pigment_title")}</p>
        <p>{t(traits.eye ? "traits.cov.eye_done" : "traits.cov.eye_missing")}</p>
        <p>{t(traits.hair ? "traits.cov.hair_done" : "traits.cov.hair_missing")}</p>
        <p>{t("traits.cov.skin")}</p>
        <p>{t("traits.cov.hirisplex", { read, total: traits.hirisplex.length + 1 })}</p>
        <p className="font-mono text-xs leading-relaxed">
          {traits.hirisplex.map((c) => (
            <span key={c.rsid} className={c.genotype ? undefined : "text-muted-foreground line-through"}>
              rs{c.rsid} ({c.gene}){c.genotype ? ` ${c.genotype}` : ""}{" "}
            </span>
          ))}
        </p>
      </div>
      <div className="space-y-1">
        <p className="font-medium">{t("traits.cov.table_title")}</p>
        <p>{t("traits.cov.table", { read: traits.traits.length, total: traits.traits.length + traits.traits_missing.length })}</p>
        {traits.traits_missing.length > 0 && (
          <p className="text-muted-foreground">
            {t("traits.cov.table_missing")} {traits.traits_missing.map((id) => t(`traits.trait.${id}.name`)).join(", ")}.
          </p>
        )}
      </div>
      <div className="space-y-1">
        <p className="font-medium">GWAS Catalog</p>
        {traits.gwas.installed ? (
          <p>
            {t("traits.cov.gwas", {
              assoc: formatNumber(traits.gwas.associations, lng),
              variants: formatNumber(traits.gwas.variants, lng),
              read: formatNumber(traits.gwas.variants_read, lng),
            })}
          </p>
        ) : (
          <p className="text-muted-foreground">{t("traits.gwas_missing")}</p>
        )}
      </div>
      <p>{t("traits.cov.not_found")}</p>
      {traits.imputed_positions > 0 && <p>{t("traits.cov.imputed", { n: formatNumber(traits.imputed_positions, lng) })}</p>}
    </>
  );
}

/// The whole analysis, base by base, for printing or saving as PDF.
function TraitsPrint({ traits, geneTabs }: { traits: TraitsReport; geneTabs: { tab: GeneTab; base: string; label: string }[] }) {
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
  return (
    <div className="print-only space-y-4">
      {MODEL_TABS.map((tab) => (
        <React.Fragment key={tab}>
          {section(
            t(`traits.tab.${tab}`),
            t(`traits.intro.${tab}`),
            tab === "gwas_catalog" && !traits.gwas.installed ? (
              <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
            ) : (
              RELIABILITY.map((rel) => {
                const n =
                  tab === "irisplex"
                    ? Number(traits.eye?.reliability === rel)
                    : tab === "hair_model"
                      ? Number(traits.hair?.reliability === rel)
                      : tab === "traits_table"
                        ? traits.traits.filter((x) => x.reliability === rel).length
                        : traits.gwas.findings.filter((f) => f.reliability === rel).length;
                return (
                  <React.Fragment key={rel}>
                    {sub(t(`reliability.${rel}`), n, <TabResults tab={tab} rel={rel} eye={traits.eye} hair={traits.hair} table={traits.traits} gwas={traits.gwas.findings} sex={traits.sex} />)}
                  </React.Fragment>
                );
              })
            ),
          )}
        </React.Fragment>
      ))}
      {geneTabs.map(({ tab, label }) => {
        const list = genesFor(tab, traits.genes);
        return (
          <React.Fragment key={tab}>
            {section(
              label,
              t(`traits.intro.${tab}`),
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
