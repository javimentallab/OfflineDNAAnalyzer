// Traits, tab «Blood groups»: a table of the program (not a database to download). ABO is the
// calculation of Health; the other systems only where one chip position decides the antigen.
// Reports saved before this tab have no `blood`: everything here accepts it missing.
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { BloodRead, BloodReport, BloodResult } from "@/lib/api";
import { Badge, Button, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { AlsoIn, ReliabilityBadge, ResultCard, levelKey, levelTabs, type LevelKey } from "@/components/ResultCard";
import { Count, Empty, Hl, firstLevel } from "@/components/Section";

export const BLOOD_TAB = "blood_groups";

/// The results that pass the search and the followed gene.
export function bloodResults(blood: BloodReport | null | undefined, followed: string | null, matches: (texts: string[]) => boolean, t: TFunction): BloodResult[] {
  return (blood?.results ?? []).filter(
    (x) => (!followed || x.gene === followed) && matches([x.gene, x.system, x.phenotype, t(`blood.sys.${x.id}.title`), ...x.reads.map((r) => `rs${r.rsid}`)]),
  );
}

export function bloodCount(list: BloodResult[], rel?: LevelKey): number {
  return list.filter((x) => !rel || levelKey(x.reliability) === rel).length;
}

export function bloodGenes(blood: BloodReport | null | undefined): string[] {
  return [...new Set((blood?.results ?? []).map((x) => x.gene))];
}

/// Content of the tab: intro, one row of reliability sub-tabs, the cards.
export function BloodTab({ blood, list, followed }: { blood: BloodReport | null | undefined; list: BloodResult[]; followed: string | null }) {
  const { t } = useTranslation();
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("blood.intro")}</p>
      {!blood ? (
        <p className="text-sm">{t("blood.reanalyse")}</p>
      ) : levelTabs(list.map((x) => x.reliability)).length === 0 ? (
        // No database classifies these readings (decided by the author, 25-nov): one list.
        list.length === 0 ? <Empty /> : <>{list.map((x) => <BloodCard key={x.id} x={x} />)}</>
      ) : (
        <Tabs defaultValue={firstLevel((rel) => bloodCount(list, rel))}>
          <TabsList className="no-print">
            {levelTabs(list.map((x) => x.reliability)).map((rel) => {
              const n = bloodCount(list, rel);
              return (
                <TabsTrigger key={rel} value={rel} tip={t(`tip.level_tab.${rel}`)}>
                  <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
                </TabsTrigger>
              );
            })}
          </TabsList>
          {levelTabs(list.map((x) => x.reliability)).map((rel) => (
            <TabsContent key={rel} value={rel} className="space-y-3">
              <p className="text-sm text-muted-foreground">{rel === "none" ? t("reliability.none_help") : t(`blood.rel.${rel}`)}</p>
              <BloodList list={list} rel={rel} />
            </TabsContent>
          ))}
        </Tabs>
      )}
    </>
  );
}

function BloodList({ list, rel }: { list: BloodResult[]; rel: LevelKey }) {
  const shown = list.filter((x) => levelKey(x.reliability) === rel);
  return shown.length === 0 ? <Empty /> : <>{shown.map((x) => <BloodCard key={x.id} x={x} />)}</>;
}

function headline(x: BloodResult, t: TFunction): string {
  if (x.id === "abo") return t(`classic.abo.r.${x.result}`);
  if (x.id === "secretor" || x.id === "p1") return t(`blood.${x.id}.${x.result}`);
  if (x.result === "null") return t("blood.fy_null");
  return t(`blood.pair.${x.result}`, { a: x.antigens[0], b: x.antigens[1] });
}

function subtitle(x: BloodResult, t: TFunction): string {
  if (x.phenotype) return x.phenotype;
  if (x.id === "abo") return t(`blood.abo_group.${x.result}`);
  return t(`blood.${x.id}.short.${x.result}`);
}

function readRow(r: BloodRead, t: TFunction) {
  const allele = r.counted === "D" ? t("blood.deletion") : r.counted;
  const genotype = [r.genotype || "—", r.imputed ? t("health.deduced").toLowerCase() : "", r.assumed_reference ? t("traits.assumed_reference") : ""].filter(Boolean).join(" · ");
  return {
    genotype,
    zygosity: r.copies === null ? t("blood.unreadable") : t("traits.copies_of", { count: r.copies, allele }),
    variant: r.reference === "-" ? `rs${r.rsid} · ${t("blood.deletion")}` : `rs${r.rsid} · ${r.reference}>${r.alt}`,
    scoreLabel: t("blood.marks_col"),
    score: `${r.marks} · ${r.change}`,
  };
}

function BloodCard({ x }: { x: BloodResult }) {
  const { t } = useTranslation();
  return (
    <ResultCard
      title={t(`blood.sys.${x.id}.title`)}
      genes={[x.gene]}
      badges={
        <>
          <ReliabilityBadge r={x.reliability} />
          <Badge variant="outline" tip={t("tip.isbt")}>
            ISBT {x.isbt}
          </Badge>
          {x.imputed && (
            <Badge variant="outline" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      subtitle={<span className="font-mono">{subtitle(x, t)}</span>}
      headline={headline(x, t)}
      rows={x.reads.map((r) => readRow(r, t))}
      details={
        <>
          <p className="text-xs">{t(`blood.sys.${x.id}.about`)}</p>
          {x.reasons.length > 0 && (
            <ul className="list-disc pl-5 text-xs text-muted-foreground">
              {x.reasons.map((r) => (
                <li key={r}>{t(`blood.reason.${r}`)}</li>
              ))}
            </ul>
          )}
          {x.missing.length > 0 && (
            <p className="text-xs text-muted-foreground">{t("blood.missing", { list: x.missing.map((rs) => `rs${rs}`).join(", ") })}</p>
          )}
          {/* Analyses before 25-nov carry the table's level; now none (no database classifies it). */}
          {x.level && <p className="text-xs text-muted-foreground">{t(`blood.level_note.${x.level}`)}</p>}
          <div className="space-y-0.5 text-xs">
            <span className="font-medium">{t("traits.sources")}:</span>
            <ul className="list-disc pl-5">
              {x.refs.map((r) => (
                <li key={r.cite}>
                  {r.cite}
                  {r.pmid && (
                    <Button variant="link" size="sm" className="no-print ml-1 h-auto p-0" onClick={() => void openUrl(`https://pubmed.ncbi.nlm.nih.gov/${r.pmid}/`)}>
                      <ExternalLink /> PubMed {r.pmid}
                    </Button>
                  )}
                </li>
              ))}
              <li>
                dbSNP:{" "}
                {x.reads.map((r) => (
                  <Button key={r.rsid} variant="link" size="sm" className="no-print mr-2 h-auto p-0" onClick={() => void openUrl(`https://www.ncbi.nlm.nih.gov/snp/rs${r.rsid}`)}>
                    rs{r.rsid}
                  </Button>
                ))}
                <span className="print-only">{x.reads.map((r) => `rs${r.rsid}`).join(", ")}</span>
              </li>
            </ul>
          </div>
          <p className="text-xs text-muted-foreground">{t("blood.not_for_transfusion")}</p>
          <AlsoIn genes={[x.gene]} current={BLOOD_TAB} />
        </>
      }
    />
  );
}

/// «What your file can say» for this tab.
export function BloodCoverage({ blood }: { blood: BloodReport | null | undefined }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-1">
      <p className="font-medium">{t("blood.tab")}</p>
      {blood ? (
        <>
          <p>{t("blood.cov.read", { read: blood.results.length, total: blood.results.length + blood.missing.length })}</p>
          {blood.missing.length > 0 && (
            <p className="text-muted-foreground">
              {t("blood.cov.missing")} {blood.missing.map((id) => t(`blood.sys.${id}.title`)).join(", ")}.
            </p>
          )}
        </>
      ) : (
        <p className="text-muted-foreground">{t("blood.reanalyse")}</p>
      )}
      <p>{t("blood.cov.rhd")}</p>
      <p>{t("blood.cov.others")}</p>
    </div>
  );
}

/// The whole tab for the printed report.
export function BloodPrint({ blood }: { blood: BloodReport | null | undefined }) {
  const { t } = useTranslation();
  return (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{t("blood.tab")}</h2>
      <p className="text-sm">{t("blood.intro")}</p>
      {!blood ? (
        <p className="text-sm text-muted-foreground">{t("blood.reanalyse")}</p>
      ) : levelTabs(blood.results.map((x) => x.reliability)).length === 0 ? (
        <BloodList list={blood.results.map((x) => ({ ...x, reliability: null }))} rel="none" />
      ) : (
        levelTabs(blood.results.map((x) => x.reliability)).map((rel) => {
          const n = bloodCount(blood.results, rel);
          return (
            <div key={rel} className="space-y-2">
              <h3 className="text-base font-semibold">
                {t(`reliability.${rel}`)} ({n})
              </h3>
              {n === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : <BloodList list={blood.results} rel={rel} />}
            </div>
          );
        })
      )}
    </section>
  );
}
