// Traits → Mind and behaviour and Health → Blood tests: PGS Catalog scores computed by the
// Polygenic risk analysis, with the same percentile against 1000 Genomes and your ancestry mix
// and the same reliability; each tab shows only its own (decided by the author, 1-dic). A tab
// may add results of another database without a level (`UnratedPart`): Mind and behaviour
// shows there the Big Five variants of the GWAS Catalog (2-dic).
import * as React from "react";
import { useTranslation } from "react-i18next";
import { RefreshCw, Sparkles } from "lucide-react";
import type { BaseView, Build, Level, PgsScore, PolygenicReport } from "@/lib/api";
import { formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Button } from "@/components/ui";
import { Empty, LevelTabs, PagedList, useSectionRun } from "@/components/Section";
import { PrintLevels, printSection } from "@/components/PrintRows";
import { sectionNeeds } from "@/lib/sectionNeeds";
import { tabTitle } from "@/lib/tabTip";
import { withTab, type PgsTab } from "@/lib/pgsTabs";
import { ScoreCard, TabNote, traitLabel } from "@/pages/Polygenic";
import { BaseCard } from "@/pages/Bases";

/** The two tabs, by their id in Traits and Health (`traits.tab_name.mind`, `health.tab_name.blood_tests`). */
export type OtherPgsTab = Exclude<PgsTab, "polygenic">;

/** The databases are ready for these scores: those of Polygenic risk. */
export function pgsTabReady(bases: BaseView[], build: Build | undefined, lang: string): boolean {
  return !sectionNeeds("polygenic", bases, build, lang);
}

/** The scores of a tab, with the followed score and the search (its id or its name). */
export function pgsTabScores(r: PolygenicReport | null, tab: OtherPgsTab, followed: string | null, q: string): PgsScore[] {
  return (withTab(r, tab)?.scores ?? []).filter(
    (s) =>
      (!followed || s.id === followed) &&
      (!q || s.id.toLowerCase().includes(q) || s.trait_name.en.toLowerCase().includes(q) || traitLabel(s.trait_name).text.toLowerCase().includes(q)),
  );
}

/** What the tab shows in its «Fiable» sub-tab, on the whole analysis: 0 while its databases are not ready. */
export function pgsTabReliable(r: PolygenicReport | null, tab: OtherPgsTab, ready: boolean): number {
  return ready ? pgsTabScores(r, tab, null, "").filter((s) => s.reliability === "good").length : 0;
}

/** First in each card: what the score measures and how much it predicts. */
function About({ s }: { s: PgsScore }) {
  const { t, i18n } = useTranslation();
  const r2 = s.r2 ?? null;
  return (
    <div className="space-y-1 text-sm">
      <p>{t(`pgs_tabs.what.${s.trait_key}`, { defaultValue: "" })}</p>
      {r2 !== null && <p>{t(s.r2_with_others ? "pgs_tabs.explains_with_others" : "pgs_tabs.explains", { pct: formatPercent(r2, i18n.language, 0) })}</p>}
    </div>
  );
}

/** What is the same for every score of the tab, once above its levels (it was in each card,
 *  9-dic): what a percentile is not, and how to read OR, HR, AUC… */
function TabNotes({ tab }: { tab: OtherPgsTab }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-1">
      <p className="text-sm text-muted-foreground">{t(`pgs_tabs.caution.${tab}`)}</p>
      <TabNote tab="pgs" />
    </div>
  );
}

/** Results of another database shown in the same tab, without a level («Unrated»): the Big
 *  Five variants of the GWAS Catalog in Mind and behaviour. */
export interface UnratedPart {
  /** Above the levels: why there are none, what the file does not read. */
  head: React.ReactNode;
  /** How many cards. */
  count: number;
  /** The cards (screen and paper). */
  cards: React.ReactNode;
  /** Below, where the results come from. */
  foot: React.ReactNode;
}

/** What the tab says while the scores cannot be shown: the databases they need, or analyse. */
function PgsStatus({ needs }: { needs: ReturnType<typeof sectionNeeds> }) {
  const { t } = useTranslation();
  const { opened, bases, polygenic, analyse } = useApp();
  const { busy, error, panelReady } = useSectionRun("polygenic");
  if (needs) {
    return (
      <>
        <p className="text-sm">{t("health.tab_needs_base")}</p>
        {needs.missing.map((id) => {
          const b = bases.find((x) => x.source.id === id);
          return b ? <BaseCard key={id} b={b} compact /> : null;
        })}
      </>
    );
  }
  // Not analysed yet, or analysed before these scores: Polygenic risk computes them.
  return (
    <div className="space-y-3 rounded-lg border border-dashed p-4 text-sm">
      <p>{t(polygenic ? "pgs_tabs.old_report" : "pgs_tabs.not_analysed")}</p>
      {busy ? (
        <p className="text-muted-foreground">{t("pgs_tabs.running")}</p>
      ) : (
        <div className="no-print flex flex-wrap gap-2">
          <Button disabled={!opened} onClick={() => void analyse("polygenic", "normal")}>
            <RefreshCw /> {t("analysis.analyse")}
          </Button>
          <Button
            variant="outline"
            disabled={!opened || !panelReady}
            title={panelReady ? t("analysis.analyse_imputed_help") : t("analysis.need_panel")}
            onClick={() => void analyse("polygenic", "imputed")}
          >
            <Sparkles /> {t("analysis.analyse_imputed")}
          </Button>
        </div>
      )}
      {error && <p className="text-destructive">{error}</p>}
    </div>
  );
}

export function PgsTraitTab({
  tab,
  followed,
  q,
  onFollow,
  unrated,
}: {
  tab: OtherPgsTab;
  followed: string | null;
  q: string;
  onFollow: (id: string) => void;
  unrated?: UnratedPart;
}) {
  const { t, i18n } = useTranslation();
  const { opened, bases, polygenic } = useApp();
  const needs = sectionNeeds("polygenic", bases, opened?.summary.build, i18n.language);
  const report = React.useMemo(() => withTab(polygenic, tab), [polygenic, tab]);
  const ready = !needs && !!report && report.scores.length > 0;
  const items = ready ? pgsTabScores(polygenic, tab, followed, q) : [];
  const unratedCount = unrated?.count ?? 0;
  // The scores by their level, and the other database's results in «Unrated»; without scores,
  // those alone, in one list.
  const levels: Level[] = [...items.map((s) => s.reliability), ...Array<Level>(unratedCount).fill(null)];
  return (
    <>
      {(ready || unrated) && <p className="text-sm text-muted-foreground">{t(`pgs_tabs.intro.${tab}`)}</p>}
      {!ready && <PgsStatus needs={needs} />}
      {ready && items.length > 0 && <TabNotes tab={tab} />}
      {unrated?.head}
      {(ready || unratedCount > 0) && (
        <LevelTabs
          levels={levels}
          followed={!!followed}
          tip={(k) => (k === "none" ? t(`tip.rel.${tab}.none`) : t(`tip.rel.polygenic.${k}`))}
          render={(k) =>
            k === "none" ? (
              unratedCount === 0 ? <Empty /> : unrated?.cards
            ) : (
              <PagedList
                items={items.filter((s) => s.reliability === k)}
                render={(s) => <ScoreCard key={s.id} s={s} r={report!} onFollow={onFollow} about={<About s={s} />} current={tab} />}
              />
            )
          }
        />
      )}
      {ready && <p className="text-xs text-muted-foreground">{t("pgs_tabs.from_polygenic")}</p>}
      {unrated?.foot}
    </>
  );
}

/** The whole tab in the printed report: «Name (PGS Catalog)», level by level. */
export function PgsTraitPrint({ tab, name, unrated }: { tab: OtherPgsTab; name: string; unrated?: UnratedPart }) {
  const { t } = useTranslation();
  const { polygenic } = useApp();
  const report = withTab(polygenic, tab);
  const scores = report?.scores ?? [];
  const n = unrated?.count ?? 0;
  const levels: Level[] = [...scores.map((s) => s.reliability), ...Array<Level>(n).fill(null)];
  return printSection(
    tabTitle(t, tab, name),
    t(`pgs_tabs.intro.${tab}`),
    <>
      {scores.length === 0 && <p className="text-sm text-muted-foreground">{t(polygenic ? "pgs_tabs.old_report" : "pgs_tabs.not_analysed")}</p>}
      {scores.length > 0 && <TabNotes tab={tab} />}
      {unrated?.head}
      {(scores.length > 0 || n > 0) && (
        <PrintLevels levels={levels}>
          {(k) =>
            k === "none"
              ? unrated?.cards
              : scores.filter((s) => s.reliability === k).map((s) => <ScoreCard key={s.id} s={s} r={report!} onFollow={() => {}} about={<About s={s} />} current={tab} />)
          }
        </PrintLevels>
      )}
      {unrated?.foot}
    </>,
  );
}
