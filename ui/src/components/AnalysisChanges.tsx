// "What's new since the last analysis": shown at the top of a section after analysing it
// again, until the person dismisses it or analyses once more. It is printed with the report.
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { ArrowRight, Check, History } from "lucide-react";
import { useApp, type Section } from "@/state";
import { Badge, Button, Card, CardContent, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { PagedList } from "@/components/Section";
import type { ChangeClass, ChangeItem, SectionChanges } from "@/lib/changes";

/// Name of a database (or built-in table) in the reader's language; proper names as they are.
function baseLabel(id: string, t: TFunction, exists: (k: string) => boolean): string {
  for (const k of [`base_name.${id}`, `traits.tab.${id}`, `section.${id}`]) if (exists(k)) return t(k);
  return id;
}

export function classText(c: ChangeClass | null, t: TFunction): string {
  if (!c) return "";
  const parts: string[] = [];
  if (c.reliability) parts.push(t(`reliability.${c.reliability}`));
  if (c.category) parts.push(t(`category.${c.category}`, { defaultValue: c.category }));
  if (c.stars !== undefined && c.stars !== null) parts.push(t("changes.stars", { count: c.stars }));
  if (c.level)
    parts.push(
      c.levelKind === "strength"
        ? c.level === "No Recommendation"
          ? t("drugs.no_rec_tag")
          : t("drugs.strength_tag", { strength: t(`strength.${c.level}`, { defaultValue: c.level }) })
        : t("changes.level", { level: c.level }),
    );
  if (c.value) parts.push(c.valueKey ? t(c.valueKey, { defaultValue: c.value }) : c.value);
  return parts.join(" · ");
}

function Row({ x, kind }: { x: ChangeItem; kind: "changed" | "added" | "removed" }) {
  const { t, i18n } = useTranslation();
  const exists = (k: string) => i18n.exists(k);
  return (
    <li className="flex flex-wrap items-baseline gap-x-2 gap-y-1 border-t py-1.5 text-sm first:border-t-0">
      <Badge variant="outline" tip={baseTip(t, x.base)}>
        {baseLabel(x.base, t, exists)}
      </Badge>
      <span className="font-medium">{x.titleKey && exists(x.titleKey) ? t(x.titleKey) : x.title}</span>
      {x.detail && <span className="text-muted-foreground">{x.detail}</span>}
      <span className="flex flex-wrap items-center gap-1.5">
        {kind !== "added" && <span className={kind === "changed" ? "text-muted-foreground line-through decoration-1" : undefined}>{classText(x.before, t)}</span>}
        {kind === "changed" && <ArrowRight className="size-3.5 shrink-0" />}
        {kind !== "removed" && <span>{classText(x.after, t)}</span>}
      </span>
    </li>
  );
}

function Group({ title, help, items, total, kind }: { title: string; help?: string; items: ChangeItem[]; total: number; kind: "changed" | "added" | "removed" }) {
  const { t } = useTranslation();
  if (total === 0) return null;
  return (
    <div className="space-y-1">
      <p className="font-medium">
        {title} <span className="font-normal text-amber-500">{total}</span>
      </p>
      {help && <p className="text-xs text-muted-foreground">{help}</p>}
      <ul>
        <PagedList items={items} render={(x) => <Row key={`${x.base}|${x.key}`} x={x} kind={kind} />} />
      </ul>
      {total > items.length && <p className="text-xs text-muted-foreground">{t("changes.trimmed", { count: total - items.length })}</p>}
    </div>
  );
}

export function ChangesCard({ changes, onDismiss }: { changes: SectionChanges; onDismiss?: () => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const totals = changes.totals ?? { changed: changes.changed.length, added: changes.added.length, removed: changes.removed.length };
  const nothing = totals.changed + totals.added + totals.removed === 0;
  return (
    <Card className="border-primary/40 bg-primary/5">
      <CardContent className="space-y-4 p-4 text-sm">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="space-y-1">
            <p className="flex items-center gap-2 font-semibold">
              <History className="size-4 shrink-0" /> {t("changes.title")}
            </p>
            <p className="text-xs text-muted-foreground">{t("changes.when", { date: new Date(changes.at).toLocaleDateString(lng) })}</p>
          </div>
          {onDismiss && (
            <Button variant="outline" size="sm" className="no-print" onClick={onDismiss}>
              <Check /> {t("changes.dismiss")}
            </Button>
          )}
        </div>
        {changes.versions.length > 0 ? (
          <ul className="space-y-0.5">
            {changes.versions.map((v) => (
              <li key={v.id}>
                <Tip text={baseTip(t, v.id)}>
                  <span className="font-medium">{t(`base_name.${v.id}`, { defaultValue: v.id })}</span>
                </Tip>
                :{" "}
                {v.before === null
                  ? t("changes.version_new", { version: v.after })
                  : v.after === null
                    ? t("changes.version_gone", { version: v.before })
                    : t("changes.version", { before: v.before, after: v.after })}
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-muted-foreground">{t("changes.same_versions")}</p>
        )}
        {nothing ? (
          <p>{t("changes.nothing")}</p>
        ) : (
          <>
            <Group title={t("changes.changed")} items={changes.changed} total={totals.changed} kind="changed" />
            <Group title={t("changes.added")} items={changes.added} total={totals.added} kind="added" />
            <Group title={t("changes.removed")} help={t("changes.removed_help")} items={changes.removed} total={totals.removed} kind="removed" />
          </>
        )}
      </CardContent>
    </Card>
  );
}

/// The block of the section on screen, if it has news. Pages draw it through SectionIntro.
export function AnalysisChanges() {
  const { page, changes, dismissChanges } = useApp();
  const c = changes[page as Section];
  if (!c) return null;
  return <ChangesCard changes={c} onDismiss={() => dismissChanges(page as Section)} />;
}

/// Databases used by the results on screen that have a newer version installed since: the
/// section is not analysed again by itself; "Analyse" stands out and this says why.
export function useUpdatedBases(): { id: string; before: string; after: string }[] {
  const app = useApp();
  const report = (app as unknown as Record<string, unknown>)[app.page] as { bases_used?: { id: string; version: string }[] } | null | undefined;
  const used = report && Array.isArray(report.bases_used) ? report.bases_used : [];
  return used.flatMap((u) => {
    const b = app.bases.find((x) => x.source.id === u.id);
    return b?.current && b.installed && u.version && b.installed.version !== u.version ? [{ id: u.id, before: u.version, after: b.installed.version }] : [];
  });
}

export function UpdatedBasesNote() {
  const { t } = useTranslation();
  const updated = useUpdatedBases();
  if (!updated.length) return null;
  const list = updated.map((u) => `${t(`base_name.${u.id}`, { defaultValue: u.id })} (${t("changes.version", { before: u.before, after: u.after })})`).join(", ");
  return <p className="no-print rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">{t("changes.updated_bases", { list })}</p>;
}
