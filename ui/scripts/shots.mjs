// Screenshots of every page in every language, without the desktop app: the Rust side is
// replaced by recorded answers (JSON written by `cargo run -p dna-health --example dump_report`).
// Needs `npm run dev` running. Usage:
//   node scripts/shots.mjs <dir with the JSON files> <output dir> [lang ...]
// Uses the Edge or Chrome already installed, headless and muted.
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : fs.readdirSync(localesDir).map((f) => f.replace(".json", ""));
const summary = read("summary.json");
const bases = read("bases.json");
fs.mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio"] });
const problems = [];
for (const lang of langs) {
  const healthFile = fs.existsSync(path.join(dataDir, `health-${lang}.json`)) ? `health-${lang}.json` : "health-en.json";
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: bases,
    open_dna: { file_name: "sample-23andMe.txt", summary },
    analyse_health: read(healthFile),
    analyse_drugs: read(fs.existsSync(path.join(dataDir, `drugs-${lang}.json`)) ? `drugs-${lang}.json` : "drugs-en.json"),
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
  // Let the page grow instead of scrolling inside <main>, so full-page shots get everything.
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  await shot("1-file");
  await page.locator("aside nav button").nth(1).click();
  await shot("2-health-waiting");
  // Health waits for the user: press "Analyse".
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[role="tablist"]');
  // One tab per database, then its own sub-tabs.
  const topTabs = page.locator('[role="tablist"]').first().locator('[role="tab"]');
  for (let i = 0; i < (await topTabs.count()); i++) {
    await topTabs.nth(i).click();
    const subTabs = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
    if ((await subTabs.count()) === 0) await shot(`2-health-${i}`);
    for (let j = 0; j < (await subTabs.count()); j++) {
      await subTabs.nth(j).click();
      await shot(`2-health-${i}-${j}`);
    }
  }
  // Follow the first gene across every database.
  await page.locator('[role="tablist"]').first().locator('[role="tab"]').first().click();
  const geneButton = page.locator("main button:has(svg.lucide-crosshair)").first();
  if (await geneButton.count()) {
    await geneButton.click();
    await shot("2-health-follow");
  }
  // Medicines: the same skeleton.
  const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
  await nav(loc.section.drugs);
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[role="tablist"]');
  const drugTabs = page.locator('[role="tablist"]').first().locator('[role="tab"]');
  for (let i = 0; i < (await drugTabs.count()); i++) {
    await drugTabs.nth(i).click();
    const subTabs = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
    if ((await subTabs.count()) === 0) await shot(`6-drugs-${i}`);
    for (let j = 0; j < (await subTabs.count()); j++) {
      await subTabs.nth(j).click();
      const inner = page.locator('[role="tabpanel"][data-state="active"] [role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
      if ((await inner.count()) === 0) await shot(`6-drugs-${i}-${j}`);
      for (let k = 0; k < (await inner.count()); k++) {
        await inner.nth(k).click();
        await shot(`6-drugs-${i}-${j}-${k}`);
      }
    }
  }
  await nav(loc.nav.bases);
  await shot("3-bases");
  await nav(loc.nav.settings);
  await shot("4-settings");
  await nav(loc.nav.guide);
  await shot("5-guide");
  // Text that overflows its box.
  const over = await page.evaluate(() =>
    [...document.querySelectorAll("button, h1, h2, h3, span, dd, dt, p")]
      .filter((e) => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflow !== "visible")
      .map((e) => e.textContent?.slice(0, 60)),
  );
  if (over.length) problems.push(`${lang}: cut text: ${over.join(" | ")}`);
  await ctx.close();
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
