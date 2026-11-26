// Repeat expansions (STR) of the Health section: types, calls and the results kept while the
// program is open. Nothing runs unless the person asks, the results are not saved with the
// analysis, and they stay hidden until the person chooses to see them.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import * as React from "react";
import type { Reliability } from "@/lib/api";

export type RepeatRange = "normal" | "unclassified" | "intermediate" | "premutation" | "disease";
export const RANGE_ORDER: RepeatRange[] = ["normal", "unclassified", "intermediate", "premutation", "disease"];

export interface RepeatAllele {
  copies: number;
  low: number;
  /** null: no upper limit can be given. */
  high: number | null;
  /** spanning: measured whole; flanking / in_repeat: longer than the reads, estimated. */
  source: "spanning" | "flanking" | "in_repeat";
  reads: number;
  range: RepeatRange;
  range_low: RepeatRange;
  range_high: RepeatRange | null;
}

export interface RepeatResult {
  id: string;
  gene: string;
  disease: string;
  disease_id: string;
  inheritance: string[];
  evidence: string;
  location_in_gene: string | null;
  motif: string;
  motif_gene: string;
  chrom: string;
  start: number;
  end: number;
  reference_copies: number;
  ranges: {
    normal_max: number;
    intermediate: [number, number] | null;
    premutation: [number, number] | null;
    premutation_source: string | null;
    disease_min: number;
    disease_max: number | null;
    refs: string[];
  };
  ploidy: number;
  alleles: RepeatAllele[];
  status: RepeatRange;
  depth: number;
  read_length: number;
  spanning: number;
  flanking: number;
  in_repeat: number;
  spanning_counts: [number, number][];
  reliability: Reliability;
  /** STRchive's level, only when the reading of the reads lowered it. */
  source_level?: Reliability;
  reasons: string[];
}

export interface RepeatsReport {
  source: { name: string; url: string; licence: string; citation: string; commit: string; date: string };
  loci: number;
  build: string;
  sex: string;
  results: RepeatResult[];
  not_read: { id: string; gene: string; reason: string }[];
}

export const repeatsApi = {
  analyse: () => invoke<RepeatsReport>("analyse_repeats"),
  cancel: () => invoke<void>("cancel_repeats"),
  onProgress: (cb: (p: { done: number; total: number }) => void) => listen<{ done: number; total: number }>("repeats-progress", (e) => cb(e.payload)),
};

/// Link of a source as STRchive cites it.
export function refUrl(ref: string): string | null {
  const [kind, id] = [ref.slice(0, ref.indexOf(":")), ref.slice(ref.indexOf(":") + 1)];
  if (kind === "pmid") return `https://pubmed.ncbi.nlm.nih.gov/${id}/`;
  if (kind === "genereviews") return `https://www.ncbi.nlm.nih.gov/books/${id}/`;
  if (kind === "stripy") return `https://stripy.org/database/${id}`;
  if (kind === "doi") return id.startsWith("http") ? id : `https://doi.org/${id}`;
  return null;
}

export function refLabel(ref: string): string {
  const i = ref.indexOf(":");
  const kind = ref.slice(0, i);
  const id = ref.slice(i + 1);
  if (kind === "pmid") return `PMID ${id}`;
  if (kind === "genereviews") return `GeneReviews ${id}`;
  if (kind === "stripy") return `STRipy ${id}`;
  if (kind === "doi") return `doi ${id.replace(/^https?:\/\/(dx\.)?doi\.org\//, "")}`;
  return ref;
}

export const strchiveUrl = (id: string) => `https://strchive.org/loci/${id.toLowerCase()}/`;

// The state lives here, outside the pages, so it survives moving between sections; it belongs
// to one open file and is forgotten when another one is opened.
interface RepeatsState {
  file: string | null;
  report: RepeatsReport | null;
  /// The person chose to see the results.
  shown: boolean;
  running: boolean;
  progress: { done: number; total: number } | null;
  error: { code: string; detail: string } | null;
}

let state: RepeatsState = { file: null, report: null, shown: false, running: false, progress: null, error: null };
const listeners = new Set<() => void>();
const set = (s: Partial<RepeatsState>) => {
  state = { ...state, ...s };
  listeners.forEach((l) => l());
};

export function useRepeats(file: string | null) {
  const s = React.useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => state,
  );
  // Another file: what was measured, or is being measured, belongs to the previous one. A
  // measurement under way stops; its progress, error and results are not shown here.
  React.useEffect(() => {
    if (state.file === file) return;
    if (state.running) void repeatsApi.cancel().catch(() => undefined);
    else set({ file, report: null, shown: false, progress: null, error: null });
  }, [file]);
  const current = s.file === file ? s : { ...s, report: null, shown: false, progress: null, error: null };
  const run = React.useCallback(async () => {
    if (state.running) return;
    set({ file, running: true, error: null, progress: null, report: null, shown: false });
    const stop = await repeatsApi.onProgress((p) => set({ progress: p }));
    try {
      const report = await repeatsApi.analyse();
      set({ report, running: false });
    } catch (e) {
      const err = e as { code?: string; detail?: string };
      set({ running: false, error: { code: err?.code ?? "analysis", detail: err?.detail ?? String(e) } });
    } finally {
      stop();
    }
  }, [file]);
  return {
    ...current,
    run,
    cancel: () => void repeatsApi.cancel(),
    show: () => set({ shown: true }),
    hide: () => set({ shown: false }),
  };
}
