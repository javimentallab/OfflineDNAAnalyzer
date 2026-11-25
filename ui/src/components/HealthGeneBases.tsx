// Health tabs of GenCC and ClinGen Actionability: one card per gene of the results, with
// what that database says, split by reliability (Reliable / Some doubt / Unreliable).
// GenCC's own classifications and Actionability's assertions are tags on the cards.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { ActionabilitySection, ActionItem, GenccDisease, GenccGene, GenccSection, GeneInfo, Reliability } from "@/lib/api";
import { useApp } from "@/state";
import { Badge, Button, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { AlsoIn, ConditionLabel, ConditionList, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { YourVariants } from "@/components/GeneTabs";
import { Count, Hl, PagedList } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";

const LEVELS: Reliability[] = ["good", "fair", "poor"];
type Interpretations = Map<string, { interpretation: string; zygosity: string; label: string }>;
type ActionGene = ActionabilitySection["genes"][number];

/// Which genes are shown: the page's search, the followed gene and the ACMG filter.
export type GeneFilter = (symbol: string, diseases: string[]) => boolean;

export function genccGenes(s: GenccSection | undefined, keep: GeneFilter): GenccGene[] {
  return (s?.genes ?? []).filter((g) => keep(g.symbol, g.diseases.flatMap((d) => [d.disease.en, d.disease.local ?? ""])));
}

export function actionGenes(s: ActionabilitySection | undefined, keep: GeneFilter): ActionGene[] {
  return (s?.genes ?? []).filter((g) => keep(g.symbol, g.items.flatMap((i) => [i.disease.en, i.disease.local ?? ""])));
}

function AcmgBadge() {
  const { t } = useTranslation();
  return (
    <Badge variant="outline" tip={t("tip.acmg_badge")}>
      ACMG SF
    </Badge>
  );
}

function Link({ url, label }: { url: string; label: string }) {
  return (
    <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(url)}>
      <ExternalLink /> {label}
    </Button>
  );
}

function GenccDiseaseBlock({ d }: { d: GenccDisease }) {
  const { t } = useTranslation();
  return (
    <li className="space-y-0.5">
      <div className="flex flex-wrap items-center gap-2">
        <ConditionLabel c={d.disease} className="font-medium" />
        {d.mondo &&<span className="font-mono text-xs text-muted-foreground">{d.mondo}</span>}
        <Badge variant="secondary" tip={t(`tip.gencc.${d.best}`, { defaultValue: "" })}>
          {t(`gencc.class.${d.best}`, { defaultValue: d.best })}
        </Badge>
        {d.disagree && (
          <Badge variant="fair" tip={t("tip.gencc.disagree")}>
            {t("gencc.disagree")}
          </Badge>
        )}
        {d.in_clingen && (
          <Badge variant="outline" tip={t("tip.gencc.in_clingen")}>
            {t("gencc.in_clingen")}
          </Badge>
        )}
        {d.moi.length > 0 && <span className="text-xs text-muted-foreground">{d.moi.map((m) => t(`moi.${m}`, { defaultValue: m })).join(", ")}</span>}
      </div>
      <ul className="space-y-0.5 pl-4 text-xs text-muted-foreground">
        {d.sources.map((s, i) => (
          <li key={i}>
            {s.submitter} ·{" "}
            <Tip text={t(`tip.gencc.${s.classification}`, { defaultValue: "" })}>{t(`gencc.class.${s.classification}`, { defaultValue: s.classification })}</Tip>
            {s.moi && s.moi !== "UD" ? ` · ${t(`moi.${s.moi}`, { defaultValue: s.moi })}` : ""}
            {s.date ? ` · ${s.date}` : ""}
            {s.url && (
              <button className="no-print ml-2 text-primary hover:underline" onClick={() => void openUrl(s.url!)}>
                {t("gencc.report")}
              </button>
            )}
          </li>
        ))}
      </ul>
    </li>
  );
}

export function GenccCard({
  g,
  level,
  info,
  interpretations,
  acmg,
}: {
  g: GenccGene;
  level: Reliability;
  /// The gene in the results, for your variants read with GenCC's inheritance.
  info: GeneInfo | undefined;
  interpretations: Interpretations;
  acmg: boolean;
}) {
  const { t } = useTranslation();
  const diseases = g.diseases.filter((d) => d.reliability === level);
  return (
    <ResultCard
      title={g.symbol}
      genes={[g.symbol]}
      mono
      badges={
        <>
          {acmg && <AcmgBadge />}
          <ReliabilityBadge r={level} />
        </>
      }
      subtitle={<ConditionList conditions={diseases.map((d) => d.disease)} />}
      headline={t("gencc.headline", { count: diseases.length })}
      rows={[]}
      details={
        <>
          {g.clingen_curated ? (
            <p className="text-xs text-muted-foreground">{t("gencc.from_clingen")}</p>
          ) : (
            g.inheritance.length > 0 && (
              <div className="space-y-1">
                <p>
                  <span className="font-medium">{t("gencc.inheritance")}:</span> {g.inheritance.map((m) => t(`moi.${m}`, { defaultValue: m })).join(", ")}
                </p>
                <p className="text-xs text-muted-foreground">{t("gencc.inheritance_used")}</p>
                {info && <YourVariants g={info} interpretations={interpretations} />}
              </div>
            )
          )}
          <ul className="space-y-2">
            {diseases.map((d) => (
              <GenccDiseaseBlock key={d.mondo || d.disease.en} d={d} />
            ))}
          </ul>
          {g.hgnc && <Link url={`https://thegencc.org/genes/${g.hgnc}`} label={t("gencc.page")} />}
          <AlsoIn genes={[g.symbol]} current="gencc" />
        </>
      }
    />
  );
}

function ActionItemBlock({ a }: { a: ActionItem }) {
  const { t } = useTranslation();
  return (
    <li className="space-y-0.5">
      <div className="flex flex-wrap items-center gap-2">
        <ConditionLabel c={a.disease} className="font-medium" />
        <Badge variant="secondary" tip={t(`tip.actionability.${a.assertion}`, { defaultValue: "" })}>
          {t(`actionability.assertion.${a.assertion}`, { defaultValue: a.assertion })}
        </Badge>
        <Badge variant="outline" tip={t("tip.actionability.context")}>
          {t(`actionability.context.${a.context}`)}
        </Badge>
        <span className={a.matches_results ? "text-xs font-medium" : "text-xs text-muted-foreground"}>
          {t(a.matches_results ? "actionability.yours" : "actionability.other")}
        </span>
      </div>
      <p className="text-xs text-muted-foreground">
        {[a.mondo, a.omim].filter(Boolean).join(" · ")}
        {a.updated ? `${a.mondo || a.omim ? " · " : ""}${t("actionability.updated", { date: a.updated })}` : ""}
        <button className="no-print ml-2 text-primary hover:underline" onClick={() => void openUrl(a.url)}>
          {t("actionability.report")}
        </button>
      </p>
    </li>
  );
}

export function ActionCard({ g, level, acmg }: { g: ActionGene; level: Reliability; acmg: boolean }) {
  const { t } = useTranslation();
  const items = g.items.filter((a) => a.reliability === level);
  return (
    <ResultCard
      title={g.symbol}
      genes={[g.symbol]}
      mono
      badges={
        <>
          {acmg && <AcmgBadge />}
          <ReliabilityBadge r={level} />
        </>
      }
      subtitle={<ConditionList conditions={items.map((a) => a.disease)} />}
      headline={t("actionability.headline", { count: items.length })}
      rows={[]}
      details={
        <>
          <ul className="space-y-2">
            {items.map((a) => (
              <ActionItemBlock key={`${a.url}-${a.disease.en}`} a={a} />
            ))}
          </ul>
          <AlsoIn genes={[g.symbol]} current="actionability" />
        </>
      }
    />
  );
}

/// Genes with something at a reliability level.
function atLevel<W extends { items: { reliability: Reliability }[] }>(genes: W[], level: Reliability): W[] {
  return genes.filter((g) => g.items.some((x) => x.reliability === level));
}

/// One database tab: its description, then (when installed) one sub-tab per reliability
/// level; when not, what it adds and its download card.
function BaseTab<G>({
  tabId,
  baseId,
  installed,
  genes,
  items,
  followed,
  card,
}: {
  tabId: string;
  baseId: string;
  installed: boolean;
  genes: G[];
  items: (g: G) => { reliability: Reliability }[];
  followed: string | null;
  card: (g: G, level: Reliability) => React.ReactNode;
}) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === baseId);
  const wrapped = genes.map((g) => ({ g, items: items(g) }));
  const first = LEVELS.find((lv) => atLevel(wrapped, lv).length > 0) ?? "good";
  return (
    <>
      <p className="text-sm text-muted-foreground">{t(`base_tab.${tabId}`)}</p>
      {!installed ? (
        <>
          <p className="text-sm">{t("health.tab_needs_base")}</p>
          {base && <BaseCard b={base} compact />}
        </>
      ) : (
        <Tabs defaultValue={first}>
          <TabsList className="no-print">
            {LEVELS.map((lv) => {
              const n = atLevel(wrapped, lv).length;
              return (
                <TabsTrigger key={lv} value={lv} tip={t(`tip.level_tab.${lv}`)}>
                  <Hl on={!!followed && n > 0}>{t(`reliability.${lv}`)}</Hl> <Count n={n} />
                </TabsTrigger>
              );
            })}
          </TabsList>
          {LEVELS.map((lv) => (
            <TabsContent key={lv} value={lv} className="space-y-3">
              <p className="text-sm text-muted-foreground">{t(`${tabId}.${lv}_intro`)}</p>
              <PagedList items={atLevel(wrapped, lv)} render={(x) => card(x.g, lv)} />
            </TabsContent>
          ))}
        </Tabs>
      )}
    </>
  );
}

export function GenccTab({
  section,
  genes,
  geneInfos,
  interpretations,
  acmg,
  followed,
}: {
  section: GenccSection | undefined;
  genes: GenccGene[];
  geneInfos: GeneInfo[];
  interpretations: Interpretations;
  acmg: Set<string>;
  followed: string | null;
}) {
  return (
    <BaseTab
      tabId="gencc"
      baseId="gencc"
      installed={!!section?.installed}
      genes={genes}
      items={(g) => g.diseases}
      followed={followed}
      card={(g, lv) => (
        <GenccCard
          key={g.symbol}
          g={g}
          level={lv}
          info={geneInfos.find((x) => x.symbol === g.symbol)}
          interpretations={interpretations}
          acmg={acmg.has(g.symbol)}
        />
      )}
    />
  );
}

export function ActionabilityTab({
  section,
  genes,
  acmg,
  followed,
}: {
  section: ActionabilitySection | undefined;
  genes: ActionGene[];
  acmg: Set<string>;
  followed: string | null;
}) {
  return (
    <BaseTab
      tabId="actionability"
      baseId="clingen_actionability"
      installed={!!section?.installed}
      genes={genes}
      items={(g) => g.items}
      followed={followed}
      card={(g, lv) => <ActionCard key={g.symbol} g={g} level={lv} acmg={acmg.has(g.symbol)} />}
    />
  );
}

/// Both databases in the printed report: every reliability level, whatever tab is open.
export function GeneBasesPrint({
  gencc,
  actionability,
  geneInfos,
  interpretations,
  acmg,
  section,
}: {
  gencc: GenccSection | undefined;
  actionability: ActionabilitySection | undefined;
  geneInfos: GeneInfo[];
  interpretations: Interpretations;
  acmg: Set<string>;
  /// The page's section layout (title, intro, content).
  section: (title: string, intro: string | null, children: React.ReactNode) => React.ReactNode;
}) {
  const { t } = useTranslation();
  const levels = <G,>(genes: G[], items: (g: G) => { reliability: Reliability }[], card: (g: G, lv: Reliability) => React.ReactNode) =>
    LEVELS.map((lv) => {
      const list = genes.filter((g) => items(g).some((x) => x.reliability === lv));
      return (
        <div key={lv} className="space-y-2">
          <h3 className="text-base font-semibold">
            {t(`reliability.${lv}`)} ({list.length})
          </h3>
          {list.length === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : list.map((g) => card(g, lv))}
        </div>
      );
    });
  return (
    <>
      {section(
        "GenCC",
        t("base_tab.gencc"),
        !gencc?.installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          levels(gencc.genes, (g) => g.diseases, (g, lv) => (
            <GenccCard key={g.symbol} g={g} level={lv} info={geneInfos.find((x) => x.symbol === g.symbol)} interpretations={interpretations} acmg={acmg.has(g.symbol)} />
          ))
        ),
      )}
      {section(
        "ClinGen Actionability",
        t("base_tab.actionability"),
        !actionability?.installed ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          levels(actionability.genes, (g) => g.items, (g, lv) => <ActionCard key={g.symbol} g={g} level={lv} acmg={acmg.has(g.symbol)} />)
        ),
      )}
    </>
  );
}
