// Screenshots of the Ancient populations section, without the desktop app: the Rust side is
// replaced by recorded answers (JSON written by
// `cargo run -p dna-ancient --example dump_ancient`). Needs `npm run dev` running. Usage:
//   node scripts/shots-ancient.mjs <dir with the JSON files> <output dir> [report.json] [lang ...]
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
for (const lang of langs) {
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: read("bases.json"),
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary: read("summary.json") },
    analyse_ancient: read(reportFile),
    "plugin:dialog|open": "C:\\sample-23andMe.txt",
  };
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: process.env.DARK ? "dark" : "light" });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => problems.push(`${lang}: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && problems.push(`${lang}: console: ${m.text().slice(0, 200)}`));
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
  const shot = async (name, wait = 250) => {
    await page.waitForTimeout(wait);
    await page.screenshot({ path: path.join(outDir, `${lang}-${name}.png`), fullPage: true });
  };
  await page.waitForSelector("main");
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
  await nav(loc.section.ancient);
  await shot("ancient-0-waiting");
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[role="tablist"]');
  const levels = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
  for (let j = 0; j < (await levels.count()); j++) {
    await levels.nth(j).click();
    await shot(`ancient-1-${j}`, 2500);
  }
  // Show the first person on the globe.
  await levels.first().click();
  const show = page.locator("main button:has(svg.lucide-map-pin)").first();
  if (await show.count()) {
    await show.click();
    await shot("ancient-globe-selected", 3500);
  }
  // Follow the first group.
  const follow = page.locator("main button:has(svg.lucide-crosshair)").first();
  if (await follow.count()) {
    await follow.click();
    await shot("ancient-follow", 1500);
    await page.getByRole("button", { name: loc.follow.stop }).click();
  }
  // A period.
  await page.locator("main select").selectOption("iron_age");
  await shot("ancient-iron-age", 1500);
  await page.locator("main select").selectOption("all");
  await page.evaluate(() => document.querySelectorAll("details").forEach((d) => d.setAttribute("open", "")));
  await shot("ancient-folds");
  await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
  await page.emulateMedia({ media: "print" });
  await shot("ancient-print");
  await page.emulateMedia({ media: "screen" });
  await page.evaluate(() => window.dispatchEvent(new Event("afterprint")));
  await nav(loc.nav.bases);
  await page.locator("main button", { hasText: loc.section.ancient }).first().click();
  await shot("bases-ancient");
  await nav(loc.nav.guide);
  await page.locator("main nav button", { hasText: loc.guide.ancient_affinity.title }).first().click();
  await shot("guide");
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
