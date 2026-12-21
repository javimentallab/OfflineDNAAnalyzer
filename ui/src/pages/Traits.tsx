import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { BigFiveTrait, GwasFinding, PigmentPrediction, Reliability, TraitResult, TraitsReport } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { formatNumber, formatP, formatPercent } from "@/lib/utils";
import { useApp, type Mode } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { GeneCard, genesFor, type GeneTab } from "@/components/GeneTabs";
import { Count, Empty, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting, ReliabilityTabs, useSectionRun, BaseUsedLine, NeedBase } from "@/components/Section";
import { printSection, printSub } from "@/components/PrintRows";
import { UnreadNote, unreadHit, unreadOfSnps, type UnreadItem } from "@/components/UnreadNote";
import { family } from "@/lib/tips";
import { tabTipOf, tabTitle } from "@/lib/tabTip";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { BLOOD_TAB, BloodCoverage, BloodPrint, BloodTab, bloodCount, bloodGenes, bloodResults } from "@/pages/BloodGroups";
import measured from "@/assets/measured-accuracy.json";
import { PgsTraitPrint, PgsTraitTab, pgsTabReady, pgsTabScores, type UnratedPart } from "@/components/PgsTraitTab";
import { BigFiveCard, BigFiveIntro, BigFiveNotes } from "@/components/BigFive";
import { bigFiveCards, bigFiveGenes, bigFiveUnread } from "@/lib/bigFive";


/// Colours of the categories in the probability bars, by model and category.
const COLOURS: Record<string, string> = {
  "hair.blond": "#e2bf5a",
  "hair.brown": "#8a5a2b",
  "hair.red": "#c2410c",
  "hair.black": "#1f2937",
  "shade.light": "#e8c98a",
  "shade.dark": "#4a3222",
  "skin.very_pale": "#f6dccb",
  "skin.pale": "#e8bf9f",
  "skin.intermediate": "#c58c5f",
  "skin.dark": "#8d5a36",
  "skin.dark_black": "#4b2e1d",
};

/// The databases of this section, in tab order. The first two are tables of the program.
const MODEL_TABS = ["hirisplex_s", "traits_table", "gwas_catalog"] as const;
type ModelTab = (typeof MODEL_TABS)[number];

function genesOfPrediction(p: PigmentPrediction): string[] {
  return [...new Set(p.snps.filter((s) => s.genotype).map((s) => s.gene))];
}

/// The HIrisPlex-S models shown, in display order. The eye colour model was removed for patent
/// EP2195448: reports saved before 21-dic-2026 still carry it (`eye`, and in `blocked`), left out.
const PIGMENT_MODELS = ["hair", "skin"] as const;

/// The HIrisPlex-S predictions of a report, in display order.
function pigmentsOf(r: { hair: PigmentPrediction | null; skin: PigmentPrediction | null }): PigmentPrediction[] {
  return [r.hair, r.skin].filter((p): p is PigmentPrediction => !!p);
}

/// The HIrisPlex-S models of a report that could not be computed (without the eye of old reports).
function blockedOf(r: TraitsReport): TraitsReport["blocked"] {
  return r.blocked.filter((b) => (PIGMENT_MODELS as readonly string[]).includes(b.model));
}

function effectLabel(s: { effect: number | null; beta: boolean }, lng: string, t: TFunction): string {
  if (s.effect === null) return "";
  const n = new Intl.NumberFormat(lng, { maximumFractionDigits: 3, signDisplay: s.beta ? "always" : "auto" }).format(s.effect);
  return s.beta ? t("traits.gwas.beta", { value: n }) : t("traits.gwas.or", { value: n });
}

export default function TraitsPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, traits, polygenic, analyse: run } = useApp();
  const { busy, imputing, error, panelReady } = useSectionRun("traits");
  const printing = usePrinting();
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<string>("hirisplex_s");

  const build = opened?.summary.build;
  const suffix = build === "GRCh38" ? "grch38" : "grch37";
  const analyse = (mode: Mode) => {
    if (!opened || busy) return;
    run("traits", mode);
  };

  const q = query.trim().toLowerCase();
  const hasGene = (genes: string[]) => !followed || genes.includes(followed);
  const matches = (texts: string[]) => !q || texts.some((x) => x.toLowerCase().includes(q));
  const pigments = (traits ? pigmentsOf(traits) : []).filter(
    (p) => hasGene(genesOfPrediction(p)) && matches([t(`traits.${p.model}.title`), "HIrisPlex-S", ...genesOfPrediction(p), ...p.snps.map((s) => `rs${s.rsid}`)]),
  );
  const table = (traits?.traits ?? []).filter((x) => hasGene([x.gene]) && matches([x.gene, `rs${x.rsid}`, t(`traits.trait.${x.id}.name`)]));
  // Single-gene traits the file does not read: left out of the levels, said above them.
  const tableUnread = traits ? unreadHit(unreadTraits(traits, t), followed, q) : [];
  const gwas = (traits?.gwas.findings ?? []).filter((f) => hasGene(f.genes) && matches([f.name, `rs${f.rsid}`, ...f.genes]));
  const blood = bloodResults(traits?.blood, followed, matches, t);
  // Mind and behaviour: the Big Five variants of the GWAS Catalog, besides the polygenic scores.
  const bigFive = bigFiveCards(traits, followed, q, t);
  const mindUnrated = traits ? unratedMind(traits, bigFive, unreadHit(bigFiveUnread(traits, t), followed, q), t) : undefined;
  // The gene tabs: by gene, or the genes of what the search found in the other tabs ("café").
  const foundGenes = new Set([...pigments.flatMap((p) => genesOfPrediction(p)), ...table.map((x) => x.gene), ...gwas.flatMap((f) => f.genes)]);
  const geneList = (traits?.genes ?? []).filter((g) => (!followed || g.symbol === followed) && (!q || matches([g.symbol]) || foundGenes.has(g.symbol)));
  const GENE_TABS: { tab: GeneTab; base: string; label: string }[] = [
    { tab: "thousand_genomes", base: "thousand_genomes", label: t("traits.tab_name.thousand_genomes") },
    { tab: "genes", base: `genes_${suffix}`, label: t("traits.tab_name.genes") },
  ];
  const count = (tab: ModelTab, rel?: Reliability): number => {
    const ok = (r: Reliability) => !rel || r === rel;
    if (tab === "hirisplex_s") return pigments.filter((p) => ok(p.reliability)).length;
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
      if (tab === "hirisplex_s") return pigmentsOf(traits).some((p) => genesOfPrediction(p).includes(g));
      if (tab === "traits_table") return traits.traits.some((x) => x.gene === g);
      if (tab === "gwas_catalog") return traits.gwas.findings.some((f) => f.genes.includes(g));
      if (tab === BLOOD_TAB) return bloodGenes(traits.blood).includes(g);
      if (tab === "mind") return pgsTabScores(polygenic, "mind", g, "").length > 0 || bigFiveGenes(traits).includes(g);
      return genesFor(tab as GeneTab, traits.genes).some((x) => x.symbol === g);
    };
    const tabs = [...MODEL_TABS.map((x) => ({ tab: x as string, label: t(`traits.tab_name.${x}`) })), { tab: BLOOD_TAB, label: t(`traits.tab_name.${BLOOD_TAB}`) }, { tab: "mind", label: t("traits.tab_name.mind") }, ...GENE_TABS.map((x) => ({ tab: x.tab as string, label: x.label }))];
    return { follow, tabsFor: (g: string) => tabs.filter((x) => has(g, x.tab)) };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [traits, follow, suffix, lng, polygenic]);
  // Bases that would change this analysis if installed now (the chain only for the file's build).
  const optionalIds = ["gwas_catalog", "thousand_genomes", `genes_${suffix}`, build === "GRCh36" ? "liftover_grch36" : "liftover_grch38"];
  if (traits && traits.imputed_positions > 0) optionalIds.push("imputation_panel");
  const newBases = traits ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && !traits.bases_used.some((u) => u.id === b.source.id)) : [];

  const tabsTop: [string, string, number][] = [
    ...MODEL_TABS.map((x) => [x, t(`traits.tab_name.${x}`), count(x)] as [string, string, number]),
    [BLOOD_TAB, t(`traits.tab_name.${BLOOD_TAB}`), bloodCount(blood)] as [string, string, number],
    // Mind and behaviour: polygenic scores, from the Polygenic risk analysis (components/PgsTraitTab),
    // and the Big Five variants of this analysis («Unrated»); the sum of its sub-tabs.
    ["mind", t("traits.tab_name.mind"), (pgsTabReady(bases, build, lng) ? pgsTabScores(polygenic, "mind", followed, q).length : 0) + bigFive.length] as [string, string, number],
    // None while the database is not installed: the tab shows its download.
    ...GENE_TABS.map((g) => [g.tab, g.label, bases.some((b) => b.source.id === g.base && !b.current) ? 0 : genesFor(g.tab, geneList).length] as [string, string, number]),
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
                  <TabsTrigger key={tab} value={tab} tip={tabTipOf(t, tab, t(`tip.tab.${tab}`))} className={followed && !n ? "opacity-50" : undefined}>
                    <Hl on={!!followed && n > 0}>{label}</Hl>
                    <Count n={n} />
                  </TabsTrigger>
                ))}
              </TabsList>
              {MODEL_TABS.map((tab) => (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  {tab === "hirisplex_s" && <Blocked traits={traits} />}
                  {tab === "hirisplex_s" && <EyeColourLater />}
                  {tab === "traits_table" && <UnreadNote items={tableUnread} />}
                  {tab === "gwas_catalog" && !traits.gwas.installed ? (
                    <NeedBase id="gwas_catalog" />
                  ) : (
                    <ReliabilityTabs
                      followed={!!followed}
                      count={(rel) => count(tab, rel)}
                      tip={(rel) => t(`tip.rel.${tab}.${rel}`)}
                      render={(rel) => <TabResults tab={tab} rel={rel} pigments={pigments} table={table} gwas={gwas} sex={traits.sex} />}
                    />
                  )}
                </TabsContent>
              ))}
              <TabsContent value={BLOOD_TAB} className="space-y-3">
                <BloodTab blood={traits.blood} list={blood} followed={followed} />
              </TabsContent>
              <TabsContent value="mind" className="space-y-3">
                <PgsTraitTab tab="mind" followed={followed} q={q} onFollow={(id) => follow(id)} unrated={mindUnrated} />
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
                <BaseUsedLine key={u.id} id={u.id} version={u.version} name={u.id === BLOOD_TAB ? t("blood.base") : t(`traits.base.${u.id}`, { defaultValue: t(`base_name.${u.id}`) })} role={u.id === BLOOD_TAB ? t("blood.role") : t(`traits.role.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })} />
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


function TabResults({
  tab,
  rel,
  pigments,
  table,
  gwas,
  sex,
}: {
  tab: ModelTab;
  rel: Reliability;
  pigments: PigmentPrediction[];
  table: TraitResult[];
  gwas: GwasFinding[];
  sex: string;
}) {
  if (tab === "hirisplex_s") {
    const list = pigments.filter((p) => p.reliability === rel);
    return list.length === 0 ? <Empty /> : <>{list.map((p) => <PigmentCard key={p.model} p={p} />)}</>;
  }
  if (tab === "traits_table") {
    const list = table.filter((x) => x.reliability === rel);
    return list.length === 0 ? <Empty /> : <>{list.map((x) => <TraitCard key={x.id} x={x} sex={sex} />)}</>;
  }
  const list = gwas.filter((f) => f.reliability === rel);
  // How to read an OR or a β, once above the cards (it was in each of the ~850, 2-dic).
  return (
    <>
      {list.length > 0 && <GwasDirectionNote />}
      <PagedList items={list} render={(f) => <GwasCard key={`${f.rsid}-${f.group}-${f.allele}`} f={f} />} />
    </>
  );
}

/// Where the eye colour card was: it was removed for patent EP2195448 and comes back when it
/// expires (August 2027).
function EyeColourLater() {
  const { t } = useTranslation();
  return <p className="text-xs text-muted-foreground">{t("traits.eye_colour_later")}</p>;
}

function GwasDirectionNote() {
  const { t } = useTranslation();
  return <p className="text-xs text-muted-foreground">{t("traits.gwas.direction_note")}</p>;
}

/// The Big Five part of Mind and behaviour (components/BigFive): its notes and the variants
/// the file does not read above the levels, its cards in «Unrated», its source below.
function unratedMind(traits: TraitsReport, cards: BigFiveTrait[], unread: UnreadItem[], t: TFunction): UnratedPart {
  const used = traits.bases_used.find((b) => b.id === "gwas_catalog");
  return {
    head: (
      <>
        <BigFiveNotes traits={traits} />
        <UnreadNote items={unread} />
      </>
    ),
    count: cards.length,
    cards: cards.length > 0 && (
      <>
        <BigFiveIntro />
        {cards.map((x) => (
          <BigFiveCard key={x.key} x={x} />
        ))}
      </>
    ),
    foot: traits.personality?.installed ? <p className="text-xs text-muted-foreground">{t("big_five.from_gwas", { version: used?.version ?? "" })}</p> : null,
  };
}

/// The single-gene traits the file does not read; their names are the interface's, so they
/// follow its language.
function unreadTraits(traits: TraitsReport, t: TFunction) {
  return unreadOfSnps(traits.traits_missing, (id) => t(`traits.trait.${id}.name`), traits.traits_missing_snps);
}

/// The HIrisPlex-S models that could not be computed, and what is missing.
function Blocked({ traits }: { traits: TraitsReport }) {
  const { t } = useTranslation();
  const blocked = blockedOf(traits);
  if (blocked.length === 0) return null;
  return (
    <div className="space-y-1 rounded-md border border-dashed p-3 text-sm">
      {blocked.map((b) => (
        <p key={b.model}>
          {t("traits.blocked", {
            model: t(`traits.${b.model}.title`),
            count: b.missing.length,
            list: b.missing.map((rs) => `rs${rs}`).join(", "),
          })}
        </p>
      ))}
      <p className="text-muted-foreground">{t(traits.imputed_positions > 0 ? "traits.blocked_imputed" : "traits.blocked_hint")}</p>
    </div>
  );
}

/// Probability of each category, as horizontal bars.
function ProbBars({ model, probabilities, predicted }: { model: string; probabilities: [string, number][]; predicted: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = React.useCallback((c: string) => t(`traits.cat.${model}.${c}`), [t, model]);
  const build = React.useCallback(
    (c: ChartTheme) => ({
      grid: { left: 150, right: 56, top: 2, bottom: 2 },
      tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
      xAxis: { type: "value", min: 0, max: 1, show: false },
      yAxis: [
        {
          type: "category",
          inverse: true,
          data: probabilities.map(([k]) => k),
          axisLabel: {
            formatter: (k: string) => (k === predicted ? `{b|${name(k)}}` : name(k)),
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
          data: probabilities.map(([, x]) => formatPercent(x, lng)),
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
          itemStyle: { borderRadius: 4, borderColor: c.text, borderWidth: 0.4 },
          data: probabilities.map(([k, x]) => ({ value: Math.max(0.005, x), itemStyle: { color: COLOURS[`${model}.${k}`] ?? "#888" } })),
          tooltip: {
            formatter: (x: { dataIndex: number }) => {
              const [k, v] = probabilities[x.dataIndex];
              return tooltipHtml(name(k), [[t("chart.probability"), formatPercent(v, lng)]]);
            },
          },
        },
      ],
    }),
    [model, probabilities, predicted, lng, name, t],
  );
  const label = probabilities.map(([c, x]) => `${name(c)} ${formatPercent(x, lng)}`).join(", ");
  return <EChart build={build} height={probabilities.length * 22 + 4} label={label} />;
}

function PigmentCard({ p }: { p: PigmentPrediction }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const genes = genesOfPrediction(p);
  const shadeBest = p.shade ? p.shade.reduce((a, b) => (b[1] > a[1] ? b : a))[0] : "";
  return (
    <ResultCard
      title={t(`traits.${p.model}.title`)}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="outline">{t("traits.category.pigmentation")}</Badge>
          <Badge variant="outline" tip={t("tip.hirisplex_auc")}>
            {t("traits.auc_tag", { auc: formatNumber(p.auc, lng) })}
          </Badge>
          {p.deduced > 0 && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
          {p.reasons.includes("provisional") && (
            <Badge variant="outline" tip={t("tip.provisional_coef")}>
              {t("traits.provisional_badge")}
            </Badge>
          )}
        </>
      }
      subtitle={t("traits.predicted", { category: t(`traits.cat.${p.model}.${p.predicted}`), pct: formatPercent(p.probability, lng) })}
      headline={t(`traits.${p.model}.conclusion.${p.conclusion}`)}
      rows={[]}
      details={
        <>
          <ProbBars model={p.model} probabilities={p.probabilities} predicted={p.predicted} />
          {p.shade && (
            <>
              <p className="text-xs font-medium">{t("traits.hair.shade_title")}</p>
              <ProbBars model="shade" probabilities={p.shade} predicted={shadeBest} />
            </>
          )}
          <p className="text-xs text-muted-foreground">{t(`traits.${p.model}.guide`)}</p>
          {p.reasons.length > 0 && (
            <ul className="list-disc ps-5 text-xs text-muted-foreground">
              {p.reasons.map((r) => (
                <li key={r}>{t(`traits.reason.${r}`, { read: p.read, total: p.total, deduced: p.deduced })}</li>
              ))}
            </ul>
          )}
          <MeasuredAccuracy model={p.model} level={p.reliability} />
          <SnpTable p={p} />
          <p className="text-xs text-muted-foreground">{t(`traits.${p.model}.model`)}</p>
          <p className="text-xs text-muted-foreground">{t("traits.hirisplex_source")}</p>
          <AlsoIn genes={genes} current="hirisplex_s" />
        </>
      }
    />
  );
}

/// Cifras de la medida con personas del PGP (`tools/accuracy/aciertos_medidos.py`).
interface MeasuredGroup {
  key: string;
  ok: number;
  n: number;
}
const MEASURED = measured as {
  people: number;
  chips: string[];
  date: string;
  models: Record<string, { counted: number; levels: Record<string, MeasuredGroup[]> }>;
};

/// «Aciertos medidos»: cuántas veces acertó el modelo con personas reales, con el nivel de la
/// tarjeta y con todos juntos. No es el nivel, que da la probabilidad del propio modelo; va
/// aparte y con otro nombre (decidido por el autor, 26-nov).
function MeasuredAccuracy({ model, level }: { model: string; level: Reliability }) {
  const { t, i18n } = useTranslation();
  const m = MEASURED.models[model];
  if (!m) return null;
  const parts = (gs: MeasuredGroup[] | undefined) => {
    const xs = (gs ?? []).filter((g) => g.n > 0).map((g) => t(`traits.measured.group.${model}_${g.key}`, { ok: g.ok, n: g.n, tenths: Math.round((10 * g.ok) / g.n) }));
    return xs.length ? xs.join("; ") : t("traits.measured.none");
  };
  const date = new Date(`${MEASURED.date}T12:00:00`).toLocaleDateString(i18n.language, { day: "numeric", month: "long", year: "numeric" });
  return (
    <div className="space-y-0.5 rounded-md border p-2 text-xs">
      <p className="font-medium">
        <Tip text={t("traits.measured.tip")}>{t("traits.measured.title")}</Tip>
      </p>
      <p>{t("traits.measured.at_level", { level: t(`reliability.${level}`), parts: parts(m.levels[level]) })}</p>
      <p>{t("traits.measured.all_levels", { parts: parts(m.levels.all) })}</p>
      <p className="text-muted-foreground">{t("traits.measured.source", { date, chips: MEASURED.chips.join(", "), people: MEASURED.people, counted: m.counted })}</p>
    </div>
  );
}

/// How each variant of a model was read; open when printing.
function SnpTable({ p }: { p: PigmentPrediction }) {
  const { t } = useTranslation();
  const ref = React.useRef<HTMLDetailsElement>(null);
  React.useEffect(() => {
    const open = () => ref.current?.setAttribute("open", "");
    window.addEventListener("beforeprint", open);
    return () => window.removeEventListener("beforeprint", open);
  }, []);
  const allele = (a: string) => (a === "I" ? t("traits.insertion") : a);
  return (
    <details ref={ref} className="rounded-md border p-2 text-xs">
      <summary className="cursor-pointer">{t("traits.snps_used", { read: p.read, total: p.total })}</summary>
      <table className="mt-1 w-full">
        <thead>
          <tr className="text-start text-muted-foreground">
            <th className="py-1 pe-3 font-normal">{t("health.variant")}</th>
            <th className="py-1 pe-3 font-normal">{t("health.your_genotype")}</th>
            <th className="py-1 pe-3 font-normal">{t("traits.counted")}</th>
            <th className="py-1 pe-3 font-normal">{t("traits.web_name")}</th>
          </tr>
        </thead>
        <tbody>
          {p.snps.map((s) => (
            <tr key={s.rsid} className="border-t">
              <td className="py-1 pe-3 font-mono">
                rs{s.rsid} · {s.gene}
              </td>
              <td className="py-1 pe-3 font-mono">
                {s.genotype ?? "—"}
                {s.imputed ? ` · ${t("health.deduced").toLowerCase()}` : ""}
                {s.assumed_reference ? ` · ${t("traits.assumed_reference")}` : ""}
              </td>
              <td className="py-1 pe-3">
                {s.copies !== null ? t("traits.copies_of", { count: s.copies, allele: allele(s.counted) }) : t("traits.rare_assumed", { allele: allele(s.counted) })}
              </td>
              <td className="py-1 pe-3 font-mono text-muted-foreground">{s.web}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="mt-1 text-muted-foreground">{t("traits.strand_note")}</p>
    </details>
  );
}

function References({ refs }: { refs: { pmid: number | null; cite: string }[] }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-0.5 text-xs">
      <span className="font-medium">{t("traits.sources")}:</span>
      <ul className="list-disc ps-5">
        {refs.map((r) => (
          <li key={r.cite}>
            {r.cite}
            {r.pmid && (
              <Button variant="link" size="sm" className="no-print ms-1 h-auto p-0" onClick={() => void openUrl(`https://pubmed.ncbi.nlm.nih.gov/${r.pmid}/`)}>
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
          {x.imputed && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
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
          {f.imputed && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
          {f.name_origin !== "official" && (
            <span className="text-xs text-muted-foreground">({f.name_origin === "automatic" ? t("condition.automatic") : t("condition.english")})</span>
          )}
        </>
      }
      // A study can report both alleles of the variant: it counts once.
      headline={t("traits.gwas.headline", { count: f.copies, allele: f.allele, studies: new Set(f.studies.map((s) => s.pubmed ?? s.accession)).size })}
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
              <li key={`${s.pubmed}-${s.accession}-${s.allele ?? ""}`}>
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
                  <Button variant="link" size="sm" className="no-print ms-1 h-auto p-0" onClick={() => void openUrl(`https://pubmed.ncbi.nlm.nih.gov/${s.pubmed}/`)}>
                    <ExternalLink /> PubMed
                  </Button>
                )}
              </li>
            ))}
          </ul>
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
        {PIGMENT_MODELS.map((m) => {
          const b = blockedOf(traits).find((x) => x.model === m);
          return (
            <p key={m}>
              {b
                ? t("traits.cov.model_blocked", { model: t(`traits.${m}.title`), count: b.missing.length, list: b.missing.map((rs) => `rs${rs}`).join(", ") })
                : t("traits.cov.model_done", { model: t(`traits.${m}.title`) })}
            </p>
          );
        })}
        <p>{t("traits.cov.hirisplex", { read, total: traits.hirisplex.length })}</p>
        <p className="font-mono text-xs leading-relaxed">
          {traits.hirisplex.map((c) => (
            <span key={c.rsid} className={c.genotype ? undefined : "text-muted-foreground line-through"}>
              rs{c.rsid} ({c.gene}){c.genotype ? ` ${c.genotype}` : ""}
              {c.imputed ? "*" : ""}
              {!c.genotype && c.rare ? "†" : ""}{" "}
            </span>
          ))}
        </p>
        <p className="text-xs text-muted-foreground">{t("traits.cov.hirisplex_marks")}</p>
        <p>{t("traits.cov.hirisplex_rule")}</p>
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
        {traits.personality?.installed && (
          <p>
            {t("traits.cov.big_five", {
              variants: formatNumber(traits.personality.traits.reduce((n, x) => n + x.catalogue, 0), lng),
              read: formatNumber(traits.personality.traits.reduce((n, x) => n + x.variants.length, 0), lng),
            })}
          </p>
        )}
      </div>
      <BloodCoverage blood={traits.blood} />
      <p>{t("traits.cov.not_found")}</p>
      {traits.imputed_positions > 0 && <p>{t("traits.cov.imputed", { n: formatNumber(traits.imputed_positions, lng) })}</p>}
    </>
  );
}

/// The whole analysis, base by base, for printing or saving as PDF.
function TraitsPrint({ traits, geneTabs }: { traits: TraitsReport; geneTabs: { tab: GeneTab; base: string; label: string }[] }) {
  const { t } = useTranslation();
  return (
    <div className="print-only space-y-4">
      {MODEL_TABS.map((tab) => (
        <React.Fragment key={tab}>
          {printSection(
            tabTitle(t, tab, t(`traits.tab_name.${tab}`)),
            t(`traits.intro.${tab}`),
            tab === "gwas_catalog" && !traits.gwas.installed ? (
              <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
            ) : (
              <>
                {tab === "hirisplex_s" && <Blocked traits={traits} />}
                {tab === "hirisplex_s" && <EyeColourLater />}
                {tab === "traits_table" && <UnreadNote items={unreadTraits(traits, t)} />}
                {RELIABILITY_LEVELS.map((rel) => {
                  const n =
                    tab === "hirisplex_s"
                      ? pigmentsOf(traits).filter((p) => p.reliability === rel).length
                      : tab === "traits_table"
                        ? traits.traits.filter((x) => x.reliability === rel).length
                        : traits.gwas.findings.filter((f) => f.reliability === rel).length;
                  return (
                    <React.Fragment key={rel}>
                      {printSub(t(`reliability.${rel}`), n, <TabResults tab={tab} rel={rel} pigments={pigmentsOf(traits)} table={traits.traits} gwas={traits.gwas.findings} sex={traits.sex} />)}
                    </React.Fragment>
                  );
                })}
              </>
            ),
          )}
        </React.Fragment>
      ))}
      <BloodPrint blood={traits.blood} />
      <PgsTraitPrint tab="mind" name={t("traits.tab_name.mind")} unrated={unratedMind(traits, bigFiveCards(traits, null, "", t), bigFiveUnread(traits, t), t)} />
      {geneTabs.map(({ tab, label, base }) => {
        const list = genesFor(tab, traits.genes);
        // Not used by the analysis: not installed then (as Health says it).
        const used = traits.bases_used.some((b) => family(b.id) === family(base));
        return (
          <React.Fragment key={tab}>
            {printSection(
              tabTitle(t, tab, label),
              t(`traits.intro.${tab}`),
              !used ? (
                <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
              ) : list.length === 0 ? (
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
