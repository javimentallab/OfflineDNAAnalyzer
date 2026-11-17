// Screenshots of the Neanderthal and Denisovan section, without the desktop app: the Rust
// side is replaced by recorded answers (JSON written by
// `cargo run -p dna-archaic --example dump_archaic`). Needs `npm run dev` running. Usage:
//   node scripts/shots-archaic.mjs <dir with the JSON files> <output dir> [lang ...]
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
  const report = fs.existsSync(path.join(dataDir, `archaic-${lang}.json`)) ? `archaic-${lang}.json` : "archaic-en.json";
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: read("bases.json"),
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary: read("summary.json") },
    analyse_archaic: read(report),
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
  const shot = async (name) => {
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(outDir, `${lang}-${name}.png`), fullPage: true });
  };
  await page.waitForSelector("main");
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
  await nav(loc.section.archaic);
  await shot("archaic-0-waiting");
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[role="tablist"]');
  const topTabs = page.locator('[role="tablist"]').first().locator('[role="tab"]');
  for (let i = 0; i < (await topTabs.count()); i++) {
    await topTabs.nth(i).click();
    const subTabs = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
    if ((await subTabs.count()) === 0) await shot(`archaic-${i + 1}`);
    for (let j = 0; j < (await subTabs.count()); j++) {
      await subTabs.nth(j).click();
      await shot(`archaic-${i + 1}-${j}`);
    }
  }
  // Follow the first gene across every database.
  await topTabs.first().click();
  const geneButton = page.locator("main button:has(svg.lucide-crosshair)").first();
  if (await geneButton.count()) {
    await geneButton.click();
    await shot("archaic-follow");
  }
  // The folds at the bottom, open.
  await page.evaluate(() => document.querySelectorAll("details").forEach((d) => d.setAttribute("open", "")));
  await shot("archaic-folds");
  // Printed report.
  await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
  await page.emulateMedia({ media: "print" });
  await shot("archaic-print");
  await page.emulateMedia({ media: "screen" });
  await page.evaluate(() => window.dispatchEvent(new Event("afterprint")));
  await nav(loc.nav.bases);
  await page.locator("main button", { hasText: loc.section.archaic }).first().click();
  await shot("bases-archaic");
  await nav(loc.nav.guide);
  await page.locator("main nav button", { hasText: loc.guide.archaic_ancestry.title }).first().click();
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
