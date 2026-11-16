import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Download, ExternalLink, Loader2, RefreshCw, Trash2, X } from "lucide-react";
import { api, isUiError, type BaseView } from "@/lib/api";
import { formatBytes, formatNumber } from "@/lib/utils";
import { hasUpdate, useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Progress } from "@/components/ui";

export default function BasesPage() {
  const { t } = useTranslation();
  const { bases, checkUpdates, checkingUpdates, latest } = useApp();
  const sections = [...new Set(bases.map((b) => b.source.section))];
  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-2xl font-semibold">{t("bases.title")}</h1>
          <p className="max-w-3xl text-muted-foreground">{t("bases.subtitle")}</p>
        </div>
        <Button variant="outline" onClick={() => void checkUpdates().catch(() => {})} disabled={checkingUpdates}>
          {checkingUpdates ? <Loader2 className="animate-spin" /> : <RefreshCw />} {t("bases.check")}
        </Button>
      </div>
      {Object.keys(latest).length > 0 && !checkingUpdates && (
        <p className="text-sm text-muted-foreground">{t("bases.checked")}</p>
      )}
      {sections.map((sec) => (
        <section key={sec} className="space-y-3">
          <h2 className="text-lg font-semibold">{t(`section.${sec}`)}</h2>
          {bases
            .filter((b) => b.source.section === sec)
            .map((b) => (
              <BaseCard key={b.source.id} b={b} />
            ))}
        </section>
      ))}
    </div>
  );
}

export function BaseCard({ b, compact = false }: { b: BaseView; compact?: boolean }) {
  const { t, i18n } = useTranslation();
  const { progress, latest, reloadBases } = useApp();
  const [error, setError] = React.useState<string | null>(null);
  const p = progress[b.source.id];
  const running = b.busy || (p && (p.phase === "download" || p.phase === "import"));
  const lng = i18n.language;
  const update = hasUpdate(b, latest);
  const latestVersion = latest[b.source.id]?.latest;

  const install = async () => {
    setError(null);
    try {
      await api.installBase(b.source.id);
    } catch (e) {
      if (isUiError(e) && e.code === "cancelled") return;
      setError(isUiError(e) ? `${t(`error.${e.code}`, { defaultValue: e.code })} ${e.detail}` : String(e));
    } finally {
      await reloadBases();
    }
  };

  let status: React.ReactNode = null;
  if (running && p) {
    const pct = p.phase === "download" && p.total ? (p.done / p.total) * 100 : null;
    status = (
      <div className="space-y-1.5">
        <Progress value={pct} />
        <div className="text-xs text-muted-foreground">
          {p.phase === "download"
            ? t("bases.downloading", { done: formatBytes(p.done, lng), total: p.total ? formatBytes(p.total, lng) : "?" })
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
            {b.source.name}
            {b.installed ? (
              <Badge variant="good">{t("bases.installed", { version: b.installed.version })}</Badge>
            ) : (
              <Badge variant="outline">{t("bases.not_installed")}</Badge>
            )}
            {update && <Badge variant="fair">{t("bases.update", { version: latestVersion })}</Badge>}
            {b.source.build && <Badge variant="secondary">{t("bases.for_build", { build: b.source.build })}</Badge>}
          </CardTitle>
          {!compact && (
            <CardDescription>
              {b.source.publisher} · {t("bases.licence")}: {b.source.licence}
            </CardDescription>
          )}
        </div>
        <div className="flex flex-wrap gap-2">
          {running ? (
            <Button variant="outline" size="sm" onClick={() => void api.cancelBase(b.source.id)}>
              <X /> {t("bases.cancel")}
            </Button>
          ) : (
            <>
              {(!b.installed || update) && (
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
                    await api.removeBase(b.source.id);
                    await reloadBases();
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
        {!compact && <p className="text-muted-foreground">{t(`base_desc.${b.source.id}`)}</p>}
        {b.installed && !compact && (
          <p className="text-xs text-muted-foreground">
            {t("bases.installed_detail", {
              date: b.installed.installed_at,
              size: formatBytes(b.installed.disk_bytes, lng),
              rows: formatNumber(b.installed.rows, lng),
            })}
          </p>
        )}
        {status}
        {p?.phase === "error" && <p className="text-destructive">{p.error}</p>}
        {error && <p className="text-destructive">{error}</p>}
      </CardContent>
    </Card>
  );
}
