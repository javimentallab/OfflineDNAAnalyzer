// Present-day ancestry: your mixture of reference populations and the populations you
// resemble most, against the AADR Human Origins people (by country and region), 1000 Genomes,
// HGDP and SGDP. Same skeleton as the other sections: one tab per database, inside them the
// reliability (Reliable / Doubtful / Unreliable); the kind of result (country, mixture
// component, closest population) is a tag. Above the tabs, the globe of the open tab: for the
// reference by country, the countries coloured by your share of each.
import * as React from "react";
import { useTranslation } from "react-i18next";
import i18n from "i18next";
import type { TFunction } from "i18next";
import { Crosshair, MapPin } from "lucide-react";
import type { AncestryComponent, AncestryCountry, AncestryPopulation, AncestryReference, AncestryReport, Reliability } from "@/lib/api";
import { formatNumber, formatPercent } from "@/lib/utils";
import { countriesWithout, countryName, countryValues, isCountryCode, NO_REFERENCE, NO_REFERENCE_PRINT, presentCountries, SHARE_CLASSES, shareColor } from "@/lib/countryShares";
import { useApp } from "@/state";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, InfoTip, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { baseTip } from "@/lib/tips";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Fold, FollowBanner, Hl, PagedList, SearchBox, SectionHeader, SectionIntro, usePrinting } from "@/components/Section";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeChoropleth, type GlobePoint } from "@/components/Globe";
import { countryShapes, hasShape } from "@/components/globe/countries";
import { BaseCard, family } from "@/pages/Bases";
import { EbcPeopleLine, JointNote } from "@/components/EbcJoint";
import { PRINT_ROWS } from "@/components/PrintRows";
import { populationName } from "@/i18n/populations";
import { Paragraphs, ShortNote } from "@/components/ShortNote";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Tab = "ho" | "ebc" | "kg" | "hgdp" | "sgdp";
/// The references by country first: they are the most detailed.
const TABS: Tab[] = ["ho", "ebc", "kg", "hgdp", "sgdp"];
/// Database behind each tab.
const TAB_BASE: Record<Tab, string> = { ho: "aadr_ho", ebc: "estonian_biocentre", kg: "imputation_panel", hgdp: "hgdp", sgdp: "sgdp" };
const TAB_NAME: Record<Tab, string> = { ho: "AADR Human Origins", ebc: "Estonian Biocentre", kg: "1000 Genomes", hgdp: "HGDP", sgdp: "SGDP" };
/// Closest populations shown as cards (all of them are on the globe and in the table).
const TOP_POPULATIONS = 10;
/// The regional warning stands out for the countries you have at least this share of.
const REGION_NOTE_MIN = 0.1;
/// Groups of a country named under its card; the rest are counted.
const GROUPS_SHOWN = 8;
/// Parts of a country shown: those that do not round to 0 %.
const PART_MIN = 0.0005;
/// Continents of the countries of the map, in the order they are listed.
const MAP_CONTINENTS = ["eu", "as", "af", "na", "sa", "oc"];

/// Colour of each broad area, on the globe and in the charts.
export const CONTINENT_COLOUR: Record<string, string> = {
  europe: "#3b82f6",
  middle_east: "#f59e0b",
  africa: "#22c55e",
  south_asia: "#ec4899",
  central_asia: "#eab308",
  east_asia: "#ef4444",
  siberia: "#6366f1",
  america: "#a855f7",
  oceania: "#14b8a6",
  other: "#94a3b8",
};

const colour = (continent: string) => CONTINENT_COLOUR[continent] ?? CONTINENT_COLOUR.other;

/// Name of a population of any reference: translated if known, else the reference's code
/// made readable (`Khomani_San` -> "Khomani San", `BergamoItalian` -> "Bergamo Italian").
export function popName(code: string, t: TFunction): string {
  // AADR Human Origins: `<group label>@<component>`, named by its group label.
  const label = code.split("@")[0];
  const plain = label.replace(/_/g, " ").replace(/([a-z])([A-Z])/g, "$1 $2");
  return t(`ancestry.pop.${label}`, { defaultValue: populationName(label, i18n.language) ?? plain });
}

/// Name of a component: a country (its ISO code, named by the browser), a region or people of
/// the reference by country (`ES_catalonia`), or a group of the other references.
function compName(code: string, t: TFunction): string {
  if (isCountryCode(code)) return countryName(code, i18n.language);
  if (/^[A-Z]{2}_/.test(code)) return t(`ancestry.ho_region.${code}`, { defaultValue: code });
  return t(`ancestry.comp.${code}`, { defaultValue: code });
}

/// A component of the reference by country with its country: "Catalonia (Spain)"; the
/// country's own component says it is the rest of the country.
function compFullName(c: AncestryComponent, t: TFunction): string {
  const country = c.country ? countryName(c.country, i18n.language) : "";
  if (c.kind === "country") return t("ancestry.ho_rest", { country });
  return country ? `${compName(c.code, t)} (${country})` : compName(c.code, t);
}

function pct(x: number, lng: string): string {
  return formatPercent(x, lng, x > 0 && x < 0.1 ? 1 : 0);
}

/// "41 % (37–45 %)".
function shareText(c: { share: number; low: number; high: number }, lng: string): string {
  return c.high > 0 ? `${pct(c.share, lng)} (${pct(c.low, lng).replace(/\s*%$/, "")}–${pct(c.high, lng)})` : pct(c.share, lng);
}

/// Components you have something of, the largest first.
function present(r: AncestryReference): AncestryComponent[] {
  return [...(r.components ?? [])].filter((c) => c.share > 0).sort((a, b) => b.share - a.share);
}

/// Shares added up by broad area.
function continents(r: AncestryReference): { code: string; share: number }[] {
  const m = new Map<string, number>();
  for (const c of r.components ?? []) m.set(c.continent, (m.get(c.continent) ?? 0) + c.share);
  return [...m.entries()].map(([code, share]) => ({ code, share })).filter((x) => x.share >= 0.005).sort((a, b) => b.share - a.share);
}

/// Reference by country: shares added up by region of the world (more reliable than each
/// country, since neighbours are so alike).
function worldRegions(r: AncestryReference): { code: string; share: number }[] {
  const m = new Map<string, number>();
  for (const c of r.components ?? []) if (c.world_region && c.share > 0) m.set(c.world_region, (m.get(c.world_region) ?? 0) + c.share);
  return [...m.entries()].map(([code, share]) => ({ code, share })).filter((x) => x.share >= 0.01).sort((a, b) => b.share - a.share);
}

/// One result of a tab: a country (reference by country), a mixture component or one of the
/// closest populations.
type Item = { kind: "country"; k: AncestryCountry } | { kind: "component"; c: AncestryComponent } | { kind: "population"; p: AncestryPopulation };

function items(r: AncestryReference): Item[] {
  return [
    // The reference by country gives countries (their regions inside); the others, components.
    ...(r.countries ? presentCountries(r).map((k) => ({ kind: "country" as const, k })) : present(r).map((c) => ({ kind: "component" as const, c }))),
    // Without positions in common every population is equally (un)alike: no cards.
    ...(r.sites > 0 ? (r.populations ?? []).slice(0, TOP_POPULATIONS) : []).map((p) => ({ kind: "population" as const, p })),
  ];
}

const itemReliability = (x: Item) => (x.kind === "country" ? x.k.reliability : x.kind === "component" ? x.c.reliability : x.p.reliability);
const itemContinent = (x: Item) => (x.kind === "country" ? x.k.continent : x.kind === "component" ? x.c.continent : x.p.continent);

/// Name of a population: for the reference by country, its AADR group.
const popTitle = (p: AncestryPopulation, t: TFunction) => popName(p.label ?? p.code, t);

export default function AncestryPage() {
  const { t, i18n: i18nInstance } = useTranslation();
  const lng = i18nInstance.language;
  const { opened, setPage, bases, ancestry, analyse: run, running, analysisErrors, imputing: imputingAll } = useApp();
  const busy = !!running.ancestry;
  const printing = usePrinting();
  const imputing = running.ancestry === "imputed" ? imputingAll : null;
  const err = analysisErrors.ancestry;
  const error = err ? t(`error.${err.code}`, { defaultValue: err.detail }) : null;
  const [query, setQuery] = React.useState("");
  const [followed, setFollowed] = React.useState<string | null>(null);
  const [topTab, setTopTab] = React.useState<Tab>("ho");
  const [selected, setSelected] = React.useState<string | null>(null);
  const globeRef = React.useRef<HTMLDivElement>(null);
  // A new result opens on the first reference it has (an older one may lack the newest).
  const firstTab = React.useMemo(() => TABS.find((tab) => ancestry?.references?.some((r) => r.tab === tab)) ?? "ho", [ancestry]);
  React.useEffect(() => setTopTab(firstTab), [firstTab]);

  const build = opened?.summary.build;
  const liftId = build === "GRCh36" ? "liftover_grch36" : build === "GRCh38" ? "liftover_grch38" : null;
  const refIds = TABS.map((x) => TAB_BASE[x]);
  const neededIds = [...refIds, ...(liftId ? [liftId] : [])];
  const needed = bases.filter((b) => neededIds.includes(b.source.id));
  const current = (id: string) => !!bases.find((b) => b.source.id === id)?.current;
  // Any one reference is enough; files on another build also need their equivalences.
  const ready = refIds.some(current) && (!liftId || current(liftId));
  const panelReady = current("imputation_panel");
  const analyse = (mode: "normal" | "imputed") => {
    if (!opened || !ready || busy) return;
    run("ancestry", mode);
  };
  const newBases = ancestry
    ? bases.filter((b) => b.current && neededIds.includes(b.source.id) && !(ancestry.bases_used ?? []).some((u) => u.id === b.source.id))
    : [];

  const refOf = (tab: Tab) => ancestry?.references?.find((r) => r.tab === tab) ?? null;
  const q = query.trim().toLowerCase();
  const matches = (x: Item) => {
    if (followed && itemContinent(x) !== followed) return false;
    if (!q) return true;
    const names =
      x.kind === "country"
        ? [x.k.code, countryName(x.k.code, lng), ...x.k.components.map((c) => compName(c, t))]
        : x.kind === "component"
          ? [x.c.code, compName(x.c.code, t), ...x.c.pops, ...x.c.pops.map((p) => popName(p, t))]
          : [x.p.code, popTitle(x.p, t), x.p.region, x.p.component ? compName(x.p.component, t) : "", x.p.country ? countryName(x.p.country, lng) : ""];
    return names.some((n) => n.toLowerCase().includes(q)) || t(`ancestry.continent.${itemContinent(x)}`).toLowerCase().includes(q);
  };
  const shown = (tab: Tab) => {
    const r = refOf(tab);
    return r ? items(r).filter(matches) : [];
  };
  const follow = React.useCallback((code: string, tab?: string) => {
    setFollowed(code);
    if (tab) setTopTab(tab as Tab);
  }, []);
  // A broad area can be followed across the references.
  const followApi = React.useMemo(
    () => ({
      follow,
      tabsFor: (code: string) => TABS.filter((tab) => refOf(tab) && items(refOf(tab)!).some((x) => itemContinent(x) === code)).map((tab) => ({ tab, label: TAB_NAME[tab] })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [ancestry, follow],
  );
  const showOnGlobe = (id: string) => {
    setSelected(id);
    globeRef.current?.scrollIntoView({ behavior: "smooth", block: "start" });
  };
  const active = refOf(topTab);
  const byCountry = refOf("ho");
  const noted = byCountry ? notedCountries(byCountry) : [];
  const choropleth = React.useMemo(() => (active?.countries ? countryMap(active, t, lng) : undefined), [active, t, lng]);
  // The map by country opens on the country you have most of.
  const hoCenter = React.useMemo((): [number, number] | undefined => {
    const top = active?.countries ? presentCountries(active)[0] : undefined;
    return top ? [top.lon, top.lat] : undefined;
  }, [active]);

  return (
    <div className="mx-auto max-w-5xl space-y-6 p-8">
      <SectionHeader
        title={t("section.ancestry")}
        subtitle={t("ancestry.subtitle")}
        canAnalyse={!!opened && ready}
        busy={busy}
        hasResults={!!ancestry}
        highlight={newBases.length > 0}
        panelReady={panelReady}
        onAnalyse={analyse}
      />
      <SectionIntro hasResults={!!ancestry} newBases={newBases} ready={ready} needed={needed} busy={busy} imputing={imputing} panelReady={panelReady} error={error} />

      {ancestry && (
        <>
          {/* The one notice of the page: resemblance is not origin, and neighbouring countries
              are alike. The why on hover, in full on paper. */}
          <ShortNote short={t("ancestry.notice_short")} more={t("note.why")} detail={<Paragraphs text={`${t("ancestry.not_origin")}\n\n${t("ancestry.neighbours_body")}`} />} />
          {byCountry && noted.length > 0 && <RegionNote r={byCountry} countries={noted} />}
          <div ref={globeRef} className="no-print space-y-2">
            <Globe
              points={active ? (active.countries ? hoPoints(active, t, lng) : globePoints(active, t, lng)) : []}
              choropleth={choropleth}
              center={hoCenter}
              selectedId={selected}
              onSelect={setSelected}
              height={440}
            />
            {active?.countries ? <MapLegend /> : <GlobeLegend r={active} />}
          </div>
          <SearchBox value={query} onChange={setQuery} placeholder={t("ancestry.search")} />
          <FollowBanner gene={followed} text={followed ? t("ancestry.following", { name: t(`ancestry.continent.${followed}`) }) : undefined} onStop={() => setFollowed(null)} />
          <FollowContext.Provider value={followApi}>
            <Tabs value={topTab} onValueChange={(v) => setTopTab(v as Tab)} className="no-print">
              <TabsList className="no-print">
                {TABS.map((tab) => {
                  const n = shown(tab).length;
                  return (
                    <TabsTrigger key={tab} value={tab} tip={t(`tip.tab.${tab === "kg" ? "ancestry_kg" : tab}`)} className={followed && n === 0 ? "opacity-50" : undefined}>
                      <Hl on={!!followed && n > 0}>{TAB_NAME[tab]}</Hl>
                      {refOf(tab) && <Count n={n} />}
                    </TabsTrigger>
                  );
                })}
              </TabsList>
              {TABS.map((tab) => (
                <TabsContent key={tab} value={tab} className="space-y-3">
                  <BaseTab tab={tab} r={refOf(tab)} list={shown(tab)} followed={followed} onFollow={follow} onShow={showOnGlobe} />
                </TabsContent>
              ))}
            </Tabs>
          </FollowContext.Provider>
          {printing && <AncestryPrint report={ancestry} />}

          <Fold title={t("ancestry.coverage_title")}>
            <CardHeader>
              <CardDescription>{t("ancestry.coverage_intro")}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              <CoverageTable report={ancestry} />
              {refOf("ho") && <CountryCoverage r={refOf("ho")!} />}
              {refOf("ebc") && <CountryCoverage r={refOf("ebc")!} title={t("ancestry.ebc.coverage_title")} />}
              <p>{t("ancestry.region_body")}</p>
              <p>{t("ancestry.chip_note")}</p>
              {ancestry.imputed_positions === 0 && panelReady && <p>{t("ancestry.imputation_hint")}</p>}
              {ancestry.imputed_positions > 0 && <p>{t("ancestry.imputed_note")}</p>}
            </CardContent>
          </Fold>
          <Fold title={t("health.bases_title")}>
            <CardContent className="space-y-2 pt-6 text-sm">
              {(ancestry.bases_used ?? []).map((u) => (
                <p key={u.id}>
                  <Tip text={baseTip(t, u.id)}>
                    <span className="font-medium">{t(`base_name.${u.id}`)}</span>
                  </Tip>{" "}
                  <span className="text-muted-foreground">({u.version})</span>
                  {": "}
                  {t(`base_role_ancestry.${family(u.id)}`, { defaultValue: t(`base_role.${family(u.id)}`) })}
                </p>
              ))}
              {TABS.filter((tab) => !refOf(tab)).map((tab) => (
                <p key={tab} className="text-muted-foreground">
                  {t("ancestry.missing_base", { name: t(`base_name.${TAB_BASE[tab]}`) })}
                </p>
              ))}
              <Button variant="link" size="sm" className="no-print h-auto" onClick={() => setPage("bases")}>
                {t("nav.bases")}
              </Button>
            </CardContent>
          </Fold>
          <ShortNote plain short={t("ancestry.sources_short")} more={t("note.references")} detail={t("ancestry.sources_note")} />
        </>
      )}
    </div>
  );
}

/// The populations of one reference on the globe: colour by broad area, size by your share
/// of their component.
function globePoints(r: AncestryReference, t: TFunction, lng: string): GlobePoint[] {
  const share = new Map((r.components ?? []).map((c) => [c.code, c]));
  const n = (r.populations ?? []).length;
  return (r.populations ?? [])
    .filter((p) => p.lat !== null && p.lon !== null)
    .map((p) => {
      const c = p.component ? share.get(p.component) : undefined;
      const s = c?.share ?? 0;
      const lines = [
        c ? t("ancestry.globe_component", { name: compName(c.code, t), pct: pct(c.share, lng) }) : t("ancestry.globe_no_component"),
        t("ancestry.globe_rank", { rank: p.rank, total: n }),
        t("ancestry.people", { count: p.samples, n: formatNumber(p.samples, lng) }),
      ];
      return {
        id: p.code,
        lat: p.lat as number,
        lon: p.lon as number,
        label: popName(p.code, t),
        detail: lines.join("\n"),
        color: colour(p.continent),
        size: 4 + 14 * Math.sqrt(s),
      };
    })
    .sort((a, b) => a.size - b.size);
}

/// Reference by country: the countries coloured by your share of each; those without anybody
/// of reference veiled.
function countryMap(r: AncestryReference, t: TFunction, lng: string): GlobeChoropleth {
  const values = countryValues(r);
  const by = new Map((r.countries ?? []).map((c) => [c.code, c]));
  const comps = new Map((r.components ?? []).map((c) => [c.code, c]));
  const few = new Map((r.few ?? []).filter((f) => isCountryCode(f.code)).map((f) => [f.code, f.people]));
  return {
    values,
    color: (v) => {
      const c = shareColor(v);
      return c ? `${c}e0` : null;
    },
    noData: NO_REFERENCE,
    noDataPrint: NO_REFERENCE_PRINT,
    label: (iso) => countryName(iso, lng),
    detail: (iso) => {
      const c = by.get(iso);
      if (!c) return few.has(iso) ? t("ancestry.map_few", { count: few.get(iso)!, n: formatNumber(few.get(iso)!, lng) }) : t("ancestry.map_no_reference");
      const parts = c.components
        .map((code) => comps.get(code))
        .filter((x): x is AncestryComponent => !!x && x.share >= PART_MIN && c.components.length > 1)
        .sort((a, b) => b.share - a.share)
        .map((x) => `${x.kind === "country" ? t("ancestry.ho_rest_short") : compName(x.code, t)}: ${pct(x.share, lng)}`);
      return [t("ancestry.map_share", { pct: shareText(c, lng) }), t("ancestry.people", { count: c.samples, n: formatNumber(c.samples, lng) }), ...parts].join("\n");
    },
  };
}

/// Reference by country: a dot for each region or people you have something of, and for the
/// small countries the map has no shape for.
function hoPoints(r: AncestryReference, t: TFunction, lng: string): GlobePoint[] {
  const out: GlobePoint[] = [];
  for (const c of r.components ?? []) {
    if (c.share <= 0 || c.lat === null || c.lon === null) continue;
    if (c.kind === "country" && hasShape(c.country ?? c.code)) continue;
    out.push({
      id: `c-${c.code}`,
      lat: c.lat,
      lon: c.lon,
      label: c.kind === "country" ? countryName(c.code, lng) : compFullName(c, t),
      detail: [t("ancestry.map_share", { pct: shareText(c, lng) }), t("ancestry.people", { count: c.samples, n: formatNumber(c.samples, lng) })].join("\n"),
      color: shareColor(c.share) ?? SHARE_CLASSES[0].color,
      size: 4 + 12 * Math.sqrt(c.share),
    });
  }
  return out.sort((a, b) => (a.size ?? 0) - (b.size ?? 0));
}

/// Where the globe goes for a component of the reference by country: its dot, or its country.
function hoTarget(r: AncestryReference, code: string): string | null {
  const c = (r.components ?? []).find((x) => x.code === code);
  if (!c) return null;
  if (c.kind !== "country" && c.share > 0) return `c-${c.code}`;
  const iso = c.country ?? c.code;
  return hasShape(iso) ? `country:${iso}` : c.share > 0 ? `c-${c.code}` : null;
}

function GlobeLegend({ r }: { r: AncestryReference | null }) {
  const { t, i18n } = useTranslation();
  if (!r) return null;
  const areas = continents(r);
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground">
      <span>{t("ancestry.globe_legend")}</span>
      {areas.map((a) => (
        <span key={a.code} className="inline-flex items-center gap-1">
          <span className="inline-block size-2.5 rounded-full" style={{ background: colour(a.code) }} />
          {t(`ancestry.continent.${a.code}`)} {pct(a.share, i18n.language)}
        </span>
      ))}
    </div>
  );
}

/// The scale of the map by country.
function MapLegend() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const edges = SHARE_CLASSES.map((x) => x.from);
  const range = (i: number) => (i + 1 < edges.length ? `${pct(edges[i], lng).replace(/\s*%$/, "")}–${pct(edges[i + 1], lng)}` : `≥ ${pct(edges[i], lng)}`);
  return (
    <div className="space-y-1 text-xs text-muted-foreground">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <span>{t("ancestry.map_legend")}</span>
        {SHARE_CLASSES.map((x, i) => (
          <span key={x.from} className="inline-flex items-center gap-1">
            <span className="inline-block h-2.5 w-4 rounded-sm border border-black/10" style={{ background: x.color }} />
            {range(i)}
          </span>
        ))}
        <span className="inline-flex items-center gap-1">
          <span className="inline-block h-2.5 w-4 rounded-sm border border-muted-foreground/60" />
          {t("ancestry.map_nothing")}
        </span>
        <span className="inline-flex items-center gap-1">
          <span className="inline-block h-2.5 w-4 rounded-sm" style={{ background: NO_REFERENCE_PRINT }} />
          {t("ancestry.map_no_reference_short")}
        </span>
        <InfoTip text={t("ancestry.map_dots")} />
      </div>
      <p className="print-only">{t("ancestry.map_dots")}</p>
    </div>
  );
}

/// Countries of the reference by country whose regional warning stands out, the largest first.
function notedCountries(r: AncestryReference): AncestryCountry[] {
  return presentCountries(r).filter((k) => k.share >= REGION_NOTE_MIN);
}

/// What the reference by country has of a country: its people, and which of its regions or
/// peoples have enough of them to stand apart. Built from the data, for any country.
function countryLine(r: AncestryReference, k: AncestryCountry, t: TFunction, lng: string): string {
  const people = (n: number) => t("ancestry.people", { count: n, n: formatNumber(n, lng) });
  const parts = k.components
    .filter((code) => code !== k.code)
    .map((code) => r.components.find((c) => c.code === code))
    .filter((c): c is AncestryComponent => !!c)
    .map((c) => t("ancestry.region_part", { name: compName(c.code, t), people: people(c.samples) }));
  let list = parts.join(", ");
  try {
    list = new Intl.ListFormat(lng, { type: "conjunction" }).format(parts);
  } catch {
    // Older engines: the plain list.
  }
  return [
    t("ancestry.region_country", { country: countryName(k.code, lng), people: people(k.samples) }),
    parts.length > 0 ? t("ancestry.region_parts", { list }) : t("ancestry.region_no_parts"),
    // What articles say of the regions of that country, where the program has it.
    i18n.exists(`ancestry.country_note.${k.code}`) ? t(`ancestry.country_note.${k.code}`) : "",
  ]
    .filter(Boolean)
    .join(" ");
}

/// Little precision inside a country, for the countries you have most of. One line on screen
/// (asked by the author, 25-nov: the box took half the screen); the why and the figures of each
/// country on hover, and in full on paper, where there is no mouse.
function RegionNote({ r, countries }: { r: AncestryReference; countries: AncestryCountry[] }) {
  const { t, i18n } = useTranslation();
  const lines = countries.map((k) => countryLine(r, k, t, i18n.language));
  return (
    // The detail opens under the whole box and as wide as it: anchored to the link, it went off the screen.
    <div className="relative rounded-lg border border-fair/50 bg-fair/10 p-3 text-sm">
      <p>
        <span className="font-medium">{t("ancestry.region_title")}:</span> {t("ancestry.region_short")}{" "}
        <span className="no-print group inline-block">
          <span tabIndex={0} className="cursor-help text-muted-foreground underline decoration-dotted underline-offset-2">
            {t("ancestry.region_detail")}
          </span>
          <span
            role="tooltip"
            className="invisible absolute top-full right-0 left-0 z-30 mt-1 space-y-1 rounded-md border bg-popover p-3 text-xs text-popover-foreground shadow-lg group-focus-within:visible group-hover:visible"
          >
            <span className="block">{t("ancestry.region_body")}</span>
            {lines.map((l) => (
              <span key={l} className="block">
                {l}
              </span>
            ))}
          </span>
        </span>
      </p>
      <div className="print-only space-y-1 pt-1 text-xs">
        <p>{t("ancestry.region_body")}</p>
        {lines.map((l) => (
          <p key={l}>{l}</p>
        ))}
      </div>
    </div>
  );
}

/// One reference: what it is, your mixture and the cards by reliability.
function BaseTab({
  tab,
  r,
  list,
  followed,
  onFollow,
  onShow,
}: {
  tab: Tab;
  r: AncestryReference | null;
  list: Item[];
  followed: string | null;
  onFollow: (code: string) => void;
  onShow: (id: string) => void;
}) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === TAB_BASE[tab]);
  if (!r) {
    return (
      <>
        <p className="text-sm">{t("health.tab_needs_base")}</p>
        {base && <BaseCard b={base} compact />}
      </>
    );
  }
  return (
    <>
      {r.ebc && <JointNote r={r} />}
      <MixtureCard r={r} />
      {/* Opens on the first level with results. */}
      <Tabs defaultValue={RELIABILITY.find((rel) => list.some((x) => itemReliability(x) === rel)) ?? "good"}>
        <TabsList className="no-print">
          {RELIABILITY.map((rel) => {
            const n = list.filter((x) => itemReliability(x) === rel).length;
            return (
              <TabsTrigger key={rel} value={rel} tip={t(`tip.rel.${r.countries ? "ancestry_ho" : "ancestry"}.${rel}`)}>
                <Hl on={!!followed && n > 0}>{t(`reliability.${rel}`)}</Hl> <Count n={n} />
              </TabsTrigger>
            );
          })}
        </TabsList>
        {RELIABILITY.map((rel) => (
          <TabsContent key={rel} value={rel} className="space-y-3">
            <PagedList items={list.filter((x) => itemReliability(x) === rel)} render={(x) => <ItemCard key={key(x)} x={x} r={r} tab={tab} onFollow={onFollow} onShow={onShow} />} />
          </TabsContent>
        ))}
      </Tabs>
    </>
  );
}

const key = (x: Item) => (x.kind === "country" ? `k-${x.k.code}` : x.kind === "component" ? `c-${x.c.code}` : `p-${x.p.code}`);

function ItemCard(props: { x: Item; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  const x = props.x;
  if (x.kind === "country") return <CountryCard k={x.k} {...props} />;
  return x.kind === "component" ? <ComponentCard c={x.c} {...props} /> : <PopulationCard p={x.p} {...props} />;
}

/// The broad area as a tag that follows it across the references.
function AreaTag({ code, onFollow }: { code: string; onFollow: (code: string) => void }) {
  const { t } = useTranslation();
  const name = t(`ancestry.continent.${code}`);
  return (
    <button
      className="inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-xs hover:border-primary hover:text-primary"
      title={t("ancestry.follow_this", { name })}
      onClick={() => onFollow(code)}
    >
      <span className="inline-block size-2 rounded-full" style={{ background: colour(code) }} />
      {name}
      <Crosshair className="no-print size-3 opacity-60" />
    </button>
  );
}

function Reasons({ list }: { list: string[] }) {
  const { t } = useTranslation();
  if (list.length === 0) return null;
  return (
    <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
      {list.map((x) => (
        <li key={x}>{t(`ancestry.reason.${x}`)}</li>
      ))}
    </ul>
  );
}

function ShowButton({ id, onShow }: { id: string; onShow: (id: string) => void }) {
  const { t } = useTranslation();
  return (
    <Button variant="link" size="sm" className="no-print h-auto" onClick={() => onShow(id)}>
      <MapPin /> {t("ancestry.show_on_globe")}
    </Button>
  );
}

/// Reference by country: your share of one country, with its regions and peoples.
function CountryCard({ k, r, tab, onFollow, onShow }: { k: AncestryCountry; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const comps = k.components.map((code) => (r.components ?? []).find((c) => c.code === code)).filter((c): c is AncestryComponent => !!c);
  // Its regions and peoples you have something of (the others are 0 %).
  const parts = comps.length > 1 || comps.some((c) => c.kind !== "country") ? comps.filter((c) => c.share >= PART_MIN).sort((a, b) => b.share - a.share) : [];
  const groups = [...new Set((r.populations ?? []).filter((p) => p.country === k.code).map((p) => popTitle(p, t)))];
  const shownGroups = groups.length > GROUPS_SHOWN ? [...groups.slice(0, GROUPS_SHOWN), t("ancestry.more_groups", { count: groups.length - GROUPS_SHOWN })] : groups;
  const target = hasShape(k.code) ? `country:${k.code}` : hoTarget(r, k.code);
  return (
    <ResultCard
      title={countryName(k.code, lng)}
      badges={
        <>
          <ReliabilityBadge r={k.reliability} />
          <Badge variant="secondary">{t("ancestry.kind.country")}</Badge>
          <AreaTag code={k.continent} onFollow={onFollow} />
        </>
      }
      subtitle={<span className="text-muted-foreground">{shownGroups.join(" · ")}</span>}
      headline={t("ancestry.country_headline", { pct: pct(k.share, lng), low: pct(k.low, lng), high: pct(k.high, lng), country: countryName(k.code, lng) })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-xs sm:grid-cols-4">
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.share")}</dt>
              <dd>{pct(k.share, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">
                <Tip text={t("ancestry.interval_note")}>{t("ancestry.col.interval")}</Tip>
              </dt>
              <dd>
                {pct(k.low, lng)} – {pct(k.high, lng)}
              </dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.people")}</dt>
              <dd>{formatNumber(k.samples, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">
                <Tip text={r.ebc ? t("ancestry.ebc.positions_note") : undefined}>{t("ancestry.col.positions")}</Tip>
              </dt>
              <dd>{formatNumber(r.sites, lng)}</dd>
            </div>
          </dl>
          <EbcPeopleLine r={r} code={k.code} />
          {parts.length > 0 && (
            <div className="space-y-1">
              <p className="text-xs font-medium">
                <Tip text={t("ancestry.parts_note")}>{t("ancestry.parts_title")}</Tip>
              </p>
              <ul className="space-y-1 text-xs">
                {parts.map((c) => (
                  <li key={c.code} className="flex flex-wrap items-center gap-2">
                    <span className="min-w-40">{c.kind === "country" ? t("ancestry.ho_rest_short") : compName(c.code, t)}</span>
                    <span className="tabular-nums">{shareText(c, lng)}</span>
                    <ReliabilityBadge r={c.reliability} />
                    <span className="text-muted-foreground">
                      {t(c.kind === "people" ? "ancestry.kind_people" : c.kind === "area" ? "ancestry.kind_area" : "ancestry.kind_rest")} · {t("ancestry.people", { count: c.samples, n: formatNumber(c.samples, lng) })}
                    </span>
                  </li>
                ))}
              </ul>
              <p className="print-only text-xs text-muted-foreground">{t("ancestry.parts_note")}</p>
            </div>
          )}
          <Reasons list={k.reasons} />
          {target && <ShowButton id={target} onShow={onShow} />}
          <AlsoIn genes={[k.continent]} current={tab} />
        </>
      }
    />
  );
}

function ComponentCard({ c, r, tab, onFollow, onShow }: { c: AncestryComponent; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  // On the globe, the most alike population of the component.
  const best = (r.populations ?? []).find((p) => c.pops.includes(p.code) && p.lat !== null);
  return (
    <ResultCard
      title={compName(c.code, t)}
      badges={
        <>
          <ReliabilityBadge r={c.reliability} />
          <Badge variant="secondary">{t("ancestry.kind.component")}</Badge>
          <AreaTag code={c.continent} onFollow={onFollow} />
          {c.from_mixed && <Badge variant="outline">{t("ancestry.from_mixed_tag")}</Badge>}
        </>
      }
      subtitle={<span className="text-muted-foreground">{c.pops.map((p) => popName(p, t)).join(" · ")}</span>}
      headline={t("ancestry.component_headline", { pct: pct(c.share, lng), low: pct(c.low, lng), high: pct(c.high, lng) })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-xs sm:grid-cols-4">
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.share")}</dt>
              <dd>{pct(c.share, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">
                <Tip text={t("ancestry.interval_note")}>{t("ancestry.col.interval")}</Tip>
              </dt>
              <dd>
                {pct(c.low, lng)} – {pct(c.high, lng)}
              </dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{t("ancestry.col.people")}</dt>
              <dd>{formatNumber(c.samples, lng)}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">
                <Tip text={r.ebc ? t("ancestry.ebc.positions_note") : undefined}>{t("ancestry.col.positions")}</Tip>
              </dt>
              <dd>{formatNumber(r.sites, lng)}</dd>
            </div>
          </dl>
          {c.from_mixed && <ShortNote plain short={t("ancestry.from_mixed_short")} more={t("note.why")} detail={t("ancestry.from_mixed_note")} />}
          <Reasons list={c.reasons} />
          {best && <ShowButton id={best.code} onShow={onShow} />}
          <AlsoIn genes={[c.continent]} current={tab} />
        </>
      }
    />
  );
}

function PopulationCard({ p, r, tab, onFollow, onShow }: { p: AncestryPopulation; r: AncestryReference; tab: Tab; onFollow: (code: string) => void; onShow: (id: string) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const total = (r.populations ?? []).length;
  const dec = (x: number) => new Intl.NumberFormat(lng, { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(x);
  // The reference by country shows its components on the globe, not each group.
  const target = r.countries ? (p.component ? hoTarget(r, p.component) : null) : p.lat !== null ? p.code : null;
  const comp = p.component ? (r.components ?? []).find((c) => c.code === p.component) : undefined;
  const where = r.countries && comp ? (comp.kind === "country" ? countryName(comp.country ?? comp.code, lng) : compFullName(comp, t)) : null;
  return (
    <ResultCard
      title={popTitle(p, t)}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary">{t("ancestry.kind.population")}</Badge>
          <AreaTag code={p.continent} onFollow={onFollow} />
          {p.mixed && <Badge variant="outline">{t("ancestry.mixed_tag")}</Badge>}
        </>
      }
      subtitle={
        <span className="text-muted-foreground">
          {where ?? (p.component ? compName(p.component, t) : t(`ancestry.continent.${p.continent}`))} · {t("ancestry.people", { count: p.samples, n: formatNumber(p.samples, lng) })}
        </span>
      }
      headline={
        p.rank === 1 ? (
          t("ancestry.population_first", { total })
        ) : (
          <Tip text={t("ancestry.distance_tip")}>{t("ancestry.population_headline", { rank: p.rank, total, d: dec(p.distance) })}</Tip>
        )
      }
      rows={[]}
      details={
        <>
          <Reasons list={p.reasons} />
          {target && <ShowButton id={target} onShow={onShow} />}
          <AlsoIn genes={[p.continent]} current={tab} />
        </>
      }
    />
  );
}

/// Your mixture in one reference: a bar per component (per country in the reference by
/// country) with its 95 % interval.
function MixtureCard({ r }: { r: AncestryReference }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const byCountry = !!r.countries;
  const rows = React.useMemo(
    () =>
      byCountry
        ? presentCountries(r).map((k) => ({ name: countryName(k.code, lng), share: k.share, low: k.low, high: k.high, samples: k.samples, continent: k.continent }))
        : present(r).map((c) => ({ name: compName(c.code, t), share: c.share, low: c.low, high: c.high, samples: c.samples, continent: c.continent })),
    [r, byCountry, lng, t],
  );
  const top = rows[0];
  const build = React.useCallback(
    (c: ChartTheme) => {
      type Api = { value: (i: number) => number; coord: (v: number[]) => number[] };
      return {
        grid: { left: 190, right: 120, top: 8, bottom: 24 },
        tooltip: c.print ? undefined : { trigger: "item", confine: true, ...c.tooltip },
        xAxis: {
          type: "value",
          min: 0,
          max: 1,
          interval: 0.25,
          axisLabel: { color: c.muted, fontSize: 10, formatter: (v: number) => formatPercent(v, lng, 0) },
          axisLine: { show: false },
          axisTick: { show: false },
          splitLine: { lineStyle: { color: c.axis } },
        },
        yAxis: [
          {
            type: "category",
            inverse: true,
            data: rows.map((x) => x.name),
            axisLabel: { color: c.text, fontSize: 11, width: 180, overflow: "truncate" },
            axisLine: { show: false },
            axisTick: { show: false },
          },
          {
            type: "category",
            inverse: true,
            position: "right",
            data: rows.map((x) => shareText(x, lng)),
            axisLabel: { color: c.muted, fontSize: 10 },
            axisLine: { show: false },
            axisTick: { show: false },
          },
        ],
        series: [
          {
            type: "bar",
            barWidth: 14,
            data: rows.map((x) => ({ value: x.share, itemStyle: { color: colour(x.continent) } })),
            tooltip: {
              formatter: (x: { dataIndex: number }) => {
                const p = rows[x.dataIndex];
                return tooltipHtml(p.name, [
                  [t("ancestry.col.share"), formatPercent(p.share, lng, 1)],
                  [t("ancestry.col.interval"), `${formatPercent(p.low, lng, 1)} – ${formatPercent(p.high, lng, 1)}`],
                  [t("ancestry.col.people"), formatNumber(p.samples, lng)],
                ]);
              },
            },
          },
          {
            type: "custom",
            silent: true,
            data: rows.map((x, i) => [i, x.low, x.high]),
            renderItem: (_: unknown, api: Api) => {
              const y = api.value(0);
              const p0 = api.coord([api.value(1), y]);
              const p1 = api.coord([api.value(2), y]);
              const h = 5;
              const style = { stroke: c.text, lineWidth: 1.2 };
              return {
                type: "group",
                children: [
                  { type: "line", shape: { x1: p0[0], y1: p0[1], x2: p1[0], y2: p1[1] }, style },
                  { type: "line", shape: { x1: p0[0], y1: p0[1] - h, x2: p0[0], y2: p0[1] + h }, style },
                  { type: "line", shape: { x1: p1[0], y1: p1[1] - h, x2: p1[0], y2: p1[1] + h }, style },
                ],
              };
            },
          },
        ],
      };
    },
    [rows, lng, t],
  );
  return (
    <Card className="print-break">
      <CardHeader className="pb-2">
        <CardTitle className="flex flex-wrap items-center gap-2">
          {t(byCountry ? "ancestry.mixture_title_ho" : "ancestry.mixture_title", { base: TAB_NAME[r.tab] ?? r.tab })}
          {r.sites > 0 && <InfoTip text={t("ancestry.interval_note")} />}
          {top && <Badge variant="secondary">{t("ancestry.mostly", { name: top.name, pct: pct(top.share, lng) })}</Badge>}
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        {r.sites > 0 ? (
          <>
            <p>
              {t(byCountry ? "ancestry.mixture_desc_ho" : "ancestry.mixture_desc", {
                n: formatNumber(r.sites, lng),
                kb: formatNumber(r.spacing / 1000, lng),
                on_chromosomes: t("ancestry.on_chromosomes", { count: r.chromosomes }),
                people: formatNumber(r.people, lng),
                pops: formatNumber((r.populations ?? []).length, lng),
                countries: formatNumber((r.countries ?? []).length, lng),
              })}
            </p>
            <p className="text-xs">
              {continents(r)
                .map((a) => `${t(`ancestry.continent.${a.code}`)} ${pct(a.share, lng)}`)
                .join(" · ")}
            </p>
            {byCountry && worldRegions(r).length > 0 && (
              <p className="text-xs">
                <span className="font-medium">{t("ancestry.by_zone")}</span>{" "}
                {worldRegions(r)
                  .map((a) => `${t(`world_region.${a.code}`)} ${pct(a.share, lng)}`)
                  .join(" · ")}
              </p>
            )}
            {rows.length > 0 && <EChart build={build} height={rows.length * 28 + 32} label={t("ancestry.chart_label")} className="max-w-3xl" />}
            <p className="print-only text-xs text-muted-foreground">{t("ancestry.interval_note")}</p>
            {r.deduced_sites > 0 && <p className="text-xs text-muted-foreground">{t("ancestry.deduced_sites", { n: formatNumber(r.deduced_sites, lng) })}</p>}
          </>
        ) : (
          <p>{t("ancestry.no_sites")}</p>
        )}
      </CardContent>
    </Card>
  );
}

function CoverageTable({ report }: { report: AncestryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs">
        <thead>
          <tr className="text-left text-muted-foreground">
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.base")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.positions")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.deduced")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.chromosomes")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.people")}</th>
            <th className="py-1 pr-3 font-normal">{t("ancestry.col.populations")}</th>
          </tr>
        </thead>
        <tbody>
          {(report.references ?? []).map((r) => (
            <tr key={r.tab} className="border-t">
              <td className="py-1 pr-3">{TAB_NAME[r.tab] ?? r.tab}</td>
              <td className="py-1 pr-3">{formatNumber(r.sites, lng)}</td>
              <td className="py-1 pr-3">{formatNumber(r.deduced_sites, lng)}</td>
              <td className="py-1 pr-3">{r.chromosomes}</td>
              <td className="py-1 pr-3">{formatNumber(r.people, lng)}</td>
              <td className="py-1 pr-3">{formatNumber((r.populations ?? []).length, lng)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/// Reference by country: the countries it has, those it does not, and the peoples left out.
function CountryCoverage({ r, title }: { r: AncestryReference; title?: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const without = countriesWithout(r, countryShapes(), lng);
  const comps = r.components ?? [];
  // Countries represented only by peoples living among others (no general population).
  const onlyPeoples = (r.countries ?? []).filter((k) => k.components.every((code) => comps.find((c) => c.code === code)?.kind === "people"));
  // A country that has regions in the reference: its people of no region were too few.
  const has = new Set((r.countries ?? []).map((k) => k.code));
  const fewName = (f: { code: string; country: string }) =>
    isCountryCode(f.code) ? (has.has(f.code) ? t("ancestry.ho_rest", { country: countryName(f.code, lng) }) : countryName(f.code, lng)) : `${compName(f.code, t)} (${countryName(f.country, lng)})`;
  const few = (r.few ?? []).map((f) => `${fewName(f)}: ${formatNumber(f.people, lng)}`);
  return (
    <div className="space-y-2">
      <p className="font-medium">{title ?? t("ancestry.ho_coverage_title")}</p>
      <p>{t("ancestry.ho_coverage_body", { countries: formatNumber((r.countries ?? []).length, lng), people: formatNumber(r.people, lng) })}</p>
      <p>{t("ancestry.ho_without_intro")}</p>
      <ul className="list-disc space-y-1 pl-5">
        {MAP_CONTINENTS.filter((k) => without[k]?.length).map((k) => (
          <li key={k}>
            <span className="font-medium">{t(`ancestry.map_continent.${k}`)}:</span> {without[k].join(", ")}
          </li>
        ))}
      </ul>
      {onlyPeoples.length > 0 && (
        <p>
          {t("ancestry.ho_only_peoples")}{" "}
          {onlyPeoples
            .map((k) => `${countryName(k.code, lng)} (${k.components.map((code) => compName(code, t)).join(", ")})`)
            .join("; ")}
        </p>
      )}
      {few.length > 0 && (
        <p>
          {t("ancestry.ho_few", { min: 5 })} {few.join("; ")}.
        </p>
      )}
      <p>{t("ancestry.ho_minimum")}</p>
    </div>
  );
}

/// Every population of a reference, the most alike first (printed report).
/// `limit`: rows printed (the printed report keeps the closest ones and counts the rest, as in
/// Ancient populations); on screen, all of them.
function PopulationTable({ r, limit }: { r: AncestryReference; limit?: number }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const dec = (x: number) => new Intl.NumberFormat(lng, { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(x);
  const all = r.populations ?? [];
  const shown = limit === undefined ? all : all.slice(0, limit);
  const more = all.length - shown.length;
  return (
    <>
    <table className="w-full text-xs">
      <thead>
        <tr className="text-left text-muted-foreground">
          <th className="py-1 pr-3 font-normal">#</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.population")}</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.component")}</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.people")}</th>
          <th className="py-1 pr-3 font-normal">{t("ancestry.col.distance")}</th>
        </tr>
      </thead>
      <tbody>
        {shown.map((p) => (
          <tr key={p.code} className="border-t">
            <td className="py-0.5 pr-3">{p.rank}</td>
            <td className="py-0.5 pr-3">{popTitle(p, t)}</td>
            <td className="py-0.5 pr-3">{p.component ? compName(p.component, t) : "—"}</td>
            <td className="py-0.5 pr-3">{formatNumber(p.samples, lng)}</td>
            <td className="py-0.5 pr-3">{dec(p.distance)}</td>
          </tr>
        ))}
      </tbody>
    </table>
    {more > 0 && <p className="text-xs text-muted-foreground">{t("analysis.print_more", { count: more, n: formatNumber(more, lng) })}</p>}
    </>
  );
}

/// The whole analysis, reference by reference and level by level, for printing or PDF.
function AncestryPrint({ report }: { report: AncestryReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  return (
    <div className="print-only space-y-4">
      {TABS.map((tab) => {
        const r = (report.references ?? []).find((x) => x.tab === tab);
        return (
          <section key={tab} className="space-y-3 pt-4">
            <h2 className="border-b pb-1 text-xl font-semibold">{TAB_NAME[tab]}</h2>
            <p className="text-sm">{t(`ancestry.tab.${tab}`)}</p>
            {!r ? (
              <p className="text-sm text-muted-foreground">{t("ancestry.missing_base", { name: t(`base_name.${TAB_BASE[tab]}`) })}</p>
            ) : (
              <>
                {r.countries ? (
                  <>
                    <Globe points={hoPoints(r, t, lng)} choropleth={countryMap(r, t, lng)} height={420} />
                    <MapLegend />
                    {r.ebc && <JointNote r={r} />}
                  </>
                ) : (
                  <Globe points={globePoints(r, t, lng)} height={420} />
                )}
                <MixtureCard r={r} />
                {items(r).some((x) => x.kind === "population") && <p className="text-xs text-muted-foreground">{t("ancestry.distance_help")}</p>}
                {RELIABILITY.map((rel) => {
                  const list = items(r).filter((x) => itemReliability(x) === rel);
                  return (
                    <div key={rel} className="space-y-2">
                      <h3 className="text-base font-semibold">
                        {t(`reliability.${rel}`)} ({list.length})
                      </h3>
                      {list.length === 0 ? (
                        <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
                      ) : (
                        list.map((x) => <ItemCard key={key(x)} x={x} r={r} tab={tab} onFollow={() => {}} onShow={() => {}} />)
                      )}
                    </div>
                  );
                })}
                <h3 className="text-base font-semibold">{t("ancestry.all_populations")}</h3>
                <PopulationTable r={r} limit={PRINT_ROWS} />
                {r.countries && <CountryCoverage r={r} title={r.ebc ? t("ancestry.ebc.coverage_title") : undefined} />}
              </>
            )}
          </section>
        );
      })}
      <div className="print-break space-y-2 text-sm">
        <p>{t("ancestry.region_body")}</p>
        {(report.references ?? [])
          .filter((r) => r.tab === "ho")
          .flatMap((r) => notedCountries(r).map((k) => <p key={k.code}>{countryLine(r, k, t, lng)}</p>))}
      </div>
    </div>
  );
}
