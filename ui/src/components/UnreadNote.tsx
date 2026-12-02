// The variants of a tab that the file does not read: a tab that leaves them out says which
// they are and why, with their rsIDs, instead of showing only «Nothing here» (asked by the
// author, 2-dic). The same line on screen and on paper.
import { useTranslation } from "react-i18next";
import type { UnreadSnp } from "@/lib/api";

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

/// A title without the gene it ends with in parentheses («Ojos azules (HERC2)»): the line says
/// the gene next to the rsID.
function withoutGene(title: string, genes: string[]): string {
  const m = / \(([^()]*)\)$/.exec(title);
  return m && genes.some((g) => m[1].includes(g)) ? title.slice(0, m.index) : title;
}

/// Variants not read of a section whose report keeps their ids, their titles (`title`, in the
/// language of the interface or of the report) and, since 2-dic, the gene and rsID of each
/// (`snps`). A report saved before has only the titles: the line says those.
export function unreadOfSnps(ids: string[], title: (id: string, i: number) => string, snps: UnreadSnp[] | undefined): UnreadItem[] {
  return ids.map((id, i) => {
    const s = snps?.find((x) => x.id === id);
    const genes = s ? [s.gene] : [];
    return { title: s ? withoutGene(title(id, i), genes) : title(id, i), genes, rsids: s ? [`rs${s.rsid}`] : [] };
  });
}

/// Those of the gene followed and the search (`q` in lower case), as the cards of the tab.
export function unreadHit(items: UnreadItem[], followed: string | null, q: string): UnreadItem[] {
  return items.filter(
    (x) => (!followed || x.genes.includes(followed)) && (!q || x.genes.some((g) => g.toLowerCase().includes(q)) || x.title.toLowerCase().includes(q) || x.rsids.includes(q)),
  );
}

/// «title (GENE: rs1, rs2)»; only the title when the report does not keep the rest. A title
/// that already ends in parentheses shares them (decided by the author, 2-dic): «Leche en la
/// edad adulta (lactasa; MCM6: rs4988235)», never two in a row.
export function unreadText(items: UnreadItem[]): string {
  return items
    .map((x) => {
      const detail = [x.genes.join(", "), x.rsids.join(", ")].filter(Boolean).join(": ");
      if (!detail) return x.title;
      const own = / \(([^()]*)\)$/.exec(x.title);
      return own ? `${x.title.slice(0, own.index)} (${own[1]}; ${detail})` : `${x.title} (${detail})`;
    })
    .join("; ");
}

export function UnreadNote({ items }: { items: UnreadItem[] }) {
  const { t } = useTranslation();
  if (items.length === 0) return null;
  return <p className="text-sm text-muted-foreground">{t("analysis.unread_in_tab", { list: unreadText(items) })}</p>;
}
