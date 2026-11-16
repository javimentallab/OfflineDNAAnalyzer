import * as React from "react";
import i18n from "i18next";
import { api, REPORT_VERSION, type BaseProgress, type BaseView, type DrugsReport, type HealthReport, type Latest, type Opened, type Settings } from "@/lib/api";

export type Page = "home" | "health" | "drugs" | "bases" | "settings" | "guide";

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
  page: Page;
  setPage: (p: Page) => void;
  health: HealthReport | null;
  setHealth: (h: HealthReport | null) => void;
  drugs: DrugsReport | null;
  setDrugs: (d: DrugsReport | null) => void;
  /// Kind of analysis wanted on the Health page.
  healthMode: "normal" | "imputed";
  setHealthMode: (m: "normal" | "imputed") => void;
  /// Delete the kept analysis and the results on screen; the file stays open.
  forgetAnalysis: () => Promise<void>;
}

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
  const [healthMode, setHealthMode] = React.useState<"normal" | "imputed">("normal");

  const reloadSettings = React.useCallback(async () => setSettings(await api.getSettings()), []);
  const reloadBases = React.useCallback(async () => setBases(await api.listBases()), []);
  const checkUpdates = React.useCallback(async () => {
    setChecking(true);
    try {
      const r = await api.checkUpdates();
      setLatest(Object.fromEntries(r.map((x) => [x.id, x])));
    } finally {
      setChecking(false);
    }
  }, []);
  const setOpened = React.useCallback((o: Opened | null) => {
    setOpenedRaw(o);
    setHealth(null);
    setDrugs(null);
    setHealthMode("normal");
  }, []);

  // The kept analysis is restored once, before anything is saved again.
  const restored = React.useRef(false);
  React.useEffect(() => {
    void (async () => {
      const s = await api.getSettings();
      setSettings(s);
      try {
        const saved = s.keep_analysis ? await api.loadAnalysis() : null;
        if (saved?.opened && saved.version === 1) {
          let o: Opened;
          try {
            o = await api.openDna(saved.opened.path);
          } catch {
            o = { ...saved.opened, missing: true };
          }
          setOpenedRaw(o);
          // Results from another language or an older version of the program are not shown:
          // the file stays open and "Analyse" makes them again.
          const usable = saved.lang === i18n.language && saved.reports === REPORT_VERSION;
          setHealth(usable ? saved.health : null);
          setDrugs(usable ? saved.drugs : null);
          setHealthMode(saved.healthMode ?? "normal");
        }
      } finally {
        restored.current = true;
      }
      await reloadBases();
      if (s.check_updates_on_start && s.notice_accepted) void checkUpdates().catch(() => {});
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
  }, [reloadBases, checkUpdates]);

  // Keep the analysis on disk while the person wants it, a moment after each change.
  React.useEffect(() => {
    if (!restored.current || !settings?.keep_analysis || !opened) return;
    const id = window.setTimeout(() => {
      void api.saveAnalysis({ version: 1, reports: REPORT_VERSION, lang: i18n.language, opened, health, healthMode, drugs }).catch(() => {});
    }, 800);
    return () => window.clearTimeout(id);
  }, [settings?.keep_analysis, opened, health, healthMode, drugs]);

  const forgetAnalysis = React.useCallback(async () => {
    await api.clearAnalysis();
    setHealth(null);
    setDrugs(null);
    setHealthMode("normal");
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
    page,
    setPage,
    health,
    setHealth,
    drugs,
    setDrugs,
    healthMode,
    setHealthMode,
    forgetAnalysis,
  };
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}
