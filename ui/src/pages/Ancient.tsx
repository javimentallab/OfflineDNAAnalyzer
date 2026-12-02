// Ancient populations (AADR): the published models of each part of the world (your genome as
// a mixture of ancient populations, fitted with qpAdm) and the ancient groups and people of
// the whole world most like you, on a globe with their date and place. The page follows the
// common skeleton: one tab per database (here only the AADR gives results), inside it
// Fiable / Con dudas / Poco fiable; the AADR quality, the period and the region are tags.
// The reference region is always the whole world. The model shown is chosen with a selector
// under the globe (see AncientWorld.tsx): the world model of the program, the default, or one of
// the published ones, each with its explanation as a tip; all of them come in the same report.
// The first tab, «Pueblos de la historia», shows your DNA as a mixture of the peoples of the
// Iron Age to the Middle Ages, of the whole world or of one part of it (see AncientPeoples.tsx).
// Reports saved by older versions must keep working: the first version had only the
// European model (`components`) and no region per person; new fields are optional.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Crosshair, ExternalLink, MapPin } from "lucide-react";
import type { AncientComponent, AncientGroup, AncientModel, AncientPerson, AncientReport, AncientWorldModel, Reliability } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import { aadrDate, aadrHaplogroup, aadrNoY, aadrPlace, aadrPublication, aadrQuality, aadrSex } from "@/lib/aadrText";
import { hasPlaceNames, usePlaceNames } from "@/i18n/places";
import { capitaliseLocale, formatList, formatNumber, formatPercent, formatPValue } from "@/lib/utils";
import { useApp, type Mode } from "@/state";
import { Badge, Button, CardContent, CardDescription, CardHeader, InfoTip, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import type { TipOption } from "@/components/TipSelect";
import { ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Fold, FollowBanner, PagedList, SearchBox, SectionHeader, SectionIntro, keepScroll, usePrinting, useLevelTab, useSectionRun, BaseUsedLine, OptionalMissing } from "@/components/Section";
import { PRINT_CARDS, PrintRows, printSub } from "@/components/PrintRows";
import { family } from "@/lib/tips";
import { EChart, alpha, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArc, type GlobePoint } from "@/components/Globe";
import { useReferenceRegion } from "@/components/RegionSelect";
import { worldRegion } from "@/lib/worldRegions";
import { Paragraphs, ShortNote } from "@/components/ShortNote";
import { PeoplesCoverage, PeoplesPrint, PeoplesTab, chosenPeoples, peoplesCount, shownPeoples } from "@/pages/AncientPeoples";
import { ChoiceRow, ChoiceSelect, ChoiceTitle, WORLD, WorldExtras, choiceOption, choiceTip, fitReasons, sourcePapers } from "@/pages/AncientWorld";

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

/// Whether a model is the world model of the program (the report of an older version has none).
function isWorld(m: ShownModel): m is AncientWorldModel {
  return m.id === WORLD && "pool" in m;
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

type Located = { locality: string; country: string; country_code: string | null };

/// Where a person or a group lies, in the interface language: the site (`site`), what the AADR
/// writes in brackets (`area`, in the card) and «site, country» (`label`). The names of the
/// places come translated when the program has them in the language (ui/src/i18n/places.ts).
function usePlace() {
  const country = useCountryName();
  const names = usePlaceNames();
  return React.useCallback(
    (x: Located) => {
      const { site, area } = aadrPlace(x.locality, x.country, names);
      const c = country(x.country_code, x.country);
      // «Unknown, Finland» in Finland: the country once.
      const repeated = [c, x.country].some((n) => n.toLowerCase() === site.toLowerCase());
      return { site, area, label: [repeated ? "" : site, c].filter(Boolean).join(", ") };
    },
    [country, names],
  );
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
function periodLabel(p: string, t: (k: string) => string) {
  return t(`ancient.period.${p}`);
}

export default function AncientPage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const place = usePlace();
  const { opened, bases, ancient, analyse: run, waitingAncestry } = useApp();
  const { busy, imputing, error, panelReady } = useSectionRun("ancient");
  const printing = usePrinting();
  // The reference region here is always the whole world; your region from Ancestry only marks
  // its option in the lists of models and of parts of the world.
  const { auto } = useReferenceRegion();
  const [query, setQuery] = React.useState("");
  const [period, setPeriod] = React.useState("all");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [selected, setSelected] = React.useState<string | null>(null);
  const [tab, setTab] = React.useState<"aadr" | "peoples">("peoples");
  // What is shown: the whole world (the program's own models) until the user chooses another.
  const [modelId, setModelId] = React.useState<string>(WORLD);
  const [zone, setZone] = React.useState<string>(WORLD);

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const needed = bases.filter((b) => b.source.id === "aadr" || b.source.id === liftId);
  const ready = needed.length > 0 && needed.every((b) => b.current);
  const analyse = (mode: Mode) => {
    if (!opened || !ready || busy) return;
    run("ancient", mode);
  };

  const models = React.useMemo(() => (ancient ? reportModels(ancient) : []), [ancient]);
  const legacy = !!ancient && !ancient.models;
  const model: ShownModel | null = modelId === WORLD ? (ancient?.world ?? null) : (models.find((m) => m.id === modelId) ?? null);
  const options = React.useMemo(
    () => [
      choiceOption(t, lng, { kind: "model", value: WORLD, name: t("ancient.model.world"), paper: "", regions: [], auto, late: ancient?.world?.stage === 2 }),
      ...models.map((m) => choiceOption(t, lng, { kind: "model", value: m.id, name: `${t(`ancient.model.${m.id}`)} · ${shortPaper(m.paper)}`, paper: m.paper, regions: m.regions, auto })),
    ],
    [models, auto, t, lng, ancient?.world?.stage],
  );
  const q = query.trim().toLowerCase();
  const describe = React.useCallback(
    (x: { group_id: string; period: string; cultures: string[]; country: string; country_code: string | null; locality: string; region?: string | null }) =>
      [
        x.group_id,
        x.locality,
        place(x).label,
        place(x).area,
        x.country,
        country(x.country_code, x.country),
        periodLabel(x.period, t),
        x.region ? t(`world_region.${x.region}`) : "",
        ...x.cultures.map((c) => cultureLabel(c, x.country_code, t)),
      ]
        .join(" ")
        .toLowerCase(),
    [country, place, t],
  );
  const keep = (x: AncientGroup | AncientPerson) =>
    (period === "all" || x.period === period) && (!followed || x.group_id === followed) && (!q || describe(x).includes(q));
  const people = (ancient?.individuals ?? []).filter(keep);
  const groups = (ancient?.groups ?? []).filter(keep);
  const card = !q && period === "all" && !followed && model && model.parts.length > 0 ? model : null;
  const count = (r: Reliability) => (card?.reliability === r ? 1 : 0) + groups.filter((g) => g.reliability === r).length + people.filter((p) => p.reliability === r).length;
  // AADR by level: the first one with results, or the one of the model shown.
  const [level, setLevel] = useLevelTab(RELIABILITY_LEVELS, count, card?.reliability);
  // The level of the model shown is opened (also when another model is chosen), if its card is
  // there. During the render, not in an effect after it, which would first draw the level left
  // open without its card (the scroll is kept by `keepScroll` in the selectors).
  const shownId = model?.id ?? null;
  const [seenModel, setSeenModel] = React.useState<{ id: string | null; report: AncientReport | null }>({ id: null, report: null });
  if (seenModel.id !== shownId || seenModel.report !== (ancient ?? null)) {
    setSeenModel({ id: shownId, report: ancient ?? null });
    if (model && model.parts.length > 0 && count(model.reliability) > 0 && level !== model.reliability) setLevel(model.reliability);
  }
  // The period: in Pueblos de la historia only those with peoples (and the one chosen).
  const periodOptions: TipOption[] = [
    { value: "all", label: t("ancient.all_periods"), tip: t("ancient.period_tip.all") },
    ...PERIODS.filter((p) => tab === "aadr" || p === period || !ancient?.peoples?.by_period || ancient.peoples.by_period.some((e) => e.period === p)).map((p) => ({
      value: p,
      label: periodLabel(p, t),
      tip: t(`ancient.period_tip.${p}`),
    })),
  ];
  const periodPicker = (
    <ChoiceSelect
      label={t("ancient.period_filter")}
      value={period}
      options={periodOptions}
      onChange={(v) => {
        keepScroll();
        setPeriod(v);
        setSelected(null);
      }}
    />
  );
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
  // The tab follows the period chosen; the printout has the mixture of every period at once
  // and a line per period.
  const peoplesFit = shownPeoples(ancient?.peoples, period, zone);
  const peoplesAll = chosenPeoples(ancient?.peoples, zone);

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
          <ShortNote short={t("ancient.note_short")} more={t("ancient.not_descent_why")} detail={<Paragraphs text={t("ancient.note")} />} />
          {legacy && <p className="no-print rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">{t("ancient.legacy_report")}</p>}
          <p className="print-only text-sm">
            {t("ancient.print_region", { region: t("world_region.world") })} {model ? t("ancient.print_model", { model: `${t(`ancient.model.${model.id}`)} (${shortPaper(model.paper)})` }) : ""}
          </p>
          {tab === "aadr" && <SearchBox value={query} onChange={setQuery} placeholder={t("ancient.search")} />}
          <FollowBanner gene={followed} text={followed ? t("ancient.following", { group: groupName(followed) }) : undefined} onStop={() => setFollowed(null)} />

          <Tabs value={tab} onValueChange={(v) => setTab(v as "aadr" | "peoples")} className="no-print">
            <TabsList>
              <TabsTrigger value="peoples" tip={t("tip.tab.ancient_peoples")}>
                {t("ancient.peoples.tab")} <Count n={peoplesCount(peoplesFit)} />
              </TabsTrigger>
              <TabsTrigger value="aadr" tip={t("tip.tab.aadr_ancient")}>
                AADR <Count n={RELIABILITY_LEVELS.reduce((n, r) => n + count(r), 0)} />
              </TabsTrigger>
            </TabsList>
            <TabsContent value="peoples">
              <PeoplesTab
                a={ancient}
                period={period}
                periodPicker={periodPicker}
                zone={zone}
                onZone={(z) => {
                  keepScroll();
                  setZone(z);
                }}
                yours={auto}
              />
            </TabsContent>
            <TabsContent value="aadr" className="space-y-3">
              <Tabs value={level} onValueChange={setLevel}>
                <TabsList>
                  {RELIABILITY_LEVELS.map((r) => (
                    <TabsTrigger key={r} value={r} tip={t(`tip.rel.ancient.${r}`)}>
                      {t(`reliability.${r}`)} <Count n={count(r)} />
                    </TabsTrigger>
                  ))}
                </TabsList>
                {RELIABILITY_LEVELS.map((r) => {
                  const ps = people.filter((p) => p.reliability === r);
                  const gs = groups.filter((g) => g.reliability === r);
                  const comp = card?.reliability === r ? card : null;
                  return (
                    <TabsContent key={r} value={r} className="space-y-3">
                      <ChoiceRow>
                        <ChoiceSelect
                          label={t("ancient.model_label")}
                          value={modelId}
                          options={options}
                          onChange={(v) => {
                            keepScroll();
                            setModelId(v);
                          }}
                        />
                        {periodPicker}
                      </ChoiceRow>
                      {(ps.length > 0 || comp) && <AncientGlobe people={ps} groups={gs} model={comp} region={null} selected={selected} onSelect={setSelected} />}
                      {comp && <ModelCard m={comp} />}
                      {modelId === WORLD && !ancient.world && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.world_old_report")}</p>}
                      {model && model.parts.length === 0 && (
                        <div className="space-y-1">
                          <p className="text-sm text-muted-foreground">{t("ancient.model_unfitted")}</p>
                          <Reasons reasons={model.reasons} />
                        </div>
                      )}
                      {count(r) === 0 && <Empty />}
                      {ps.length > 1 && <Timeline people={ps} />}
                      {gs.length > 0 && (
                        <h3 className="pt-2 text-base font-semibold">
                          {t("ancient.groups_title")} <Count n={gs.length} />
                        </h3>
                      )}
                      <PagedList items={gs} render={(g) => <GroupCard key={g.group_id} g={g} region={null} total={ancient.coverage.groups} onFollow={follow} />} />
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
                            region={null}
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
          {printing && <PeoplesPrint a={ancient} fit={peoplesAll} zone={zone} />}

          <Fold title={t("ancient.coverage_title")}>
            <Coverage a={ancient} models={models} />
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {ancient.bases_used.map((u) => (
                <BaseUsedLine key={u.id} id={u.id} version={u.version} role={t(`base_role_ancient.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })} />
              ))}
              {hasPlaceNames(lng) && <p className="text-muted-foreground">{t("ancient.places_translated")}</p>}
              <p className="text-muted-foreground">{t("ancient.models_papers")}</p>
              <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
                {ancient.world && <li>{t("ancient.world_papers", { paper: ancient.world.paper, doi: ancient.world.doi })}</li>}
                {models.map((m) => (
                  <li key={m.id}>
                    {t(`ancient.model.${m.id}`)}: {m.paper} (doi:{m.doi})
                  </li>
                ))}
                {ancient.peoples && <li>{t("ancient.peoples.papers")}</li>}
              </ul>
              <OptionalMissing ids={panelReady ? [] : ["imputation_panel"]} />
            </CardContent>
          </Fold>
        </>
      )}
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
  const place = usePlace();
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
            label: place(p).label,
            detail: `${periodLabel(p.period, t)} · ${calendar(p.date_bp, t, lng)} · ${t("ancient.rank_short", { rank: formatNumber(p.rank, lng) })}`,
            color: away ? alpha(PERIOD_COLOURS[p.period] ?? "#64748b", 0.55) : (PERIOD_COLOURS[p.period] ?? "#64748b"),
            size: away ? Math.min(size, 4) : size,
          };
        }),
    [people, region, place, t, lng],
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
        label: capitaliseLocale(t(`ancient.component.${s.key}`)),
      }));
  }, [model, groups, centre, t]);
  const shown = PERIODS.filter((p) => people.some((x) => x.period === p));
  const first = points[0];
  const center: [number, number] = centre ? [centre.lon, centre.lat] : first ? [first.lon, first.lat] : [10, 40];
  return (
    <figure className="no-print space-y-2">
      <Globe points={points} arcs={arcs} selectedId={selected} onSelect={onSelect} height={440} center={center} />
      <figcaption className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {shown.map((p) => (
          <span key={p} className="inline-flex items-center gap-1">
            <span className="inline-block size-2.5 rounded-full" style={{ background: PERIOD_COLOURS[p] }} />
            {periodLabel(p, t)}
          </span>
        ))}
        {/* What the sizes and the arrows mean, on hover (the globe is not printed). */}
        <InfoTip
          text={[
            arcs.length > 0 ? t(region ? "ancient.globe_arcs_region" : "ancient.globe_arcs") : null,
            region ? t("ancient.globe_region", { region: t(`world_region.${region}`) }) : null,
            t("ancient.globe_help"),
          ]
            .filter(Boolean)
            .join(" ")}
        />
      </figcaption>
    </figure>
  );
}

/// Distance against date: when the people most like you lived.
function Timeline({ people }: { people: AncientPerson[] }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const place = usePlace();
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
              return tooltipHtml(place(x).label, [
                [t("ancient.date"), calendar(x.date_bp, t, lng)],
                [t("ancient.distance"), dist(x.distance, lng)],
                [t("ancient.rank"), formatNumber(x.rank, lng)],
              ]);
            },
          },
        })),
      };
    },
    [people, t, lng, place],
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
      {fitReasons(reasons).map((r) => (
        <li key={r}>{t(`ancient.reason.${r}`)}</li>
      ))}
    </ul>
  );
}

/// The headline of a model: "Your DNA is explained as 6 % of …, 57 % of … and 37 % of …".
function modelHeadline(m: ShownModel, t: (k: string, o?: Record<string, unknown>) => string, lng: string): string {
  const pct = (x: number) => formatPercent(Math.max(0, x), lng, 0);
  const items = m.parts.filter((p) => !p.dropped).map((p) => t("ancient.share_of", { pct: pct(p.share), name: t(`ancient.component.${p.key}`) }));
  const list = formatList(items, lng);
  return t("ancient.model_headline", { list });
}

/// The fit of a model in words.
function fitText(m: ShownModel, t: (k: string, o?: Record<string, unknown>) => string, lng: string): string | null {
  if (m.p_value === null) return null;
  const key = m.p_value >= 0.05 ? "fit_good" : m.p_value >= 0.01 ? "fit_barely" : "fit_bad";
  return t(`ancient.${key}`, { p: formatPValue(m.p_value, lng) });
}

function ModelCard({ m, compact = false }: { m: ShownModel; compact?: boolean }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const { auto } = useReferenceRegion();
  // The world model is the program's own, not a published one: its card says so, and each
  // source cites the paper of the model it comes from.
  const world = isWorld(m) ? m : null;
  const tip = choiceTip(t, lng, { kind: "model", world: !!world, paper: m.paper, regions: m.regions, auto, late: world?.stage === 2 });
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
        name: capitaliseLocale(t(`ancient.component.${p.key}`)),
        type: "bar",
        stack: "all",
        barWidth: 34,
        itemStyle: { color: sourceColour(m, p.key) },
        label: { show: p.share >= 0.06, color: "#111", fontSize: 12, fontWeight: 600, formatter: () => pct(p.share) },
        data: [Math.max(0, p.share)],
        tooltip: {
          formatter: () => tooltipHtml(capitaliseLocale(t(`ancient.component.${p.key}`)), [[t("ancient.share"), `${pct(p.share)}${p.se !== null && p.se > 0 ? ` ± ${formatPercent(p.se, lng, 1)}` : ""}`]]),
        },
      })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [m, t, lng],
  );
  const doi = `https://doi.org/${m.doi}`;
  return (
    <ResultCard
      title={<ChoiceTitle tip={tip}>{t(`ancient.model_title.${m.id}`)}</ChoiceTitle>}
      badges={
        <>
          {fitted && <ReliabilityBadge r={m.reliability} />}
          {fitted && m.proposable === false && <Badge variant="outline">{t("ancient.not_for_you")}</Badge>}
          {world ? (
            <Badge variant="secondary" tip={t("tip.ancient_world")}>
              {t("ancient.world_badge")}
            </Badge>
          ) : (
            <Badge variant="secondary">{t(`ancient.model.${m.id}`)}</Badge>
          )}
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
      subtitle={t(world ? "ancient.world_sub" : "ancient.model_sub", { paper: m.paper, snps: formatNumber(m.snps, lng) })}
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
                      {capitaliseLocale(t(`ancient.component.${p.key}`))}: {p.dropped ? t("ancient.dropped") : pct(p.share)}
                      {!p.dropped && p.se !== null && p.se > 0 && ` ± ${formatPercent(p.se, lng, 1)}`}
                    </span>
                    {/* The program's own list (models::DOUBTFUL), not a level given by a database. */}
                    {m.doubtful?.includes(p.key) && !p.dropped && (
                      <Badge variant="outline" tip={t("tip.ancient_source_approx")}>
                        {t("ancient.source_approx")}
                      </Badge>
                    )}
                    {!compact && (
                      <>
                        {" — "}
                        {t(`ancient.component_desc.${p.key}`)}
                        {s && <span className="text-muted-foreground"> {t("ancient.component_people", { count: s.people, groups: s.groups.join(", ") })}</span>}
                        {world && (
                          <span className="text-muted-foreground">
                            {" "}
                            {t("ancient.world_source_paper", { papers: sourcePapers(world, p.key).map((x) => `${x.paper} (doi:${x.doi})`).join("; ") })}
                          </span>
                        )}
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
                    <span className="font-medium">{capitaliseLocale(t(`ancient.component.${s.key}`))}</span>
                    {s.people > 0 && <span className="text-muted-foreground"> {t("ancient.component_people", { count: s.people, groups: s.groups.join(", ") })}</span>}
                  </span>
                </li>
              ))}
          </ul>
          {!compact && (
            <>
              {!m.legacy && <ShortNote plain short={t(world ? "ancient.world_note_short" : "ancient.model_note_short")} more={t("note.how")} detail={t(`ancient.model_note.${m.id}`)} />}
              {world ? (
                <WorldExtras w={world} />
              ) : (
                <p className="text-xs text-muted-foreground">
                  {m.legacy
                    ? t("ancient.components_method", { blocks: m.blocks })
                    : t("ancient.qpadm_method", { blocks: formatNumber(m.blocks, lng), count: m.right.length, right: m.right.join("; ") })}
                </p>
              )}
              <p className="text-xs text-muted-foreground">{t(m.legacy ? "ancient.components_limits" : world ? "ancient.world_limits" : "ancient.qpadm_limits")}</p>
              <Reasons reasons={m.reasons} />
              {!world && (
                <>
                  <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(doi)}>
                    <ExternalLink /> {t("ancient.open_model_paper")}
                  </Button>
                  <p className="print-only text-xs">{doi}</p>
                </>
              )}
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
  const where = usePlace()(g);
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
      subtitle={[where.site && where.area ? `${where.site} (${where.area})` : where.site || where.area, dates].filter(Boolean).join(" · ")}
      headline={t("ancient.group_headline", { rank: formatNumber(g.rank, lng), total: formatNumber(total, lng), count: g.people })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("ancient.distance")} tip={t("ancient.method")}>{dist(g.distance, lng)}</Field>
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
  const { area, label: place } = usePlace()(p);
  const sex = aadrSex(p.sex, t);
  const doi = p.doi && /^10\.|doi\.org/.test(p.doi) ? (p.doi.startsWith("http") ? p.doi : `https://doi.org/${p.doi}`) : null;
  // The range of the AADR in the interface language; its full text (measurement, laboratory) on
  // hover. A text in another form, as it comes.
  const date = p.date_text ? aadrDate(p.date_text, t, lng) : null;
  const dateDetail = date ? (date.how ? t("ancient.date_detail", { range: date.range, how: date.how }) : date.range) : p.date_text;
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
      subtitle={
        <span title={date ? p.date_text : undefined}>
          {calendar(p.date_bp, t, lng)}
          {dateDetail ? ` (${dateDetail})` : ""}
        </span>
      }
      headline={t("ancient.person_headline", { rank: formatNumber(p.rank, lng), total: formatNumber(total, lng) })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("ancient.distance")} tip={t("ancient.method")}>
              <span className="mr-2">{dist(p.distance, lng)}</span>
              <NearnessBar value={p.distance} scale={scale} />
            </Field>
            <Field label={t("ancient.snps")}>{formatNumber(p.snps, lng)}</Field>
            <Field label={t("ancient.quality")} tip={t("tip.aadr_quality")}>
              {p.assessment ? aadrQuality(p.assessment, t) : "—"}
            </Field>
            <Field label={t("ancient.aadr_label")}>
              <span className="break-all font-mono">{p.group_id}</span>
            </Field>
            {area && <Field label={t("ancient.area")}>{area}</Field>}
            {sex && <Field label={t("ancient.sex")}>{sex}</Field>}
            {p.y_haplogroup && !aadrNoY(p.y_haplogroup) && <Field label={t("ancient.y")}>{aadrHaplogroup(p.y_haplogroup, t)}</Field>}
            {p.mt_haplogroup && <Field label={t("ancient.mt")}>{aadrHaplogroup(p.mt_haplogroup, t)}</Field>}
            <Field label={t("ancient.sample")}>
              <span className="break-all font-mono">{p.genetic_id}</span>
            </Field>
          </dl>
          {p.publication && (
            <p className="text-xs text-muted-foreground">
              {t("ancient.published", { pub: aadrPublication(p.publication, t) })}
              {/* On paper, where the link cannot be opened, its address. */}
              {doi && <span className="print-only"> · {doi}</span>}
            </p>
          )}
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
          {a.world && (
            <li>
              {t("ancient.coverage_world", { pool: a.world.pool.length, total: a.world.pool.length + a.world.missing.length, cand: a.world.candidates.length })}
              {a.world.missing.length > 0 && ` ${t("ancient.world_missing", { list: a.world.missing.map((k) => t(`ancient.component.${k}`)).join(", ") })}`}
            </li>
          )}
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
  const place = usePlace();
  const shown = model && model.parts.length > 0 ? model : null;
  const others: ShownModel[] = [...(a.world ? [a.world] : []), ...models].filter((m) => m.id !== shown?.id);
  const line = (m: ShownModel) => {
    if (m.parts.length === 0) return t("ancient.peoples.unfitted_short");
    const items = m.parts.filter((x) => !x.dropped).map((x) => `${formatPercent(x.share, lng, 0)} ${t(`ancient.component.${x.key}`)}`);
    const text = formatList(items, lng);
    return `${text} (${m.p_value === null ? "" : `${formatPValue(m.p_value, lng)}, `}${t(`reliability.${m.reliability}`)})`;
  };
  return (
    <div className="print-only space-y-4">
      <section className="space-y-3 pt-4">
        <h2 className="border-b pb-1 text-xl font-semibold">AADR</h2>
        <p className="text-sm">{t("base_tab.aadr")}</p>
        {/* On screen, on hover over «Distancia genética». */}
        <p className="text-xs text-muted-foreground">{t("ancient.method")}</p>
        {RELIABILITY_LEVELS.map((r) => {
          const gs = a.groups.filter((g) => g.reliability === r);
          const ps = a.individuals.filter((p) => p.reliability === r);
          const comp = shown?.reliability === r ? shown : null;
          return (
            <React.Fragment key={r}>
              {printSub(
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
                      place(p).label || "—",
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
            <ul className="list-disc space-y-0.5 pl-5 text-xs">
              {others.map((m) => (
                <li key={m.id}>
                  <span className="font-medium">{t(`ancient.model.${m.id}`)}</span>: {line(m)}
                </li>
              ))}
            </ul>
          </div>
        )}
      </section>
    </div>
  );
}
