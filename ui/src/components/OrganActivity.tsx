// Health, tab «Activity by organ» (GTEx eQTL): your variants that make a gene work more or less
// in some organ or tissue, and how much. It describes the activity of a gene, not a disease.
// GTEx gives no classification of how certain a result is, so every card is «Unrated»
// (crates/dna-health/src/organ_activity.rs).
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { HealthReport, OrganGene, OrganSection, OrganTissueEffect } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { Badge, Button, Tip } from "@/components/ui";
import { AlsoIn, LinkButton, ReliabilityBadge, ResultCard, levelKey } from "@/components/ResultCard";
import { LevelTabs, NeedBase, PagedList, usePrinting } from "@/components/Section";
import { PrintLevels } from "@/components/PrintRows";

/** The tab id (`health.tab_name.organ_activity`, `TAB_BASES`). */
export const ORGAN_TAB = "organ_activity";

/** The name of a GTEx tissue in the interface language. */
export function tissueName(t: TFunction, tissue: string): string {
  return t(`organ.tissue.${tissue}`, { defaultValue: tissue.replace(/_/g, " ") });
}

/** The genes of the tab, with the gene followed and the search (gene, organ or rsid). */
export function organShown(health: HealthReport | null, followed: string | null, q: string, t: TFunction): OrganGene[] {
  const s = health?.organ_activity;
  if (!s || s.missing_base) return [];
  return s.genes.filter(
    (g) =>
      (!followed || g.symbol === followed) &&
      (!q ||
        g.symbol.toLowerCase().includes(q) ||
        g.variants.some((v) => (v.rsid !== null && `rs${v.rsid}` === q) || v.tissues.some((x) => tissueName(t, x.tissue).toLowerCase().includes(q)))),
  );
}

/** A change of activity in short: «×4,2», «+45 %», «−96 %». */
function change(fold: number, lng: string): string {
  if (fold >= 100) return "×100+";
  if (fold >= 2) return `×${formatNumber(Math.round(fold * 10) / 10, lng)}`;
  if (fold >= 1) return `+${formatPercent(fold - 1, lng, 0)}`;
  return `−${formatPercent(1 - fold, lng, 0)}`;
}

/** At least double or half: «a lot» more or less. */
const large = (x: OrganTissueEffect, minFold: number) => x.fold >= minFold || x.fold <= 1 / minFold;

function list(t: TFunction, names: string[]): string {
  const shown = names.slice(0, 3);
  return names.length > 3 ? t("organ.list_more", { list: shown.join(", "), count: names.length - 3 }) : shown.join(", ");
}

/** One sentence: in which organs the gene works a lot more or a lot less with your variants. */
function headline(t: TFunction, g: OrganGene, minFold: number): string {
  const all = g.variants.flatMap((v) => v.tissues).filter((x) => large(x, minFold));
  const names = (up: boolean) => [...new Set(all.filter((x) => (x.fold > 1) === up).map((x) => tissueName(t, x.tissue)))];
  const more = names(true);
  const less = names(false);
  // «Con tu variante» or «Con tus variantes».
  const count = g.variants.length;
  if (more.length && less.length) return t("organ.headline_both", { more: list(t, more), less: list(t, less), count });
  if (more.length) return t("organ.headline_more", { list: list(t, more), count });
  return t("organ.headline_less", { list: list(t, less), count });
}

/** The tissues of one variant: organ, change and GTEx's certainty. */
function TissueTable({ tissues }: { tissues: OrganTissueEffect[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const printing = usePrinting();
  const [all, setAll] = React.useState(false);
  const FIRST = 6;
  const shown = all || printing ? tissues : tissues.slice(0, FIRST);
  return (
    <div className="space-y-1">
      {/* Fixed column widths: the columns stay put when the list opens and line up with the
          other variants' tables in the same card. */}
      <table className="w-full table-fixed text-xs">
        <colgroup>
          <col className="w-[55%]" />
          <col className="w-[25%]" />
          <col className="w-[20%]" />
        </colgroup>
        <thead>
          <tr className="text-start text-muted-foreground">
            <th className="font-normal">{t("organ.col_tissue")}</th>
            <th className="font-normal">
              <Tip text={t("organ.col_change_tip")}>{t("organ.col_change")}</Tip>
            </th>
            <th className="font-normal">
              <Tip text={t("organ.col_pip_tip")}>{t("organ.col_pip")}</Tip>
            </th>
          </tr>
        </thead>
        <tbody>
          {shown.map((x) => (
            <tr key={x.tissue}>
              <td>{tissueName(t, x.tissue)}</td>
              <td className="font-mono">
                {change(x.fold, lng)} <span className="font-sans text-muted-foreground">({t(x.fold >= 1 ? "organ.more" : "organ.less")})</span>
              </td>
              {/* Down, so that 99.6 % is not shown as a certain 100 %. */}
              <td>{formatPercent(Math.floor(x.pip * 100) / 100, lng, 0)}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {!printing && tissues.length > FIRST && (
        <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => setAll(!all)}>
          {all ? t("health.less") : t("organ.all_tissues", { count: tissues.length })}
        </Button>
      )}
    </div>
  );
}

export function OrganGeneCard({ g, minFold }: { g: OrganGene; minFold: number }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      // Long tables (up to 27 organs a variant): on paper it may go on in the next page (9-dic).
      printLoose={g.variants.length > 1 || g.variants.reduce((n, v) => n + v.tissues.length, 0) > 8}
      title={g.symbol}
      genes={[g.symbol]}
      mono
      badges={
        <>
          <ReliabilityBadge r={g.reliability} />
          <Badge variant="secondary" tip={t("organ.badge_tip")}>
            {t("organ.badge")}
          </Badge>
          {g.variants.some((v) => v.imputed) && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      headline={headline(t, g, minFold)}
      rows={g.variants.map((v) => ({
        genotype: v.genotype,
        zygosity: t("organ.copies", { count: v.copies, allele: v.alternate }),
        variant: `${v.rsid ? `rs${v.rsid} · ` : ""}${v.chrom}:${formatNumber(v.pos, lng)} ${v.reference}>${v.alternate}`,
        scoreLabel: t("organ.col_organs"),
        score: formatNumber(v.tissues.length, lng),
        scoreTip: t("organ.col_organs_tip"),
      }))}
      details={
        <>
          {g.variants.map((v) => (
            <div key={`${v.chrom}-${v.pos}-${v.alternate}`} className="space-y-1">
              {g.variants.length > 1 && <p className="text-xs font-medium">{`${v.rsid ? `rs${v.rsid}` : `${v.chrom}:${v.pos}`} ${v.reference}>${v.alternate}`}</p>}
              <TissueTable tissues={v.tissues} />
            </div>
          ))}
          {/* «Not a disease» and «measured by GTEx» go once, in the intro (they were in each card, 9-dic). */}
          {g.reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 ps-5 text-xs text-muted-foreground">
              {g.reasons.map((r) => (
                <li key={r}>{t(`reason.${r}`)}</li>
              ))}
            </ul>
          )}
          {g.medlineplus && <p className="text-xs">{t("organ.what_gene_medline")}</p>}
          <div className="no-print flex flex-wrap gap-x-3">
            {g.medlineplus && <LinkButton url={g.medlineplus.url} label={t("organ.open_medline")} />}
            <LinkButton url={`https://gtexportal.org/home/gene/${encodeURIComponent(g.symbol)}`} label={t("organ.open_gtex")} />
          </div>
          <AlsoIn genes={[g.symbol]} current={ORGAN_TAB} />
        </>
      }
    />
  );
}

/** What the tab shows and what it leaves out. */
function Intro({ s }: { s: OrganSection }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <div className="space-y-1 text-sm">
      <p className="text-muted-foreground">{t("organ.intro")}</p>
      <p className="text-muted-foreground">{t("organ.kept", { pip: formatPercent(s.min_pip, lng, 0), fold: formatNumber(s.min_fold, lng) })}</p>
      {s.other_genes > 0 && <p className="text-muted-foreground">{t("organ.other_genes", { count: s.other_genes, n: formatNumber(s.other_genes, lng) })}</p>}
      <p className="text-xs text-muted-foreground">
        {t("organ.not_disease")} {t("organ.how_much")}
      </p>
    </div>
  );
}

/** GTEx's licence asks to say where the data came from and when. */
export function OrganCredit({ health }: { health: HealthReport }) {
  const { t } = useTranslation();
  const used = health.bases_used.find((b) => b.id === "gtex_eqtl");
  if (!used) return null;
  return <p className="text-xs text-muted-foreground">{t("organ.credit", { version: used.version })}</p>;
}

export function OrganActivityTab({ health, list, followed }: { health: HealthReport; list: OrganGene[]; followed: boolean }) {
  const { t } = useTranslation();
  const s = health.organ_activity;
  if (!s) return <p className="text-sm">{t("organ.old_report")}</p>;
  if (s.missing_base) return <NeedBase id={s.missing_base} adds={t(s.missing_base === "gtex_eqtl" ? "organ.needs_gtex" : "organ.needs_lift")} />;
  return (
    <>
      <Intro s={s} />
      <LevelTabs
        levels={list.map((g) => g.reliability)}
        followed={followed}
        render={(k) => <PagedList items={list.filter((g) => levelKey(g.reliability) === k)} render={(g) => <OrganGeneCard key={g.ensembl} g={g} minFold={s.min_fold} />} />}
      />
      <OrganCredit health={health} />
    </>
  );
}

export function OrganActivityPrint({ health }: { health: HealthReport }) {
  const { t } = useTranslation();
  const s = health.organ_activity;
  if (!s) return <p className="text-sm text-muted-foreground">{t("organ.old_report")}</p>;
  if (s.missing_base) return <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>;
  return (
    <>
      <Intro s={s} />
      <PrintLevels levels={s.genes.map((g) => g.reliability)}>
        {(k) => s.genes.filter((g) => levelKey(g.reliability) === k).map((g) => <OrganGeneCard key={g.ensembl} g={g} minFold={s.min_fold} />)}
      </PrintLevels>
      <OrganCredit health={health} />
    </>
  );
}
