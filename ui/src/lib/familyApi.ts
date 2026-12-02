// Family and partner: the files of other people loaded besides yours (one list, shared with
// the kinship tab of Extras) and the report of the section. Mirrors crates/dna-family.
import { invoke } from "@tauri-apps/api/core";
import type { Build, Category, ConditionName, KinshipReport, Localized, Reliability, Sex, Summary } from "@/lib/api";

export type Role = "partner" | "father" | "mother" | "sibling" | "child" | "other";
export const ROLES: readonly Role[] = ["partner", "father", "mother", "sibling", "child", "other"];

export interface FamilyFile {
  id: number;
  path: string;
  file_name: string;
  label: string;
  role: Role;
  summary: Summary;
  /// Restored from a saved analysis but the file is no longer where it was.
  missing?: boolean;
}

export interface PersonInfo {
  /// 0 is you.
  id: number;
  label: string;
  role: Role | null;
  sex: Sex;
  build: Build;
  chip: boolean;
  markers: number;
}

export type Dose = "none" | "one" | "two_unknown_phase" | "two";
export type GeneReason = "same_variant" | "phase_unknown" | "also_dominant" | "carrier_women" | "sex_unknown" | "same_sex" | "weak_reading" | "imputed" | "hemizygous_man";

export interface CarrierVariant {
  variation_id: number | null;
  rsid: number | null;
  chrom: string;
  pos: number;
  reference: string;
  alternate: string;
  genotype: string;
  copies: number;
  zygosity: "heterozygous" | "homozygous" | "hemizygous";
  significance: string;
  category: Category;
  stars: number;
  allele_frequency: number | null;
  frequency_source: string | null;
  imputed: number | null;
  reliability: Reliability;
  /** ClinVar's own level, only when the reading lowered it. */
  source_level?: Reliability;
  reasons: string[];
  /// Which of your parents passed it to you (with their files; missing otherwise).
  origin?: Origin;
}

export interface ChildRisk {
  affected: number | null;
  affected_max: number | null;
  carrier: number | null;
  sons_affected: number | null;
  daughters_affected: number | null;
  daughters_carriers: number | null;
}

export interface CarrierGene {
  gene: string;
  mode: "autosomal_recessive" | "x_linked";
  inheritance: string[];
  conditions: ConditionName[];
  you: CarrierVariant[];
  partner: CarrierVariant[];
  you_dose: Dose;
  partner_dose: Dose;
  risk: ChildRisk;
  you_reliability: Reliability | null;
  partner_reliability: Reliability | null;
  reliability: Reliability;
  /** The gene's level from ClinVar's alone, only when the reading lowered it. */
  source_level?: Reliability;
  reasons: GeneReason[];
}

export interface CoupleReport {
  partner: number;
  you_sex: Sex;
  partner_sex: Sex;
  genes: CarrierGene[];
  only_you: string[];
  only_partner: string[];
  clinvar_source: string;
  clinvar_version: string;
  pathogenic_total: number;
  tested_you: number;
  tested_partner: number;
}

export type PhaseReason =
  | "one_parent"
  | "many_inconsistencies"
  | "parent_not_confirmed"
  | "few_shared"
  | "male_x"
  | "roles_swapped"
  | "father_not_male"
  | "mother_not_female";

export interface PhaseChrom {
  chrom: string;
  chrom_index: number;
  compared: number;
  het: number;
  phased: number;
  inconsistent: number;
  span_cm: number;
  reliability: Reliability;
  source_level?: Reliability | null;
  reasons: PhaseReason[];
}

export type Origin = "father" | "mother" | "both" | "neither" | "unknown";

export interface VariantOrigin {
  genes: string[];
  conditions: ConditionName[];
  category: Category;
  variation_id: number | null;
  rsid: number | null;
  chrom: string;
  pos: number;
  reference: string;
  alternate: string;
  genotype: string;
  copies: number;
  zygosity: "heterozygous" | "homozygous" | "hemizygous";
  stars: number;
  father_genotype: string | null;
  mother_genotype: string | null;
  father_copies: number | null;
  mother_copies: number | null;
  origin: Origin;
  health_reliability: Reliability;
  reliability: Reliability;
  source_level?: Reliability | null;
  reasons: string[];
}

export interface PhaseReport {
  father: number | null;
  mother: number | null;
  parents_confirmed: [number, boolean | null][];
  chroms: PhaseChrom[];
  compared: number;
  het: number;
  phased: number;
  inconsistent: number;
  reliability: Reliability | null;
  source_level?: Reliability | null;
  reasons: PhaseReason[];
  origins: VariantOrigin[];
}

export interface Pair {
  a: number;
  b: number;
  kinship: KinshipReport | null;
  error: "no_liftover" | "no_overlap" | null;
}

export interface Triangle {
  people: [number, number, number];
  chrom: string;
  chrom_index: number;
  start: number;
  end: number;
  length_cm: number;
  reliability: Reliability;
  reasons: ("short" | "parent_involved" | "approx_map")[];
}

export type Side = "paternal" | "maternal" | "both" | "unknown";

export interface SegmentSide {
  with: number;
  chrom: string;
  chrom_index: number;
  start: number;
  end: number;
  length_cm: number;
  side: Side;
  informative: number;
  off_paternal: number;
  off_maternal: number;
  reliability: Reliability;
}

export interface FamilyReport extends Localized {
  people: PersonInfo[];
  carriers: CoupleReport[];
  clinvar_missing: boolean;
  phase: PhaseReport | null;
  pairs: Pair[];
  triangles: Triangle[];
  sides: SegmentSide[];
  bases_used: { id: string; version: string }[];
  map_real: boolean;
  on_grch37: boolean;
  imputed_positions: number;
}

/// What is kept with the saved analysis: where the files are, their names and roles.
export interface SavedFamily {
  files: Omit<FamilyFile, "missing">[];
  report: FamilyReport | null;
  mode: "normal" | "imputed";
}

export const familyApi = {
  list: () => invoke<FamilyFile[]>("family_list"),
  add: (path: string, role: Role, label: string, id?: number) => invoke<FamilyFile>("family_add", { path, role, label, id: id ?? null }),
  update: (id: number, role: Role, label: string) => invoke<void>("family_update", { id, role, label }),
  remove: (id: number) => invoke<void>("family_remove", { id }),
  analyse: (lang: string, imputed: boolean) => invoke<FamilyReport>("analyse_family", { lang, imputed }),
  exportPhase: (path: string) => invoke<number>("family_export_phase", { path }),
};
