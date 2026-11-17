// Screenshots of the Polygenic risk page without the desktop app: the Rust side is replaced
// by recorded answers (JSON written by `cargo run -p dna-polygenic --example dump_polygenic`).
// Needs `npm run dev` running (PORT, default 1420). Usage:
//   node scripts/shots-polygenic.mjs <dir with the JSON files> <output dir> [lang ...]
// The file `polygenic-imputed-<lang>.json`, when present, is used for "Analyse with imputation".
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : ["es", "en"];
fs.mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio"] });
const problems = [];
for (const lang of langs) {
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  for (const mode of ["normal", "imputed"]) {
    const file = mode === "imputed" ? `polygenic-imputed-${lang}.json` : `polygenic-${lang}.json`;
    if (!fs.existsSync(path.join(dataDir, file))) continue;
    const answers = {
      get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
      list_bases: read("bases.json"),
      open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary: read("summary.json") },
      analyse_polygenic: read(file),
      "plugin:dialog|open": "C:\\sample-23andMe.txt",
    };
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: process.env.DARK ? "dark" : "light" });
    const page = await ctx.newPage();
    page.on("pageerror", (e) => problems.push(`${lang}: ${e.message}`));
    await page.addInitScript((answers) => {
      let next = 1;
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
        transformCallback: () => next++,
        unregisterCallback: () => {},
        convertFileSrc: (p) => p,
        invoke: async (cmd) => (cmd in answers ? answers[cmd] : cmd.startsWith("plugin:event") ? next++ : null),
      };
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    }, answers);
    await page.goto(`http://127.0.0.1:${process.env.PORT ?? 1420}/`);
    const shot = async (name) => {
      await page.waitForTimeout(300);
      await page.screenshot({ path: path.join(outDir, `${lang}-${mode}-${name}.png`), fullPage: true });
    };
    await page.waitForSelector("main");
    await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
    await page.locator("main button").first().click();
    await page.waitForTimeout(400);
    const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
    await nav(loc.section.polygenic);
    if (mode === "normal") await shot("0-waiting");
    await page.getByRole("button", { name: mode === "imputed" ? loc.analysis.analyse_imputed : loc.analysis.analyse, exact: true }).click();
    await page.waitForSelector('[role="tablist"]');
    const topTabs = page.locator('[role="tablist"]').first().locator('[role="tab"]');
    for (let i = 0; i < (await topTabs.count()); i++) {
      await topTabs.nth(i).click();
      const subTabs = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
      for (let j = 0; j < (await subTabs.count()); j++) {
        await subTabs.nth(j).click();
        await shot(`${i}-${j}`);
      }
    }
    // Follow the first score across both databases.
    await topTabs.first().click();
    const follow = page.locator('[role="tabpanel"][data-state="active"] button:has(svg.lucide-crosshair)').first();
    if (await follow.count()) {
      await follow.click();
      await shot("follow");
    }
    // The closed sections at the bottom, opened.
    await page.evaluate(() => document.querySelectorAll("details").forEach((d) => d.setAttribute("open", "")));
    await shot("folds");
    // English words left in a non-English page (the program's proper names aside).
    if (lang !== "en") {
      await page.locator("button", { hasText: loc.follow.stop }).first().click().catch(() => {});
      const text = await page.evaluate(() => document.querySelector("main")?.innerText ?? "");
      const english = text.match(/\b(the|of|and|with|disease|score|people|reported|cancer|risk|trait)\b/gi);
      if (english) problems.push(`${lang} ${mode}: English words? ${[...new Set(english)].join(", ")}`);
    }
    if (mode === "normal") {
      await nav(loc.nav.bases);
      await page.locator("main button", { hasText: loc.section.polygenic }).first().click();
      await shot("bases");
      await nav(loc.nav.guide);
      await page.locator("main nav button", { hasText: loc.guide.polygenic_score.title }).first().click();
      await shot("guide");
    }
    await ctx.close();
  }
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
