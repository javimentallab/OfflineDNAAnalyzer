// Databases installed since the results on screen were made: the section is not analysed
// again by itself; "Analyse" stands out and the note says why.
import { useTranslation } from "react-i18next";
import { useApp } from "@/state";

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
