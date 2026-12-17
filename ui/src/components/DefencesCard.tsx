// Tab «Defences against infections» of Health: common, well-studied variants that make a person
// more resistant or more vulnerable to particular infections. One card per variant read in the
// file (what it does, what none, one or two copies mean, its trade-off, the population the
// evidence comes from, the articles), by level (Reliable / Some doubt / Unreliable / Unrated).
import { useTranslation } from "react-i18next";
import type { HealthDefence, HealthDefences, HealthReport } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { Badge } from "@/components/ui";
import { AlsoIn, LinkButton, ReliabilityBadge, ResultCard, levelKey } from "@/components/ResultCard";
import { LevelTabs, PagedList } from "@/components/Section";
import { PrintLevels } from "@/components/PrintRows";
import { UnreadNote, type UnreadItem } from "@/components/UnreadNote";

/// The variants the file reads (a line of it, or a reference it assumes), with the gene followed
/// and the search.
/// `read` false: those it does not read, left out of the sub-tabs and said above them.
export function defencesShown(health: Pick<HealthReport, "defences"> | null, followed: string | null, q: string, read = true): HealthDefence[] {
  return (health?.defences?.variants ?? []).filter(
    (v) =>
      (v.copies !== null || v.genotype !== null) === read &&
      (!followed || v.genes.includes(followed)) &&
      (!q || v.genes.some((g) => g.toLowerCase().includes(q)) || v.title.toLowerCase().includes(q) || v.infections.toLowerCase().includes(q) || `rs${v.rsid}` === q),
  );
}

export function DefenceCard({ v, current = "defences" }: { v: HealthDefence; current?: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const lowered = !!v.source_level && !!v.reliability && v.source_level !== v.reliability;
  const reasons = v.reasons.map((r) => t(`defences.reason.${r}`));
  const copies = v.copies;
  const text = copies === 0 ? v.none : copies === 1 ? v.one : copies === 2 ? v.two : null;
  const zygosity = copies === 0 ? t("defences.copies_none") : copies === 1 ? t("defences.copies_one") : copies === 2 ? t("defences.copies_two") : "";
  return (
    <ResultCard
      title={v.genes.join(", ")}
      genes={v.genes}
      mono
      lowered={lowered ? { from: v.source_level, to: v.reliability, reasons } : undefined}
      badges={
        <>
          <ReliabilityBadge r={v.reliability} />
          {v.infections.split(";").map((x) => (
            <Badge key={x} variant="outline">
              {x.trim()}
            </Badge>
          ))}
          {v.imputed && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
          {v.untranslated && <Badge variant="outline">{t("condition.english")}</Badge>}
        </>
      }
      subtitle={v.title}
      headline={text ?? t("defences.unreadable")}
      rows={[
        {
          genotype: v.genotype ?? "—",
          zygosity: zygosity.toLowerCase(),
          variant: `rs${v.rsid} · ${v.chrom}:${formatNumber(v.pos, lng)} ${v.change}`,
          ...(v.stars !== null ? { stars: v.stars } : { scoreLabel: t("defences.col_allele"), score: v.allele, scoreTip: t("defences.col_allele_tip") }),
        },
      ]}
      details={
        <>
          <p className="text-xs">{v.what}</p>
          <div className="space-y-0.5 text-xs">
            <p className="text-muted-foreground">{t("defences.all_copies")}</p>
            <ul className="list-disc space-y-0.5 ps-5">
              {([v.none, v.one, v.two] as const).map((x, i) => (
                <li key={i} className={copies === i ? "font-medium" : "text-muted-foreground"}>
                  {x}
                </li>
              ))}
            </ul>
          </div>
          <p className="text-xs">{v.tradeoff}</p>
          <p className="text-xs text-muted-foreground">{v.population}</p>
          {v.stars !== null && <p className="text-xs text-muted-foreground">{t("defences.level_clinvar", { stars: v.stars })}</p>}
          {v.level_note && <p className="text-xs text-muted-foreground">{v.level_note}</p>}
          {/* Why the level went down is in the warning above; otherwise, what to keep in mind. */}
          {!lowered && reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 ps-5 text-xs text-muted-foreground">
              {reasons.map((r) => (
                <li key={r}>{r}</li>
              ))}
            </ul>
          )}
          <div className="no-print flex flex-wrap gap-x-3">
            {v.references.map((r) => (
              <LinkButton key={r.url} url={r.url} label={r.label} />
            ))}
          </div>
          <p className="print-only text-xs">{v.references.map((r) => `${r.label} (${r.url})`).join("; ")}</p>
          <AlsoIn genes={v.genes} current={current} />
        </>
      }
      clinvarIds={v.clinvar_id ? [v.clinvar_id] : []}
    />
  );
}

/// Tab «Defences against infections»: the sub-tabs are the levels (Unrated when no database
/// classifies the variant).
export function DefencesTab({ d, list, unread, followed }: { d: HealthDefences | undefined; list: HealthDefence[]; unread: HealthDefence[]; followed: boolean }) {
  const { t } = useTranslation();
  if (!d) return <p className="text-sm">{t("defences.old_report")}</p>;
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("defences.intro")}</p>
      <UnreadNote items={unreadDefences(unread)} />
      <LevelTabs
        levels={list.map((v) => v.reliability)}
        followed={followed}
        render={(k) => <PagedList items={list.filter((v) => levelKey(v.reliability) === k)} render={(v) => <DefenceCard key={v.id} v={v} />} />}
      />
    </>
  );
}

/// The printed report: every variant read, by level.
export function DefencesPrint({ d }: { d: HealthDefences | undefined }) {
  const { t } = useTranslation();
  if (!d) return <p className="text-sm text-muted-foreground">{t("defences.old_report")}</p>;
  const list = d.variants.filter((v) => v.copies !== null || v.genotype !== null);
  const unread = d.variants.filter((v) => v.copies === null && v.genotype === null);
  return (
    <>
      <UnreadNote items={unreadDefences(unread)} />
      <PrintLevels levels={list.map((v) => v.reliability)}>
        {(k) => list.filter((v) => levelKey(v.reliability) === k).map((v) => <DefenceCard key={v.id} v={v} />)}
      </PrintLevels>
    </>
  );
}

/// The variants of the tab the file does not read, with their rsID.
function unreadDefences(list: HealthDefence[]): UnreadItem[] {
  return list.map((v) => ({ title: v.title, genes: v.genes, rsids: [`rs${v.rsid}`] }));
}

/// What the file reads of the variants (in the coverage fold of Health).
export function DefencesCoverage({ d }: { d: HealthDefences | undefined }) {
  const { t } = useTranslation();
  if (!d) return null;
  const unread = d.variants.filter((v) => v.copies === null && v.genotype === null);
  return (
    <>
      <p>{t("health.defences_coverage", { read: d.variants.length - unread.length, total: d.variants.length })}</p>
      {unread.length > 0 && <p className="text-muted-foreground">{t("defences.coverage_unread", { list: unread.map((v) => v.title).join("; ") })}</p>}
    </>
  );
}
