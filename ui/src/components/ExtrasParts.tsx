// Pieces shared by Extras and Family and partner: label/value grids, reasons, positions, the
// reliability sub-tabs of a list and the download card of a missing database.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { RELIABILITY_LEVELS, type Reliability } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { useApp } from "@/state";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { Count, PagedList, useLevelTab } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";

/// Label/value pairs in the same grid as the result cards.
export function Facts({ items }: { items: [string, React.ReactNode][] }) {
  return (
    <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
      {items.map(([k, v]) => (
        <div key={k}>
          <dt className="text-muted-foreground">{k}</dt>
          <dd>{v}</dd>
        </div>
      ))}
    </dl>
  );
}

export function Reasons({ list, prefix }: { list: string[]; prefix: string }) {
  const { t } = useTranslation();
  if (list.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 ps-5 text-xs text-muted-foreground">
      {list.map((r) => (
        <li key={r}>{t(`${prefix}.${r}`)}</li>
      ))}
    </ul>
  );
}

export function cm(x: number, lng: string) {
  return new Intl.NumberFormat(lng, { maximumFractionDigits: 1 }).format(x);
}

export function place(chrom: string, start: number, end: number, lng: string) {
  return `${chrom}:${formatNumber(start, lng)}–${formatNumber(end, lng)}`;
}

/// One row of reliability sub-tabs with their counts and the cards of each level, on the first
/// level with results (see `useLevelTab`); `intro` says what each level means here, on hover.
export function ItemReliabilityTabs<T>({ items, rel, render, intro }: { items: T[]; rel: (x: T) => Reliability; render: (x: T) => React.ReactNode; intro?: (r: Reliability) => string }) {
  const { t } = useTranslation();
  const [open, setOpen] = useLevelTab(RELIABILITY_LEVELS, (r) => items.filter((x) => rel(x) === r).length);
  return (
    <Tabs value={open} onValueChange={setOpen}>
      <TabsList className="no-print">
        {RELIABILITY_LEVELS.map((r) => (
          <TabsTrigger key={r} value={r} tip={intro ? intro(r) : t(`tip.level_tab.${r}`)}>
            {t(`reliability.${r}`)} <Count n={items.filter((x) => rel(x) === r).length} />
          </TabsTrigger>
        ))}
      </TabsList>
      {RELIABILITY_LEVELS.map((r) => (
        <TabsContent key={r} value={r} className="space-y-3">
          <PagedList items={items.filter((x) => rel(x) === r)} render={render} />
        </TabsContent>
      ))}
    </Tabs>
  );
}

/// The base that a tab needs, when it is not installed: what it adds and its download card.
export function Offer({ id, text }: { id: string; text: string }) {
  const { bases } = useApp();
  const b = bases.find((x) => x.source.id === id);
  if (!b || b.current) return null;
  return (
    <div className="no-print space-y-2">
      <p className="text-sm">{text}</p>
      <BaseCard b={b} compact />
    </div>
  );
}
