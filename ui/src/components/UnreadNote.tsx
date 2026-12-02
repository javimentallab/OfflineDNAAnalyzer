// The variants of a tab that the file does not read: a tab that leaves them out says which
// they are and why, with their rsIDs, instead of showing only «Nothing here» (asked by the
// author, 2-dic). The same line on screen and on paper.
import { useTranslation } from "react-i18next";

export interface UnreadItem {
  title: string;
  genes: string[];
  /** As the file and dbSNP write them: `rs10962596`. */
  rsids: string[];
}

/// Archaic variants (Neanderthal and Health) not read: each with the rsIDs of its positions.
export function unreadOf(list: { title: string; genes: string[]; snps: { rsid: string }[] }[]): UnreadItem[] {
  return list.map((e) => ({ title: e.title, genes: e.genes, rsids: e.snps.map((s) => s.rsid) }));
}

export function UnreadNote({ items }: { items: UnreadItem[] }) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  const list = items.map((x) => `${x.title} (${[x.genes.join(", "), x.rsids.join(", ")].filter(Boolean).join(": ")})`).join("; ");
  return <p className="text-sm text-muted-foreground">{t("analysis.unread_in_tab", { list })}</p>;
}
