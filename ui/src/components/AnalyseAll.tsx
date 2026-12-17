// "Analyse everything" (and "with imputation"): the ten sections one after another, in the
// order of the menu (Ancestry first: History and Ancient populations depend on it). It runs
// through the same analyses as the "Analyse" button of each page, so it goes on while the
// person looks at another page. Sections that lack a required database are skipped and named.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { Ban, CheckCircle2, Circle, CircleSlash, Layers, Loader2, Sparkles, XCircle } from "lucide-react";
import i18n from "i18next";
import { api } from "@/lib/api";
import { ALL_SECTIONS, sectionNeeds, type Needs } from "@/lib/sectionNeeds";
import { useApp, type Mode, type Outcome, type Section } from "@/state";
import { Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Progress } from "@/components/ui";

export type Step = "waiting" | "running" | "done" | "error" | "skipped" | "cancelled";

export interface PlanItem {
  section: Section;
  step: Step;
  needs: Needs | null;
}

export interface Run {
  /// File analysed: a run of another file is not shown.
  path: string;
  mode: Mode;
  items: PlanItem[];
  active: boolean;
  cancelled: boolean;
}

// Kept outside React: the run goes on when the page that started it is left.
let current: Run | null = null;
const listeners = new Set<() => void>();
const publish = (r: Run | null) => {
  current = r;
  listeners.forEach((l) => l());
};
const subscribe = (l: () => void) => {
  listeners.add(l);
  return () => listeners.delete(l);
};

export function useAnalyseAll(): Run | null {
  return React.useSyncExternalStore(subscribe, () => current);
}

/// Run the plan, one section after another. `analyse` is the one of the app state.
export async function runAll(path: string, mode: Mode, plan: { section: Section; needs: Needs | null }[], analyse: (s: Section, m: Mode) => Promise<Outcome>): Promise<Run> {
  let run: Run = { path, mode, active: true, cancelled: false, items: plan.map((p) => ({ ...p, step: p.needs ? "skipped" : "waiting" })) };
  publish(run);
  const set = (section: Section, step: Step) => {
    run = { ...current!, items: current!.items.map((x) => (x.section === section ? { ...x, step } : x)) };
    publish(run);
  };
  for (const { section, needs } of plan) {
    if (needs) continue;
    if (current?.cancelled) {
      set(section, "cancelled");
      continue;
    }
    set(section, "running");
    // Haplogroups read the mitochondria and the Y: the imputation has nothing to add there.
    const outcome = await analyse(section, section === "haplogroups" ? "normal" : mode);
    set(section, outcome === "done" ? "done" : outcome === "cancelled" ? "cancelled" : "error");
  }
  run = { ...current!, active: false };
  publish(run);
  return run;
}

/// Stop after the section being analysed; an imputation, an Ancestry or an Ancient populations
/// analysis under way stops at once.
export function cancelAll() {
  if (!current?.active) return;
  publish({ ...current, cancelled: true });
  const running = (s: Section) => current!.items.some((x) => x.section === s && x.step === "running");
  if (current.mode === "imputed") void api.cancelImputation();
  if (running("ancestry")) void api.cancelAncestry();
  if (running("ancient")) void api.cancelAncient();
}

const ICON: Record<Step, React.ElementType> = {
  waiting: Circle,
  running: Loader2,
  done: CheckCircle2,
  error: XCircle,
  skipped: CircleSlash,
  cancelled: Ban,
};

export function AnalyseAllCard() {
  const { t } = useTranslation();
  const { opened, bases, analyse, fileId, running, imputing, setPage, analysisErrors } = useApp();
  const stored = useAnalyseAll();
  const run = stored && (stored.active || stored.path === opened?.path) ? stored : null;
  const active = !!run?.active;
  const build = opened?.summary.build;
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const anyRunning = Object.keys(running).length > 0;

  const start = (mode: Mode) => {
    if (!opened || active) return;
    const lang = i18n.language;
    void runAll(
      opened.path,
      mode,
      ALL_SECTIONS.map((section) => ({ section, needs: sectionNeeds(section, bases, build, lang) })),
      // Only this file: if another one is opened meanwhile, the rest of the run is dropped.
      (s, m) => analyse(s, m, fileId),
    );
  };

  const names = (n: Needs) => n.missing.map((id) => t(`base_name.${id}`, { defaultValue: id })).join(", ");
  const skipped = run?.items.filter((x) => x.step === "skipped") ?? [];
  // The sections that were gone through; the cancelled ones were not, so the bar is not full.
  const done = run?.items.filter((x) => x.step === "done" || x.step === "error" || x.step === "skipped").length ?? 0;

  return (
    <Card className="no-print">
      <CardHeader className="flex-row flex-wrap items-start justify-between gap-4">
        <div className="min-w-0 space-y-1">
          <CardTitle>{t("analyse_all.title")}</CardTitle>
          <CardDescription>{t("analyse_all.help")}</CardDescription>
        </div>
        <div className="flex flex-wrap gap-2">
          {active ? (
            <Button variant="outline" disabled={run?.cancelled} onClick={cancelAll}>
              <Ban /> {run?.cancelled ? t("analyse_all.cancelling") : t("bases.cancel")}
            </Button>
          ) : (
            <>
              <Button disabled={!opened || opened.missing || anyRunning} onClick={() => start("normal")} title={anyRunning ? t("analyse_all.busy") : undefined}>
                <Layers /> {t("analyse_all.analyse")}
              </Button>
              <Button
                variant="outline"
                disabled={!opened || opened.missing || anyRunning || !panelReady}
                title={panelReady ? t("analysis.analyse_imputed_help") : t("analysis.need_panel")}
                onClick={() => start("imputed")}
              >
                <Sparkles /> {t("analyse_all.analyse_imputed")}
              </Button>
            </>
          )}
        </div>
      </CardHeader>
      {run && (
        <CardContent className="space-y-3 text-sm">
          <div className="flex items-center gap-3">
            <Progress value={(done / Math.max(1, run.items.length)) * 100} className="flex-1" />
            <span className="shrink-0 text-xs text-muted-foreground">
              {t("analyse_all.progress", { done, total: run.items.length })}
              {run.mode === "imputed" ? ` · ${t("analysis.analyse_imputed")}` : ""}
            </span>
          </div>
          <ul className="grid gap-1 sm:grid-cols-2">
            {run.items.map((x) => {
              const Icon = ICON[x.step];
              const err = x.step === "error" ? analysisErrors[x.section] : undefined;
              return (
                <li key={x.section}>
                  <button className="flex w-full items-start gap-2 rounded-md px-2 py-1 text-start hover:bg-accent" onClick={() => setPage(x.section)}>
                    <Icon
                      className={
                        "mt-0.5 size-4 shrink-0 " +
                        (x.step === "running" ? "animate-spin text-primary" : x.step === "done" ? "text-primary" : x.step === "error" ? "text-destructive" : "text-muted-foreground")
                      }
                    />
                    <span className="min-w-0">
                      <span className="font-medium">{t(`section.${x.section}`)}</span>
                      <span className="text-muted-foreground">
                        {" · "}
                        {x.step === "running" && imputing && run.mode === "imputed" && x.section !== "haplogroups"
                          ? t("analysis.imputing", { done: imputing.done, total: imputing.total })
                          : t(`analyse_all.step.${x.step}`)}
                      </span>
                      {err && <span className="block text-xs text-destructive">{t(`error.${err.code}`, { defaultValue: err.detail })}</span>}
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
          {skipped.length > 0 && (
            <div className="space-y-1 rounded-md border border-dashed p-3">
              <p className="font-medium">{t("analyse_all.skipped_title")}</p>
              <ul className="space-y-0.5">
                {skipped.map((x) => (
                  <li key={x.section}>
                    <span className="font-medium">{t(`section.${x.section}`)}</span>:{" "}
                    {x.needs?.anyOf ? t("analyse_all.needs_one_of", { list: names(x.needs) }) : t("analyse_all.needs", { list: x.needs ? names(x.needs) : "" })}
                  </li>
                ))}
              </ul>
              <Button variant="link" size="sm" className="h-auto p-0" onClick={() => setPage("bases")}>
                {t("analyse_all.to_bases")}
              </Button>
            </div>
          )}
          {!run.active && <p className="text-muted-foreground">{run.cancelled ? t("analyse_all.stopped") : t("analyse_all.finished")}</p>}
        </CardContent>
      )}
    </Card>
  );
}
