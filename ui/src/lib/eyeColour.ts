// Eye colour was removed from the program for patent EP2195448 (it can come back from git
// history after 20-Aug-2027). Analyses saved before 21-dic-2026 still carry it: the HIrisPlex-S
// eye model in Traits, the GWAS Catalog "eye_color" group and the HERC2 blue-eyes variant of
// History. These take it out when a saved analysis is loaded, so nothing shows it.
import type { HistoryReport, TraitsReport } from "@/lib/api";

/// The History variant that was removed.
export const REMOVED_HISTORY_VARIANT = "herc2_eyes";
/// The GWAS Catalog group that was removed.
export const REMOVED_GWAS_GROUP = "eye_color";

export function traitsWithoutEyeColour(r: TraitsReport | null): TraitsReport | null {
  if (!r) return r;
  const { eye: _eye, ...rest } = r as TraitsReport & { eye?: unknown };
  return {
    ...rest,
    blocked: r.blocked.filter((b) => (b.model as string) !== "eye"),
    gwas: { ...r.gwas, findings: r.gwas.findings.filter((f) => f.group !== REMOVED_GWAS_GROUP) },
  };
}

export function historyWithoutEyeColour(r: HistoryReport | null): HistoryReport | null {
  if (!r) return r;
  const keep = r.unread.map((id) => id !== REMOVED_HISTORY_VARIANT);
  return {
    ...r,
    variants: r.variants.filter((v) => v.id !== REMOVED_HISTORY_VARIANT),
    unread: r.unread.filter((_, i) => keep[i]),
    unread_titles: r.unread_titles.filter((_, i) => keep[i] ?? true),
    unread_snps: r.unread_snps?.filter((s) => s.id !== REMOVED_HISTORY_VARIANT),
    genes: r.genes.map((g) => ({ ...g, variants: g.variants.filter((id) => id !== REMOVED_HISTORY_VARIANT) })).filter((g) => g.variants.length > 0),
  };
}
