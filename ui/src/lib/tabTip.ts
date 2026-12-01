// Tabs of a section named by the information they give, with the database in their tooltip
// (decided by the author, 1-dic, for Health, Drugs, Polygenic risk and Traits): «Base: ClinVar.
// Variants classified by laboratories…».
import type { TFunction } from "i18next";

/** The tooltip of a tab: its database, then what it shows. */
export function tabTip(t: TFunction, base: string, text: string): string {
  return t("tab_tip", { base, text });
}
