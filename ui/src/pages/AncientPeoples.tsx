// Peoples of history (tab of Ancient populations): your DNA as a mixture of the peoples of the
// Iron Age to the Middle Ages (Celtiberians, Romans, Visigoths…; the Maya, the Xiongnu, the
// Swahili… elsewhere), fitted with qpAdm by rotation (see crates/dna-ancient/src/peoples.rs and
// world_model.rs). The mixture of the whole world (all the peoples at once, the program's own) is
// shown until the user chooses one part of the world with the selector under the globe (see
// AncientWorld.tsx); your region from Ancestry only marks its option.
// On the globe, shown above the card, the zone of each people you get a share of (where its
// ancient people were found) is filled, stronger the larger the share.
// Inside the tab, the usual row Fiable / Con dudas / Poco fiable: the level of the fit.
// Reports saved before this tab have no `peoples`: the tab says to analyse again.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { openUrl } from "@tauri-apps/plugin-opener";
import { geoArea } from "d3-geo";
import { ExternalLink } from "lucide-react";
import type { AncientPeopleFit, AncientPeopleInfo, AncientPeoples, AncientPeriodPeoples, AncientReport, Reliability } from "@/lib/api";
import { RELIABILITY_LEVELS } from "@/lib/api";
import type { ReferenceRegion } from "@/lib/worldRegions";
import { formatList, formatNumber, formatPercent, formatPValue } from "@/lib/utils";
import { Badge, Button, InfoTip, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty } from "@/components/Section";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArea } from "@/components/Globe";
import { worldRegion } from "@/lib/worldRegions";
import { ChoiceRow, ChoiceSelect, ChoiceTitle, WORLD, choiceOption, choiceTip, fitReasons } from "@/pages/AncientWorld";
import { useReferenceRegion } from "@/components/RegionSelect";

/// Colours of the peoples of a model, largest share first.
const COLOURS = ["#ea580c", "#2563eb", "#16a34a", "#9333ea", "#dc2626", "#0d9488"];
/// Harney et al. 2021, on how qpAdm performs, rotation included.
const HARNEY = "10.1093/genetics/iyaa045";
/// Parts of the world without a published model to take the outgroups from.
const NO_AREA = ["caucasus", "north_africa", "west_central_africa"];

type T = (k: string, o?: Record<string, unknown>) => string;

/// The part of the world chosen: the whole world (the default) or one of the areas.
export function chosenPeoples(p: AncientPeoples | undefined, zone: string): AncientPeopleFit | null {
  if (!p) return null;
  return zone === WORLD ? (p.world ?? null) : (p.fits.find((f) => f.id === zone) ?? null);
}

/// The mixtures of an era ("all": those of every people at once, the usual ones), as a report
/// of their own, with the peoples as found in that era (their zones, dates and labels). `old`:
/// the report was saved before the eras (or with the first mixtures by period, without the
/// peoples of each era); `none`: the period chosen is not one of the eras.
export type PeriodPeoples = { p: AncientPeoples; count: number } | "old" | "none";

export function peoplesAt(p: AncientPeoples, period: string): PeriodPeoples {
  if (period === "all") return { p, count: 0 };
  if (!p.by_period || p.by_period.some((e) => !e.infos)) return "old";
  const e = p.by_period.find((x) => x.period === period);
  return e ? { p: { ...p, fits: e.fits, world: e.world ?? undefined, peoples: e.infos ?? [] }, count: e.peoples.length } : "none";
}

/// The eras in which a people has a mixture of its own (for its tooltip).
function erasOf(key: string, eras: AncientPeriodPeoples[] | undefined): string[] {
  return (eras ?? []).filter((e) => e.peoples.includes(key)).map((e) => e.period);
}

/// The zone shown in a period: the one chosen if the period has peoples there, otherwise the
/// whole world.
export function zoneIn(p: AncientPeoples, zone: string): string {
  return zone === WORLD || p.fits.some((f) => f.id === zone && f.candidates.length > 0) ? zone : WORLD;
}

/// The fit of the tab for its count: that of the period and part of the world chosen.
export function shownPeoples(p: AncientPeoples | undefined, period: string, zone: string): AncientPeopleFit | null {
  if (!p) return null;
  const at = peoplesAt(p, period);
  return typeof at === "string" ? null : chosenPeoples(at.p, zoneIn(at.p, zone));
}

/// Results of the tab for its count: the model shown, if any.
export function peoplesCount(fit: AncientPeopleFit | null): number {
  return fit && fit.parts.length > 0 ? 1 : 0;
}

/// The name of a people; in an era, its name then when it has one (the Gauls of Roman times
/// are Gallo-Romans).
function peopleName(key: string, t: T, era?: string): string {
  const name = t(`ancient.peoples.name.${key}`);
  return era ? t(`ancient.peoples.era_name.${key}.${era}`, { defaultValue: name }) : name;
}

function share(x: number, se: number | null, lng: string): string {
  return `${formatPercent(x, lng, 0)}${se !== null && se > 0 ? ` ± ${formatPercent(se, lng, 0)}` : ""}`;
}

/// "Your DNA looks like a mixture of 40 % Celtiberians, 25 % Romans…".
function headline(f: AncientPeopleFit, t: T, lng: string, period?: string): string {
  const text =
    f.parts.length === 1
      ? t("ancient.peoples.headline_single", { name: peopleName(f.parts[0].key, t, period) })
      : t("ancient.peoples.headline", { list: formatList(f.parts.map((p) => t("ancient.peoples.share_of", { pct: formatPercent(p.share, lng, 0), name: peopleName(p.key, t, period) })), lng) });
  // In a period: "Iron Age: your DNA looks like…".
  return period ? t("ancient.peoples.headline_period", { period: t(`ancient.period.${period}`), text }) : text;
}

/// The zone of a people, wound the way the globe fills its inside.
function zone(info: AncientPeopleInfo): GeoJSON.Feature<GeoJSON.Polygon> | null {
  if (info.area.length < 4) return null;
  const f: GeoJSON.Feature<GeoJSON.Polygon> = { type: "Feature", properties: {}, geometry: { type: "Polygon", coordinates: [info.area] } };
  if (geoArea(f) > 2 * Math.PI) f.geometry.coordinates = [[...info.area].reverse()];
  return f;
}

/// The tab: the usual row Fiable / Con dudas / Poco fiable, and in the level of the fit the
/// globe, then the selector of the part of the world and then its card. Where the fit is not,
/// the selector goes first.
export function PeoplesTab({
  a,
  period,
  periodPicker,
  zone,
  onZone,
  yours,
}: {
  a: AncientReport;
  /// The period chosen ("all" or a key of the periods) and its selector, shown next to the zone.
  period: string;
  periodPicker: React.ReactNode;
  zone: string;
  onZone: (z: string) => void;
  yours: ReferenceRegion | null;
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const at = a.peoples ? peoplesAt(a.peoples, period) : null;
  const p = at && typeof at !== "string" ? at.p : undefined;
  const shownZone = p ? zoneIn(p, zone) : zone;
  const fit = chosenPeoples(p, shownZone);
  const shown = fit && fit.parts.length > 0 ? fit : null;
  const inPeriod = period !== "all" && at && typeof at !== "string" ? { period, count: at.count } : undefined;
  const [level, setLevel] = React.useState<Reliability>(shown ? shown.reliability : "good");
  // The level of what is shown opens, also when another part of the world or period is chosen.
  // During the render, not in an effect after it, which would first draw the level left open
  // without the globe and the card (the scroll is kept by `keepScroll` in Ancient.tsx).
  const [seenFit, setSeenFit] = React.useState(fit);
  if (seenFit !== fit) {
    setSeenFit(fit);
    if (fit?.parts.length && fit.reliability !== level) setLevel(fit.reliability);
  }
  const options = React.useMemo(
    () => [
      choiceOption(t, lng, { kind: "zone", value: WORLD, name: t("ancient.peoples.area.world"), paper: "", regions: [], auto: yours }),
      // In a period, only the parts of the world that have peoples of it.
      ...(p?.fits ?? [])
        .filter((f) => period === "all" || f.candidates.length > 0)
        .map((f) => choiceOption(t, lng, { kind: "zone", value: f.id, name: t(`ancient.peoples.area.${f.id}`), paper: f.paper, regions: f.regions, auto: yours })),
    ],
    [p, period, yours, t, lng],
  );
  const picker = (
    <ChoiceRow>
      <ChoiceSelect label={t("ancient.peoples.zone_label")} value={shownZone} options={options} onChange={onZone} />
      {periodPicker}
    </ChoiceRow>
  );
  const withPeoples = (a.peoples?.by_period ?? []).map((e) => t(`ancient.period.${e.period}`));
  // The mixtures of every era, for the tooltips (not those of reports saved before the eras).
  const eras = a.peoples && peoplesAt(a.peoples, "roman") !== "old" ? a.peoples.by_period : undefined;
  return (
    <div className="space-y-3">
      {!a.peoples && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.old_report")}</p>}
      {at === "old" && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.period_old_report")}</p>}
      {at === "none" && (
        <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.period_none", { period: t(`ancient.period.${period}`), list: formatList(withPeoples, lng) })}</p>
      )}
      {p && !fit && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.world_old_report")}</p>}
      {/* The zone chosen has no peoples in this era: the world is shown, and said (it changed
          silently, 9-dic); the zone comes back with another era. */}
      {p && shownZone !== zone && (
        <p className="no-print rounded-lg border border-amber-500/50 bg-amber-500/10 p-3 text-sm">
          {t("ancient.peoples.zone_not_in_period", { zone: t(`ancient.peoples.area.${zone}`), period: t(`ancient.period.${period}`) })}
        </p>
      )}
      {p && (
        <Tabs value={level} onValueChange={(v) => setLevel(v as Reliability)}>
          <TabsList>
            {RELIABILITY_LEVELS.map((r) => (
              <TabsTrigger key={r} value={r} tip={t(`tip.rel.ancient_peoples.${r}`)}>
                {t(`reliability.${r}`)} <Count n={shown?.reliability === r ? 1 : 0} />
              </TabsTrigger>
            ))}
          </TabsList>
          {RELIABILITY_LEVELS.map((r) => (
            <TabsContent key={r} value={r} className="space-y-3">
              {shown?.reliability === r ? (
                <>
                  {picker}
                  <PeoplesGlobe f={shown} infos={p.peoples} era={inPeriod?.period} />
                  <PeopleCard f={shown} infos={p.peoples} period={inPeriod} eras={eras} />
                </>
              ) : (
                <>
                  {picker}
                  <Empty />
                  {fit && fit.parts.length === 0 && <p className="text-sm text-muted-foreground">{t(`ancient.peoples.unfitted`, { area: t(`ancient.peoples.area.${fit.id}`) })}</p>}
                </>
              )}
            </TabsContent>
          ))}
        </Tabs>
      )}
    </div>
  );
}

/// A people with its tooltip: who they were, the AADR people behind it (those of the era, in
/// one era) and the eras in which it has a mixture of its own.
function PeopleLabel({ k, info, eras, children }: { k: string; info?: AncientPeopleInfo; eras: string[]; children: React.ReactNode }) {
  const { t, i18n } = useTranslation();
  const tip = (
    <span className="block max-w-xs space-y-1">
      <span className="block">{t(`ancient.peoples.tip.${k}`)}</span>
      {info && <span className="block text-muted-foreground">{t("ancient.peoples.people_count", { count: info.people, used: info.used })}</span>}
      {eras.length > 0 && (
        <span className="block text-muted-foreground">
          {t("ancient.peoples.in_eras", {
            list: formatList(
              eras.map((e) => t(`ancient.period.${e}`)),
              i18n.language,
            ),
          })}
        </span>
      )}
    </span>
  );
  return <Tip text={tip}>{children}</Tip>;
}

export function PeopleCard({
  f,
  infos,
  compact = false,
  period,
  eras,
}: {
  f: AncientPeopleFit;
  infos: AncientPeopleInfo[];
  compact?: boolean;
  /// The era of the mixture, when one is chosen, and how many of its peoples there are.
  period?: { period: string; count: number };
  /// The mixtures of every era, for the tooltips (in which eras each people is).
  eras?: AncientPeriodPeoples[];
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const info = (k: string) => infos.find((x) => x.key === k);
  const era = period?.period;
  const colour = (i: number) => COLOURS[i % COLOURS.length];
  const deduced = f.snps_imputed * 2 > f.snps;
  const build = React.useCallback(
    (th: ChartTheme) => ({
      grid: { left: 8, right: 8, top: 8, bottom: 8 },
      tooltip: th.print ? undefined : { trigger: "item", confine: true, ...th.tooltip },
      xAxis: { type: "value", max: 1, show: false },
      yAxis: { type: "category", data: [""], show: false },
      series: f.parts.map((p, i) => ({
        name: peopleName(p.key, t, era),
        type: "bar",
        stack: "all",
        barWidth: 34,
        itemStyle: { color: colour(i) },
        label: { show: p.share >= 0.08, color: "#fff", fontSize: 12, fontWeight: 600, formatter: () => formatPercent(p.share, lng, 0) },
        data: [p.share],
        tooltip: { formatter: () => tooltipHtml(peopleName(p.key, t, era), [[t("ancient.share"), share(p.share, p.se, lng)]]) },
      })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [f, t, lng, era],
  );
  const fitKey = f.p_value === null ? null : f.p_value >= 0.05 ? "fit_good" : f.p_value >= 0.01 ? "fit_barely" : "fit_bad";
  const { auto } = useReferenceRegion();
  const world = f.id === WORLD;
  const tip = choiceTip(t, lng, { kind: "zone", world, paper: f.paper, regions: f.regions, auto });
  return (
    <ResultCard
      title={<ChoiceTitle tip={tip}>{t("ancient.peoples.card_title", { area: t(`ancient.peoples.area.${f.id}`) })}</ChoiceTitle>}
      badges={
        <>
          <ReliabilityBadge r={f.reliability} />
          {period && (
            <Badge variant="secondary" tip={t("tip.ancient_peoples_period", { count: period.count, period: t(`ancient.period.${period.period}`) })}>
              {t(`ancient.period.${period.period}`)}
            </Badge>
          )}
          <Badge variant="outline" tip={t("tip.ancient_peoples_approximate")}>
            {t("ancient.approximate")}
          </Badge>
          {deduced && (
            <Badge variant="poor" tip={t("tip.deduced")}>
              {t("health.deduced")}
            </Badge>
          )}
        </>
      }
      subtitle={t(world ? "ancient.peoples.card_sub_world" : "ancient.peoples.card_sub", { paper: f.paper, snps: formatNumber(f.snps, lng) })}
      headline={headline(f, t, lng, period?.period)}
      rows={[]}
      details={
        <>
          <EChart build={build} height={56} label={t("ancient.peoples.tab")} className="max-w-3xl" />
          {fitKey && <p className="text-sm">{t(`ancient.${fitKey}`, { p: formatPValue(f.p_value!, lng) })}</p>}
          <ul className="space-y-1 text-xs">
            {f.parts.map((p, i) => {
              const x = info(p.key);
              return (
                <li key={p.key} className="flex items-start gap-2">
                  <span className="mt-1 inline-block size-2.5 shrink-0 rounded-sm" style={{ background: colour(i) }} />
                  <span>
                    <PeopleLabel k={p.key} info={x} eras={erasOf(p.key, eras)}>
                      <span className="font-medium underline decoration-dotted underline-offset-2">{peopleName(p.key, t, era)}</span>
                    </PeopleLabel>
                    <span className="font-medium">: {share(p.share, p.se, lng)}</span>
                    {!compact && x && <span className="text-muted-foreground"> {t("ancient.peoples.groups", { count: x.used, groups: x.groups.join(", ") })}</span>}
                  </span>
                </li>
              );
            })}
          </ul>
          {f.alternatives.length > 0 && (
            <div className="space-y-0.5 text-xs">
              <p className="font-medium">{t("ancient.peoples.alternatives", { count: f.fitting - 1 })}</p>
              <ul className="list-disc ps-5 text-muted-foreground">
                {f.alternatives.map((alt, i) => (
                  <li key={i}>
                    {formatList(
                      alt.parts.map((p) => `${formatPercent(p.share, lng, 0)} ${peopleName(p.key, t, era)}`),
                      lng,
                    )}{" "}
                    ({formatPValue(alt.p_value, lng)})
                  </li>
                ))}
              </ul>
            </div>
          )}
          {!compact && (
            <>
              <p className="text-xs text-muted-foreground">
                {t(world ? "ancient.peoples.candidates_world" : "ancient.peoples.candidates", { list: formatList(f.candidates.map((k) => peopleName(k, t, era)), lng), pool: f.pool?.length ?? 0 })}
                {f.missing.length > 0 && ` ${t("ancient.peoples.missing", { list: formatList(f.missing.map((k) => peopleName(k, t, era)), lng) })}`}
              </p>
              <p className="text-xs text-muted-foreground">
                {t(world ? "ancient.peoples.method_world" : "ancient.peoples.method", {
                  tried: formatNumber(f.tried, lng),
                  blocks: formatNumber(f.blocks, lng),
                  count: f.right.length,
                  right: f.right.join("; "),
                  paper: f.paper,
                  pool: f.pool?.length ?? 0,
                  cand: f.candidates.length,
                })}
              </p>
              <ul className="list-disc space-y-0.5 ps-5 text-xs text-muted-foreground">
                {fitReasons(f.reasons).map((r) => (
                  <li key={r}>{t(`ancient.reason.${r}`)}</li>
                ))}
              </ul>
              <div className="no-print flex flex-wrap gap-x-3">
                <Button variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(`https://doi.org/${HARNEY}`)}>
                  <ExternalLink /> {t("ancient.peoples.open_method")}
                </Button>
                {!world && (
                  <Button variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(`https://doi.org/${f.doi}`)}>
                    <ExternalLink /> {t("ancient.peoples.open_paper")}
                  </Button>
                )}
              </div>
              <p className="print-only text-xs">
                https://doi.org/{HARNEY}
                {!world && ` · https://doi.org/${f.doi}`}
              </p>
            </>
          )}
        </>
      }
    />
  );
}

/// The globe: the zone of each people of the model filled, stronger the larger its share,
/// with its name and share on hover.
export function PeoplesGlobe({ f, infos, era }: { f: AncientPeopleFit; infos: AncientPeopleInfo[]; era?: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const [selected, setSelected] = React.useState<string | null>(null);
  const areas: GlobeArea[] = React.useMemo(
    () =>
      f.parts.flatMap((p, i) => {
        const info = infos.find((x) => x.key === p.key);
        const geo = info ? zone(info) : null;
        if (!geo) return [];
        return [
          {
            id: p.key,
            geojson: geo,
            color: COLOURS[i % COLOURS.length],
            opacity: 0.12 + 0.6 * Math.min(1, p.share),
            label: `${peopleName(p.key, t, era)}: ${share(p.share, p.se, lng)}`,
          },
        ];
      }),
    [f, infos, t, lng, era],
  );
  const own = f.regions.map((r) => worldRegion(r)).find(Boolean);
  const first = infos.find((x) => x.key === f.parts[0]?.key);
  const center: [number, number] = own ? [own.lon, own.lat] : first?.lon != null && first.lat != null ? [first.lon, first.lat] : [10, 40];
  return (
    <figure className="space-y-2">
      <Globe areas={areas} selectedId={selected} onSelect={setSelected} height={440} center={center} />
      <figcaption className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {f.parts.map((p, i) => (
          <span key={p.key} className="inline-flex items-center gap-1">
            <span className="inline-block size-2.5 rounded-sm" style={{ background: COLOURS[i % COLOURS.length], opacity: 0.4 + 0.6 * p.share }} />
            {peopleName(p.key, t, era)} {formatPercent(p.share, lng, 0)}
          </span>
        ))}
        {/* What the zones and their colour mean: on hover; on paper, in full. */}
        <InfoTip text={t("ancient.peoples.globe_help")} />
        <span className="print-only">{t("ancient.peoples.globe_help")}</span>
      </figcaption>
    </figure>
  );
}

/// For the coverage fold: peoples left out for lack of people, and parts of the world
/// without shares.
export function PeoplesCoverage({ p }: { p: AncientPeoples | undefined }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  if (!p) return null;
  const few = p.peoples.filter((x) => x.used === 0);
  return (
    <>
      <li>{t("ancient.peoples.coverage", { count: p.peoples.length - few.length, min: p.min_people })}</li>
      {few.length > 0 && (
        <li>
          {t("ancient.peoples.coverage_scarce", {
            min: p.min_people,
            list: formatList(
              few.map((x) => `${peopleName(x.key, t)} (${formatNumber(x.people, lng)})`),
              lng,
            ),
          })}
        </li>
      )}
      {p.world && p.world.pool && <li>{t("ancient.peoples.coverage_world", { pool: p.world.pool.length, cand: p.world.candidates.length })}</li>}
      <li>{t("ancient.peoples.coverage_no_area", { list: formatList(NO_AREA.map((r) => t(`world_region.${r}`)), lng) })}</li>
      {p.fits
        .filter((f) => f.parts.length === 0)
        .map((f) => (
          <li key={f.id}>{t("ancient.peoples.coverage_unfitted", { area: t(`ancient.peoples.area.${f.id}`) })}</li>
        ))}
    </>
  );
}

/// The tab on paper: the part of the world chosen in its level, with its map, and every other
/// one (the world mixture included) in one line.
export function PeoplesPrint({ a, fit, zone }: { a: AncientReport; fit: AncientPeopleFit | null; zone: string }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const p = a.peoples;
  const shown = fit && fit.parts.length > 0 ? fit : null;
  const line = (f: AncientPeopleFit, era?: string) =>
    f.parts.length > 0
      ? `${formatList(
          f.parts.map((x) => `${formatPercent(x.share, lng, 0)} ${peopleName(x.key, t, era)}`),
          lng,
        )} (${f.p_value === null ? "" : `${formatPValue(f.p_value, lng)}, `}${t(`reliability.${f.reliability}`)})`
      : t("ancient.peoples.unfitted_short");
  // Period by period, the part of the world chosen (or the whole world if it has no peoples of that period).
  const periods = (p?.by_period ?? []).flatMap((e) => {
    const at = peoplesAt(p!, e.period);
    if (typeof at === "string") return [];
    const f = chosenPeoples(at.p, zoneIn(at.p, zone));
    return f ? [{ period: e.period, f }] : [];
  });
  return (
    <section className="print-only space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{t("ancient.peoples.tab")}</h2>
      {!p && <p className="text-sm text-muted-foreground">{t("ancient.peoples.old_report")}</p>}
      {p &&
        RELIABILITY_LEVELS.map((r) => (
          <div key={r} className="space-y-2">
            <h3 className="text-base font-semibold">
              {t(`reliability.${r}`)} ({shown?.reliability === r ? 1 : 0})
            </h3>
            {shown?.reliability === r ? (
              <>
                <PeoplesGlobe f={shown} infos={p.peoples} />
                <PeopleCard f={shown} infos={p.peoples} />
              </>
            ) : (
              <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
            )}
          </div>
        ))}
      {p && (
        <div className="space-y-1">
          <h3 className="text-base font-semibold">{t("ancient.peoples.other_areas")}</h3>
          <ul className="list-disc space-y-0.5 ps-5 text-xs">
            {[...(p.world ? [p.world] : []), ...p.fits]
              .filter((f) => f.id !== shown?.id)
              .map((f) => (
                <li key={f.id}>
                  <span className="font-medium">{t(`ancient.peoples.area.${f.id}`)}</span>: {line(f)}
                </li>
              ))}
          </ul>
        </div>
      )}
      {periods.length > 0 && (
        <div className="space-y-1">
          <h3 className="text-base font-semibold">{t("ancient.peoples.by_period")}</h3>
          <ul className="list-disc space-y-0.5 ps-5 text-xs">
            {periods.map(({ period, f }) => (
              <li key={period}>
                <span className="font-medium">
                  {t(`ancient.period.${period}`)} ({t(`ancient.peoples.area.${f.id}`)})
                </span>
                : {line(f, period)}
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
