// The reference region of the sections that compare you with places (Your traits in history):
// the whole world by default; the user may choose one region to stand out (the one of your
// Ancestry is marked in the list). "world" = no region stands out.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { useApp } from "@/state";
import { regionFromAncestry, WORLD_REGIONS, type ReferenceRegion } from "@/lib/worldRegions";
import { formatPercent } from "@/lib/utils";
import { TipSelect, type TipOption } from "@/components/TipSelect";

export type RegionChoice = (typeof WORLD_REGIONS)[number]["id"] | "world";

/// Names of the Ancestry references, as its tabs show them (proper names, the same in every language).
export const REFERENCE_NAMES: Record<string, string> = { sgdp: "SGDP", hgdp: "HGDP", imputation_panel: "1000 Genomes", aadr_ho: "AADR Human Origins" };

/// The reference region: the whole world until you choose one (never your Ancestry region on
/// its own). The choice is kept in the app state (the same for every page, and saved with the
/// analysis); it lapses when Ancestry gives a different region, e.g. with another file.
/// Choosing analyses nothing. `auto` is your region from Ancestry, to mark it in the list.
export function useReferenceRegion(): { region: RegionChoice; auto: ReferenceRegion | null; chosen: boolean; setRegion: (r: RegionChoice) => void } {
  const { ancestry, regionChoice: choice, setRegionChoice } = useApp();
  const auto = React.useMemo(() => regionFromAncestry(ancestry), [ancestry]);
  const base = auto?.region ?? null;
  const known = choice !== null && (choice.region === "world" || WORLD_REGIONS.some((r) => r.id === choice.region));
  const chosen = known && choice.base === base;
  return {
    region: chosen ? (choice.region as RegionChoice) : "world",
    auto,
    chosen,
    setRegion: (r) => setRegionChoice({ region: r, base }),
  };
}

export function RegionSelect({ region, auto, onChange }: { region: RegionChoice; auto: ReferenceRegion | null; onChange: (r: RegionChoice) => void }) {
  const { t, i18n } = useTranslation();
  const id = React.useId();
  // What each choice means, as a tip on its option (no grey line under the selector).
  const options: TipOption[] = [
    { value: "world", label: t("world_region.world"), tip: auto ? t("world_region.tip_world") : t("world_region.no_ancestry") },
    ...WORLD_REGIONS.map((r) => ({
      value: r.id,
      label: `${t(`world_region.${r.id}`)}${auto?.region === r.id ? ` · ${t("world_region.yours")}` : ""}`,
      tip:
        auto?.region === r.id
          ? t("world_region.from_ancestry", {
              region: t(`world_region.${r.id}`),
              share: formatPercent(auto.share, i18n.language, 0),
              // Each reference gives its own share (they differ by a few points): say which one.
              reference: REFERENCE_NAMES[auto.reference] ?? auto.reference,
            })
          : t("world_region.tip_other", { region: t(`world_region.${r.id}`) }),
    })),
  ];
  return (
    <div className="flex flex-wrap items-center gap-2">
      <label htmlFor={id} className="text-sm font-medium">
        {t("world_region.label")}
      </label>
      <TipSelect id={id} value={region} options={options} onChange={(v) => onChange(v as RegionChoice)} />
    </div>
  );
}
