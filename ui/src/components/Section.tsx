// The skeleton every analysis page shares (Health, Medicines…): header with "Analyse" and
// "Analyse with imputation", the block shown before analysing, search, following a gene,
// tab counts and the closed sections at the bottom. Texts live under `analysis.*`.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { Crosshair, FileDown, FileUp, Loader2, Printer, RefreshCw, Search, Sparkles, X } from "lucide-react";
import { save } from "@tauri-apps/plugin-dialog";
import { api, isUiError, RELIABILITY_LEVELS, type BaseView, type Level, type Reliability } from "@/lib/api";
import { levelTabAfter } from "@/lib/levels";
import { levelKey, levelTabs, type LevelKey } from "@/components/ResultCard";
import { analysisStarted, useApp, type Mode, type Section } from "@/state";
import { Button, Card, CardContent, Input, Progress, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { NoticeBanner, NoticeText } from "@/components/Notice";
import { BaseCard } from "@/pages/Bases";
import { UpdatedBasesNote, useUpdatedBases } from "@/components/AnalysisChanges";
import { SectionDataNotice } from "@/components/SeqFile";
import { sectionData } from "@/lib/coverage";
import { ShortNote } from "@/components/ShortNote";

/// How the analysis of a section is going: running or not, the imputation progress (only
/// while its own analysis imputes), the error of its last try in the interface language,
/// and whether the imputation panel is installed.
export function useSectionRun(section: Section) {
  const { t } = useTranslation();
  const { running, analysisErrors, imputing, bases } = useApp();
  const err = analysisErrors[section];
  return {
    busy: !!running[section],
    imputing: running[section] === "imputed" ? imputing : null,
    error: err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null,
    panelReady: !!bases.find((b) => b.source.id === "imputation_panel")?.current,
  };
}

export function SectionHeader({
  title,
  subtitle,
  canAnalyse,
  busy,
  hasResults,
  highlight,
  panelReady,
  onAnalyse,
  noImputation,
}: {
  title: string;
  subtitle: string;
  canAnalyse: boolean;
  busy: boolean;
  hasResults: boolean;
  /** Databases installed since the last analysis: "Analyse" stands out. */
  highlight: boolean;
  panelReady: boolean;
  onAnalyse: (mode: Mode) => void;
  /** The section cannot use the imputation (only autosomal): no button for it, this text instead. */
  noImputation?: string;
}) {
  const { t, i18n } = useTranslation();
  const { opened, page } = useApp();
  const updated = useUpdatedBases().length > 0;
  // A file without data for this section (a mitochondrial FASTA, a BAM of one region…).
  const noData = sectionData(opened, page) === "none";
  return (
    <>
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-2xl font-semibold">{title}</h1>
          <p className="max-w-3xl text-muted-foreground">{subtitle}</p>
          {/* Asked by the jurist (20-dic-2026): in capitals and bold, also over the results and in the report. */}
          {!ORIGIN_PAGES.includes(page) && <p className="max-w-3xl text-sm font-bold">{t("notice.ask_professional")}</p>}
        </div>
        {canAnalyse && !noData && (
          <div className="no-print flex flex-wrap gap-2">
            <Button variant={!hasResults || highlight || updated ? "default" : "outline"} disabled={busy} onClick={() => onAnalyse("normal")}>
              <RefreshCw /> {t("analysis.analyse")}
            </Button>
            {!noImputation && (
            <Button
              variant="outline"
              disabled={busy || !panelReady}
              title={panelReady ? t("analysis.analyse_imputed_help") : t("analysis.need_panel")}
              onClick={() => onAnalyse("imputed")}
            >
              <Sparkles /> {t("analysis.analyse_imputed")}
            </Button>
            )}
            {hasResults && <ReportButtons title={title} />}
          </div>
        )}
      </div>
      <SectionDataNotice />
      <div className="print-only space-y-2 text-sm">
        <p>
          {t("analysis.report_for", { file: opened?.file_name ?? "" })} · {new Date().toLocaleDateString(i18n.language)}
        </p>
        <NoticeText askProfessional={false} />
      </div>
    </>
  );
}

/// Whether a print is under way right now. Components that only appear once printing has
/// started (the printed report and its charts) start from it: listening to "beforeprint"
/// after it has fired, they would think they are on screen and draw charts with no size.
let printingNow = false;
window.addEventListener("beforeprint", () => {
  printingNow = true;
});
window.addEventListener("afterprint", () => {
  printingNow = false;
});

/// True while printing or saving as PDF. The full reports are drawn only then: with
/// thousands of results they would make every page slow if they were always there, hidden.
export function usePrinting(): boolean {
  const [printing, setPrinting] = React.useState(printingNow);
  React.useEffect(() => {
    const on = () => setPrinting(true);
    const off = () => setPrinting(false);
    window.addEventListener("beforeprint", on);
    window.addEventListener("afterprint", off);
    return () => {
      window.removeEventListener("beforeprint", on);
      window.removeEventListener("afterprint", off);
    };
  }, []);
  return printing;
}

/// Long lists, 50 at a time (all of them when printing).
export function PagedList<T>({ items, render }: { items: T[]; render: (x: T) => React.ReactNode }) {
  const { t } = useTranslation();
  const [shown, setShown] = React.useState(50);
  const printing = usePrinting();
  if (items.length === 0) return <Empty />;
  const list = printing ? items : items.slice(0, shown);
  return (
    <>
      {list.map(render)}
      {!printing && items.length > shown && (
        <Button variant="outline" className="no-print w-full" onClick={() => setShown((n) => n + 50)}>
          {t("analysis.show_more", { shown, total: items.length })}
        </Button>
      )}
    </>
  );
}

/// Prepare the page for printing (draw the report, open the closed sections), run the
/// job, restore.
async function asPrinted(job: () => Promise<void>) {
  window.dispatchEvent(new Event("beforeprint"));
  // Let the report be drawn before the page is printed.
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => window.setTimeout(r, 400))));
  try {
    await job();
  } finally {
    window.dispatchEvent(new Event("afterprint"));
  }
}

/// "Save as PDF" and "Print", done by the program: the browser's print preview is a
/// separate window and closing it could close the whole program.
function ReportButtons({ title }: { title: string }) {
  const { t } = useTranslation();
  const { opened } = useApp();
  const [busy, setBusy] = React.useState(false);
  const [note, setNote] = React.useState<string | null>(null);
  const pdf = async () => {
    const day = new Date().toISOString().slice(0, 10);
    const base = (opened?.file_name ?? "").replace(/\.[^.]*$/, "");
    const path = await save({
      defaultPath: `${title} - ${base} - ${day}.pdf`.replace(/[<>:"/|?*]/g, "_"),
      filters: [{ name: "PDF", extensions: ["pdf"] }],
    });
    if (!path) return;
    setBusy(true);
    setNote(null);
    try {
      await asPrinted(() => api.savePdf(path));
      setNote(t("analysis.pdf_saved", { path }));
    } catch (e) {
      if (isUiError(e) && e.code === "unsupported") window.print();
      else setNote(t("analysis.pdf_failed"));
    } finally {
      setBusy(false);
    }
  };
  const print = async () => {
    setNote(null);
    try {
      await asPrinted(() => api.printPage());
    } catch (e) {
      if (isUiError(e) && e.code === "unsupported") window.print();
      else setNote(t("analysis.print_failed"));
    }
  };
  return (
    <>
      <Button variant="outline" disabled={busy} onClick={() => void pdf()}>
        {busy ? <Loader2 className="animate-spin" /> : <FileDown />} {t("analysis.save_pdf")}
      </Button>
      <Button variant="outline" onClick={() => void print()}>
        <Printer /> {t("analysis.print_only")}
      </Button>
      {note && <p className="w-full text-end text-xs text-muted-foreground">{note}</p>}
    </>
  );
}

/// Pages about ancestry and the past: their banner is about resemblance, not diagnosis.
const ORIGIN_PAGES: string[] = ["ancestry", "ancient", "history", "archaic", "haplogroups"];

/// Everything shown before the results: notice, missing file or databases, the choice
/// between the two analyses, progress and errors.
export function SectionIntro({
  hasResults,
  newBases,
  ready,
  needed,
  busy,
  imputing,
  panelReady,
  error,
  noImputation,
  waitingAncestry,
  hideChoice,
}: {
  hasResults: boolean;
  newBases: BaseView[];
  ready: boolean;
  needed: BaseView[];
  busy: boolean;
  imputing: { done: number; total: number } | null;
  panelReady: boolean;
  error: string | null;
  /** The section cannot use the imputation: this text replaces the choice between the two analyses. */
  noImputation?: string;
  /** Ancestry is being analysed first (step 1 of 2), because this section needs it. */
  waitingAncestry?: boolean;
  /** Leave out the card that explains the two analyses; the buttons above keep their help. */
  hideChoice?: boolean;
}) {
  const { t } = useTranslation();
  const { opened, setPage, page } = useApp();
  return (
    <>
      {/* Once analysed, the results take the space; the full notice stays in the printed report. */}
      {!hasResults && <NoticeBanner className="no-print" origins={ORIGIN_PAGES.includes(page)} />}
      {hasResults && newBases.length > 0 && (
        <p className="no-print rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">
          {t("analysis.new_bases", { list: newBases.map((b) => t(`base_name.${b.source.id}`)).join(", ") })}
        </p>
      )}
      {!opened && (
        <Card>
          <CardContent className="flex flex-col items-start gap-3 p-6">
            <p>{t("analysis.need_file")}</p>
            <Button onClick={() => setPage("home")}>
              <FileUp /> {t("home.choose")}
            </Button>
          </CardContent>
        </Card>
      )}
      {opened && !ready && (
        <div className="space-y-3">
          <p className="text-sm">{t("analysis.need_bases")}</p>
          {needed.map((b) => (
            <BaseCard key={b.source.id} b={b} compact />
          ))}
        </div>
      )}
      {opened && ready && !hasResults && !busy && !hideChoice && (
        <Card className="no-print">
          <CardContent className="space-y-2 p-6 text-sm">
            <p className="font-medium">{t("analysis.choose_title")}</p>
            <p>
              <span className="font-medium">{t("analysis.analyse")}:</span> {t("analysis.choose_normal")}
            </p>
            {noImputation ? (
              <p className="text-muted-foreground">{noImputation}</p>
            ) : (
              <>
                <p>
                  <span className="font-medium">{t("analysis.analyse_imputed")}:</span> {t("analysis.choose_imputed")}{" "}
                  {!panelReady && <span className="text-muted-foreground">{t("analysis.need_panel")}</span>}
                </p>
                <ShortNote plain short={t("analysis.choose_imputed_short")} more={t("note.how")} detail={t("analysis.choose_imputed_why")} />
              </>
            )}
          </CardContent>
        </Card>
      )}
      {busy && waitingAncestry && (
        <p className="no-print flex items-center gap-2 rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">
          <Loader2 className="size-4 shrink-0 animate-spin" /> {t("analysis.ancestry_first")}
        </p>
      )}
      {busy && imputing && (
        <Card className="no-print">
          <CardContent className="space-y-2 p-4 text-sm">
            <div className="flex items-center justify-between gap-3">
              <span className="flex items-center gap-2">
                <Loader2 className="size-4 animate-spin" />
                {t("analysis.imputing", { done: imputing.done, total: imputing.total })}
              </span>
              <Button variant="outline" size="sm" onClick={() => void api.cancelImputation()}>
                {t("bases.cancel")}
              </Button>
            </div>
            <Progress value={(imputing.done / Math.max(1, imputing.total)) * 100} />
          </CardContent>
        </Card>
      )}
      {busy && !imputing && (
        <div className="no-print flex items-center gap-2 text-muted-foreground">
          <Loader2 className="size-4 animate-spin" /> {t("analysis.analysing")} <Elapsed since={analysisStarted[page as Section]} />
          {hasResults && <span>· {t("analysis.previous_meanwhile")}</span>}
        </div>
      )}
      {error && <p className="text-destructive">{error}</p>}
      {hasResults && !busy && <UpdatedBasesNote />}
    </>
  );
}

/// Time since it appeared ("45 s", "3 min 05 s"), so a long analysis does not look stuck.
function Elapsed({ since }: { since?: number }) {
  const [start] = React.useState(() => since ?? Date.now());
  const [, tick] = React.useState(0);
  React.useEffect(() => {
    const id = window.setInterval(() => tick((n) => n + 1), 1000);
    return () => window.clearInterval(id);
  }, []);
  const s = Math.floor((Date.now() - start) / 1000);
  return <span className="tabular-nums">{s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, "0")} s`}</span>;
}

export function SearchBox({ value, onChange, placeholder }: { value: string; onChange: (v: string) => void; placeholder: string }) {
  return (
    <div className="no-print flex justify-end">
      <div className="relative w-80 max-w-full">
        <Search className="absolute start-2.5 top-2.5 size-4 text-muted-foreground" />
        <Input className="ps-8" placeholder={placeholder} value={value} onChange={(e) => onChange(e.target.value)} />
      </div>
    </div>
  );
}

/// "Following the gene X in every database" and the way to stop.
export function FollowBanner({ gene, onStop, text }: { gene: string | null; onStop: () => void; text?: string }) {
  const { t } = useTranslation();
  if (!gene) return null;
  return (
    <div className="no-print flex flex-wrap items-center gap-2 rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">
      <Crosshair className="size-4 text-primary" />
      {/* `text` replaces the wording when what is followed is not a gene (a score, a trait…). */}
      <span className="font-medium">{text ?? t("follow.following", { gene })}</span>
      <Button variant="ghost" size="sm" onClick={onStop}>
        <X /> {t("follow.stop")}
      </Button>
    </div>
  );
}

/// The level sub-tab open, for a `<Tabs value onValueChange>`: the first one with results to
/// begin with. When the counts change (a gene followed, a search, another analysis) and the
/// one open is left empty, the first one with results again (an empty "Reliable" tab showing
/// "Nothing here" while the results are in "Some doubt" looks like there are none). A tab the
/// person opens stays open while the counts stay the same. `prefer`: the tab to open first if
/// it has results (the level of the main result).
export function useLevelTab<K extends string>(tabs: readonly K[], count: (k: K) => number, prefer?: K): [K, (v: string) => void] {
  const counts = tabs.map((k) => count(k));
  const sig = tabs.map((k, i) => `${k}=${counts[i]}`).join(";");
  const [state, setState] = React.useState(() => ({ open: levelTabAfter(tabs, counts, prefer ?? null), sig }));
  let open = state.open;
  if (state.sig !== sig) {
    open = levelTabAfter(tabs, counts, state.open);
    setState({ open, sig });
  }
  return [open, (v: string) => setState({ open: v as K, sig })];
}

/// Keeps the page where it is across a choice that may open another level sub-tab by itself (a
/// zone, a model, a period under a globe). While the sub-tabs swap their content the page is
/// shorter for a moment and the browser moves its scroll up, towards the top. Call it just before
/// the change: it puts the scroll back once the page is drawn again, before it is painted.
export function keepScroll() {
  const main = document.querySelector("main");
  if (!main) return;
  const top = main.scrollTop;
  requestAnimationFrame(() => {
    if (main.scrollTop !== top) main.scrollTop = top;
  });
}

/// One row of sub-tabs: Fiable / Con dudas / Poco fiable, with their counts, on the first
/// level with results (see `useLevelTab`), or on `prefer` if it has results.
export function ReliabilityTabs({
  prefer,
  followed,
  count,
  render,
  tip,
}: {
  prefer?: Reliability;
  followed: boolean;
  count: (r: Reliability) => number;
  render: (r: Reliability) => React.ReactNode;
  /** What each level means here, on hover. */
  tip?: (r: Reliability) => string;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useLevelTab(RELIABILITY_LEVELS, count, prefer);
  return (
    <Tabs value={open} onValueChange={setOpen}>
      <TabsList className="no-print">
        {RELIABILITY_LEVELS.map((r) => {
          const n = count(r);
          return (
            <TabsTrigger key={r} value={r} tip={tip ? tip(r) : t(`tip.level_tab.${r}`)}>
              <Hl on={followed && n > 0}>{t(`reliability.${r}`)}</Hl> <Count n={n} />
            </TabsTrigger>
          );
        })}
      </TabsList>
      {RELIABILITY_LEVELS.map((r) => (
        <TabsContent key={r} value={r} className="space-y-3">
          {/* Not both: a `PagedList` in `render` shows its own "Nothing here". */}
          {count(r) === 0 ? <Empty /> : render(r)}
        </TabsContent>
      ))}
    </Tabs>
  );
}

/// Sub-tabs by level for items that may have none: Fiable / Con dudas / Poco fiable, and
/// "Unrated" when some item has no level, on the first level with results (see `useLevelTab`).
/// When no item has a level (no database classifies them), one list without tabs, as in
/// Blood groups. `render` draws the items at a level, "Nothing here" included.
export function LevelTabs({
  levels,
  followed,
  render,
  tip,
}: {
  /** The level of each item shown. */
  levels: Level[];
  followed: boolean;
  render: (k: LevelKey) => React.ReactNode;
  /** What each tab means here, on hover. */
  tip?: (k: LevelKey) => string;
}) {
  const { t } = useTranslation();
  const tabs = levelTabs(levels);
  const count = (k: LevelKey) => levels.filter((l) => levelKey(l) === k).length;
  const [open, setOpen] = useLevelTab(tabs.length ? tabs : (["none"] as LevelKey[]), count);
  if (tabs.length === 0) return <>{render("none")}</>;
  return (
    <Tabs value={open} onValueChange={setOpen}>
      <TabsList className="no-print">
        {tabs.map((k) => {
          const n = count(k);
          return (
            <TabsTrigger key={k} value={k} tip={tip ? tip(k) : t(`tip.level_tab.${k}`)}>
              <Hl on={followed && n > 0}>{t(`reliability.${k}`)}</Hl> <Count n={n} />
            </TabsTrigger>
          );
        })}
      </TabsList>
      {tabs.map((k) => (
        <TabsContent key={k} value={k} className="space-y-3">
          {render(k)}
        </TabsContent>
      ))}
    </Tabs>
  );
}

/// Tab name in yellow when the followed gene has results there.
export function Hl({ on, children }: { on: boolean; children: React.ReactNode }) {
  return <span className={on ? "text-yellow-600 dark:text-yellow-300" : undefined}>{children}</span>;
}

/// Result count on a tab: yellow digits, zero without colour.
export function Count({ n }: { n: number }) {
  return <span className={n > 0 ? "ms-1 text-yellow-600 dark:text-yellow-300" : "ms-1 text-muted-foreground"}>{n}</span>;
}

/// A section closed by default, at the bottom of the page; open when printing.
export function Fold({ title, children }: { title: string; children: React.ReactNode }) {
  const ref = React.useRef<HTMLDetailsElement>(null);
  React.useEffect(() => {
    const open = () => ref.current?.setAttribute("open", "");
    window.addEventListener("beforeprint", open);
    return () => window.removeEventListener("beforeprint", open);
  }, []);
  return (
    <details ref={ref} className="print-break group rounded-xl border bg-card text-card-foreground shadow-sm">
      <summary className="flex cursor-pointer list-none items-center justify-between gap-3 p-5 font-semibold">
        {title}
        <span className="no-print text-muted-foreground transition-transform group-open:rotate-180">▾</span>
      </summary>
      <div className="-mt-3">{children}</div>
    </details>
  );
}

/// A tab whose database is not installed: what it would add (when given), "press Analyse
/// again" and its download card.
export function NeedBase({ id, adds }: { id: string; adds?: string }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === id);
  return (
    <>
      {adds && <p className="text-sm">{adds}</p>}
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

/// One database in "What each database adds": its name (its description as tooltip), the
/// version used and what it did in this section.
export function BaseUsedLine({ id, version, name, role }: { id: string; version: string; name?: React.ReactNode; role: React.ReactNode }) {
  const { t } = useTranslation();
  return (
    <p>
      <Tip text={baseTip(t, id)}>
        <span className="font-medium">{name ?? t(`base_name.${id}`)}</span>
      </Tip>{" "}
      <span className="text-muted-foreground">({version})</span>
      {": "}
      {role}
    </p>
  );
}

/// Optional databases this section would use and are not installed, with the way to them.
export function OptionalMissing({ ids }: { ids: string[] }) {
  const { t } = useTranslation();
  const { setPage } = useApp();
  if (ids.length === 0) return null;
  return (
    <p className="no-print text-muted-foreground">
      {t("health.optional_missing", { list: ids.map((id) => t(`base_name.${id}`)).join(", ") })}{" "}
      <Button variant="link" size="sm" className="h-auto" onClick={() => setPage("bases")}>
        {t("nav.bases")}
      </Button>
    </p>
  );
}

export function Empty() {
  const { t } = useTranslation();
  return <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">{t("analysis.empty")}</p>;
}
