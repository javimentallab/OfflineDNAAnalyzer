// Every language must have exactly the keys of English (plural forms aside) and keep the
// same {{placeholders}}. Usage: npm run check-i18n
import fs from "node:fs";
import path from "node:path";

const dir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const flat = (o, p = "") =>
  Object.entries(o).flatMap(([k, v]) => (typeof v === "object" ? flat(v, `${p}${k}.`) : [[`${p}${k}`, v]]));
const base = (k) => k.replace(/_(zero|one|two|few|many|other)$/, "");
const vars = (s) => [...String(s).matchAll(/\{\{(\w+)\}\}/g)].map((m) => m[1]).sort().join(",");

const en = new Map(flat(JSON.parse(fs.readFileSync(path.join(dir, "en.json"), "utf8"))));
const enBases = new Map([...en].map(([k, v]) => [base(k), v]));
let bad = 0;
for (const f of fs.readdirSync(dir).filter((f) => f.endsWith(".json") && f !== "en.json")) {
  const tr = new Map(flat(JSON.parse(fs.readFileSync(path.join(dir, f), "utf8"))));
  const trBases = new Set([...tr.keys()].map(base));
  for (const k of enBases.keys()) if (!trBases.has(k)) (bad++, console.log(`${f}: missing ${k}`));
  for (const [k, v] of tr) {
    if (!enBases.has(base(k))) (bad++, console.log(`${f}: extra ${k}`));
    else if (vars(v) !== vars(enBases.get(base(k)))) (bad++, console.log(`${f}: placeholders differ in ${k}`));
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
