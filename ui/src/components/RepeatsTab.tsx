// Health → repeat expansions (STR). Only with a whole-genome BAM or CRAM, only when the person
// asks for it, and its results stay hidden until the person chooses to see them: some of these
// diseases have no treatment, and knowing is the person's choice.
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { ExternalLink, TriangleAlert } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Opened, Reliability } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { Badge, Button, Progress, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Hl, PagedList } from "@/components/Section";
import { RANGE_ORDER, refLabel, refUrl, strchiveUrl, useRepeats, type RepeatAllele, type RepeatResult, type RepeatsReport } from "@/lib/repeats";

const LEVELS: Reliability[] = ["good", "fair", "poor"];

/// Whether the open file can be used: an indexed BAM or CRAM.
export function repeatsFileState(opened: Opened | null): "ok" | "chip" | "no_index" {
  const s = opened?.sequencing;
  if (!s || s.kind === "Fasta") return "chip";
  return s.indexed ? "ok" : "no_index";
}

/// The loci shown for the followed gene or the search (only once the person chose to see them).
export function repeatsShown(report: RepeatsReport | null, shown: boolean, followed: string | null, q: string): RepeatResult[] {
  if (!report || !shown) return [];
  const rank = (r: RepeatResult) => -RANGE_ORDER.indexOf(r.status);
  return report.results
    .filter((r) => (!followed || r.gene === followed) && (!q || r.gene.toLowerCase().includes(q) || r.disease.toLowerCase().includes(q) || r.id.toLowerCase().includes(q)))
    .sort((a, b) => rank(a) - rank(b) || a.gene.localeCompare(b.gene));
}

/// The warning that goes with every view of these results.
function Warning() {
  const { t } = useTranslation();
  return (
    <div className="space-y-2 rounded-lg border-2 border-amber-500/60 bg-amber-500/10 p-4 text-sm">
      <p className="flex items-center gap-2 font-semibold">
        <TriangleAlert className="size-5 shrink-0 text-amber-600 dark:text-amber-400" />
        {t("repeats.warning_title")}
      </p>
      {t("repeats.warning")
        .split("\n\n")
        .map((p, i) => (
          <p key={i}>{p}</p>
        ))}
    </div>
  );
}

export function RepeatsTab({ opened, followed, q }: { opened: Opened | null; followed: string | null; q: string }) {
  const { t } = useTranslation();
  const r = useRepeats(opened?.path ?? null);
  const fileState = repeatsFileState(opened);
  const items = repeatsShown(r.report, r.shown, followed, q);
  const level = (l: Reliability) => items.filter((x) => x.reliability === l);
  const first = LEVELS.find((l) => level(l).length > 0) ?? "good";
  return (
    <div className="space-y-4">
      <p className="text-sm text-muted-foreground">{t("base_tab.repeats")}</p>
      {fileState === "chip" ? (
        <p className="rounded-lg border border-dashed p-4 text-sm">{t("repeats.needs_sequencing")}</p>
      ) : fileState === "no_index" ? (
        <p className="rounded-lg border border-dashed p-4 text-sm">{t("repeats.needs_index")}</p>
      ) : (
        <>
          <Warning />
          {r.running ? (
            <div className="space-y-2">
              <p className="text-sm">{t("repeats.running")}</p>
              <Progress value={r.progress ? (100 * r.progress.done) / Math.max(1, r.progress.total) : null} />
              <Button variant="outline" size="sm" onClick={r.cancel}>
                {t("repeats.cancel")}
              </Button>
            </div>
          ) : !r.report ? (
            <div className="space-y-3 rounded-lg border p-4 text-sm">
              <p>{t("repeats.before")}</p>
              {r.error && <p className="text-poor">{t(`error.${r.error.code}`, { defaultValue: r.error.detail })}</p>}
              <Button onClick={() => void r.run()}>{t("repeats.analyse")}</Button>
              <p className="text-xs text-muted-foreground">{t("repeats.not_saved")}</p>
            </div>
          ) : !r.shown ? (
            // Only the number, until the person chooses.
            <div className="space-y-3 rounded-lg border p-4 text-sm">
              <p className="font-medium">{t("repeats.hidden", { count: r.report.results.length })}</p>
              <p>{t("repeats.hidden_help")}</p>
              <div className="flex flex-wrap gap-2">
                <Button onClick={r.show}>{t("repeats.show")}</Button>
              </div>
            </div>
          ) : (
            <>
              <div className="no-print flex flex-wrap items-center justify-between gap-2 text-sm">
                <p className="text-muted-foreground">
                  {t("repeats.summary", {
                    count: r.report.results.length,
                    loci: r.report.loci,
                    build: r.report.build,
                    version: r.report.source.date,
                  })}
                </p>
                <Button variant="outline" size="sm" onClick={r.hide}>
                  {t("repeats.hide")}
                </Button>
              </div>
              <Tabs key={first} defaultValue={first}>
                <TabsList className="no-print">
                  {LEVELS.map((l) => (
                    <TabsTrigger key={l} value={l} tip={t(`tip.level_tab.${l}`)}>
                      <Hl on={!!followed && level(l).length > 0}>{t(`reliability.${l}`)}</Hl> <Count n={level(l).length} />
                    </TabsTrigger>
                  ))}
                </TabsList>
                {LEVELS.map((l) => (
                  <TabsContent key={l} value={l} className="space-y-3">
                    <p className="text-sm text-muted-foreground">{t(`repeats.level_${l}`)}</p>
                    <PagedList items={level(l)} render={(x) => <RepeatCard key={x.id} r={x} />} />
                  </TabsContent>
                ))}
              </Tabs>
              {r.report.not_read.length > 0 && (
                <p className="text-xs text-muted-foreground">
                  {t("repeats.not_read", { list: r.report.not_read.map((n) => `${n.gene} (${t(`repeats.not_read_reason.${n.reason}`)})`).join(", ") })}
                </p>
              )}
              <Method report={r.report} />
            </>
          )}
        </>
      )}
    </div>
  );
}

function Method({ report }: { report: RepeatsReport }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-1 text-xs text-muted-foreground">
      <p>{t("repeats.method")}</p>
      <p>
        {t("repeats.credit", { version: `${report.source.date} (${report.source.commit})` })}{" "}
        <button className="underline" onClick={() => void openUrl(report.source.url)}>
          strchive.org
        </button>
      </p>
    </div>
  );
}

function rangeText(t: TFunction, a: RepeatAllele) {
  if (a.high === null) return t("repeats.range_from", { range: t(`repeats.range.${a.range_low}`) });
  if (a.range_low !== a.range_high) return t("repeats.range_between", { a: t(`repeats.range.${a.range_low}`), b: t(`repeats.range.${a.range_high}`) });
  return t(`repeats.range.${a.range}`);
}

function sizeText(t: TFunction, a: RepeatAllele, lng: string) {
  const n = (x: number) => formatNumber(x, lng);
  if (a.source === "spanning") return a.low === a.high && a.low === a.copies ? t("repeats.size_exact", { copies: n(a.copies) }) : t("repeats.size_interval", { copies: n(a.copies), low: n(a.low), high: n(a.high ?? a.copies) });
  if (a.high === null) return t("repeats.size_at_least", { low: n(a.low) });
  return t("repeats.size_long", { copies: n(a.copies), low: n(a.low), high: n(a.high) });
}

export function RepeatCard({ r }: { r: RepeatResult }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const n = (x: number) => formatNumber(x, lng);
  const disease = t(`repeats.disease.${r.id}`, { defaultValue: "" });
  const abnormal = r.status !== "normal";
  const sizes = r.alleles.map((a) => sizeText(t, a, lng)).join(t("repeats.and"));
  const ranges = r.ranges;
  return (
    <ResultCard
      title={r.gene}
      genes={[r.gene]}
      mono
      badges={
        <>
          <ReliabilityBadge r={r.reliability} />
          <Badge variant="secondary" tip={t(`tip.repeats_range.${r.status}`, { defaultValue: "" })}>
            {t(`repeats.range.${r.status}`)}
          </Badge>
          {r.inheritance.map((h) => (
            <Badge key={h} variant="outline" title={t(`repeats.inheritance.${h}`, { defaultValue: h })}>
              {h}
            </Badge>
          ))}
          {r.alleles.some((a) => a.source !== "spanning") && (
            <Badge variant="poor" tip={t("tip.repeats_estimated")}>
              {t("repeats.estimated")}
            </Badge>
          )}
        </>
      }
      subtitle={
        <span>
          {disease || r.disease}
          {!disease ? (
            <span className="text-xs text-muted-foreground"> ({t("condition.english")})</span>
          ) : (
            !lng.startsWith("en") && <span className="text-xs text-muted-foreground" title={r.disease}> ({t("repeats.translated")})</span>
          )}
        </span>
      }
      headline={t("repeats.headline", { motif: r.motif_gene, sizes, count: r.alleles.length })}
      rows={[]}
      details={
        <div className="space-y-3">
          {abnormal && <p className="rounded-md border border-amber-500/60 bg-amber-500/10 p-2 text-xs">{t("repeats.card_warning")}</p>}
          <dl className="grid grid-cols-1 gap-x-4 gap-y-1 text-xs sm:grid-cols-2">
            {r.alleles.map((a, i) => (
              <div key={i}>
                <dt className="text-muted-foreground">{r.alleles.length > 1 ? t("repeats.allele_n", { n: i + 1 }) : t("repeats.allele_one")}</dt>
                <dd>
                  <span className="font-medium">{sizeText(t, a, lng)}</span> · {rangeText(t, a)}
                  <br />
                  <span className="text-muted-foreground">{t(`repeats.source.${a.source}`, { reads: a.reads })}</span>
                </dd>
              </div>
            ))}
          </dl>
          <div className="text-xs">
            <p className="text-muted-foreground">{t("repeats.ranges_title")}</p>
            <p>
              {[
                t("repeats.ranges_normal", { max: n(ranges.normal_max) }),
                ranges.intermediate && t("repeats.ranges_intermediate", { a: n(ranges.intermediate[0]), b: n(ranges.intermediate[1]) }),
                ranges.premutation && t("repeats.ranges_premutation", { a: n(ranges.premutation[0]), b: n(ranges.premutation[1]) }),
                t("repeats.ranges_disease", { min: n(ranges.disease_min) }),
              ]
                .filter(Boolean)
                .join(" · ")}
            </p>
            <p className="mt-1 flex flex-wrap items-center gap-x-2 text-muted-foreground">
              {t("repeats.ranges_sources")}
              {[...ranges.refs, ...(ranges.premutation_source ? [ranges.premutation_source] : [])].map((ref) => {
                const url = refUrl(ref);
                return url ? (
                  <button key={ref} className="underline" onClick={() => void openUrl(url)}>
                    {refLabel(ref)}
                  </button>
                ) : (
                  <span key={ref}>{refLabel(ref)}</span>
                );
              })}
            </p>
          </div>
          <p className="text-xs text-muted-foreground">
            {t("repeats.reads", {
              depth: n(r.depth),
              spanning: n(r.spanning),
              flanking: n(r.flanking),
              in_repeat: n(r.in_repeat),
              length: n(r.read_length),
              position: `${r.chrom}:${n(r.start)}-${n(r.end)}`,
              motif: r.motif,
              reference: n(r.reference_copies),
            })}
            {r.spanning_counts.length > 0 && <> {t("repeats.counts", { list: r.spanning_counts.map(([c, k]) => `${c}×${k}`).join(", ") })}</>}
          </p>
          {r.reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
              {r.reasons.map((x) => (
                <li key={x}>{t(`repeats.reason.${x}`)}</li>
              ))}
            </ul>
          )}
          <div className="no-print">
            <Button variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(strchiveUrl(r.id))}>
              <ExternalLink /> {t("repeats.open_strchive")}
            </Button>
          </div>
          <AlsoIn genes={[r.gene]} current="repeats" />
        </div>
      }
    />
  );
}

/// The printed report: the cards only if the person chose to see them.
export function RepeatsPrint({
  opened,
  section,
  sub,
}: {
  opened: Opened | null;
  section: (title: string, intro: string | null, children: React.ReactNode) => React.ReactNode;
  sub: (title: string, count: number, children: React.ReactNode) => React.ReactNode;
}) {
  const { t } = useTranslation();
  const r = useRepeats(opened?.path ?? null);
  const items = repeatsShown(r.report, r.shown, null, "");
  return section(
    t("repeats.tab"),
    t("base_tab.repeats"),
    !r.report ? (
      <p className="text-sm text-muted-foreground">{t("repeats.print_not_run")}</p>
    ) : !r.shown ? (
      <p className="text-sm text-muted-foreground">{t("repeats.print_hidden", { count: r.report.results.length })}</p>
    ) : (
      <>
        <Warning />
        {LEVELS.map((l) => {
          const xs = items.filter((x) => x.reliability === l);
          return (
            <React.Fragment key={l}>
              {sub(
                t(`reliability.${l}`),
                xs.length,
                xs.map((x) => <RepeatCard key={x.id} r={x} />),
              )}
            </React.Fragment>
          );
        })}
      </>
    ),
  );
}
