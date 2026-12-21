// Calls into the Rust side. The window itself never touches the network.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Build = "GRCh36" | "GRCh37" | "GRCh38" | "Unknown";
export type Sex = "Female" | "Male" | "Unknown";
export type Format = "TwentyThreeAndMe" | "AncestryDna" | "MyHeritage" | "FamilyTreeDna" | "LivingDna" | "Vcf" | "Generic" | "Bam" | "Cram" | "MtFasta";

/// Depth at the positions read, per chromosome (BAM and CRAM).
export interface ChromDepth {
  chrom: string;
  sites: number;
  covered: number;
  called: number;
  mean_depth: number;
}

/// A BAM, CRAM or mitochondrial FASTA: what it is and what it covers.
export interface SeqInfo {
  kind: "Bam" | "Cram" | "Fasta";
  build: Build;
  indexed: boolean;
  reference: string | null;
  chromosomes: string[];
  mt_numbering: string | null;
  sites_requested: number;
  coverage: {
    sites: number;
    covered: number;
    called: number;
    reads_used: number;
    mean_depth_autosomes: number;
    whole_genome: boolean;
    by_chromosome: ChromDepth[];
    x_ratio: number | null;
    y_ratio: number | null;
  } | null;
  mt: { name: string; length: number; read: number; unreadable: number; mixed: number; differences: string[]; identity: number } | null;
  /// `low_depth`, `partial`, `no_index`, `mt_yoruba`, `mt_doubtful`, `no_autosomes`, `no_mt`, `mt_only`, `needs_base:<id>`.
  warnings: string[];
  seconds: number;
  threads: number;
}

/// What a position the file does not list means (dna_core::Listing).
export type Listing = "read" | "reference_blocks" | "whole_genome" | "variants_only";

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
  /// Positions deduced by imputation; the other figures count only what the file read.
  /// Missing in summaries saved before it existed.
  imputed?: number;
  skipped_lines: number;
  multi_sample_vcf: boolean;
  sparse: boolean;
  listing: Listing;
}

export interface Opened {
  file_name: string;
  path: string;
  summary: Summary;
  /// BAM, CRAM or mitochondrial FASTA; missing for chips and VCF (and in older saves).
  sequencing?: SeqInfo | null;
  /// The reference FASTA given for a CRAM.
  reference?: string | null;
  /// Restored from a saved analysis but the file is no longer where it was.
  missing?: boolean;
}

/// Shape of the analysis results. Raise it whenever a report gains or changes fields:
/// results kept on disk with another number are dropped instead of breaking the pages.
export const REPORT_VERSION = 6;

/// The language of a result (fields set by the interface, `lib/relocalize.ts`): what was
/// analysed stays analysed, and its texts follow the language chosen without analysing again.
export interface Localized {
  /** Language of the analysis; missing in results saved before 2-dic. */
  lang?: string;
  /** Language its texts are in now (missing: `lang`). */
  text_lang?: string;
  /** Saved before 2-dic: `lang` is the language of the saved analysis, and some texts (those of
   *  Medicines) cannot change language without analysing again. */
  legacy?: boolean;
}

/// Texts of the program's own tables in one language (`localized_texts`).
export interface LocalText {
  texts: string[];
  /// The program has no table in that language yet: they are the English ones.
  untranslated: boolean;
}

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
  /** Missing in analyses saved before the polygenic section existed. */
  polygenic?: PolygenicReport | null;
  extras?: ExtrasReport | null;
  extrasMode?: "normal" | "imputed";
  /// Missing in the analyses saved before the Neanderthal and Denisovan section.
  archaic?: ArchaicReport | null;
  traits?: TraitsReport | null;
  /// Missing in the analyses saved before the haplogroups section.
  haplogroups?: HaploReport | null;
  /// Missing in the analyses saved before the Ancient populations section.
  ancient?: AncientReport | null;
  /// Missing in the analyses saved before the Ancestry section.
  ancestry?: AncestryReport | null;
  ancestryMode?: "normal" | "imputed";
  /// Missing in the analyses saved before "Your traits in history".
  history?: HistoryReport | null;
  // Saves made before 1-dic may also carry `changes` (the «What's new since the last
  // analysis» block, removed by the author): it is ignored.
  /// Reference region chosen in History and Ancient populations (missing: none chosen).
  region?: { region: string; base: string | null } | null;
  /// Family and partner: the other people's files (where they are) and the results. Missing in older saves.
  family?: import("@/lib/familyApi").SavedFamily;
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

/// A database installed that the program no longer uses (it left the catalogue).
export interface UnusedBase {
  id: string;
  installed: Installed;
  folder: string;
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
/** The three levels in the order of their tabs: Fiable, Con dudas, Poco fiable. */
export const RELIABILITY_LEVELS: readonly Reliability[] = ["good", "fair", "poor"];
/** A level that may be missing: `null` when no database classifies the result (decided by
 *  the author, 25-nov: Fiable / Con dudas / Poco fiable only when the database says so). */
export type Level = Reliability | null;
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
  | "imputed"
  | "pseudogene"
  | "mt_numbering";

export interface ConditionName {
  en: string;
  local: string | null;
  origin: "official" | "automatic" | null;
  orpha_code: string | null;
  /** OMIM, Orphanet and MONDO codes (missing in analyses saved before MedlinePlus and HPO). */
  ids?: string[];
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
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
  reasons: Reason[];
  /** Taken from the ClinVar file of the other build ("GRCh38" or "GRCh37"). */
  lifted_from?: string;
}

export interface ClassicResult {
  id: string;
  gene: string;
  result: string;
  copies: number | null;
  reliability: Level;
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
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

export interface HealthReport extends Localized {
  clinvar_source: string;
  clinvar_version: string;
  clingen_version: string | null;
  matched_by_rsid: boolean;
  chip: boolean;
  sparse: boolean;
  listing: Listing;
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
  /// Missing in the analyses saved before GenCC and ClinGen Actionability.
  gencc?: GenccSection;
  actionability?: ActionabilitySection;
  /// The 84 ACMG SF v3.3 genes, and those of your results that count for the list (in its
  /// recessive genes, only two copies). Missing in older analyses.
  acmg_genes?: string[];
  acmg_in_results?: string[];
  /** Missing in analyses saved before MedlinePlus and HPO; null when not installed. */
  medlineplus?: MedlineGene[] | null;
  hpo?: HpoReport | null;
  /** Archaic variants about health (tab «Archaic variants»); missing in analyses saved before
   *  30-nov. */
  archaic?: HealthArchaic;
  /** Variants of the host that make the person more resistant or vulnerable to infections (tab
   *  «Defences against infections»); missing in analyses saved before 1-dic. */
  defences?: HealthDefences;
  /** GTEx: your variants that make a gene work more or less in some organ (tab «Activity by
   *  organ»); missing in analyses saved before 1-dic. */
  organ_activity?: OrganSection;
}

/// «Activity by organ» (GTEx): what one variant changes in one tissue.
export interface OrganTissueEffect {
  /** GTEx's name (`Brain_Cerebellum`), translated with `organ.tissue.*`. */
  tissue: string;
  /** Activity with your copies, relative to someone without the allele (1 = the same). */
  fold: number;
  afc: number;
  afc_se: number | null;
  /** GTEx's posterior inclusion probability: a number, not a level. */
  pip: number;
}

export interface OrganVariant {
  rsid: number | null;
  chrom: string;
  pos: number;
  reference: string;
  alternate: string;
  genotype: string;
  copies: number;
  imputed: boolean;
  tissues: OrganTissueEffect[];
}

export interface OrganGene {
  symbol: string;
  ensembl: string;
  /** Always null: GTEx gives no classification. */
  reliability: Level;
  reasons: string[];
  variants: OrganVariant[];
  medlineplus: { name: string; url: string } | null;
}

export interface OrganSection {
  /** GTEx, or the chain the file's build needs, not installed: nothing was read. */
  missing_base: string | null;
  genes: OrganGene[];
  /** Other genes your variants change, less or with less certainty (not shown). */
  other_genes: number;
  min_pip: number;
  min_fold: number;
}

/// An archaic variant with a studied effect on health: as `ArchaicEffect`, without the level of
/// the table (no database gives one): `null`, or Poco fiable when deduced by imputation.
export interface HealthArchaicVariant extends Omit<ArchaicEffect, "evidence" | "reliability"> {
  reliability: Level;
}

export interface HealthArchaic {
  /** The liftOver chain the file's build needs and that is not installed: nothing was read. */
  missing_base: string | null;
  /** Every variant of the table, read or not (`copies` null). */
  variants: HealthArchaicVariant[];
}

/// A variant of «Defences against infections»: what it does, what each number of copies means, and
/// how the file reads it. The level is ClinVar's when its entry is about the same effect, lowered by
/// the reading; `null` when no database gives one (Poco fiable if deduced by imputation).
export interface HealthDefence {
  id: string;
  genes: string[];
  reliability: Level;
  /** ClinVar's level, only when the reading of the file lowered it. */
  source_level: Reliability | null;
  /** Codes of `defences.reason.*`. */
  reasons: string[];
  title: string;
  what: string;
  none: string;
  one: string;
  two: string;
  tradeoff: string;
  population: string;
  infections: string;
  level_note: string;
  untranslated: boolean;
  rsid: number;
  chrom: number;
  pos: number;
  /** `G>A`, or `del32` for the deletion of CCR5. */
  change: string;
  /** The allele whose copies are counted. */
  allele: string;
  /** As written in the file; null = not in the file. */
  genotype: string | null;
  /** Copies of the allele; null = not read. */
  copies: number | null;
  imputed: boolean;
  stars: number | null;
  clinvar_id: number | null;
  references: { label: string; url: string }[];
}

export interface HealthDefences {
  /** Every variant of the table, read or not. */
  variants: HealthDefence[];
}

/// GenCC: one submission about a gene and a disease.
export interface GenccSource {
  submitter: string;
  classification: string;
  moi: string;
  date: string;
  url: string | null;
}

export interface GenccDisease {
  disease: ConditionName;
  mondo: string;
  moi: string[];
  best: string;
  sources: GenccSource[];
  reliability: Reliability;
  disagree: boolean;
  in_clingen: boolean;
}

export interface GenccGene {
  symbol: string;
  hgnc: string | null;
  clingen_curated: boolean;
  inheritance: string[];
  diseases: GenccDisease[];
}

export interface GenccSection {
  installed: boolean;
  version: string | null;
  genes: GenccGene[];
}

/// ClinGen Actionability: one assessment of a gene and a disease, for adults or children.
export interface ActionItem {
  disease: ConditionName;
  mondo: string | null;
  omim: string | null;
  assertion: string;
  context: "adult" | "pediatric";
  updated: string | null;
  url: string;
  matches_results: boolean;
  reliability: Reliability;
}

export interface ActionabilitySection {
  installed: boolean;
  version: string | null;
  genes: { symbol: string; items: ActionItem[] }[];
}

/// MedlinePlus Genetics (English only) about a gene of the results.
export interface MedlineText {
  name: string;
  url: string;
  /** In English, as MedlinePlus publishes it. */
  text: string;
  reviewed: string | null;
  /** `text` with its first two sentences in the language of the texts (`text_lang`), translated
   *  automatically; null: in English. Missing in results saved before 2-dic (lib/relocalize.ts). */
  lead?: MedlineLead | null;
}
/// A MedlinePlus text with its first two sentences translated automatically (`medline_leads`).
export interface MedlineLead {
  lead: string;
  /// The rest, in English as MedlinePlus publishes it (empty: there is no more).
  rest: string;
}
export interface MedlineCondition {
  summary: MedlineText;
  inheritance: string[];
  reliability: Level;
  /** ClinVar's level, only when the reading of your file lowered it. */
  source_level?: Reliability;
  /** The disease of your results it describes, if any. */
  matches: ConditionName | null;
}
export interface MedlineGene {
  symbol: string;
  summary: MedlineText | null;
  conditions: MedlineCondition[];
  reliability: Level;
}

/// Human Phenotype Ontology: signs and symptoms of the diseases of each gene.
export interface HpoTerm {
  name: string;
  /** The English name, when `name` is an official translation. */
  en: string | null;
  system: string | null;
}
export interface HpoAnnotation {
  term: string;
  /** PCS, TAS or IEA: how well the sign is documented (a label, not a level). */
  evidence: string;
  /** Only in analyses saved before 30-nov (a level per sign); not used. */
  reliability?: Reliability;
  source_level?: Reliability;
  negated: boolean;
  frequency: string | null;
  onset: string | null;
  sex: string | null;
}
export interface HpoDisease {
  id: string;
  name: ConditionName;
  /** Only in analyses saved before 30-nov, which also have diseases no result names; not used. */
  in_results?: boolean;
  annotations: HpoAnnotation[];
}
export interface HpoGene {
  symbol: string;
  /** The level of each one comes from the ClinVar findings that name it (`lib/hpo.ts`). */
  diseases: HpoDisease[];
  /** Other diseases of the gene in HPO, not in the report (since 30-nov, counted by name). */
  more: number;
}
export interface HpoReport {
  release: string | null;
  translation: string | null;
  terms: Record<string, HpoTerm>;
  genes: HpoGene[];
}

export interface GeneCall {
  gene: string;
  diplotype: string | null;
  /** `also`: HLA, other two-field alleles with the same typed exons. `evidence`: fuerza de la
   *  evidencia con la que CPIC da su función al alelo («Definitive», «Moderate»…), si la da. */
  alleles: { name: string; function: string; activity: string | null; also?: string[]; evidence?: string }[];
  phenotype: string | null;
  activity_score: string | null;
  consultation: string | null;
  /** Nivel de CPIC: la fuerza de la evidencia de la función de los dos alelos (la más baja),
   *  bajada por la lectura; `null` si CPIC no la da a alguno (informes de antes del 26-nov:
   *  lo que puso el programa según la lectura). */
  reliability: Level;
  /** El nivel de CPIC, solo cuando la lectura de tu fichero lo bajó. */
  source_level?: Reliability;
  notes: (
    | "not_readable_from_chip"
    | "no_positions_read"
    | "ambiguous"
    | "missing_positions"
    | "unseen_allele_types"
    | "from_reads"
    | "low_read_depth"
    | "fuzzy_copy_number"
    | "unexplained_variants"
    | "deletion_hidden"
    | "same_typed_exons"
    | "odd_reads"
    | "partly_covered"
    | "experimental"
    | "phase_ambiguous"
    | "own_panel"
    | "repeat_not_read"
    | "absent_as_reference"
    | "variants_only"
    | "imputed"
    | "mt_numbering"
  )[];
  positions_read: number;
  positions_total: number;
  missing: string[];
  /// Other phenotypes that also fit when the phase is unknown (NAT2).
  alternatives?: string[];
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
  reliability: Level;
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
  /** English originals of the translated texts (missing when none was, and before 2-dic). */
  en?: { drug: string; implications: Record<string, string>; recommendation: string; comments: string | null };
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
  /** English originals of `drugs` and `phenotypes` (missing when none was translated). */
  drugs_en?: string[];
  phenotypes_en?: string[];
  /** `text_en`: the English original, when `text` is a translation. */
  texts: { allele: string; text: string; text_en?: string; function: string | null }[];
  url: string;
  population: string | null;
  /** Nivel de evidencia de ClinPGx (1A-4) como nivel; `null` si no trae uno de sus niveles. */
  reliability: Level;
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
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
  reliability: Level;
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
  /** English originals of the texts, as DPWG wrote them (missing when none changed, and before
   *  2-dic); the card shows them under the program's summary. `drugs`: each medicine of `drug`. */
  en?: { drugs: string[]; description: string; recommendation: string; alt: [string, string] | null; evidence: string | null; relevance: string | null };
}

/** CYP2D6 as the reads of a BAM or CRAM show it. */
export interface Cyp2d6Detail {
  /** One entry per copy of the gene (a deletion is `*5`). */
  copies: string[];
  total_copies: number;
  /** Copies of CYP2D6 along the gene: exon 1 and intron 1, the body, exon 9 (null: no data). */
  profile: (number | null)[];
  baseline_depth: number;
  gene_depth: number;
  alternatives: number;
  unexplained: string[];
}

export interface HlaDetail {
  gene: string;
  alleles: { name: string; also: string[] }[];
  reads: number;
  depth: number;
  covered: number;
  margin: number;
  mismatch_rate: number;
  reliability: Reliability;
}

/** The genes that need the reads of a whole genome (present only for a BAM or CRAM). */
export interface SeqPgx {
  calls: GeneCall[];
  cyp2d6: Cyp2d6Detail | null;
  hla: HlaDetail[];
  hla_base_missing: boolean;
  cpic_missing: boolean;
  error: string | null;
}

export interface DrugsReport extends Localized {
  clinvar_version: string;
  matched_by_rsid: boolean;
  chip: boolean;
  listing: Listing;
  findings: Finding[];
  drug_total: number;
  genes: GeneInfo[];
  bases_used: { id: string; version: string }[];
  imputed_positions: number;
  /** `consultation_en`: gene -> English original of its translated `consultation`. */
  cpic: { calls: GeneCall[]; recommendations: DrugRecommendation[]; consultation_en?: Record<string, string> };
  cpic_installed: boolean;
  clinpgx: { installed: boolean; findings: ClinPgxFinding[]; total: number };
  /** `not_read`: absent in reports saved before 28-nov. `no_change_en`: English originals of
   *  `no_change`, when some is a translation. */
  dpwg: {
    installed: boolean;
    findings: DpwgFinding[];
    no_change: string[];
    no_change_en?: string[];
    unreadable: string[];
    not_read?: string[];
    /** The texts are the program's own summaries (21-dic). Missing in results saved before:
     *  their texts are put again from the English originals (lib/relocalize.ts). */
    own_words?: boolean;
  };
  /** Missing in reports saved before the FDA table was added. */
  fda?: FdaResult;
  /** Missing for a chip, a VCF and reports saved before CYP2D6 and HLA were read from the reads. */
  from_reads?: SeqPgx;
}

export interface FdaReading {
  gene: string;
  phenotype: string | null;
  /** Diplotype (`*1/*2`) or genotype read by rsid (`rs4149056 TC`). */
  value: string;
}

export interface FdaFinding {
  /** 1, 2 or 3: the section of the FDA table. */
  section: number;
  drug: string;
  genes: string[];
  subgroup: string;
  description: string;
  readings: FdaReading[];
  reliability: Reliability;
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
  imputed: boolean;
  translated?: boolean;
  /** English originals of the translated texts (missing when none was, and before 2-dic). */
  en?: { drug: string; subgroup: string; description: string };
}

export interface FdaResult {
  installed: boolean;
  findings: FdaFinding[];
  total: number;
  no_change: string[];
  /** English originals of `no_change`, when some is a translation. */
  no_change_en?: string[];
  unreadable: string[];
  /** Absent in reports saved before 28-nov. */
  not_read?: string[];
  url: string;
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
  reliability: Level;
  /** The database's level, only when the reading of your file lowered it (the card warns). */
  source_level?: Reliability;
  reasons: Reason[];
  allele_frequency: number | null;
  frequency_source: string | null;
  alphamissense: number | null;
  protein_change: string | null;
  cadd: number | null;
  in_clinvar: boolean;
}

/// Polygenic risk (crate dna-polygenic).
export interface PgsName {
  en: string;
  local: string | null;
  origin: "official" | "automatic" | null;
  orpha_code: string | null;
}

export interface PgsShare {
  code: string;
  pct: number;
}

export interface PgsMetric {
  kind: "or" | "hr" | "beta" | "auc" | "cindex" | "r2" | "partial_r" | "pseudo_r2" | "correlation";
  value: number;
  low: number | null;
  high: number | null;
}

export interface PgsEvaluation {
  ancestry: string;
  individuals: number | null;
  cases: number | null;
  independent: boolean;
  metrics: PgsMetric[];
}

export interface PgsPopScore {
  code: string;
  samples: number;
  z: number;
  percentile: number;
  agreement: number;
  density: number[];
}

/// Share of one ancestry component (0-1) with its standard error and 95 % interval.
export interface PgsComponent {
  code: string;
  samples: number;
  share: number;
  se: number;
  low: number;
  high: number;
}

export interface PgsAncestry {
  estimated: boolean;
  components: PgsComponent[];
  mixed: boolean;
  threshold: number;
  sites: number;
  spacing: number;
  chromosomes: number;
}

export interface PgsScore {
  /** Share (0-1) of the spread of the score that comes from the HLA region (absent before 26-nov). */
  hla_share?: number;
  id: string;
  name: string;
  trait_key: string;
  trait_name: PgsName;
  category: string;
  measure: boolean;
  sex: "female" | "male" | null;
  /** The tab that shows it: Polygenic risk (absent before 1-dic), Traits → Mind and behaviour,
   *  Health → Blood tests. For the last two, the share (0-1) of the differences between people
   *  it explains in its published evaluation, and whether that is with other factors too. */
  tab?: "polygenic" | "mind" | "blood_tests";
  r2?: number | null;
  r2_with_others?: boolean;
  method: string;
  citation: string;
  pmid: string;
  doi: string;
  licence_default: boolean;
  licence: string;
  variants: number;
  usable: number;
  in_panel: number;
  read: number;
  deduced: number;
  gwas_ancestry: PgsShare[];
  dev_ancestry: PgsShare[];
  eval_ancestry: PgsShare[];
  evaluations: PgsEvaluation[];
  /// Against the reference blended with your ancestry proportions.
  z: number;
  percentile: number;
  agreement: number;
  /// Percentile points that 9 in 10 reference people stay within between the score with your
  /// variants and the complete one; what sets the level of the reading. Missing in analyses
  /// saved before 2-dic.
  percentile_shift?: number;
  density: number[];
  /// % of the development cohort matching your ancestry, and the part of you (0-1) in
  /// groups under 10 % of it.
  dev_share: number;
  unrepresented: number;
  by_population: PgsPopScore[];
  reliability: Reliability;
  source_level?: Reliability | null;
  reasons: { code: string; value: number | null }[];
}

export interface PolygenicReport extends Localized {
  pgs_version: string;
  panel_version: string;
  bases_used: { id: string; version: string }[];
  imputed_positions: number;
  build: Build;
  sex: Sex;
  chip: boolean;
  /// Largest ancestry component.
  closest: string;
  ancestry_sites: number;
  ancestry: PgsAncestry;
  scores: PgsScore[];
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
  openDna: (path: string, reference?: string | null) => invoke<Opened>("open_dna", { path, reference: reference ?? null }),
  /// Stop reading a BAM or CRAM.
  cancelOpen: () => invoke<void>("cancel_open"),
  /// Positions of a BAM or CRAM genotyped so far.
  onSeqProgress: (cb: (p: { done: number; total: number }) => void): Promise<UnlistenFn> =>
    listen<{ done: number; total: number }>("seq-progress", (e) => cb(e.payload)),
  closeDna: () => invoke<void>("close_dna"),
  listBases: () => invoke<BaseView[]>("list_bases"),
  checkUpdates: () => invoke<Latest[]>("check_updates"),
  installBase: (id: string) => invoke<void>("install_base", { id }),
  cancelBase: (id: string) => invoke<void>("cancel_base", { id }),
  removeBase: (id: string) => invoke<void>("remove_base", { id }),
  /// Installed databases the program no longer uses; `removeBase` deletes one.
  listUnusedBases: () => invoke<UnusedBase[]>("list_unused_bases"),
  setBaseFolder: (id: string, path: string) => invoke<void>("set_base_folder", { id, path }),
  connectBase: (id: string, path: string) => invoke<void>("connect_base", { id, path }),
  /// A saved result in another language, without analysing it again (`lib/relocalize.ts`):
  /// texts of the program's own tables and of Medicines, disease names and HPO terms.
  localizedTexts: (lang: string, table: string, keys: string[]) => invoke<(LocalText | null)[]>("localized_texts", { lang, table, keys }),
  conditionNames: (lang: string, items: { en: string; ids: string[]; orpha_code: string | null }[]) =>
    invoke<{ names: ConditionName[]; orphanet_available: string | null }>("condition_names", { lang, items }),
  hpoNames: (lang: string, ids: string[]) => invoke<{ translation: string | null; names: Record<string, string> }>("hpo_names", { lang, ids }),
  /// The MedlinePlus texts of a Health result with their beginning in `lang` (`lib/relocalize.ts`).
  medlineLeads: (lang: string, items: { url: string; text: string }[]) => invoke<(MedlineLead | null)[]>("medline_leads", { lang, items }),
  analyseHealth: (lang: string, imputed: boolean) => invoke<HealthReport>("analyse_health", { lang, imputed }),
  analyseDrugs: (lang: string, imputed: boolean) => invoke<DrugsReport>("analyse_drugs", { lang, imputed }),
  analysePolygenic: (lang: string, imputed: boolean) => invoke<PolygenicReport>("analyse_polygenic", { lang, imputed }),
  savePdf: (path: string) => invoke<void>("save_pdf", { path }),
  printPage: () => invoke<void>("print_page"),
  cancelImputation: () => invoke<void>("cancel_imputation"),
  analyseExtras: (lang: string, imputed: boolean) => invoke<ExtrasReport>("analyse_extras", { lang, imputed }),
  onImputeProgress: (cb: (p: { done: number; total: number }) => void): Promise<UnlistenFn> =>
    listen<{ done: number; total: number }>("impute-progress", (e) => cb(e.payload)),
  onBaseProgress: (cb: (p: BaseProgress) => void): Promise<UnlistenFn> =>
    listen<BaseProgress>("base-progress", (e) => cb(e.payload)),
  analyseArchaic: (lang: string, imputed: boolean) => invoke<ArchaicReport>("analyse_archaic", { lang, imputed }),
  /// Always on the file as read: the imputation only deduces autosomal positions.
  analyseHaplogroups: (lang: string) => invoke<HaploReport>("analyse_haplogroups", { lang }),
  analyseTraits: (lang: string, imputed: boolean) => invoke<TraitsReport>("analyse_traits", { lang, imputed }),
  /// `o`, `a`, `b`, `ab` or `not_o`; null when the file cannot read it.
  bloodAbo: () => invoke<string | null>("blood_abo"),
  analyseAncient: (imputed: boolean) => invoke<AncientReport>("analyse_ancient", { imputed }),
  analyseAncestry: (lang: string, imputed: boolean) => invoke<AncestryReport>("analyse_ancestry", { lang, imputed }),
  cancelAncestry: () => invoke<void>("cancel_ancestry"),
  cancelAncient: () => invoke<void>("cancel_ancient"),
  analyseHistory: (lang: string, imputed: boolean) => invoke<HistoryReport>("analyse_history", { lang, imputed }),
};

// Ancient populations (AADR). Fields added later must stay optional: saved reports are
// never thrown away.
export interface AncientComponent {
  /** Source of a model: whg, anatolia_n, steppe, aasi… (texts `ancient.component.<key>`). */
  key: string;
  share: number;
  se: number | null;
  /** Left out of the fit: with it, its share came out below zero. */
  dropped?: boolean;
}

export interface AncientSourceGroup {
  key: string;
  groups: string[];
  people: number;
  lat: number;
  lon: number;
  date_bp: number;
}

/** The paper of a source of the world model: one entry per model it is a source of. */
export interface AncientSourcePaper {
  key: string;
  /** Published model it comes from (texts `ancient.model.<id>`). */
  model: string;
  paper: string;
  doi: string;
}

/**
 * The program's world model: the sources of all the published models rotated at once
 * (`id` is "world"; `paper` and `doi` are those of the method, Harney et al. 2021). Missing
 * in reports saved before it.
 */
export interface AncientWorldModel extends AncientModel {
  /** Sources of the bag present in the installed AADR, and the ones that were rotated. */
  pool: string[];
  candidates: string[];
  missing: string[];
  /** The fixed outgroups on the right of every model (AADR labels). */
  fixed: string[];
  /** Round of the rotation that gave the result: 1 = the deep sources, 2 = the whole bag. */
  stage?: number;
  /** Sources of the Iron Age and Roman times, only for round 2 (keys). */
  late?: string[];
  tried: number;
  fitting: number;
  alternatives: { parts: AncientPeopleShare[]; p_value: number }[];
  papers: AncientSourcePaper[];
}

/** First version of the section: the European three-component model only. */
export interface AncientComponents {
  parts: AncientComponent[];
  snps: number;
  snps_imputed: number;
  blocks: number;
  sources: AncientSourceGroup[];
  reliability: Reliability;
  reasons: string[];
}

/** A published model of a part of the world fitted to your genome (qpAdm). */
export interface AncientModel {
  /** europe, south_asia… (texts `ancient.model.<id>`). */
  id: string;
  /** World regions it is meant for. */
  regions: string[];
  paper: string;
  doi: string;
  /** Empty when it could not be fitted (see reasons). */
  parts: AncientComponent[];
  sources: AncientSourceGroup[];
  right: string[];
  snps: number;
  snps_imputed: number;
  blocks: number;
  chisq: number | null;
  dof: number;
  p_value: number | null;
  reliability: Reliability;
  reasons: string[];
  /** Sources of the model marked "Con dudas". */
  doubtful?: string[];
  /** false = the model is not meant for you (never proposed as the one that fits). */
  proposable?: boolean;
}

export interface AncientGroup {
  group_id: string;
  period: string;
  cultures: string[];
  country: string;
  country_code: string | null;
  /** World region of the place; missing in reports of the first version. */
  region?: string | null;
  locality: string;
  lat: number | null;
  lon: number | null;
  date_bp: number;
  date_from: number;
  date_to: number;
  people: number;
  snps: number;
  /** Genetic distance to you (principal components): the lower, the more alike. */
  distance: number;
  pc: [number, number];
  rank: number;
  outlier: boolean;
  reliability: Reliability;
  reasons: string[];
}

export interface AncientPerson {
  genetic_id: string;
  individual_id: string;
  group_id: string;
  period: string;
  cultures: string[];
  country: string;
  country_code: string | null;
  /** World region of the place; missing in reports of the first version. */
  region?: string | null;
  locality: string;
  lat: number | null;
  lon: number | null;
  date_bp: number;
  date_sd: number | null;
  date_text: string;
  sex: string;
  data_type: string;
  snps: number;
  distance: number;
  pc: [number, number];
  rank: number;
  assessment: string;
  publication: string;
  doi: string;
  y_haplogroup: string;
  mt_haplogroup: string;
  outlier: boolean;
  reliability: Reliability;
  reasons: string[];
}

export interface AncientCoverage {
  aadr_snps: number;
  snps_used: number;
  snps_imputed: number;
  snps_compared: number;
  ambiguous: number;
  mismatched: number;
  placed: number;
  people: number;
  groups: number;
  people_too_few: number;
  present_day_skipped: number;
}

export interface AncientReport {
  aadr_version: string;
  chip: boolean;
  lifted: boolean;
  imputed_positions: number;
  /** Every published model (since the second version of the section). */
  models?: AncientModel[];
  /** First version only: the European model. */
  components?: AncientComponents | null;
  you_pc: [number, number];
  groups: AncientGroup[];
  individuals: AncientPerson[];
  coverage: AncientCoverage;
  bases_used: { id: string; version: string }[];
  /** Peoples of history (missing in reports saved before them). */
  peoples?: AncientPeoples;
  /** The world model of ancient sources (missing in reports saved before it). */
  world?: AncientWorldModel;
}

/** A people of history and its share (texts `ancient.peoples.name.<key>`). */
export interface AncientPeopleShare {
  key: string;
  share: number;
  se: number | null;
}

/** The peoples of history of one part of the world fitted with qpAdm by rotation. */
export interface AncientPeopleFit {
  /** Area: iberia, italy, americas… */
  id: string;
  regions: string[];
  /** Model of the section whose outgroups are used, and its paper. */
  model: string;
  paper: string;
  doi: string;
  candidates: string[];
  /** Peoples of the area with too few people in the installed AADR. */
  missing: string[];
  /** World fit only: every people with enough people, of which `candidates` were rotated. */
  pool?: string[];
  right: string[];
  /** The model kept, largest share first; empty when nothing could be fitted. */
  parts: AncientPeopleShare[];
  /** Other models that also fit with the same number of peoples. */
  alternatives: { parts: AncientPeopleShare[]; p_value: number }[];
  tried: number;
  fitting: number;
  snps: number;
  snps_imputed: number;
  blocks: number;
  chisq: number | null;
  dof: number;
  p_value: number | null;
  reliability: Reliability;
  reasons: string[];
}

export interface AncientPeopleInfo {
  key: string;
  groups: string[];
  people: number;
  used: number;
  lat: number | null;
  lon: number | null;
  date_from: number;
  date_to: number;
  /** Zone on the map: a closed clockwise ring of [lon, lat]; empty with too few people. */
  area: [number, number][];
}

/** The mixtures of one era: only the people who lived then (each AADR person in the era of its date). */
export interface AncientPeriodPeoples {
  /** One of iron_age, roman, late_antiquity, medieval. */
  period: string;
  /** Its peoples with enough people in the installed AADR. */
  peoples: string[];
  /** The peoples as found in that era (people, labels, dates and zone); missing in the reports
   *  saved with the first mixtures by period, which the tab treats as old. */
  infos?: AncientPeopleInfo[];
  fits: AncientPeopleFit[];
  world: AncientPeopleFit | null;
}

export interface AncientPeoples {
  fits: AncientPeopleFit[];
  peoples: AncientPeopleInfo[];
  min_people: number;
  /** The mixture of the peoples of the whole world at once (missing in older reports). */
  world?: AncientPeopleFit;
  /** The mixtures of each era, oldest first (missing in older reports). */
  by_period?: AncientPeriodPeoples[];
}

// Extras: consanguinity, sex chromosomes, kinship, imputation, ClinVar changes.
export interface RohTract {
  chrom: string;
  chrom_index: number;
  start: number;
  end: number;
  length_mb: number;
  length_cm: number;
  markers: number;
  hets: number;
  density: number;
  lod: number | null;
  reliability: Reliability;
  source_level?: Reliability | null;
  reasons: string[];
}

export interface RohReport {
  tracts: RohTract[];
  markers: number;
  total_mb: number;
  total_cm: number;
  froh: number;
  f_long: number;
  longest_cm: number;
  estimate: "none" | "distant" | "first_cousins_once_removed" | "first_cousins" | "second_degree" | "first_degree";
  estimate_reliability: Reliability;
  estimate_source_level?: Reliability | null;
  lod_available: boolean;
  map_real: boolean;
  /** A whole genome in VCF: the runs were sought on a grid of common positions (absent in reports saved before 26-nov). */
  reference_grid?: boolean;
}

export interface SexFinding {
  kind: string;
  reliability: Reliability;
  source_level?: Reliability | null;
}

export interface SexReport {
  x_called: number;
  x_het: number;
  x_het_rate: number;
  x_haploid: number;
  y_total: number;
  y_called: number;
  y_rate: number;
  autosomal_het_rate: number;
  findings: SexFinding[];
}

export interface IbdSegment {
  chrom: string;
  chrom_index: number;
  start: number;
  end: number;
  length_cm: number;
  length_mb: number;
  markers: number;
  informative: number | null;
  kind: "half" | "full";
  reliability: Reliability;
  source_level?: Reliability | null;
  reasons: string[];
}

export interface KinshipReport {
  markers: number;
  discordant: number;
  /** Positions taken as the reference because a whole genome in VCF does not list them (absent before 26-nov). */
  assumed_reference?: number;
  kinship: number;
  ibs0: number;
  segments: IbdSegment[];
  total_cm: number;
  count: number;
  longest_cm: number;
  full_cm: number;
  relationship: string;
  alternatives: string[];
  reliability: Reliability;
  source_level?: Reliability | null;
  reasons: string[];
  map_real: boolean;
  frequencies: boolean;
  on_grch37: boolean;
}

export interface ImputationChrom {
  chrom: string;
  chrom_index: number;
  read: number;
  good: number;
  fair: number;
  poor: number;
}

export interface ImputationReport {
  done: boolean;
  read: number;
  deduced: number;
  good: number;
  fair: number;
  poor: number;
  chroms: ImputationChrom[];
}

export interface ClinvarClass {
  category: Category;
  stars: number;
}

export interface ClinvarChange {
  variation_id: number | null;
  rsid: number | null;
  chrom: string;
  pos: number;
  reference: string;
  alternate: string;
  genes: string[];
  conditions: ConditionName[];
  genotype: string;
  zygosity: "heterozygous" | "homozygous" | "hemizygous";
  imputed: number | null;
  kind: "more_serious" | "less_serious" | "reclassified" | "review" | "new" | "left";
  before: ClinvarClass | null;
  after: ClinvarClass | null;
  outside: "benign" | "likely_benign" | "benign_likely_benign" | "uncertain" | "other" | "withdrawn" | null;
  outside_stars: number | null;
  reliability: Reliability;
  reasons: Reason[];
}

export interface ClinvarChanges {
  available: boolean;
  source: string;
  previous_version: string;
  current_version: string;
  before_count: number;
  after_count: number;
  changes: ClinvarChange[];
}

export interface ExtrasReport extends Localized {
  build: Build;
  chip: boolean;
  on_grch37: boolean;
  map_real: boolean;
  roh: RohReport;
  sex: SexReport;
  imputation: ImputationReport;
  clinvar: ClinvarChanges;
  kinship: KinshipReport | null;
  bases_used: { id: string; version: string }[];
  imputed_positions: number;
}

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

export interface ArchaicReport extends Localized {
  sprime_version: string;
  chip: boolean;
  lifted: boolean;
  imputed_positions: number;
  estimates: ArchaicEstimate[];
  reference: ArchaicReference | null;
  regions: ArchaicRegion[];
  effects: ArchaicEffect[];
  /** The studied variants about health, shown in Health; absent in reports saved before 30-nov
   *  (those still have them in `effects`). */
  in_health?: { id: string; title: string }[];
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

// Traits section (crate dna-traits).
export interface TraitSnpUse {
  rsid: number;
  gene: string;
  /// The counted allele on the plus strand (`I` = the insertion N29insA).
  counted: string;
  /// How the HIrisPlex-S web tool names it (`rs12913832_T`).
  web: string;
  genotype: string | null;
  copies: number | null;
  imputed: boolean;
  assumed_reference: boolean;
  /// Very rare variant missing from the file, taken as absent.
  rare_assumed: boolean;
}

/// One HIrisPlex-S prediction (hair with its shade, skin). The eye colour model was removed for
/// patent EP2195448; reports saved before 21-dic-2026 may still carry it, and it is not shown.
export interface PigmentPrediction {
  model: "hair" | "skin";
  probabilities: [string, number][];
  predicted: string;
  probability: number;
  auc: number;
  /// Hair only: light and dark.
  shade: [string, number][] | null;
  /// Reading of the prediction guide (`blond_dark_blond`, `pale_darker`…).
  conclusion: string;
  reliability: Reliability;
  reasons: string[];
  snps: TraitSnpUse[];
  total: number;
  read: number;
  deduced: number;
}

export interface TraitResult {
  id: string;
  category: string;
  gene: string;
  rsid: number;
  chrom: number;
  pos37: number;
  reference: string;
  alt: string;
  effect: string;
  genotype: string;
  copies: number;
  reliability: Reliability;
  level: Reliability;
  imputed: boolean;
  assumed_reference: boolean;
  size_kind: string;
  size: number;
  where_common: string;
  male_only: boolean;
  refs: { pmid: number | null; cite: string }[];
}

export interface GwasStudy {
  pubmed: number | null;
  author: string;
  year: number | null;
  accession: string;
  allele: string | null;
  copies: number | null;
  /** p-value as −log10(p). */
  mlog: number;
  effect: number | null;
  beta: boolean;
  n: number | null;
  ancestry: string[];
  raf: number | null;
}

export interface GwasFinding {
  rsid: number;
  group: string;
  category: string;
  name: string;
  name_origin: "automatic" | "official" | "english";
  allele: string;
  genotype: string;
  copies: number;
  genes: string[];
  chrom: string;
  pos38: number | null;
  best_mlog: number;
  significant_pubs: number;
  studies: GwasStudy[];
  reliability: Reliability;
  imputed: boolean;
}

/// A variant a section leaves out because the file does not read it (`id`: the row of its table).
export interface UnreadSnp {
  id: string;
  gene: string;
  rsid: number;
}

export interface TraitsReport extends Localized {
  chip: boolean;
  build: Build;
  sex: Sex;
  imputed_positions: number;
  hair: PigmentPrediction | null;
  skin: PigmentPrediction | null;
  /// HIrisPlex-S models not computed, with the common variants the file lacks.
  blocked: { model: "hair" | "skin"; missing: number[] }[];
  hirisplex: { rsid: number; gene: string; used_by: string[]; genotype: string | null; imputed: boolean; rare: boolean }[];
  traits: TraitResult[];
  traits_missing: string[];
  /// Gene and rsID of each of `traits_missing` (absent in reports saved before 2-dic).
  traits_missing_snps?: UnreadSnp[];
  gwas: { installed: boolean; findings: GwasFinding[]; associations: number; variants: number; variants_read: number };
  genes: GeneInfo[];
  bases_used: { id: string; version: string }[];
  /** Blood groups; missing in reports saved before the tab existed. */
  blood?: BloodReport | null;
  /** Big Five variants of Mind and behaviour; missing in reports saved before 2-dic. */
  personality?: PersonalityReport | null;
}

/// Traits → Mind and behaviour: GWAS Catalog variants of four Big Five traits (no level: the
/// catalogue does not rate them). Names and texts come from the interface by `key`.
export type BigFiveKey = "extraversion" | "openness" | "agreeableness" | "conscientiousness";

export interface BigFiveStudy {
  pubmed: number | null;
  author: string;
  year: number | null;
  accession: string;
  journal: string | null;
  n: number | null;
  ancestry: string[];
  /** The study's allele on the file's strand, and your copies of it. */
  allele: string | null;
  copies: number | null;
  /** p-value as −log10(p). */
  mlog: number;
  /** +1 more of the trait per copy, −1 less, null not said. */
  direction: 1 | -1 | null;
  effect: number | null;
  unit: "sd" | "unit" | null;
}

export interface BigFiveVariant {
  rsid: number;
  genes: string[];
  genotype: string;
  allele: string;
  copies: number;
  /** `ambiguous`: A/T or C/G site; `unchecked`: not checked with 1000 Genomes. */
  strand: "checked" | "ambiguous" | "unchecked";
  imputed: boolean;
  studies: BigFiveStudy[];
}

export interface BigFiveTrait {
  key: BigFiveKey;
  /** Distinct variants of the trait in the catalogue. */
  catalogue: number;
  variants: BigFiveVariant[];
  unread: { rsid: number; genes: string[] }[];
}

export interface PersonalityReport {
  installed: boolean;
  traits: BigFiveTrait[];
}

// Haplogroups (mitochondria with PhyloTree, Y with YFull YTree and YBrowse). Every field a
// later version adds must be optional: saved reports are never thrown away.
export type HaploState = "derived" | "ancestral" | "other" | "unread";

export interface HaploMarker {
  name: string;
  synonyms: string[];
  pos: number;
  file_pos: number | null;
  rsid: number | null;
  ancestral: string;
  derived: string;
  yours: string | null;
  state: HaploState;
  unstable: boolean;
  back: number;
  reverted_later: boolean;
  recurrent: boolean;
}

export interface HaploAge {
  years: number;
  low: number | null;
  high: number | null;
}

export interface HaploOrigin {
  lat: number;
  lon: number;
  place: string;
  story: string;
  when: string | null;
  source: string;
}

export interface HaploBranch {
  name: string;
  depth: number;
  written: string;
  markers_total: number;
  markers_read: number;
  derived: number;
  ancestral: number;
  markers: HaploMarker[];
  reliability: Reliability;
  /** The level the markers gave, when the reading of the file lowered it (absent in older reports). */
  source_level?: Reliability | null;
  reasons: string[];
  formed: HaploAge | null;
  tmrca: HaploAge | null;
  origin: HaploOrigin | null;
  children: number;
}

export interface HaploNext {
  name: string;
  markers_total: number;
  markers_read: number;
  derived: number;
  ancestral: number;
}

export interface HaploTree {
  /** `ok`, `no_data`, `female`, `missing_bases` or `unknown_build`. */
  status: string;
  version: string;
  haplogroup: string;
  major: string;
  reliability: Reliability;
  /** The level the markers gave, when the reading of the file lowered it (absent in older reports). */
  source_level?: Reliability | null;
  reasons: string[];
  stop: string;
  path: HaploBranch[];
  next: HaploNext[];
  next_total: number;
  alternatives: { name: string; under: string; behind: number }[];
  unexplained: HaploMarker[];
  unexplained_total: number;
  positions_read: number;
  positions_total: number;
  path_for: number;
  path_against: number;
  missing: string[];
}

export interface HaploYMarker {
  marker: HaploMarker;
  branch: string;
  fit: string;
  reliability: Reliability;
}

export interface HaploReport extends Localized {
  chip: boolean;
  sex: "Female" | "Male" | "Unknown";
  build: string;
  lifted: boolean;
  mt: HaploTree;
  y: HaploTree;
  y_markers: HaploYMarker[];
  coverage: {
    mt_calls: number;
    mt_mixed: number;
    mt_in_tree: number;
    mt_turned?: number;
    mt_yoruba?: boolean;
    y_calls: number;
    y_mixed: number;
    y_placed: number;
    y_in_ybrowse: number;
    y_in_yfull: number;
    y_turned?: number;
    imputed_ignored: number;
  };
  bases_used: { id: string; version: string }[];
  // Reports saved before 30-nov may also have `aadr` and `kg` (the AADR and 1000 Genomes
  // tabs, since removed): nothing reads them.
}

// Present-day ancestry (crate dna-ancestry). Pages must also read reports saved by older
// versions: fields added later are optional.

/// Your share of one group of reference populations.
export interface AncestryComponent {
  code: string;
  /// europe, middle_east, africa, south_asia, central_asia, east_asia, siberia, america, oceania.
  continent: string;
  pops: string[];
  samples: number;
  share: number;
  se: number;
  low: number;
  high: number;
  /// Deduced from mixed people (1000 Genomes: Native American ancestry).
  from_mixed: boolean;
  lat: number | null;
  lon: number | null;
  reliability: Reliability;
  reasons: string[];
  /// AADR Human Origins (added later, optional): ISO code of its country, its kind (`country`,
  /// `area`: a region of it, `people`: living among others) and its region of the world.
  country?: string;
  kind?: "country" | "area" | "people";
  world_region?: string;
}

/// Your share of one country (AADR Human Origins): its components added up.
export interface AncestryCountry {
  /// ISO 3166-1 alpha-2.
  code: string;
  continent: string;
  /// Its components (codes), the country's own first.
  components: string[];
  samples: number;
  share: number;
  se: number;
  low: number;
  high: number;
  lat: number;
  lon: number;
  reliability: Reliability;
  reasons: string[];
}

/// How much one reference population resembles the file.
export interface AncestryPopulation {
  code: string;
  component: string | null;
  continent: string;
  region: string;
  lat: number | null;
  lon: number | null;
  samples: number;
  /// 1 = the most alike.
  rank: number;
  /// Log-likelihood below the most alike, per thousand positions.
  distance: number;
  mixed: boolean;
  reliability: Reliability;
  reasons: string[];
  /// AADR Human Origins (optional): the AADR group label (the code is `<label>@<component>`)
  /// and the ISO code of its country.
  label?: string;
  country?: string;
}

export interface AncestryReference {
  /// Database: imputation_panel (1000 Genomes), hgdp, sgdp, aadr_ho, estonian_biocentre.
  id: string;
  tab: "kg" | "hgdp" | "sgdp" | "ho" | "ebc";
  version: string;
  sites: number;
  deduced_sites: number;
  chromosomes: number;
  spacing: number;
  people: number;
  components: AncestryComponent[];
  populations: AncestryPopulation[];
  /// AADR Human Origins (optional): your share of each country, and the countries and peoples
  /// left out for having too few people.
  countries?: AncestryCountry[];
  few?: { code: string; country: string; people: number }[];
  /// Estonian Biocentre (optional): the people of each base it is made of.
  ebc?: AncestryJoint;
}

/// The reference with the Estonian Biocentre people: joined with the AADR Human Origins set
/// when it is installed (`aadr_version`), else alone.
export interface AncestryJoint {
  aadr_version?: string;
  aadr_people: number;
  ebc_people: number;
  /// Estonian Biocentre people who are also in the AADR set (counted there).
  duplicates: number;
  /// People of the Estonian Biocentre in each country (ISO).
  by_country: { code: string; people: number }[];
}

export interface AncestryReport {
  bases_used: { id: string; version: string }[];
  build: Build;
  sex: Sex;
  chip: boolean;
  imputed_positions: number;
  references: AncestryReference[];
}

// Your traits in history: what you carry of well-studied variants, where and when each allele
// appeared and spread (articles), its frequency by world region and period (AADR) and today
// (1000 Genomes, HGDP, SGDP). Every region is in the report: the page picks the reference one.
// Reports saved before `format` 2 were centred on the Iberian Peninsula and have another shape:
// the page only tells to analyse again (see `isWorldReport` in pages/History.tsx).
export interface HistoryCell {
  /// Region id, or "world".
  region: string;
  epoch: string;
  n: number;
  freq: number;
  low: number;
  high: number;
}

/// A place of the globe in one period, shared by every variant.
export interface HistoryPlace {
  lat: number;
  lon: number;
  region: string;
  epoch: string;
  groups: string[];
  /** Present-day country of the place (absent in a report saved before 2-dic). */
  country_code?: string | null;
}

export interface HistoryCarrier {
  id: string;
  group: string;
  country: string;
  /// Calendar year, negative = BC.
  year: number;
  copies: number;
  /// Positions of the AADR set read in this person (missing in older reports).
  snps?: number;
}

/// One region (or "world") for one variant.
export interface HistoryRegionSummary {
  region: string;
  n: number;
  epochs: number;
  first: HistoryCarrier | null;
  /// Oldest carrier confirmed by another one (provisional criterion); missing in older reports.
  first_confirmed?: HistoryCarrier | null;
  /// Carriers in the window that starts at `first_confirmed`.
  first_carriers?: number;
  /// People of the region with the allele.
  carriers?: number;
  common_from: string | null;
  reliability: Reliability;
  reasons: string[];
}

export interface HistoryAncient {
  found: boolean;
  /** The installed AADR could not be read. */
  error?: boolean;
  cells: HistoryCell[];
  /// [index in HistoryReport.places, people with data, frequency].
  points: [number, number, number][];
  /// Every region (also without data) and then "world".
  regions: HistoryRegionSummary[];
  total_n: number;
}

export interface HistoryTodayPop {
  /// imputation_panel (1000 Genomes), hgdp or sgdp.
  source: string;
  code: string;
  region: string | null;
  freq: number;
  people: number;
}

export interface HistoryTodayRegion {
  region: string;
  /// imputation_panel, hgdp, sgdp, or thousand_genomes (a continent of the sites table).
  source: string;
  freq: number;
  people: number | null;
  pops: string[];
}

export interface HistoryToday {
  continents: [string, number][] | null;
  pops: HistoryTodayPop[];
  by_region: HistoryTodayRegion[];
}

export interface HistoryArrival {
  region: string;
  /// One of the peoples of `HistoryReport.peoples` (hunter_gatherers, farmers, steppe,
  /// west_eurasians…; texts `history.people.<id>`).
  people: string;
  year: number | null;
  references: { label: string; url: string }[];
}

export interface HistoryVariant {
  id: string;
  rsid: number;
  gene: string;
  chrom: number;
  pos37: number;
  reference: string;
  alt: string;
  allele: string;
  category: string;
  genotype: string;
  copies: number;
  imputed: boolean;
  /** Not listed in a VCF of differences: taken as the reference, not read. */
  assumed_reference?: boolean;
  title: string;
  trait: string;
  history: string;
  note: string;
  untranslated: boolean;
  evidence: Reliability;
  study_reliability: Reliability;
  study_reasons: string[];
  references: { label: string; url: string }[];
  arrivals: HistoryArrival[];
  aadr: HistoryAncient | null;
  today: HistoryToday | null;
}

export interface HistoryEpoch {
  id: string;
  /// Calendar years, negative = BC; null = open.
  start: number | null;
  end: number | null;
  /// Years before present: older (null = open) and younger (0 = today).
  older: number | null;
  younger: number;
}

export interface HistoryReport extends Localized {
  /// 2 = world regions and equal periods; missing in the reports saved before.
  format?: number;
  chip: boolean;
  build: Build;
  imputed_positions: number;
  aadr_samples: number;
  regions: string[];
  epochs: HistoryEpoch[];
  peoples: { id: string; from: [number, number] }[];
  places: HistoryPlace[];
  variants: HistoryVariant[];
  unread: string[];
  unread_titles: string[];
  /// Gene and rsID of each of `unread` (absent in reports saved before 2-dic).
  unread_snps?: UnreadSnp[];
  thousand_genomes_installed: boolean;
  panel_installed: boolean;
  hgdp_installed: boolean;
  sgdp_installed: boolean;
  genes: { symbol: string; chrom: number; start: number; end: number; variants: string[] }[];
  genes_installed: boolean;
  bases_used: { id: string; version: string }[];
}

// Blood groups (Traits, tab of their own). Every field a later version adds must be optional.
export interface BloodRead {
  rsid: number;
  gene: string;
  chrom: number;
  pos37: number;
  reference: string;
  alt: string;
  genotype: string;
  counted: string;
  marks: string;
  change: string;
  copies: number | null;
  imputed: boolean;
  assumed_reference: boolean;
}

export interface BloodResult {
  id: string;
  system: string;
  isbt: string;
  gene: string;
  phenotype: string;
  result: string;
  antigens: [string, string];
  reliability: Level;
  level: Level;
  imputed: boolean;
  reads: BloodRead[];
  missing: number[];
  reasons: string[];
  refs: { pmid: number | null; cite: string }[];
}

export interface BloodReport {
  results: BloodResult[];
  missing: string[];
}
