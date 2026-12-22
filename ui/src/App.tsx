import * as React from "react";
import { Trans, useTranslation } from "react-i18next";
import {
  Activity,
  BookOpen,
  Database,
  Dna,
  FlaskConical,
  Footprints,
  Globe2,
  HeartHandshake,
  History,
  Home,
  Landmark,
  LineChart,
  Pill,
  Settings as SettingsIcon,
  Sparkles,
  Users,
  WifiOff,
} from "lucide-react";
import i18n, { available, direction, systemLanguage } from "@/i18n";
import { watchLtrBlocks } from "@/lib/bidi";
import { api, isUiError } from "@/lib/api";
import { cn } from "@/lib/utils";
import { hasUpdate, useApp, type Page } from "@/state";
import { Badge, Button, Dialog } from "@/components/ui";
import { NoticeText } from "@/components/Notice";
import { LegalPage, LegalText, type LegalDoc } from "@/components/Legal";
import { LanguageSelect } from "@/components/LanguageSelect";
import { ErrorBoundary } from "@/components/ErrorBoundary";
import HomePage from "@/pages/Home";
import HealthPage from "@/pages/Health";
import DrugsPage from "@/pages/Drugs";
import ArchaicPage from "@/pages/Archaic";
import HaplogroupsPage from "@/pages/Haplogroups";
import BasesPage from "@/pages/Bases";
import SettingsPage from "@/pages/Settings";
import GuidePage from "@/pages/Guide";
import CreditsPage from "@/pages/Credits";
import PolygenicPage from "@/pages/Polygenic";
import ExtrasPage from "@/pages/Extras";
import TraitsPage from "@/pages/Traits";
import AncientPage from "@/pages/Ancient";
import AncestryPage from "@/pages/Ancestry";
import HistoryPage from "@/pages/History";
import FamilyPage from "@/pages/Family";

/// The ten sections; only the ones with `page` are available yet. Ancestry goes first: other
/// sections take your reference region from it (and analyse it first if it is not done).
const SECTIONS: { key: string; icon: React.ElementType; page?: Page }[] = [
  { key: "ancestry", icon: Globe2, page: "ancestry" },
  { key: "health", icon: Activity, page: "health" },
  { key: "drugs", icon: Pill, page: "drugs" },
  { key: "polygenic", icon: LineChart, page: "polygenic" },
  { key: "traits", icon: Sparkles, page: "traits" },
  { key: "ancient", icon: Landmark, page: "ancient" },
  { key: "history", icon: History, page: "history" },
  { key: "archaic", icon: Footprints, page: "archaic" },
  { key: "haplogroups", icon: Users, page: "haplogroups" },
  // «Extras» last (decided by the author, 25-nov).
  { key: "family", icon: HeartHandshake, page: "family" },
  { key: "extras", icon: FlaskConical, page: "extras" },
];

export default function App() {
  const { t } = useTranslation();
  const { settings, reloadSettings, page, setPage, bases, latest, opened, saveError } = useApp();
  const mainRef = React.useRef<HTMLElement>(null);
  const [noticeError, setNoticeError] = React.useState<string | null>(null);
  // The terms or the privacy policy, opened from the notice without leaving it.
  const [noticeDoc, setNoticeDoc] = React.useState<LegalDoc | null>(null);
  const errorText = (e: unknown) => (isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));

  // Every page opens at its top: the scroll of the page left behind is not the new one's.
  React.useLayoutEffect(() => {
    mainRef.current?.scrollTo(0, 0);
  }, [page]);

  React.useEffect(() => {
    if (!settings) return;
    // A language the program no longer has (Catalan, Galician and Basque until 16-dic): the system's.
    const lng = available.some((l) => l.code === settings.language) ? settings.language : systemLanguage();
    if (i18n.language !== lng) void i18n.changeLanguage(lng);
  }, [settings]);

  React.useEffect(() => {
    document.documentElement.lang = i18n.language;
    document.documentElement.dir = direction(i18n.language);
  });

  // Right-to-left pages: the paragraphs still in English read left to right (see lib/bidi.ts).
  const rtl = direction(i18n.language) === "rtl";
  React.useEffect(() => {
    if (!rtl) return;
    return watchLtrBlocks(document.body);
  }, [rtl]);

  if (!settings) return null;
  const updates = bases.filter((b) => hasUpdate(b, latest)).length;

  const nav = (p: Page, label: string, Icon: React.ElementType, extra?: React.ReactNode) => (
    <button
      key={p}
      onClick={() => setPage(p)}
      className={cn(
        // Compact (9-dic): the whole menu fits a laptop or a maximised window without scrolling,
        // so «Databases» and its notice of new versions stay in sight.
        "flex w-full items-center gap-3 rounded-md px-3 py-1 text-start text-sm transition-colors",
        page === p ? "bg-sidebar-accent font-medium" : "hover:bg-sidebar-accent/60",
      )}
    >
      <Icon className="size-4 shrink-0" />
      {/* Long names (other languages) go on two lines instead of being cut with "…". */}
      <span className="min-w-0 flex-1 leading-snug">{label}</span>
      {extra}
    </button>
  );

  return (
    <div className="flex h-full">
      <aside className="no-print flex w-60 shrink-0 flex-col bg-sidebar text-sidebar-foreground">
        <div className="flex items-center gap-2 px-4 py-4">
          <Dna className="size-6 text-teal-300" />
          <div className="min-w-0">
            <div className="truncate text-sm font-semibold">OfflineDNAAnalyzer</div>
            <div className="flex items-center gap-1 text-[11px] opacity-70">
              <WifiOff className="size-3" /> {t("app.offline")}
            </div>
          </div>
        </div>
        <nav className="flex flex-1 flex-col gap-0.5 overflow-y-auto px-2">
          {nav("home", t("nav.home"), Home)}
          <div className="mt-2 mb-0.5 px-3 text-[11px] font-semibold uppercase tracking-wide opacity-60">{t("nav.sections")}</div>
          {SECTIONS.map((s) =>
            s.page ? (
              nav(s.page, t(`section.${s.key}`), s.icon)
            ) : (
              <div key={s.key} className="flex items-center gap-3 px-3 py-1 text-sm opacity-45" title={t("nav.soon")}>
                <s.icon className="size-4 shrink-0" />
                <span className="min-w-0 flex-1 truncate">{t(`section.${s.key}`)}</span>
              </div>
            ),
          )}
          <div className="mt-2 mb-0.5 px-3 text-[11px] font-semibold uppercase tracking-wide opacity-60">{t("nav.program")}</div>
          {nav(
            "bases",
            t("nav.bases"),
            Database,
            updates > 0 ? <Badge className="bg-amber-400 text-black">{updates}</Badge> : undefined,
          )}
          {nav("settings", t("nav.settings"), SettingsIcon)}
          {nav("guide", t("nav.guide"), BookOpen)}
        </nav>
        <div className="truncate px-4 py-3 text-xs opacity-70" title={opened?.file_name}>
          {opened ? opened.file_name : t("nav.no_file")}
        </div>
      </aside>
      {/* The scrollbar's room always kept: the page does not move sideways when a tab makes it
          longer or shorter than the window. */}
      <main ref={mainRef} className="min-w-0 flex-1 overflow-y-auto [scrollbar-gutter:stable]">
        {saveError && (
          <p className="no-print mx-8 mt-6 rounded-lg border border-destructive/50 bg-destructive/10 p-3 text-sm text-destructive">
            {t("app.save_failed", { error: errorText(saveError) })}
          </p>
        )}
        {/* A page that fails shows what went wrong in its place; another page starts afresh. */}
        <ErrorBoundary key={page}>
        {page === "home" && <HomePage />}
        {page === "health" && <HealthPage />}
        {page === "drugs" && <DrugsPage />}
        {page === "bases" && <BasesPage />}
        {page === "settings" && <SettingsPage />}
        {page === "guide" && <GuidePage />}
        {page === "credits" && <CreditsPage />}
        {page === "terms" && <LegalPage doc="terms" />}
        {page === "privacy" && <LegalPage doc="privacy" />}
        {page === "polygenic" && <PolygenicPage />}
        {page === "extras" && <ExtrasPage />}
        {page === "archaic" && <ArchaicPage />}
        {page === "traits" && <TraitsPage />}
        {page === "haplogroups" && <HaplogroupsPage />}
        {page === "ancient" && <AncientPage />}
        {page === "ancestry" && <AncestryPage />}
        {page === "history" && <HistoryPage />}
        {page === "family" && <FamilyPage />}
        </ErrorBoundary>
      </main>
      <Dialog
        open={!settings.notice_accepted}
        dismissable={false}
        title={noticeDoc ? t(`legal.${noticeDoc}`) : t("notice.title")}
        footer={
          <div className="flex flex-col items-end gap-2">
            {noticeError && <p className="text-sm text-destructive">{noticeError}</p>}
            <div className="flex w-full flex-wrap items-center justify-between gap-2">
            <LanguageSelect icon />
            <Button
              onClick={async () => {
                setNoticeError(null);
                try {
                  await api.acceptNotice();
                  await reloadSettings();
                } catch (e) {
                  setNoticeError(errorText(e));
                }
              }}
            >
              {t("notice.accept")}
            </Button>
            </div>
          </div>
        }
      >
        {noticeDoc ? (
          <div className="space-y-4">
            <Button variant="outline" size="sm" onClick={() => setNoticeDoc(null)}>
              {t("legal.back")}
            </Button>
            <LegalText doc={noticeDoc} hideTitle />
          </div>
        ) : (
          <div className="space-y-3">
            <NoticeText />
            {/* Accepting the terms and having read the policy, asked in the third version (21-dic). */}
            <p className="border-t pt-3">
              <Trans
                i18nKey="notice.accept_terms"
                components={{
                  terms: <button type="button" className="text-primary underline underline-offset-2" onClick={() => setNoticeDoc("terms")} />,
                  privacy: <button type="button" className="text-primary underline underline-offset-2" onClick={() => setNoticeDoc("privacy")} />,
                }}
              />
            </p>
          </div>
        )}
      </Dialog>
    </div>
  );
}
