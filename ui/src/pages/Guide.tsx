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
  "variance_explained",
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
  "archaic_variant",
  "trait_models",
  "measured_accuracy",
  "gwas",
  "effect_size",
  "eqtl",
  "haplogroup",
  "haplogroup_markers",
  "ancient_dna",
  "ancient_affinity",
  "three_components",
  "historic_peoples",
  "world_model",
  "allele_through_time",
  "reference_region",
  "phenotype",
  "drug_label",
  "blood_group",
  "host_defences",
] as const;

/// The letter a title is filed under: its first letter, without accents (Ñ stays Ñ).
function initial(title: string): string {
  const c = (title.match(/\p{L}/u)?.[0] ?? "#").toUpperCase();
  return c === "Ñ" ? c : c.normalize("NFD").replace(/\p{Diacritic}/gu, "");
}

export default function GuidePage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  // In alphabetical order of their title in the interface language, with an A–Z bar on the
  // right to jump to a letter (asked by the author, 25-nov: there are many notions).
  const sorted = React.useMemo(
    () => [...TOPICS].sort((a, b) => t(`guide.${a}.title`).localeCompare(t(`guide.${b}.title`), lng, { sensitivity: "base" })),
    [t, lng],
  );
  const alphabet = (lng.startsWith("es") ? "ABCDEFGHIJKLMNÑOPQRSTUVWXYZ" : "ABCDEFGHIJKLMNOPQRSTUVWXYZ").split("");
  const letterOf = (k: string) => initial(t(`guide.${k}.title`));
  const present = new Set(sorted.map(letterOf));
  const [active, setActive] = React.useState<string>(sorted[0]);
  const refs = React.useRef<Record<string, HTMLElement | null>>({});
  const go = (key: string) => refs.current[key]?.scrollIntoView({ block: "start" });
  return (
    <div className="mx-auto flex max-w-6xl gap-6 p-8">
      <nav className="no-print sticky top-8 hidden h-fit max-h-[calc(100vh-4rem)] w-56 shrink-0 flex-col gap-0.5 overflow-y-auto lg:flex">
        {sorted.map((k) => (
          <button
            key={k}
            onClick={() => {
              setActive(k);
              go(k);
            }}
            className={cn("rounded-md px-3 py-1.5 text-left text-sm transition-colors hover:bg-accent", active === k && "bg-accent font-medium")}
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
        {sorted.map((k, i) => {
          const letter = letterOf(k);
          const first = i === 0 || letterOf(sorted[i - 1]) !== letter;
          return (
            <React.Fragment key={k}>
              {first && (
                <h2 ref={(el) => void (refs.current[`letter-${letter}`] = el)} className="scroll-mt-6 border-b pt-2 pb-1 text-xl font-semibold text-primary">
                  {letter}
                </h2>
              )}
              <div ref={(el) => void (refs.current[k] = el)} className="scroll-mt-6">
                <Card>
                  <CardHeader className="pb-2">
                    <CardTitle>{t(`guide.${k}.title`)}</CardTitle>
                  </CardHeader>
                  <CardContent className="space-y-2 text-sm leading-relaxed">
                    {t(`guide.${k}.body`)
                      .split("\n\n")
                      .map((para, j) => (
                        <p key={j}>{para}</p>
                      ))}
                    <p className="rounded-md bg-muted/60 px-3 py-2 text-xs">
                      <span className="font-medium">{t("guide.example")}:</span> {t(`guide.${k}.example`)}
                    </p>
                  </CardContent>
                </Card>
              </div>
            </React.Fragment>
          );
        })}
      </div>
      <nav aria-label={t("guide.alphabet")} className="no-print sticky top-8 flex h-[calc(100vh-4rem)] shrink-0 flex-col items-center">
        {alphabet.map((l) =>
          present.has(l) ? (
            <button key={l} onClick={() => go(`letter-${l}`)} className="grid max-h-7 min-h-0 w-7 flex-1 place-items-center rounded text-sm leading-none font-semibold text-primary hover:bg-accent">
              {l}
            </button>
          ) : (
            <span key={l} className="grid max-h-7 min-h-0 w-7 flex-1 place-items-center text-sm leading-none text-muted-foreground/40">
              {l}
            </span>
          ),
        )}
      </nav>
    </div>
  );
}
