// Screenshots of the Extras page with recorded answers (JSON written by
// `cargo run -p dna-extras --example dump_extras`). Needs `npm run dev` running. Usage:
//   node scripts/shots-extras.mjs <dir with the JSON files> <output dir> [lang ...]
// The answer to "Analyse" is extras-<lang>.json, to "Analyse with imputation"
// extras-<lang>-imputed.json. Also reports any English left on the page in other languages.
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : ["es", "en"];
const summary = read("summary.json");
const bases = read("bases.json");
fs.mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio"] });
const problems = [];
for (const lang of langs) {
  const normal = read(`extras-${lang}.json`);
  const imputed = fs.existsSync(path.join(dataDir, `extras-${lang}-imputed.json`)) ? read(`extras-${lang}-imputed.json`) : normal;
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: bases,
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary },
    "plugin:dialog|open": "C:\\sample-23andMe.txt",
  };
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: process.env.DARK ? "dark" : "light" });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => problems.push(`${lang}: ${e.message}`));
  await page.addInitScript(
    ({ answers, normal, imputed }) => {
      let next = 1;
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
        transformCallback: () => next++,
        unregisterCallback: () => {},
        convertFileSrc: (p) => p,
        invoke: async (cmd, args) => {
          if (cmd === "analyse_extras") return args?.imputed ? imputed : normal;
          return cmd in answers ? answers[cmd] : cmd.startsWith("plugin:event") ? next++ : null;
        },
      };
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    },
    { answers, normal, imputed },
  );
  await page.goto(`http://127.0.0.1:${process.env.PORT ?? 1420}/`);
  await page.waitForSelector("main");
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  const shot = async (name) => {
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(outDir, `${lang}-${name}.png`), fullPage: true });
  };
  const english = [];
  const enLoc = JSON.parse(fs.readFileSync(path.join(localesDir, "en.json"), "utf8"));
  const enWords = new Set(
    JSON.stringify(enLoc.extras)
      .match(/[A-Za-z]{5,}/g)
      .filter((w) => !["ClinVar", "Genomes", "HapMap", "PLINK", "KING", "robust"].includes(w)),
  );
  const checkEnglish = async (where) => {
    if (lang === "en") return;
    const text = await page.locator("main").innerText();
    const found = [...new Set((text.match(/[A-Za-z]{5,}/g) ?? []).filter((w) => enWords.has(w)))];
    if (found.length) english.push(`${where}: ${found.slice(0, 12).join(", ")}`);
    // Disease names without a translation are marked by the cards themselves.
    if (text.includes(loc.condition.english)) english.push(`${where}: a disease name without translation`);
  };
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  await page.locator("aside nav button", { hasText: loc.section.extras }).first().click();
  await shot("extras-0-waiting");
  for (const mode of ["normal", "imputed"]) {
    const label = mode === "normal" ? loc.analysis.analyse : loc.analysis.analyse_imputed;
    await page.getByRole("button", { name: label, exact: true }).click();
    await page.waitForSelector('[role="tablist"]');
    const top = page.locator('[role="tablist"]').first().locator('[role="tab"]');
    for (let i = 0; i < (await top.count()); i++) {
      await top.nth(i).click();
      const sub = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
      if ((await sub.count()) === 0) {
        await shot(`extras-${mode}-${i}`);
        await checkEnglish(`${mode} tab ${i}`);
      }
      for (let j = 0; j < (await sub.count()); j++) {
        await sub.nth(j).click();
        await shot(`extras-${mode}-${i}-${j}`);
        await checkEnglish(`${mode} tab ${i}-${j}`);
      }
    }
  }
  // The closed sections at the bottom, opened.
  await page.evaluate(() => document.querySelectorAll("details").forEach((d) => d.setAttribute("open", "")));
  await shot("extras-folds");
  await checkEnglish("folds");
  await page.locator("aside nav button", { hasText: loc.nav.guide }).first().click();
  await shot("guide");
  await page.locator("aside nav button", { hasText: loc.nav.bases }).first().click();
  await shot("bases");
  if (english.length) problems.push(`${lang}: English words: ${english.join(" | ")}`);
  await ctx.close();
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
