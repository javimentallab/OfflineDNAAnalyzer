// Ancestry, Estonian Biocentre tab: what its reference by country is made of (the AADR Human
// Origins people with the Estonian Biocentre ones added, or these alone) and how many people
// of the Estonian Biocentre each country has.
import { useTranslation } from "react-i18next";
import type { AncestryReference } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { ShortNote } from "@/components/ShortNote";

/// People of the Estonian Biocentre in one country of the reference (0 if none).
export function ebcPeopleIn(r: AncestryReference, iso: string): number {
  return r.ebc?.by_country.find((x) => x.code === iso)?.people ?? 0;
}

/// What the reference is made of.
export function JointNote({ r }: { r: AncestryReference }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const j = r.ebc;
  if (!j) return null;
  const n = (x: number) => formatNumber(x, lng);
  return (
    <div className="space-y-1 rounded-lg border bg-muted/40 p-3 text-sm">
      <p className="font-medium">{t("ancestry.ebc.joint_title")}</p>
      {j.aadr_version !== undefined ? (
        <p>
          {t("ancestry.ebc.joint_both", { aadr: n(j.aadr_people), ebc: n(j.ebc_people), version: j.aadr_version })}{" "}
          {j.duplicates > 0 ? t("ancestry.ebc.duplicates", { count: j.duplicates, n: n(j.duplicates) }) : t("ancestry.ebc.no_duplicates")}
        </p>
      ) : (
        <p>{t("ancestry.ebc.joint_alone", { ebc: n(j.ebc_people) })}</p>
      )}
      <ShortNote plain short={t("ancestry.ebc.precision_short")} more={t("note.detail")} detail={t("ancestry.ebc.precision_note")} />
      {/* On screen, on hover over «Positions» in each card. */}
      <p className="print-only text-xs text-muted-foreground">{t("ancestry.ebc.positions_note")}</p>
    </div>
  );
}

/// In a country's card: how many of its people come from the Estonian Biocentre.
export function EbcPeopleLine({ r, code }: { r: AncestryReference; code: string }) {
  const { t, i18n } = useTranslation();
  if (!r.ebc) return null;
  const k = ebcPeopleIn(r, code);
  return <p className="text-xs text-muted-foreground">{k > 0 ? t("ancestry.ebc.country_people", { count: k, n: formatNumber(k, i18n.language) }) : t("ancestry.ebc.country_none")}</p>;
}
