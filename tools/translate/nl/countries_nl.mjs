// Names of the countries in English and in Dutch from the CLDR data of Node (Intl.DisplayNames),
// plus the forms the AADR writes its own way. Usage: node countries_nl.mjs > pl_tables/countries.tsv
const extra = {
  USA: "Verenigde Staten",
  Turkey: "Turkije",
  "Bosnia-Herzegovina": "Bosnië en Herzegovina",
  "Czech Republic": "Tsjechië",
  "Republic of Korea": "Zuid-Korea",
  "Democratic Republic of the Congo": "Democratische Republiek Congo",
  Curacao: "Curaçao",
  "Federated States of Micronesia": "Micronesia",
  Abkhazia: "Abchazië",
};
const en = new Intl.DisplayNames(["en"], { type: "region" });
const tr = new Intl.DisplayNames(["nl"], { type: "region" });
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
for (const [e, t] of Object.entries(extra)) out.set(e, t);
console.log("# Countries: English name, name in Dutch (CLDR data of Node and the forms of the AADR).");
for (const [e, t] of [...out].sort((x, y) => x[0].localeCompare(y[0]))) console.log(`${e}\t${t}`);
