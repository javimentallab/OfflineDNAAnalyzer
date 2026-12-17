// Every language must have exactly the keys of English and keep the same {{placeholders}}.
// Plurals: a key that English has with `_one` and `_other` is a plural, and each language must
// have the forms its own rules use (Intl.PluralRules, the ones i18next uses: Arabic zero, one,
// two, few, many, other; Russian one, few, many, other; Japanese only other), and no other one
// but `_zero` (i18next uses it for a count of 0 in any language). A form of a single number
// (`_zero`, Arabic `_two`, `_one` where it is only 1) may leave out the number and the other
// placeholders («one more»), never add one. Keys that end in `_one` but are not plurals
// (`archaic.copies_one`, with `_none` and `_two`) are ordinary keys. Usage: npm run check-i18n
import fs from "node:fs";
import path from "node:path";

const dir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const flat = (o, p = "") =>
  Object.entries(o).flatMap(([k, v]) => (typeof v === "object" ? flat(v, `${p}${k}.`) : [[`${p}${k}`, v]]));
const FORM = /_(zero|one|two|few|many|other)$/;
const vars = (s) => [...String(s).matchAll(/\{\{(\w+)\}\}/g)].map((m) => m[1]).sort();
const same = (a, b) => a.join(",") === b.join(",");

const en = new Map(flat(JSON.parse(fs.readFileSync(path.join(dir, "en.json"), "utf8"))));
// Plural keys of English, by their key without the form.
const plurals = new Set();
for (const k of en.keys()) {
  const b = k.replace(FORM, "");
  if (b !== k && en.has(`${b}_one`) && en.has(`${b}_other`)) plurals.add(b);
}
/// The plural key and form of a key, or null for an ordinary key.
const pluralOf = (k) => {
  const m = k.match(FORM);
  const b = m && k.slice(0, -m[0].length);
  return b && plurals.has(b) ? { base: b, form: m[1] } : null;
};
/// The forms of a language: those it has, those a count of the program needs (the ones of the
/// whole numbers up to 10 000: the `many` of Spanish, French, Italian and Portuguese is only
/// for exact millions, and without it i18next falls back to English), and those that stand for
/// a single number.
function forms(lang) {
  const rules = new Intl.PluralRules(lang);
  const has = rules.resolvedOptions().pluralCategories;
  const numbers = new Map();
  for (let n = 0; n <= 10000; n++) numbers.set(rules.select(n), (numbers.get(rules.select(n)) ?? 0) + 1);
  return { has, needed: has.filter((c) => numbers.has(c)), single: new Set(["zero", ...has.filter((c) => numbers.get(c) === 1)]) };
}

let bad = 0;
const say = (s) => (bad++, console.log(s));
for (const f of fs.readdirSync(dir).filter((f) => f.endsWith(".json") && f !== "en.json")) {
  const lang = f.replace(".json", "");
  const { has, needed, single } = forms(lang);
  const tr = new Map(flat(JSON.parse(fs.readFileSync(path.join(dir, f), "utf8"))));
  for (const k of en.keys()) if (!pluralOf(k) && !tr.has(k)) say(`${f}: missing ${k}`);
  for (const b of plurals) for (const c of needed) if (!tr.has(`${b}_${c}`)) say(`${f}: missing ${b}_${c} (plural form of ${lang})`);
  for (const [k, v] of tr) {
    const p = pluralOf(k);
    if (!p) {
      if (!en.has(k)) say(`${f}: extra ${k}`);
      else if (!same(vars(v), vars(en.get(k)))) say(`${f}: placeholders differ in ${k}`);
      continue;
    }
    if (p.form !== "zero" && !has.includes(p.form)) {
      say(`${f}: ${k}: ${lang} has no plural form «${p.form}»`);
      continue;
    }
    const want = vars(en.get(`${p.base}_other`));
    const have = vars(v);
    if (single.has(p.form) ? !have.every((x) => want.includes(x)) : !same(have, want)) say(`${f}: placeholders differ in ${k}`);
  }
}
// The comparison above cannot see a key missing in every language. The built-in tables
// that the analyses report in `bases_used` (written in the Rust code, not in the catalogue
// of downloadable bases) are shown with `base_name.<id>`: each needs that key in English.
const crates = path.join(import.meta.dirname, "..", "..", "crates");
const rustFiles = (d) =>
  fs.existsSync(d)
    ? fs.readdirSync(d, { withFileTypes: true }).flatMap((e) =>
        e.isDirectory() ? (e.name === "dna-testbench" ? [] : rustFiles(path.join(d, e.name))) : e.name.endsWith(".rs") ? [path.join(d, e.name)] : [],
      )
    : [];
const builtIn = new Set();
for (const f of rustFiles(crates)) {
  const src = fs.readFileSync(f, "utf8");
  for (const m of src.matchAll(/BaseUse \{ id: "([a-z0-9_]+)"/g)) builtIn.add(m[1]);
  for (const m of src.matchAll(/\[((?:\s*"[a-z0-9_]+",?)+)\s*\]\s*\.iter\(\)\s*\.map\(\|id\| BaseUse/g))
    for (const id of m[1].matchAll(/"([a-z0-9_]+)"/g)) builtIn.add(id[1]);
}
for (const id of [...builtIn].sort()) if (!en.has(`base_name.${id}`)) (bad++, console.log(`en.json: missing base_name.${id} (a built-in table of the analyses)`));
console.log(bad ? `${bad} problems` : "all languages complete");
process.exit(bad ? 1 : 0);
