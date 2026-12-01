// One card layout for every result (classic markers, disease variants, associations).
import * as React from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import i18n from "@/i18n";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ExternalLink, Star, TriangleAlert } from "lucide-react";
import type { ConditionName, GeneCall, Level, Reliability } from "@/lib/api";
import { formatPercent } from "@/lib/utils";
import { Badge, Button, Card, CardContent, CardHeader, CardTitle, Tip } from "@/components/ui";
import { GeneTitle } from "@/components/GeneTabs";
import { baseTip } from "@/lib/tips";

export interface VariantRow {
  genotype: string;
  zygosity?: string;
  variant: string;
  /** Replaces the «Variant» label: rows that name a gene (diplotypes, HLA alleles). */
  variantLabel?: string;
  stars?: number | null;
  frequency?: number | null;
  frequencySource?: string | null;
  /** Replaces the ClinVar stars column (for predictions). */
  scoreLabel?: string;
  score?: string;
  /** What that column means, on hover. */
  scoreTip?: string;
}

/// Disease name in the interface language; `kind` says where it came from.
export function conditionLabel(c: ConditionName, t: TFunction): { text: string; kind: "official" | "automatic" | "rule" | "english" } {
  // `local` is in the language of the analysis: in English the original name is the right one,
  // also when the result was analysed in another language.
  if (c.local && !i18n.language.startsWith("en")) {
    const same = c.local.toLowerCase() === c.en.toLowerCase();
    return { text: c.local, kind: c.origin === "official" || same ? "official" : "automatic" };
  }
  const m = /^([A-Za-z0-9-]+)-related disorders?$/i.exec(c.en);
  if (m) return { text: t("condition.related_disorder", { gene: m[1] }), kind: "rule" };
  if (/^see cases$/i.test(c.en.replace(/"/g, ""))) return { text: t("condition.see_cases"), kind: "rule" };
  return { text: c.en, kind: "english" };
}

/// One disease name with its mark when it is not an official name in the interface language:
/// "(automatic translation)" or "(in English)".
export function ConditionLabel({ c, className }: { c: ConditionName; className?: string }) {
  const { t, i18n } = useTranslation();
  const l = conditionLabel(c, t);
  const mark = l.kind === "automatic" ? "condition.automatic" : l.kind === "english" && !i18n.language.startsWith("en") ? "condition.english" : null;
  return (
    <span className={className}>
      {l.text}
      {mark && <span className="ml-1 text-xs font-normal text-muted-foreground">({t(mark)})</span>}
    </span>
  );
}

export function ConditionList({ conditions }: { conditions: ConditionName[] }) {
  const { t } = useTranslation();
  const [all, setAll] = React.useState(false);
  if (conditions.length === 0) return <span>{t("health.no_condition")}</span>;
  const labels = conditions.map((c) => conditionLabel(c, t));
  const unique = labels.filter((l, i) => labels.findIndex((x) => x.text === l.text) === i);
  const shown = all ? unique : unique.slice(0, 3);
  // Each name carries its own mark: one at the end looked as if it were about the last name.
  const mark = (k: string) => (k === "automatic" ? "condition.automatic" : k === "english" && !i18n.language.startsWith("en") ? "condition.english" : null);
  return (
    <span>
      {shown.map((l, i) => {
        const m = mark(l.kind);
        return (
          <React.Fragment key={l.text}>
            {i > 0 && " · "}
            {l.text}
            {m && <span className="ml-1 text-xs font-normal text-muted-foreground">({t(m)})</span>}
          </React.Fragment>
        );
      })}
      {unique.length > 3 && (
        <button className="no-print ml-1 text-primary hover:underline" onClick={() => setAll(!all)}>
          {all ? t("health.less") : t("health.more", { count: unique.length - 3 })}
        </button>
      )}
    </span>
  );
}

/// A link that opens in the browser (hidden on paper).
export function LinkButton({ url, label }: { url: string; label: string }) {
  return (
    <Button variant="link" size="sm" className="no-print h-auto px-0" onClick={() => void openUrl(url)}>
      <ExternalLink /> {label}
    </Button>
  );
}

/// The level of a result; `null` (no database classifies it) shows "Unrated".
export function ReliabilityBadge({ r }: { r: Level }) {
  const { t } = useTranslation();
  if (r === null) return <Badge variant="outline" tip={t("tip.level.none")}>{t("reliability.none")}</Badge>;
  return (
    <Badge variant={r} tip={t(`tip.level.${r}`)}>
      {t(`reliability.${r}`)}
    </Badge>
  );
}

/// Reliability tabs that may include "Unrated": the key of a level (`none` for `null`).
export type LevelKey = Reliability | "none";
export const levelKey = (l: Level): LevelKey => l ?? "none";
/// The tabs to show for some items: the three levels, and "Unrated" only when some item has
/// no level; `[]` when none has a level (then the items go in one list, without tabs).
export function levelTabs(levels: Level[]): LevelKey[] {
  const none = levels.some((l) => l === null);
  const some = levels.some((l) => l !== null);
  if (!some) return [];
  return none ? ["good", "fair", "poor", "none"] : ["good", "fair", "poor"];
}

function Stars({ n }: { n: number }) {
  const { t } = useTranslation();
  return (
    <Tip text={t(`tip.stars_${Math.max(0, Math.min(4, n))}`)}>
      <span className="inline-flex items-center gap-0.5" role="img" aria-label={t("health.stars", { count: n })}>
        {[0, 1, 2, 3].map((i) => (
          <Star key={i} className={i < n ? "size-3.5 fill-amber-400 text-amber-400" : "size-3.5 text-muted-foreground/40"} />
        ))}
      </span>
    </Tip>
  );
}

/// Following a gene across every tab, and which tabs have something about a gene.
export interface FollowApi {
  follow: (gene: string, tab?: string) => void;
  tabsFor: (gene: string) => { tab: string; label: string }[];
}
export const FollowContext = React.createContext<FollowApi | null>(null);

/// "Also in": the other databases with something about these genes; pressing one follows
/// the gene and opens that tab.
export function AlsoIn({ genes, current }: { genes: string[]; current: string }) {
  const { t } = useTranslation();
  const api = React.useContext(FollowContext);
  if (!api) return null;
  const items = genes.flatMap((g) => api.tabsFor(g).filter((x) => x.tab !== current).map((x) => ({ ...x, gene: g })));
  if (items.length === 0) return null;
  return (
    <div className="no-print flex flex-wrap items-center gap-1.5 text-xs">
      <span className="text-muted-foreground">{t("follow.also_in")}:</span>
      {items.map((x) => (
        <Tip key={`${x.gene}-${x.tab}`} text={baseTip(t, x.tab)} cursor={false}>
          <button className="rounded border px-1.5 py-0.5 hover:border-primary hover:text-primary" onClick={() => api.follow(x.gene, x.tab)}>
            {x.label}
            {genes.length > 1 ? ` (${x.gene})` : ""}
          </button>
        </Tip>
      ))}
    </div>
  );
}

/** Warning of a card whose level the reading of the file lowered (decided by the author,
 *  25-nov: the level is the database's, lowered when the file cannot be read well, and said). */
export function LoweredNotice({ from, to, reasons }: { from?: Reliability | null; to: Level; reasons?: string[] }) {
  const { t } = useTranslation();
  if (!from || !to || from === to) return null;
  const levels = { from: t(`reliability.${from}`), to: t(`reliability.${to}`) };
  // With the exact reasons (the notes of the genes it rests on), they are said instead of
  // the general sentence (decided by the author, 1-dic).
  if (reasons && reasons.length > 0) {
    return (
      <div className="flex items-start gap-1.5 rounded-md border border-amber-500/50 bg-amber-500/10 px-2 py-1.5 text-xs">
        <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-amber-600" />
        <div className="space-y-1">
          <p>{t("reliability.lowered_because", levels)}</p>
          {reasons.map((r) => (
            <p key={r}>{r}</p>
          ))}
        </div>
      </div>
    );
  }
  return (
    <p className="flex items-start gap-1.5 rounded-md border border-amber-500/50 bg-amber-500/10 px-2 py-1.5 text-xs">
      <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-amber-600" />
      <span>{t("reliability.lowered", levels)}</span>
    </p>
  );
}

/** The gene readings of the Drugs section, so its cards can say why their level went down. */
export const GeneCallsContext = React.createContext<GeneCall[]>([]);

/** Notes that do not lower the reading of a gene: they are said in the gene's card only. */
const HARMLESS_NOTES = new Set(["from_reads", "repeat_not_read", "same_typed_exons"]);

/** Why the reading of these genes is not complete, one sentence per gene and reason. */
export function useReadingReasons(genes: string[]): string[] {
  const { t } = useTranslation();
  const calls = React.useContext(GeneCallsContext);
  return genes.flatMap((g) => {
    const call = calls.find((c) => c.gene === g);
    if (!call) return [];
    return call.notes.filter((n) => !HARMLESS_NOTES.has(n)).map((n) => `${g}: ${t(`call_note.${n}`)}`);
  });
}

export function ResultCard({
  title,
  genes,
  mono = false,
  badges,
  subtitle,
  headline,
  rows,
  details,
  clinvarIds = [],
  printLoose = false,
  lowered,
}: {
  /** The database's level and the result's: when the reading of the file lowered it, the card warns. */
  lowered?: { from?: Reliability | null; to: Level; reasons?: string[] };
  /** Long card (chart, tables): on paper it may continue on the next page instead of leaving
   *  half a page blank; its header and its chart stay whole. */
  printLoose?: boolean;
  title: React.ReactNode;
  /** Gene symbols in the title, each one can be followed across the databases. */
  genes?: string[];
  mono?: boolean;
  badges?: React.ReactNode;
  subtitle?: React.ReactNode;
  /** A sentence; a node when part of it carries a tip. */
  headline: React.ReactNode;
  rows: VariantRow[];
  details?: React.ReactNode;
  clinvarIds?: number[];
}) {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const followApi = React.useContext(FollowContext);
  const follow = followApi ? (g: string) => followApi.follow(g) : null;
  return (
    <Card className={printLoose ? "print-break-loose" : "print-break"}>
      <CardHeader className="print-keep-next pb-2">
        <div className="flex flex-wrap items-center gap-2">
          <CardTitle className={mono ? "font-mono" : undefined}>
            {genes && genes.length > 0 && follow ? (
              <span className="inline-flex flex-wrap gap-x-2">
                {genes.map((g) => (
                  <GeneTitle key={g} symbol={g} onFollow={follow} />
                ))}
                {!mono && <span>{title}</span>}
              </span>
            ) : (
              title
            )}
          </CardTitle>
          {badges}
        </div>
        {subtitle && <div className="text-sm">{subtitle}</div>}
      </CardHeader>
      <CardContent className="space-y-2 text-sm">
        <p className="font-medium">{headline}</p>
        {lowered && <LoweredNotice from={lowered.from} to={lowered.to} reasons={lowered.reasons} />}
        {rows.map((r, i) => (
          <dl key={i} className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs sm:grid-cols-4">
            <div>
              <dt className="text-muted-foreground">{t("health.your_genotype")}</dt>
              <dd className="font-mono">
                {r.genotype}
                {r.zygosity ? ` · ${r.zygosity}` : ""}
              </dd>
            </div>
            <div>
              <dt className="text-muted-foreground">{r.variantLabel ?? t("health.variant")}</dt>
              {/* Wrap at the spaces ("rs… · chr:position ref>alt"), not in the middle of a number. */}
              <dd className="break-words font-mono">{r.variant}</dd>
            </div>
            <div>
              <dt className="text-muted-foreground">
                <Tip text={r.scoreLabel ? r.scoreTip : baseTip(t, "clinvar")}>{r.scoreLabel ?? "ClinVar"}</Tip>
              </dt>
              <dd>{r.scoreLabel ? r.score : r.stars === undefined || r.stars === null ? "—" : <Stars n={r.stars} />}</dd>
            </div>
            {r.frequency !== undefined && (
              <div>
                <dt className="text-muted-foreground">
                  {t("health.frequency")}
                  {r.frequencySource ? ` (${r.frequencySource})` : ""}
                </dt>
                <dd>{r.frequency === null ? t("health.unknown_freq") : formatPercent(r.frequency, lng, 3)}</dd>
              </div>
            )}
          </dl>
        ))}
        {details}
        {clinvarIds.length > 0 && (
          <div className="no-print flex flex-wrap gap-3">
            {clinvarIds.map((id) => (
              <Button
                key={id}
                variant="link"
                size="sm"
                className="h-auto"
                onClick={() => void openUrl(`https://www.ncbi.nlm.nih.gov/clinvar/variation/${id}/`)}
              >
                <ExternalLink /> {t("health.open_clinvar")}
                {clinvarIds.length > 1 ? ` (${id})` : ""}
              </Button>
            ))}
          </div>
        )}
      </CardContent>
    </Card>
  );
}
