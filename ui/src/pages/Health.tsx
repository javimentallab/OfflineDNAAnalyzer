import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink, FileUp, Loader2, Printer, Search, Star } from "lucide-react";
import { api, isUiError, type ClassicResult, type Finding, type Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Input,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/components/ui";
import { NoticeBanner, NoticeText } from "@/components/Notice";
import { BaseCard } from "@/pages/Bases";

const INTERPRETATION_ORDER = ["at_risk", "both_copies", "possible_compound_heterozygous", "carrier", "unknown_inheritance", "informational"];

export default function HealthPage() {
  const { t, i18n } = useTranslation();
  const { opened, setPage, bases, health, setHealth } = useApp();
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [query, setQuery] = React.useState("");

  const build = opened?.summary.build;
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  const needed = bases.filter((b) => b.source.section === "health" && (b.source.id === clinvarId || !b.source.build));
  const anyClinvar = bases.some((b) => b.source.id.startsWith("clinvar") && b.installed);
  const missing = needed.filter((b) => !b.installed);
  const ready = anyClinvar && missing.every((b) => b.source.id.startsWith("clinvar"));

  React.useEffect(() => {
    if (!opened || !ready || health || busy) return;
    setBusy(true);
    setError(null);
    api
      .analyseHealth()
      .then(setHealth)
      .catch((e) => setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e)))
      .finally(() => setBusy(false));
  }, [opened, ready, health, busy, setHealth, t]);

  const lng = i18n.language;
  const q = query.trim().toLowerCase();
  const match = (f: Finding) =>
    !q || f.genes.some((g) => g.toLowerCase().includes(q)) || f.conditions.some((c) => c.toLowerCase().includes(q)) || `rs${f.rsid}` === q;
  const findings = (health?.findings ?? []).filter(match);
  const disease = findings
    .filter((f) => f.reliability !== "poor" && ["pathogenic", "likely_pathogenic", "conflicting"].includes(f.category))
    .sort((a, b) => INTERPRETATION_ORDER.indexOf(a.interpretation) - INTERPRETATION_ORDER.indexOf(b.interpretation));
  const other = findings.filter((f) => f.reliability !== "poor" && !["pathogenic", "likely_pathogenic", "conflicting"].includes(f.category));
  const poor = findings.filter((f) => f.reliability === "poor");

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-2xl font-semibold">{t("section.health")}</h1>
          <p className="max-w-3xl text-muted-foreground">{t("health.subtitle")}</p>
        </div>
        {health && (
          <Button variant="outline" className="no-print" onClick={() => window.print()}>
            <Printer /> {t("health.print")}
          </Button>
        )}
      </div>

      <div className="print-only space-y-2 text-sm">
        <p>
          {t("health.report_for", { file: opened?.file_name ?? "" })} · {new Date().toLocaleDateString(lng)}
        </p>
        {health && (
          <p>
            ClinVar {health.clinvar_version}
            {health.clingen_version ? ` · ClinGen ${health.clingen_version}` : ""} · ACMG SF v3.3
          </p>
        )}
        <NoticeText />
      </div>

      <NoticeBanner className="no-print" />

      {!opened && (
        <Card>
          <CardContent className="flex flex-col items-start gap-3 p-6">
            <p>{t("health.need_file")}</p>
            <Button onClick={() => setPage("home")}>
              <FileUp /> {t("home.choose")}
            </Button>
          </CardContent>
        </Card>
      )}

      {opened && !ready && (
        <div className="space-y-3">
          <p className="text-sm">{t("health.need_bases")}</p>
          {needed.map((b) => (
            <BaseCard key={b.source.id} b={b} compact />
          ))}
        </div>
      )}

      {busy && (
        <div className="flex items-center gap-2 text-muted-foreground">
          <Loader2 className="size-4 animate-spin" /> {t("health.analysing")}
        </div>
      )}
      {error && <p className="text-destructive">{error}</p>}

      {health && (
        <>
          <Card className="print-break">
            <CardHeader>
              <CardTitle>{t("health.coverage_title")}</CardTitle>
              <CardDescription>
                {t("health.coverage", {
                  tested: formatNumber(health.coverage.pathogenic_tested, lng),
                  total: formatNumber(health.coverage.pathogenic_total, lng),
                  pct: formatPercent(health.coverage.pathogenic_tested / Math.max(1, health.coverage.pathogenic_total), lng, 2),
                })}
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-2 text-sm">
              {health.sparse ? <p>{t("health.sparse")}</p> : <p className="font-medium">{t("health.no_findings_warning")}</p>}
              <p>
                {t("health.acmg_coverage", {
                  tested: formatNumber(health.coverage.acmg_tested, lng),
                  total: formatNumber(health.coverage.acmg_total, lng),
                })}
              </p>
              {health.matched_by_rsid && <p className="text-muted-foreground">{t("health.by_rsid")}</p>}
              {health.coverage.chip_indel_sites > 0 && (
                <p className="text-muted-foreground">
                  {t("health.chip_indels", { count: health.coverage.chip_indel_sites })}{" "}
                  <span className="break-words">{health.coverage.chip_indel_genes.join(", ")}</span>
                </p>
              )}
            </CardContent>
          </Card>

          <Tabs defaultValue="classic">
            <div className="no-print flex flex-wrap items-center justify-between gap-3">
              <TabsList>
                <TabsTrigger value="classic">
                  {t("health.tab_classic")} <Badge variant="secondary">{health.classic.length}</Badge>
                </TabsTrigger>
                <TabsTrigger value="disease">
                  {t("health.tab_disease")} <Badge variant="secondary">{disease.length}</Badge>
                </TabsTrigger>
                <TabsTrigger value="other">
                  {t("health.tab_other")} <Badge variant="secondary">{other.length}</Badge>
                </TabsTrigger>
                <TabsTrigger value="poor">
                  {t("health.tab_poor")} <Badge variant="secondary">{poor.length}</Badge>
                </TabsTrigger>
              </TabsList>
              <div className="relative w-64">
                <Search className="absolute left-2.5 top-2.5 size-4 text-muted-foreground" />
                <Input className="pl-8" placeholder={t("health.search")} value={query} onChange={(e) => setQuery(e.target.value)} />
              </div>
            </div>
            <TabsContent value="classic" className="grid gap-3 md:grid-cols-2">
              {health.classic.map((c) => (
                <ClassicCard key={c.id} c={c} />
              ))}
            </TabsContent>
            <TabsContent value="disease" className="space-y-3">
              <p className="text-sm text-muted-foreground">{t("health.disease_intro")}</p>
              {disease.length === 0 && <Empty />}
              {disease.map((f) => (
                <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
              ))}
            </TabsContent>
            <TabsContent value="other" className="space-y-3">
              <p className="text-sm text-muted-foreground">{t("health.other_intro")}</p>
              {other.length === 0 && <Empty />}
              {other.map((f) => (
                <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
              ))}
            </TabsContent>
            <TabsContent value="poor" className="space-y-3">
              <p className="text-sm text-muted-foreground">{t("health.poor_intro")}</p>
              {poor.length === 0 && <Empty />}
              {poor.map((f) => (
                <FindingCard key={`${f.variation_id}-${f.pos}-${f.alternate}`} f={f} />
              ))}
            </TabsContent>
          </Tabs>
          <p className="text-xs text-muted-foreground">
            {t("health.sources", { clinvar: health.clinvar_version, clingen: health.clingen_version ?? "—" })}
          </p>
        </>
      )}
    </div>
  );
}

function Empty() {
  const { t } = useTranslation();
  return <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">{t("health.empty")}</p>;
}

export function ReliabilityBadge({ r }: { r: Reliability }) {
  const { t } = useTranslation();
  return <Badge variant={r}>{t(`reliability.${r}`)}</Badge>;
}

function Stars({ n }: { n: number }) {
  const { t } = useTranslation();
  return (
    <span className="inline-flex items-center gap-0.5" title={t("health.stars", { count: n })}>
      {[0, 1, 2, 3].map((i) => (
        <Star key={i} className={i < n ? "size-3.5 fill-amber-400 text-amber-400" : "size-3.5 text-muted-foreground/40"} />
      ))}
    </span>
  );
}

function FindingCard({ f }: { f: Finding }) {
  const { t, i18n } = useTranslation();
  const [all, setAll] = React.useState(false);
  const lng = i18n.language;
  const conditions = f.conditions.length ? f.conditions : [t("health.no_condition")];
  const shown = all ? conditions : conditions.slice(0, 3);
  return (
    <Card className="print-break">
      <CardHeader className="pb-2">
        <div className="flex flex-wrap items-center gap-2">
          <CardTitle className="font-mono">{f.genes.join(", ") || "—"}</CardTitle>
          {f.acmg && <Badge variant="outline" title={t("health.acmg_help")}>ACMG SF</Badge>}
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="secondary">{t(`category.${f.category}`)}</Badge>
        </div>
        <div className="text-sm">
          {shown.join(" · ")}
          {conditions.length > 3 && (
            <button className="ml-1 text-primary hover:underline" onClick={() => setAll(!all)}>
              {all ? t("health.less") : t("health.more", { count: conditions.length - 3 })}
            </button>
          )}
        </div>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        <p className="font-medium">{t(`interpretation.${f.interpretation}`)}</p>
        <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
          <div>
            <dt className="text-muted-foreground">{t("health.your_genotype")}</dt>
            <dd className="font-mono">
              {f.genotype} · {t(`zygosity.${f.zygosity}`)}
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">{t("health.variant")}</dt>
            <dd className="font-mono break-all">
              {f.rsid ? `rs${f.rsid} · ` : ""}
              {f.chrom}:{f.pos} {f.reference}&gt;{f.alternate}
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">ClinVar</dt>
            <dd className="flex items-center gap-1">
              <Stars n={f.stars} />
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">{t("health.frequency")}</dt>
            <dd>{f.allele_frequency === null ? t("health.unknown_freq") : formatPercent(f.allele_frequency, lng, 3)}</dd>
          </div>
        </dl>
        {f.inheritance.length > 0 && (
          <p className="text-xs text-muted-foreground">
            {t("health.inheritance")}: {f.inheritance.map((m) => t(`moi.${m}`, { defaultValue: m })).join(", ")}
          </p>
        )}
        {f.reasons.length > 0 && (
          <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
            {f.reasons.map((r) => (
              <li key={r}>{t(`reason.${r}`)}</li>
            ))}
          </ul>
        )}
        {f.variation_id && (
          <Button
            variant="link"
            size="sm"
            className="no-print h-auto"
            onClick={() => void openUrl(`https://www.ncbi.nlm.nih.gov/clinvar/variation/${f.variation_id}/`)}
          >
            <ExternalLink /> {t("health.open_clinvar")}
          </Button>
        )}
      </CardContent>
    </Card>
  );
}

function ClassicCard({ c }: { c: ClassicResult }) {
  const { t } = useTranslation();
  const result = t(`classic.${c.id}.r.${c.result}`, { defaultValue: t(`classic_generic.${c.result}`, { defaultValue: c.result }) });
  return (
    <Card className="print-break">
      <CardHeader className="pb-2">
        <div className="flex flex-wrap items-center gap-2">
          <CardTitle>{t(`classic.${c.id}.title`)}</CardTitle>
          <span className="font-mono text-xs text-muted-foreground">{c.gene}</span>
          {c.result !== "not_tested" && <ReliabilityBadge r={c.reliability} />}
        </div>
        <CardDescription>{t(`classic.${c.id}.about`)}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-1.5 text-sm">
        <p className="font-medium">{result}</p>
        <p className="font-mono text-xs text-muted-foreground">
          {c.observed.map((o) => `rs${o.rsid}: ${o.genotype}`).join(" · ")}
          {c.missing.length > 0 && ` ${t("health.missing_markers", { list: c.missing.map((m) => `rs${m}`).join(", ") })}`}
        </p>
      </CardContent>
    </Card>
  );
}
