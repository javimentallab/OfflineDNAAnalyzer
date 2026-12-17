// Family and partner: analyses with several files at once (your partner's, your parents',
// siblings', other relatives'). Same skeleton as the other sections: one tab per analysis,
// inside it the reliability sub-tabs (Reliable / With doubts / Unreliable), cards, closed
// sections at the bottom and the whole report when printing.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { AlertTriangle, Download, FileUp, Loader2, X } from "lucide-react";
import { RELIABILITY_LEVELS, isUiError, type Reliability } from "@/lib/api";
import {
  familyApi,
  ROLES,
  type CarrierGene,
  type CarrierVariant,
  type CoupleReport,
  type FamilyReport,
  type Pair,
  type PersonInfo,
  type PhaseChrom,
  type PhaseReport,
  type Role,
  type SegmentSide,
  type Triangle,
  type VariantOrigin,
} from "@/lib/familyApi";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp, type Mode } from "@/state";
import { Badge, Button, Card, CardContent, Input, Select, Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui";
import { ConditionList, LoweredNotice, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, SearchBox, SectionHeader, SectionIntro, usePrinting, useSectionRun, BaseUsedLine, OptionalMissing } from "@/components/Section";
import { printSection } from "@/components/PrintRows";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { CHROM_LEN_37, Ideogram, type IdeogramMark } from "@/components/Ideogram";
import { cm, Facts, ItemReliabilityTabs, Offer, place, Reasons } from "@/components/ExtrasParts";
import { family as baseFamily } from "@/lib/tips";

const TABS = ["carriers", "phase", "shared", "triangles"] as const;
type Tab = (typeof TABS)[number];

/// Categorical colours of the people (validated reference palette, light and dark), in a
/// fixed order: each person keeps theirs whatever is filtered.
const PEOPLE_LIGHT = ["#2a78d6", "#eb6834", "#1baf7a", "#eda100", "#e87ba4", "#008300", "#6250d6", "#e34948"];
const PEOPLE_DARK = ["#3987e5", "#d95926", "#199e70", "#c98500", "#d55181", "#0ca30c", "#9085e9", "#e66767"];

function useNames(report: FamilyReport | null) {
  const { t } = useTranslation();
  return React.useCallback(
    (id: number) => {
      if (id === 0) return t("family.you");
      const p = report?.people.find((x) => x.id === id);
      return p?.label || t("family.someone");
    },
    [report, t],
  );
}

/// Chance as "1 in 4 (25 %)" when it is a simple fraction.
function chance(p: number, lng: string, t: (k: string, o?: Record<string, unknown>) => string) {
  const pct = formatPercent(p, lng, p > 0 && p < 0.01 ? 2 : 0);
  for (const d of [1, 2, 4, 8]) {
    if (Math.abs(p * d - Math.round(p * d)) < 1e-9 && p > 0 && p < 1) return t("family.in", { n: Math.round(p * d), d, pct });
  }
  return pct;
}

export default function FamilyPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, bases, family: report, familyFiles, analyse: run } = useApp();
  const { busy, imputing, error, panelReady } = useSectionRun("family");
  const printing = usePrinting();
  const [query, setQuery] = React.useState("");
  const [tab, setTab] = React.useState<Tab>("carriers");
  const build = opened?.summary.build;
  const loaded = familyFiles.filter((f) => !f.missing);
  const analyse = (mode: Mode) => {
    if (!opened || busy || loaded.length === 0) return;
    run("family", mode);
  };
  const clinvarId = build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37";
  const optionalIds = [clinvarId, "clingen_validity", "gencc", "genetic_map", "thousand_genomes", `orphanet_${lng.split("-")[0]}`];
  if (build === "GRCh36") optionalIds.push("liftover_grch36");
  if (build === "GRCh38") optionalIds.push("liftover_grch38");
  const newBases = report ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && !report.bases_used.some((u) => u.id === b.source.id)) : [];
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);
  // The files changed after the analysis: the results stay, "Analyse" stands out.
  const key = (xs: { id: number; role: Role | null }[]) =>
    xs
      .filter((x) => x.id !== 0)
      .map((x) => `${x.id}:${x.role}`)
      .sort()
      .join(",");
  const stale = !!report && key(report.people) !== key(loaded);

  const q = query.trim().toLowerCase().replace(/^chr/, "");
  const textOk = (s: string) => !q || s.toLowerCase().includes(q);
  const chromOk = (c: string) => !q || c.toLowerCase() === q;
  const name = useNames(report);
  const filters: Filters = { textOk, chromOk, name };
  // The person chosen in «Shared DNA» holds for one report: a new one opens on you again (its
  // people may differ). Here, so the number of the tab counts their pairs.
  const [shareChoice, setShareChoice] = React.useState({ report, focus: 0 });
  const focus = report ? shownFocus(report, shareChoice.report === report ? shareChoice.focus : 0) : 0;
  const setFocus = (id: number) => setShareChoice({ report, focus: id });

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.family")}
        subtitle={t("family.subtitle")}
        canAnalyse={!!opened && loaded.length > 0}
        busy={busy}
        hasResults={!!report}
        highlight={newBases.length > 0 || stale}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!report} newBases={newBases} ready={true} needed={[]} busy={busy} imputing={imputing} panelReady={panelReady} error={error} hideChoice />
      {opened && <FilesCard />}
      {stale && !busy && <p className="no-print rounded-lg border border-primary/40 bg-primary/10 p-3 text-sm">{t("family.stale")}</p>}

      {report && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("family.search")} />
          <Tabs value={tab} onValueChange={(v) => setTab(v as Tab)} className="no-print">
            <TabsList className="no-print">
              {TABS.map((x) => (
                <TabsTrigger key={x} value={x} tip={t(`tip.family_tab.${x}`)}>
                  {t(`family.tab.${x}`)} <Count n={tabCount(report, x, filters, focus)} />
                </TabsTrigger>
              ))}
            </TabsList>
            <TabsContent value="carriers" className="space-y-3">
              <CarriersTab report={report} textOk={textOk} chromOk={chromOk} />
            </TabsContent>
            <TabsContent value="phase" className="space-y-3">
              <PhaseTab report={report} textOk={textOk} chromOk={chromOk} />
            </TabsContent>
            <TabsContent value="shared" className="space-y-3">
              <SharedTab report={report} filters={filters} focus={focus} setFocus={setFocus} />
            </TabsContent>
            <TabsContent value="triangles" className="space-y-3">
              <TrianglesTab report={report} chromOk={chromOk} textOk={textOk} />
            </TabsContent>
          </Tabs>
          {printing && <FamilyPrint report={report} />}

          <Fold title={t("family.coverage_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              <p>{t("family.cov.files", { n: report.people.length - 1 })}</p>
              {report.people.map((p) => (
                <p key={p.id} className="text-muted-foreground">
                  {p.id === 0 ? t("family.you") : p.label}: {t("family.cov.person", { n: formatNumber(p.markers, lng), build: p.build, sex: t(`family.sex.${p.sex}`) })}
                </p>
              ))}
              {!report.on_grch37 && <p>{t("extras.cov.not_grch37")}</p>}
              {!report.map_real && <p>{t("extras.cov.approx_map")}</p>}
              <p>{t("family.cov.carriers_limits")}</p>
              <p>{t("family.cov.nothing_found")}</p>
              <p>{t("family.cov.phase_limits")}</p>
              <p>{t("extras.cov.kinship_limits")}</p>
              <p>{t("family.cov.consent")}</p>
              <p className="font-medium">{t("extras.cov.not_diagnosis")}</p>
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {report.bases_used.map((u) => (
                <BaseUsedLine key={u.id} id={u.id} version={u.version} role={t(`base_role.${baseFamily(u.id)}`)} />
              ))}
              <p>{t("family.own_methods")}</p>
              <OptionalMissing ids={optionalMissing.map((b) => b.source.id)} />
            </CardContent>
          </Fold>
        </>
      )}
    </div>
  );
}

/// The search of the page: by text (genes, diseases, people) or by chromosome.
interface Filters {
  textOk: (s: string) => boolean;
  chromOk: (c: string) => boolean;
  name: (id: number) => string;
}

/// What each tab shows with the search, the same lists its sub-tabs count (the number of a tab
/// is the sum of its sub-tabs, decided by the author, 1-dic).
function carrierGenes(c: CoupleReport, f: Filters): CarrierGene[] {
  return c.genes.filter((g) => f.textOk(g.gene) || g.conditions.some((n) => f.textOk(n.en) || f.textOk(n.local ?? "")) || [...g.you, ...g.partner].some((v) => f.chromOk(v.chrom)));
}
type PhaseItem = { o: VariantOrigin } | { c: PhaseChrom };
function phaseItems(ph: PhaseReport, f: Filters): PhaseItem[] {
  return [...ph.origins.filter((o) => f.textOk(o.genes.join(" ")) || f.chromOk(o.chrom)).map((o) => ({ o })), ...ph.chroms.filter((c) => f.chromOk(c.chrom)).map((c) => ({ c }))];
}
/// The pairs of the person chosen in «Shared DNA».
function sharedPairs(r: FamilyReport, focus: number, f: Filters): Pair[] {
  return r.pairs.filter((p) => (p.a === focus || p.b === focus) && (f.textOk(f.name(p.a)) || f.textOk(f.name(p.b)) || !!p.kinship?.segments.some((s) => f.chromOk(s.chrom))));
}
function trianglesShown(r: FamilyReport, f: Filters): Triangle[] {
  return r.triangles.filter((x) => f.chromOk(x.chrom) || x.people.some((id) => f.textOk(f.name(id))));
}
/// The person whose pairs «Shared DNA» shows: the one chosen, while they are in the report.
function shownFocus(r: FamilyReport, chosen: number): number {
  return r.people.some((p) => p.id === chosen) ? chosen : (r.people[0]?.id ?? 0);
}

function tabCount(r: FamilyReport, tab: Tab, f: Filters, focus: number): number {
  switch (tab) {
    case "carriers":
      return r.carriers.reduce((n, c) => n + carrierGenes(c, f).length, 0);
    case "phase":
      return r.phase ? phaseItems(r.phase, f).length : 0;
    case "shared":
      return sharedPairs(r, focus, f).filter((p) => p.kinship).length;
    case "triangles":
      return r.people.length < 3 ? 0 : trianglesShown(r, f).length;
  }
}

// ---------- The loaded files ----------

function FilesCard() {
  const { t } = useTranslation();
  const { familyFiles: family, setFamilyFiles: setFamily, opened } = useApp();
  // The same file as your own (a slip when choosing): said next to it.
  const norm = (p: string) => p.split("\\").join("/").toLowerCase();
  const samePath = (p: string) => !!opened && norm(p) === norm(opened.path);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [role, setRole] = React.useState<Role>("partner");
  // Another person's file only with their permission (condiciones de uso, cláusula 6): a box to
  // tick before each file, unticked again once the file is added (asked by the author, 16-dic).
  const [consent, setConsent] = React.useState(false);
  const add = async () => {
    if (!consent) return;
    const path = await openDialog({
      multiple: false,
      directory: false,
      title: t("family.files.pick"),
      filters: [
        { name: t("home.dna_files"), extensions: ["txt", "csv", "tsv", "vcf", "gz", "zip"] },
        { name: "*", extensions: ["*"] },
      ],
    });
    if (typeof path !== "string") return;
    setBusy(true);
    setError(null);
    try {
      const f = await familyApi.add(path, role, "");
      setFamily([...family.filter((x) => x.id !== f.id && x.path !== f.path), f]);
      setConsent(false);
    } catch (e) {
      setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    } finally {
      setBusy(false);
    }
  };
  const update = async (id: number, role: Role, label: string) => {
    setFamily(family.map((f) => (f.id === id ? { ...f, role, label } : f)));
    await familyApi.update(id, role, label).catch(() => {});
  };
  const remove = async (id: number) => {
    setError(null);
    try {
      await familyApi.remove(id);
      setFamily(family.filter((x) => x.id !== id));
    } catch (e) {
      setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    }
  };
  return (
    <Card className="no-print">
      <CardContent className="space-y-3 p-5 text-sm">
        <p className="font-medium">{t("family.files.title")}</p>
        <p className="text-muted-foreground">{t("family.files.explain")}</p>
        {family.length === 0 && <p className="text-muted-foreground">{t("family.files.none")}</p>}
        {family.map((f) => (
          <div key={f.id} className="flex flex-wrap items-center gap-2">
            <Input className="h-8 w-48" value={f.label} aria-label={t("family.files.name")} onChange={(e) => void update(f.id, f.role, e.target.value)} />
            <Select className="h-8 w-40" value={f.role} aria-label={t("family.files.role")} onChange={(e) => void update(f.id, e.target.value as Role, f.label)}>
              {ROLES.map((r) => (
                <option key={r} value={r}>
                  {t(`family.role.${r}`)}
                </option>
              ))}
            </Select>
            <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground" title={f.path}>
              {f.file_name}
              {f.missing ? ` · ${t("family.files.missing")}` : ` · ${t(`family.sex.${f.summary.sex}`)} · ${f.summary.build}`}
            </span>
            {samePath(f.path) && <span className="shrink-0 text-xs text-amber-600 dark:text-amber-400">{t("family.files.same_as_yours")}</span>}
            <Button variant="ghost" size="sm" onClick={() => void remove(f.id)}>
              <X /> {t("extras.kin.forget")}
            </Button>
          </div>
        ))}
        <div className="flex flex-wrap items-center gap-2">
          <Select className="h-9 w-40" value={role} aria-label={t("family.files.role")} onChange={(e) => setRole(e.target.value as Role)}>
            {ROLES.map((r) => (
              <option key={r} value={r}>
                {t(`family.role.${r}`)}
              </option>
            ))}
          </Select>
          <Button disabled={busy || !consent} title={consent ? undefined : t("family.files.consent_first")} onClick={() => void add()}>
            {busy ? <Loader2 className="animate-spin" /> : <FileUp />} {t("family.files.add")}
          </Button>
          {error && <span className="text-destructive">{error}</span>}
        </div>
        <label className="flex items-start gap-2">
          <input type="checkbox" className="mt-0.5 size-4 shrink-0 accent-primary" checked={consent} onChange={(e) => setConsent(e.target.checked)} />
          <span>{t("family.files.consent_check")}</span>
        </label>
        <p className="text-xs text-muted-foreground">{t("family.files.private")}</p>
      </CardContent>
    </Card>
  );
}

// ---------- Carriers ----------

function Warning() {
  const { t } = useTranslation();
  return (
    <div className="flex gap-3 rounded-lg border border-amber-500/50 bg-amber-500/10 p-4 text-sm">
      <AlertTriangle className="mt-0.5 size-5 shrink-0 text-amber-600 dark:text-amber-400" />
      <div className="space-y-1">
        <p className="font-medium">{t("family.car.warning_title")}</p>
        <p>{t("family.car.warning_chip")}</p>
        <p>{t("family.car.warning_confirm")}</p>
        <p>{t("family.car.warning_nothing")}</p>
      </div>
    </div>
  );
}

function CarriersTab({ report, textOk, chromOk }: { report: FamilyReport; textOk: (s: string) => boolean; chromOk: (c: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const { opened } = useApp();
  const partners = report.people.filter((p) => p.role === "partner");
  return (
    <>
      <Warning />
      {report.clinvar_missing && <Offer id={opened?.summary.build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37"} text={t("family.car.need_clinvar")} />}
      {partners.length === 0 && (
        <Card>
          <CardContent className="p-6 text-sm">{t("family.car.no_partner")}</CardContent>
        </Card>
      )}
      {report.carriers.map((c) => {
        const genes = carrierGenes(c, { textOk, chromOk, name });
        return (
          <div key={c.partner} className="space-y-3">
            <Card>
              <CardContent className="space-y-1 p-5 text-sm">
                <p>{t("family.car.summary", { partner: name(c.partner), n: c.genes.length, count: c.genes.length })}</p>
                <p className="text-xs text-muted-foreground">
                  {t("family.car.tested", {
                    you: formatNumber(c.tested_you, lng),
                    partner: formatNumber(c.tested_partner, lng),
                    total: formatNumber(c.pathogenic_total, lng),
                    name: name(c.partner),
                  })}
                </p>
                {(c.only_you.length > 0 || c.only_partner.length > 0) && (
                  <p className="text-xs text-muted-foreground">{t("family.car.only_one", { you: c.only_you.length, partner: c.only_partner.length, name: name(c.partner) })}</p>
                )}
              </CardContent>
            </Card>
            <ItemReliabilityTabs items={genes} rel={(g) => g.reliability} render={(g) => <CarrierCard key={g.gene} g={g} c={c} report={report} />} intro={(r) => t(`tip.rel.car.${r}`)} />
          </div>
        );
      })}
    </>
  );
}

function riskText(g: CarrierGene, c: CoupleReport, lng: string, t: (k: string, o?: Record<string, unknown>) => string) {
  const r = g.risk;
  if (g.mode === "autosomal_recessive" && r.affected !== null) {
    const base = t("family.car.risk_ar", { affected: chance(r.affected, lng, t), carrier: chance(r.carrier ?? 0, lng, t) });
    return r.affected_max ? `${base} ${t("family.car.risk_max", { max: chance(r.affected_max, lng, t) })}` : base;
  }
  if (r.sons_affected !== null) {
    return t("family.car.risk_x", {
      sons: chance(r.sons_affected, lng, t),
      daughters: chance(r.daughters_affected ?? 0, lng, t),
      carriers: chance(r.daughters_carriers ?? 0, lng, t),
    });
  }
  return t("family.car.risk_x_unknown", { you: t(`family.sex.${c.you_sex}`), partner: t(`family.sex.${c.partner_sex}`) });
}

function VariantList({ who, list }: { who: string; list: CarrierVariant[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const stars = (n: number) => "★".repeat(n) + "☆".repeat(Math.max(0, 4 - n));
  if (list.length === 0) return <p className="text-xs text-muted-foreground">{t("family.car.none_in", { who })}</p>;
  return (
    <div className="space-y-1">
      {list.map((v) => (
        <dl key={`${v.pos}-${v.alternate}`} className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
          <div>
            <dt className="text-muted-foreground">{t("family.car.genotype_of", { who })}</dt>
            <dd className="font-mono">
              {v.genotype} · {t(`zygosity.${v.zygosity}`)}
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">{t("health.variant")}</dt>
            <dd className="break-all font-mono">{`${v.rsid ? `rs${v.rsid} · ` : ""}${v.chrom}:${formatNumber(v.pos, lng)} ${v.reference}>${v.alternate}`}</dd>
          </div>
          <div>
            <dt className="text-muted-foreground">ClinVar</dt>
            <dd>
              {t(`category.${v.category}`)} · {stars(v.stars)}
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">{t("family.car.reading")}</dt>
            <dd>
              {t(`reliability.${v.reliability}`)}
              {v.imputed !== null ? ` · ${t("health.deduced")}` : ""}
              {v.origin ? ` · ${t(`family.ph.origin.${v.origin}`)}` : ""}
            </dd>
          </div>
          {v.reasons.length > 0 && (
            <ul className="col-span-full list-disc ps-5 text-muted-foreground">
              {v.reasons.map((r) => (
                <li key={r}>{t(`reason.${r}`)}</li>
              ))}
            </ul>
          )}
        </dl>
      ))}
    </div>
  );
}

function CarrierCard({ g, c, report }: { g: CarrierGene; c: CoupleReport; report: FamilyReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const deduced = [...g.you, ...g.partner].some((v) => v.imputed !== null);
  const ids = [...new Set([...g.you, ...g.partner].map((v) => v.variation_id).filter((x): x is number => x !== null))];
  return (
    <ResultCard
      title={g.gene}
      mono
      lowered={{ from: g.source_level, to: g.reliability }}
      badges={
        <>
          <ReliabilityBadge r={g.reliability} />
          <Badge variant="secondary">{t(`family.car.mode.${g.mode}`)}</Badge>
          {deduced && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={<ConditionList conditions={g.conditions} />}
      headline={riskText(g, c, lng, t)}
      rows={[]}
      details={
        <>
          <VariantList who={t("family.you")} list={g.you} />
          <VariantList who={name(c.partner)} list={g.partner} />
          <p className="text-xs">
            {t("family.car.readings", {
              you: g.you_reliability ? t(`reliability.${g.you_reliability}`) : "—",
              partner: g.partner_reliability ? t(`reliability.${g.partner_reliability}`) : "—",
              name: name(c.partner),
            })}
          </p>
          <Reasons list={g.reasons} prefix="family.car.reason" />
          <p className="text-xs text-muted-foreground">{t("family.car.inheritance", { list: g.inheritance.map((m) => t(`moi.${m}`, { defaultValue: m })).join(", ") })}</p>
        </>
      }
      clinvarIds={ids}
    />
  );
}

// ---------- Your two copies ----------

function PhaseChart({ chroms }: { chroms: PhaseChrom[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const build = React.useCallback(
    (c: ChartTheme) => {
      const pct = (x: number, n: number) => (n ? (x / n) * 100 : 0);
      return {
        grid: { left: 40, right: 12, top: 8, bottom: 52 },
        tooltip: c.print
          ? undefined
          : {
              trigger: "axis",
              axisPointer: { type: "shadow" },
              confine: true,
              ...c.tooltip,
              formatter: (ps: { dataIndex: number }[]) => {
                const x = chroms[ps[0].dataIndex];
                return tooltipHtml(t("extras.chrom", { chrom: x.chrom }), [
                  [t("family.ph.het"), formatNumber(x.het, lng)],
                  [t("family.ph.phased"), `${formatNumber(x.phased, lng)} (${formatPercent(x.het ? x.phased / x.het : 0, lng, 0)})`],
                  [t("family.ph.inconsistent"), formatNumber(x.inconsistent, lng)],
                ]);
              },
            },
        legend: { bottom: 0, left: 20, itemWidth: 12, itemHeight: 8, selectedMode: false, textStyle: { color: c.text, fontSize: 11 }, data: [t("family.ph.phased"), t("family.ph.unphased")] },
        xAxis: { type: "category", data: chroms.map((x) => x.chrom), axisLabel: { color: c.muted, fontSize: 10 }, axisLine: { lineStyle: { color: c.axis } }, axisTick: { show: false } },
        yAxis: { type: "value", max: 100, axisLabel: { color: c.muted, fontSize: 10, formatter: "{value} %" }, splitLine: { lineStyle: { color: c.axis, opacity: 0.5 } } },
        series: [
          { name: t("family.ph.phased"), type: "bar", stack: "x", barMaxWidth: 18, itemStyle: { color: c.primary }, data: chroms.map((x) => pct(x.phased, x.het)) },
          { name: t("family.ph.unphased"), type: "bar", stack: "x", barMaxWidth: 18, itemStyle: { color: c.track, borderRadius: [4, 4, 0, 0] }, data: chroms.map((x) => pct(x.het - x.phased, x.het)) },
        ],
      };
    },
    [chroms, lng, t],
  );
  return <EChart build={build} height={220} label={t("family.ph.chart")} />;
}

function PhaseTab({ report, textOk, chromOk }: { report: FamilyReport; textOk: (s: string) => boolean; chromOk: (c: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const [note, setNote] = React.useState<string | null>(null);
  const ph = report.phase;
  const withHet = React.useMemo(() => (ph ? ph.chroms.filter((c) => c.het > 0) : []), [ph]);
  if (!ph) {
    return (
      <>
        <Card>
          <CardContent className="p-6 text-sm">{t("family.ph.no_parents")}</CardContent>
        </Card>
      </>
    );
  }
  const exportTable = async () => {
    const path = await saveDialog({ defaultPath: `${t("family.ph.export_name")}.tsv`.replace(/[<>:"/|?*]/g, "_"), filters: [{ name: "TSV", extensions: ["tsv", "txt"] }] });
    if (!path) return;
    try {
      const n = await familyApi.exportPhase(path);
      setNote(t("family.ph.exported", { n: formatNumber(n, lng), path }));
    } catch (e) {
      setNote(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    }
  };
  const items = phaseItems(ph, { textOk, chromOk, name });
  return (
    <>
      <PhaseSummary ph={ph} name={name} />
      <Card>
        <CardContent className="space-y-2 p-5 text-sm">
          <PhaseChart chroms={withHet} />
          <div className="no-print flex flex-wrap items-center gap-2">
            <Button variant="outline" size="sm" onClick={() => void exportTable()}>
              <Download /> {t("family.ph.export")}
            </Button>
            <span className="text-xs text-muted-foreground">{note ?? t("family.ph.export_note")}</span>
          </div>
        </CardContent>
      </Card>
      <ItemReliabilityTabs
        items={items}
        rel={(x) => ("o" in x ? x.o.reliability : x.c.reliability)}
        render={(x) => ("o" in x ? <OriginCard key={`o-${x.o.chrom}-${x.o.pos}-${x.o.alternate}`} o={x.o} ph={ph} name={name} /> : <PhaseChromCard key={`c-${x.c.chrom}`} c={x.c} />)}
        intro={(r) => t(`tip.rel.ph.${r}`)}
      />
    </>
  );
}

function PhaseSummary({ ph, name }: { ph: PhaseReport; name: (id: number) => string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const parents = [ph.father, ph.mother].filter((x): x is number => x !== null).map(name).join(t("family.and"));
  return (
    <Card>
      <CardContent className="space-y-1 p-5 text-sm">
        <p>
          {t("family.ph.summary", {
            parents,
            het: formatNumber(ph.het, lng),
            phased: formatNumber(ph.phased, lng),
            pct: formatPercent(ph.het ? ph.phased / ph.het : 0, lng, 0),
          })}
        </p>
        <p className="text-xs text-muted-foreground">
          {t("family.ph.inconsistent_summary", { n: formatNumber(ph.inconsistent, lng), compared: formatNumber(ph.compared, lng), pct: formatPercent(ph.compared ? ph.inconsistent / ph.compared : 0, lng, 2) })}
        </p>
        {ph.parents_confirmed
          .filter(([, ok]) => ok === false)
          .map(([id]) => (
            <p key={id} className="text-destructive">
              {t("family.ph.not_parent", { name: name(id) })}
            </p>
          ))}
        {ph.reasons
          .filter((r) => r === "roles_swapped" || r === "father_not_male" || r === "mother_not_female")
          .map((r) => (
            <p key={r} className={r === "roles_swapped" ? undefined : "text-destructive"}>
              {t(`family.ph.role_text.${r}`)}
            </p>
          ))}
        {ph.reliability && (
          <p className="flex items-center gap-2 text-xs">
            <ReliabilityBadge r={ph.reliability} />
            {ph.reasons.map((r) => t(`family.ph.reason.${r}`)).join(" ")}
          </p>
        )}
        {ph.reliability && <LoweredNotice from={ph.source_level} to={ph.reliability} />}
      </CardContent>
    </Card>
  );
}

function OriginCard({ o, ph, name }: { o: VariantOrigin; ph: PhaseReport; name: (id: number) => string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const father = ph.father !== null ? name(ph.father) : t("family.role.father");
  const mother = ph.mother !== null ? name(ph.mother) : t("family.role.mother");
  return (
    <ResultCard
      title={o.genes.join(", ") || "—"}
      lowered={{ from: o.source_level, to: o.reliability }}
      mono
      badges={
        <>
          <ReliabilityBadge r={o.reliability} />
          <Badge variant="secondary">{t(`family.ph.origin.${o.origin}`)}</Badge>
          <Badge variant="secondary" tip={t(`tip.category.${o.category}`, { defaultValue: "" })}>
            {t(`category.${o.category}`)}
          </Badge>
        </>
      }
      subtitle={<ConditionList conditions={o.conditions} />}
      headline={t(`family.ph.origin_text.${o.origin}`, { father, mother })}
      rows={[
        {
          genotype: o.genotype,
          zygosity: t(`zygosity.${o.zygosity}`),
          variant: `${o.rsid ? `rs${o.rsid} · ` : ""}${o.chrom}:${formatNumber(o.pos, lng)} ${o.reference}>${o.alternate}`,
          stars: o.stars,
        },
      ]}
      details={
        <>
          <Facts
            items={[
              [t("family.ph.genotype_of", { who: father }), o.father_genotype ?? (ph.father !== null ? t("family.ph.not_read") : "—")],
              [t("family.ph.genotype_of", { who: mother }), o.mother_genotype ?? (ph.mother !== null ? t("family.ph.not_read") : "—")],
              [t("family.ph.in_health"), t(`reliability.${o.health_reliability}`)],
            ]}
          />
          <Reasons list={o.reasons} prefix="family.ph.oreason" />
        </>
      }
      clinvarIds={o.variation_id ? [o.variation_id] : []}
    />
  );
}

function PhaseChromCard({ c }: { c: PhaseChrom }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={t("extras.chrom", { chrom: c.chrom })}
      lowered={{ from: c.source_level, to: c.reliability }}
      badges={
        <>
          <ReliabilityBadge r={c.reliability} />
          <Badge variant="secondary">{t("family.ph.tag")}</Badge>
        </>
      }
      headline={
        c.reasons.includes("male_x")
          ? t("family.ph.male_x", { n: formatNumber(c.compared, lng), bad: formatNumber(c.inconsistent, lng) })
          : t("family.ph.chrom_headline", { het: formatNumber(c.het, lng), phased: formatNumber(c.phased, lng), pct: formatPercent(c.het ? c.phased / c.het : 0, lng, 0) })
      }
      rows={[]}
      details={
        <>
          <Facts
            items={[
              [t("family.ph.compared"), formatNumber(c.compared, lng)],
              [t("family.ph.inconsistent"), formatNumber(c.inconsistent, lng)],
              [t("family.ph.span"), `${cm(c.span_cm, lng)} cM`],
            ]}
          />
          <Reasons list={c.reasons} prefix="family.ph.reason" />
        </>
      }
    />
  );
}

// ---------- Shared DNA ----------

type Api = { value: (i: number) => number; coord: (v: number[]) => number[]; size: (v: number[]) => number[] };

/// Who shares what with the chosen person: one lane per other person in each chromosome.
function ShareMap({ report, focus, chromOk }: { report: FamilyReport; focus: number; chromOk: (c: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const order = React.useMemo(() => report.people.map((p) => p.id), [report]);
  const others = React.useMemo(() => order.filter((id) => id !== focus), [order, focus]);
  const rowsKey = Array.from({ length: 22 }, (_, i) => String(i + 1)).filter(chromOk).join(",");
  const rows = React.useMemo(() => (rowsKey ? rowsKey.split(",") : []), [rowsKey]);
  const build = React.useCallback(
    (c: ChartTheme) => {
      const dark = !c.print && !!window.matchMedia?.("(prefers-color-scheme: dark)").matches;
      const palette = dark ? PEOPLE_DARK : PEOPLE_LIGHT;
      const colour = (id: number) => palette[order.indexOf(id) % palette.length];
      const mb = new Intl.NumberFormat(lng, { maximumFractionDigits: 1 });
      const lanes = Math.max(1, others.length);
      const series = others.map((id, lane) => {
        const pair = report.pairs.find((p) => (p.a === focus && p.b === id) || (p.b === focus && p.a === id));
        const segs = (pair?.kinship?.segments ?? []).filter((s) => s.kind === "half" && rows.includes(s.chrom));
        return {
          type: "custom",
          name: name(id),
          itemStyle: { color: colour(id) },
          data: segs.map((s) => [s.start, s.end, rows.indexOf(s.chrom), s.length_cm]),
          encode: { x: [0, 1], y: 2 },
          renderItem: (_: unknown, api: Api) => {
            const y = api.value(2);
            const a = api.coord([api.value(0), y]);
            const b = api.coord([api.value(1), y]);
            const band = api.size([0, 1])[1] * 0.8;
            const h = Math.max(2, band / lanes - 1);
            const top = a[1] - band / 2 + lane * (band / lanes);
            return { type: "rect", shape: { x: a[0], y: top, width: Math.max(1.5, b[0] - a[0]), height: h, r: 1 }, style: { fill: colour(id) } };
          },
          tooltip: {
            formatter: (p: { dataIndex: number }) => {
              const s = segs[p.dataIndex];
              return tooltipHtml(`${name(focus)} · ${name(id)}`, [
                [t("chart.position"), `${s.chrom}: ${mb.format(s.start / 1e6)}–${mb.format(s.end / 1e6)} Mb`],
                ["cM", cm(s.length_cm, lng)],
                [t("family.reliability"), t(`reliability.${s.reliability}`)],
              ]);
            },
          },
        };
      });
      return {
        grid: { left: 28, right: 12, top: 4, bottom: 48 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        legend: { bottom: 0, left: 20, itemWidth: 12, itemHeight: 8, selectedMode: false, textStyle: { color: c.text, fontSize: 11 }, data: others.map(name) },
        xAxis: {
          type: "value",
          min: 0,
          max: CHROM_LEN_37[0],
          interval: 50e6,
          axisLabel: { color: c.muted, fontSize: 10, showMaxLabel: false, formatter: (v: number) => `${mb.format(v / 1e6)} Mb` },
          axisLine: { show: false },
          axisTick: { show: false },
          splitLine: { show: false },
        },
        yAxis: { type: "category", data: rows, inverse: true, axisLabel: { color: c.muted, fontSize: 10 }, axisLine: { show: false }, axisTick: { show: false } },
        series: [
          {
            type: "custom",
            silent: true,
            data: rows.map((r, i) => [CHROM_LEN_37[Number(r) - 1], i]),
            encode: { x: 0, y: 1 },
            renderItem: (_: unknown, api: Api) => {
              const y = api.value(1);
              const a = api.coord([0, y]);
              const b = api.coord([api.value(0), y]);
              const band = api.size([0, 1])[1] * 0.8;
              return { type: "rect", shape: { x: a[0], y: a[1] - band / 2, width: b[0] - a[0], height: band, r: 2 }, style: { fill: c.track } };
            },
          },
          ...series,
        ],
      };
    },
    [report, focus, others, order, rows, name, lng, t],
  );
  const laneRow = Math.max(16, others.length * 6 + 6);
  return <EChart build={build} height={rows.length * laneRow + 56} label={t("family.sh.map")} />;
}

function SharedTab({ report, filters, focus, setFocus }: { report: FamilyReport; filters: Filters; focus: number; setFocus: (id: number) => void }) {
  const { t } = useTranslation();
  const name = filters.name;
  const chromOk = filters.chromOk;
  const pairs = sharedPairs(report, focus, filters);
  const ok = pairs.filter((p) => p.kinship);
  const failed = pairs.filter((p) => !p.kinship);
  return (
    <>
      <Offer id="genetic_map" text={t("extras.need_map")} />
      <div className="no-print flex flex-wrap items-center gap-2 text-sm">
        <span>{t("family.sh.focus")}</span>
        {report.people.map((p) => (
          <Button key={p.id} variant={focus === p.id ? "default" : "outline"} size="sm" onClick={() => setFocus(p.id)}>
            {name(p.id)}
          </Button>
        ))}
      </div>
      <Card>
        <CardContent className="space-y-2 p-5 text-sm">
          <p>{focus === 0 ? t("family.sh.map_intro_you") : t("family.sh.map_intro", { name: name(focus) })}</p>
          <ShareMap report={report} focus={focus} chromOk={chromOk} />
        </CardContent>
      </Card>
      {failed.map((p) => (
        <p key={`${p.a}-${p.b}`} className="text-sm text-muted-foreground">
          {t(`family.sh.error.${p.error}`, { a: name(p.a), b: name(p.b) })}
        </p>
      ))}
      <ItemReliabilityTabs items={ok} rel={(p) => p.kinship!.reliability} render={(p) => <PairCard key={`${p.a}-${p.b}`} p={p} report={report} chromOk={chromOk} />} intro={(r) => t(`tip.rel.kin.${r}`)} />
    </>
  );
}

function sideTotals(sides: SegmentSide[]) {
  const sum = (s: string) => sides.filter((x) => x.side === s && x.length_cm >= 7).reduce((n, x) => n + x.length_cm, 0);
  return { paternal: sum("paternal"), maternal: sum("maternal"), both: sum("both"), unknown: sum("unknown") };
}

function PairCard({ p, report, chromOk }: { p: Pair; report: FamilyReport; chromOk: (c: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const k = p.kinship!;
  const sides = p.a === 0 ? report.sides.filter((s) => s.with === p.b) : [];
  const totals = sideTotals(sides);
  const segments = k.segments.filter((s) => s.kind === "half" && chromOk(s.chrom));
  const shownSides = sides.filter((x) => chromOk(x.chrom) && x.side !== "unknown");
  return (
    <ResultCard
      title={t("family.sh.pair_title", { a: name(p.a), b: name(p.b) })}
      lowered={{ from: k.source_level, to: k.reliability }}
      badges={
        <>
          <ReliabilityBadge r={k.reliability} />
          <Badge variant="secondary">{t(`extras.rel.${k.relationship}`)}</Badge>
        </>
      }
      headline={t(`extras.rel_text.${k.relationship}`)}
      rows={[]}
      details={
        <>
          <Facts
            items={[
              [t("extras.kin.total"), t("extras.kin.total_value", { cm: cm(k.total_cm, lng), n: k.count, count: k.count })],
              [t("extras.kin.longest"), `${cm(k.longest_cm, lng)} cM`],
              [t("extras.kin.full"), `${cm(k.full_cm, lng)} cM`],
              [t("extras.kin.coefficient"), new Intl.NumberFormat(lng, { maximumFractionDigits: 3 }).format(k.kinship)],
              [t("extras.kin.ibs0"), formatPercent(k.ibs0, lng, 2)],
              [t("extras.kin.markers"), formatNumber(k.markers, lng)],
            ]}
          />
          {k.alternatives.length > 0 && (
            <p className="text-xs">
              <span className="font-medium">{t("extras.kin.alternatives")}:</span> {k.alternatives.map((a) => t(`extras.rel.${a}`)).join(" · ")}
            </p>
          )}
          {sides.length > 0 && (
            <p className="text-xs">
              {t("family.sh.sides", {
                paternal: cm(totals.paternal, lng),
                maternal: cm(totals.maternal, lng),
                both: cm(totals.both, lng),
                unknown: cm(totals.unknown, lng),
              })}
            </p>
          )}
          <Reasons list={k.reasons} prefix="extras.kin_reason" />
          {shownSides.length > 0 && (
            <div className="space-y-0.5 text-xs">
              <p className="font-medium">{t("family.sh.sides_title")}</p>
              <ul className="space-y-0.5">
                {shownSides.map((x) => (
                  <li key={`${x.chrom}-${x.start}`} className="flex flex-wrap items-center gap-2">
                    <ReliabilityBadge r={x.reliability} />
                    <span className="font-mono">{place(x.chrom, x.start, x.end, lng)}</span>
                    <span>{cm(x.length_cm, lng)} cM</span>
                    <span className="text-muted-foreground">· {t(`family.sh.side.${x.side}`)}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
          {segments.length > 0 && (
            <ul className="space-y-0.5 text-xs">
              {segments.map((s) => (
                <li key={`${s.chrom}-${s.start}`} className="flex flex-wrap items-center gap-2">
                  <ReliabilityBadge r={s.reliability} />
                  <span className="font-mono">{place(s.chrom, s.start, s.end, lng)}</span>
                  <span>{cm(s.length_cm, lng)} cM</span>
                </li>
              ))}
            </ul>
          )}
        </>
      }
    />
  );
}

// ---------- Triangulation ----------

function triangleMarks(list: Triangle[], name: (id: number) => string, lng: string): IdeogramMark[] {
  return list.map((x) => ({ chrom: x.chrom_index, start: x.start, end: x.end, reliability: x.reliability, title: `${x.people.map(name).join(" · ")} · ${cm(x.length_cm, lng)} cM` }));
}

function TrianglesTab({ report, chromOk, textOk }: { report: FamilyReport; chromOk: (c: string) => boolean; textOk: (s: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const list = trianglesShown(report, { textOk, chromOk, name });
  if (report.people.length < 3) {
    return (
      <>
        <Card>
          <CardContent className="p-6 text-sm">{t("family.tr.need_three")}</CardContent>
        </Card>
      </>
    );
  }
  return (
    <>
      <Card>
        <CardContent className="space-y-2 p-5 text-sm">
          <p>{t("family.tr.summary", { n: report.triangles.length })}</p>
          <Ideogram marks={triangleMarks(list, name, lng)} />
        </CardContent>
      </Card>
      <ItemReliabilityTabs items={list} rel={(x) => x.reliability} render={(x) => <TriangleCard key={`${x.people.join("-")}-${x.chrom}-${x.start}`} x={x} report={report} />} intro={(r) => t(`tip.rel.tr.${r}`)} />
    </>
  );
}

function TriangleCard({ x, report }: { x: Triangle; report: FamilyReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  return (
    <ResultCard
      title={t("extras.chrom", { chrom: x.chrom })}
      badges={
        <>
          <ReliabilityBadge r={x.reliability} />
          <Badge variant="secondary">{t("family.tr.tag")}</Badge>
        </>
      }
      subtitle={<span className="font-mono text-xs">{place(x.chrom, x.start, x.end, lng)}</span>}
      headline={t(x.people.includes(0) ? "family.tr.headline" : "family.tr.headline_others", { a: name(x.people[0]), b: name(x.people[1]), c: name(x.people[2]), cm: cm(x.length_cm, lng) })}
      rows={[]}
      details={<Reasons list={x.reasons} prefix="family.tr.reason" />}
    />
  );
}

// ---------- Printed report ----------

/// The whole analysis, tab by tab and level by level, for printing or PDF.
function FamilyPrint({ report }: { report: FamilyReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const name = useNames(report);
  const levels = <T,>(items: T[], rel: (x: T) => Reliability, render: (x: T) => React.ReactNode) =>
    RELIABILITY_LEVELS.map((r) => {
      const list = items.filter((x) => rel(x) === r);
      return (
        <div key={r} className="space-y-2">
          <h3 className="text-base font-semibold">
            {t(`reliability.${r}`)} ({list.length})
          </h3>
          {list.length === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : list.map(render)}
        </div>
      );
    });
  const ph = report.phase;
  const people = report.people.filter((p) => p.id !== 0).map((p: PersonInfo) => `${p.label} (${t(`family.role.${p.role}`)})`).join(", ");
  return (
    <div className="print-only space-y-4">
      <p className="text-sm">{t("family.print_people", { list: people })}</p>
      {printSection(
        t("family.tab.carriers"),
        t("family.intro.carriers"),
        <>
          <Warning />
          {report.carriers.length === 0 && <p className="text-sm text-muted-foreground">{t("family.car.no_partner")}</p>}
          {report.carriers.map((c) => (
            <div key={c.partner} className="space-y-2">
              <p className="text-sm">{t("family.car.summary", { partner: name(c.partner), n: c.genes.length, count: c.genes.length })}</p>
              {levels(c.genes, (g) => g.reliability, (g) => <CarrierCard key={g.gene} g={g} c={c} report={report} />)}
            </div>
          ))}
        </>,
      )}
      {printSection(
        t("family.tab.phase"),
        t("family.intro.phase"),
        ph ? (
          <>
            <PhaseSummary ph={ph} name={name} />
            <PhaseChart chroms={ph.chroms.filter((c) => c.het > 0)} />
            {levels<{ o: VariantOrigin } | { c: PhaseChrom }>(
              [...ph.origins.map((o) => ({ o })), ...ph.chroms.map((c) => ({ c }))],
              (x) => ("o" in x ? x.o.reliability : x.c.reliability),
              (x) => ("o" in x ? <OriginCard key={`o-${x.o.chrom}-${x.o.pos}-${x.o.alternate}`} o={x.o} ph={ph} name={name} /> : <PhaseChromCard key={`c-${x.c.chrom}`} c={x.c} />),
            )}
          </>
        ) : (
          <p className="text-sm text-muted-foreground">{t("family.ph.no_parents")}</p>
        ),
      )}
      {printSection(
        t("family.tab.shared"),
        t("family.intro.shared"),
        <>
          <ShareMap report={report} focus={0} chromOk={() => true} />
          {levels(
            report.pairs.filter((p) => p.kinship),
            (p) => p.kinship!.reliability,
            (p) => <PairCard key={`${p.a}-${p.b}`} p={p} report={report} chromOk={() => true} />,
          )}
        </>,
      )}
      {printSection(
        t("family.tab.triangles"),
        t("family.intro.triangles"),
        <>
          <Ideogram marks={triangleMarks(report.triangles, name, lng)} />
          {levels(report.triangles, (x) => x.reliability, (x) => <TriangleCard key={`${x.people.join("-")}-${x.chrom}-${x.start}`} x={x} report={report} />)}
        </>,
      )}
    </div>
  );
}
