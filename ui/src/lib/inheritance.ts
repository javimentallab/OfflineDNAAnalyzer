// MedlinePlus inheritance patterns in the interface language.
type T = (k: string, o?: Record<string, unknown>) => string;

/// A MedlinePlus inheritance pattern ("Autosomal dominant", "Autosomal dominant+New variant")
/// in the interface language; one it does not know stays as MedlinePlus writes it.
export function inheritanceText(h: string, t: T): string {
  return h
    .split("+")
    .map((part) => {
      const p = part.trim();
      const key = p.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_|_$/g, "");
      return t(`medlineplus.inh_${key}`, { defaultValue: p });
    })
    .join(" + ");
}

/// All the patterns of a condition. «Not inherited» with others (lung cancer: «Not inherited»
/// and «Autosomal dominant») means that some cases are inherited and others are not: «depending
/// on the case: not inherited or autosomal dominant», never a bare list that contradicts itself.
export function inheritanceList(list: string[], t: T, lng: string): string {
  const texts = list.map((h) => inheritanceText(h, t));
  const notInherited = list.findIndex((h) => h.trim().toLowerCase() === "not inherited");
  if (notInherited < 0 || list.length < 2) return texts.join(", ");
  const ordered = [texts[notInherited], ...texts.filter((_, i) => i !== notInherited)];
  return t("medlineplus.inh_by_case", { list: new Intl.ListFormat(lng, { type: "disjunction" }).format(ordered) });
}
