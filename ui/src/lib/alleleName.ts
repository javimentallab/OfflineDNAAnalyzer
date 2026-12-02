// Allele names from CPIC and the FDA in the reader's language. CPIC names most alleles with a star
// (*1, *2…) but some genes by their position: "Reference", or "rs2231142 reference (G)" and
// "rs2231142 variant (T)" (ABCG2). Only those words are translated; the rest stays as it is.
type T = (k: string, o?: Record<string, unknown>) => string;

const BY_RSID = /\b(rs\d+) (reference|variant) \(([^)]+)\)/gi;

export function alleleName(name: string | null | undefined, t: T): string {
  return (name ?? "")
    .replace(BY_RSID, (_m, rs: string, kind: string, base: string) =>
      t(kind.toLowerCase() === "reference" ? "drugs.rsid_reference" : "drugs.rsid_variant", { rs, base }),
    )
    .split("Reference")
    .join(t("drugs.reference_allele"));
}
