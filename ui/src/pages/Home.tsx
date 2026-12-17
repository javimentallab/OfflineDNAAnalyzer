import * as React from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { FileUp, Loader2, Trash2, X } from "lucide-react";
import { api, isUiError } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Dialog, Tip } from "@/components/ui";
import { OfflineNote } from "@/components/Notice";
import { LanguageSelect } from "@/components/LanguageSelect";
import { AnalyseAllCard } from "@/components/AnalyseAll";
import { KeepAnalysisControl } from "@/components/Vault";
import { NeedsReference, SeqInfoBlock, SeqProgress } from "@/components/SeqFile";

export default function HomePage() {
  const { t, i18n } = useTranslation();
  const app = useApp();
  const { opened, setOpened, settings, reloadSettings, forgetAnalysis } = app;
  const keep = !!settings?.keep_analysis;
  // Any section analysed can be forgotten.
  const analysed = [app.health, app.drugs, app.polygenic, app.extras, app.archaic, app.traits, app.haplogroups, app.ancient, app.ancestry, app.history, app.family].some((r) => r !== null);
  const [forgotten, setForgotten] = React.useState(false);
  const [confirmForget, setConfirmForget] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [dragging, setDragging] = React.useState(false);
  /// A CRAM that asked for its reference FASTA.
  const [needsRef, setNeedsRef] = React.useState<string | null>(null);

  const load = React.useCallback(
    async (path: string, reference?: string) => {
      setBusy(true);
      setError(null);
      setNeedsRef(null);
      try {
        const o = await api.openDna(path, reference);
        // A new file replaces whatever was kept of the previous one.
        await api.clearAnalysis();
        setOpened(o);
        setForgotten(false);
      } catch (e) {
        if (isUiError(e) && e.code === "seq_needs_reference") setNeedsRef(path);
        else setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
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
        { name: t("home.dna_files"), extensions: ["txt", "csv", "tsv", "vcf", "gz", "zip", "bam", "cram", "fasta", "fa", "fas", "fna"] },
        { name: "*", extensions: ["*"] },
      ],
    });
    if (typeof path === "string") await load(path);
  };

  const pickReference = async () => {
    if (!needsRef) return;
    const ref = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: "FASTA", extensions: ["fa", "fasta", "fna", "gz", "bgz"] },
        { name: "*", extensions: ["*"] },
      ],
    });
    if (typeof ref === "string") await load(needsRef, ref);
  };

  const s = opened?.summary;
  // The ABO group under «Marcadores» (asked by the author, 25-nov); undefined while it is read
  // or when the file is not loaded.
  const [abo, setAbo] = React.useState<string | null | undefined>(undefined);
  const openedPath = opened && !opened.missing ? opened.path : null;
  React.useEffect(() => {
    setAbo(undefined);
    if (!openedPath) return;
    let live = true;
    api
      .bloodAbo()
      .then((r) => live && setAbo(r))
      .catch(() => live && setAbo(undefined));
    return () => {
      live = false;
    };
  }, [openedPath]);
  const lng = i18n.language;
  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <div className="space-y-2">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <h1 className="text-2xl font-semibold">{t("home.title")}</h1>
          <LanguageSelect icon />
        </div>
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
          <SeqProgress busy={busy} />
          {needsRef && <NeedsReference onPick={() => void pickReference()} busy={busy} />}
          {error && <p className="text-sm text-destructive">{error}</p>}
        </CardContent>
      </Card>

      {opened && s && (
        <Card>
          <CardHeader className="flex-row items-start justify-between gap-4">
            <div className="min-w-0 space-y-1">
              <CardTitle className="truncate">{opened.file_name}</CardTitle>
              <CardDescription>{keep ? t("home.kept") : t("home.in_memory")}</CardDescription>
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
            {opened.missing && <p className="rounded-md border border-dashed p-3 text-sm">{t("home.missing")}</p>}
            <div className="space-y-2 rounded-md border p-3">
              <KeepAnalysisControl
                keep={keep}
                onChanged={async () => {
                  await reloadSettings();
                  setForgotten(false);
                }}
              />
              <div className="flex flex-wrap items-center gap-3">
                <Button
                  variant="outline"
                  size="sm"
                  disabled={!analysed && !keep}
                  onClick={() => setConfirmForget(true)}
                >
                  <Trash2 /> {t("home.forget")}
                </Button>
                {/* It deletes the results, on screen and kept: asked first, as switching keeping off is. */}
                {confirmForget && (
                  <Dialog
                    open
                    onOpenChange={(o) => !o && setConfirmForget(false)}
                    title={t("home.forget_title")}
                    footer={
                      <>
                        <Button variant="ghost" onClick={() => setConfirmForget(false)}>
                          {t("vault.cancel")}
                        </Button>
                        <Button
                          variant="destructive"
                          onClick={async () => {
                            setConfirmForget(false);
                            await forgetAnalysis();
                            setForgotten(true);
                          }}
                        >
                          {t("home.forget_yes")}
                        </Button>
                      </>
                    }
                  >
                    <p>{t("home.forget_body")}</p>
                  </Dialog>
                )}
                {forgotten && <span className="text-xs text-muted-foreground">{t("home.forgotten")}</span>}
              </div>
            </div>
            <dl className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
              <Stat label={t("summary.format")} value={t(`format.${s.format}`)} />
              <Stat
                label={t("summary.build")}
                tip={t("tip.file.build")}
                value={s.format === "MtFasta" ? t("seq.build_rcrs") : s.build === "Unknown" ? t("summary.unknown") : s.build}
              />
              <Stat label={t("summary.sex")} value={t(`sex.${s.sex}`)} />
              <Stat label={t("summary.markers")} value={formatNumber(s.total, lng)} />
              <Stat label={t("summary.call_rate")} tip={t("tip.file.call_rate")} value={formatPercent(s.call_rate, lng)} />
              <Stat label={t("summary.heterozygosity")} tip={t("tip.file.heterozygosity")} value={formatPercent(s.autosomal_heterozygosity, lng)} />
              <Stat label={t("summary.indels")} value={formatNumber(s.chip_indels, lng)} />
              {abo !== undefined && s.format !== "MtFasta" && (
                <Stat
                  label={t("summary.blood")}
                  tip={t("tip.file.blood")}
                  value={abo === null ? t("summary.blood_unreadable") : abo === "not_o" ? t("blood.abo_group.not_o") : abo.toUpperCase()}
                />
              )}
              {s.skipped_lines > 0 && <Stat label={t("summary.skipped")} value={formatNumber(s.skipped_lines, lng)} />}
            </dl>
            {opened.sequencing && <SeqInfoBlock info={opened.sequencing} />}
            <div className="space-y-2 text-sm">
              {s.build === "GRCh36" && <Badge variant="fair">{t("summary.old_build")}</Badge>}
              {s.multi_sample_vcf && <Badge variant="fair">{t("summary.multi_sample")}</Badge>}
              {s.sparse && <p className="text-muted-foreground">{t("summary.sparse")}</p>}
              {s.sparse && s.listing && s.listing !== "read" && <p className="text-muted-foreground">{t(`summary.${s.listing}`)}</p>}
            </div>
            <div className="flex flex-wrap gap-1.5">
              {s.per_chromosome.map(([c, n]) => (
                <span key={c} className="rounded border px-1.5 py-0.5 text-xs text-muted-foreground" title={formatNumber(n, lng)}>
                  {c}: {formatNumber(n, lng)}
                </span>
              ))}
            </div>
          </CardContent>
        </Card>
      )}
      {opened && <AnalyseAllCard />}
    </div>
  );
}

function Stat({ label, value, tip }: { label: string; value: string; tip?: string }) {
  return (
    <div>
      <dt className="text-xs text-muted-foreground">
        <Tip text={tip}>{label}</Tip>
      </dt>
      <dd className="font-medium">{value}</dd>
    </div>
  );
}
