import * as React from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Activity, FileUp, Loader2, X } from "lucide-react";
import { api, isUiError } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui";
import { OfflineNote } from "@/components/Notice";

export default function HomePage() {
  const { t, i18n } = useTranslation();
  const { opened, setOpened, setPage } = useApp();
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [dragging, setDragging] = React.useState(false);

  const load = React.useCallback(
    async (path: string) => {
      setBusy(true);
      setError(null);
      try {
        setOpened(await api.openDna(path));
      } catch (e) {
        setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
      } finally {
        setBusy(false);
      }
    },
    [setOpened, t],
  );

  React.useEffect(() => {
    const un = getCurrentWebview().onDragDropEvent((e) => {
      if (e.payload.type === "over" || e.payload.type === "enter") setDragging(true);
      else if (e.payload.type === "leave") setDragging(false);
      else if (e.payload.type === "drop") {
        setDragging(false);
        if (e.payload.paths[0]) void load(e.payload.paths[0]);
      }
    });
    return () => {
      void un.then((f) => f());
    };
  }, [load]);

  const pick = async () => {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: t("home.dna_files"), extensions: ["txt", "csv", "tsv", "vcf", "gz", "zip"] },
        { name: "*", extensions: ["*"] },
      ],
    });
    if (typeof path === "string") await load(path);
  };

  const s = opened?.summary;
  const lng = i18n.language;
  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <div className="space-y-2">
        <h1 className="text-2xl font-semibold">{t("home.title")}</h1>
        <p className="text-muted-foreground">{t("home.subtitle")}</p>
        <OfflineNote />
      </div>

      <Card className={dragging ? "border-primary ring-2 ring-primary/40" : undefined}>
        <CardContent className="flex flex-col items-center gap-4 p-10 text-center">
          <FileUp className="size-10 text-primary" />
          <div>
            <p className="font-medium">{t("home.drop")}</p>
            <p className="text-sm text-muted-foreground">{t("home.formats")}</p>
          </div>
          <Button onClick={pick} disabled={busy}>
            {busy ? <Loader2 className="animate-spin" /> : <FileUp />}
            {busy ? t("home.reading") : t("home.choose")}
          </Button>
          {error && <p className="text-sm text-destructive">{error}</p>}
        </CardContent>
      </Card>

      {opened && s && (
        <Card>
          <CardHeader className="flex-row items-start justify-between gap-4">
            <div className="min-w-0 space-y-1">
              <CardTitle className="truncate">{opened.file_name}</CardTitle>
              <CardDescription>{t("home.in_memory")}</CardDescription>
            </div>
            <Button
              variant="ghost"
              size="sm"
              onClick={async () => {
                await api.closeDna();
                setOpened(null);
              }}
            >
              <X /> {t("home.close")}
            </Button>
          </CardHeader>
          <CardContent className="space-y-5">
            <dl className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
              <Stat label={t("summary.format")} value={t(`format.${s.format}`)} />
              <Stat label={t("summary.build")} value={s.build === "Unknown" ? t("summary.unknown") : s.build} />
              <Stat label={t("summary.sex")} value={t(`sex.${s.sex}`)} />
              <Stat label={t("summary.markers")} value={formatNumber(s.total, lng)} />
              <Stat label={t("summary.call_rate")} value={formatPercent(s.call_rate, lng)} />
              <Stat label={t("summary.heterozygosity")} value={formatPercent(s.autosomal_heterozygosity, lng)} />
              <Stat label={t("summary.indels")} value={formatNumber(s.chip_indels, lng)} />
              {s.skipped_lines > 0 && <Stat label={t("summary.skipped")} value={formatNumber(s.skipped_lines, lng)} />}
            </dl>
            <div className="space-y-2 text-sm">
              {s.build === "GRCh36" && <Badge variant="fair">{t("summary.old_build")}</Badge>}
              {s.multi_sample_vcf && <Badge variant="fair">{t("summary.multi_sample")}</Badge>}
              {s.sparse && <p className="text-muted-foreground">{t("summary.sparse")}</p>}
            </div>
            <div className="flex flex-wrap gap-1.5">
              {s.per_chromosome.map(([c, n]) => (
                <span key={c} className="rounded border px-1.5 py-0.5 text-xs text-muted-foreground" title={formatNumber(n, lng)}>
                  {c}: {formatNumber(n, lng)}
                </span>
              ))}
            </div>
            <Button onClick={() => setPage("health")}>
              <Activity /> {t("home.go_health")}
            </Button>
          </CardContent>
        </Card>
      )}
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="font-medium">{value}</dd>
    </div>
  );
}
