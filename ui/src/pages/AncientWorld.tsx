// The world models of Ancient populations (see crates/dna-ancient/src/world_model.rs) and the
// selector that chooses what is shown: the model of the whole world (the program's own
// combination of the 11 published models, rotating them with qpAdm) or one of the published
// ones; in the peoples of history, the whole world or one part of it. The world one is the
// default, always; the region from Ancestry only marks its option «· tu región».
// Every option explains itself in a tip (the explanation is not a grey line on the page).
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { AncientPeopleShare, AncientWorldModel } from "@/lib/api";
import type { ReferenceRegion } from "@/lib/worldRegions";
import { formatList, formatPercent, formatPValue } from "@/lib/utils";
import { Button, Tip } from "@/components/ui";
import { TipSelectField, type TipOption } from "@/components/TipSelect";
import { REFERENCE_NAMES } from "@/components/RegionSelect";

/// The choice that is the whole world (also the id of the world model).
export const WORLD = "world";

type T = (k: string, o?: Record<string, unknown>) => string;

/// What a choice means, for its tip in the list and on the name in the card: the world one
/// combines the 11 published models (or all the peoples); a regional one is the published model
/// (or the peoples) of its part of the world and, if that is not your region from Ancestry,
/// it is normal that it does not fit you.
export function choiceTip(
  t: T,
  lng: string,
  o: { kind: "model" | "zone"; world: boolean; paper: string; regions: string[]; auto: ReferenceRegion | null; late?: boolean },
): string {
  // The world model says when the Iron Age and Roman sources were needed (second round).
  if (o.world) return o.late && o.kind === "model" ? `${t("ancient.tip_model_world")} ${t("ancient.tip_world_late")}` : t(`ancient.tip_${o.kind}_world`);
  const base = t(`ancient.tip_${o.kind}_regional`, { paper: o.paper });
  if (o.auto && o.regions.includes(o.auto.region)) {
    const yours = t("world_region.from_ancestry", {
      region: t(`world_region.${o.auto.region}`),
      share: formatPercent(o.auto.share, lng, 0),
      reference: REFERENCE_NAMES[o.auto.reference] ?? o.auto.reference,
    });
    return `${yours} ${base}`;
  }
  return `${base} ${t("ancient.tip_not_yours")}`;
}

/// One option of the list: its name, marked when it is the one of your region.
export function choiceOption(
  t: T,
  lng: string,
  o: { kind: "model" | "zone"; value: string; name: string; paper: string; regions: string[]; auto: ReferenceRegion | null; late?: boolean },
): TipOption {
  const world = o.value === WORLD;
  const yours = !world && !!o.auto && o.regions.includes(o.auto.region);
  return {
    value: o.value,
    label: `${o.name}${yours ? ` · ${t("ancient.choice_yours")}` : ""}`,
    tip: choiceTip(t, lng, { kind: o.kind, world, paper: o.paper, regions: o.regions, auto: o.auto, late: o.late }),
  };
}

/// «Modelo», «Zona», «Época»: a drop-down list with the explanation of each option as a tip.
export function ChoiceSelect({ label, value, options, onChange }: { label: string; value: string; options: TipOption[]; onChange: (v: string) => void }) {
  return <TipSelectField className="no-print" label={label} value={value} options={options} onChange={onChange} />;
}

/// The selectors of a tab in one row, just under its globe.
export function ChoiceRow({ children }: { children: React.ReactNode }) {
  return <div className="no-print flex flex-wrap items-center gap-x-6 gap-y-2">{children}</div>;
}

/// The reasons of a fit as listed. When no mixture fits, «no mixture fits» already says that the
/// one shown does not fit either: «the model does not fit» would repeat it.
export function fitReasons(reasons: string[]): string[] {
  return reasons.includes("no_model_fits") ? reasons.filter((r) => r !== "does_not_fit") : reasons;
}

/// The name of the model or the zone in its card, with the same explanation on hover.
export function ChoiceTitle({ tip, children }: { tip: string; children: React.ReactNode }) {
  return (
    <Tip text={tip}>
      <span className="underline decoration-dotted underline-offset-4">{children}</span>
    </Tip>
  );
}

/// The paper of each source of the world model, as text: «Haak et al. 2015, Nature 522:207–211
/// (doi:10.1038/nature14317)».
export function sourcePapers(w: AncientWorldModel, key: string): { paper: string; doi: string }[] {
  const seen = new Set<string>();
  return w.papers
    .filter((p) => p.key === key)
    .filter((p) => (seen.has(p.doi) ? false : (seen.add(p.doi), true)))
    .map((p) => ({ paper: p.paper, doi: p.doi }));
}

/// What only the world model has: the other mixtures that also fit, how the candidates were
/// chosen, how it was calculated, and the paper of the method.
export function WorldExtras({ w }: { w: AncientWorldModel }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = (k: string) => t(`ancient.component.${k}`);
  const mix = (parts: AncientPeopleShare[]) => formatList(parts.map((p) => `${formatPercent(p.share, lng, 0)} ${name(p.key)}`), lng);
  return (
    <>
      {w.alternatives.length > 0 && (
        <div className="space-y-0.5 text-xs">
          <p className="font-medium">{t("ancient.world_alternatives", { count: w.fitting - 1 })}</p>
          <ul className="list-disc ps-5 text-muted-foreground">
            {w.alternatives.map((a, i) => (
              <li key={i}>
                {mix(a.parts)} ({formatPValue(a.p_value, lng)})
              </li>
            ))}
          </ul>
        </div>
      )}
      <p className="text-xs text-muted-foreground">
        {t("ancient.world_candidates", { pool: w.pool.length - (w.stage === 2 ? 0 : (w.late?.length ?? 0)), list: formatList(w.candidates.map(name), lng) })}
        {w.missing.length > 0 && ` ${t("ancient.world_missing", { list: formatList(w.missing.map(name), lng) })}`}
      </p>
      {(w.late?.length ?? 0) > 0 && <p className="text-xs font-medium">{t(w.stage === 2 ? "ancient.world_stage_2" : "ancient.world_stage_1")}</p>}
      <p className="text-xs text-muted-foreground">
        {t("ancient.world_method", {
          tried: new Intl.NumberFormat(lng).format(w.tried),
          blocks: new Intl.NumberFormat(lng).format(w.blocks),
          count: w.fixed.length,
          fixed: w.fixed.join("; "),
        })}
      </p>
      <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(`https://doi.org/${w.doi}`)}>
        <ExternalLink /> {t("ancient.peoples.open_method")}
      </Button>
      <p className="print-only text-xs">https://doi.org/{w.doi}</p>
    </>
  );
}
