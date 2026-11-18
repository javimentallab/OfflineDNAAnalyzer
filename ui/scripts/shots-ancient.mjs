// Screenshots of the Ancient populations section, without the desktop app: the Rust side is
// replaced by recorded answers (JSON written by
// `cargo run -p dna-ancient --example dump_ancient`). Needs `npm run dev` running (PORT=1433
// for another port). Usage:
//   node scripts/shots-ancient.mjs <dir with the JSON files> <output dir> [report.json] [lang ...]
// The directory holds bases.json, summary.json, the report and ancestry.json (an Ancestry
// report: Ancient populations analyses Ancestry first, and takes your reference region from
// it). With `LEGACY=<file>` it also shows a report of the first version of the section.
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, reportFile = "ancient.json", ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : ["es", "en"];
fs.mkdirSync(outDir, { recursive: true });

// WebGL (the globe) without a GPU.
const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const problems = [];

async function session(lang, report, run) {
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: read("bases.json"),
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary: read("summary.json") },
    analyse_ancient: report,
    analyse_ancestry: fs.existsSync(path.join(dataDir, "ancestry.json")) ? read("ancestry.json") : null,
    "plugin:dialog|open": "C:\\sample-23andMe.txt",
  };
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: process.env.DARK ? "dark" : "light" });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => problems.push(`${lang}: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && problems.push(`${lang}: console: ${m.text().slice(0, 200)}`));
  page.on("response", (r) => r.status() >= 400 && problems.push(`${lang}: ${r.status()} ${r.url()}`));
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
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
  const shot = async (name, wait = 250, fullPage = true) => {
    await page.waitForTimeout(wait);
    await page.screenshot({ path: path.join(outDir, `${lang}-${name}.png`), fullPage });
  };
  await run({ page, loc, nav, shot });
  const over = await page.evaluate(() =>
    [...document.querySelectorAll("button, h1, h2, h3, span, dd, dt, p, option")]
      .filter((e) => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflow !== "visible")
      .map((e) => e.textContent?.slice(0, 60)),
  );
  if (over.length) problems.push(`${lang}: cut text: ${over.join(" | ")}`);
  await ctx.close();
}

for (const lang of langs) {
  await session(lang, read(reportFile), async ({ page, loc, nav, shot }) => {
    await nav(loc.section.ancient);
    await shot("ancient-0-waiting");
    await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
    await page.waitForSelector('[role="tablist"]');
    // The model of the reference region, in the level it falls in (opened by itself).
    await shot("ancient-1-region-model", 3000);
    const levels = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
    for (let j = 0; j < (await levels.count()); j++) {
      await levels.nth(j).click();
      await shot(`ancient-2-level-${j}`, 2500);
    }
    // Another model.
    const model = page.getByLabel(loc.ancient.model_label, { exact: true });
    await model.selectOption("europe");
    await shot("ancient-3-model-europe", 2500);
    // Only the ancient people of the reference region.
    const region = page.getByLabel(loc.world_region.label, { exact: true });
    await region.selectOption("south_asia");
    await page.getByLabel(loc.ancient.place_filter, { exact: true }).selectOption("region");
    await levels.first().click();
    await shot("ancient-4-only-region", 2500);
    await page.getByLabel(loc.ancient.place_filter, { exact: true }).selectOption("world");
    // A region without a published model.
    await region.selectOption("north_africa");
    await shot("ancient-5-no-model", 2500);
    // The whole world: the model that fits best.
    await region.selectOption("world");
    await shot("ancient-6-world", 2500);
    await region.selectOption("south_asia");
    // Show the first person on the globe.
    await levels.first().click();
    const show = page.locator("main button:has(svg.lucide-map-pin)").first();
    if (await show.count()) {
      await show.click();
      await shot("ancient-7-globe-selected", 3500, false);
    }
    // Follow the first group.
    const follow = page.locator("main button:has(svg.lucide-crosshair)").first();
    if (await follow.count()) {
      await follow.click();
      await shot("ancient-8-follow", 1500);
      await page.getByRole("button", { name: loc.follow.stop }).click();
    }
    // A period.
    await page.getByLabel(loc.ancient.period_filter, { exact: true }).selectOption("iron_age");
    await shot("ancient-9-iron-age", 1500);
    await page.getByLabel(loc.ancient.period_filter, { exact: true }).selectOption("all");
    await page.evaluate(() => document.querySelectorAll("details").forEach((d) => d.setAttribute("open", "")));
    await shot("ancient-10-folds");
    await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
    await page.emulateMedia({ media: "print" });
    await shot("ancient-11-print", 1500);
    await page.emulateMedia({ media: "screen" });
    await page.evaluate(() => window.dispatchEvent(new Event("afterprint")));
    await nav(loc.nav.bases);
    await page.locator("main button", { hasText: loc.section.ancient }).first().click();
    await shot("bases-ancient");
    await nav(loc.nav.guide);
    await page.locator("main nav button", { hasText: loc.guide.three_components.title }).first().click();
    await shot("guide");
  });
  if (process.env.LEGACY) {
    // A report of the first version (the European model only, no region per person).
    await session(lang, JSON.parse(fs.readFileSync(process.env.LEGACY, "utf8")), async ({ page, loc, nav, shot }) => {
      await nav(loc.section.ancient);
      await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
      await page.waitForSelector('[role="tablist"]');
      await shot("ancient-12-legacy", 3000);
    });
  }
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
