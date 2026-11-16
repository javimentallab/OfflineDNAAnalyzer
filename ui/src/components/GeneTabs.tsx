// Tabs of the databases that describe genes (ClinGen, Orphanet, frequencies, gene
// positions): one card per gene found in the results, with what that database says.
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink } from "lucide-react";
import type { GeneInfo, GeneVariant } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { Badge, Button, Card, CardContent, CardHeader, CardTitle } from "@/components/ui";
import { conditionLabel } from "@/components/ResultCard";

export type GeneTab = "clingen" | "orphanet" | "thousand_genomes" | "gnomad" | "genes";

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

export function GeneCard({ g, tab, onFollow }: { g: GeneInfo; tab: GeneTab; onFollow: (g: string) => void }) {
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
        {tab === "clingen" && (
          <ul className="space-y-1.5">
            {g.clingen.map((c, i) => (
              <li key={i} className="flex flex-wrap items-center gap-2">
                <span>{conditionLabel(c.disease, t).text}</span>
                <Badge variant={["Definitive", "Strong"].includes(c.classification) ? "good" : ["Moderate", "Limited"].includes(c.classification) ? "fair" : "poor"}>
                  {t(`clingen.${c.classification}`, { defaultValue: c.classification })}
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
