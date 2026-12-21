// Credits and licences: every source the program uses, with its licence, in one place. The
// CC BY licences (Orphanet, AlphaMissense, YFull, Sprime, STRchive…) ask for attribution; each
// database's card already gives it, and this page gathers it all (asked by the author, 16-dic).
// The full list, with the libraries, is the NOTICE file.
import { useTranslation } from "react-i18next";
import { useApp } from "@/state";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui";

/// Material built into the program (NOTICE, section 1): name and licence or citation (a
/// `{ key }` is a text of the interface).
const INCLUDED: [string, string | { key: string }][] = [
  ["ACMG SF v3.3", "Lee K et al., Genetics in Medicine 27(8):101454 (2025)"],
  ["HIrisPlex-S (Erasmus MC, Indiana University)", "Chaitanya L et al. 2018; Walsh S et al. 2017 (CC BY 4.0); Walsh S et al. 2014; Maróti Z et al., Sci Rep 2026 (CC BY 4.0)"],
  ["STRchive", "Hiatt L et al., Genome Med 2025 · CC BY 4.0"],
  ["GeneReviews (FMR1, DMPK)", "NBK1384, NBK1165"],
  ["Sprime", "Browning SR et al., Cell 173:53 (2018) · CC BY 4.0"],
  ["1000 Genomes (International Genome Sample Resource)", "—"],
  ["AADR (Mallick S, Reich D)", "Mallick S et al., Scientific Data 11:182 (2024) · CC0 1.0"],
  ["CPIC", "CC0 1.0"],
  ["ClinPGx", "CC BY-SA 4.0"],
  // The program's own summaries of the DPWG recommendations (21-dic): not the KNMP's text.
  ["DPWG (KNMP)", { key: "credits.dpwg_summaries" }],
  ["NASA Blue Marble Next Generation (Reto Stöckli, NASA Earth Observatory)", "NASA"],
  ["Natural Earth", "Public domain"],
  ["Genome Reference Consortium (GRCh37, GRCh38), via UCSC", "Public domain"],
];

export default function CreditsPage() {
  const { t } = useTranslation();
  const { bases, settings } = useApp();
  // One line per database, not per file (ClinVar 37 and 38, Orphanet per language…).
  const seen = new Set<string>();
  const sources = bases
    .map((b) => b.source)
    .filter((s) => {
      const key = `${s.publisher}|${s.licence}|${s.homepage}`;
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    })
    .sort((a, b) => a.name.localeCompare(b.name));
  return (
    <div className="mx-auto max-w-3xl space-y-6 p-8">
      <h1 className="text-2xl font-semibold">{t("credits.title")}</h1>
      <Card>
        <CardHeader>
          <CardTitle>OfflineDNAAnalyzer {settings?.version}</CardTitle>
          <CardDescription>{t("credits.program")}</CardDescription>
        </CardHeader>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>{t("credits.bases")}</CardTitle>
          <CardDescription>{t("credits.bases_desc")}</CardDescription>
        </CardHeader>
        <CardContent>
          <ul className="space-y-2 text-sm">
            {sources.map((s) => (
              <li key={s.id}>
                <span className="font-medium">{s.name}</span> · {s.publisher}
                <br />
                <span className="text-muted-foreground">
                  {t("bases.licence")}: {s.licence} · {s.homepage}
                </span>
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>{t("credits.included")}</CardTitle>
          <CardDescription>{t("credits.included_desc")}</CardDescription>
        </CardHeader>
        <CardContent>
          <ul className="space-y-2 text-sm">
            {INCLUDED.map(([name, cite]) => (
              <li key={name}>
                <span className="font-medium">{name}</span>
                <br />
                <span className="text-muted-foreground">{typeof cite === "string" ? cite : t(cite.key)}</span>
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>
      <Card>
        <CardContent className="space-y-3 p-6 text-sm">
          <p>{t("credits.libraries")}</p>
          <p>{t("credits.trademarks")}</p>
          <p>{t("credits.trademarks_microsoft")}</p>
          <p>{t("credits.no_endorsement")}</p>
        </CardContent>
      </Card>
    </div>
  );
}
