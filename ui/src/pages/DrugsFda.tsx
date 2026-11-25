// Medicines: the FDA Table of Pharmacogenetic Associations (tab, card, coverage and print).
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { FdaFinding, FdaResult } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, ReliabilityBadge, ResultCard, type VariantRow } from "@/components/ResultCard";
import { Count, Hl, PagedList, firstLevel } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";

const RELIABILITY = ["good", "fair", "poor"] as const;
const FDA_URL = "https://www.fda.gov/medical-devices/precision-medicine/table-pharmacogenetic-associations";

/// Findings for the followed gene and the search.
export function fdaFilter(fda: FdaResult | undefined, followed: string | null, q: string): FdaFinding[] {
  return (fda?.findings ?? []).filter(
    (f) =>
      (!followed || f.genes.includes(followed)) &&
      (!q || f.drug.toLowerCase().includes(q) || f.genes.some((g) => g.toLowerCase().includes(q)) || f.subgroup.toLowerCase().includes(q)),
  );
}

function cap(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}

function NeedFda() {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === "fda_pgx");
  return (
    <>
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

/// The FDA tab: one row of sub-tabs, Reliable / Doubtful / Unreliable.
export function FdaTab({ fda, list, followed }: { fda: FdaResult | undefined; list: FdaFinding[]; followed: string | null }) {
  const { t } = useTranslation();
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("base_tab.fda_pgx")}</p>
      {!fda?.installed ? (
        <NeedFda />
      ) : (
        <Tabs defaultValue={firstLevel((rel) => list.filter((f) => f.reliability === rel).length)}>
          <TabsList className="no-print">
            {RELIABILITY.map((rel) => {
              const n = list.filter((f) => f.reliability === rel).length;
              return (
                <TabsTrigger key={rel} value={rel} tip={t(`tip.level_tab.${rel}`)}>
                  <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                </TabsTrigger>
              );
            })}
          </TabsList>
          {RELIABILITY.map((rel) => (
            <TabsContent key={rel} value={rel} className="space-y-3">
              <p className="text-sm text-muted-foreground">{t(`fda_rel.${rel}`)}</p>
              <PagedList items={list.filter((f) => f.reliability === rel)} render={(f) => <FdaCard key={`${f.section}-${f.drug}-${f.genes.join()}`} f={f} url={fda.url} />} />
            </TabsContent>
          ))}
        </Tabs>
      )}
    </>
  );
}

/// What was read of each gene: a diplotype with its phenotype, or genotypes by rsid.
function readingRows(f: FdaFinding, t: (k: string, o?: Record<string, unknown>) => string): VariantRow[] {
  return f.readings.map((r) => {
    const parts = r.value.split(" · ").map((x) => x.trim());
    const byRsid = parts.every((x) => /^rs\d+ /.test(x));
    return {
      genotype: byRsid ? parts.map((x) => x.split(" ")[1]).join(" · ") : r.value.split("Reference").join(t("drugs.reference_allele")),
      variant: byRsid ? parts.map((x) => x.split(" ")[0]).join(" · ") : r.gene,
      variantLabel: byRsid ? undefined : t("drugs.gene_col"),
      scoreLabel: t("drugs.fda_phenotype"),
      score: r.phenotype ? t(`cpic_pheno.${r.phenotype}`, { defaultValue: r.phenotype }) : "—",
    };
  });
}

export function FdaCard({ f, url }: { f: FdaFinding; url?: string }) {
  const { t } = useTranslation();
  return (
    <ResultCard
      title={cap(f.drug)}
      genes={f.genes}
      lowered={{ from: f.source_level, to: f.reliability }}
      badges={
        <>
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="outline" tip={t(`tip.fda.${f.section}`, { defaultValue: "" })}>
            {t("drugs.fda_section_tag", { n: f.section })}
          </Badge>
          {f.imputed && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      subtitle={t("drugs.fda_group", { group: f.subgroup })}
      headline={f.description}
      rows={readingRows(f, t)}
      details={
        <>
          <p className="text-xs text-muted-foreground">{t(`fda_section.${f.section}`, { defaultValue: "" })}</p>
          {f.translated && <p className="text-xs text-muted-foreground">{t("drugs.fda_translated")}</p>}
          <Button variant="link" size="sm" className="no-print h-auto" onClick={() => void openUrl(url || FDA_URL)}>
            <ExternalLink /> {t("drugs.fda_link")}
          </Button>
          <AlsoIn genes={f.genes} current="fda" />
        </>
      }
    />
  );
}

/// Coverage: what the table has, what your file could not say.
export function FdaCoverage({ fda }: { fda: FdaResult | undefined }) {
  const { t, i18n } = useTranslation();
  if (!fda?.installed) return null;
  return (
    <>
      <p>{t("drugs.fda_coverage", { total: formatNumber(fda.total, i18n.language), found: formatNumber(fda.findings.length, i18n.language) })}</p>
      {fda.no_change.length > 0 && (
        <p>
          <span className="font-medium">{t("drugs.fda_no_change")}</span> {fda.no_change.join(", ")}.
        </p>
      )}
      {fda.unreadable.length > 0 && <p>{t("drugs.fda_unreadable", { genes: fda.unreadable.join(", ") })}</p>}
      {fda.not_read.length > 0 && <p>{t("drugs.fda_not_read", { genes: fda.not_read.join(", ") })}</p>}
    </>
  );
}

/// The FDA part of the printed report: every level, whatever tab is open.
export function FdaPrint({ fda }: { fda: FdaResult | undefined }) {
  const { t } = useTranslation();
  return (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">FDA</h2>
      <p className="text-sm">{t("base_tab.fda_pgx")}</p>
      {!fda?.installed ? (
        <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
      ) : (
        RELIABILITY.map((rel) => {
          const list = fda.findings.filter((f) => f.reliability === rel);
          return (
            <div key={rel} className="space-y-2">
              <h3 className="text-base font-semibold">
                {t(`reliability.${rel}`)} ({list.length})
              </h3>
              <p className="text-sm text-muted-foreground">{t(`fda_rel.${rel}`)}</p>
              {list.length === 0 ? (
                <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
              ) : (
                list.map((f) => <FdaCard key={`${f.section}-${f.drug}-${f.genes.join()}`} f={f} url={fda.url} />)
              )}
            </div>
          );
        })
      )}
    </section>
  );
}
