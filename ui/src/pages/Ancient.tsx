// Ancient populations (AADR): the published models of each part of the world (your genome as
// a mixture of ancient populations, fitted with qpAdm) and the ancient groups and people of
// the whole world most like you, on a globe with their date and place. The page follows the
// common skeleton: one tab per database (here only the AADR gives results), inside it
// Fiable / Con dudas / Poco fiable; the AADR quality, the period and the region are tags.
// The model shown is the one of your reference region (from your Ancestry), and the others
// can be chosen; all of them come in the same report, so nothing is analysed again.
// A second tab, «Pueblos de la historia», shows your DNA as a mixture of the peoples of the
// Iron Age to the Middle Ages of your part of the world (see AncientPeoples.tsx).
// Reports saved by older versions must keep working: the first version had only the
// European model (`components`) and no region per person; new fields are optional.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink, MapPin } from "lucide-react";
import type { AncientComponent, AncientGroup, AncientModel, AncientPerson, AncientReport, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { PRINT_CARDS, PrintRows } from "@/components/PrintRows";
import { family } from "@/pages/Bases";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArc, type GlobePoint } from "@/components/Globe";
import { RegionSelect, useReferenceRegion, type RegionChoice } from "@/components/RegionSelect";
import { worldRegion } from "@/lib/worldRegions";
import { ShortNote } from "@/components/ShortNote";
import { PeoplesCoverage, PeoplesPrint, PeoplesTab, peoplesCount, pickPeoples } from "@/pages/AncientPeoples";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
/// Periods oldest first: the European chronology, Antiquity for the rest of Asia and the
/// divisions of the Holocene for the Americas, Africa south of the Sahara and Oceania (see
/// crates/dna-ancient/src/periods.rs), interleaved by date.
const PERIODS = [
  "upper_paleolithic",
  "pleistocene",
  "mesolithic",
  "early_holocene",
  "neolithic",
  "middle_holocene",
  "chalcolithic",
  "bronze_age",
  "late_holocene",
  "iron_age",
  "roman",
  "antiquity",
  "late_antiquity",
  "medieval",
  "modern",
];
/// One colour per period, oldest (cold) to newest (warm); a Holocene division looks like the
/// Eurasian periods of the same time.
const PERIOD_COLOURS: Record<string, string> = {
  upper_paleolithic: "#6366f1",
  pleistocene: "#818cf8",
  mesolithic: "#0ea5e9",
  early_holocene: "#38bdf8",
  neolithic: "#14b8a6",
  middle_holocene: "#2dd4bf",
  chalcolithic: "#22c55e",
  bronze_age: "#eab308",
  late_holocene: "#ca8a04",
  iron_age: "#f97316",
  roman: "#ef4444",
  antiquity: "#f43f5e",
  late_antiquity: "#db2777",
  medieval: "#a855f7",
  modern: "#64748b",
};
/// Colours of the sources of a model, in their order (the European ones keep their colour).
const SOURCE_COLOURS = ["#0ea5e9", "#22c55e", "#f59e0b", "#a855f7", "#ef4444", "#14b8a6"];
const KNOWN_COLOURS: Record<string, string> = { whg: "#0ea5e9", anatolia_n: "#22c55e", steppe: "#f59e0b" };
/// The regions of the European model, for reports of the first version.
const EUROPE = ["iberia", "british_isles", "west_central_europe", "north_europe", "italy", "balkans", "east_europe"];

/// A model as the page shows it; `legacy` = the European model of a report of the first
/// version (supervised mixture, no fit test).
type ShownModel = AncientModel & { legacy?: boolean };

function sourceColour(m: { parts: AncientComponent[] }, key: string): string {
  return KNOWN_COLOURS[key] ?? SOURCE_COLOURS[Math.max(0, m.parts.findIndex((p) => p.key === key)) % SOURCE_COLOURS.length];
}

/// The models of a report; a report of the first version only has the European one.
function reportModels(a: AncientReport): ShownModel[] {
  if (a.models) return a.models;
  const c = a.components;
  if (!c) return [];
  return [
    {
      id: "europe",
      regions: EUROPE,
      paper: "Haak et al. 2015, Nature 522:207–211",
      doi: "10.1038/nature14317",
      parts: c.parts,
      sources: c.sources,
      right: [],
      snps: c.snps,
      snps_imputed: c.snps_imputed,
      blocks: c.blocks,
      chisq: null,
      dof: 0,
      p_value: null,
      reliability: c.reliability,
      reasons: c.reasons,
      legacy: true,
    },
  ];
}

/// The 4-source model of southern Europe and North Africa stands in for the European one where
/// that one does not fit (p < 0.05) and it does.
function europeFallback(models: ShownModel[], m: ShownModel | null | undefined): ShownModel | null | undefined {
  if (!m || m.id !== "europe" || m.p_value === null || m.p_value >= 0.05) return m;
  const alt = models.find((x) => x.id === "europe_north_africa" && x.parts.length > 0 && x.p_value !== null && x.p_value >= 0.05);
  return alt ?? m;
}

/// The model shown: the one chosen; otherwise the one of the region; for the whole world, the
/// one of your region from Ancestry if it has one, else the one that fits your DNA best among
/// those meant for you (a model that says it does not apply, such as the Americas for someone
/// with no Indigenous share, is never proposed).
function pickModel(models: ShownModel[], region: RegionChoice, chosen: string | null, yours: string | null): ShownModel | null {
  if (chosen) return models.find((m) => m.id === chosen) ?? null;
  if (region !== "world") return europeFallback(models, models.find((m) => m.regions.includes(region))) ?? null;
  const own = yours ? models.find((m) => m.regions.includes(yours) && m.parts.length > 0) : undefined;
  if (own) return europeFallback(models, own) ?? null;
  const fitted = models.filter((m) => m.parts.length > 0 && m.proposable !== false);
  return europeFallback(models, [...fitted].sort((a, b) => (b.p_value ?? -1) - (a.p_value ?? -1) || b.snps - a.snps)[0]) ?? null;
}

/// "Haak et al. 2015, Nature 522:207–211" → "Haak et al. 2015".
function shortPaper(p: string): string {
  return p.split(",")[0];
}

/// Years before 1950 as a calendar year: "1650 a. C." / "820 d. C.".
function calendar(bp: number, t: (k: string, o?: Record<string, unknown>) => string, lng: string): string {
  const year = 1950 - bp;
  const step = Math.abs(year) > 3000 ? 50 : 10;
  const rounded = Math.max(1, Math.round(Math.abs(year <= 0 ? 1 - year : year) / step) * step);
  return t(year <= 0 ? "ancient.bce" : "ancient.ce", { year: formatNumber(rounded, lng) });
}

function useCountryName() {
  const { i18n } = useTranslation();
  return React.useMemo(() => {
    let names: Intl.DisplayNames | null = null;
    try {
      names = new Intl.DisplayNames([i18n.language], { type: "region" });
    } catch {
      names = null;
    }
    return (code: string | null, fallback: string) => {
      if (!code || !names) return fallback;
      try {
        return names.of(code) ?? fallback;
      } catch {
        return fallback;
      }
    };
  }, [i18n.language]);
}

/// The genetic distance, the way the page shows it.
function dist(x: number, lng: string): string {
  return new Intl.NumberFormat(lng, { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(x);
}

/// A p-value as "p = 0,31", or "p < 0,0001" below that.
function pValue(p: number, lng: string): string {
  if (p < 1e-4) return `p < ${new Intl.NumberFormat(lng, { maximumFractionDigits: 4 }).format(0.0001)}`;
  return `p = ${new Intl.NumberFormat(lng, { maximumSignificantDigits: 2 }).format(p)}`;
}

function periodLabel(p: string, t: (k: string) => string) {
  return t(`ancient.period.${p}`);
}

function cap(s: string): string {
  return s.charAt(0).toLocaleUpperCase() + s.slice(1);
}

export default function AncientPage() {
  const { t } = useTranslation();
  const country = useCountryName();
  const { opened, setPage, bases, ancient, analyse: run, running, waitingAncestry, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.ancient;
  const printing = usePrinting();
  const imputing = running.ancient === "imputed" ? imputingAll : null;
  const err = analysisErrors.ancient;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const { region, auto, setRegion } = useReferenceRegion();
  const [query, setQuery] = React.useState("");
  const [period, setPeriod] = React.useState("all");
  const [onlyRegion, setOnlyRegion] = React.useState(false);
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [selected, setSelected] = React.useState<string | null>(null);
  const [level, setLevel] = React.useState<Reliability>("good");
  const [chosenModel, setChosenModel] = React.useState<string | null>(null);
  const [tab, setTab] = React.useState<"aadr" | "peoples">("aadr");

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const needed = bases.filter((b) => b.source.id === "aadr" || b.source.id === liftId);
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const panelReady = !!bases.find((b) => b.source.id === "imputation_panel")?.current;
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("ancient", mode);
  };

  const models = React.useMemo(() => (ancient ? reportModels(ancient) : []), [ancient]);
  const legacy = !!ancient && !ancient.models;
  const model = pickModel(models, region, chosenModel, auto?.region ?? null);
  const regionModel = region === "world" ? null : (models.find((m) => m.regions.includes(region)) ?? null);
  // A new region shows its own model again; and the level of the model shown is opened.
  React.useEffect(() => setChosenModel(null), [region]);
  const shownId = model?.id ?? null;
  React.useEffect(() => {
    if (model && model.parts.length > 0) setLevel(model.reliability);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [shownId, ancient]);
  const hasRegions = !legacy && region !== "world";
  const filterRegion = hasRegions && onlyRegion;

  const q = query.trim().toLowerCase();
  const describe = React.useCallback(
    (x: { group_id: string; period: string; cultures: string[]; country: string; country_code: string | null; locality: string; region?: string | null }) =>
      [
        x.group_id,
        x.locality,
        x.country,
        country(x.country_code, x.country),
        periodLabel(x.period, t),
        x.region ? t(`world_region.${x.region}`) : "",
        ...x.cultures.map((c) => cultureLabel(c, x.country_code, t)),
      ]
        .join(" ")
        .toLowerCase(),
    [country, t],
  );
  const keep = (x: AncientGroup | AncientPerson) =>
    (period === "all" || x.period === period) && (!followed || x.group_id === followed) && (!filterRegion || x.region === region) && (!q || describe(x).includes(q));
  const people = (ancient?.individuals ?? []).filter(keep);
  const groups = (ancient?.groups ?? []).filter(keep);
  const card = !q && period === "all" && !followed && model && model.parts.length > 0 ? model : null;
  const count = (r: Reliability) => (card?.reliability === r ? 1 : 0) + groups.filter((g) => g.reliability === r).length + people.filter((p) => p.reliability === r).length;
  // The nearest and the farthest listed, for the bars of the cards.
  const near = Math.min(...(ancient?.individuals ?? []).map((p) => p.distance), Infinity);
  const far = Math.max(...(ancient?.individuals ?? []).map((p) => p.distance), 0);
  const scale = { near: Number.isFinite(near) ? near : 0, far: Math.max(far, near + 1e-9) };

  const follow = (g: string) => {
    setFollowed(g);
    setSelected(null);
  };
  const groupName = (gid: string) => {
    const g = ancient?.groups.find((x) => x.group_id === gid);
    return g ? groupTitle(g, t, country) : gid;
  };
  const regionName = region === "world" ? t("world_region.world") : t(`world_region.${region}`);
  const peoplesFit = pickPeoples(ancient?.peoples, region, auto?.region ?? null);

  // Only the AADR gives results (the imputation panel is used only when asked for).
  const newBases: typeof bases = [];

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.ancient")}
        subtitle={t("ancient.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!ancient}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!ancient} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} waitingAncestry={!!waitingAncestry.ancient} />
      {busy && !imputing && <p className="no-print text-sm text-muted-foreground">{t("ancient.slow")}</p>}

      {ancient && (
        <>
          <ShortNote short={t("ancient.not_descent_short")} more={t("ancient.not_descent_why")} detail={t("ancient.not_descent")} />
          {legacy && <p className="no-print rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">{t("ancient.legacy_report")}</p>}
          <div className="no-print flex flex-wrap items-start justify-between gap-4">
            <RegionSelect region={region} auto={auto} onChange={setRegion} />
            <ModelSelect models={models} model={model} regionModel={regionModel} region={region} yours={auto?.region ?? null} chosen={chosenModel !== null} onChange={setChosenModel} />
          </div>
          <p className="print-only text-sm">
            {t("ancient.print_region", { region: regionName })} {model ? t("ancient.print_model", { model: `${t(`ancient.model.${model.id}`)} (${shortPaper(model.paper)})` }) : ""}
          </p>
          {region !== "world" && !regionModel && !legacy && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.no_model_region", { region: regionName })}</p>}
          <div className="no-print flex flex-wrap items-center justify-end gap-2">
            {hasRegions && (
              <select
                className="h-9 rounded-md border bg-background px-2 text-sm"
                value={onlyRegion ? "region" : "world"}
                aria-label={t("ancient.place_filter")}
                onChange={(e) => {
                  setOnlyRegion(e.target.value === "region");
                  setSelected(null);
                }}
              >
                <option value="world">{t("ancient.place_world")}</option>
                <option value="region">{t("ancient.place_region", { region: regionName })}</option>
              </select>
            )}
            <select
              className="h-9 rounded-md border bg-background px-2 text-sm"
              value={period}
              aria-label={t("ancient.period_filter")}
              onChange={(e) => {
                setPeriod(e.target.value);
                setSelected(null);
              }}
            >
              <option value="all">{t("ancient.all_periods")}</option>
              {PERIODS.map((p) => (
                <option key={p} value={p}>
                  {periodLabel(p, t)}
                </option>
              ))}
            </select>
            <SearchBox value={query} onChange={setQuery} placeholder={t("ancient.search")} />
          </div>
          <FollowBanner gene={followed} text={followed ? t("ancient.following", { group: groupName(followed) }) : undefined} onStop={() => setFollowed(null)} />

          <Tabs value={tab} onValueChange={(v) => setTab(v as "aadr" | "peoples")} className="no-print">
            <TabsList>
              <TabsTrigger value="aadr" tip={t("tip.tab.aadr_ancient")}>
                AADR <Count n={RELIABILITY.reduce((n, r) => n + count(r), 0)} />
              </TabsTrigger>
              <TabsTrigger value="peoples" tip={t("tip.tab.ancient_peoples")}>
                {t("ancient.peoples.tab")} <Count n={peoplesCount(peoplesFit)} />
              </TabsTrigger>
            </TabsList>
            <TabsContent value="peoples">
              <PeoplesTab a={ancient} fit={peoplesFit} region={region} />
            </TabsContent>
            <TabsContent value="aadr" className="space-y-3">
              <Tabs value={level} onValueChange={(v) => setLevel(v as Reliability)}>
                <TabsList>
                  {RELIABILITY.map((r) => (
                    <TabsTrigger key={r} value={r} tip={t(`tip.rel.ancient.${r}`)}>
                      {t(`reliability.${r}`)} <Count n={count(r)} />
                    </TabsTrigger>
                  ))}
                </TabsList>
                {RELIABILITY.map((r) => {
                  const ps = people.filter((p) => p.reliability === r);
                  const gs = groups.filter((g) => g.reliability === r);
                  const comp = card?.reliability === r ? card : null;
                  return (
                    <TabsContent key={r} value={r} className="space-y-3">
                      {count(r) === 0 && <Empty />}
                      {comp && <ModelCard m={comp} />}
                      {(ps.length > 0 || comp) && <AncientGlobe people={ps} groups={gs} model={comp} region={hasRegions ? region : null} selected={selected} onSelect={setSelected} />}
                      {ps.length > 1 && <Timeline people={ps} />}
                      {(ps.length > 0 || gs.length > 0) && <p className="text-xs text-muted-foreground">{t("ancient.method")}</p>}
                      {gs.length > 0 && (
                        <h3 className="pt-2 text-base font-semibold">
                          {t("ancient.groups_title")} <Count n={gs.length} />
                        </h3>
                      )}
                      <PagedList items={gs} render={(g) => <GroupCard key={g.group_id} g={g} region={hasRegions ? region : null} total={ancient.coverage.groups} onFollow={follow} />} />
                      {ps.length > 0 && (
                        <h3 className="pt-2 text-base font-semibold">
                          {t("ancient.people_title")} <Count n={ps.length} />
                        </h3>
                      )}
                      <PagedList
                        items={ps}
                        render={(p) => (
                          <PersonCard
                            key={p.genetic_id}
                            p={p}
                            region={hasRegions ? region : null}
                            scale={scale}
                            total={ancient.coverage.people}
                            onFollow={follow}
                            onShow={p.lat !== null ? () => setSelected(p.genetic_id) : undefined}
                          />
                        )}
                      />
                    </TabsContent>
                  );
                })}
              </Tabs>
            </TabsContent>
          </Tabs>
          {printing && <AncientPrint a={ancient} models={models} model={model} scale={scale} />}
          {printing && <PeoplesPrint a={ancient} fit={peoplesFit} />}

          <Fold title={t("ancient.coverage_title")}>
            <Coverage a={ancient} models={models} />
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {ancient.bases_used.map((u) => (
                <p key={u.id}>
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_ancient.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              <p className="text-muted-foreground">{t("ancient.models_papers")}</p>
              <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
                {models.map((m) => (
                  <li key={m.id}>
                    {t(`ancient.model.${m.id}`)}: {m.paper} (doi:{m.doi})
                  </li>
                ))}
                {ancient.peoples && <li>{t("ancient.peoples.papers")}</li>}
              </ul>
              {!panelReady && (
                <p className="no-print text-muted-foreground">
                  {t("health.optional_missing", { list: t("base_name.imputation_panel") })}{" "}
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

/// The model shown, and the others to choose from.
function ModelSelect({
  models,
  model,
  regionModel,
  region,
  yours,
  chosen,
  onChange,
}: {
  models: ShownModel[];
  model: ShownModel | null;
  regionModel: ShownModel | null;
  region: RegionChoice;
  yours: string | null;
  chosen: boolean;
  onChange: (id: string) => void;
}) {
  const { t } = useTranslation();
  const id = React.useId();
  if (models.length === 0) return null;
  // The 4-source model shown in place of the European one, which does not fit.
  const europeRegion = region !== "world" ? region : (yours ?? "");
  const fellBack = !!model && model.id === "europe_north_africa" && !chosen && !!models.find((m) => m.id === "europe")?.regions.includes(europeRegion);
  const note = !model
    ? null
    : fellBack
      ? t("ancient.model_fallback")
      : regionModel?.id === model.id
      ? t("ancient.model_of_region")
      : region === "world" && !chosen
        ? t(yours && model.regions.includes(yours) ? "ancient.model_of_yours" : "ancient.model_best_fit")
        : t("ancient.model_other_region");
  return (
    <div className="space-y-1">
      <div className="flex flex-wrap items-center gap-2">
        <label htmlFor={id} className="text-sm font-medium">
          {t("ancient.model_label")}
        </label>
        <select id={id} className="h-9 max-w-[22rem] rounded-md border bg-background px-2 text-sm" value={model?.id ?? ""} onChange={(e) => onChange(e.target.value)}>
          {!model && <option value="">{t("ancient.model_none")}</option>}
          {models.map((m) => (
            <option key={m.id} value={m.id}>
              {t(`ancient.model.${m.id}`)} · {shortPaper(m.paper)}
              {regionModel?.id === m.id ? ` · ${t("world_region.yours")}` : ""}
            </option>
          ))}
        </select>
      </div>
      {note && <p className="text-xs text-muted-foreground">{note}</p>}
    </div>
  );
}

/// Culture name; the Islamic period of the Iberian Peninsula is al-Andalus.
function cultureLabel(c: string, countryCode: string | null, t: (k: string) => string): string {
  return t(`ancient.culture.${c === "islamic" && (countryCode === "ES" || countryCode === "PT") ? "andalusi" : c}`);
}

function groupTitle(g: { period: string; cultures: string[]; country: string; country_code: string | null }, t: (k: string) => string, country: (c: string | null, f: string) => string): string {
  return [country(g.country_code, g.country), periodLabel(g.period, t), ...g.cultures.map((c) => cultureLabel(c, g.country_code, t))].filter(Boolean).join(" · ");
}

/// The people of a level on the globe, coloured by period (those outside the reference region
/// smaller and paler); the sources of the model shown with arcs towards your region (or the
/// group most like you).
function AncientGlobe({
  people,
  groups,
  model,
  region,
  selected,
  onSelect,
}: {
  people: AncientPerson[];
  groups: AncientGroup[];
  model: ShownModel | null;
  region: string | null;
  selected: string | null;
  onSelect: (id: string | null) => void;
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const points: GlobePoint[] = React.useMemo(
    () =>
      people
        .filter((p) => p.lat !== null && p.lon !== null)
        .map((p, i) => {
          const away = !!region && p.region !== region;
          const size = i < 10 ? 7 : i < 30 ? 5.5 : 4;
          return {
            id: p.genetic_id,
            lat: p.lat!,
            lon: p.lon!,
            label: [p.locality, country(p.country_code, p.country)].filter(Boolean).join(", "),
            detail: `${periodLabel(p.period, t)} · ${calendar(p.date_bp, t, lng)} · ${t("ancient.rank_short", { rank: formatNumber(p.rank, lng) })}`,
            color: away ? alpha(PERIOD_COLOURS[p.period] ?? "#64748b", 0.55) : (PERIOD_COLOURS[p.period] ?? "#64748b"),
            size: away ? Math.min(size, 4) : size,
          };
        }),
    [people, region, country, t, lng],
  );
  const centre = region ? worldRegion(region) : undefined;
  const arcs: GlobeArc[] = React.useMemo(() => {
    const target: [number, number] | null = centre
      ? [centre.lon, centre.lat]
      : ((g) => (g ? ([g.lon!, g.lat!] as [number, number]) : null))(groups.find((g) => g.lat !== null && g.lon !== null));
    if (!model || !target) return [];
    return model.sources
      .filter((s) => model.parts.some((p) => p.key === s.key && !p.dropped && p.share > 0))
      .map((s) => ({
        id: s.key,
        from: [s.lon, s.lat] as [number, number],
        to: target,
        color: sourceColour(model, s.key),
        label: cap(t(`ancient.component.${s.key}`)),
      }));
  }, [model, groups, centre, t]);
  const shown = PERIODS.filter((p) => people.some((x) => x.period === p));
  const first = points[0];
  const center: [number, number] = centre ? [centre.lon, centre.lat] : first ? [first.lon, first.lat] : [10, 40];
  return (
    <figure className="no-print space-y-2">
      <Globe points={points} arcs={arcs} selectedId={selected} onSelect={onSelect} height={440} center={center} />
      <figcaption className="flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {shown.map((p) => (
          <span key={p} className="inline-flex items-center gap-1">
            <span className="inline-block size-2.5 rounded-full" style={{ background: PERIOD_COLOURS[p] }} />
            {periodLabel(p, t)}
          </span>
        ))}
        {arcs.length > 0 && <span>{t(region ? "ancient.globe_arcs_region" : "ancient.globe_arcs")}</span>}
        {region && <span>{t("ancient.globe_region", { region: t(`world_region.${region}`) })}</span>}
        <span>{t("ancient.globe_help")}</span>
      </figcaption>
    </figure>
  );
}

/// Distance against date: when the people most like you lived.
function Timeline({ people }: { people: AncientPerson[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const build = React.useCallback(
    (c: ChartTheme) => {
      const byPeriod = PERIODS.filter((p) => people.some((x) => x.period === p));
      // A few very distant people would flatten the rest: the axis stops a little past most of them.
      const sorted = people.map((x) => x.distance).sort((a, b) => a - b);
      const cut = sorted[Math.floor(sorted.length * 0.9)] ?? 0;
      const top = cut * 1.25;
      return {
        grid: { left: 56, right: 16, top: 52, bottom: 28 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        legend: { top: 0, textStyle: { color: c.muted, fontSize: 10 }, itemWidth: 10, itemHeight: 10 },
        xAxis: {
          type: "value",
          scale: true,
          max: "dataMax",
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => calendar(1950 - v, t, lng) },
          splitLine: { lineStyle: { color: c.axis } },
        },
        yAxis: {
          type: "value",
          scale: true,
          inverse: true,
          max: top > 0 ? top : undefined,
          nameLocation: "start",
          name: t("ancient.distance_axis"),
          nameTextStyle: { color: c.muted, fontSize: 10 },
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => dist(v, lng) },
          splitLine: { lineStyle: { color: c.axis } },
        },
        series: byPeriod.map((p) => ({
          name: periodLabel(p, t),
          type: "line",
          lineStyle: { width: 0 },
          symbol: "circle",
          symbolSize: 7,
          itemStyle: { color: alpha(PERIOD_COLOURS[p], 0.85) },
          data: people.filter((x) => x.period === p && x.distance <= top).map((x) => ({ value: [1950 - x.date_bp, x.distance], person: x })),
          tooltip: {
            formatter: (d: { data: { person: AncientPerson } }) => {
              const x = d.data.person;
              return tooltipHtml([x.locality, country(x.country_code, x.country)].filter(Boolean).join(", "), [
                [t("ancient.date"), calendar(x.date_bp, t, lng)],
                [t("ancient.distance"), dist(x.distance, lng)],
                [t("ancient.rank"), formatNumber(x.rank, lng)],
              ]);
            },
          },
        })),
      };
    },
    [people, t, lng, country],
  );
  return (
    <figure className="space-y-1">
      <figcaption className="text-xs font-medium">{t("ancient.timeline_title")}</figcaption>
      <EChart build={build} height={240} label={t("ancient.timeline_title")} />
    </figure>
  );
}

function Reasons({ reasons }: { reasons: string[] }) {
  const { t } = useTranslation();
  if (reasons.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {reasons.map((r) => (
        <li key={r}>{t(`ancient.reason.${r}`)}</li>
      ))}
    </ul>
  );
}

/// The headline of a model: "Your DNA is explained as 6 % of …, 57 % of … and 37 % of …".
function modelHeadline(m: ShownModel, t: (k: string, o?: Record<string, unknown>) => string, lng: string): string {
  const pct = (x: number) => formatPercent(Math.max(0, x), lng, 0);
  const items = m.parts.filter((p) => !p.dropped).map((p) => t("ancient.share_of", { pct: pct(p.share), name: t(`ancient.component.${p.key}`) }));
  let list = items.join(", ");
  try {
    list = new Intl.ListFormat(lng, { type: "conjunction" }).format(items);
  } catch {
    // Older engines: the plain list.
  }
  return t("ancient.model_headline", { list });
}

/// The fit of a model in words.
function fitText(m: ShownModel, t: (k: string, o?: Record<string, unknown>) => string, lng: string): string | null {
  if (m.p_value === null) return null;
  const key = m.p_value >= 0.05 ? "fit_good" : m.p_value >= 0.01 ? "fit_barely" : "fit_bad";
  return t(`ancient.${key}`, { p: pValue(m.p_value, lng) });
}

function ModelCard({ m, compact = false }: { m: ShownModel; compact?: boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const pct = (x: number) => formatPercent(x, lng, 0);
  const deduced = m.snps_imputed * 2 > m.snps;
  const fitted = m.parts.length > 0;
  const shown = m.parts.filter((p) => !p.dropped);
  const build = React.useCallback(
    (th: ChartTheme) => ({
      grid: { left: 8, right: 8, top: 8, bottom: 8 },
      tooltip: th.print ? undefined : { trigger: "item", confine: true, ...th.tooltip },
      xAxis: { type: "value", max: Math.max(1, shown.reduce((s, p) => s + Math.max(0, p.share), 0)), show: false },
      yAxis: { type: "category", data: [""], show: false },
      series: shown.map((p) => ({
        name: cap(t(`ancient.component.${p.key}`)),
        type: "bar",
        stack: "all",
        barWidth: 34,
        itemStyle: { color: sourceColour(m, p.key) },
        label: { show: p.share >= 0.06, color: "#111", fontSize: 12, fontWeight: 600, formatter: () => pct(p.share) },
        data: [Math.max(0, p.share)],
        tooltip: {
          formatter: () => tooltipHtml(cap(t(`ancient.component.${p.key}`)), [[t("ancient.share"), `${pct(p.share)}${p.se !== null && p.se > 0 ? ` ± ${formatPercent(p.se, lng, 1)}` : ""}`]]),
        },
      })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [m, t, lng],
  );
  const doi = `https://doi.org/${m.doi}`;
  return (
    <ResultCard
      title={t(`ancient.model_title.${m.id}`)}
      badges={
        <>
          {fitted && <ReliabilityBadge r={m.reliability} />}
          {fitted && m.proposable === false && <Badge variant="outline">{t("ancient.not_for_you")}</Badge>}
          <Badge variant="secondary">{t(`ancient.model.${m.id}`)}</Badge>
          <Badge variant="outline" tip={t("tip.ancient_approximate")}>
            {t("ancient.approximate")}
          </Badge>
          {deduced && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      subtitle={t("ancient.model_sub", { paper: m.paper, snps: formatNumber(m.snps, lng) })}
      headline={fitted ? modelHeadline(m, t, lng) : t("ancient.model_unfitted")}
      rows={[]}
      details={
        <>
          {fitted && <EChart build={build} height={56} label={t(`ancient.model_title.${m.id}`)} className="max-w-3xl" />}
          {fitted && fitText(m, t, lng) && <p className="text-sm">{fitText(m, t, lng)}</p>}
          <ul className="space-y-1 text-xs">
            {m.parts.map((p) => {
              const s = m.sources.find((x) => x.key === p.key);
              return (
                <li key={p.key} className="flex items-start gap-2">
                  <span className="mt-1 inline-block size-2.5 shrink-0 rounded-sm" style={{ background: p.dropped ? "transparent" : sourceColour(m, p.key), border: p.dropped ? "1px solid currentColor" : undefined }} />
                  <span>
                    <span className="font-medium">
                      {cap(t(`ancient.component.${p.key}`))}: {p.dropped ? t("ancient.dropped") : pct(p.share)}
                      {!p.dropped && p.se !== null && p.se > 0 && ` ± ${formatPercent(p.se, lng, 1)}`}
                    </span>
                    {m.doubtful?.includes(p.key) && !p.dropped && <ReliabilityBadge r="fair" />}
                    {!compact && (
                      <>
                        {" — "}
                        {t(`ancient.component_desc.${p.key}`)}
                        {s && <span className="text-muted-foreground"> {t("ancient.component_people", { count: s.people, groups: s.groups.join(", ") })}</span>}
                      </>
                    )}
                  </span>
                </li>
              );
            })}
            {!fitted &&
              m.sources.map((s) => (
                <li key={s.key} className="flex items-start gap-2">
                  <span className="mt-1 inline-block size-2.5 shrink-0 rounded-sm border" />
                  <span>
                    <span className="font-medium">{cap(t(`ancient.component.${s.key}`))}</span>
                    {s.people > 0 && <span className="text-muted-foreground"> {t("ancient.component_people", { count: s.people, groups: s.groups.join(", ") })}</span>}
                  </span>
                </li>
              ))}
          </ul>
          {!compact && (
            <>
              {!m.legacy && <ShortNote plain short={t("ancient.model_note_short")} more={t("note.how")} detail={t(`ancient.model_note.${m.id}`)} />}
              <p className="text-xs text-muted-foreground">
                {m.legacy
                  ? t("ancient.components_method", { blocks: m.blocks })
                  : t("ancient.qpadm_method", { blocks: formatNumber(m.blocks, lng), count: m.right.length, right: m.right.join("; ") })}
              </p>
              <p className="text-xs text-muted-foreground">{t(m.legacy ? "ancient.components_limits" : "ancient.qpadm_limits")}</p>
              <Reasons reasons={m.reasons} />
              <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(doi)}>
                <ExternalLink /> {t("ancient.open_model_paper")}
              </Button>
              <p className="print-only text-xs">{doi}</p>
            </>
          )}
        </>
      }
    />
  );
}

/// Bar: full for the nearest person listed, empty for the farthest.
function NearnessBar({ value, scale }: { value: number; scale: { near: number; far: number } }) {
  const w = Math.max(0.03, Math.min(1, 1 - (value - scale.near) / (scale.far - scale.near)));
  return (
    <span className="inline-block h-1.5 w-24 overflow-hidden rounded bg-muted align-middle">
      <span className="block h-full rounded bg-primary" style={{ width: `${w * 100}%` }} />
    </span>
  );
}

function Field({ label, tip, children }: { label: string; tip?: string; children: React.ReactNode }) {
  return (
    <div>
      <dt className="text-muted-foreground">
        <Tip text={tip}>{label}</Tip>
      </dt>
      <dd>{children}</dd>
    </div>
  );
}

/// The world region of a place as a tag; the reference region stands out.
function RegionBadge({ id, reference }: { id: string | null | undefined; reference: string | null }) {
  const { t } = useTranslation();
  if (!id) return null;
  return <Badge variant={id === reference ? "default" : "outline"}>{t(`world_region.${id}`)}</Badge>;
}

function GroupCard({ g, region, total, onFollow }: { g: AncientGroup; region: string | null; total: number; onFollow?: (g: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const dates = g.date_from === g.date_to ? calendar(g.date_bp, t, lng) : `${calendar(g.date_from, t, lng)} – ${calendar(g.date_to, t, lng)}`;
  return (
    <ResultCard
      title={groupTitle(g, t, country)}
      badges={
        <>
          <ReliabilityBadge r={g.reliability} />
          <Badge variant="secondary">{periodLabel(g.period, t)}</Badge>
          <RegionBadge id={g.region} reference={region} />
          {g.outlier && (
            <Badge variant="outline" tip={t("ancient.reason.outlier")}>
              {t("ancient.outlier")}
            </Badge>
          )}
        </>
      }
      subtitle={[g.locality, dates].filter(Boolean).join(" · ")}
      headline={t("ancient.group_headline", { rank: formatNumber(g.rank, lng), total: formatNumber(total, lng), count: g.people })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("ancient.distance")}>{dist(g.distance, lng)}</Field>
            <Field label={t("ancient.people")}>{formatNumber(g.people, lng)}</Field>
            <Field label={t("ancient.snps")}>{formatNumber(g.snps, lng)}</Field>
            <Field label={t("ancient.aadr_label")}>
              <span className="break-all font-mono">{g.group_id}</span>
            </Field>
          </dl>
          <Reasons reasons={g.reasons} />
          {onFollow && (
            <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => onFollow(g.group_id)}>
              <Crosshair /> {t("ancient.follow_group")}
            </Button>
          )}
        </>
      }
    />
  );
}

function PersonCard({
  p,
  region,
  scale,
  total,
  onFollow,
  onShow,
}: {
  p: AncientPerson;
  region: string | null;
  scale: { near: number; far: number };
  total: number;
  onFollow?: (g: string) => void;
  onShow?: () => void;
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const place = [p.locality, country(p.country_code, p.country)].filter(Boolean).join(", ");
  const sex = p.sex === "M" ? t("ancient.sex_m") : p.sex === "F" ? t("ancient.sex_f") : null;
  const doi = p.doi && /^10\.|doi\.org/.test(p.doi) ? (p.doi.startsWith("http") ? p.doi : `https://doi.org/${p.doi}`) : null;
  return (
    <ResultCard
      title={place || p.genetic_id}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary">{periodLabel(p.period, t)}</Badge>
          <RegionBadge id={p.region} reference={region} />
          {p.cultures.map((c) => (
            <Badge key={c} variant="outline">
              {cultureLabel(c, p.country_code, t)}
            </Badge>
          ))}
          {p.outlier && (
            <Badge variant="outline" tip={t("ancient.reason.outlier")}>
              {t("ancient.outlier")}
            </Badge>
          )}
        </>
      }
      subtitle={`${calendar(p.date_bp, t, lng)}${p.date_text ? ` (${p.date_text})` : ""}`}
      headline={t("ancient.person_headline", { rank: formatNumber(p.rank, lng), total: formatNumber(total, lng) })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("ancient.distance")}>
              <span className="mr-2">{dist(p.distance, lng)}</span>
              <NearnessBar value={p.distance} scale={scale} />
            </Field>
            <Field label={t("ancient.snps")}>{formatNumber(p.snps, lng)}</Field>
            <Field label={t("ancient.quality")} tip={t("tip.aadr_quality")}>
              {p.assessment || "—"}
            </Field>
            <Field label={t("ancient.aadr_label")}>
              <span className="break-all font-mono">{p.group_id}</span>
            </Field>
            {sex && <Field label={t("ancient.sex")}>{sex}</Field>}
            {p.y_haplogroup && <Field label={t("ancient.y")}>{p.y_haplogroup}</Field>}
            {p.mt_haplogroup && <Field label={t("ancient.mt")}>{p.mt_haplogroup}</Field>}
            <Field label={t("ancient.sample")}>
              <span className="break-all font-mono">{p.genetic_id}</span>
            </Field>
          </dl>
          {p.publication && <p className="text-xs text-muted-foreground">{t("ancient.published", { pub: p.publication })}</p>}
          <Reasons reasons={p.reasons} />
          <div className="no-print flex flex-wrap gap-x-3">
            {onShow && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={onShow}>
                <MapPin /> {t("ancient.show_on_globe")}
              </Button>
            )}
            {onFollow && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={() => onFollow(p.group_id)}>
                <Crosshair /> {t("ancient.follow_group")}
              </Button>
            )}
            {doi && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(doi)}>
                <ExternalLink /> {t("ancient.open_paper")}
              </Button>
            )}
          </div>
        </>
      }
    />
  );
}

/// What the file can and cannot say.
function Coverage({ a, models }: { a: AncientReport; models: ShownModel[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const c = a.coverage;
  const n = (x: number) => formatNumber(x, lng);
  const unfitted = models.filter((m) => m.parts.length === 0);
  return (
    <>
      <CardHeader>
        <CardDescription>{t("ancient.coverage", { used: n(c.snps_used), total: n(c.aadr_snps), pct: formatPercent(c.snps_used / Math.max(1, c.aadr_snps), lng, 1) })}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        <ul className="list-disc space-y-0.5 pl-5">
          <li>{t("ancient.coverage_compared", { count: c.snps_compared, n: n(c.snps_compared) })}</li>
          <li>{t("ancient.coverage_people", { people: n(c.people), groups: n(c.groups) })}</li>
          {c.people_too_few > 0 && <li>{t("ancient.coverage_too_few", { n: n(c.people_too_few) })}</li>}
          <li>{t("ancient.coverage_present", { n: n(c.present_day_skipped) })}</li>
          {c.ambiguous > 0 && <li>{t("ancient.coverage_ambiguous", { n: n(c.ambiguous) })}</li>}
          {c.mismatched > 0 && <li>{t("ancient.coverage_mismatched", { n: n(c.mismatched) })}</li>}
          {unfitted.map((m) => (
            <li key={m.id}>{t(m.reasons.includes("missing_sources") ? "ancient.coverage_model_missing" : "ancient.coverage_model_unfitted", { model: t(`ancient.model.${m.id}`) })}</li>
          ))}
          <PeoplesCoverage p={a.peoples} />
        </ul>
        <p className="font-medium">{t("ancient.coverage_absence")}</p>
        <p>{t("ancient.coverage_sampling")}</p>
        <p>{t("ancient.coverage_models")}</p>
        {a.chip && <p className="text-muted-foreground">{t("ancient.coverage_chip")}</p>}
        {a.lifted && <p className="text-muted-foreground">{t("ancient.coverage_lifted", { placed: n(c.placed) })}</p>}
        {a.imputed_positions > 0 && <p className="text-muted-foreground">{t("ancient.coverage_imputed", { n: n(c.snps_imputed) })}</p>}
      </CardContent>
    </>
  );
}

/// The whole analysis, level by level, for printing or saving as PDF: the model shown in its
/// level, every other model in short, then the groups and people of the whole world (the
/// closest ones of each level as cards, the rest in short rows).
function AncientPrint({ a, models, model, scale }: { a: AncientReport; models: ShownModel[]; model: ShownModel | null; scale: { near: number; far: number } }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const sub = (title: string, count: number, children: React.ReactNode) => (
    <div className="space-y-2">
      <h3 className="text-base font-semibold">
        {title} ({count})
      </h3>
      {count === 0 ? <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p> : children}
    </div>
  );
  const shown = model && model.parts.length > 0 ? model : null;
  const others = models.filter((m) => m.id !== shown?.id);
  return (
    <div className="print-only space-y-4">
      <section className="space-y-3 pt-4">
        <h2 className="border-b pb-1 text-xl font-semibold">AADR</h2>
        <p className="text-sm">{t("base_tab.aadr")}</p>
        {RELIABILITY.map((r) => {
          const gs = a.groups.filter((g) => g.reliability === r);
          const ps = a.individuals.filter((p) => p.reliability === r);
          const comp = shown?.reliability === r ? shown : null;
          return (
            <React.Fragment key={r}>
              {sub(
                t(`reliability.${r}`),
                gs.length + ps.length + (comp ? 1 : 0),
                <>
                  {comp && <ModelCard m={comp} />}
                  {ps.length > 1 && <Timeline people={ps} />}
                  {gs.length > 0 && <h4 className="font-semibold">{t("ancient.groups_title")}</h4>}
                  {gs.slice(0, PRINT_CARDS).map((g) => (
                    <GroupCard key={g.group_id} g={g} region={null} total={a.coverage.groups} />
                  ))}
                  <PrintRows
                    title={t("ancient.print_rest_groups", { count: gs.length - PRINT_CARDS })}
                    headers={[t("ancient.col_rank"), t("ancient.col_group"), t("ancient.col_dates"), t("ancient.distance"), t("ancient.people"), t("ancient.aadr_label")]}
                    rows={gs.slice(PRINT_CARDS).map((g) => [
                      formatNumber(g.rank, lng),
                      groupTitle(g, t, country),
                      g.date_from === g.date_to ? calendar(g.date_bp, t, lng) : `${calendar(g.date_from, t, lng)} – ${calendar(g.date_to, t, lng)}`,
                      dist(g.distance, lng),
                      formatNumber(g.people, lng),
                      <span className="break-all font-mono">{g.group_id}</span>,
                    ])}
                  />
                  {ps.length > 0 && <h4 className="font-semibold">{t("ancient.people_title")}</h4>}
                  {ps.slice(0, PRINT_CARDS).map((p) => (
                    <PersonCard key={p.genetic_id} p={p} region={null} scale={scale} total={a.coverage.people} />
                  ))}
                  <PrintRows
                    title={t("ancient.print_rest_people", { count: ps.length - PRINT_CARDS })}
                    headers={[t("ancient.col_rank"), t("ancient.col_place"), t("ancient.col_dates"), t("ancient.distance"), t("ancient.snps"), t("ancient.sample"), t("ancient.aadr_label")]}
                    rows={ps.slice(PRINT_CARDS).map((p) => [
                      formatNumber(p.rank, lng),
                      [p.locality, country(p.country_code, p.country)].filter(Boolean).join(", ") || "—",
                      calendar(p.date_bp, t, lng),
                      dist(p.distance, lng),
                      formatNumber(p.snps, lng),
                      <span className="break-all font-mono">{p.genetic_id}</span>,
                      <span className="break-all font-mono">{p.group_id}</span>,
                    ])}
                  />
                </>,
              )}
            </React.Fragment>
          );
        })}
        {others.length > 0 && (
          <div className="space-y-2">
            <h3 className="text-base font-semibold">{t("ancient.other_models")}</h3>
            {others.map((m) => (
              <ModelCard key={m.id} m={m} compact />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

// Shared with the AADR tab of Haplogroups (same dates, countries, cultures and colours).
export { calendar, useCountryName, cultureLabel, PERIOD_COLOURS };
