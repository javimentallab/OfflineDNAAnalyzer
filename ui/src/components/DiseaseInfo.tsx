// Tabs of the databases that describe the genes and diseases of the Health results:
// MedlinePlus Genetics (plain-language summaries in English, their first two sentences
// translated automatically in other languages) and the Human Phenotype
// Ontology (signs and symptoms of each disease). One card per gene, one sub-tab per
// reliability level.
import * as React from "react";
import { useTranslation } from "react-i18next";
import i18n, { type TFunction } from "i18next";
import { formatNumber, formatPercent } from "@/lib/utils";
import type { HealthReport, HpoAnnotation, HpoReport, MedlineCondition, MedlineGene, MedlineLead, MedlineText, Reliability } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { HPO_SIGNS_SHOWN, byFrequency, hpoNamed, recessiveCarrier, sameDisease, type HpoNamed, type HpoNamedGene } from "@/lib/hpo";
import { useApp } from "@/state";
import { Badge, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { tabTitle } from "@/lib/tabTip";
import { AlsoIn, ConditionLabel, LinkButton, ReliabilityBadge, ResultCard, conditionLabel, levelKey, type LevelKey } from "@/components/ResultCard";
import { PrintRows, printSection, printSub } from "@/components/PrintRows";
import { Count, Hl, PagedList, useLevelTab, usePrinting } from "@/components/Section";
import { BaseCard } from "@/pages/Bases";
import { inheritanceList } from "@/lib/inheritance";


/// Genes with something at this level: a condition (MedlinePlus), or the gene itself when
/// MedlinePlus links no condition to it.
export function medlineAt(list: MedlineGene[], r: LevelKey): MedlineGene[] {
  return list.filter((g) => (g.conditions.length > 0 ? g.conditions.some((c) => levelKey(c.reliability) === r) : levelKey(g.reliability) === r));
}

/// A gene of the HPO tab; `also`: other genes with exactly the same diseases and signs at this
/// level, shown in the same card (UGT1A6, UGT1A7, UGT1A8 and UGT1A9 share Gilbert syndrome).
export type HpoEntry = HpoNamedGene & { also?: string[] };

/// Genes with a disease at this level: the level of your ClinVar result that names it.
export function hpoAt(list: HpoNamedGene[], r: Reliability): HpoEntry[] {
  const out: HpoEntry[] = [];
  const bySignature = new Map<string, HpoEntry>();
  for (const g of list) {
    const at = g.diseases.filter((d) => d.level === r).map((d) => ({ ids: d.ids, terms: d.annotations.map((a) => a.term), carrier: d.carrier }));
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

/// The number of a tab is the sum of its sub-tabs (decided by the author, 1-dic): a MedlinePlus
/// gene with conditions at two levels counts once in each, and «Unrated» counts too.
export function medlineCount(list: MedlineGene[]): number {
  return ([...RELIABILITY_LEVELS, "none"] as LevelKey[]).reduce((n, r) => n + medlineAt(list, r).length, 0);
}

/// The cards of the HPO tab, level by level: genes that share a card count once (see `hpoAt`).
export function hpoCount(list: HpoNamedGene[]): number {
  return RELIABILITY_LEVELS.reduce((n, r) => n + hpoAt(list, r).length, 0);
}

/// The genes of the HPO tab, computed once per report.
const namedCache = new WeakMap<HealthReport, ReturnType<typeof hpoNamed>>();
function named(health: HealthReport): ReturnType<typeof hpoNamed> {
  let n = namedCache.get(health);
  if (!n) namedCache.set(health, (n = hpoNamed(health)));
  return n;
}

/// The paragraphs of a MedlinePlus text: the first one, and the rest on demand (all of them
/// when printing). With `lead` (another language, `lib/relocalize.ts`): its first two
/// sentences translated automatically, and the rest on demand in English, marked as such.
/// `untranslated`: in English in a card whose other texts are translated, and said so.
function Paragraphs({ text, lead, untranslated }: { text: string; lead?: MedlineLead | null; untranslated?: boolean }) {
  const { t, i18n } = useTranslation();
  const printing = usePrinting();
  const [all, setAll] = React.useState(false);
  if (lead) {
    const rest = lead.rest.split(/\n\n+/).filter(Boolean);
    return (
      <div className="space-y-1.5">
        <p>
          {lead.lead}{" "}
          <Tip text={t("medlineplus.automatic_help")}>
            <span className="text-xs italic text-muted-foreground">({t("condition.automatic")})</span>
          </Tip>
        </p>
        {rest.length > 0 && (all || printing) && (
          <div className="space-y-1.5 border-s ps-2">
            <p className="text-xs text-muted-foreground">{t("medlineplus.rest_english")}</p>
            {rest.map((p, i) => (
              <p key={i} className="whitespace-pre-line" lang="en">
                {p}
              </p>
            ))}
          </div>
        )}
        {rest.length > 0 && !printing && (
          <button className="no-print text-xs text-primary hover:underline" onClick={() => setAll(!all)}>
            {all ? t("health.less") : t("medlineplus.read_more_english")}
          </button>
        )}
      </div>
    );
  }
  const ps = text.split(/\n\n+/).filter(Boolean);
  const shown = all || printing ? ps : ps.slice(0, 1);
  return (
    <div className="space-y-1.5" lang="en">
      {shown.map((p, i) => (
        <p key={i} className="whitespace-pre-line">
          {p}
          {i === 0 && untranslated && (
            <span className="text-xs italic text-muted-foreground" lang={i18n.language}>
              {" "}({t("condition.english")})
            </span>
          )}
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
      <LinkButton url={s.url} label={t("medlineplus.page")} />
    </div>
  );
}

function ConditionBlock({ c, carrier, lead, untranslated }: { c: MedlineCondition; carrier: boolean; lead: MedlineLead | null; untranslated: boolean }) {
  const { t, i18n } = useTranslation();
  return (
    <div className="space-y-1 border-s-2 ps-3">
      <p className="font-medium">
        <span lang="en">{c.summary.name}</span>
        {c.matches ? (
          <span className="ms-2 text-xs font-normal text-muted-foreground">
            {t("medlineplus.matches", { name: conditionLabel(c.matches, t).text })}
          </span>
        ) : (
          <Badge variant="outline" className="ms-2">
            {t("medlineplus.gene_condition")}
          </Badge>
        )}
      </p>
      {c.inheritance.length > 0 && (
        <p className="text-xs">
          <span className="text-muted-foreground">{t("medlineplus.inheritance")}:</span> {inheritanceList(c.inheritance, t, i18n.language)}
        </p>
      )}
      {carrier && <p className="text-sm">{t("medlineplus.carrier")}</p>}
      <Paragraphs text={c.summary.text} lead={lead} untranslated={untranslated} />
      <Reviewed s={c.summary} />
    </div>
  );
}

export function MedlineCard({ g, level, health }: { g: MedlineGene; level: LevelKey; health: HealthReport }) {
  const { t } = useTranslation();
  // Only what MedlinePlus says.
  const conditions = g.conditions.filter((c) => levelKey(c.reliability) === level);
  const lowered = conditions.find((c) => c.source_level)?.source_level;
  // Its first two sentences in the language of the texts (lib/relocalize.ts).
  const geneLead = g.summary?.lead ?? null;
  const translated = !!geneLead || conditions.some((c) => c.summary.lead);
  return (
    <ResultCard
      // On paper every text goes whole (also the rest in English): it may go on in the next page (9-dic).
      printLoose
      title={g.symbol}
      genes={[g.symbol]}
      mono
      lowered={{ from: lowered, to: level === "none" ? null : level }}
      badges={
        <>
          <ReliabilityBadge r={level === "none" ? null : level} />
          {/* A translated text says so right after it, and the source line below: no badge too. */}
          {!translated && (
            <Badge variant="outline" tip={t("medlineplus.english_help")}>
              {t("condition.english")}
            </Badge>
          )}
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
              <Paragraphs text={g.summary.text} lead={geneLead} untranslated={translated && !geneLead} />
              <Reviewed s={g.summary} />
            </div>
          )}
          {conditions.map((c) => (
            <ConditionBlock
              key={c.summary.url}
              c={c}
              lead={c.summary.lead ?? null}
              untranslated={translated && !c.summary.lead}
              carrier={!!c.matches && recessiveCarrier(health, g.symbol, (x) => sameDisease(x, c.matches!))}
            />
          ))}
          {/* The source and the translation notice go once above the levels (`MedlineCredit`, 9-dic). */}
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

/// A frequency HPO gives as a count or a percentage, in words like its frequency terms:
/// «5/12» is «5 de 12 casos», «45%» is «45 % de los casos»; anything else, as HPO writes it.
function frequencyWords(f: string, t: TFunction, lng: string): string {
  const count = /^(\d+)\/(\d+)$/.exec(f);
  if (count) return t("hpo.frequency_count", { n: formatNumber(Number(count[1]), lng), m: formatNumber(Number(count[2]), lng) });
  const pct = /^(\d+(?:\.\d+)?)%$/.exec(f);
  if (pct) return t("hpo.frequency_percent", { pct: formatPercent(Number(pct[1]) / 100, lng) });
  return f;
}

function AnnotationLine({ a, r }: { a: HpoAnnotation; r: HpoReport }) {
  const { t, i18n } = useTranslation();
  const extra: React.ReactNode[] = [];
  if (a.frequency)
    extra.push(
      <span key="f">
        {t("hpo.frequency")}: {a.frequency.startsWith("HP:") ? <Term id={a.frequency} r={r} /> : frequencyWords(a.frequency, t, i18n.language)}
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
        <Badge variant="outline" className="ms-1.5">
          {t("hpo.not_present")}
        </Badge>
      )}
      <Badge variant="secondary" className="ms-1.5 font-mono" tip={t(`hpo.evidence_${a.evidence}`, { defaultValue: a.evidence })}>
        {a.evidence}
      </Badge>
      {extra.length > 0 && (
        <span className="ms-1.5 text-xs text-muted-foreground">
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

/// One disease of a card: the most frequent signs in one list, and all of them on demand (and
/// on paper) grouped by body system (with a few signs, one heading each was more text).
function HpoDiseaseBlock({ d, r }: { d: HpoNamed; r: HpoReport }) {
  const { t, i18n } = useTranslation();
  const printing = usePrinting();
  const [all, setAll] = React.useState(false);
  const lang = i18n.language.split("-")[0];
  const sorted = byFrequency(d.annotations);
  const shown = all || printing ? sorted : sorted.slice(0, HPO_SIGNS_SHOWN);
  const grouped = shown.length > HPO_SIGNS_SHOWN;
  const groups = new Map<string, HpoAnnotation[]>();
  for (const a of shown) {
    const s = r.terms[a.term]?.system ?? "";
    groups.set(s, [...(groups.get(s) ?? []), a]);
  }
  // The system of the most frequent sign first; those with no system at the end.
  const systems = [...groups.keys()].sort((a, b) => Number(a === "") - Number(b === ""));
  const name = conditionLabel(d.name, t);
  return (
    <div className="space-y-1.5 border-s-2 ps-3">
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-medium">{name.text}</span>
        {name.kind === "english" && lang !== "en" && <span className="text-xs text-muted-foreground">({t("condition.english")})</span>}
        {name.kind === "automatic" && <span className="text-xs text-muted-foreground">({t("condition.automatic")})</span>}
        {/* Each of its entries in OMIM and Orphanet: a link on screen, the code on paper. */}
        {d.ids.map((id) => (
          <Tip key={id} text={baseTip(t, id.split(":")[0])} cursor={false}>
            <span>
              <LinkButton url={diseaseUrl(id)} label={id} />
            </span>
          </Tip>
        ))}
        <span className="print-only font-mono text-xs text-muted-foreground">{d.ids.join(" · ")}</span>
      </div>
      {d.carrier && <p className="text-sm">{t("hpo.carrier")}</p>}
      {grouped ? (
        systems.map((s) => (
          <div key={s}>
            <p className="text-xs font-medium text-muted-foreground">{s ? <Term id={s} r={r} /> : t("hpo.other_system")}</p>
            <ul className="list-disc space-y-0.5 ps-5">
              {groups.get(s)!.map((a, i) => (
                <AnnotationLine key={`${a.term}-${i}`} a={a} r={r} />
              ))}
            </ul>
          </div>
        ))
      ) : (
        <ul className="list-disc space-y-0.5 ps-5">
          {shown.map((a, i) => (
            <AnnotationLine key={`${a.term}-${i}`} a={a} r={r} />
          ))}
        </ul>
      )}
      {sorted.length > HPO_SIGNS_SHOWN && !printing && (
        <button className="no-print text-xs text-primary hover:underline" onClick={() => setAll(!all)}>
          {all ? t("health.less") : t("hpo.see_all", { n: sorted.length })}
        </button>
      )}
    </div>
  );
}

export function HpoCard({ g, level, r }: { g: HpoEntry; level: Reliability; r: HpoReport }) {
  const { t, i18n } = useTranslation();
  // Only the diseases your ClinVar results name at this level.
  const diseases = g.diseases.filter((d) => d.level === level);
  const total = diseases.reduce((n, d) => n + d.annotations.length, 0);
  const lang = i18n.language.split("-")[0];
  const untranslated = lang !== "en" && diseases.some((d) => d.annotations.some((a) => !r.terms[a.term]?.en));
  const genes = [g.symbol, ...(g.also ?? [])];
  const lowered = diseases.find((d) => d.source)?.source;
  return (
    <ResultCard
      title={genes.join(" · ")}
      genes={genes}
      mono
      // Several diseases or many signs: on paper it may go on in the next page (9-dic).
      printLoose={diseases.length >= 2 || total > 8}
      lowered={{ from: lowered, to: level }}
      badges={
        <>
          <ReliabilityBadge r={level} />
          {diseases.some((d) => d.deduced) && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      // OMIM and Orphanet often name the same disease: once each in the subtitle.
      subtitle={[...new Set(diseases.map((d) => conditionLabel(d.name, t).text))].join(" · ")}
      headline={t("hpo.headline", { count: total })}
      rows={[]}
      details={
        <>
          {diseases.map((d) => (
            <HpoDiseaseBlock key={d.ids.join()} d={d} r={r} />
          ))}
          {untranslated && <p className="text-xs text-muted-foreground">{t("hpo.english_names")}</p>}
          <AlsoIn genes={[g.symbol]} current="hpo" />
        </>
      }
    />
  );
}

/// The line of the coverage fold: the diseases of your genes that HPO describes and no ClinVar
/// result of yours names, left out of the tab.
export function HpoCoverage({ health }: { health: HealthReport }) {
  const { t } = useTranslation();
  if (!health.hpo) return null;
  const { hidden } = named(health);
  return hidden > 0 ? <p className="text-muted-foreground">{t("hpo.not_named", { count: hidden })}</p> : null;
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
  const levels: LevelKey[] = items("none").length > 0 ? [...RELIABILITY_LEVELS, "none"] : [...RELIABILITY_LEVELS];
  const [open, setOpen] = useLevelTab(levels, (r) => items(r).length);
  return (
    <Tabs value={open} onValueChange={setOpen}>
      <TabsList className="no-print">
        {levels.map((r) => (
          <TabsTrigger key={r} value={r} tip={intro(r)}>
            <Hl on={!!followed && items(r).length > 0}>{t(`reliability.${r}`)}</Hl> <Count n={items(r).length} />
          </TabsTrigger>
        ))}
      </TabsList>
      {levels.map((r) => (
        <TabsContent key={r} value={r} className="space-y-3">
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
/// The genes followed and searched: by symbol, or by the name of one of its diseases (as shown,
/// in English or translated), as in the other tabs of Health.
function visible<T extends { symbol: string }>(list: T[], followed: string | null, q: string, names: (g: T) => string[]): T[] {
  return list.filter(
    (g) => (!followed || g.symbol === followed) && (!q || g.symbol.toLowerCase().includes(q) || names(g).some((n) => n.toLowerCase().includes(q))),
  );
}

export function medlineShown(health: HealthReport, followed: string | null, q: string): MedlineGene[] {
  return visible(health.medlineplus ?? [], followed, q, (g) =>
    g.conditions.flatMap((c) => [c.summary.name, ...(c.matches ? [c.matches.en, conditionLabel(c.matches, i18n.t).text] : [])]),
  );
}

export function hpoShown(health: HealthReport, followed: string | null, q: string): HpoNamedGene[] {
  return visible(named(health).genes, followed, q, (g) => g.diseases.flatMap((d) => [d.name.en, conditionLabel(d.name, i18n.t).text]));
}

/// Where the texts come from and who translated their beginning: once per tab (it was in each
/// card, 9-dic). Each translated text still says «automatic translation» right after it.
function MedlineCredit({ list }: { list: MedlineGene[] }) {
  const { t } = useTranslation();
  const translated = list.some((g) => !!g.summary?.lead || g.conditions.some((c) => !!c.summary.lead));
  return (
    <p className="text-xs text-muted-foreground">
      {t("medlineplus.credit")}
      {translated && ` ${t("medlineplus.translation_credit")}`}
    </p>
  );
}

export function MedlineTab({ health, followed, q }: { health: HealthReport; followed: string | null; q: string }) {
  const { t } = useTranslation();
  const list = medlineShown(health, followed, q);
  return (
    <>
      {health.medlineplus && list.length > 0 && <MedlineCredit list={list} />}
      {!health.medlineplus ? (
        <Missing id="medlineplus_genetics" />
      ) : (
        <LevelTabs
          items={(r) => medlineAt(list, r)}
          followed={followed}
          intro={(r) => t(`tip.rel.medlineplus.${r}`)}
          render={(g, r) => <MedlineCard key={g.symbol} g={g} level={r} health={health} />}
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
      {version && <p className="text-sm text-muted-foreground">{t("hpo.version", { version })}</p>}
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
            // Every disease shown is named by a ClinVar result, so nothing here is unrated.
            items={(lv) => (lv === "none" ? [] : hpoAt(list, lv))}
            followed={followed}
            intro={(lv) => t(`tip.rel.hpo.${lv}`, { defaultValue: "" })}
            render={(g, lv) => (lv === "none" ? null : <HpoCard key={g.symbol} g={g} level={lv} r={r} />)}
          />
        </>
      )}
    </>
  );
}

/// Both databases in the printed report, level by level. `only`: just one of them (the report
/// puts each where its tab goes).
export function DiseaseInfoPrint({
  health,
  only,
}: {
  health: HealthReport;
  only?: "medlineplus" | "hpo";
}) {
  const { t } = useTranslation();
  const med = health.medlineplus;
  const hpo = health.hpo;
  const hpoGenes = named(health).genes;
  return (
    <>
      {only !== "hpo" && printSection(
        tabTitle(t, "medlineplus", t("health.tab_name.medlineplus")),
        t("base_tab.medlineplus"),
        !med ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          <>
          {med.length > 0 && <MedlineCredit list={med} />}
          {(medlineAt(med, "none").length > 0 ? ([...RELIABILITY_LEVELS, "none"] as LevelKey[]) : (RELIABILITY_LEVELS as LevelKey[])).map((r) => (
            <React.Fragment key={r}>
              {printSub(
                t(`reliability.${r}`),
                medlineAt(med, r).length,
                r === "poor" ? (
                  // Unreliable: one line each (chosen by the user, 25-nov); the full card is on screen.
                  <>
                    <p className="print-keep-next text-xs text-muted-foreground">{t("print.poor_rows")}</p>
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
                  medlineAt(med, r).map((g) => <MedlineCard key={g.symbol} g={g} level={r} health={health} />)
                ),
              )}
            </React.Fragment>
          ))}
          </>
        ),
      )}
      {only !== "medlineplus" && printSection(
        tabTitle(t, "hpo", t("health.tab_name.hpo")),
        t("base_tab.hpo"),
        !hpo ? (
          <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
        ) : (
          RELIABILITY_LEVELS.map((r) => (
            <React.Fragment key={r}>
              {printSub(
                t(`reliability.${r}`),
                hpoAt(hpoGenes, r).length,
                r === "poor" ? (
                  // Unreliable: one line each (chosen by the user, 25-nov); the full card is on screen.
                  <>
                    <p className="print-keep-next text-xs text-muted-foreground">{t("print.poor_rows")}</p>
                    <PrintRows
                      all
                      headers={[t("print.col_gene"), t("print.col_disease"), t("print.col_signs")]}
                      rows={hpoAt(hpoGenes, r).map((g) => {
                        const ds = g.diseases.filter((d) => d.level === r);
                        const signs = ds.reduce((n, d) => n + d.annotations.length, 0);
                        return [
                          [g.symbol, ...(g.also ?? [])].join(", "),
                          <>
                            {ds.map((d, i) => (
                              <React.Fragment key={d.ids.join()}>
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
                  hpoAt(hpoGenes, r).map((g) => <HpoCard key={g.symbol} g={g} level={r} r={hpo} />)
                ),
              )}
            </React.Fragment>
          ))
        ),
      )}
    </>
  );
}
