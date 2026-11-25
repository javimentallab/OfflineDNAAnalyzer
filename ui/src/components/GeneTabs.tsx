// Tabs of the databases that describe genes (ClinGen, Orphanet, frequencies, gene
// positions): one card per gene found in the results, with what that database says.
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink } from "lucide-react";
import type { GeneInfo, GeneVariant } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { Badge, Button, Card, CardContent, CardHeader, CardTitle } from "@/components/ui";
import { AlsoIn, conditionLabel } from "@/components/ResultCard";

export type GeneTab = "clingen" | "orphanet" | "thousand_genomes" | "gnomad" | "genes";

/// ClinGen evidence levels, each one a sub-tab.
export const CLINGEN_LEVELS = ["Definitive", "Strong", "Moderate", "Limited", "Disputed", "Refuted", "No Known Disease Relationship"];

/// ClinGen's classes as Fiable / Con dudas / Poco fiable, with the same synonyms as GenCC
/// (decided by the author, 25-nov: every tab speaks of the same three levels).
export const CLINGEN_GROUPS: { rel: "good" | "fair" | "poor"; classes: string[] }[] = [
  { rel: "good", classes: ["Definitive", "Strong"] },
  { rel: "fair", classes: ["Moderate"] },
  { rel: "poor", classes: ["Limited", "Disputed", "Refuted", "No Known Disease Relationship"] },
];

/// Genes that this database has something to say about.
export function genesFor(tab: GeneTab, genes: GeneInfo[]): GeneInfo[] {
  switch (tab) {
    case "clingen":
      return genes.filter((g) => g.clingen.length > 0);
    case "orphanet":
      return genes.filter((g) => g.orphanet.length > 0);
    case "thousand_genomes":
      return genes.filter((g) => g.variants.some((v) => v.kg));
    case "gnomad":
      return genes.filter((g) => g.variants.some((v) => v.gnomad));
    case "genes":
      return genes.filter((g) => g.location);
  }
}

const KG_POPS = ["all", "eas", "amr", "afr", "eur", "sas"];
const GNOMAD_POPS = ["all", "afr", "amr", "asj", "eas", "fin", "nfe", "sas"];
const ORPHA_LANGS = ["en", "es", "fr", "de", "it", "nl", "pt", "pl"];

export function GeneTitle({ symbol, onFollow }: { symbol: string; onFollow: (g: string) => void }) {
  const { t } = useTranslation();
  return (
    <button
      className="inline-flex items-center gap-1 font-mono hover:text-primary hover:underline"
      title={t("follow.this_gene", { gene: symbol })}
      onClick={() => onFollow(symbol)}
    >
      {symbol}
      <Crosshair className="size-3.5 opacity-60" />
    </button>
  );
}

function variantLabel(v: GeneVariant) {
  return `${v.rsid ? `rs${v.rsid} · ` : ""}${v.chrom}:${v.pos}${v.reference ? ` ${v.reference}>` : " "}${v.alternate}`;
}

function FreqTable({ g, kind }: { g: GeneInfo; kind: "kg" | "gnomad" }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const pops = kind === "kg" ? KG_POPS : GNOMAD_POPS;
  const rows = g.variants.filter((v) => v[kind]);
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <thead>
          <tr className="text-left text-muted-foreground">
            <th className="py-1 pr-3 font-normal">{t("health.variant")}</th>
            <th className="py-1 pr-3 font-normal">{t("health.your_genotype")}</th>
            {pops.map((p) => (
              <th key={p} className="py-1 pr-3 font-normal">
                {t(`pop.${p}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((v) => (
            <tr key={`${v.pos}-${v.alternate}-${v.from}`} className="border-t">
              <td className="py-1 pr-3 font-mono">
                {variantLabel(v)} <span className="text-muted-foreground">({t(`gene_from.${v.from}`)})</span>
              </td>
              <td className="py-1 pr-3 font-mono">{v.genotype}</td>
              {(v[kind] ?? []).map((f, i) => (
                <td key={i} className="py-1 pr-3">
                  {Number.isFinite(f) ? formatPercent(f, lng, 2) : "—"}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="mt-1 text-xs text-muted-foreground">{t("gene.freq_note", { allele: "" })}</p>
    </div>
  );
}

/// Your variants in a gene, read with its inheritance: one line per variant, naming every
/// database that reports it.
export function YourVariants({
  g,
  interpretations,
}: {
  g: GeneInfo;
  interpretations: Map<string, { interpretation: string; zygosity: string; label: string }>;
}) {
  const { t } = useTranslation();
  const grouped = new Map<string, { v: GeneVariant; i: { interpretation: string; zygosity: string; label: string }; sources: string[] }>();
  for (const v of g.variants) {
    const i = interpretations.get(`${v.pos}-${v.alternate}-${v.from}`);
    if (!i) continue;
    const key = `${v.pos}-${v.alternate}`;
    const src = `${t(`gene_from.${v.from}`)}, ${i.label}`;
    const cur = grouped.get(key);
    if (cur) {
      cur.sources.push(src);
      // ClinVar's reading goes first when both have one.
      if (v.from === "clinvar") cur.i = i;
    } else grouped.set(key, { v, i, sources: [src] });
  }
  const yours = [...grouped.values()];
  if (yours.length === 0) return null;
  return (
    <div>
      <p className="font-medium">{t("gene.your_variants")}</p>
      <ul className="list-disc space-y-1 pl-5">
        {yours.map(({ v, i, sources }) => (
          <li key={`${v.pos}-${v.alternate}`}>
            <span className="font-mono text-xs">
              {variantLabel(v)} · {v.genotype}
            </span>{" "}
            <span className="text-xs text-muted-foreground">({sources.join("; ")})</span>
            <br />
            {/* «One copy can be enough» does not fit when you carry two. */}
            {t(i.interpretation === "at_risk" && i.zygosity === "homozygous" ? "interpretation.at_risk_two" : `interpretation.${i.interpretation}`)}
          </li>
        ))}
      </ul>
    </div>
  );
}

export function GeneCard({
  g,
  tab,
  onFollow,
  interpretations,
  level,
}: {
  g: GeneInfo;
  tab: GeneTab;
  onFollow: (g: string) => void;
  interpretations: Map<string, { interpretation: string; zygosity: string; label: string }>;
  /// ClinGen: only the diseases with this evidence level (or these levels).
  level?: string | string[];
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const orphaLang = ORPHA_LANGS.includes(lng.split("-")[0]) ? lng.split("-")[0] : "en";
  return (
    <Card className="print-break">
      <CardHeader className="pb-2">
        <div className="flex flex-wrap items-center gap-2">
          <CardTitle>
            <GeneTitle symbol={g.symbol} onFollow={onFollow} />
          </CardTitle>
          {g.location && (
            <span className="font-mono text-xs text-muted-foreground">
              {g.location[0]}:{formatNumber(g.location[1], lng)}-{formatNumber(g.location[2], lng)}
            </span>
          )}
          <Badge variant="outline">{t("gene.variants", { count: g.variants.length })}</Badge>
        </div>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {tab === "clingen" && (() => {
          const moi = [...new Set(g.clingen.filter((c) => ["Definitive", "Strong", "Moderate"].includes(c.classification)).map((c) => c.moi))].filter(Boolean);
          return (
            <div className="space-y-1">
              {moi.length > 0 && (
                <p>
                  <span className="font-medium">{t("health.inheritance")}:</span> {moi.map((m) => t(`moi.${m}`, { defaultValue: m })).join(", ")}
                </p>
              )}
              <YourVariants g={g} interpretations={interpretations} />
            </div>
          );
        })()}
        {tab === "clingen" && (
          <ul className="space-y-1.5">
            {g.clingen
              .filter((c) => !level || (Array.isArray(level) ? level.includes(c.classification) : c.classification === level))
              .map((c, i) => (
              <li key={i} className="flex flex-wrap items-center gap-2">
                <span>{conditionLabel(c.disease, t).text}</span>
                <Badge variant="outline" tip={t(`tip.clingen.${c.classification}`, { defaultValue: "" })}>
                  {t(`gencc.class.${c.classification}`, { defaultValue: c.classification })}
                </Badge>
                {c.moi && <span className="text-xs text-muted-foreground">{t(`moi.${c.moi}`, { defaultValue: c.moi })}</span>}
                {c.report && (
                  <Button variant="link" size="sm" className="no-print h-auto" onClick={() => void openUrl(c.report)}>
                    <ExternalLink /> {t("gene.clingen_report")}
                  </Button>
                )}
              </li>
            ))}
          </ul>
        )}
        {tab === "orphanet" && (
          <ul className="space-y-1">
            {g.orphanet.map((o) => (
              <li key={o.code} className="flex flex-wrap items-center gap-2">
                <span>{o.name}</span>
                <span className="font-mono text-xs text-muted-foreground">ORPHA:{o.code}</span>
                <Button
                  variant="link"
                  size="sm"
                  className="no-print h-auto"
                  onClick={() => void openUrl(`https://www.orpha.net/${orphaLang}/disease/detail/${o.code}`)}
                >
                  <ExternalLink /> {t("gene.orphanet_page")}
                </Button>
              </li>
            ))}
          </ul>
        )}
        {tab === "thousand_genomes" && <FreqTable g={g} kind="kg" />}
        {tab === "gnomad" && <FreqTable g={g} kind="gnomad" />}
        <AlsoIn genes={[g.symbol]} current={tab} />
        {tab === "genes" && g.location && (
          <div className="space-y-1">
            <p>
              {t("gene.location", {
                chrom: g.location[0],
                start: formatNumber(g.location[1], lng),
                end: formatNumber(g.location[2], lng),
                size: formatNumber(Math.round((g.location[2] - g.location[1]) / 1000), lng),
              })}
            </p>
            <Button
              variant="link"
              size="sm"
              className="no-print h-auto"
              onClick={() => void openUrl(`https://www.ncbi.nlm.nih.gov/gene/?term=${encodeURIComponent(g.symbol)}%5Bsym%5D+AND+human%5Borgn%5D`)}
            >
              <ExternalLink /> {t("gene.ncbi")}
            </Button>
          </div>
        )}
      </CardContent>
    </Card>
  );
}
