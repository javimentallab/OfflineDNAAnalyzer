// Calls into the Rust side. The window itself never touches the network.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Build = "GRCh36" | "GRCh37" | "GRCh38" | "Unknown";
export type Sex = "Female" | "Male" | "Unknown";
export type Format = "TwentyThreeAndMe" | "AncestryDna" | "MyHeritage" | "FamilyTreeDna" | "LivingDna" | "Vcf" | "Generic";

export interface Summary {
  format: Format;
  build: Build;
  sex: Sex;
  total: number;
  called: number;
  call_rate: number;
  chip_indels: number;
  autosomal_heterozygosity: number;
  per_chromosome: [string, number][];
  skipped_lines: number;
  multi_sample_vcf: boolean;
  sparse: boolean;
}

export interface Opened {
  file_name: string;
  path: string;
  summary: Summary;
  /// Restored from a saved analysis but the file is no longer where it was.
  missing?: boolean;
}

/// Shape of the analysis results. Raise it whenever a report gains or changes fields:
/// results kept on disk with another number are dropped instead of breaking the pages.
export const REPORT_VERSION = 2;

/// What is kept on disk when the person chooses to keep the analysis.
export interface SavedAnalysis {
  version: 1;
  /// REPORT_VERSION when it was saved; missing in the first saves.
  reports?: number;
  lang: string;
  opened: Opened;
  health: HealthReport | null;
  healthMode: "normal" | "imputed";
  drugs: DrugsReport | null;
  /// Missing in the analyses saved before the Neanderthal and Denisovan section.
  archaic?: ArchaicReport | null;
}

export interface Settings {
  language: string;
  data_dir: string;
  default_data_dir: string;
  notice_accepted: boolean;
  check_updates_on_start: boolean;
  keep_analysis: boolean;
  version: string;
}

export interface Source {
  id: string;
  kind: string;
  used_in: string[];
  later_in: string[];
  parts: string[];
  name: string;
  publisher: string;
  url: string;
  homepage: string;
  licence: string;
  licence_note: string | null;
  approx_download_mb: number;
  approx_disk_mb: number;
  required: boolean;
  build: string | null;
  language: string | null;
}

export interface Installed {
  version: string;
  installed_at: string;
  disk_bytes: number;
  rows: number;
}

export interface BaseView {
  source: Source;
  installed: Installed | null;
  busy: boolean;
  /** Built with the current version of the program; otherwise process it again. */
  current: boolean;
  folder: string;
  own_folder: boolean;
  background: { phase: string; done: number; total: number; part: number; parts: number } | null;
}

export interface Latest {
  id: string;
  latest: string | null;
  error: string | null;
}

export interface BaseProgress {
  id: string;
  phase: "download" | "import" | "done" | "error" | "cancelled";
  done: number;
  total: number | null;
  error: string | null;
}

export type Reliability = "good" | "fair" | "poor";
export type Category = "pathogenic" | "likely_pathogenic" | "conflicting" | "risk_factor" | "drug_response" | "protective" | "other";
export type Interpretation =
  | "carrier"
  | "both_copies"
  | "possible_compound_heterozygous"
  | "at_risk"
  | "unknown_inheritance"
  | "informational";
export type Reason =
  | "chip_rare"
  | "chip_indel"
  | "no_review_criteria"
  | "single_submitter"
  | "conflicting_classifications"
  | "strand_flipped"
  | "common_allele"
  | "low_penetrance"
  | "imputed";

export interface ConditionName {
  en: string;
  local: string | null;
  origin: "official" | "automatic" | null;
  orpha_code: string | null;
}

export interface GeneDisease {
  gene: string;
  disease: ConditionName;
  moi: string;
  classification: string;
  report: string;
}

export interface ClinVarRef {
  rsid: number;
  variation_id: number | null;
  stars: number;
  allele_frequency: number | null;
  chrom: string;
  pos: number;
  allele: string;
}

export interface Finding {
  variation_id: number | null;
  rsid: number | null;
  chrom: string;
  pos: number;
  reference: string;
  alternate: string;
  genes: string[];
  conditions: ConditionName[];
  gene_validity: GeneDisease[];
  significance: string;
  category: Category;
  stars: number;
  review: string;
  consequence: string[];
  allele_frequency: number | null;
  frequency_source: string | null;
  alphamissense: number | null;
  cadd: number | null;
  genotype: string;
  imputed: number | null;
  copies: number;
  zygosity: "heterozygous" | "homozygous" | "hemizygous";
  acmg: boolean;
  inheritance: string[];
  interpretation: Interpretation;
  reliability: Reliability;
  reasons: Reason[];
}

export interface ClassicResult {
  id: string;
  gene: string;
  result: string;
  copies: number | null;
  reliability: Reliability;
  observed: { rsid: number; genotype: string }[];
  missing: number[];
  clinvar: ClinVarRef[];
}

export interface Coverage {
  pathogenic_total: number;
  pathogenic_tested: number;
  acmg_total: number;
  acmg_tested: number;
  allele_mismatches: number;
  reference_is_minor: number;
  chip_indel_sites: number;
  chip_indel_genes: string[];
}

export interface HealthReport {
  clinvar_source: string;
  clinvar_version: string;
  clingen_version: string | null;
  matched_by_rsid: boolean;
  chip: boolean;
  sparse: boolean;
  findings: Finding[];
  classic: ClassicResult[];
  coverage: Coverage;
  bases_used: { id: string; version: string }[];
  orphanet_available: string | null;
  predictions: Prediction[];
  alphamissense: PredictionSummary;
  cadd: PredictionSummary;
  imputed_positions: number;
  genes: GeneInfo[];
}

export interface GeneCall {
  gene: string;
  diplotype: string | null;
  alleles: { name: string; function: string; activity: string | null }[];
  phenotype: string | null;
  activity_score: string | null;
  consultation: string | null;
  reliability: Reliability;
  notes: ("not_readable_from_chip" | "no_positions_read" | "ambiguous" | "missing_positions" | "unseen_allele_types")[];
  positions_read: number;
  positions_total: number;
  missing: string[];
}

export interface DrugRecommendation {
  drug: string;
  genes: string[];
  applies_to: Record<string, string>;
  implications: Record<string, string>;
  recommendation: string;
  classification: string;
  population: string;
  comments: string | null;
  guideline: string | null;
  guideline_url: string | null;
  reliability: Reliability;
}

export interface ClinPgxFinding {
  id: string;
  gene: string;
  variant: string;
  genotype: string;
  level: string;
  score: number | null;
  categories: string[];
  drugs: string[];
  phenotypes: string[];
  texts: { allele: string; text: string; function: string | null }[];
  url: string;
  population: string | null;
  reliability: Reliability;
  imputed: boolean;
}

export interface DpwgFinding {
  guideline: string;
  gene: string;
  drug: string;
  label: string;
  yours: string;
  phenotype: string | null;
  description: string;
  recommendation: string;
  alt: [string, string] | null;
  evidence: string | null;
  relevance: string | null;
  action: boolean;
  url: string;
  reliability: Reliability;
}

export interface DrugsReport {
  clinvar_version: string;
  matched_by_rsid: boolean;
  chip: boolean;
  findings: Finding[];
  drug_total: number;
  genes: GeneInfo[];
  bases_used: { id: string; version: string }[];
  imputed_positions: number;
  cpic: { calls: GeneCall[]; recommendations: DrugRecommendation[] };
  cpic_installed: boolean;
  clinpgx: { installed: boolean; findings: ClinPgxFinding[]; total: number };
  dpwg: { installed: boolean; findings: DpwgFinding[]; no_change: string[]; unreadable: string[] };
}

export interface GeneVariant {
  chrom: string;
  pos: number;
  rsid: number | null;
  reference: string;
  alternate: string;
  genotype: string;
  from: "clinvar" | "alphamissense" | "cadd" | "classic";
  kg: number[] | null;
  gnomad: number[] | null;
}

export interface GeneInfo {
  symbol: string;
  location: [string, number, number] | null;
  clingen: GeneDisease[];
  orphanet: { code: string; name: string }[];
  variants: GeneVariant[];
}

export interface PredictionSummary {
  sites: number;
  flagged: number;
  discarded: number;
  installed: boolean;
  build: string | null;
}

export interface Prediction {
  source: "alpha_missense" | "cadd";
  rsid: number | null;
  chrom: string;
  pos: number;
  reference: string;
  alternate: string;
  genes: string[];
  conditions: ConditionName[];
  gene_validity: GeneDisease[];
  genotype: string;
  imputed: number | null;
  copies: number;
  zygosity: "heterozygous" | "homozygous" | "hemizygous";
  inheritance: string[];
  interpretation: Interpretation;
  reliability: Reliability;
  reasons: Reason[];
  allele_frequency: number | null;
  frequency_source: string | null;
  alphamissense: number | null;
  protein_change: string | null;
  cadd: number | null;
  in_clinvar: boolean;
}

export interface UiError {
  code: string;
  detail: string;
}

export function isUiError(e: unknown): e is UiError {
  return typeof e === "object" && e !== null && "code" in e;
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setLanguage: (language: string) => invoke<void>("set_language", { language }),
  acceptNotice: () => invoke<void>("accept_notice"),
  setCheckUpdates: (enabled: boolean) => invoke<void>("set_check_updates", { enabled }),
  setKeepAnalysis: (enabled: boolean) => invoke<void>("set_keep_analysis", { enabled }),
  saveAnalysis: (data: SavedAnalysis) => invoke<void>("save_analysis", { data }),
  loadAnalysis: () => invoke<SavedAnalysis | null>("load_analysis"),
  clearAnalysis: () => invoke<void>("clear_analysis"),
  setDataDir: (path: string) => invoke<string>("set_data_dir", { path }),
  openDna: (path: string) => invoke<Opened>("open_dna", { path }),
  closeDna: () => invoke<void>("close_dna"),
  listBases: () => invoke<BaseView[]>("list_bases"),
  checkUpdates: () => invoke<Latest[]>("check_updates"),
  installBase: (id: string) => invoke<void>("install_base", { id }),
  cancelBase: (id: string) => invoke<void>("cancel_base", { id }),
  removeBase: (id: string) => invoke<void>("remove_base", { id }),
  setBaseFolder: (id: string, path: string) => invoke<void>("set_base_folder", { id, path }),
  connectBase: (id: string, path: string) => invoke<void>("connect_base", { id, path }),
  analyseHealth: (lang: string, imputed: boolean) => invoke<HealthReport>("analyse_health", { lang, imputed }),
  analyseDrugs: (lang: string, imputed: boolean) => invoke<DrugsReport>("analyse_drugs", { lang, imputed }),
  savePdf: (path: string) => invoke<void>("save_pdf", { path }),
  printPage: () => invoke<void>("print_page"),
  cancelImputation: () => invoke<void>("cancel_imputation"),
  onImputeProgress: (cb: (p: { done: number; total: number }) => void): Promise<UnlistenFn> =>
    listen<{ done: number; total: number }>("impute-progress", (e) => cb(e.payload)),
  onBaseProgress: (cb: (p: BaseProgress) => void): Promise<UnlistenFn> =>
    listen<BaseProgress>("base-progress", (e) => cb(e.payload)),
  analyseArchaic: (lang: string, imputed: boolean) => invoke<ArchaicReport>("analyse_archaic", { lang, imputed }),
};

// Neanderthal and Denisovan section.
export type ArchaicClass = "neanderthal" | "denisovan" | "unattributed";

export interface ArchaicEstimate {
  class: ArchaicClass;
  percent: number;
  se: number;
  sites_read: number;
  sites_imputed: number;
  sites_total: number;
  archaic_copies: number;
  covered_percent: number;
  reliability: Reliability;
  reasons: string[];
  panel_sites_only: boolean;
  raw_percent: number;
  correction: number;
  corrected_with: "panel" | "thousand_genomes" | "none";
}

export interface ArchaicDist {
  p10: number;
  p25: number;
  p50: number;
  p75: number;
  p90: number;
  mean: number;
}

export interface ArchaicPopDist {
  pop: string;
  superpop: string;
  n: number;
  neanderthal: ArchaicDist;
  denisovan: ArchaicDist;
}

export interface ArchaicReference {
  source: "panel" | "builtin";
  sites: [number, number];
  pops: ArchaicPopDist[];
  percentile_neanderthal: number | null;
}

export interface ArchaicSiteCall {
  rsid: number | null;
  pos: number;
  archaic_allele: string;
  genotype: string;
  copies: number;
  imputed: boolean;
  altai_neanderthal: "match" | "mismatch" | "notcomp";
  altai_denisovan: "match" | "mismatch" | "notcomp";
}

export interface ArchaicRegion {
  id: string;
  class: ArchaicClass;
  chrom: number;
  start: number;
  end: number;
  your_start: number;
  your_end: number;
  genes: string[];
  populations: string[];
  max_score: number;
  sites_total: number;
  sites_read: number;
  sites_archaic: number;
  sites_imputed: number;
  copies: number;
  neanderthal_match: number | null;
  denisovan_match: number | null;
  reliability: Reliability;
  reasons: string[];
  imputed: boolean;
  sites: ArchaicSiteCall[];
}

export interface ArchaicSnpCall {
  rsid: string;
  chrom: number;
  pos: number;
  reference: string;
  alt: string;
  archaic_allele: string;
  genotype: string | null;
  copies: number | null;
  imputed: boolean;
}

export interface ArchaicEffect {
  id: string;
  genes: string[];
  archaic: "neanderthal" | "denisovan";
  categories: string[];
  evidence: Reliability;
  reliability: Reliability;
  reasons: string[];
  title: string;
  effect: string;
  detail: string;
  note: string;
  untranslated: boolean;
  snps: ArchaicSnpCall[];
  copies: number | null;
  imputed: boolean;
  references: { label: string; url: string }[];
}

export interface ArchaicGenomeRegion {
  region: string;
  genes: string[];
  compared: number;
  matched: number;
  no_data: number;
  reliability: Reliability;
  reasons: string[];
  imputed: boolean;
}

export interface ArchaicGenomeEffect {
  effect: string;
  genes: string[];
  title: string;
  snps: { rsid: string; archaic_allele: string; genotype: string | null; carries: boolean | null }[];
  reliability: Reliability;
}

export interface ArchaicGenomeResult {
  installed: boolean;
  chromosomes: number[];
  regions: ArchaicGenomeRegion[];
  effects: ArchaicGenomeEffect[];
  compared: number;
  matched: number;
}

export interface ArchaicFrequency {
  kind: "effect" | "region";
  id: string;
  genes: string[];
  title: string;
  class: ArchaicClass | null;
  alleles: { rsid: string | null; chrom: number; pos: number; archaic_allele: string; frequencies: [string, number][] }[];
}

export interface ArchaicGene {
  symbol: string;
  chrom: number;
  start: number;
  end: number;
  regions: [string, ArchaicClass, number][];
  effects: [string, string][];
}

export interface ArchaicReport {
  sprime_version: string;
  chip: boolean;
  lifted: boolean;
  imputed_positions: number;
  estimates: ArchaicEstimate[];
  reference: ArchaicReference | null;
  regions: ArchaicRegion[];
  effects: ArchaicEffect[];
  vindija: ArchaicGenomeResult;
  denisova: ArchaicGenomeResult;
  frequencies: ArchaicFrequency[];
  thousand_genomes_installed: boolean;
  genes: ArchaicGene[];
  genes_installed: boolean;
  coverage: {
    sprime_sites: number;
    sites_read: number;
    sites_imputed: number;
    regions_total: [number, number, number];
    regions_read: [number, number, number];
    regions_carried: [number, number, number];
    effects_read: number;
    effects_total: number;
    effects_unread: string[];
    placed: number;
  };
  bases_used: { id: string; version: string }[];
}
