import * as React from "react";
import i18n from "i18next";
import {
  api,
  isUiError,
  REPORT_VERSION,
  type AncestryReport,
  type AncientReport,
  type ArchaicReport,
  type BaseProgress,
  type BaseView,
  type DrugsReport,
  type ExtrasReport,
  type HaploReport,
  type HealthReport,
  type HistoryReport,
  type Latest,
  type Localized,
  type Opened,
  type PolygenicReport,
  type Settings,
  type TraitsReport,
} from "@/lib/api";
import { familyApi, type FamilyFile, type FamilyReport } from "@/lib/familyApi";
import { needsRelocalize, relocalize, type RelocalizedSection } from "@/lib/relocalize";
import { historyWithoutEyeColour, traitsWithoutEyeColour } from "@/lib/eyeColour";
import { useVaultTick } from "@/lib/vault";

export type Page = "home" | "health" | "drugs" | "bases" | "settings" | "guide" | "credits" | "terms" | "privacy" | "polygenic" | "extras" | "archaic" | "traits" | "haplogroups" | "ancient" | "ancestry" | "history" | "family";
export type Section = "health" | "drugs" | "polygenic" | "extras" | "archaic" | "traits" | "haplogroups" | "ancient" | "ancestry" | "history" | "family";

/// When the analysis of each section now running started: the "Analysing… N s" counter counts
/// from here, not from when its page was opened (it may start while another page is shown).
export const analysisStarted: Partial<Record<Section, number>> = {};

export type Mode = "normal" | "imputed";

/// A reference region chosen by the person, and the region of their Ancestry it was chosen
/// against (a different Ancestry region makes the choice lapse).
export interface RegionChoiceState {
  region: string;
  base: string | null;
}

/// Sections whose reference region comes from your Ancestry: Ancestry is analysed before them.
export const NEEDS_ANCESTRY: readonly Section[] = ["history", "ancient"];
/// An analysis that failed: error code and technical detail.
export interface AnalysisError {
  code: string;
  detail: string;
}

interface AppState {
  settings: Settings | null;
  reloadSettings: () => Promise<void>;
  opened: Opened | null;
  setOpened: (o: Opened | null) => void;
  bases: BaseView[];
  reloadBases: () => Promise<void>;
  progress: Record<string, BaseProgress>;
  latest: Record<string, Latest>;
  checkingUpdates: boolean;
  checkUpdates: () => Promise<void>;
  /// «Download all» / «Update all» running: the list and which one is going now.
  bulk: { ids: string[]; i: number } | null;
  bulkErrors: string[];
  /// Each item with the version installed when it was asked for (null: not installed).
  runAll: (items: { id: string; from: string | null }[]) => Promise<void>;
  stopAll: () => Promise<void>;
  page: Page;
  setPage: (p: Page) => void;
  health: HealthReport | null;
  drugs: DrugsReport | null;
  polygenic: PolygenicReport | null;
  archaic: ArchaicReport | null;
  traits: TraitsReport | null;
  haplogroups: HaploReport | null;
  ancient: AncientReport | null;
  ancestry: AncestryReport | null;
  /// Kind of analysis the ancestry results come from.
  ancestryMode: Mode;
  history: HistoryReport | null;
  /// Reference region chosen in Your traits in history and Ancient populations (null = the
  /// one of your Ancestry); kept across pages and with the saved analysis.
  regionChoice: RegionChoiceState | null;
  setRegionChoice: (c: RegionChoiceState | null) => void;
  /// Kind of analysis wanted on the Health page.
  healthMode: Mode;
  /// Delete the kept analysis and the results on screen; the file stays open.
  forgetAnalysis: () => Promise<void>;
  /// Analyses run here, not in the pages: several at once, and they go on while the
  /// person looks at another page.
  /// Resolves when the analysis ends (it never rejects), with how it ended. With `file` (a
  /// `fileId`), nothing is analysed if another file was opened since.
  analyse: (section: Section, mode: Mode, file?: number) => Promise<Outcome>;
  /// Changes when another file is opened or the kept analysis is deleted: the results of an
  /// analysis started before are dropped.
  fileId: number;
  running: Partial<Record<Section, Mode>>;
  /// Sections waiting for the Ancestry analysis they need, before their own.
  waitingAncestry: Partial<Record<Section, true>>;
  analysisErrors: Partial<Record<Section, AnalysisError>>;
  /// Chromosomes deduced so far, while an imputation runs.
  imputing: { done: number; total: number } | null;
  extras: ExtrasReport | null;
  extrasMode: Mode;
  /// Files of other people loaded besides yours (Family and partner, and Extras), in memory;
  /// kept with the saved analysis (where they are, names and roles).
  familyFiles: FamilyFile[];
  setFamilyFiles: (f: FamilyFile[]) => void;
  /// The report (named like the section: pages read `app[page]`).
  family: FamilyReport | null;
  familyMode: Mode;
  /// The last automatic save of the analysis failed (disk full, vault locked…); null once one
  /// works again.
  saveError: AnalysisError | null;
}

/// How an analysis ended.
export type Outcome = "done" | "error" | "cancelled";

// Kept on window so a hot reload of this file during development reuses the same context
// instead of leaving the components with a provider they cannot see.
const holder = window as unknown as { __odnaCtx?: React.Context<AppState | null> };
const Ctx = (holder.__odnaCtx ??= React.createContext<AppState | null>(null));

export function useApp(): AppState {
  const v = React.useContext(Ctx);
  if (!v) throw new Error("no app state");
  return v;
}

/// True when the source has a newer release than the one installed.
export function hasUpdate(b: BaseView, latest: Record<string, Latest>): boolean {
  const l = latest[b.source.id]?.latest;
  return !!(b.installed && l && l !== b.installed.version);
}

export function AppProvider({ children }: { children: React.ReactNode }) {
  const [settings, setSettings] = React.useState<Settings | null>(null);
  const [opened, setOpenedRaw] = React.useState<Opened | null>(null);
  const [bases, setBases] = React.useState<BaseView[]>([]);
  const [progress, setProgress] = React.useState<Record<string, BaseProgress>>({});
  const [latest, setLatest] = React.useState<Record<string, Latest>>({});
  const [checkingUpdates, setChecking] = React.useState(false);
  const [page, setPage] = React.useState<Page>("home");
  const [health, setHealth] = React.useState<HealthReport | null>(null);
  const [drugs, setDrugs] = React.useState<DrugsReport | null>(null);
  const [polygenic, setPolygenic] = React.useState<PolygenicReport | null>(null);
  const [archaic, setArchaic] = React.useState<ArchaicReport | null>(null);
  const [traits, setTraits] = React.useState<TraitsReport | null>(null);
  const [haplogroups, setHaplogroups] = React.useState<HaploReport | null>(null);
  const [ancient, setAncient] = React.useState<AncientReport | null>(null);
  const [ancestry, setAncestry] = React.useState<AncestryReport | null>(null);
  const [ancestryMode, setAncestryMode] = React.useState<Mode>("normal");
  const [history, setHistory] = React.useState<HistoryReport | null>(null);
  const [regionChoice, setRegionChoice] = React.useState<RegionChoiceState | null>(null);
  const [healthMode, setHealthMode] = React.useState<Mode>("normal");
  const [running, setRunning] = React.useState<Partial<Record<Section, Mode>>>({});
  const [waitingAncestry, setWaitingAncestry] = React.useState<Partial<Record<Section, true>>>({});
  const [analysisErrors, setAnalysisErrors] = React.useState<Partial<Record<Section, AnalysisError>>>({});
  const [imputing, setImputing] = React.useState<{ done: number; total: number } | null>(null);
  const [extras, setExtras] = React.useState<ExtrasReport | null>(null);
  const [extrasMode, setExtrasMode] = React.useState<Mode>("normal");
  const [familyFiles, setFamilyFiles] = React.useState<FamilyFile[]>([]);
  const [family, setFamily] = React.useState<FamilyReport | null>(null);
  const [familyMode, setFamilyMode] = React.useState<Mode>("normal");
  const [saveError, setSaveError] = React.useState<AnalysisError | null>(null);

  const reloadSettings = React.useCallback(async () => setSettings(await api.getSettings()), []);
  const basesJson = React.useRef("");
  const reloadBases = React.useCallback(async () => {
    const b = await api.listBases();
    const json = JSON.stringify(b);
    if (json === basesJson.current) return;
    basesJson.current = json;
    basesRef.current = b;
    setBases(b);
  }, []);
  // «Download all» / «Update all»: kept here so that it survives leaving the Databases page and
  // only one runs at a time (decided by the author, 25-nov).
  const basesRef = React.useRef<BaseView[]>([]);
  const [bulk, setBulk] = React.useState<{ ids: string[]; i: number } | null>(null);
  const [bulkErrors, setBulkErrors] = React.useState<string[]>([]);
  const bulkStop = React.useRef(false);
  const bulkRunning = React.useRef(false);
  const bulkCurrent = React.useRef<string | null>(null);
  const runAll = React.useCallback(
    async (items: { id: string; from: string | null }[]) => {
      if (bulkRunning.current) return;
      bulkRunning.current = true;
      bulkStop.current = false;
      setBulkErrors([]);
      const ids = items.map((x) => x.id);
      const errors: string[] = [];
      try {
        for (let i = 0; i < items.length && !bulkStop.current; i++) {
          const { id, from } = items[i];
          // Installed or updated meanwhile from its own card, or being fetched: leave it.
          const now = basesRef.current.find((b) => b.source.id === id);
          if (now && ((now.installed?.version ?? null) !== from || now.busy || now.background)) continue;
          setBulk({ ids, i });
          bulkCurrent.current = id;
          try {
            await api.installBase(id);
          } catch (e) {
            if (!(isUiError(e) && (e.code === "cancelled" || e.code === "busy"))) errors.push(id);
          }
          await reloadBases().catch(() => {});
        }
      } finally {
        bulkRunning.current = false;
        bulkCurrent.current = null;
        setBulk(null);
        setBulkErrors(errors);
      }
    },
    [reloadBases],
  );
  const stopAll = React.useCallback(async () => {
    bulkStop.current = true;
    const id = bulkCurrent.current;
    if (id) await api.cancelBase(id).catch(() => {});
  }, []);
  const checkUpdates = React.useCallback(async () => {
    setChecking(true);
    try {
      const r = await api.checkUpdates();
      setLatest(Object.fromEntries(r.map((x) => [x.id, x])));
    } finally {
      setChecking(false);
    }
  }, []);
  const runningRef = React.useRef<Partial<Record<Section, Mode>>>({});
  const jobs = React.useRef<Partial<Record<Section, Promise<unknown>>>>({});
  const outcomes = React.useRef<Partial<Record<Section, Promise<Outcome>>>>({});
  // Changes when another file is opened or the kept analysis is deleted. Each analysis notes it
  // when it starts and, if it changed meanwhile, drops its result when it ends: otherwise the
  // results of the previous file would be shown, and kept, as those of the new one.
  const fileGen = React.useRef(0);
  const [fileId, setFileId] = React.useState(0);
  // The results on screen go, both when another file is opened and when the kept analysis is
  // deleted (every setter used here is stable).
  const clearResults = () => {
    fileGen.current += 1;
    setFileId(fileGen.current);
    // The analyses under way end on their own and are dropped: the sections are free at once.
    runningRef.current = {};
    jobs.current = {};
    outcomes.current = {};
    setRunning({});
    setWaitingAncestry({});
    setImputing(null);
    setHealth(null);
    setDrugs(null);
    setPolygenic(null);
    setArchaic(null);
    setTraits(null);
    setHaplogroups(null);
    setAncient(null);
    setAncestry(null);
    setAncestryMode("normal");
    setHistory(null);
    setRegionChoice(null);
    setHealthMode("normal");
    setExtras(null);
    setExtrasMode("normal");
    setFamily(null);
    setFamilyMode("normal");
    setAnalysisErrors({});
  };
  const setOpened = React.useCallback((o: Opened | null) => {
    setOpenedRaw(o);
    clearResults();
    // Another file or none: the other people's files were the relatives of the previous one, so
    // they go too (decided by the author, 9-dic; `open_dna` forgets them on the Rust side).
    setFamilyFiles([]);
  }, []);

  // Sections whose reference region comes from your Ancestry: if there is no Ancestry result,
  // pressing "Analyse" in them analyses Ancestry first (or waits for the one running), then the
  // section. If Ancestry fails (e.g. its databases are missing), the section goes on without it.
  const ancestryRef = React.useRef<AncestryReport | null>(null);
  ancestryRef.current = ancestry;

  const analyse = React.useCallback(function start(section: Section, mode: Mode, file?: number): Promise<Outcome> {
    // Asked for a file that is no longer the open one (e.g. by «Analyse everything»).
    if (file !== undefined && file !== fileGen.current) return Promise.resolve("cancelled");
    const gen = fileGen.current;
    const stale = () => fileGen.current !== gen;
    const now = runningRef.current[section];
    if (now) {
      const pending = outcomes.current[section] ?? Promise.resolve<Outcome>("done");
      // The same analysis is already under way; the other kind (normal or imputed) goes after it.
      return now === mode ? pending : pending.then(() => start(section, mode, gen));
    }
    const imputed = mode === "imputed";
    const lang = i18n.language;
    runningRef.current = { ...runningRef.current, [section]: mode };
    analysisStarted[section] = Date.now();
    setRunning(runningRef.current);
    setAnalysisErrors((e) => ({ ...e, [section]: undefined }));
    // The previous result stays on screen while the section is analysed again, and stays if the
    // new analysis fails or is cancelled: it is replaced only by the new one (with its mode).
    // The imputation progress appears with its first event: with the imputation already done
    // for this file none comes, and a bar at 0 with a "Cancel" that does nothing would show.
    const run: Record<Section, () => Promise<unknown>> = {
      health: () => api.analyseHealth(lang, imputed),
      drugs: () => api.analyseDrugs(lang, imputed),
      polygenic: () => api.analysePolygenic(lang, imputed),
      extras: () => api.analyseExtras(lang, imputed),
      archaic: () => api.analyseArchaic(lang, imputed),
      traits: () => api.analyseTraits(lang, imputed),
      // Mitochondria and Y only: the imputation has nothing to add there.
      haplogroups: () => api.analyseHaplogroups(lang),
      ancient: () => api.analyseAncient(imputed),
      ancestry: () => api.analyseAncestry(lang, imputed),
      history: () => api.analyseHistory(lang, imputed),
      family: () => familyApi.analyse(lang, imputed),
    };
    let before: Promise<unknown> = Promise.resolve();
    if (NEEDS_ANCESTRY.includes(section) && !ancestryRef.current) {
      if (!jobs.current.ancestry) start("ancestry", mode, gen);
      setWaitingAncestry((w) => ({ ...w, [section]: true }));
      before = (jobs.current.ancestry ?? Promise.resolve())
        .catch(() => undefined)
        .finally(() =>
          !stale() &&
          setWaitingAncestry((w) => {
            const next = { ...w };
            delete next[section];
            return next;
          }),
        );
    }
    const job = before.then(() => {
      // Another file was opened while this one waited for Ancestry: it is not analysed.
      if (stale()) throw { code: "cancelled", detail: "" };
      return run[section]();
    });
    jobs.current[section] = job;
    const outcome: Promise<Outcome> = job
      .then((res): Outcome => {
        if (stale()) return "cancelled";
        // The language of the analysis: its texts follow the language chosen later
        // (lib/relocalize.ts), also when it was changed while this analysis ran.
        if (res && typeof res === "object") (res as Localized).lang = lang;
        // Sections analysed next (History, Ancient) must see it before the next render.
        if (section === "ancestry") ancestryRef.current = res as AncestryReport;
        if (section === "health") setHealthMode(mode);
        else if (section === "extras") setExtrasMode(mode);
        else if (section === "ancestry") setAncestryMode(mode);
        else if (section === "family") setFamilyMode(mode);
        if (section === "health") setHealth(res as HealthReport);
        else if (section === "polygenic") setPolygenic(res as PolygenicReport);
        else if (section === "extras") setExtras(res as ExtrasReport);
        else if (section === "archaic") setArchaic(res as ArchaicReport);
        else if (section === "traits") setTraits(res as TraitsReport);
        else if (section === "haplogroups") setHaplogroups(res as HaploReport);
        else if (section === "ancient") setAncient(res as AncientReport);
        else if (section === "ancestry") setAncestry(res as AncestryReport);
        else if (section === "history") setHistory(res as HistoryReport);
        else if (section === "family") setFamily(res as FamilyReport);
        else setDrugs(res as DrugsReport);
        return "done";
      })
      .catch((e): Outcome => {
        if (stale() || (isUiError(e) && e.code === "cancelled")) return "cancelled";
        setAnalysisErrors((x) => ({ ...x, [section]: isUiError(e) ? { code: e.code, detail: e.detail } : { code: "analysis", detail: String(e) } }));
        return "error";
      })
      .finally(() => {
        // Dropped with its file: the section may already be analysing the new one.
        if (stale()) return;
        delete jobs.current[section];
        delete outcomes.current[section];
        const next = { ...runningRef.current };
        delete next[section];
        runningRef.current = next;
        setRunning(next);
        if (!Object.values(next).includes("imputed")) setImputing(null);
      });
    outcomes.current[section] = outcome;
    return outcome;
  }, []);

  // Progress of the imputation, shared by every analysis that waits for it (none waits for
  // one that goes on for a file no longer open).
  React.useEffect(() => {
    const un = api.onImputeProgress((p) => {
      // Once every chromosome is done there is nothing left to cancel: the analysis goes on.
      if (Object.values(runningRef.current).includes("imputed")) setImputing(p.done < p.total ? p : null);
    });
    return () => {
      void un.then((f) => f());
    };
  }, []);

  // The kept analysis is restored once, before anything is saved again.
  const restored = React.useRef(false);
  const vaultTick = useVaultTick();
  React.useEffect(() => {
    void (async () => {
      const s = await api.getSettings();
      setSettings(s);
      try {
        const saved = s.keep_analysis ? await api.loadAnalysis() : null;
        if (saved?.opened && saved.version === 1) {
          let o: Opened;
          try {
            o = await api.openDna(saved.opened.path, saved.opened.reference);
          } catch {
            o = { ...saved.opened, missing: true };
          }
          setOpenedRaw(o);
          // What was analysed stays analysed, whatever the language or the program version:
          // it only goes when the person deletes it or opens another file (decided by the
          // author). Reports must therefore stay readable when they gain fields.
          // Saved before each result knew its language: that of the saved analysis, which may
          // be the one chosen after analysing; its texts are put once in the language of now
          // (`text_lang` empty: unknown).
          const old = <T extends Localized>(r: T | null | undefined): T | null =>
            !r ? null : r.lang ? r : { ...r, lang: saved.lang, text_lang: "", legacy: true };
          setHealth(old(saved.health));
          setDrugs(old(saved.drugs));
          setPolygenic(old(saved.polygenic));
          setArchaic(old(saved.archaic));
          // Without the eye colour of analyses saved before it was removed (lib/eyeColour.ts).
          setTraits(traitsWithoutEyeColour(old(saved.traits)));
          setHaplogroups(old(saved.haplogroups));
          setAncient(saved.ancient ?? null);
          setAncestry(saved.ancestry ?? null);
          setAncestryMode(saved.ancestryMode ?? "normal");
          setHistory(historyWithoutEyeColour(old(saved.history)));
          setRegionChoice(saved.region ?? null);
          setHealthMode(saved.healthMode ?? "normal");
          setExtras(old(saved.extras));
          setExtrasMode(saved.extrasMode ?? "normal");
          // The other people's files are opened again from where they were, with the same ids
          // (their results point to them); one that is no longer there stays listed as missing.
          if (saved.family) {
            const files: FamilyFile[] = [];
            for (const f of saved.family.files) {
              try {
                files.push(await familyApi.add(f.path, f.role, f.label, f.id));
              } catch {
                files.push({ ...f, missing: true });
              }
            }
            setFamilyFiles(files);
            setFamily(old(saved.family.report));
            setFamilyMode(saved.family.mode ?? "normal");
          }
        }
      } finally {
        restored.current = true;
      }
      await reloadBases();
      // New versions are looked for only when the person asks (decided by the author, 25-nov).
    })();
    const un = api.onBaseProgress((p) => {
      setProgress((old) => ({ ...old, [p.id]: p }));
      if (p.phase === "done" || p.phase === "error" || p.phase === "cancelled") {
        // The Health page offers "Analyse again"; it does not change under the reader's eyes.
        void reloadBases();
      }
    });
    // Databases can also be installed by the background downloader: look again regularly.
    const timer = window.setInterval(() => void reloadBases().catch(() => {}), 5000);
    return () => {
      window.clearInterval(timer);
      void un.then((f) => f());
    };
  }, [reloadBases]);

  // The results in the language chosen: what was analysed stays analysed (decided by the
  // author); only its texts change language, from what each result keeps (lib/relocalize.ts).
  // Also for a result that ends after the language was changed, and for the saved ones.
  const [uiLang, setUiLang] = React.useState(i18n.language);
  React.useEffect(() => {
    const changed = (l: string) => setUiLang(l);
    i18n.on("languageChanged", changed);
    return () => i18n.off("languageChanged", changed);
  }, []);
  // Each result object being put into a language, with that language: asked only once.
  const relocalizing = React.useRef(new WeakMap<object, string>());
  React.useEffect(() => {
    const put = <T extends Localized>(section: RelocalizedSection, r: T | null, set: React.Dispatch<React.SetStateAction<T | null>>) => {
      if (!r || !needsRelocalize(r, uiLang) || relocalizing.current.get(r) === uiLang) return;
      relocalizing.current.set(r, uiLang);
      relocalize(section, r, uiLang).then(
        // Only over the same result, and if the language is still that one.
        (next) => i18n.language === uiLang && set((prev) => (prev === r ? next : prev)),
        (e) => console.error(`relocalize ${section}`, e),
      );
    };
    put("health", health, setHealth);
    put("drugs", drugs, setDrugs);
    put("polygenic", polygenic, setPolygenic);
    put("extras", extras, setExtras);
    put("archaic", archaic, setArchaic);
    put("traits", traits, setTraits);
    put("haplogroups", haplogroups, setHaplogroups);
    put("history", history, setHistory);
    put("family", family, setFamily);
  }, [uiLang, health, drugs, polygenic, extras, archaic, traits, haplogroups, history, family]);

  // Keep the analysis on disk while the person wants it, a moment after each change.
  React.useEffect(() => {
    if (!settings?.keep_analysis) setSaveError(null);
    if (!restored.current || !settings?.keep_analysis || !opened) return;
    const id = window.setTimeout(() => {
      const familySaved = { files: familyFiles.map(({ missing: _, ...f }) => f), report: family, mode: familyMode };
      api
        .saveAnalysis({ version: 1, reports: REPORT_VERSION, lang: i18n.language, opened, health, healthMode, drugs, polygenic, extras, extrasMode, archaic, traits, haplogroups, ancient, ancestry, ancestryMode, history, region: regionChoice, family: familySaved })
        .then(() => setSaveError(null))
        .catch((e) => setSaveError(isUiError(e) ? { code: e.code, detail: e.detail } : { code: "unknown", detail: String(e) }));
    }, 800);
    return () => window.clearTimeout(id);
  }, [settings?.keep_analysis, vaultTick, opened, health, healthMode, drugs, polygenic, extras, extrasMode, archaic, traits, haplogroups, ancient, ancestry, ancestryMode, history, regionChoice, familyFiles, family, familyMode]);

  const forgetAnalysis = React.useCallback(async () => {
    await api.clearAnalysis();
    clearResults();
  }, []);

  const value: AppState = {
    settings,
    reloadSettings,
    opened,
    setOpened,
    bases,
    reloadBases,
    progress,
    latest,
    checkingUpdates,
    checkUpdates,
    bulk,
    bulkErrors,
    runAll,
    stopAll,
    page,
    setPage,
    health,
    drugs,
    polygenic,
    archaic,
    traits,
    haplogroups,
    ancient,
    ancestry,
    ancestryMode,
    history,
    regionChoice,
    setRegionChoice,
    healthMode,
    forgetAnalysis,
    analyse,
    fileId,
    running,
    waitingAncestry,
    analysisErrors,
    imputing,
    extras,
    extrasMode,
    familyFiles,
    setFamilyFiles,
    family,
    familyMode,
    saveError,
  };
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}
