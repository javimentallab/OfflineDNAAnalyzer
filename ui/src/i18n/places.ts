// The places of the AADR (where each ancient person was found, `locality`) in each language, by
// the exact English text of the AADR: the generic words translated and put in the order of the
// language («Hajdú-Bihar County» → «condado de Hajdú-Bihar»), the proper names as they are, the
// brackets and commas where the AADR puts them, so they split the same way (made with
// tools/translate/aadr_places, decided by the author, 2-dic). A text the table does not have
// (another version of the AADR) is shown as the AADR writes it. One file per language without
// its region (`zh.json` for `zh-CN`); in English, the text of the AADR. Each table is loaded the
// first time a page asks for it.
import * as React from "react";
import { useTranslation } from "react-i18next";

type Table = Record<string, string>;
const FILES = import.meta.glob<Table>("./places/*.json", { import: "default" });
const loaded: Record<string, Table> = {};

const fileOf = (lang: string) => `./places/${lang.split("-")[0]}.json`;

/// Whether the program has the places of the AADR in `lang`.
export function hasPlaceNames(lang: string): boolean {
  return fileOf(lang) in FILES;
}

/// The places of the AADR in the interface language (English text → translation), or null
/// when it has none (English) or while it loads.
export function usePlaceNames(): Table | null {
  const { i18n } = useTranslation();
  const file = fileOf(i18n.language);
  const [, loadedNow] = React.useReducer((n: number) => n + 1, 0);
  React.useEffect(() => {
    const load = FILES[file];
    if (!load || loaded[file]) return;
    let live = true;
    load()
      .then((t) => {
        loaded[file] = t;
        if (live) loadedNow();
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [file]);
  return loaded[file] ?? null;
}
