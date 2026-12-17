// One card for an archaic variant with a studied effect, in Neanderthal and Denisovan (the
// variants that are not about health) and in Health, tab «Archaic variants» (the others): the
// same reading and the same texts, each section with its own level.
import { useTranslation } from "react-i18next";
import type { ArchaicSnpCall, Level } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { Badge } from "@/components/ui";
import { AlsoIn, LinkButton, ReliabilityBadge, ResultCard } from "@/components/ResultCard";

/// What both sections need of a variant (`ArchaicEffect` and `HealthArchaicVariant`).
export interface ArchaicEffectLike {
  id: string;
  genes: string[];
  archaic: string;
  categories: string[];
  reliability: Level;
  reasons: string[];
  title: string;
  effect: string;
  detail: string;
  note: string;
  untranslated: boolean;
  snps: ArchaicSnpCall[];
  copies: number | null;
  imputed: boolean;
  references: { label: string; url: string }[];
}

/// "Neanderthal", "Denisovan"…
export function ArchaicClassBadge({ c }: { c: string }) {
  const { t } = useTranslation();
  return <Badge variant="secondary">{t(`archaic.class.${c}`)}</Badge>;
}

/// Why a result of the archaic tables has its level, or what to keep in mind (`archaic.reason.*`).
export function ArchaicReasons({ reasons }: { reasons: string[] }) {
  const { t } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 ps-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`archaic.reason.${r}`)}</li>
      ))}
    </ul>
  );
}

/// `health`: as the other cards of Health (the gene as title, the variant below it); otherwise
/// as in Neanderthal and Denisovan (the variant as title, its effect below it). `current`: the
/// tab it is in, for «Also in».
export function ArchaicEffectCard({ e, health = false, current }: { e: ArchaicEffectLike; health?: boolean; current: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const headline = e.copies === 0 ? t("archaic.effect_none") : e.copies === 2 ? t("archaic.effect_two") : t("archaic.effect_one");
  return (
    <ResultCard
      title={health ? e.genes[0] : e.title}
      genes={e.genes.slice(0, 1)}
      mono={health}
      badges={
        <>
          <ReliabilityBadge r={e.reliability} />
          <ArchaicClassBadge c={e.archaic} />
          {e.categories.map((c) => (
            <Badge key={c} variant="outline">
              {t(`archaic.category.${c}`)}
            </Badge>
          ))}
          {e.imputed && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
          {e.untranslated && <Badge variant="outline">{t("condition.english")}</Badge>}
        </>
      }
      subtitle={health ? e.title : e.effect}
      headline={headline}
      rows={e.snps
        .filter((s) => s.genotype)
        .map((s) => ({
          genotype: s.genotype!,
          zygosity: t(s.copies === 2 ? "archaic.copies_two" : s.copies === 1 ? "archaic.copies_one" : "archaic.copies_none").toLowerCase(),
          variant: `${s.rsid} · ${s.chrom}:${formatNumber(s.pos, lng)} ${s.reference}>${s.alt}`,
          scoreLabel: t("archaic.col_archaic"),
          score: s.archaic_allele,
        }))}
      details={
        <>
          {health && <p className="text-xs">{e.effect}</p>}
          <p className="text-xs">{e.detail}</p>
          <p className="text-xs text-muted-foreground">{e.note}</p>
          {e.genes.length > 1 && <p className="text-xs text-muted-foreground">{t("archaic.genes_nearby", { list: e.genes.join(", ") })}</p>}
          <ArchaicReasons reasons={e.reasons} />
          <div className="no-print flex flex-wrap gap-x-3">
            {e.references.map((r) => (
              <LinkButton key={r.url} url={r.url} label={r.label} />
            ))}
          </div>
          <p className="print-only text-xs">{e.references.map((r) => `${r.label} (${r.url})`).join("; ")}</p>
          <AlsoIn genes={e.genes} current={current} />
        </>
      }
    />
  );
}
