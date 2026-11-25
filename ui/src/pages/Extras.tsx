// Extras: consanguinity (runs of homozygosity), sex chromosomes, kinship with a relative's
// file, what the imputation adds and what changed with the last ClinVar update. Same
// skeleton as Health: one tab per analysis, inside it the reliability sub-tabs.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { FileUp, Loader2, Sparkles, X } from "lucide-react";
import {
  api,
  isUiError,
  type ClinvarChange,
  type ClinvarClass,
  type ExtrasReport,
  type IbdSegment,
  type ImputationChrom,
  type KinshipReport,
  type Reliability,
  type RohReport,
  type RohTract,
  type SexFinding,
  type SexReport,
} from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { familyApi } from "@/lib/familyApi";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { ConditionList, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { Ideogram, type IdeogramMark } from "@/components/Ideogram";
import { BaseCard, family } from "@/pages/Bases";

const REL = ["good", "fair", "poor"] as const;
const TABS = ["roh", "sex", "kinship", "imputation", "clinvar"] as const;
type Tab = (typeof TABS)[number];

/// Average shared cM for each relationship (Shared cM Project, Bettinger 2020), to give a
/// sense of scale next to the estimate.
const AVERAGE_CM: Record<string, number> = {
  parent_child: 3485,
  full_siblings: 2613,
  second_degree: 1750,
  third_degree: 866,
  meioses5: 433,
  meioses6: 229,
  meioses7: 122,
  meioses8: 73,
  meioses9: 48,
  meioses10: 35,
};

/// Label/value pairs in the same grid as the result cards.
export function Facts({ items }: { items: [string, React.ReactNode][] }) {
  return (
    <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
      {items.map(([k, v]) => (
        <div key={k}>
          <dt className="text-muted-foreground">{k}</dt>
          <dd>{v}</dd>
        </div>
      ))}
    </dl>
  );
}

export function Reasons({ list, prefix }: { list: string[]; prefix: string }) {
  const { t } = useTranslation();
  if (list.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {list.map((r) => (
        <li key={r}>{t(`${prefix}.${r}`)}</li>
      ))}
    </ul>
  );
}

export function cm(x: number, lng: string) {
  return new Intl.NumberFormat(lng, { maximumFractionDigits: 1 }).format(x);
}

export function place(chrom: string, start: number, end: number, lng: string) {
  return `${chrom}:${formatNumber(start, lng)}–${formatNumber(end, lng)}`;
}

/// One row of reliability sub-tabs with their counts and the cards of each level.
export function ReliabilityTabs<T>({ items, rel, render, intro }: { items: T[]; rel: (x: T) => Reliability; render: (x: T) => React.ReactNode; intro?: (r: Reliability) => string }) {
  const { t } = useTranslation();
  const first = REL.find((r) => items.some((x) => rel(x) === r)) ?? "good";
  return (
    <Tabs defaultValue={first}>
      <TabsList className="no-print">
        {REL.map((r) => (
          <TabsTrigger key={r} value={r} tip={t(`tip.level_tab.${r}`)}>
            {t(`reliability.${r}`)} <Count n={items.filter((x) => rel(x) === r).length} />
          </TabsTrigger>
        ))}
      </TabsList>
      {REL.map((r) => (
        <TabsContent key={r} value={r} className="space-y-3">
          {intro && <p className="text-sm text-muted-foreground">{intro(r)}</p>}
          <PagedList items={items.filter((x) => rel(x) === r)} render={render} />
        </TabsContent>
      ))}
    </Tabs>
  );
}

/// The base that a tab needs, when it is not installed: what it adds and its download card.
export function Offer({ id, text }: { id: string; text: string }) {
  const { bases } = useApp();
  const b = bases.find((x) => x.source.id === id);
  if (!b || b.current) return null;
  return (
    <div className="no-print space-y-2">
      <p className="text-sm">{text}</p>
      <BaseCard b={b} compact />
    </div>
  );
}

export default function ExtrasPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { opened, setPage, bases, extras, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.extras;
  const printing = usePrinting();
  const imputing = running.extras === "imputed" ? imputingAll : null;
  const err = analysisErrors.extras;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [tab, setTab] = React.useState<Tab>("roh");
  const build = opened?.summary.build;
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || busy) return;
    run("extras", mode);
  };
  const optionalIds = ["genetic_map", "thousand_genomes", "imputation_panel", build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37"];
  if (build === "GRCh36") optionalIds.push("liftover_grch36");
  if (build === "GRCh38") optionalIds.push("liftover_grch38");
  const newBases = extras ? bases.filter((b) => b.current && optionalIds.includes(b.source.id) && b.source.id !== "imputation_panel" && !extras.bases_used.some((u) => u.id === b.source.id)) : [];
  const optionalMissing = bases.filter((b) => optionalIds.includes(b.source.id) && !b.current);

  const q = query.trim().toLowerCase().replace(/^chr/, "");
  const chromOk = (c: string) => !q || c.toLowerCase() === q;
  const textOk = (s: string) => !q || s.toLowerCase().includes(q);

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.extras")}
        subtitle={t("extras.subtitle")}
        canAnalyse={!!opened}
        busy={busy}
        hasResults={!!extras}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!extras} newBases={newBases} ready={true} needed={[]} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {extras && (
        <>
          <SearchBox value={query} onChange={setQuery} placeholder={t("extras.search")} />
          <Tabs value={tab} onValueChange={(v) => setTab(v as Tab)} className="no-print">
            <TabsList className="no-print">
              {TABS.map((x) => (
                <TabsTrigger key={x} value={x} tip={t(`tip.extras_tab.${x}`)}>
                  {t(`extras.tab.${x}`)}
                </TabsTrigger>
              ))}
            </TabsList>
            <TabsContent value="roh" className="space-y-3">
              <RohTab r={extras.roh} extras={extras} chromOk={chromOk} />
            </TabsContent>
            <TabsContent value="sex" className="space-y-3">
              <SexTab s={extras.sex} textOk={textOk} />
            </TabsContent>
            <TabsContent value="kinship" className="space-y-3">
              <KinshipTab extras={extras} chromOk={chromOk} />
            </TabsContent>
            <TabsContent value="imputation" className="space-y-3">
              <ImputationTab extras={extras} chromOk={chromOk} onImpute={() => analyse("imputed")} panelReady={panelReady} busy={busy} />
            </TabsContent>
            <TabsContent value="clinvar" className="space-y-3">
              <ClinvarTab extras={extras} textOk={textOk} />
            </TabsContent>
          </Tabs>
          {printing && <ExtrasPrint extras={extras} />}

          <Fold title={t("extras.coverage_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              <p>{t("extras.cov.markers", { n: formatNumber(extras.roh.markers, lng) })}</p>
              {!extras.on_grch37 && <p>{t("extras.cov.not_grch37")}</p>}
              {!extras.map_real && <p>{t("extras.cov.approx_map")}</p>}
              {!extras.roh.lod_available && <p>{t("extras.cov.no_lod")}</p>}
              <p>{t("extras.cov.read_only")}</p>
              <p>{t("extras.cov.sex_limits")}</p>
              <p>{t("extras.cov.kinship_limits")}</p>
              <p>{t("extras.cov.clinvar_limits")}</p>
              <p className="font-medium">{t("extras.cov.not_diagnosis")}</p>
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {extras.bases_used.map((u) => (
                <p key={u.id}>
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`extras.base_role.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              {extras.bases_used.length === 0 && <p className="text-muted-foreground">{t("extras.no_bases_used")}</p>}
              <p>{t("extras.own_methods")}</p>
              {optionalMissing.length > 0 && (
                <p className="no-print text-muted-foreground">
                  {t("health.optional_missing", { list: optionalMissing.map((b) => t(`base_name.${b.source.id}`)).join(", ") })}{" "}
                  <Button variant="link" size="sm" className="h-auto" onClick={() => setPage("bases")}>
                    {t("nav.bases")}
                  </Button>
                </p>
              )}
            </CardContent>
          </Fold>
        </>
      )}
    </div>
  );
}

// ---------- Runs of homozygosity ----------

function rohMarks(tracts: RohTract[], t: (k: string, o?: Record<string, unknown>) => string, lng: string): IdeogramMark[] {
  return tracts.map((x) => ({
    chrom: x.chrom_index,
    start: x.start,
    end: x.end,
    reliability: x.reliability,
    title: `${t("extras.chrom", { chrom: x.chrom })} · ${cm(x.length_cm, lng)} cM · ${t(`reliability.${x.reliability}`)}`,
  }));
}

function RohTab({ r, extras, chromOk }: { r: RohReport; extras: ExtrasReport; chromOk: (c: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const tracts = r.tracts.filter((x) => chromOk(x.chrom));
  type Item = { estimate: true } | RohTract;
  const items: Item[] = [{ estimate: true as const }, ...tracts];
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("extras.intro.roh")}</p>
      <Offer id="genetic_map" text={t("extras.need_map")} />
      <Offer id="thousand_genomes" text={t("extras.need_kg_roh")} />
      <Card>
        <CardContent className="space-y-2 p-5 text-sm">
          <p>
            {t("extras.roh.summary", {
              n: r.tracts.length,
              cm: cm(r.total_cm, lng),
              longest: cm(r.longest_cm, lng),
              froh: formatPercent(r.froh, lng, 2),
            })}
          </p>
          <Ideogram marks={rohMarks(tracts, t, lng)} />
          {!extras.on_grch37 && <p className="text-xs text-muted-foreground">{t("extras.cov.not_grch37")}</p>}
        </CardContent>
      </Card>
      <ReliabilityTabs
        items={items}
        rel={(x) => ("estimate" in x ? r.estimate_reliability : x.reliability)}
        render={(x) => ("estimate" in x ? <RohEstimateCard key="estimate" r={r} /> : <RohCard key={`${x.chrom}-${x.start}`} x={x} />)}
        intro={(rel) => t(`extras.roh.intro_${rel}`)}
      />
    </>
  );
}

function RohEstimateCard({ r }: { r: RohReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={t("extras.roh.estimate_title")}
      badges={
        <>
          <ReliabilityBadge r={r.estimate_reliability} />
          <Badge variant="secondary">{t("extras.roh.estimate_tag")}</Badge>
        </>
      }
      headline={t(`extras.roh.estimate.${r.estimate}`)}
      rows={[]}
      details={
        <>
          <Facts
            items={[
              [t("extras.roh.f_long"), formatPercent(r.f_long, lng, 2)],
              [t("extras.roh.froh"), formatPercent(r.froh, lng, 2)],
              [t("extras.roh.longest"), `${cm(r.longest_cm, lng)} cM`],
              [t("extras.roh.markers"), formatNumber(r.markers, lng)],
            ]}
          />
          <p className="text-xs text-muted-foreground">{t("extras.roh.estimate_note")}</p>
        </>
      }
    />
  );
}

function RohCard({ x }: { x: RohTract }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={t("extras.chrom", { chrom: x.chrom })}
      badges={
        <>
          <ReliabilityBadge r={x.reliability} />
          <Badge variant="secondary">{t("extras.roh.tag")}</Badge>
        </>
      }
      subtitle={<span className="font-mono text-xs">{place(x.chrom, x.start, x.end, lng)}</span>}
      headline={t("extras.roh.tract_headline", { cm: cm(x.length_cm, lng), mb: cm(x.length_mb, lng) })}
      rows={[]}
      details={
        <>
          <Facts
            items={[
              [t("extras.roh.markers"), formatNumber(x.markers, lng)],
              [t("extras.roh.hets"), formatNumber(x.hets, lng)],
              [t("extras.roh.density"), t("extras.roh.density_value", { n: formatNumber(Math.round(x.density), lng) })],
              [t("extras.roh.lod"), x.lod === null ? "—" : formatNumber(Math.round(x.lod), lng)],
            ]}
          />
          <Reasons list={x.reasons} prefix="extras.roh_reason" />
        </>
      }
    />
  );
}

// ---------- Sex chromosomes ----------

function SexTab({ s, textOk }: { s: SexReport; textOk: (x: string) => boolean }) {
  const { t } = useTranslation();
  const items = s.findings.filter((f) => textOk(t(`extras.sex.${f.kind}.title`)));
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("extras.intro.sex")}</p>
      <ReliabilityTabs items={items} rel={(f) => f.reliability} render={(f) => <SexCard key={f.kind} f={f} s={s} />} />
    </>
  );
}

function SexCard({ f, s }: { f: SexFinding; s: SexReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const possible = ["possible_xxy", "possible_x0", "mixed_signals"].includes(f.kind);
  const values = {
    xhet: formatPercent(s.x_het_rate, lng, 2),
    xcalled: formatNumber(s.x_called, lng),
    ycalled: formatNumber(s.y_called, lng),
    ytotal: formatNumber(s.y_total, lng),
    yrate: formatPercent(s.y_rate, lng, 1),
  };
  return (
    <ResultCard
      title={t(`extras.sex.${f.kind}.title`)}
      badges={
        <>
          <ReliabilityBadge r={f.reliability} />
          {possible && <Badge variant="fair">{t("extras.sex.confirm_tag")}</Badge>}
        </>
      }
      headline={t(`extras.sex.${f.kind}.text`, values)}
      rows={[]}
      details={
        <Facts
          items={[
            [t("extras.sex.x_markers"), values.xcalled],
            [t("extras.sex.x_het"), `${formatNumber(s.x_het, lng)} (${values.xhet})`],
            [t("extras.sex.y_markers"), s.y_total > 0 ? `${values.ycalled} / ${values.ytotal} (${values.yrate})` : "—"],
            [t("extras.sex.auto_het"), formatPercent(s.autosomal_het_rate, lng, 1)],
          ]}
        />
      }
    />
  );
}

// ---------- Kinship ----------

function KinshipTab({ extras, chromOk }: { extras: ExtrasReport; chromOk: (c: string) => boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { setExtras, relative, setRelative, familyFiles, setFamilyFiles } = useApp();
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  // One list of other people's files, shared with Family and partner.
  const syncFamily = async () => {
    const now = await familyApi.list().catch(() => null);
    if (now) setFamilyFiles([...now, ...familyFiles.filter((f) => f.missing && !now.some((x) => x.id === f.id))]);
  };
  const compareWith = async (id: number) => {
    setBusy(true);
    setError(null);
    try {
      const r = await familyApi.compareRelative(id);
      setRelative(r.file_name);
      setExtras({ ...extras, kinship: r.kinship });
    } catch (e) {
      setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    } finally {
      setBusy(false);
    }
  };
  const loaded = familyFiles.filter((f) => !f.missing);
  const choices = loaded.length > 0 && (
    <div className="no-print flex flex-wrap items-center gap-2 text-sm">
      <span className="text-muted-foreground">{t("extras.kin.loaded")}</span>
      {loaded.map((f) => (
        <Button key={f.id} variant={relative === f.file_name ? "default" : "outline"} size="sm" disabled={busy} onClick={() => void compareWith(f.id)}>
          {f.label}
        </Button>
      ))}
    </div>
  );
  const pick = async () => {
    const path = await openDialog({
      multiple: false,
      directory: false,
      title: t("extras.kin.pick"),
      filters: [
        { name: t("home.dna_files"), extensions: ["txt", "csv", "tsv", "vcf", "gz", "zip"] },
        { name: "*", extensions: ["*"] },
      ],
    });
    if (typeof path !== "string") return;
    setBusy(true);
    setError(null);
    try {
      const r = await api.openRelative(path);
      setRelative(r.file_name);
      setExtras({ ...extras, kinship: r.kinship });
      await syncFamily();
    } catch (e) {
      setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    } finally {
      setBusy(false);
    }
  };
  const forget = async () => {
    await api.closeRelative();
    setRelative(null);
    setExtras({ ...extras, kinship: null });
    await syncFamily();
  };
  const k = extras.kinship;
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("extras.intro.kinship")}</p>
      <Offer id="genetic_map" text={t("extras.need_map")} />
      {!k ? (
        <Card className="no-print">
          <CardContent className="flex flex-col items-start gap-3 p-6 text-sm">
            <p>{t("extras.kin.explain")}</p>
            <p className="text-muted-foreground">{t("extras.kin.private")}</p>
            <Button disabled={busy} onClick={() => void pick()}>
              {busy ? <Loader2 className="animate-spin" /> : <FileUp />} {t("extras.kin.open")}
            </Button>
            {choices}
            {busy && <p className="text-muted-foreground">{t("extras.kin.comparing")}</p>}
            {error && <p className="text-destructive">{error}</p>}
          </CardContent>
        </Card>
      ) : (
        <>
          {choices}
          <div className="no-print flex flex-wrap items-center gap-2 text-sm">
            <span>{t("extras.kin.compared_with", { file: relative ?? t("extras.kin.relative") })}</span>
            <Button variant="outline" size="sm" disabled={busy} onClick={() => void pick()}>
              {busy ? <Loader2 className="animate-spin" /> : <FileUp />} {t("extras.kin.other")}
            </Button>
            <Button variant="ghost" size="sm" onClick={() => void forget()}>
              <X /> {t("extras.kin.forget")}
            </Button>
            {error && <span className="text-destructive">{error}</span>}
          </div>
          <KinshipResults k={k} chromOk={chromOk} lng={lng} />
        </>
      )}
    </>
  );
}

function KinshipResults({ k, chromOk, lng }: { k: KinshipReport; chromOk: (c: string) => boolean; lng: string }) {
  const { t } = useTranslation();
  const segments = k.segments.filter((s) => chromOk(s.chrom));
  type Item = { relationship: true } | IbdSegment;
  const items: Item[] = [{ relationship: true as const }, ...segments];
  const marks: IdeogramMark[] = segments.map((s) => ({
    chrom: s.chrom_index,
    start: s.start,
    end: s.end,
    reliability: s.reliability,
    inner: s.kind === "full",
    title: `${t("extras.chrom", { chrom: s.chrom })} · ${cm(s.length_cm, lng)} cM · ${t(`extras.kin.kind.${s.kind}`)} · ${t(`reliability.${s.reliability}`)}`,
  }));
  return (
    <>
      <Card>
        <CardContent className="space-y-2 p-5 text-sm">
          <p>{t("extras.kin.summary", { total: cm(k.total_cm, lng), n: k.count, longest: cm(k.longest_cm, lng) })}</p>
          <Ideogram marks={marks} />
          <p className="text-xs text-muted-foreground">{t("extras.kin.ideogram_note")}</p>
        </CardContent>
      </Card>
      <ReliabilityTabs
        items={items}
        rel={(x) => ("relationship" in x ? k.reliability : x.reliability)}
        render={(x) => ("relationship" in x ? <RelationshipCard key="rel" k={k} /> : <SegmentCard key={`${x.kind}-${x.chrom}-${x.start}`} s={x} />)}
        intro={(rel) => t(`extras.kin.intro_${rel}`)}
      />
    </>
  );
}

function RelationshipCard({ k }: { k: KinshipReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const avg = AVERAGE_CM[k.relationship];
  return (
    <ResultCard
      title={t(`extras.rel.${k.relationship}`)}
      badges={
        <>
          <ReliabilityBadge r={k.reliability} />
          <Badge variant="secondary">{t("extras.kin.estimate_tag")}</Badge>
        </>
      }
      headline={t(`extras.rel_text.${k.relationship}`)}
      rows={[]}
      details={
        <>
          <Facts
            items={[
              [t("extras.kin.total"), t("extras.kin.total_value", { cm: cm(k.total_cm, lng), n: k.count })],
              [t("extras.kin.longest"), `${cm(k.longest_cm, lng)} cM`],
              [t("extras.kin.full"), `${cm(k.full_cm, lng)} cM`],
              [t("extras.kin.coefficient"), new Intl.NumberFormat(lng, { maximumFractionDigits: 3 }).format(k.kinship)],
              [t("extras.kin.ibs0"), formatPercent(k.ibs0, lng, 2)],
              [t("extras.kin.markers"), formatNumber(k.markers, lng)],
              [t("extras.kin.average"), avg ? `${formatNumber(avg, lng)} cM` : "—"],
            ]}
          />
          {k.alternatives.length > 0 && (
            <p className="text-xs">
              <span className="font-medium">{t("extras.kin.alternatives")}:</span> {k.alternatives.map((a) => t(`extras.rel.${a}`)).join(" · ")}
            </p>
          )}
          <Reasons list={k.reasons} prefix="extras.kin_reason" />
          <p className="text-xs text-muted-foreground">{t("extras.kin.methods")}</p>
        </>
      }
    />
  );
}

function SegmentCard({ s }: { s: IbdSegment }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={t("extras.chrom", { chrom: s.chrom })}
      badges={
        <>
          <ReliabilityBadge r={s.reliability} />
          <Badge variant="secondary">{t(`extras.kin.kind.${s.kind}`)}</Badge>
        </>
      }
      subtitle={<span className="font-mono text-xs">{place(s.chrom, s.start, s.end, lng)}</span>}
      headline={t(`extras.kin.segment_${s.kind}`, { cm: cm(s.length_cm, lng), mb: cm(s.length_mb, lng) })}
      rows={[]}
      details={
        <>
          <Facts
            items={[
              [t("extras.kin.markers"), formatNumber(s.markers, lng)],
              [t("extras.kin.informative"), s.informative === null ? "—" : formatNumber(s.informative, lng)],
            ]}
          />
          <Reasons list={s.reasons} prefix="extras.seg_reason" />
        </>
      }
    />
  );
}

// ---------- Imputation ----------

function ImputationTab({ extras, chromOk, onImpute, panelReady, busy }: { extras: ExtrasReport; chromOk: (c: string) => boolean; onImpute: () => void; panelReady: boolean; busy: boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const im = extras.imputation;
  if (!im.done) {
    return (
      <>
        <p className="text-sm text-muted-foreground">{t("extras.intro.imputation")}</p>
        <Card className="no-print">
          <CardContent className="flex flex-col items-start gap-3 p-6 text-sm">
            <p>{t("extras.imp.not_done")}</p>
            <Button variant="outline" disabled={!panelReady || busy} onClick={onImpute}>
              <Sparkles /> {t("analysis.analyse_imputed")}
            </Button>
          </CardContent>
        </Card>
        <Offer id="imputation_panel" text={t("analysis.need_panel")} />
        <p className="print-only text-sm">{t("extras.imp.not_done")}</p>
      </>
    );
  }
  const chroms = im.chroms.filter((c) => chromOk(c.chrom));
  type Item = { c: ImputationChrom; rel: Reliability };
  const items: Item[] = REL.flatMap((rel) => chroms.filter((c) => c[rel] > 0).map((c) => ({ c, rel })));
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("extras.intro.imputation")}</p>
      <Card>
        <CardContent className="space-y-1 p-5 text-sm">
          <p>{t("extras.imp.summary", { read: formatNumber(im.read, lng), deduced: formatNumber(im.deduced, lng) })}</p>
          <Facts
            items={[
              [t("reliability.good"), `${formatNumber(im.good, lng)} (≥ 99 %)`],
              [t("reliability.fair"), `${formatNumber(im.fair, lng)} (95-99 %)`],
              [t("reliability.poor"), `${formatNumber(im.poor, lng)} (90-95 %)`],
            ]}
          />
          <p className="text-xs text-muted-foreground">{t("extras.imp.where_used")}</p>
        </CardContent>
      </Card>
      <ReliabilityTabs
        items={items}
        rel={(x) => x.rel}
        render={(x) => <ImputationCard key={`${x.c.chrom}-${x.rel}`} c={x.c} rel={x.rel} />}
        intro={(rel) => t(`extras.imp.intro_${rel}`)}
      />
    </>
  );
}

function ImputationCard({ c, rel }: { c: ImputationChrom; rel: Reliability }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <ResultCard
      title={t("extras.chrom", { chrom: c.chrom })}
      badges={
        <>
          <ReliabilityBadge r={rel} />
          <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>
        </>
      }
      headline={t("extras.imp.chrom_headline", { n: formatNumber(c[rel], lng), read: formatNumber(c.read, lng) })}
      rows={[]}
    />
  );
}

// ---------- ClinVar changes ----------

function ClinvarTab({ extras, textOk }: { extras: ExtrasReport; textOk: (x: string) => boolean }) {
  const { t } = useTranslation();
  const c = extras.clinvar;
  if (!c.available) {
    return (
      <>
        <p className="text-sm text-muted-foreground">{t("extras.intro.clinvar")}</p>
        <Card>
          <CardContent className="space-y-2 p-6 text-sm">
            <p>{c.source ? t("extras.cv.no_previous", { version: c.current_version }) : t("extras.cv.no_clinvar")}</p>
          </CardContent>
        </Card>
        {!c.source && <Offer id={extras.build === "GRCh38" ? "clinvar_grch38" : "clinvar_grch37"} text={t("health.tab_needs_base")} />}
      </>
    );
  }
  const items = c.changes.filter(
    (x) => textOk(x.genes.join(" ")) || x.conditions.some((n) => textOk(n.en) || textOk(n.local ?? "")) || textOk(`rs${x.rsid ?? ""}`) || textOk(x.chrom),
  );
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("extras.intro.clinvar")}</p>
      <p className="text-sm">{t("extras.cv.summary", { before: c.previous_version, after: c.current_version, n: c.changes.length })}</p>
      <ReliabilityTabs items={items} rel={(x) => x.reliability} render={(x) => <ChangeCard key={`${x.variation_id}-${x.pos}-${x.alternate}-${x.kind}`} x={x} />} intro={(rel) => t(`extras.cv.intro_${rel}`)} />
    </>
  );
}

function classLabel(c: ClinvarClass | null, t: (k: string) => string) {
  return c ? t(`category.${c.category}`) : t("extras.cv.not_listed");
}

function ChangeCard({ x }: { x: ClinvarChange }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const before = classLabel(x.before, t);
  const after = x.outside ? t(`extras.cv.outside.${x.outside}`) : classLabel(x.after, t);
  const stars = (n: number | null | undefined) => (n === null || n === undefined ? "—" : "★".repeat(n) + "☆".repeat(Math.max(0, 4 - n)));
  return (
    <ResultCard
      title={x.genes.join(", ") || "—"}
      genes={x.genes}
      mono
      badges={
        <>
          <ReliabilityBadge r={x.reliability} />
          <Badge variant="secondary">{t(`extras.cv.kind.${x.kind}`)}</Badge>
          {x.imputed !== null && <Badge variant="poor" tip={t("tip.deduced")}>{t("health.deduced")}</Badge>}
        </>
      }
      subtitle={<ConditionList conditions={x.conditions} />}
      headline={t("extras.cv.headline", { before, after })}
      rows={[
        {
          genotype: x.genotype,
          zygosity: t(`zygosity.${x.zygosity}`),
          variant: `${x.rsid ? `rs${x.rsid} · ` : ""}${x.chrom}:${formatNumber(x.pos, lng)} ${x.reference}>${x.alternate}`,
          scoreLabel: t("extras.cv.stars_col"),
          score: `${stars(x.before?.stars)} → ${stars(x.outside ? x.outside_stars : x.after?.stars)}`,
          scoreTip: t("tip.stars_col"),
        },
      ]}
      details={
        <>
          <p className="text-xs text-muted-foreground">{t(`extras.cv.kind_text.${x.kind}`)}</p>
          {x.reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
              {x.reasons.map((r) => (
                <li key={r}>{t(`reason.${r}`)}</li>
              ))}
            </ul>
          )}
        </>
      }
      clinvarIds={x.variation_id ? [x.variation_id] : []}
    />
  );
}

// ---------- Printed report ----------

/// The whole Extras analysis, tab by tab and level by level, for printing or PDF.
function ExtrasPrint({ extras }: { extras: ExtrasReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const section = (title: string, intro: string, children: React.ReactNode) => (
    <section className="space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{title}</h2>
      <p className="text-sm">{intro}</p>
      {children}
    </section>
  );
  const levels = <T,>(items: T[], rel: (x: T) => Reliability, render: (x: T) => React.ReactNode) =>
    REL.map((r) => {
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
  const r = extras.roh;
  const k = extras.kinship;
  const im = extras.imputation;
  const cv = extras.clinvar;
  return (
    <div className="print-only space-y-4">
      {section(
        t("extras.tab.roh"),
        t("extras.intro.roh"),
        <>
          <p className="text-sm">{t("extras.roh.summary", { n: r.tracts.length, cm: cm(r.total_cm, lng), longest: cm(r.longest_cm, lng), froh: formatPercent(r.froh, lng, 2) })}</p>
          <Ideogram marks={rohMarks(r.tracts, t, lng)} />
          {levels<{ estimate: true } | RohTract>([{ estimate: true }, ...r.tracts], (x) => ("estimate" in x ? r.estimate_reliability : x.reliability), (x) =>
            "estimate" in x ? <RohEstimateCard key="e" r={r} /> : <RohCard key={`${x.chrom}-${x.start}`} x={x} />,
          )}
        </>,
      )}
      {section(t("extras.tab.sex"), t("extras.intro.sex"), levels(extras.sex.findings, (f) => f.reliability, (f) => <SexCard key={f.kind} f={f} s={extras.sex} />))}
      {section(
        t("extras.tab.kinship"),
        t("extras.intro.kinship"),
        k ? (
          <>
            <Ideogram marks={k.segments.map((s) => ({ chrom: s.chrom_index, start: s.start, end: s.end, reliability: s.reliability, inner: s.kind === "full", title: "" }))} />
            {levels<{ relationship: true } | IbdSegment>([{ relationship: true }, ...k.segments], (x) => ("relationship" in x ? k.reliability : x.reliability), (x) =>
              "relationship" in x ? <RelationshipCard key="r" k={k} /> : <SegmentCard key={`${x.kind}-${x.chrom}-${x.start}`} s={x} />,
            )}
          </>
        ) : (
          <p className="text-sm text-muted-foreground">{t("extras.kin.none_printed")}</p>
        ),
      )}
      {section(
        t("extras.tab.imputation"),
        t("extras.intro.imputation"),
        im.done ? (
          <>
            <p className="text-sm">{t("extras.imp.summary", { read: formatNumber(im.read, lng), deduced: formatNumber(im.deduced, lng) })}</p>
            {levels(
              REL.flatMap((rel) => im.chroms.filter((c) => c[rel] > 0).map((c) => ({ c, rel }))),
              (x) => x.rel,
              (x) => <ImputationCard key={`${x.c.chrom}-${x.rel}`} c={x.c} rel={x.rel} />,
            )}
          </>
        ) : (
          <p className="text-sm text-muted-foreground">{t("extras.imp.not_done")}</p>
        ),
      )}
      {section(
        t("extras.tab.clinvar"),
        t("extras.intro.clinvar"),
        cv.available ? (
          levels(cv.changes, (x) => x.reliability, (x) => <ChangeCard key={`${x.variation_id}-${x.pos}-${x.alternate}-${x.kind}`} x={x} />)
        ) : (
          <p className="text-sm text-muted-foreground">{cv.source ? t("extras.cv.no_previous", { version: cv.current_version }) : t("extras.cv.no_clinvar")}</p>
        ),
      )}
    </div>
  );
}
