import * as React from "react";
import { useTranslation } from "react-i18next";
import { FileUp, Loader2, Printer, Search } from "lucide-react";
import { api, isUiError, type ClassicResult, type Finding } from "@/lib/api";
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
import { ConditionList, ReliabilityBadge, ResultCard, conditionLabel } from "@/components/ResultCard";
import { BaseCard } from "@/pages/Bases";

const INTERPRETATION_ORDER = ["at_risk", "both_copies", "possible_compound_heterozygous", "carrier", "unknown_inheritance", "informational"];
const DISEASE = ["pathogenic", "likely_pathogenic", "conflicting"];

export default function HealthPage() {
  const { t, i18n } = useTranslation();
  const { opened, setPage, bases, health, setHealth } = useApp();
  const lng = i18n.language;
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [query, setQuery] = React.useState("");
  const [analysedLang, setAnalysedLang] = React.useState(lng);

  const build = opened?.summary.build;
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  // Orphanet gives the official disease names where the interface language has them.
  const orphanetId = `orphanet_${lng.split("-")[0]}`;
  const needed = bases.filter((b) => b.source.id === clinvarId || b.source.id === "clingen_validity" || b.source.id === orphanetId);
  const ready = bases.some((b) => b.source.id.startsWith("clinvar") && b.current) && needed.every((b) => b.current || b.source.id.startsWith("clinvar"));

  React.useEffect(() => {
    // Names depend on the language: analyse again when it changes.
    if (health && analysedLang !== lng) setHealth(null);
  }, [lng, analysedLang, health, setHealth]);

  React.useEffect(() => {
    if (!opened || !ready || health || busy) return;
    setBusy(true);
    setError(null);
    const lang = lng;
    api
      .analyseHealth(lang)
      .then((h) => {
        setAnalysedLang(lang);
        setHealth(h);
      })
      .catch((e) => setError(isUiError(e) ? t(`error.${e.code}`) : String(e)))
      .finally(() => setBusy(false));
  }, [opened, ready, health, busy, setHealth, t, lng]);

  const q = query.trim().toLowerCase();
  const match = (f: Finding) =>
    !q ||
    f.genes.some((g) => g.toLowerCase().includes(q)) ||
    f.conditions.some((c) => c.en.toLowerCase().includes(q) || conditionLabel(c, t).text.toLowerCase().includes(q)) ||
    `rs${f.rsid}` === q;
  const findings = (health?.findings ?? []).filter(match);
  const disease = findings
    .filter((f) => f.reliability !== "poor" && DISEASE.includes(f.category))
    .sort((a, b) => INTERPRETATION_ORDER.indexOf(a.interpretation) - INTERPRETATION_ORDER.indexOf(b.interpretation));
  const other = findings.filter((f) => f.reliability !== "poor" && !DISEASE.includes(f.category));
  const poor = findings.filter((f) => f.reliability === "poor");
  const classic = (health?.classic ?? []).filter(
    (c) => !q || c.gene.toLowerCase().includes(q) || t(`classic.${c.id}.title`).toLowerCase().includes(q),
  );
  const orphanetBase = health?.orphanet_available ? bases.find((b) => b.source.id === health.orphanet_available) : undefined;
  const unusedInstalled = bases.filter(
    (b) => b.installed && b.source.section === "health" && !health?.bases_used.some((u) => u.id === b.source.id) && !b.source.language,
  );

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
                  <span className="break-words font-mono text-xs">{health.coverage.chip_indel_genes.join(", ")}</span>
                </p>
              )}
            </CardContent>
          </Card>

          <Card className="print-break">
            <CardHeader>
              <CardTitle>{t("health.bases_title")}</CardTitle>
            </CardHeader>
            <CardContent className="space-y-2 text-sm">
              {health.bases_used.map((u) => (
                <p key={u.id}>
                  <span className="font-medium">{t(`base_name.${u.id}`)}</span> <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role.${u.id.startsWith("orphanet") ? "orphanet" : u.id}`)}
                </p>
              ))}
              <p>
                <span className="font-medium">ACMG SF v3.3</span>
                {": "}
                {t("base_role.acmg")}
              </p>
              {unusedInstalled.map((b) => (
                <p key={b.source.id} className="text-muted-foreground">
                  {t("health.base_unused", { name: t(`base_name.${b.source.id}`), build: build ?? "" })}
                </p>
              ))}
              {orphanetBase && (
                <div className="no-print space-y-2 pt-2">
                  <p>{t("health.orphanet_offer")}</p>
                  <BaseCard b={orphanetBase} compact />
                </div>
              )}
            </CardContent>
          </Card>

          <Tabs defaultValue="classic">
            <div className="no-print flex flex-wrap items-center justify-between gap-3">
              <TabsList>
                <TabsTrigger value="classic">
                  {t("health.tab_classic")} <Badge variant="secondary">{classic.length}</Badge>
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
            <TabsContent value="classic" className="space-y-3">
              <p className="text-sm text-muted-foreground">{t("health.classic_intro")}</p>
              {classic.map((c) => (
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
          <p className="text-xs text-muted-foreground">{t("health.sources_note")}</p>
        </>
      )}
    </div>
  );
}

function Empty() {
  const { t } = useTranslation();
  return <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">{t("health.empty")}</p>;
}

function FindingCard({ f }: { f: Finding }) {
  const { t } = useTranslation();
  const clingen = f.gene_validity.filter((g) => !["Refuted", "No Known Disease Relationship"].includes(g.classification)).slice(0, 4);
  return (
    <ResultCard
      title={f.genes.join(", ") || "—"}
      mono
      badges={
        <>
          {f.acmg && (
            <Badge variant="outline" title={t("health.acmg_help")}>
              ACMG SF
            </Badge>
          )}
          <ReliabilityBadge r={f.reliability} />
          <Badge variant="secondary">{t(`category.${f.category}`)}</Badge>
        </>
      }
      subtitle={<ConditionList conditions={f.conditions} />}
      headline={t(`interpretation.${f.interpretation}`)}
      rows={[
        {
          genotype: f.genotype,
          zygosity: t(`zygosity.${f.zygosity}`),
          variant: `${f.rsid ? `rs${f.rsid} · ` : ""}${f.chrom}:${f.pos} ${f.reference}>${f.alternate}`,
          stars: f.stars,
          frequency: f.allele_frequency,
        },
      ]}
      details={
        <>
          {f.inheritance.length > 0 && (
            <p className="text-xs text-muted-foreground">
              {t("health.inheritance")}: {f.inheritance.map((m) => t(`moi.${m}`, { defaultValue: m })).join(", ")}
            </p>
          )}
          {clingen.length > 0 && (
            <div className="text-xs text-muted-foreground">
              <span>{t("health.clingen")}:</span>
              <ul className="list-disc pl-5">
                {clingen.map((g, i) => (
                  <li key={i}>
                    {conditionLabel(g.disease, t).text} — {t(`clingen.${g.classification}`, { defaultValue: g.classification })}
                    {g.moi ? `, ${t(`moi.${g.moi}`, { defaultValue: g.moi })}` : ""}
                    {f.genes.length > 1 ? ` (${g.gene})` : ""}
                  </li>
                ))}
              </ul>
            </div>
          )}
          {f.reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
              {f.reasons.map((r) => (
                <li key={r}>{t(`reason.${r}`)}</li>
              ))}
            </ul>
          )}
        </>
      }
      clinvarIds={f.variation_id ? [f.variation_id] : []}
    />
  );
}

function ClassicCard({ c }: { c: ClassicResult }) {
  const { t } = useTranslation();
  const partial = c.result === "not_tested" && c.observed.length > 0;
  const result = partial
    ? t("classic_generic.partial")
    : t(`classic.${c.id}.r.${c.result}`, { defaultValue: t(`classic_generic.${c.result}`, { defaultValue: c.result }) });
  const rows = c.observed.map((o) => {
    const cv = c.clinvar.find((x) => x.rsid === o.rsid);
    return {
      genotype: o.genotype,
      variant: cv ? `rs${o.rsid} · ${cv.chrom}:${cv.pos} · ${t("health.allele", { allele: cv.allele })}` : `rs${o.rsid}`,
      stars: cv ? cv.stars : null,
      // No figure is "no data" here, not "very rare": these markers are common.
      frequency: cv?.allele_frequency ?? undefined,
    };
  });
  return (
    <ResultCard
      title={t(`classic.${c.id}.title`)}
      badges={
        <>
          <span className="font-mono text-xs text-muted-foreground">{c.gene}</span>
          {c.result !== "not_tested" && <ReliabilityBadge r={c.reliability} />}
          <Badge variant="secondary">{t("category.classic")}</Badge>
        </>
      }
      subtitle={t(`classic.${c.id}.about`)}
      headline={result}
      rows={rows}
      details={
        c.missing.length > 0 ? (
          <p className="text-xs text-muted-foreground">{t("health.missing_markers", { list: c.missing.map((m) => `rs${m}`).join(", ") })}</p>
        ) : undefined
      }
      clinvarIds={c.clinvar.map((x) => x.variation_id).filter((x): x is number => x !== null)}
    />
  );
}
