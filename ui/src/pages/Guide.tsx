import * as React from "react";
import { useTranslation } from "react-i18next";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui";
import { cn } from "@/lib/utils";

/// Basic notions to read the results. Texts live in the translations (`guide.*`), one
/// paragraph per line break pair.
export const TOPICS = [
  "dna",
  "chromosome",
  "gene",
  "reference",
  "variant",
  "rsid",
  "allele",
  "genotype",
  "copies",
  "inheritance",
  "carrier",
  "penetrance",
  "classification",
  "stars",
  "frequency",
  "prediction",
  "reliability",
  "chip_limits",
  "imputation",
  "sequencing_files",
  "read_depth",
  "tandem_repeat",
  "repeat_expansion",
  "premutation",
  "gene_validity",
  "acmg",
  "actionability",
  "pharmacogenomics",
  "star_alleles",
  "cyp2d6_copies",
  "hla_typing",
  "metabolizer",
  "recommendation_strength",
  "evidence_levels",
  "polygenic_score",
  "percentile",
  "reference_population",
  "admixed_ancestry",
  "reference_populations",
  "closest_population",
  "country_reference",
  "score_agreement",
  "not_diagnosis",
  "saved_encryption",
  "roh",
  "centimorgan",
  "sex_chromosomes",
  "ibd",
  "kinship_coefficient",
  "carrier_couple",
  "phasing",
  "triangulation",
  "clinvar_updates",
  "archaic_ancestry",
  "introgression",
  "archaic_genomes",
  "trait_models",
  "gwas",
  "effect_size",
  "haplogroup",
  "haplogroup_markers",
  "ancient_haplogroups",
  "ancient_dna",
  "ancient_affinity",
  "three_components",
  "allele_through_time",
  "reference_region",
  "phenotype",
  "drug_label",
  "blood_group",
  "haplogroup_frequency",
  "analysis_changes",
] as const;

export default function GuidePage() {
  const { t } = useTranslation();
  const [active, setActive] = React.useState<string>(TOPICS[0]);
  const refs = React.useRef<Record<string, HTMLDivElement | null>>({});
  return (
    <div className="mx-auto flex max-w-5xl gap-8 p-8">
      <nav className="no-print sticky top-8 hidden h-fit w-56 shrink-0 flex-col gap-0.5 lg:flex">
        {TOPICS.map((k) => (
          <button
            key={k}
            onClick={() => {
              setActive(k);
              refs.current[k]?.scrollIntoView({ behavior: "smooth", block: "start" });
            }}
            className={cn(
              "rounded-md px-3 py-1.5 text-left text-sm transition-colors hover:bg-accent",
              active === k && "bg-accent font-medium",
            )}
          >
            {t(`guide.${k}.title`)}
          </button>
        ))}
      </nav>
      <div className="min-w-0 flex-1 space-y-4">
        <div className="space-y-1">
          <h1 className="text-2xl font-semibold">{t("guide.page_title")}</h1>
          <p className="text-muted-foreground">{t("guide.page_intro")}</p>
        </div>
        {TOPICS.map((k) => (
          <div key={k} ref={(el) => void (refs.current[k] = el)} className="scroll-mt-6">
            <Card>
              <CardHeader className="pb-2">
                <CardTitle>{t(`guide.${k}.title`)}</CardTitle>
              </CardHeader>
              <CardContent className="space-y-2 text-sm leading-relaxed">
                {t(`guide.${k}.body`)
                  .split("\n\n")
                  .map((p, i) => (
                    <p key={i}>{p}</p>
                  ))}
                <p className="rounded-md bg-muted/60 px-3 py-2 text-xs">
                  <span className="font-medium">{t("guide.example")}:</span> {t(`guide.${k}.example`)}
                </p>
              </CardContent>
            </Card>
          </div>
        ))}
      </div>
    </div>
  );
}
