import * as React from "react";
import { useTranslation } from "react-i18next";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { Download, ExternalLink, FolderInput, FolderOpen, Link2, Loader2, RefreshCw, Trash2, X } from "lucide-react";
import { api, isUiError, type BaseView, type UnusedBase } from "@/lib/api";
import { cn, formatBytes, formatNumber } from "@/lib/utils";
import { hasUpdate, useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Dialog, Progress, Tip } from "@/components/ui";
import { family } from "@/lib/tips";

/// Sources worth showing: Orphanet only in the interface language.
export function visibleBases(bases: BaseView[], lang: string): BaseView[] {
  return bases.filter((b) => !b.source.language || b.source.language === lang.split("-")[0] || b.installed);
}

const KINDS = ["clinical", "genes_diseases", "pharmacogenomics", "frequencies", "predictions", "genome_reference", "imputation", "polygenic_scores", "archaic", "associations", "populations", "ancient_genomes", "haplogroups"];
/// Every analysis of the program, in menu order.
export const SECTIONS = ["health", "drugs", "polygenic", "traits", "ancestry", "ancient", "history", "archaic", "haplogroups", "extras", "family"];
/// Analyses already available: all of them.
const READY = ["health", "drugs", "polygenic", "extras", "archaic", "traits", "haplogroups", "ancient", "ancestry", "history", "family"];
/// Folders of the filter: every analysis plus the imputation panel.
const FOLDERS = [...SECTIONS, "imputation"];

/// Whether a database belongs in a folder: used by that analysis today or later, or the imputation panel.
function inFolder(b: BaseView, folder: string): boolean {
  if (folder === "imputation") return b.source.kind === "imputation";
  return b.source.used_in.includes(folder) || b.source.later_in.includes(folder);
}

export default function BasesPage() {
  const { t, i18n } = useTranslation();
  const { bases, checkUpdates, checkingUpdates, latest, bulk, bulkErrors, runAll, stopAll } = useApp();
  const lng = i18n.language;
  // «Update all» and «Download all», one database after another (decided by the author, 25-nov).
  const all = visibleBases(bases, lng);
  const updates = all.filter((b) => hasUpdate(b, latest) && !b.busy && !b.background);
  const missing = all.filter((b) => !b.installed && !b.busy && !b.background);
  const [confirmAll, setConfirmAll] = React.useState(false);
  const items = (list: BaseView[]) => list.map((b) => ({ id: b.source.id, from: b.installed?.version ?? null }));
  const gb = (mb: number) => formatNumber(Math.max(0.1, Math.round((mb / 1024) * 10) / 10), lng);
  const downloadMb = missing.reduce((s, b) => s + b.source.approx_download_mb, 0);
  const diskMb = missing.reduce((s, b) => s + b.source.approx_disk_mb, 0);
  // Each database is downloaded whole before it is processed: the biggest one needs its download
  // and its result on disk at the same time for a while.
  const biggest = missing.reduce<BaseView | null>((a, b) => (!a || b.source.approx_download_mb > a.source.approx_download_mb ? b : a), null);
  // Folders selected; none means "All".
  const [selected, setSelected] = React.useState<string[]>([]);
  const toggle = (f: string) => setSelected((s) => (s.includes(f) ? s.filter((x) => x !== f) : FOLDERS.filter((x) => x === f || s.includes(x))));
  const shown = visibleBases(bases, i18n.language).filter((b) => selected.length === 0 || selected.some((f) => inFolder(b, f)));
  const notReady = selected.filter((f) => SECTIONS.includes(f) && !READY.includes(f));
  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-2xl font-semibold">{t("bases.title")}</h1>
          <p className="max-w-3xl text-muted-foreground">{t("bases.subtitle")}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" onClick={() => void checkUpdates().catch(() => {})} disabled={checkingUpdates}>
            {checkingUpdates ? <Loader2 className="animate-spin" /> : <RefreshCw />} {t("bases.check")}
          </Button>
          {updates.length > 0 && (
            <Button disabled={!!bulk} onClick={() => void runAll(items(updates))}>
              <RefreshCw /> {t("bases.update_all", { n: updates.length })}
            </Button>
          )}
          {missing.length > 0 && (
            <Button variant="outline" disabled={!!bulk} onClick={() => setConfirmAll(true)}>
              <Download /> {t("bases.download_all", { n: missing.length })}
            </Button>
          )}
        </div>
      </div>
      {bulk && (
        <div className="flex flex-wrap items-center gap-3 rounded-lg border p-3 text-sm">
          <Loader2 className="size-4 animate-spin" />
          <span>{t("bases.bulk_progress", { n: bulk.i + 1, total: bulk.ids.length, name: t(`base_name.${bulk.ids[bulk.i]}`) })}</span>
          <Button variant="ghost" size="sm" onClick={() => void stopAll()}>
            <X /> {t("bases.bulk_stop")}
          </Button>
        </div>
      )}
      {bulkErrors.length > 0 && <p className="text-sm text-destructive">{t("bases.bulk_errors", { list: bulkErrors.map((id) => t(`base_name.${id}`)).join(", ") })}</p>}
      {confirmAll && (
        <Dialog
          open
          onOpenChange={(o) => !o && setConfirmAll(false)}
          title={t("bases.download_all_title")}
          footer={
            <>
              <Button variant="ghost" onClick={() => setConfirmAll(false)}>
                {t("vault.cancel")}
              </Button>
              <Button
                onClick={() => {
                  setConfirmAll(false);
                  void runAll(items(missing));
                }}
              >
                <Download /> {t("bases.download_all_confirm")}
              </Button>
            </>
          }
        >
          <p>{t("bases.download_all_body", { n: missing.length, download: gb(downloadMb), disk: gb(diskMb) })}</p>
          {biggest && (
            <p className="mt-2 rounded-md border border-amber-500/60 bg-amber-500/10 p-2 text-sm">
              {t("bases.download_all_space", {
                name: t(`base_name.${biggest.source.id}`),
                peak: gb(biggest.source.approx_download_mb + biggest.source.approx_disk_mb),
              })}
            </p>
          )}
        </Dialog>
      )}
      {Object.keys(latest).length > 0 && !checkingUpdates && <p className="text-sm text-muted-foreground">{t("bases.checked")}</p>}
      <UnusedBases />
      <div className="flex flex-wrap gap-1 border-b">
        {["all", ...FOLDERS].map((s) => {
          const on = s === "all" ? selected.length === 0 : selected.includes(s);
          return (
            <button
              key={s}
              aria-pressed={on}
              onClick={() => (s === "all" ? setSelected([]) : toggle(s))}
              className={cn(
                "-mb-px rounded-t-md border border-transparent px-3 py-1.5 text-sm transition-colors",
                on ? "border-border border-b-background bg-background font-medium" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {s === "all" ? t("bases.all") : s === "imputation" ? t("bases.imputation_folder") : t(`section.${s}`)}
            </button>
          );
        })}
      </div>
      {notReady.length > 0 && (
        <div className="space-y-1 rounded-lg border border-dashed p-4 text-sm text-muted-foreground">
          {notReady.map((f) => (
            <p key={f}>
              {t("bases.section_not_ready", { section: t(`section.${f}`) })} {t(`section_plan.${f}`)}
            </p>
          ))}
        </div>
      )}
      {KINDS.filter((k) => shown.some((b) => b.source.kind === k)).map((k) => (
        <section key={k} className="space-y-3">
          <div>
            <h2 className="text-lg font-semibold">{t(`base_kind.${k}.title`)}</h2>
            <p className="text-sm text-muted-foreground">{t(`base_kind.${k}.desc`)}</p>
          </div>
          {shown
            .filter((b) => b.source.kind === k)
            .map((b) => (
              <BaseCard key={b.source.id} b={b} />
            ))}
        </section>
      ))}
    </div>
  );
}

/// Databases installed that the program no longer uses (they left the catalogue): their size
/// and a button to delete each one, after asking. Nothing is deleted without the user.
function UnusedBases() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const [list, setList] = React.useState<UnusedBase[]>([]);
  const [asking, setAsking] = React.useState<UnusedBase | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const load = React.useCallback(() => {
    api.listUnusedBases().then(setList, () => setList([]));
  }, []);
  React.useEffect(load, [load]);
  if (!list.length) return null;
  const name = (u: UnusedBase) => t(`base_name.${u.id}`, { defaultValue: u.id });
  const remove = async (u: UnusedBase) => {
    setAsking(null);
    setError(null);
    try {
      await api.removeBase(u.id);
    } catch (e) {
      setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    } finally {
      load();
    }
  };
  return (
    <section className="space-y-2 rounded-lg border border-dashed p-4">
      <h2 className="font-semibold">{t("bases.unused_title")}</h2>
      <p className="text-sm text-muted-foreground">{t("bases.unused_desc")}</p>
      {list.map((u) => (
        <div key={u.id} className="flex flex-wrap items-center justify-between gap-2 text-sm">
          <span>
            {name(u)} <span className="text-muted-foreground">· {formatBytes(u.installed.disk_bytes, lng)}</span>
          </span>
          <Button variant="ghost" size="sm" onClick={() => setAsking(u)}>
            <Trash2 /> {t("bases.remove")}
          </Button>
        </div>
      ))}
      {error && <p className="text-sm text-destructive">{error}</p>}
      {asking && (
        <Dialog
          open
          onOpenChange={(o) => !o && setAsking(null)}
          title={t("bases.unused_confirm_title", { name: name(asking) })}
          footer={
            <>
              <Button variant="ghost" onClick={() => setAsking(null)}>
                {t("vault.cancel")}
              </Button>
              <Button variant="destructive" onClick={() => void remove(asking)}>
                <Trash2 /> {t("bases.remove")}
              </Button>
            </>
          }
        >
          <p>{t("bases.unused_confirm_body", { size: formatBytes(asking.installed.disk_bytes, lng), folder: asking.folder })}</p>
        </Dialog>
      )}
    </section>
  );
}

export function BaseCard({ b, compact = false }: { b: BaseView; compact?: boolean }) {
  const { t, i18n } = useTranslation();
  const { progress, latest, reloadBases, opened } = useApp();
  const [error, setError] = React.useState<string | null>(null);
  const p = progress[b.source.id];
  const running = b.busy || (p && (p.phase === "download" || p.phase === "import"));
  const lng = i18n.language;
  const update = hasUpdate(b, latest);
  const outdated = !!b.installed && !b.current;
  const latestVersion = latest[b.source.id]?.latest;
  const fam = family(b.source.id);
  const fileBuild = opened?.summary.build;
  const notForFile = !!(b.source.build && fileBuild && (b.source.build === "GRCh38") !== (fileBuild === "GRCh38"));

  const [moving, setMoving] = React.useState(false);
  // An error of this card, in the interface language (the technical detail if it has no text).
  const fail = (e: unknown) => setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
  const pickFolder = async () => {
    const p = await openDialog({ directory: true, multiple: false, title: t("bases.choose_folder") });
    return typeof p === "string" ? p : null;
  };
  const changeFolder = async (path: string) => {
    setError(null);
    setMoving(true);
    try {
      await api.setBaseFolder(b.source.id, path);
    } catch (e) {
      fail(e);
    } finally {
      setMoving(false);
      await reloadBases();
    }
  };
  const connect = async () => {
    const p = await pickFolder();
    if (!p) return;
    setError(null);
    try {
      await api.connectBase(b.source.id, p);
    } catch (e) {
      fail(e);
    } finally {
      await reloadBases();
    }
  };

  const install = async () => {
    setError(null);
    try {
      await api.installBase(b.source.id);
    } catch (e) {
      if (isUiError(e) && e.code === "cancelled") return;
      fail(e);
    } finally {
      await reloadBases();
    }
  };

  let status: React.ReactNode = null;
  const bg = b.background;
  if (bg && !running) {
    const pct = bg.phase === "download" && bg.total ? Math.min(100, (bg.done / bg.total) * 100) : null;
    status = (
      <div className="space-y-1.5">
        <Progress value={pct} />
        <div className="text-xs text-muted-foreground">
          {bg.phase === "download"
            ? t("bases.bg_downloading", {
                done: formatBytes(bg.done, lng),
                total: formatBytes(bg.total, lng),
                part: bg.part,
                parts: bg.parts,
              })
            : t("bases.bg_processing")}
        </div>
      </div>
    );
  } else if (running && p) {
    // With several parts the total is an estimate: the bar must not go past the end.
    const pct = p.phase === "download" && p.total ? Math.min(100, (p.done / p.total) * 100) : null;
    status = (
      <div className="space-y-1.5">
        <Progress value={pct} />
        <div className="text-xs text-muted-foreground">
          {p.phase === "download"
            ? t("bases.downloading", { done: formatBytes(p.done, lng), total: p.total ? formatBytes(p.total, lng) : "?" })
            : b.source.parts.length > 0
              ? t("bases.importing_parts", { done: p.done, total: b.source.parts.length })
              : t("bases.importing", { lines: formatNumber(p.done, lng) })}
        </div>
      </div>
    );
  } else if (running) {
    status = <Progress value={null} />;
  }

  return (
    <Card>
      <CardHeader className="flex-row flex-wrap items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <CardTitle className="flex flex-wrap items-center gap-2">
            <Tip text={t(`tip.base.${fam}`, { defaultValue: "" })}>
              <span>{t(`base_name.${b.source.id}`)}</span>
            </Tip>
            {b.installed ? (
              <Badge variant="good">{t("bases.installed", { version: b.installed.version })}</Badge>
            ) : (
              <Badge variant="outline">{t("bases.not_installed")}</Badge>
            )}
            {outdated && <Badge variant="fair">{t("bases.outdated")}</Badge>}
            {update && <Badge variant="fair">{t("bases.update", { version: latestVersion })}</Badge>}
            {b.source.build && <Badge variant="secondary">{t("bases.for_build", { build: b.source.build })}</Badge>}
            {!compact && (
              <>
                {b.source.kind === "imputation" && <Badge variant="outline">{t("bases.imputation_folder")}</Badge>}
                {b.source.used_in.map((s) => (
                  <Badge key={s} variant="outline">
                    {t(`section.${s}`)}
                  </Badge>
                ))}
                {b.source.later_in.map((s) => (
                  <Badge key={`later-${s}`} variant="outline" className="border-dashed border-muted-foreground/50 font-normal text-muted-foreground">
                    {t("bases.later_tag", { section: t(`section.${s}`) })}
                  </Badge>
                ))}
              </>
            )}
          </CardTitle>
          {!compact && (
            <CardDescription>
              {t(`base_publisher.${fam}`)} · {t("bases.licence")}: {t(`base_licence.${fam}`)}
            </CardDescription>
          )}
        </div>
        <div className="flex flex-wrap gap-2">
          {running || bg ? (
            <Button variant="outline" size="sm" onClick={() => void api.cancelBase(b.source.id).catch(fail)}>
              <X /> {t("bases.cancel")}
            </Button>
          ) : (
            <>
              {(!b.installed || update || outdated) && (
                <Button size="sm" onClick={install}>
                  {b.installed ? <RefreshCw /> : <Download />}
                  {b.installed ? t("bases.do_update") : t("bases.download", { size: formatBytes(b.source.approx_download_mb * 1e6, lng) })}
                </Button>
              )}
              {b.installed && (
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={async () => {
                    setError(null);
                    try {
                      await api.removeBase(b.source.id);
                    } catch (e) {
                      fail(e);
                    } finally {
                      await reloadBases();
                    }
                  }}
                >
                  <Trash2 /> {t("bases.remove")}
                </Button>
              )}
            </>
          )}
          {!compact && (
            <Button variant="ghost" size="sm" onClick={() => void openUrl(b.source.homepage)}>
              <ExternalLink /> {t("bases.website")}
            </Button>
          )}
        </div>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {!compact && (
          <div className="space-y-1.5">
            <p className="text-muted-foreground">{t(`base_desc.${fam}`)}</p>
            <p>
              <span className="font-medium">{t("bases.used_in")}:</span> {t(`base_used_in.${fam}`)}
            </p>
            <p>
              <span className="font-medium">{t("bases.creators_say")}:</span> <span className="italic">{t(`base_about.${fam}`)}</span>
            </p>
            {b.source.licence_note === "noncommercial" && <p className="text-xs text-muted-foreground">{t("bases.noncommercial")}</p>}
            {b.source.licence_note === "nosale" && <p className="text-xs text-muted-foreground">{t("bases.nosale")}</p>}
            {b.source.approx_download_mb > 10000 && <p className="text-xs text-fair">{t("bases.huge", { size: formatBytes(b.source.approx_download_mb * 1e6, lng) })}</p>}
          </div>
        )}
        {!compact && notForFile && <p className="text-fair">{t("bases.not_for_file", { build: fileBuild })}</p>}
        {outdated && <p className="text-muted-foreground">{t("bases.outdated_desc")}</p>}
        {b.installed && !compact && (
          <p className="text-xs text-muted-foreground">
            {t("bases.installed_detail", {
              date: b.installed.installed_at,
              size: formatBytes(b.installed.disk_bytes, lng),
              rows: formatNumber(b.installed.rows, lng),
            })}
          </p>
        )}
        {!compact && (
          <div className="flex flex-wrap items-center gap-2 rounded-md bg-muted/60 px-3 py-2 text-xs">
            <span className="text-muted-foreground">{t("bases.folder")}:</span>
            <code className="min-w-0 break-all">{b.folder}</code>
            {!b.own_folder && <span className="text-muted-foreground">({t("bases.default_folder")})</span>}
            <span className="flex flex-wrap gap-1">
              <Button
                variant="ghost"
                size="sm"
                disabled={running || moving}
                title={t("bases.change_folder_help")}
                onClick={async () => {
                  const p = await pickFolder();
                  if (p) await changeFolder(p);
                }}
              >
                {moving ? <Loader2 className="animate-spin" /> : <FolderInput />} {t("bases.change_folder")}
              </Button>
              {b.own_folder && (
                <Button variant="ghost" size="sm" disabled={running || moving} onClick={() => void changeFolder("")}>
                  {t("settings.reset_dir")}
                </Button>
              )}
              {!b.installed && (
                <Button variant="ghost" size="sm" disabled={running || moving} title={t("bases.connect_help")} onClick={connect}>
                  <Link2 /> {t("bases.connect")}
                </Button>
              )}
              {b.installed && (
                <Button variant="ghost" size="sm" onClick={() => void revealItemInDir(b.folder).catch(fail)}>
                  <FolderOpen /> {t("settings.show_folder")}
                </Button>
              )}
            </span>
          </div>
        )}
        {status}
        {p?.phase === "error" && <p className="text-destructive">{t("error.download_failed")}</p>}
        {error && <p className="text-destructive">{error}</p>}
      </CardContent>
    </Card>
  );
}
