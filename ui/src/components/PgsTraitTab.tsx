// Traits → Mind and behaviour and Health → Blood tests: PGS Catalog scores computed by the
// Polygenic risk analysis, with the same percentile against 1000 Genomes and your ancestry mix
// and the same reliability; each tab shows only its own (decided by the author, 1-dic).
import * as React from "react";
import { useTranslation } from "react-i18next";
import { RefreshCw, Sparkles } from "lucide-react";
import type { BaseView, Build, PgsScore, PolygenicReport } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Button } from "@/components/ui";
import { PagedList, ReliabilityTabs, useSectionRun } from "@/components/Section";
import { printSection, printSub } from "@/components/PrintRows";
import { sectionNeeds } from "@/lib/sectionNeeds";
import { tabTitle } from "@/lib/tabTip";
import { withTab, type PgsTab } from "@/lib/pgsTabs";
import { ScoreCard, traitLabel } from "@/pages/Polygenic";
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

/** First in each card: what the score measures, how much it predicts and what it is not. */
function About({ s, tab }: { s: PgsScore; tab: OtherPgsTab }) {
  const { t, i18n } = useTranslation();
  const r2 = s.r2 ?? null;
  return (
    <div className="space-y-1 text-sm">
      <p>{t(`pgs_tabs.what.${s.trait_key}`, { defaultValue: "" })}</p>
      {r2 !== null && <p>{t(s.r2_with_others ? "pgs_tabs.explains_with_others" : "pgs_tabs.explains", { pct: formatPercent(r2, i18n.language, 0) })}</p>}
      <p className="text-muted-foreground">{t(`pgs_tabs.caution.${tab}`)}</p>
    </div>
  );
}

export function PgsTraitTab({ tab, followed, q, onFollow }: { tab: OtherPgsTab; followed: string | null; q: string; onFollow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const { opened, bases, polygenic, analyse } = useApp();
  const { busy, error, panelReady } = useSectionRun("polygenic");
  const needs = sectionNeeds("polygenic", bases, opened?.summary.build, i18n.language);
  const report = React.useMemo(() => withTab(polygenic, tab), [polygenic, tab]);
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
  if (!report || report.scores.length === 0) {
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
  const items = pgsTabScores(polygenic, tab, followed, q);
  return (
    <>
      <p className="text-sm text-muted-foreground">{t(`pgs_tabs.intro.${tab}`)}</p>
      <ReliabilityTabs
        followed={!!followed}
        count={(rel) => items.filter((s) => s.reliability === rel).length}
        tip={(rel) => t(`tip.rel.polygenic.${rel}`)}
        render={(rel) => (
          <PagedList
            items={items.filter((s) => s.reliability === rel)}
            render={(s) => <ScoreCard key={s.id} s={s} r={report} onFollow={onFollow} about={<About s={s} tab={tab} />} current={tab} />}
          />
        )}
      />
      <p className="text-xs text-muted-foreground">{t("pgs_tabs.from_polygenic")}</p>
    </>
  );
}

/** The whole tab in the printed report: «Name (PGS Catalog)», level by level. */
export function PgsTraitPrint({ tab, name }: { tab: OtherPgsTab; name: string }) {
  const { t } = useTranslation();
  const { polygenic } = useApp();
  const report = withTab(polygenic, tab);
  return printSection(
    tabTitle(t, tab, name),
    t(`pgs_tabs.intro.${tab}`),
    !report || report.scores.length === 0 ? (
      <p className="text-sm text-muted-foreground">{t(polygenic ? "pgs_tabs.old_report" : "pgs_tabs.not_analysed")}</p>
    ) : (
      <>
        {RELIABILITY_LEVELS.map((rel) => {
          const list = report.scores.filter((s) => s.reliability === rel);
          return (
            <React.Fragment key={rel}>
              {printSub(
                t(`reliability.${rel}`),
                list.length,
                list.map((s) => <ScoreCard key={s.id} s={s} r={report} onFollow={() => {}} about={<About s={s} tab={tab} />} current={tab} />),
              )}
            </React.Fragment>
          );
        })}
      </>
    ),
  );
}
