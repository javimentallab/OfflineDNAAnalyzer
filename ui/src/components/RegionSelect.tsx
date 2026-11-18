// The reference region of the sections that compare you with places (Your traits in history,
// Ancient populations): chosen from your Ancestry result, and changeable here. "world" = no
// region stands out.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { useApp } from "@/state";
import { regionFromAncestry, WORLD_REGIONS, type ReferenceRegion } from "@/lib/worldRegions";
import { formatPercent } from "@/lib/utils";

export type RegionChoice = (typeof WORLD_REGIONS)[number]["id"] | "world";

/// The reference region: the one from your Ancestry until you choose another (the choice is
/// forgotten when Ancestry gives a different region, e.g. with another file).
export function useReferenceRegion(): { region: RegionChoice; auto: ReferenceRegion | null; chosen: boolean; setRegion: (r: RegionChoice) => void } {
  const { ancestry } = useApp();
  const auto = React.useMemo(() => regionFromAncestry(ancestry), [ancestry]);
  const [choice, setChoice] = React.useState<{ region: RegionChoice; base: string | null } | null>(null);
  const base = auto?.region ?? null;
  const chosen = choice !== null && choice.base === base;
  return {
    region: chosen ? choice.region : (base ?? "world"),
    auto,
    chosen,
    setRegion: (r) => setChoice({ region: r, base }),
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
          ? t("world_region.from_ancestry", { region: t(`world_region.${auto.region}`), share: formatPercent(auto.share, i18n.language, 0) })
          : t("world_region.no_ancestry")}
      </p>
    </div>
  );
}
