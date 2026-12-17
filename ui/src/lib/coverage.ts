// What a file can say to each section, from the chromosomes it has. A chip or a VCF has the
// autosomes; a mitochondrial FASTA only the mitochondria; a BAM or CRAM what its reads cover.
import type { Opened } from "@/lib/api";
import type { Page } from "@/state";

/// `ok`, `none` (nothing to analyse here) or `mt_only` (Health: only mitochondrial variants).
export type SectionData = "ok" | "none" | "mt_only";

export function sectionData(opened: Opened | null, page: Page): SectionData {
  if (!opened) return "ok";
  const per = opened.summary.per_chromosome;
  const has = (pred: (c: string) => boolean) => per.some(([c, n]) => pred(c) && n > 0);
  const autosomes = has((c) => /^\d+$/.test(c));
  const mt = has((c) => c === "MT");
  const y = has((c) => c === "Y");
  if (page === "haplogroups") return mt || y ? "ok" : "none";
  if (autosomes) return "ok";
  if (page === "health" && mt) return "mt_only";
  return ["home", "bases", "settings", "guide", "credits"].includes(page) ? "ok" : "none";
}
