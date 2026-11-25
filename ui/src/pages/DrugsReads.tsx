// Medicines: what the reads of a whole genome (BAM or CRAM) give that a chip cannot: HLA typing
// (tab, card, coverage and print) and the reading of CYP2D6.
import { useTranslation } from "react-i18next";
import type { GeneCall, HlaDetail, SeqPgx } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, ReliabilityBadge, ResultCard, type VariantRow } from "@/components/ResultCard";
import { Count, Hl, PagedList } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";
import { ShortNote } from "@/components/ShortNote";

const RELIABILITY = ["good", "fair", "poor"] as const;

/// HLA genes for the followed gene and the search.
export function hlaFilter(reads: SeqPgx | undefined, followed: string | null, q: string): HlaDetail[] {
  return (reads?.hla ?? []).filter(
    (h) => (!followed || h.gene === followed) && (!q || h.gene.toLowerCase().includes(q) || h.alleles.some((a) => a.name.toLowerCase().includes(q) || a.also.some((x) => x.toLowerCase().includes(q)))),
  );
}

/// The alleles CPIC asks about, as the call says them (`*57:01 positive, *15:02 negative`).
export function hlaPhenotypeText(c: GeneCall, t: (k: string, o?: Record<string, unknown>) => string): string {
  if (!c.phenotype) return "—";
  return c.phenotype
    .split(", ")
    .map((x) => {
      const [target, word] = x.split(" ");
      const maybe = x.includes("(?)");
      const allele = `${c.gene}${target}`;
      if (word === "positive") return t(maybe ? "drugs.hla_allele_maybe" : "drugs.hla_allele_positive", { allele });
      return t("drugs.hla_allele_negative", { allele });
    })
    .join(" · ");
}

function NeedBase() {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === "imgt_hla");
  return (
    <>
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

/// The warning of the HLA tab and of its printed part.
function ExperimentalNotice() {
  const { t } = useTranslation();
  return (
    <ShortNote
      className="border-amber-500/60 bg-amber-500/10"
      short={
        <>
          <span className="font-medium">{t("drugs.hla_experimental_title")}:</span> {t("drugs.hla_experimental_short")}
        </>
      }
      more={t("note.detail")}
      detail={t("drugs.hla_experimental_body")}
    />
  );
}

function HlaCard({ h, call }: { h: HlaDetail; call: GeneCall | undefined }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const rows: VariantRow[] = h.alleles.map((a) => ({
    genotype: a.name,
    variant: h.gene,
    variantLabel: t("drugs.gene_col"),
    scoreLabel: t("drugs.hla_same_exons_label"),
    score: a.also.length > 0 ? String(a.also.length) : "—",
  }));
  const withAlso = h.alleles.filter((a) => a.also.length > 0);
  return (
    <ResultCard
      title={h.gene}
      genes={[h.gene]}
      mono
      badges={
        <>
          <ReliabilityBadge r={h.reliability} />
          <Badge variant="outline" tip={t("tip.hla_experimental")}>
            {t("drugs.hla_experimental_tag")}
          </Badge>
          <Badge variant="outline">{t("drugs.reads_reading")}</Badge>
        </>
      }
      subtitle={t("drugs.hla_reads", { reads: formatNumber(h.reads, lng), depth: `${h.depth.toFixed(1)}x`, covered: formatPercent(h.covered, lng, 0) })}
      headline={h.alleles.map((a) => a.name).join(" · ")}
      rows={rows}
      details={
        <div className="space-y-1 text-xs text-muted-foreground">
          <p className="rounded-md border border-amber-500/60 bg-amber-500/10 p-2 text-foreground">{t("drugs.hla_experimental_card")}</p>
          {call && call.phenotype && <p className="text-foreground">{t("drugs.hla_for_medicines", { list: hlaPhenotypeText(call, t) })}</p>}
          {withAlso.map((a) => (
            <p key={a.name}>
              <span className="font-mono">{a.name}</span>: {t("drugs.hla_same_exons", { count: a.also.length, list: `${a.also.slice(0, 8).join(", ")}${a.also.length > 8 ? "…" : ""}` })}
            </p>
          ))}
          <p>{t("drugs.hla_margin", { margin: h.margin >= 99 ? "99+" : h.margin.toFixed(1) })}</p>
          <p>{t("drugs.hla_mismatch", { rate: h.mismatch_rate.toFixed(2) })}</p>
          {call?.notes
            .filter((n) => n !== "from_reads" && n !== "experimental")
            .map((n) => (
              <p key={n}>{t(`call_note.${n}`)}</p>
            ))}
          <AlsoIn genes={[h.gene]} current="hla" />
        </div>
      }
    />
  );
}

/// The HLA tab: one row of sub-tabs, Reliable / Doubtful / Unreliable.
export function HlaTab({ reads, list, followed, calls }: { reads: SeqPgx | undefined; list: HlaDetail[]; followed: string | null; calls: GeneCall[] }) {
  const { t } = useTranslation();
  const body = () => {
    if (!reads) return <p className="text-sm">{t("drugs.hla_needs_reads")}</p>;
    if (reads.hla_base_missing) return <NeedBase />;
    if (reads.hla.length === 0) return <p className="text-sm">{t("drugs.hla_not_read")}</p>;
    return (
      <Tabs defaultValue="poor">
        <TabsList className="no-print">
          {RELIABILITY.map((rel) => {
            const n = list.filter((h) => h.reliability === rel).length;
            return (
              <TabsTrigger key={rel} value={rel} tip={t(`tip.level_tab.${rel}`)}>
                <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
              </TabsTrigger>
            );
          })}
        </TabsList>
        {RELIABILITY.map((rel) => (
          <TabsContent key={rel} value={rel} className="space-y-3">
            <PagedList items={list.filter((h) => h.reliability === rel)} render={(h) => <HlaCard key={h.gene} h={h} call={calls.find((c) => c.gene === h.gene)} />} />
          </TabsContent>
        ))}
      </Tabs>
    );
  };
  return (
    <>
      {/* Only typing from reads is experimental: a chip or a VCF types nothing. */}
      {reads && <ExperimentalNotice />}
      {body()}
    </>
  );
}

/// The HLA part of the printed report: every level, whatever tab is open.
export function HlaPrint({ reads, calls }: { reads: SeqPgx | undefined; calls: GeneCall[] }) {
  const { t } = useTranslation();
  return (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">HLA</h2>
      <p className="text-sm">{t("base_tab.imgt_hla")}</p>
      {reads && <ExperimentalNotice />}
      {!reads ? (
        <p className="text-sm">{t("drugs.hla_needs_reads")}</p>
      ) : reads.hla_base_missing ? (
        <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
      ) : (
        RELIABILITY.map((rel) => {
          const list = reads.hla.filter((h) => h.reliability === rel);
          return (
            <div key={rel} className="space-y-2">
              <h3 className="text-base font-semibold">
                {t(`reliability.${rel}`)} ({list.length})
              </h3>
              {list.length === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : list.map((h) => <HlaCard key={h.gene} h={h} call={calls.find((c) => c.gene === h.gene)} />)}
            </div>
          );
        })
      )}
    </section>
  );
}

/// Coverage: how CYP2D6 and HLA were read from the reads, and what it cannot say.
export function ReadsCoverage({ reads }: { reads: SeqPgx | undefined }) {
  const { t } = useTranslation();
  if (!reads) return null;
  const d = reads.cyp2d6;
  const untyped = reads.hla.filter((h) => h.alleles.length === 0).map((h) => h.gene);
  return (
    <>
      {d && (
        <p>
          <span className="font-mono font-medium">CYP2D6</span>:{" "}
          {t("drugs.reads_cyp2d6", {
            total: d.total_copies.toFixed(1),
            d6: d.profile.map((x) => (x === null ? "?" : x.toFixed(1))).join(" · "),
            gene: `${d.gene_depth.toFixed(0)}x`,
            base: `${d.baseline_depth.toFixed(0)}x`,
            copies: d.copies.join(", "),
          })}
          {d.alternatives > 1 && ` ${t("drugs.reads_cyp2d6_alt", { count: d.alternatives - 1 })}`}
          {d.unexplained.length > 0 && ` ${t("drugs.reads_cyp2d6_unexplained", { list: d.unexplained.join(", ") })}`}
        </p>
      )}
      {reads.hla_base_missing && <p>{t("drugs.reads_needs_base")}</p>}
      {untyped.length > 0 && <p>{t("drugs.hla_unreadable", { genes: untyped.join(", ") })}</p>}
      {reads.error && <p className="text-muted-foreground">{t("drugs.reads_error", { error: reads.error })}</p>}
      <p>{t("drugs.reads_limits")}</p>
    </>
  );
}
