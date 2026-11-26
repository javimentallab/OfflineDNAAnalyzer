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
import type { AncientPeopleFit, AncientPeopleInfo, AncientPeoples, AncientReport, Reliability } from "@/lib/api";
import type { ReferenceRegion } from "@/lib/worldRegions";
import { formatNumber, formatPercent } from "@/lib/utils";
import { Badge, Button, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty } from "@/components/Section";
import { EChart, tooltipHtml, type ChartTheme } from "@/components/EChart";
import { Globe, type GlobeArea } from "@/components/Globe";
import { worldRegion } from "@/lib/worldRegions";
import { ChoiceSelect, ChoiceTitle, WORLD, choiceOption, choiceTip } from "@/pages/AncientWorld";
import { useReferenceRegion } from "@/components/RegionSelect";

const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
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

/// The mixtures of a period ("all": those of every people at once, the usual ones), as a
/// report of their own. `old`: the report was saved before the periods; `none`: no people
/// is of that period.
export type PeriodPeoples = { p: AncientPeoples; count: number } | "old" | "none";

export function peoplesAt(p: AncientPeoples, period: string): PeriodPeoples {
  if (period === "all") return { p, count: 0 };
  if (!p.by_period) return "old";
  const e = p.by_period.find((x) => x.period === period);
  return e ? { p: { ...p, fits: e.fits, world: e.world ?? undefined }, count: e.peoples.length } : "none";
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

function peopleName(key: string, t: T): string {
  return t(`ancient.peoples.name.${key}`);
}

function pValue(p: number, lng: string): string {
  if (p < 1e-4) return `p < ${new Intl.NumberFormat(lng, { maximumFractionDigits: 4 }).format(0.0001)}`;
  return `p = ${new Intl.NumberFormat(lng, { maximumSignificantDigits: 2 }).format(p)}`;
}

function share(x: number, se: number | null, lng: string): string {
  return `${formatPercent(x, lng, 0)}${se !== null && se > 0 ? ` ± ${formatPercent(se, lng, 0)}` : ""}`;
}

function list(items: string[], lng: string): string {
  try {
    return new Intl.ListFormat(lng, { type: "conjunction" }).format(items);
  } catch {
    return items.join(", ");
  }
}

/// "Your DNA looks like a mixture of 40 % Celtiberians, 25 % Romans…".
function headline(f: AncientPeopleFit, t: T, lng: string, period?: string): string {
  const text =
    f.parts.length === 1
      ? t("ancient.peoples.headline_single", { name: peopleName(f.parts[0].key, t) })
      : t("ancient.peoples.headline", { list: list(f.parts.map((p) => t("ancient.peoples.share_of", { pct: formatPercent(p.share, lng, 0), name: peopleName(p.key, t) })), lng) });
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
  zone,
  onZone,
  yours,
}: {
  a: AncientReport;
  /// The period chosen above the tabs ("all" or a key of the periods).
  period: string;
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
  React.useEffect(() => {
    if (fit?.parts.length) setLevel(fit.reliability);
  }, [fit]);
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
  const picker = <ChoiceSelect label={t("ancient.peoples.zone_label")} value={shownZone} options={options} onChange={onZone} />;
  const withPeoples = (a.peoples?.by_period ?? []).map((e) => t(`ancient.period.${e.period}`));
  return (
    <div className="space-y-3">
      {!a.peoples && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.old_report")}</p>}
      {at === "old" && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.period_old_report")}</p>}
      {at === "none" && (
        <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.period_none", { period: t(`ancient.period.${period}`), list: list(withPeoples, lng) })}</p>
      )}
      {p && !fit && <p className="rounded-lg border p-3 text-sm text-muted-foreground">{t("ancient.peoples.world_old_report")}</p>}
      {p && (
        <Tabs value={level} onValueChange={(v) => setLevel(v as Reliability)}>
          <TabsList>
            {RELIABILITY.map((r) => (
              <TabsTrigger key={r} value={r} tip={t(`tip.rel.ancient_peoples.${r}`)}>
                {t(`reliability.${r}`)} <Count n={shown?.reliability === r ? 1 : 0} />
              </TabsTrigger>
            ))}
          </TabsList>
          {RELIABILITY.map((r) => (
            <TabsContent key={r} value={r} className="space-y-3">
              {shown?.reliability === r ? (
                <>
                  <PeoplesGlobe f={shown} infos={p.peoples} />
                  {picker}
                  <PeopleCard f={shown} infos={p.peoples} period={inPeriod} />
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

/// A people with its tooltip: who they were, and the AADR people behind it.
function PeopleLabel({ k, info, children }: { k: string; info?: AncientPeopleInfo; children: React.ReactNode }) {
  const { t } = useTranslation();
  const tip = (
    <span className="block max-w-xs space-y-1">
      <span className="block">{t(`ancient.peoples.tip.${k}`)}</span>
      {info && <span className="block text-muted-foreground">{t("ancient.peoples.people_count", { count: info.people, used: info.used })}</span>}
    </span>
  );
  return <Tip text={tip}>{children}</Tip>;
}

export function PeopleCard({
  f,
  infos,
  compact = false,
  period,
}: {
  f: AncientPeopleFit;
  infos: AncientPeopleInfo[];
  compact?: boolean;
  /// The period of the mixture, when one is chosen, and how many of its peoples there are.
  period?: { period: string; count: number };
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const info = (k: string) => infos.find((x) => x.key === k);
  const colour = (i: number) => COLOURS[i % COLOURS.length];
  const deduced = f.snps_imputed * 2 > f.snps;
  const build = React.useCallback(
    (th: ChartTheme) => ({
      grid: { left: 8, right: 8, top: 8, bottom: 8 },
      tooltip: th.print ? undefined : { trigger: "item", confine: true, ...th.tooltip },
      xAxis: { type: "value", max: 1, show: false },
      yAxis: { type: "category", data: [""], show: false },
      series: f.parts.map((p, i) => ({
        name: peopleName(p.key, t),
        type: "bar",
        stack: "all",
        barWidth: 34,
        itemStyle: { color: colour(i) },
        label: { show: p.share >= 0.08, color: "#fff", fontSize: 12, fontWeight: 600, formatter: () => formatPercent(p.share, lng, 0) },
        data: [p.share],
        tooltip: { formatter: () => tooltipHtml(peopleName(p.key, t), [[t("ancient.share"), share(p.share, p.se, lng)]]) },
      })),
    }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [f, t, lng],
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
          {fitKey && <p className="text-sm">{t(`ancient.${fitKey}`, { p: pValue(f.p_value!, lng) })}</p>}
          <ul className="space-y-1 text-xs">
            {f.parts.map((p, i) => {
              const x = info(p.key);
              return (
                <li key={p.key} className="flex items-start gap-2">
                  <span className="mt-1 inline-block size-2.5 shrink-0 rounded-sm" style={{ background: colour(i) }} />
                  <span>
                    <PeopleLabel k={p.key} info={x}>
                      <span className="font-medium underline decoration-dotted underline-offset-2">{peopleName(p.key, t)}</span>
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
              <ul className="list-disc pl-5 text-muted-foreground">
                {f.alternatives.map((alt, i) => (
                  <li key={i}>
                    {list(
                      alt.parts.map((p) => `${formatPercent(p.share, lng, 0)} ${peopleName(p.key, t)}`),
                      lng,
                    )}{" "}
                    ({pValue(alt.p_value, lng)})
                  </li>
                ))}
              </ul>
            </div>
          )}
          {!compact && (
            <>
              <p className="text-xs text-muted-foreground">
                {t(world ? "ancient.peoples.candidates_world" : "ancient.peoples.candidates", { list: list(f.candidates.map((k) => peopleName(k, t)), lng), pool: f.pool?.length ?? 0 })}
                {f.missing.length > 0 && ` ${t("ancient.peoples.missing", { list: list(f.missing.map((k) => peopleName(k, t)), lng) })}`}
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
              <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
                {f.reasons.map((r) => (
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
export function PeoplesGlobe({ f, infos }: { f: AncientPeopleFit; infos: AncientPeopleInfo[] }) {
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
            label: `${peopleName(p.key, t)}: ${share(p.share, p.se, lng)}`,
          },
        ];
      }),
    [f, infos, t, lng],
  );
  const own = f.regions.map((r) => worldRegion(r)).find(Boolean);
  const first = infos.find((x) => x.key === f.parts[0]?.key);
  const center: [number, number] = own ? [own.lon, own.lat] : first?.lon != null && first.lat != null ? [first.lon, first.lat] : [10, 40];
  return (
    <figure className="space-y-2">
      <Globe areas={areas} selectedId={selected} onSelect={setSelected} height={440} center={center} />
      <figcaption className="flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {f.parts.map((p, i) => (
          <span key={p.key} className="inline-flex items-center gap-1">
            <span className="inline-block size-2.5 rounded-sm" style={{ background: COLOURS[i % COLOURS.length], opacity: 0.4 + 0.6 * p.share }} />
            {peopleName(p.key, t)} {formatPercent(p.share, lng, 0)}
          </span>
        ))}
        <span>{t("ancient.peoples.globe_help")}</span>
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
            list: list(
              few.map((x) => `${peopleName(x.key, t)} (${formatNumber(x.people, lng)})`),
              lng,
            ),
          })}
        </li>
      )}
      {p.world && p.world.pool && <li>{t("ancient.peoples.coverage_world", { pool: p.world.pool.length, cand: p.world.candidates.length })}</li>}
      <li>{t("ancient.peoples.coverage_no_area", { list: list(NO_AREA.map((r) => t(`world_region.${r}`)), lng) })}</li>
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
  const line = (f: AncientPeopleFit) =>
    f.parts.length > 0
      ? `${list(
          f.parts.map((x) => `${formatPercent(x.share, lng, 0)} ${peopleName(x.key, t)}`),
          lng,
        )} (${pValue(f.p_value ?? 0, lng)}, ${t(`reliability.${f.reliability}`)})`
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
        RELIABILITY.map((r) => (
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
          <ul className="list-disc space-y-0.5 pl-5 text-xs">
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
          <ul className="list-disc space-y-0.5 pl-5 text-xs">
            {periods.map(({ period, f }) => (
              <li key={period}>
                <span className="font-medium">
                  {t(`ancient.period.${period}`)} ({t(`ancient.peoples.area.${f.id}`)})
                </span>
                : {line(f)}
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
