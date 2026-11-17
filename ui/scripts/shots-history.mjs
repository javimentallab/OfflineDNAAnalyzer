// Screenshots of the "Your traits in history" page, without the desktop app: the Rust side is replaced by
// recorded answers (JSON written by `cargo run -p dna-history --example dump_history`).
// Needs `npm run dev` running. Usage:
//   node scripts/shots-history.mjs <dir with the JSON files> <output dir> [lang ...]
// Also lists the visible text that is not in the language (Latin letters only, for es).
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
  const file = process.env.IMPUTED ? `history-${lang}-imputed.json` : `history-${lang}.json`;
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: bases,
    open_dna: { file_name: "sample-23andMe.txt", summary },
    analyse_history: read(fs.existsSync(path.join(dataDir, file)) ? file : "history-en.json"),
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
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(outDir, `${lang}-${name}.png`), fullPage: true });
  };
  await page.waitForSelector("main");
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  await page.locator("aside nav button", { hasText: loc.section.history }).first().click();
  await shot("history-waiting");
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[role="tablist"]');
  // The globe (WebGL): let it draw, then show the Bronze Age.
  await page.waitForTimeout(2500);
  await page.screenshot({ path: path.join(outDir, `${lang}-history-globe.png`), clip: { x: 240, y: 0, width: 1040, height: 860 } });
  await page.locator("main [role=group] button").nth(3).click();
  await page.waitForTimeout(1500);
  await page.locator("main canvas").first().screenshot({ path: path.join(outDir, `${lang}-history-globe-bronze.png`) });
  const texts = new Set();
  const collect = async () => {
    for (const s of await page.locator("main").allInnerTexts()) for (const line of s.split("\n")) texts.add(line.trim());
  };
  const top = page.locator('[role="tablist"]').first().locator('[role="tab"]');
  for (let i = 0; i < (await top.count()); i++) {
    await top.nth(i).click();
    const sub = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
    if ((await sub.count()) === 0) {
      await collect();
      await shot(`history-${i}`);
    }
    for (let j = 0; j < (await sub.count()); j++) {
      await sub.nth(j).click();
      // Open the details of the cards for the text check.
      await page.evaluate(() => document.querySelectorAll("main details").forEach((d) => d.setAttribute("open", "")));
      await collect();
      await shot(`history-${i}-${j}`);
    }
  }
  await page.evaluate(() => document.querySelectorAll("main details").forEach((d) => d.setAttribute("open", "")));
  await collect();
  await shot("history-folds");
  await page.locator('[role="tablist"]').first().locator('[role="tab"]').nth(2).click();
  const geneButton = page.locator("main button:has(svg.lucide-crosshair)").first();
  if (await geneButton.count()) {
    await geneButton.click();
    await shot("history-follow");
  }
  await page.locator("aside nav button", { hasText: loc.nav.bases }).first().click();
  await page.locator("main button", { hasText: loc.section.history }).first().click();
  await shot("history-bases");
  fs.writeFileSync(path.join(outDir, `${lang}-texts.txt`), [...texts].filter(Boolean).sort().join("\n"));
  await ctx.close();
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no page errors (look at the screenshots anyway)");
