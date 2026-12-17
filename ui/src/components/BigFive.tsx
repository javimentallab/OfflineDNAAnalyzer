// Traits → Mind and behaviour: the single variants the GWAS Catalog associates with four Big
// Five personality traits (extraversion, openness, agreeableness, conscientiousness), one card
// per trait with every variant the file reads (asked by the author, 2-dic). Neuroticism has its
// polygenic score in the same tab. The catalogue does not rate these associations: the cards
// go in «Unrated». Names and texts come from the interface by the trait's key, so they follow
// its language without analysing again.
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { BigFiveStudy, BigFiveTrait, BigFiveVariant, TraitsReport } from "@/lib/api";
import { formatNumber, formatP } from "@/lib/utils";
import { Badge, Button } from "@/components/ui";
import { AlsoIn, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { NeedBase, usePrinting } from "@/components/Section";

/** What goes above the cards: why there are none (old report, no database) and the traits the
 *  catalogue has nothing for. */
export function BigFiveNotes({ traits }: { traits: TraitsReport }) {
  const { t } = useTranslation();
  const printing = usePrinting();
  const p = traits.personality;
  if (!p) return <p className="text-sm text-muted-foreground">{t("big_five.old_report")}</p>;
  if (!p.installed) {
    return printing ? <p className="text-sm text-muted-foreground">{`${t("big_five.needs_gwas")} ${t("print.not_installed")}`}</p> : <NeedBase id="gwas_catalog" adds={t("big_five.needs_gwas")} />;
  }
  const none = p.traits.filter((x) => x.catalogue === 0).map((x) => t(`big_five.noun.${x.key}`));
  if (none.length === 0) return null;
  return <p className="text-sm text-muted-foreground">{t("big_five.none_in_catalogue", { list: none.join(", ") })}</p>;
}

/** Above the cards, once for all of them: how little each variant explains, and what the β is. */
export function BigFiveIntro() {
  const { t } = useTranslation();
  return (
    <div className="space-y-1">
      <p className="rounded-md border px-2 py-1.5 text-xs">{t("big_five.caution")}</p>
      <p className="text-xs text-muted-foreground">{t("big_five.how_read")}</p>
    </div>
  );
}

/** «más extraversión», «menos amabilidad», or that the study does not say. */
function effectText(s: BigFiveStudy, key: string, lng: string, t: TFunction): string {
  const noun = t(`big_five.noun.${key}`);
  const dir = s.direction === 1 ? t("big_five.more", { trait: noun }) : s.direction === -1 ? t("big_five.less", { trait: noun }) : t("big_five.no_direction");
  if (s.effect === null) return dir;
  const value = new Intl.NumberFormat(lng, { maximumFractionDigits: 3, signDisplay: "always" }).format(s.effect);
  return `${dir} (${t(`big_five.size.${s.unit ?? "other"}`, { value })})`;
}

function StudyText({ s }: { s: BigFiveStudy }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const parts = [s.journal, s.n ? t("traits.gwas.n", { n: formatNumber(s.n, lng) }) : null, t("traits.gwas.p", { p: formatP(s.mlog, lng) })].filter(Boolean);
  return (
    <>
      <span className="font-medium">
        {t("big_five.author", { author: s.author })}
        {s.year ? ` (${s.year})` : ""}
      </span>
      {parts.length > 0 && ` · ${parts.join(" · ")}`}
      {s.pubmed && (
        <Button variant="link" size="sm" className="no-print ms-1 h-auto p-0" onClick={() => void openUrl(`https://pubmed.ncbi.nlm.nih.gov/${s.pubmed}/`)}>
          <ExternalLink /> PubMed
        </Button>
      )}
    </>
  );
}

function VariantRow({ v, traitKey }: { v: BigFiveVariant; traitKey: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  // A study that gives the other allele says so next to its effect.
  const other = (s: BigFiveStudy) => (s.allele && s.allele !== v.allele ? `${t("traits.gwas.allele", { allele: s.allele, count: s.copies ?? 0 })}: ` : "");
  return (
    <tr className="border-t align-top" style={{ breakInside: "avoid" }}>
      <td className="py-1 pe-3 font-mono">
        rs{v.rsid}
        {v.genes.length > 0 && ` · ${v.genes.join(", ")}`}
      </td>
      <td className="py-1 pe-3">
        <span className="font-mono">{v.genotype}</span> · {t("traits.copies_of", { count: v.copies, allele: v.allele })}
        {v.strand === "ambiguous" && " †"}
        {v.imputed && ` · ${t("health.deduced").toLowerCase()}`}
      </td>
      <td className="py-1 pe-3">
        {v.studies.map((s) => (
          <p key={`${s.pubmed ?? s.accession}-${s.allele ?? ""}`}>
            {other(s)}
            {effectText(s, traitKey, lng, t)}
          </p>
        ))}
      </td>
      <td className="py-1 pe-3">
        {v.studies.map((s) => (
          <p key={`${s.pubmed ?? s.accession}-${s.allele ?? ""}`}>
            <StudyText s={s} />
          </p>
        ))}
      </td>
    </tr>
  );
}

export function BigFiveCard({ x }: { x: BigFiveTrait }) {
  const { t } = useTranslation();
  const genes = [...new Set(x.variants.flatMap((v) => v.genes))];
  const carried = x.variants.filter((v) => v.copies > 0).length;
  const name = t(`big_five.trait.${x.key}`);
  return (
    <ResultCard
      title={name}
      badges={
        <>
          <ReliabilityBadge r={null} />
          <Badge variant="outline">{t("polygenic.category.personality")}</Badge>
          {x.variants.some((v) => v.imputed) && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      subtitle={<span className="text-muted-foreground">{t(`big_five.what.${x.key}`)}</span>}
      headline={`${t("big_five.read", { count: x.catalogue, read: x.variants.length })} ${t("big_five.carried", { count: carried })}`}
      rows={[]}
      details={
        <>
          <table className="w-full text-xs">
            <thead>
              <tr className="text-start text-muted-foreground">
                <th className="py-1 pe-3 font-normal">{t("health.variant")}</th>
                <th className="py-1 pe-3 font-normal">{t("health.your_genotype")}</th>
                <th className="py-1 pe-3 font-normal">{t("big_five.effect_col")}</th>
                <th className="py-1 pe-3 font-normal">{t("big_five.study_col")}</th>
              </tr>
            </thead>
            <tbody>
              {x.variants.map((v) => (
                <VariantRow key={v.rsid} v={v} traitKey={x.key} />
              ))}
            </tbody>
          </table>
          {x.variants.some((v) => v.strand === "ambiguous") && <p className="text-xs text-muted-foreground">{t("big_five.ambiguous")}</p>}
          {x.variants.some((v) => v.strand === "unchecked") && <p className="text-xs text-muted-foreground">{t("big_five.unchecked")}</p>}
          <AlsoIn genes={genes} current="mind" />
        </>
      }
    />
  );
}
