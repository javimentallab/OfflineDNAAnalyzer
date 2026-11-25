// The reference region of the sections that compare you with places (Your traits in history,
// Ancient populations): chosen from your Ancestry result, and changeable here. "world" = no
// region stands out.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { useApp } from "@/state";
import { regionFromAncestry, WORLD_REGIONS, type ReferenceRegion } from "@/lib/worldRegions";
import { formatPercent } from "@/lib/utils";

export type RegionChoice = (typeof WORLD_REGIONS)[number]["id"] | "world";

/// Names of the Ancestry references, as its tabs show them (proper names, the same in every language).
const REFERENCE_NAMES: Record<string, string> = { sgdp: "SGDP", hgdp: "HGDP", imputation_panel: "1000 Genomes", aadr_ho: "AADR Human Origins" };

/// The reference region: the one from your Ancestry until you choose another. The choice is
/// kept in the app state (the same for every page, and saved with the analysis); it lapses
/// when Ancestry gives a different region, e.g. with another file. Choosing analyses nothing.
export function useReferenceRegion(): { region: RegionChoice; auto: ReferenceRegion | null; chosen: boolean; setRegion: (r: RegionChoice) => void } {
  const { ancestry, regionChoice: choice, setRegionChoice } = useApp();
  const auto = React.useMemo(() => regionFromAncestry(ancestry), [ancestry]);
  const base = auto?.region ?? null;
  const known = choice !== null && (choice.region === "world" || WORLD_REGIONS.some((r) => r.id === choice.region));
  const chosen = known && choice.base === base;
  return {
    region: chosen ? (choice.region as RegionChoice) : (base ?? "world"),
    auto,
    chosen,
    setRegion: (r) => setRegionChoice({ region: r, base }),
  };
}

export function RegionSelect({ region, auto, onChange }: { region: RegionChoice; auto: ReferenceRegion | null; onChange: (r: RegionChoice) => void }) {
  const { t, i18n } = useTranslation();
  const id = React.useId();
  return (
    <div className="space-y-1">
      <div className="flex flex-wrap items-center gap-2">
        <label htmlFor={id} className="text-sm font-medium">
          {t("world_region.label")}
        </label>
        <select id={id} className="h-9 rounded-md border bg-background px-2 text-sm" value={region} onChange={(e) => onChange(e.target.value as RegionChoice)}>
          <option value="world">{t("world_region.world")}</option>
          {WORLD_REGIONS.map((r) => (
            <option key={r.id} value={r.id}>
              {t(`world_region.${r.id}`)}
              {auto?.region === r.id ? ` · ${t("world_region.yours")}` : ""}
            </option>
          ))}
        </select>
      </div>
      <p className="text-xs text-muted-foreground">
        {auto
          ? t("world_region.from_ancestry", {
              region: t(`world_region.${auto.region}`),
              share: formatPercent(auto.share, i18n.language, 0),
              // Each reference gives its own share (they differ by a few points): say which one.
              reference: REFERENCE_NAMES[auto.reference] ?? auto.reference,
            })
          : t("world_region.no_ancestry")}
      </p>
    </div>
  );
}
