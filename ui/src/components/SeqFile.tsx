// Sequencing files (BAM, CRAM, mitochondrial FASTA): the progress while a BAM or CRAM is
// read, the question for the reference of a CRAM, what the file is and what it covers, and
// the notice of the sections it has nothing for. Texts live under `seq.*`.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { Loader2, X } from "lucide-react";
import { api, type SeqInfo } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { sectionData } from "@/lib/coverage";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, Progress } from "@/components/ui";

/// Positions genotyped so far while a BAM or CRAM is read, with a button to stop.
export function SeqProgress({ busy }: { busy: boolean }) {
  const { t, i18n } = useTranslation();
  const [p, setP] = React.useState<{ done: number; total: number } | null>(null);
  React.useEffect(() => {
    const un = api.onSeqProgress(setP);
    return () => {
      void un.then((f) => f());
    };
  }, []);
  React.useEffect(() => {
    if (!busy) setP(null);
  }, [busy]);
  if (!busy || !p) return null;
  return (
    <div className="w-full max-w-md space-y-2 text-sm">
      <Progress value={(p.done / Math.max(1, p.total)) * 100} />
      <div className="flex items-center justify-between gap-3">
        <span className="text-muted-foreground">
          {t("seq.progress", { done: formatNumber(p.done, i18n.language), total: formatNumber(p.total, i18n.language) })}
        </span>
        <Button variant="outline" size="sm" onClick={() => void api.cancelOpen()}>
          <X /> {t("seq.cancel")}
        </Button>
      </div>
    </div>
  );
}

/// A CRAM without its reference: explanation and the button to choose the FASTA.
export function NeedsReference({ onPick, busy }: { onPick: () => void; busy: boolean }) {
  const { t } = useTranslation();
  return (
    <div className="max-w-xl space-y-3 rounded-md border border-dashed p-3 text-start text-sm">
      <p>{t("seq.needs_reference")}</p>
      <Button variant="outline" size="sm" onClick={onPick} disabled={busy}>
        {busy ? <Loader2 className="animate-spin" /> : null}
        {t("seq.choose_reference")}
      </Button>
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

/// What kind of sequencing file it is, what it covers and what it does not.
export function SeqInfoBlock({ info }: { info: SeqInfo }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const cov = info.coverage;
  return (
    <div className="space-y-3 rounded-md border p-3 text-sm">
      {info.kind === "Fasta" ? (
        <p>{t("seq.kind_fasta")}</p>
      ) : (
        <>
          <p>{t("seq.kind_alignment", { sites: formatNumber(info.sites_requested, lng) })}</p>
          <p className="text-muted-foreground">{t("seq.not_covered")}</p>
        </>
      )}
      <dl className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
        {cov && (
          <>
            <Stat label={t("seq.called")} value={`${formatNumber(cov.called, lng)} / ${formatNumber(cov.sites, lng)}`} />
            <Stat label={t("seq.depth")} value={cov.mean_depth_autosomes > 0 ? `${cov.mean_depth_autosomes.toFixed(1)}×` : "—"} />
            <Stat label={t("seq.reads")} value={formatNumber(cov.reads_used, lng)} />
            <Stat label={t("seq.whole_genome")} value={cov.whole_genome ? t("seq.yes") : t("seq.no")} />
          </>
        )}
        {info.kind !== "Fasta" && (
          <>
            <Stat label={t("seq.index")} value={info.indexed ? t("seq.yes") : t("seq.no")} />
            {info.reference && <Stat label={t("seq.reference")} value={info.reference} />}
            <Stat label={t("seq.time")} value={t("seq.seconds", { n: Math.round(info.seconds) })} />
          </>
        )}
        {info.mt && (
          <>
            <Stat label={t("seq.mt_length")} value={formatNumber(info.mt.length, lng)} />
            <Stat label={t("seq.mt_identity")} value={formatPercent(info.mt.identity, lng, 2)} />
            <Stat label={t("seq.mt_mixed")} value={formatNumber(info.mt.mixed, lng)} />
            <Stat label={t("seq.mt_unreadable")} value={formatNumber(info.mt.unreadable, lng)} />
          </>
        )}
      </dl>
      {info.mt && info.mt.differences.length > 0 && (
        <p className="text-muted-foreground">
          {t("seq.mt_differences", { n: info.mt.differences.length })}: <span className="font-mono text-xs">{info.mt.differences.join(" ")}</span>
        </p>
      )}
      {info.warnings.filter((w) => w !== "mt_only").length > 0 && (
        <div className="flex flex-col gap-1.5">
          {info.warnings
            .filter((w) => w !== "mt_only")
            .map((w) =>
              w.startsWith("needs_base:") ? (
                <Badge key={w} variant="fair" className="h-auto whitespace-normal">
                  {t("seq.warn.needs_base", { base: w.slice("needs_base:".length) })}
                </Badge>
              ) : (
                <Badge key={w} variant="fair" className="h-auto whitespace-normal">
                  {t(`seq.warn.${w}`)}
                </Badge>
              ),
            )}
        </div>
      )}
      {cov && cov.by_chromosome.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {cov.by_chromosome.map((c) => (
            <span key={c.chrom} className="rounded border px-1.5 py-0.5 text-xs text-muted-foreground" title={t("seq.chrom_title", { called: formatNumber(c.called, lng), sites: formatNumber(c.sites, lng) })}>
              {c.chrom}: {c.mean_depth.toFixed(1)}×
            </span>
          ))}
        </div>
      )}
    </div>
  );
}

/// On a section page: the file has nothing for it (or only the mitochondria, in Health).
export function SectionDataNotice() {
  const { t } = useTranslation();
  const { opened, page } = useApp();
  const data = sectionData(opened, page);
  if (data === "ok" || !opened) return null;
  const fasta = opened.summary.format === "MtFasta";
  return (
    <Card className="border-dashed">
      <CardContent className="space-y-1 p-4 text-sm">
        {data === "none" ? (
          <>
            <p className="font-medium">{t("seq.no_data_title")}</p>
            <p className="text-muted-foreground">{t(fasta ? "seq.no_data_fasta" : page === "haplogroups" ? "seq.no_data_haplo" : "seq.no_data_autosomes")}</p>
          </>
        ) : (
          <p>{t("seq.mt_only_health")}</p>
        )}
      </CardContent>
    </Card>
  );
}
