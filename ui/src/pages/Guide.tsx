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

const LATIN = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("");
/// Letters of their own (sorted apart) in each language written with the Latin alphabet,
/// besides A–Z. A letter with an accent that is not here is filed under the letter without it.
const OWN_LETTERS: Record<string, string[]> = {
  es: ["Ñ"],
  sv: ["Å", "Ä", "Ö"],
  fi: ["Å", "Ä", "Ö"],
  da: ["Æ", "Ø", "Å"],
  nb: ["Æ", "Ø", "Å"],
  pl: ["Ą", "Ć", "Ę", "Ł", "Ń", "Ó", "Ś", "Ź", "Ż"],
  cs: ["Č", "CH", "Ř", "Š", "Ž"],
  hu: ["CS", "DZ", "DZS", "GY", "LY", "NY", "Ö", "SZ", "TY", "Ü", "ZS"],
  tr: ["Ç", "Ğ", "İ", "Ö", "Ş", "Ü"],
  vi: ["Ă", "Â", "Đ", "Ê", "Ô", "Ơ", "Ư"],
};
/// Languages not written with the Latin alphabet: the bar shows only the letters of the titles.
const OTHER_SCRIPT = new Set(["ru", "uk", "th", "hi", "ko", "ar", "he"]);
/// Chinese and Japanese: every character would be a letter of its own, so no letters.
const NO_LETTERS = new Set(["zh", "ja"]);
/// The first consonants of Korean, in the order of the syllables (가 = ㄱ).
const KO_INITIALS = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";

/// The letter a title is filed under in `lng`: its first letter, without the accents the
/// language does not count as a letter of their own (Spanish Ñ, Swedish Ä, Polish Ł stay); in
/// Czech and Hungarian a double letter (CH, SZ); in Korean the first consonant of the syllable;
/// in Thai the consonant, not the vowel written before it.
function initial(title: string, lng: string, collator: Intl.Collator): string {
  const lang = lng.split("-")[0];
  const at = title.search(/\p{L}/u);
  if (at < 0) return "#";
  let rest = title.slice(at).toLocaleUpperCase(lng);
  if (lang === "th") rest = rest.replace(/^[เ-ไ]/u, "");
  const c = [...rest][0];
  if (lang === "ko") {
    const syllable = c.charCodeAt(0) - 0xac00;
    if (syllable >= 0 && syllable < 11172) return KO_INITIALS[Math.floor(syllable / 588)];
  }
  const own = OWN_LETTERS[lang] ?? [];
  const double = own.filter((l) => l.length > 1).sort((a, b) => b.length - a.length).find((l) => rest.startsWith(l));
  if (double) return double;
  const plain = c.normalize("NFD").replace(/\p{Diacritic}/gu, "").normalize("NFC") || c;
  return [plain, ...own].find((l) => [...l].length === 1 && collator.compare(c, l) === 0) ?? c;
}

export default function GuidePage() {
  const { t, i18n } = useTranslation();
  const lng = i18n.language;
  const lang = lng.split("-")[0];
  const collator = React.useMemo(() => new Intl.Collator(lng, { sensitivity: "base" }), [lng]);
  // In alphabetical order of their title in the interface language, with a bar of letters on
  // the right to jump to one (asked by the author, 25-nov: there are many notions). A–Z and the
  // language's own letters in the Latin alphabet; in other alphabets, the letters of the titles;
  // none in Chinese and Japanese.
  const sorted = React.useMemo(() => [...TOPICS].sort((a, b) => collator.compare(t(`guide.${a}.title`), t(`guide.${b}.title`))), [t, collator]);
  const letters = !NO_LETTERS.has(lang);
  const letterOf = (k: string) => initial(t(`guide.${k}.title`), lng, collator);
  const present = new Set(sorted.map(letterOf));
  const alphabet = letters
    ? [...new Set([...(OTHER_SCRIPT.has(lang) ? [] : [...LATIN, ...(OWN_LETTERS[lang] ?? [])]), ...present])].sort(collator.compare)
    : [];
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
            className={cn("rounded-md px-3 py-1.5 text-start text-sm transition-colors hover:bg-accent", active === k && "bg-accent font-medium")}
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
          const first = letters && (i === 0 || letterOf(sorted[i - 1]) !== letter);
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
      {letters && (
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
      )}
    </div>
  );
}
