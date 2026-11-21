// Names of the populations of the AADR Human Origins set and of the Estonian Biocentre in
// each language, by group label (`Greek_Crete`). Only the labels without a key in
// `ancestry.pop` of the interface texts. Spanish only for now; the other languages at the end
// of the project. Names of peoples and places as used in each language.
import es from "./populations/es.json";

const TABLES: Record<string, Record<string, string>> = { es };

/// The name of a population label in `lang`, or undefined when the table does not have it.
export function populationName(label: string, lang: string): string | undefined {
  return TABLES[lang.split("-")[0]]?.[label];
}
