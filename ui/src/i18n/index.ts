import i18n from "i18next";
import { initReactI18next } from "react-i18next";

// Every language file is bundled: the program works without a connection.
const files = import.meta.glob("./locales/*.json", { eager: true, import: "default" }) as Record<
  string,
  Record<string, unknown>
>;

export const LANGUAGES: { code: string; name: string }[] = [
  { code: "en", name: "English" },
  { code: "es", name: "Español" },
  { code: "pt", name: "Português" },
  { code: "fr", name: "Français" },
  { code: "de", name: "Deutsch" },
  { code: "it", name: "Italiano" },
  { code: "nl", name: "Nederlands" },
  { code: "pl", name: "Polski" },
  { code: "ru", name: "Русский" },
  { code: "uk", name: "Українська" },
  { code: "zh-CN", name: "简体中文" },
  { code: "ja", name: "日本語" },
  { code: "ko", name: "한국어" },
  { code: "th", name: "ไทย" },
  { code: "hi", name: "हिन्दी" },
  { code: "nb", name: "Norsk bokmål" },
  { code: "sv", name: "Svenska" },
  { code: "da", name: "Dansk" },
  { code: "fi", name: "Suomi" },
  { code: "cs", name: "Čeština" },
  { code: "hu", name: "Magyar" },
  { code: "tr", name: "Türkçe" },
  { code: "vi", name: "Tiếng Việt" },
  { code: "id", name: "Bahasa Indonesia" },
  { code: "ar", name: "العربية" },
  { code: "he", name: "עברית" },
];

/// Languages written from right to left.
const RTL = new Set(["ar", "he"]);

/// The direction of the writing of a language, for `dir` of the page and the Radix components.
export function direction(lang: string): "rtl" | "ltr" {
  return RTL.has(lang.split("-")[0]) ? "rtl" : "ltr";
}

const resources: Record<string, { translation: Record<string, unknown> }> = {};
for (const [path, data] of Object.entries(files)) {
  const code = path.replace("./locales/", "").replace(".json", "");
  resources[code] = { translation: data };
}

export const available = LANGUAGES.filter((l) => resources[l.code]);

/// Closest available language to the system's.
export function systemLanguage(): string {
  for (const l of navigator.languages ?? [navigator.language]) {
    if (resources[l]) return l;
    const base = l.split("-")[0];
    if (base === "zh" && resources["zh-CN"]) return "zh-CN";
    // Norwegian without a written standard, or Nynorsk: the program has Bokmål.
    if ((base === "no" || base === "nn") && resources["nb"]) return "nb";
    if (resources[base]) return base;
  }
  return "en";
}

i18n.use(initReactI18next).init({
  resources,
  lng: systemLanguage(),
  fallbackLng: "en",
  interpolation: { escapeValue: false },
  returnNull: false,
});

export default i18n;
