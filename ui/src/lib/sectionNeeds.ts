// Databases each section cannot work without, as its page decides it (keep both in step).
// Used by "Analyse everything" to skip, and name, the sections that cannot run yet.
import type { BaseView, Build } from "@/lib/api";
import type { Section } from "@/state";

/// The ten sections in the order of the menu: Ancestry first, because History and Ancient
/// populations take your reference region from it.
export const ALL_SECTIONS: readonly Section[] = ["ancestry", "health", "drugs", "polygenic", "traits", "ancient", "history", "archaic", "haplogroups", "extras"];

/// Bases of the Ancestry references: any one of them is enough.
export const ANCESTRY_REFERENCES = ["aadr_ho", "estonian_biocentre", "imputation_panel", "hgdp", "sgdp"];

export interface Needs {
  /// Ids of the missing databases (not installed, or to be processed again).
  missing: string[];
  /// True when any one of `missing` would be enough.
  anyOf: boolean;
}

/// What a section still needs before it can be analysed; null when it is ready.
export function sectionNeeds(section: Section, bases: BaseView[], build: Build | undefined, lang: string): Needs | null {
  const current = (id: string) => !!bases.find((b) => b.source.id === id)?.current;
  const known = (id: string) => bases.some((b) => b.source.id === id);
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  const anyClinvar = bases.some((b) => b.source.id.startsWith("clinvar") && b.current);
  // Every listed base the catalogue knows must be ready; one the catalogue lacks cannot be had.
  const all = (ids: string[]): Needs | null => {
    const missing = ids.filter((id) => !current(id));
    return missing.length ? { missing, anyOf: false } : null;
  };
  switch (section) {
    case "health": {
      const ids = [clinvarId, "clingen_validity", `orphanet_${lang.split("-")[0]}`].filter((id) => known(id) || id === clinvarId);
      const missing = ids.filter((id) => !current(id) && !(id.startsWith("clinvar") && anyClinvar));
      return missing.length ? { missing, anyOf: false } : null;
    }
    case "drugs": {
      const missing = [clinvarId, "cpic"].filter((id) => !current(id) && !(id.startsWith("clinvar") && anyClinvar));
      return missing.length ? { missing, anyOf: false } : null;
    }
    case "polygenic":
      return all(["pgs_catalog", "imputation_panel", ...(liftId ? [liftId] : [])]);
    case "ancestry": {
      if (!ANCESTRY_REFERENCES.some(current)) return { missing: ANCESTRY_REFERENCES.filter(known), anyOf: true };
      return liftId && !current(liftId) ? { missing: [liftId], anyOf: false } : null;
    }
    case "ancient":
      return all(["aadr", ...(liftId ? [liftId] : [])]);
    case "archaic":
      return all(["sprime", ...(liftId ? [liftId] : [])]);
    case "history":
      return all(["aadr"]);
    case "haplogroups":
      return all(["phylotree"]);
    case "traits":
    case "extras":
    // Family and partner needs other people's files rather than databases (it is not in
    // ALL_SECTIONS: "Analyse everything" leaves it out).
    case "family":
      return null;
  }
}
