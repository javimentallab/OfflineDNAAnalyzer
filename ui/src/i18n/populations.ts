// Names of the populations of the AADR Human Origins set and of the Estonian Biocentre in
// each language, by group label (`Greek_Crete`). Only the labels without a key in
// `ancestry.pop` of the interface texts. Names of peoples and places as used in each language.
// One file per language (`zh-CN.json` for Chinese), all bundled: they are small.
const FILES = import.meta.glob<Record<string, string>>("./populations/*.json", { eager: true, import: "default" });

/// Table by language without its region (`zh`), as the interface asks for them.
const TABLES: Record<string, Record<string, string>> = {};
for (const [path, table] of Object.entries(FILES)) {
  const code = path.replace("./populations/", "").replace(".json", "");
  TABLES[code.split("-")[0]] = table;
}

/// The name of a population label in `lang`, or undefined when the table does not have it.
export function populationName(label: string, lang: string): string | undefined {
  return TABLES[lang.split("-")[0]]?.[label];
}
