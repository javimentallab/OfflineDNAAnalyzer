// Traits → Mind and behaviour: which Big Five cards a report has, and what it does not read
// (components/BigFive draws them).
import type { TFunction } from "i18next";
import type { BigFiveTrait, TraitsReport } from "@/lib/api";
import type { UnreadItem } from "@/components/UnreadNote";

/** The traits with a card: those whose variants the file reads, of the followed gene and the search. */
export function bigFiveCards(traits: TraitsReport | null, followed: string | null, q: string, t: TFunction): BigFiveTrait[] {
  return (traits?.personality?.traits ?? []).filter(
    (x) =>
      x.variants.length > 0 &&
      (!followed || x.variants.some((v) => v.genes.includes(followed))) &&
      (!q || t(`big_five.trait.${x.key}`).toLowerCase().includes(q) || x.variants.some((v) => `rs${v.rsid}` === q || v.genes.some((g) => g.toLowerCase().includes(q)))),
  );
}

/** The catalogue variants the file does not read, one per variant: «Extraversión (PCDH15: rs6481128)». */
export function bigFiveUnread(traits: TraitsReport | null, t: TFunction): UnreadItem[] {
  return (traits?.personality?.traits ?? []).flatMap((x) => x.unread.map((u) => ({ title: t(`big_five.trait.${x.key}`), genes: u.genes, rsids: [`rs${u.rsid}`] })));
}

/** Genes of the cards, for «Also in» and following a gene. */
export function bigFiveGenes(traits: TraitsReport | null): string[] {
  return [...new Set((traits?.personality?.traits ?? []).flatMap((x) => x.variants.flatMap((v) => v.genes)))];
}
