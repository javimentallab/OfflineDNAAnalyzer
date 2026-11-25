// Tabs of the databases that describe the genes and diseases of the Health results:
// MedlinePlus Genetics (plain-language summaries, English only) and the Human Phenotype
// Ontology (signs and symptoms of each disease). One card per gene, one sub-tab per
// reliability level.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink } from "lucide-react";
import type { HealthReport, HpoAnnotation, HpoGene, HpoReport, MedlineCondition, MedlineGene, MedlineText, Reliability } from "@/lib/api";
import { useApp } from "@/state";
import { Badge, Button, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { AlsoIn, ConditionLabel, ReliabilityBadge, ResultCard, conditionLabel, levelKey, type LevelKey } from "@/components/ResultCard";
import { PrintRows } from "@/components/PrintRows";
import { Count, Hl, PagedList, usePrinting } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";

export const LEVELS: Reliability[] = ["good", "fair", "poor"];

/// A MedlinePlus inheritance pattern ("Autosomal dominant", "Autosomal dominant+New variant")
/// in the interface language; one it does not know stays as MedlinePlus writes it.
function inheritanceText(h: string, t: (k: string, o?: Record<string, unknown>) => string): string {
  return h
    .split("+")
    .map((part) => {
      const p = part.trim();
      const key = p.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_|_$/g, "");
      return t(`medlineplus.inh_${key}`, { defaultValue: p });
    })
    .join(" + ");
}

/// Genes with something at this level: a condition (MedlinePlus), or the gene itself when
/// MedlinePlus links no condition to it.
export function medlineAt(list: MedlineGene[], r: LevelKey): MedlineGene[] {
  return list.filter((g) => (g.conditions.length > 0 ? g.conditions.some((c) => levelKey(c.reliability) === r) : levelKey(g.reliability) === r));
}

/// A gene of the HPO tab; `also`: other genes with exactly the same diseases and signs at this
/// level, shown in the same card (UGT1A6, UGT1A7, UGT1A8 and UGT1A9 share Gilbert syndrome).
export type HpoEntry = HpoGene & { also?: string[] };

export function hpoAt(list: HpoGene[], r: Reliability): HpoEntry[] {
  const out: HpoEntry[] = [];
  const bySignature = new Map<string, HpoEntry>();
  for (const g of list) {
    const at = g.diseases
      .map((d) => ({ id: d.id, mine: d.in_results, terms: d.annotations.filter((a) => a.reliability === r).map((a) => a.term) }))
      .filter((x) => x.terms.length > 0);
    if (at.length === 0) continue;
    const signature = JSON.stringify(at);
    const same = bySignature.get(signature);
    if (same) {
      same.also = [...(same.also ?? []), g.symbol];
      continue;
    }
    const entry: HpoEntry = { ...g };
    bySignature.set(signature, entry);
    out.push(entry);
  }
  return out;
}

function Link({ url, label }: { url: string; label: string }) {
  return (
    <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(url)}>
      <ExternalLink /> {label}
    </Button>
  );
}

/// The paragraphs of a MedlinePlus text: the first one, and the rest on demand (all of them
/// when printing).
function Paragraphs({ text }: { text: string }) {
  const { t } = useTranslation();
  const printing = usePrinting();
  const [all, setAll] = React.useState(false);
  const ps = text.split(/\n\n+/).filter(Boolean);
  const shown = all || printing ? ps : ps.slice(0, 1);
  return (
    <div className="space-y-1.5" lang="en">
      {shown.map((p, i) => (
        <p key={i} className="whitespace-pre-line">
          {p}
        </p>
      ))}
      {ps.length > 1 && !printing && (
        <button className="no-print text-xs text-primary hover:underline" onClick={() => setAll(!all)}>
          {all ? t("health.less") : t("medlineplus.read_more")}
        </button>
      )}
    </div>
  );
}

function Reviewed({ s }: { s: MedlineText }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap items-center gap-x-3 text-xs text-muted-foreground">
      {s.reviewed && <span>{t("medlineplus.reviewed", { date: s.reviewed })}</span>}
      <Link url={s.url} label={t("medlineplus.page")} />
    </div>
  );
}

function ConditionBlock({ c }: { c: MedlineCondition }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-1 border-l-2 pl-3">
      <p className="font-medium">
        <span lang="en">{c.summary.name}</span>
        {c.matches ? (
          <span className="ml-2 text-xs font-normal text-muted-foreground">
            {t("medlineplus.matches", { name: conditionLabel(c.matches, t).text })}
          </span>
        ) : (
          <Badge variant="outline" className="ml-2">
            {t("medlineplus.gene_condition")}
          </Badge>
        )}
      </p>
      {c.inheritance.length > 0 && (
        <p className="text-xs">
          <span className="text-muted-foreground">{t("medlineplus.inheritance")}:</span> {c.inheritance.map((h) => inheritanceText(h, t)).join(", ")}
        </p>
      )}
      <Paragraphs text={c.summary.text} />
      <Reviewed s={c.summary} />
    </div>
  );
}

export function MedlineCard({ g, level }: { g: MedlineGene; level: LevelKey }) {
  const { t } = useTranslation();
  // Only what MedlinePlus says.
  const conditions = g.conditions.filter((c) => levelKey(c.reliability) === level);
  return (
    <ResultCard
      title={g.symbol}
      genes={[g.symbol]}
      mono
      badges={
        <>
          <ReliabilityBadge r={level === "none" ? null : level} />
          <Badge variant="outline" tip={t("medlineplus.english_help")}>
            {t("condition.english")}
          </Badge>
        </>
      }
      subtitle={g.summary ? <span lang="en">{g.summary.name}</span> : undefined}
      headline={conditions.length > 0 ? t("medlineplus.headline", { count: conditions.length }) : t("medlineplus.headline_gene")}
      rows={[]}
      details={
        <>
          {g.summary && (
            <div className="space-y-1">
              <p className="font-medium">{t("medlineplus.function")}</p>
              <Paragraphs text={g.summary.text} />
              <Reviewed s={g.summary} />
            </div>
          )}
          {conditions.map((c) => (
            <ConditionBlock key={c.summary.url} c={c} />
          ))}
          <p className="text-xs text-muted-foreground">{t("medlineplus.credit")}</p>
          <AlsoIn genes={[g.symbol]} current="medlineplus" />
        </>
      }
    />
  );
}

/// Name of an HPO term; in italics when it has no official translation in the language.
function Term({ id, r }: { id: string; r: HpoReport }) {
  const { i18n } = useTranslation();
  const term = r.terms[id];
  if (!term) return <span className="font-mono text-xs">{id}</span>;
  const english = i18n.language.split("-")[0] !== "en" && !term.en;
  return (
    <span className={english ? "italic" : undefined} lang={english ? "en" : undefined} title={term.en ? `${term.en} (${id})` : id}>
      {term.name}
    </span>
  );
}

function diseaseUrl(id: string): string {
  if (id.startsWith("OMIM:")) return `https://omim.org/entry/${id.slice(5)}`;
  if (id.startsWith("ORPHA:")) return `https://www.orpha.net/en/disease/detail/${id.slice(6)}`;
  return `https://hpo.jax.org/browse/disease/${id}`;
}

function AnnotationLine({ a, r }: { a: HpoAnnotation; r: HpoReport }) {
  const { t } = useTranslation();
  const extra: React.ReactNode[] = [];
  if (a.frequency)
    extra.push(
      <span key="f">
        {t("hpo.frequency")}: {a.frequency.startsWith("HP:") ? <Term id={a.frequency} r={r} /> : a.frequency}
      </span>,
    );
  if (a.onset)
    extra.push(
      <span key="o">
        {t("hpo.onset")}: <Term id={a.onset} r={r} />
      </span>,
    );
  if (a.sex) extra.push(<span key="s">{t(`hpo.sex_${a.sex}`, { defaultValue: a.sex })}</span>);
  return (
    <li>
      <span className={a.negated ? "line-through decoration-muted-foreground" : undefined}>
        <Term id={a.term} r={r} />
      </span>
      {a.negated && (
        <Badge variant="outline" className="ml-1.5">
          {t("hpo.not_present")}
        </Badge>
      )}
      <Badge variant="secondary" className="ml-1.5 font-mono" tip={t(`hpo.evidence_${a.evidence}`, { defaultValue: a.evidence })}>
        {a.evidence}
      </Badge>
      {extra.length > 0 && (
        <span className="ml-1.5 text-xs text-muted-foreground">
          (
          {extra.map((x, i) => (
            <React.Fragment key={i}>
              {i > 0 && " · "}
              {x}
            </React.Fragment>
          ))}
          )
        </span>
      )}
    </li>
  );
}

export function HpoCard({ g, level, r }: { g: HpoEntry; level: Reliability; r: HpoReport }) {
  const { t, i18n } = useTranslation();
  // Only what HPO says, only at this level.
  const diseases = g.diseases.map((d) => ({ d, list: d.annotations.filter((a) => a.reliability === level) })).filter((x) => x.list.length > 0);
  const total = diseases.reduce((n, x) => n + x.list.length, 0);
  const lang = i18n.language.split("-")[0];
  const untranslated = lang !== "en" && diseases.some((x) => x.list.some((a) => !r.terms[a.term]?.en));
  const genes = [g.symbol, ...(g.also ?? [])];
  return (
    <ResultCard
      title={genes.join(" · ")}
      genes={genes}
      mono
      badges={<ReliabilityBadge r={level} />}
      subtitle={diseases.map((x) => conditionLabel(x.d.name, t).text).join(" · ")}
      headline={t("hpo.headline", { count: total })}
      rows={[]}
      details={
        <>
          {diseases.map(({ d, list }) => {
            // Grouped by body system, in the order of their names.
            const groups = new Map<string, HpoAnnotation[]>();
            for (const a of list) {
              const s = r.terms[a.term]?.system ?? "";
              groups.set(s, [...(groups.get(s) ?? []), a]);
            }
            const systems = [...groups.keys()].sort((a, b) => (a === "" ? 1 : b === "" ? -1 : (r.terms[a]?.name ?? a).localeCompare(r.terms[b]?.name ?? b)));
            const name = conditionLabel(d.name, t);
            return (
              <div key={d.id} className="space-y-1.5 border-l-2 pl-3">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-medium">{name.text}</span>
                  {name.kind === "english" && lang !== "en" && <span className="text-xs text-muted-foreground">({t("condition.english")})</span>}
                  {name.kind === "automatic" && <span className="text-xs text-muted-foreground">({t("condition.automatic")})</span>}
                  <span className="font-mono text-xs text-muted-foreground">{d.id}</span>
                  {!d.in_results && <Badge variant="outline">{t("hpo.gene_disease")}</Badge>}
                  <Tip text={baseTip(t, d.id.split(":")[0])} cursor={false}>
                    <span>
                      <Link url={diseaseUrl(d.id)} label={d.id.split(":")[0]} />
                    </span>
                  </Tip>
                </div>
                {systems.map((s) => (
                  <div key={s}>
                    <p className="text-xs font-medium text-muted-foreground">{s ? <Term id={s} r={r} /> : t("hpo.other_system")}</p>
                    <ul className="list-disc space-y-0.5 pl-5">
                      {groups.get(s)!.map((a, i) => (
                        <AnnotationLine key={`${a.term}-${i}`} a={a} r={r} />
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            );
          })}
          {g.more > 0 && <p className="text-xs text-muted-foreground">{t("hpo.more", { count: g.more })}</p>}
          {untranslated && <p className="text-xs text-muted-foreground">{t("hpo.english_names")}</p>}
          <AlsoIn genes={[g.symbol]} current="hpo" />
        </>
      }
    />
  );
}

/// The intro of each level, the same for both databases.
function LevelTabs<T>({
  items,
  followed,
  intro,
  render,
}: {
  items: (r: LevelKey) => T[];
  followed: string | null;
  intro: (r: LevelKey) => string;
  render: (x: T, r: LevelKey) => React.ReactNode;
}) {
  const { t } = useTranslation();
  // "Unrated" only when something has no level (no database classifies it).
  const levels: LevelKey[] = items("none").length > 0 ? [...LEVELS, "none"] : LEVELS;
  const first = levels.find((r) => items(r).length > 0) ?? "good";
  return (
    <Tabs defaultValue={first}>
      <TabsList className="no-print">
        {levels.map((r) => (
          <TabsTrigger key={r} value={r} tip={t(`tip.level_tab.${r}`)}>
            <Hl on={!!followed && items(r).length > 0}>{t(`reliability.${r}`)}</Hl> <Count n={items(r).length} />
          </TabsTrigger>
        ))}
      </TabsList>
      {levels.map((r) => (
        <TabsContent key={r} value={r} className="space-y-3">
          <p className="text-sm text-muted-foreground">{intro(r)}</p>
          <PagedList items={items(r)} render={(x) => render(x, r)} />
        </TabsContent>
      ))}
    </Tabs>
  );
}

/// What a tab shows when its database is missing from the analysis: its download card, or
/// a request to analyse again when it was installed after this analysis.
function Missing({ id }: { id: string }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === id);
  if (base?.current) return <p className="text-sm">{t("disease_info.analyse_again")}</p>;
  return (
    <>
      <p className="text-sm">{t("health.tab_needs_base")}</p>
      {base && <BaseCard b={base} compact />}
    </>
  );
}

/// The genes of a report shown in a tab: the followed one, or those matching the search.
function visible<T extends { symbol: string }>(list: T[], followed: string | null, q: string): T[] {
  return list.filter((g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q)));
}

export function medlineShown(health: HealthReport, followed: string | null, q: string): MedlineGene[] {
  return visible(health.medlineplus ?? [], followed, q);
}

export function hpoShown(health: HealthReport, followed: string | null, q: string): HpoGene[] {
  return visible(health.hpo?.genes ?? [], followed, q);
}

export function MedlineTab({ health, followed, q }: { health: HealthReport; followed: string | null; q: string }) {
  const { t } = useTranslation();
  const list = medlineShown(health, followed, q);
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("base_tab.medlineplus")}</p>
      {!health.medlineplus ? (
        <Missing id="medlineplus_genetics" />
      ) : (
        <LevelTabs
          items={(r) => medlineAt(list, r)}
          followed={followed}
          intro={(r) => t(`disease_info.${r}_intro`)}
          render={(g, r) => <MedlineCard key={g.symbol} g={g} level={r} />}
        />
      )}
    </>
  );
}

export function HpoTab({ health, followed, q }: { health: HealthReport; followed: string | null; q: string }) {
  const { t, i18n } = useTranslation();
  const { bases } = useApp();
  const list = hpoShown(health, followed, q);
  // The official translation of the interface language, when HPO has one and it is missing.
  const tr = bases.find((b) => b.source.id === `hpo_${i18n.language.split("-")[0]}`);
  const r = health.hpo;
  const version = r?.release ?? health.bases_used.find((b) => b.id === "hpo")?.version;
  return (
    <>
      <p className="text-sm text-muted-foreground">
        {t("base_tab.hpo")} {version && t("hpo.version", { version })}
      </p>
      {!r ? (
        <Missing id="hpo" />
      ) : (
        <>
          {tr && !r.translation && (
            <div className="no-print space-y-2">
              <p className="text-sm">{tr.current ? t("disease_info.analyse_again") : t("hpo.translation_offer")}</p>
              {!tr.current && <BaseCard b={tr} compact />}
            </div>
          )}
          <LevelTabs
            // Every HPO sign has its evidence code, so nothing here is unrated.
            items={(lv) => (lv === "none" ? [] : hpoAt(list, lv))}
            followed={followed}
            intro={(lv) => t(`hpo.${lv}_intro`)}
            render={(g, lv) => (lv === "none" ? null : <HpoCard key={g.symbol} g={g} level={lv} r={r} />)}
          />
        </>
      )}
    </>
  );
}

/// Both databases in the printed report, level by level.
export function DiseaseInfoPrint({
  health,
  section,
  sub,
}: {
  health: HealthReport;
  section: (title: string, intro: string | null, children: React.ReactNode) => React.ReactNode;
  sub: (title: string, count: number, children: React.ReactNode) => React.ReactNode;
}) {
  const { t } = useTranslation();
  const med = health.medlineplus;
  const hpo = health.hpo;
  return (
    <>
      {section(
        "MedlinePlus Genetics",
        t("base_tab.medlineplus"),
        !med ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          (medlineAt(med, "none").length > 0 ? ([...LEVELS, "none"] as LevelKey[]) : (LEVELS as LevelKey[])).map((r) => (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                medlineAt(med, r).length,
                r === "poor" ? (
                  // Unreliable: one line each (chosen by the user, 25-nov); the full card is on screen.
                  <>
                    <p className="text-xs text-muted-foreground">{t("print.poor_rows")}</p>
                    <PrintRows
                      all
                      headers={[t("print.col_gene"), t("print.col_disease")]}
                      rows={medlineAt(med, r).map((g) => {
                        const cs = g.conditions.filter((c) => c.reliability === r);
                        return [g.symbol, cs.length > 0 ? cs.map((c) => c.summary.name).join(" · ") : g.summary?.name ?? "—"];
                      })}
                    />
                  </>
                ) : (
                  medlineAt(med, r).map((g) => <MedlineCard key={g.symbol} g={g} level={r} />)
                ),
              )}
            </React.Fragment>
          ))
        ),
      )}
      {section(
        "Human Phenotype Ontology (HPO)",
        t("base_tab.hpo"),
        !hpo ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          LEVELS.map((r) => (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                hpoAt(hpo.genes, r).length,
                r === "poor" ? (
                  // Unreliable: one line each (chosen by the user, 25-nov); the full card is on screen.
                  <>
                    <p className="text-xs text-muted-foreground">{t("print.poor_rows")}</p>
                    <PrintRows
                      all
                      headers={[t("print.col_gene"), t("print.col_disease"), t("print.col_signs")]}
                      rows={hpoAt(hpo.genes, r).map((g) => {
                        const ds = g.diseases.filter((d) => d.annotations.some((a) => a.reliability === r));
                        const signs = ds.reduce((n, d) => n + d.annotations.filter((a) => a.reliability === r).length, 0);
                        return [
                          [g.symbol, ...(g.also ?? [])].join(", "),
                          <>
                            {ds.map((d, i) => (
                              <React.Fragment key={d.id}>
                                {i > 0 && " · "}
                                <ConditionLabel c={d.name} />
                              </React.Fragment>
                            ))}
                          </>,
                          String(signs),
                        ];
                      })}
                    />
                  </>
                ) : (
                  hpoAt(hpo.genes, r).map((g) => <HpoCard key={g.symbol} g={g} level={r} r={hpo} />)
                ),
              )}
            </React.Fragment>
          ))
        ),
      )}
    </>
  );
}
