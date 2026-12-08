import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatBytes(n: number, locale: string): string {
  const units = ["B", "KB", "MB", "GB"];
  let i = 0;
  let v = n;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return `${numberFormat(locale, { maximumFractionDigits: i ? 1 : 0 }).format(v)} ${units[i]}`;
}

/// The text with a capital letter (a medicine name, a sentence made of parts).
export function capitalise(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}

/// The same with the casing rules of the system's language (names of periods and places).
export function capitaliseLocale(s: string): string {
  return s.charAt(0).toLocaleUpperCase() + s.slice(1);
}

/// "a, b and c" in the language (the plain list on engines without Intl.ListFormat).
export function formatList(items: string[], locale: string): string {
  try {
    return new Intl.ListFormat(locale, { type: "conjunction" }).format(items);
  } catch {
    return items.join(", ");
  }
}

/// A p-value as the fits show it: "p = 0.032", or "p < 0.0001" below that.
export function formatPValue(p: number, locale: string): string {
  if (p < 1e-4) return `p < ${new Intl.NumberFormat(locale, { maximumFractionDigits: 4 }).format(0.0001)}`;
  return `p = ${new Intl.NumberFormat(locale, { maximumSignificantDigits: 2 }).format(p)}`;
}

/// p-values, given as −log10(p), written 3 × 10⁻⁸ (GWAS Catalog).
export function formatP(mlog: number, lng: string): string {
  if (mlog <= 3) return formatNumber(10 ** -mlog, lng);
  const e = Math.floor(-mlog);
  const m = Math.min(9.9, 10 ** (-mlog - e));
  const sup = String(e).replace(/-/g, "⁻").replace(/\d/g, (d) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[Number(d)]);
  return `${new Intl.NumberFormat(lng, { maximumFractionDigits: 1 }).format(m)} × 10${sup}`;
}

/// One number format per language and options, made once: creating an Intl.NumberFormat costs
/// far more than using it, and a page with a few hundred numbers spent a good part of its time
/// opening making them.
const numberFormats = new Map<string, Intl.NumberFormat>();
export function numberFormat(locale: string, options?: Intl.NumberFormatOptions): Intl.NumberFormat {
  const key = `${locale}|${options ? JSON.stringify(options) : ""}`;
  let f = numberFormats.get(key);
  if (!f) {
    // No sign for a value that rounds to zero ("-0,00" in a table of averages): only real negatives.
    f = new Intl.NumberFormat(locale, { signDisplay: "negative", ...options } as Intl.NumberFormatOptions);
    numberFormats.set(key, f);
  }
  return f;
}

export function formatNumber(n: number, locale: string): string {
  return numberFormat(locale).format(n);
}

export function formatPercent(x: number, locale: string, digits = 1): string {
  return numberFormat(locale, { style: "percent", maximumFractionDigits: digits }).format(x);
}
