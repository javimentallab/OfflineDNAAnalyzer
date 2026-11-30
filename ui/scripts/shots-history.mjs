// Screenshots of the "Your traits in history" page, without the desktop app: the Rust side is replaced by
// recorded answers (JSON written by `cargo run -p dna-history --example dump_history`).
// Needs `npm run dev` (or `npx vite --port N` with PORT=N) running. Usage:
//   node scripts/shots-history.mjs <dir with the JSON files> <output dir> [lang ...]
// The directory may hold `ancestry-<lang>.json` (an Ancestry report): it answers the Ancestry analysis
// that runs first, so the reference region comes from it. Without it there is no reference region.
// Shots: before analysing, the globe and every tab for the reference region, then another region
// (REGION, iberia by default) and the whole world, the printed report, and a report saved by the
// earlier version (only a notice). Also lists the visible text, to look for untranslated lines.
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const has = (f) => fs.existsSync(path.join(dataDir, f));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : ["es", "en"];
const other = process.env.REGION ?? "iberia";
const summary = read("summary.json");
const bases = read("bases.json");
fs.mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio"] });
const problems = [];

async function open(lang, extra = {}) {
  const file = process.env.IMPUTED ? `history-${lang}-imputed.json` : `history-${lang}.json`;
  const ancestry = has(`ancestry-${lang}.json`) ? read(`ancestry-${lang}.json`) : has("ancestry-es.json") ? read("ancestry-es.json") : null;
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: bases,
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary },
    analyse_history: read(has(file) ? file : "history-en.json"),
    analyse_ancestry: ancestry,
    "plugin:dialog|open": "C:\\sample-23andMe.txt",
    ...extra,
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
  await page.waitForSelector("main");
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  return { ctx, page, loc };
}

for (const lang of langs) {
  const { ctx, page, loc } = await open(lang);
  const shot = async (name) => {
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(outDir, `${lang}-${name}.png`), fullPage: true });
  };
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  await page.locator("aside nav button", { hasText: loc.section.history }).first().click();
  await shot("history-waiting");
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[role="tablist"]');
  // The globe (WebGL): let it draw and fly to the reference region, then a later period.
  await page.waitForTimeout(2500);
  await page.screenshot({ path: path.join(outDir, `${lang}-history-globe.png`), clip: { x: 240, y: 0, width: 1040, height: 860 } });
  await page.locator("main [role=group] button").nth(5).click();
  await page.waitForTimeout(1500);
  await page.locator("main canvas").first().screenshot({ path: path.join(outDir, `${lang}-history-globe-period.png`) });
  const texts = new Set();
  const collect = async () => {
    for (const s of await page.locator("main").allInnerTexts()) for (const line of s.split("\n")) texts.add(line.trim());
  };
  const tabs = async (prefix) => {
    const top = page.locator('[role="tablist"]').first().locator('[role="tab"]');
    for (let i = 0; i < (await top.count()); i++) {
      await top.nth(i).click();
      const sub = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
      if ((await sub.count()) === 0) {
        await page.evaluate(() => document.querySelectorAll("main details").forEach((d) => d.setAttribute("open", "")));
        // The tables of the cards are made when their box opens.
        await page.waitForTimeout(150);
        await collect();
        await shot(`${prefix}-${i}`);
      }
      for (let j = 0; j < (await sub.count()); j++) {
        await sub.nth(j).click();
        // Open the details of the cards for the text check.
        await page.evaluate(() => document.querySelectorAll("main details").forEach((d) => d.setAttribute("open", "")));
        // The tables of the cards are made when their box opens.
        await page.waitForTimeout(150);
        await collect();
        await shot(`${prefix}-${i}-${j}`);
      }
    }
    await page.locator('[role="tablist"]').first().locator('[role="tab"]').first().click();
  };
  await tabs("history");
  await collect();
  await shot("history-folds");

  // Another region: the globe flies there and every tab follows it.
  const select = page.locator("main select").first();
  await select.selectOption(other);
  await page.waitForTimeout(2500);
  await page.locator("main canvas").first().screenshot({ path: path.join(outDir, `${lang}-history-globe-${other}.png`) });
  await tabs(`history-${other}`);
  await select.selectOption("world");
  await page.waitForTimeout(2500);
  await page.locator("main canvas").first().screenshot({ path: path.join(outDir, `${lang}-history-globe-world.png`) });
  await page.locator('[role="tablist"]').first().locator('[role="tab"]').nth(0).click();
  await collect();
  await shot("history-world-0");
  await page.locator('[role="tablist"]').first().locator('[role="tab"]').nth(1).click();
  await collect();
  await shot("history-world-1");
  await select.selectOption(other);

  // Follow a gene.
  await page.locator('[role="tablist"]').first().locator('[role="tab"]').nth(2).click();
  const geneButton = page.locator("main button:has(svg.lucide-crosshair)").first();
  if (await geneButton.count()) {
    await geneButton.click();
    await shot("history-follow");
    await page.getByRole("button", { name: loc.follow?.stop ?? "", exact: true }).click().catch(() => {});
  }

  // The printed report (the page draws it on "beforeprint").
  await page.emulateMedia({ media: "print" });
  await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
  await page.waitForTimeout(1500);
  await page.screenshot({ path: path.join(outDir, `${lang}-history-print.png`), fullPage: true });
  await page.evaluate(() => window.dispatchEvent(new Event("afterprint")));
  await page.emulateMedia({ media: "screen" });

  await page.locator("aside nav button", { hasText: loc.nav.bases }).first().click();
  await page.locator("main button", { hasText: loc.section.history }).first().click();
  await shot("history-bases");
  fs.writeFileSync(path.join(outDir, `${lang}-texts.txt`), [...texts].filter(Boolean).sort().join("\n"));
  await ctx.close();

  // A report saved by the earlier version (centred on the Iberian Peninsula): only a notice.
  const old = { ...read(has(`history-${lang}.json`) ? `history-${lang}.json` : "history-en.json") };
  delete old.format;
  delete old.places;
  old.regions = ["iberia", "north_africa", "west_europe"];
  old.epochs = [{ id: "neolithic", start: -5500, end: -3000 }];
  const saved = { version: 1, lang, opened: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary }, health: null, healthMode: "normal", drugs: null, history: old };
  const legacy = await open(lang, {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: true, version: "0.1.0" },
    load_analysis: saved,
  });
  await legacy.page.waitForTimeout(600);
  await legacy.page.locator("aside nav button", { hasText: legacy.loc.section.history }).first().click();
  await legacy.page.waitForTimeout(400);
  await legacy.page.screenshot({ path: path.join(outDir, `${lang}-history-legacy.png`), fullPage: true });
  await legacy.ctx.close();
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no page errors (look at the screenshots anyway)");
