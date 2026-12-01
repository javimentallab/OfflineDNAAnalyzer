// The one-sentence explanations of the hover tips (texts `tip.*`): what a database is, from
// the ids, tab names and labels the pages use for it.
import type { TFunction } from "i18next";

/// Translation keys shared by the sources of the same family (clinvar_grch37 -> clinvar).
export function family(id: string): string {
  if (id.startsWith("hpo_")) return "hpo_translation";
  for (const f of ["clinvar", "orphanet", "alphamissense", "cadd", "genes", "liftover"]) if (id.startsWith(f)) return f;
  return id;
}

/// Tab ids and names that are not a database id → the key of that database in `tip.base`.
const ALIAS: Record<string, string> = {
  clingen: "clingen_validity",
  actionability: "clingen_actionability",
  "clingen actionability": "clingen_actionability",
  gnomad: "gnomad_exomes",
  refseq: "genes",
  medlineplus: "medlineplus_genetics",
  organ_activity: "gtex_eqtl",
  repeats: "strchive",
  fda: "fda_pgx",
  hla: "imgt_hla",
  clinpgx: "clinpgx_clinical",
  pgs: "pgs_catalog",
  kg: "thousand_genomes",
  vindija: "archaic_vindija",
  denisova: "archaic_denisova",
  yfull: "yfull_ytree",
  ybrowse: "ybrowse_snps",
  ho: "aadr_ho",
  ebc: "estonian_biocentre",
  orpha: "orphanet",
  // Tables made for the program from papers (Neanderthal and Denisovan, Your traits in history).
  archaic: "studies",
  archaic_studies: "studies",
  history_table: "studies",
  history_studies: "studies",
};

/// What a database is, in one sentence; "" when there is none for this id.
export function baseTip(t: TFunction, id: string): string {
  const k = id.toLowerCase();
  return t(`tip.base.${ALIAS[k] ?? family(k)}`, { defaultValue: "" });
}
