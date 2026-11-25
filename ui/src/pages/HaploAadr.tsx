// Haplogroups, AADR tab (base aadr_haplogroups): the ancient people of the Allen Ancient DNA
// Resource whose Y or mitochondrial haplogroup shares your branch, with place, date, period
// and culture, on a globe and in cards. One row of sub-tabs: Fiable / Con dudas / Poco
// fiable (how much of the branch you share; a provisional criterion, see the Rust module
// dna-haplo/src/ancient.rs). The line (mother's or father's) is a tag on the card.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { Crosshair, ExternalLink, MapPin } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { HaploAadrLine, HaploAadrPerson, HaploReport, Reliability } from "@/lib/api";
import { formatNumber } from "@/lib/utils";
import { useApp } from "@/state";
import { Badge, Button, Tabs, TabsContent, TabsList, TabsTrigger, Tip } from "@/components/ui";
import { AlsoIn, FollowContext, ReliabilityBadge, ResultCard } from "@/components/ResultCard";
import { Count, Empty, Hl, PagedList } from "@/components/Section";
import { Globe, type GlobePoint } from "@/components/Globe";
import { BaseCard } from "@/pages/Bases";
import { calendar, cultureLabel, useCountryName } from "@/pages/Ancient";

export const AADR_TAB = "aadr";
export const AADR_BASE = "aadr_haplogroups";
const RELIABILITY: Reliability[] = ["good", "fair", "poor"];
type Line = "mt" | "y";
const COLOUR: Record<Line, string> = { mt: "#be185d", y: "#1d4ed8" };

/// A person with the line they share with you.
type Item = HaploAadrPerson & { line: Line };

function items(report: HaploReport): Item[] {
  const a = report.aadr;
  if (!a) return [];
  const all: Item[] = [...a.y.people.map((p) => ({ ...p, line: "y" as Line })), ...a.mt.people.map((p) => ({ ...p, line: "mt" as Line }))];
  return all.sort((x, y) => x.steps - y.steps || (x.line === y.line ? 0 : x.line === "y" ? -1 : 1));
}

function matches(q: string, p: Item): boolean {
  if (!q) return true;
  return [p.haplogroup, p.branch, p.shared, p.group_id, p.locality, p.country, p.genetic_id, p.publication, ...p.cultures].some((x) => x.toLowerCase().includes(q));
}

/// A followed branch (`mt:<name>` or `y:<name>`) is the one you share, or theirs.
function followedBy(g: string | null, p: Item): boolean {
  return !g || g === `${p.line}:${p.shared}` || g === `${p.line}:${p.branch}`;
}

/// The people the tab shows with the search and the followed branch.
export function aadrShown(report: HaploReport, q: string, followed: string | null): Item[] {
  return items(report).filter((p) => followedBy(followed, p) && matches(q, p));
}

/// Whether the tab has something of a followed branch ("Also in").
export function aadrHas(report: HaploReport, g: string): boolean {
  return items(report).some((p) => followedBy(g, p));
}

function place(p: Item, country: (c: string | null, f: string) => string): string {
  return [p.locality, country(p.country_code, p.country)].filter(Boolean).join(", ");
}

/// The tab: what the base adds when it is missing; otherwise the globe and the people by level.
export function AadrTab({ report, query, followed }: { report: HaploReport; query: string; followed: string | null }) {
  const { t } = useTranslation();
  const { bases } = useApp();
  const base = bases.find((b) => b.source.id === AADR_BASE);
  const shown = React.useMemo(() => aadrShown(report, query, followed), [report, query, followed]);
  const a = report.aadr;
  if (!a) {
    return (
      <div className="space-y-3">
        <p className="text-sm text-muted-foreground">{t("base_tab.aadr_haplogroups")}</p>
        {base?.current ? <p className="text-sm">{t("haplo_aadr.old_report")}</p> : <p className="text-sm">{t("health.tab_needs_base")}</p>}
        {base && !base.current && <BaseCard b={base} compact />}
      </div>
    );
  }
  const first = RELIABILITY.find((r) => shown.some((p) => p.reliability === r)) ?? "good";
  return (
    <div className="space-y-3">
      <p className="text-sm text-muted-foreground">{t("base_tab.aadr_haplogroups")}</p>
      <LineSummary line={a.mt} kind="mt" />
      <LineSummary line={a.y} kind="y" />
      <p className="text-xs text-muted-foreground">{t("haplo_aadr.provisional")}</p>
      <Tabs defaultValue={first} key={first}>
        <TabsList className="no-print">
          {RELIABILITY.map((r) => {
            const n = shown.filter((p) => p.reliability === r).length;
            return (
              <TabsTrigger key={r} value={r} tip={t(`tip.level_tab.${r}`)}>
                <Hl on={!!followed && n > 0}>{t(`reliability.${r}`)}</Hl> <Count n={n} />
              </TabsTrigger>
            );
          })}
        </TabsList>
        {RELIABILITY.map((r) => (
          <TabsContent key={r} value={r} className="space-y-3">
            <Level people={shown.filter((p) => p.reliability === r)} level={r} report={report} />
          </TabsContent>
        ))}
      </Tabs>
    </div>
  );
}

function Level({ people, level, report }: { people: Item[]; level: Reliability; report: HaploReport }) {
  const { t, i18n } = useTranslation();
  const [selected, setSelected] = React.useState<string | null>(null);
  const a = report.aadr!;
  const i = RELIABILITY.indexOf(level);
  const cut = (["mt", "y"] as Line[]).filter((l) => a[l].counts[i] > a[l].people.filter((p) => p.reliability === level).length);
  return (
    <>
      <p className="text-sm text-muted-foreground">{t(`haplo_aadr.level_${level}`)}</p>
      {cut.map((l) => (
        <p key={l} className="text-xs text-muted-foreground">
          {t("haplo_aadr.cut", {
            line: t(l === "mt" ? "haplo.kind_mt" : "haplo.kind_y"),
            shown: formatNumber(a[l].people.filter((p) => p.reliability === level).length, i18n.language),
            total: formatNumber(a[l].counts[i], i18n.language),
          })}
        </p>
      ))}
      {people.length === 0 ? (
        <Empty />
      ) : (
        <>
          <PeopleGlobe people={people} selected={selected} onSelect={setSelected} />
          <PagedList items={people} render={(p) => <PersonCard key={`${p.line}-${p.genetic_id}`} p={p} onShow={p.lat != null && p.lon != null ? () => setSelected(`${p.line}:${p.genetic_id}`) : undefined} />} />
        </>
      )}
    </>
  );
}

/// Your haplogroup on a line and how many ancient people could be compared with it.
function LineSummary({ line, kind }: { line: HaploAadrLine; kind: Line }) {
  const { t, i18n } = useTranslation();
  const n = (x: number) => formatNumber(x, i18n.language);
  const name = t(kind === "mt" ? "haplo.kind_mt" : "haplo.kind_y");
  if (line.status !== "ok") {
    const key = line.status === "female" ? "haplo_aadr.no_line_female" : "haplo_aadr.no_line";
    return <p className="text-sm">{t(key, { line: name })}</p>;
  }
  const found = line.counts[0] + line.counts[1] + line.counts[2];
  return (
    <p className="text-sm">
      {t("haplo_aadr.summary", { line: name, hg: line.haplogroup, with: n(line.people_with), found: n(found), limit: line.major || line.haplogroup })}
      {line.unplaced > 0 && <span className="text-muted-foreground"> {t("haplo_aadr.unplaced", { count: line.unplaced })}</span>}
    </p>
  );
}

/// The people of a level on the globe: pink the mother's line, blue the father's; the closer
/// their branch, the bigger the dot.
function PeopleGlobe({ people, selected, onSelect }: { people: Item[]; selected: string | null; onSelect: (id: string | null) => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const points: GlobePoint[] = React.useMemo(
    () =>
      people
        .filter((p) => p.lat != null && p.lon != null)
        .map((p) => ({
          id: `${p.line}:${p.genetic_id}`,
          lat: p.lat!,
          lon: p.lon!,
          label: `${p.haplogroup} · ${place(p, country)}`,
          detail: [calendar(p.date_bp, t, lng), t(`ancient.period.${p.period}`), ...p.cultures.map((c) => cultureLabel(c, p.country_code, t))].join(" · "),
          color: COLOUR[p.line],
          size: p.steps === 0 ? 7 : p.steps <= 3 ? 5.5 : 4,
        })),
    [people, country, t, lng],
  );
  if (points.length === 0) return null;
  const centre: [number, number] = [points[0].lon, Math.max(-50, Math.min(50, points[0].lat))];
  return (
    <figure className="space-y-1">
      <Globe points={points} selectedId={selected} onSelect={onSelect} height={420} center={centre} />
      <figcaption className="flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted-foreground">
        {(["mt", "y"] as Line[])
          .filter((l) => people.some((p) => p.line === l))
          .map((l) => (
            <span key={l} className="inline-flex items-center gap-1">
              <span className="inline-block size-2.5 rounded-full" style={{ background: COLOUR[l] }} />
              {t(l === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}
            </span>
          ))}
        <span>{t("haplo_aadr.globe_caption")}</span>
      </figcaption>
    </figure>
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

/// A branch that follows itself across the tabs when pressed.
function FollowButton({ line, branch }: { line: Line; branch: string }) {
  const { t } = useTranslation();
  const api = React.useContext(FollowContext);
  if (!api || !branch) return <span className="font-mono">{branch || "—"}</span>;
  return (
    <button className="inline-flex items-center gap-1 font-mono hover:text-primary hover:underline" title={t("haplo.follow_this", { branch })} onClick={() => api.follow(`${line}:${branch}`)}>
      {branch}
      <Crosshair className="size-3.5 opacity-60" />
    </button>
  );
}

function PersonCard({ p, onShow }: { p: Item; onShow?: () => void }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const where = place(p, country);
  const sex = p.sex.startsWith("M") ? t("ancient.sex_m") : p.sex.startsWith("F") ? t("ancient.sex_f") : null;
  const doi = p.doi && /^10\.|doi\.org/.test(p.doi) ? (p.doi.startsWith("http") ? p.doi : `https://doi.org/${p.doi}`) : null;
  return (
    <ResultCard
      title={where || p.genetic_id}
      badges={
        <>
          <ReliabilityBadge r={p.reliability} />
          <Badge variant="secondary">{t(p.line === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}</Badge>
          <Badge variant="outline" className="font-mono">
            {p.haplogroup}
          </Badge>
          <Badge variant="secondary">{t(`ancient.period.${p.period}`)}</Badge>
          {p.cultures.map((c) => (
            <Badge key={c} variant="outline">
              {cultureLabel(c, p.country_code, t)}
            </Badge>
          ))}
          {p.approximate && (
            <Badge variant="outline" tip={t("tip.haplo_approximate")}>
              {t("haplo_aadr.approximate_tag")}
            </Badge>
          )}
        </>
      }
      subtitle={`${calendar(p.date_bp, t, lng)}${p.date_text ? ` (${p.date_text})` : ""}`}
      headline={t(`haplo_aadr.headline_${p.relation}`, { branch: p.branch, shared: p.shared, count: p.steps })}
      rows={[]}
      details={
        <>
          <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <Field label={t("haplo_aadr.field_hg")}>
              <span className="break-all font-mono">{p.haplogroup}</span>
            </Field>
            {p.manual && (
              <Field label={t("haplo_aadr.field_manual")}>
                <span className="break-all font-mono">{p.manual}</span>
              </Field>
            )}
            <Field label={t("haplo_aadr.field_branch")}>
              <FollowButton line={p.line} branch={p.branch} />
            </Field>
            <Field label={t("haplo_aadr.field_shared")}>
              <FollowButton line={p.line} branch={p.shared} />
            </Field>
            <Field label={t("ancient.aadr_label")}>
              <span className="break-all font-mono">{p.group_id}</span>
            </Field>
            <Field label={t("ancient.quality")} tip={t("tip.aadr_quality")}>
              {p.assessment || "—"}
            </Field>
            <Field label={t("ancient.snps")}>{formatNumber(p.snps, lng)}</Field>
            {p.mt_coverage != null && <Field label={t("haplo_aadr.field_mt_coverage")}>{`${formatNumber(Math.round(p.mt_coverage * 10) / 10, lng)}×`}</Field>}
            {sex && <Field label={t("ancient.sex")}>{sex}</Field>}
            <Field label={t("ancient.sample")}>
              <span className="break-all font-mono">{p.genetic_id}</span>
            </Field>
          </dl>
          {p.publication && <p className="text-xs text-muted-foreground">{t("ancient.published", { pub: p.publication })}</p>}
          {p.reasons.length > 0 && (
            <ul className="list-disc space-y-0.5 pl-5 text-xs text-muted-foreground">
              {p.reasons.map((r) => (
                <li key={r}>{t(`haplo_aadr.reason.${r}`, { shared: p.shared, branch: p.branch })}</li>
              ))}
            </ul>
          )}
          <div className="no-print flex flex-wrap gap-x-3">
            {onShow && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={onShow}>
                <MapPin /> {t("ancient.show_on_globe")}
              </Button>
            )}
            {doi && (
              <Button variant="link" size="sm" className="h-auto px-0" onClick={() => void openUrl(doi)}>
                <ExternalLink /> {t("ancient.open_paper")}
              </Button>
            )}
          </div>
          <AlsoIn genes={[`${p.line}:${p.shared}`]} current={AADR_TAB} />
        </>
      }
    />
  );
}

/// "What your file can say": how the comparison works and its limits.
export function AadrCoverage({ report }: { report: HaploReport }) {
  const { t } = useTranslation();
  if (!report.aadr) return null;
  return <p className="text-muted-foreground">{t("haplo_aadr.coverage")}</p>;
}

/// The whole tab for printing: the globe as a flat map and, level by level, a table of people.
export function AadrPrint({ report }: { report: HaploReport }) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const country = useCountryName();
  const a = report.aadr;
  const all = items(report);
  return (
    <section className="print-only space-y-3 pt-4">
      <h2 className="border-b pb-1 text-xl font-semibold">{t("base_name.aadr_haplogroups")}</h2>
      <p className="text-sm">{t("base_tab.aadr_haplogroups")}</p>
      {!a ? (
        <p className="text-sm text-muted-foreground">{t("print.not_installed")}</p>
      ) : (
        <>
          <LineSummary line={a.mt} kind="mt" />
          <LineSummary line={a.y} kind="y" />
          <p className="text-xs">{t("haplo_aadr.provisional")}</p>
          <PeopleGlobe people={all} selected={null} onSelect={() => {}} />
          {RELIABILITY.map((r, i) => {
            const list = all.filter((p) => p.reliability === r);
            const total = a.mt.counts[i] + a.y.counts[i];
            return (
              <div key={r} className="space-y-2">
                <h3 className="text-base font-semibold">
                  {t(`reliability.${r}`)} ({total})
                </h3>
                <p className="text-sm">{t(`haplo_aadr.level_${r}`)}</p>
                {list.length === 0 ? (
                  <p className="text-sm text-muted-foreground">{t("analysis.empty")}</p>
                ) : (
                  <table className="w-full text-xs">
                    <thead className="text-left">
                      <tr>
                        <th className="pr-2">{t("haplo_aadr.col_line")}</th>
                        <th className="pr-2">{t("haplo_aadr.field_hg")}</th>
                        <th className="pr-2">{t("haplo_aadr.field_shared")}</th>
                        <th className="pr-2">{t("haplo_aadr.col_place")}</th>
                        <th className="pr-2">{t("haplo_aadr.col_date")}</th>
                        <th className="pr-2">{t("haplo_aadr.col_period")}</th>
                        <th>{t("ancient.sample")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {list.map((p) => (
                        <tr key={`${p.line}-${p.genetic_id}`} className="border-t align-top">
                          <td className="pr-2">{t(p.line === "mt" ? "haplo.kind_mt" : "haplo.kind_y")}</td>
                          <td className="pr-2 font-mono">{p.haplogroup}</td>
                          <td className="pr-2 font-mono">{p.shared}</td>
                          <td className="pr-2">{place(p, country)}</td>
                          <td className="pr-2">{calendar(p.date_bp, t, lng)}</td>
                          <td className="pr-2">{[t(`ancient.period.${p.period}`), ...p.cultures.map((c) => cultureLabel(c, p.country_code, t))].join(" · ")}</td>
                          <td className="font-mono">{p.genetic_id}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            );
          })}
        </>
      )}
    </section>
  );
}
