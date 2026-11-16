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
console.log(bad ? `${bad} problems` : "all languages complete");
process.exit(bad ? 1 : 0);
