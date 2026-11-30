// Ancestry, Estonian Biocentre tab: what its reference by country is made of (the AADR Human
// Origins people with the Estonian Biocentre ones added, or these alone) and how many people
// of the Estonian Biocentre each country has.
import { useTranslation } from "react-i18next";
import type { AncestryReference } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { InfoTip } from "@/components/ui";

/// People of the Estonian Biocentre in one country of the reference (0 if none).
export function ebcPeopleIn(r: AncestryReference, iso: string): number {
  return r.ebc?.by_country.find((x) => x.code === iso)?.people ?? 0;
}

/// What the reference is made of. `aadrAlone`: the people of the AADR Human Origins tab, when it
/// has a result (a country with fewer than 5 people in the AADR is left out there but can reach
/// the minimum here, with the Estonian Biocentre people).
export function JointNote({ r, aadrAlone }: { r: AncestryReference; aadrAlone?: number }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const j = r.ebc;
  if (!j) return null;
  const n = (x: number) => formatNumber(x, lng);
  const more = aadrAlone !== undefined ? j.aadr_people - aadrAlone : 0;
  return (
    <div className="space-y-1 rounded-lg border bg-muted/40 p-3 text-sm">
      <p className="flex items-center gap-2 font-medium">
        {t("ancestry.ebc.joint_title")}
        {/* How precise the new countries are: on hover; in full on paper, below. */}
        <InfoTip text={t("ancestry.ebc.precision_note")} />
      </p>
      {j.aadr_version !== undefined ? (
        <p>
          {/* `ebc_people` are those not already in the AADR: the total adds both without repeating anyone. */}
          {t("ancestry.ebc.joint_both", { total: n(j.aadr_people + j.ebc_people), aadr: n(j.aadr_people), ebc: n(j.ebc_people), version: j.aadr_version })}{" "}
          {j.duplicates > 0 ? t("ancestry.ebc.duplicates", { count: j.duplicates, n: n(j.duplicates) }) : t("ancestry.ebc.no_duplicates")}
          {more > 0 && ` ${t("ancestry.ebc.more_aadr", { count: more, n: n(more) })}`}
        </p>
      ) : (
        <p>{t("ancestry.ebc.joint_alone", { ebc: n(j.ebc_people) })}</p>
      )}
      <p className="print-only text-xs text-muted-foreground">{t("ancestry.ebc.precision_note")}</p>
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
