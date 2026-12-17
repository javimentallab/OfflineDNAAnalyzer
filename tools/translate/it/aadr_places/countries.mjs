// The names of the countries in English and in another language, from the CLDR data that Node
// carries (Intl.DisplayNames), plus the forms the AADR writes its own way.
// Usage: node tools/translate/aadr_places/countries.mjs es > tools/translate/aadr_places/es/countries.tsv
const lang = process.argv[2];
const extra = {
  it: {
    USA: "Stati Uniti",
    Turkey: "Turchia",
    "Bosnia-Herzegovina": "Bosnia ed Erzegovina",
    "Czech Republic": "Cechia",
    "Republic of Korea": "Corea del Sud",
    "Democratic Republic of the Congo": "Repubblica Democratica del Congo",
    Curacao: "Curaçao",
    "Federated States of Micronesia": "Stati Federati di Micronesia",
    Abkhazia: "Abcasia",
  },
};
const en = new Intl.DisplayNames(["en"], { type: "region" });
const tr = new Intl.DisplayNames([lang], { type: "region" });
const out = new Map();
const A = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
for (const a of A)
  for (const b of A) {
    const code = a + b;
    let e, t;
    try {
      e = en.of(code);
      t = tr.of(code);
    } catch {
      continue;
    }
    if (e && t && e !== code && t !== code) out.set(e, t);
  }
for (const [e, t] of Object.entries(extra[lang] ?? {})) out.set(e, t);
console.log("# Countries: English name, name in the language (CLDR data of Node and the forms of the AADR).");
for (const [e, t] of [...out].sort((x, y) => x[0].localeCompare(y[0]))) console.log(`${e}\t${t}`);
