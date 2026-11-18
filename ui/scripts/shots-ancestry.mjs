// Screenshots of the Ancestry page without the desktop app: the Rust side is replaced by
// recorded answers (JSON written by `cargo run -p dna-ancestry --example dump_ancestry`).
// Needs `npx vite` running (PORT, default 1420). Also checks a result saved before the
// reference by country (`<lang>-9-old-report*.png`). Usage:
//   node scripts/shots-ancestry.mjs <dir with the JSON files> <output dir> [lang ...]
// DARK=1 for the dark theme. Also prints the page as a PDF (`<lang>-print.pdf`).
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : ["es", "en"];
fs.mkdirSync(outDir, { recursive: true });
const dark = !!process.env.DARK;

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
const problems = [];
for (const lang of langs) {
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  const file = fs.existsSync(path.join(dataDir, `ancestry-${lang}.json`)) ? `ancestry-${lang}.json` : "ancestry-es.json";
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: read("bases.json"),
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary: read("summary.json") },
    analyse_ancestry: read(file),
    "plugin:dialog|open": "C:\\sample-23andMe.txt",
  };
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: dark ? "dark" : "light" });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => problems.push(`${lang}: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && !m.text().includes("404") && problems.push(`${lang} console: ${m.text()}`));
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
  const suffix = dark ? "-dark" : "";
  const shot = async (name, full = true) => {
    await page.waitForTimeout(400);
    await page.screenshot({ path: path.join(outDir, `${lang}${suffix}-${name}.png`), fullPage: full });
  };
  await page.waitForSelector("main");
  await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
  await page.locator("main button").first().click();
  await page.waitForTimeout(400);
  const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
  await nav(loc.section.ancestry);
  await shot("0-waiting");
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[data-globe-ready="1"]', { timeout: 30000 });
  await page.waitForTimeout(2500);
  await shot("1-top", false);
  const topTabs = page.locator('main [role="tablist"]').first().locator('[role="tab"]');
  for (let i = 0; i < (await topTabs.count()); i++) {
    await topTabs.nth(i).click();
    const subTabs = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
    if ((await subTabs.count()) === 0) await shot(`2-tab${i}`);
    for (let j = 0; j < (await subTabs.count()); j++) {
      await subTabs.nth(j).click();
      await shot(`2-tab${i}-${j}`);
    }
  }
  // A population on the globe: its card and the flight to it.
  await topTabs.first().click();
  const show = page.locator('[role="tabpanel"][data-state="active"] button:has(svg.lucide-map-pin)').first();
  if (await show.count()) {
    await show.click();
    await page.waitForTimeout(5000);
    await page.evaluate(() => window.scrollTo(0, 0));
    await shot("3-selected", false);
  }
  // Follow a broad area across the references.
  const follow = page.locator('[role="tabpanel"][data-state="active"] button:has(svg.lucide-crosshair)').first();
  if (await follow.count()) {
    await follow.click();
    await shot("4-follow");
  }
  await page.evaluate(() => document.querySelectorAll("details").forEach((d) => d.setAttribute("open", "")));
  await shot("5-folds");
  if (lang !== "en") {
    await page.locator("button", { hasText: loc.follow.stop }).first().click().catch(() => {});
    const text = await page.evaluate(() => document.querySelector("main")?.innerText ?? "");
    const english = text.match(/\b(the|of|and|with|people|share|population|mixture)\b/gi);
    if (english) problems.push(`${lang}: English words? ${[...new Set(english)].join(", ")}`);
  }
  // The printed report (what "Save as PDF" draws).
  if (!dark) {
    await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
    await page.waitForTimeout(800);
    await page.emulateMedia({ media: "print" });
    await page.pdf({ path: path.join(outDir, `${lang}-print.pdf`), printBackground: true }).catch((e) => problems.push(`pdf: ${e.message}`));
    await page.emulateMedia({ media: "screen" });
    // Printing the PDF ends with "afterprint": draw the report again.
    await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
    await page.waitForTimeout(800);
    // The report on screen as it prints (screenshots with print media hang headless).
    const style = await page.addStyleTag({ content: ".print-only{display:block!important}.no-print{display:none!important}" });
    const top = await page.evaluate(() => {
      const h = [...document.querySelectorAll("h2")].find((x) => x.closest(".print-only"));
      return h ? h.getBoundingClientRect().top + window.scrollY - 20 : 0;
    });
    for (let k = 0; k < 3; k++) {
      await page.evaluate((y) => window.scrollTo(0, y), top + k * 860);
      await shot(`6-print-${k}`, false);
    }
    await style.evaluate((n) => n.remove());
    await page.evaluate(() => window.dispatchEvent(new Event("afterprint")));
    await nav(loc.nav.bases);
    await page.locator("main button", { hasText: loc.section.ancestry }).first().click();
    await shot("7-bases");
    await nav(loc.nav.guide);
    await page.locator("main nav button", { hasText: loc.guide.country_reference.title }).first().click();
    await shot("8-guide");
  }
  await ctx.close();
}
// A result saved before the reference by country existed (no "ho" reference, no country
// fields), restored with the base already installed: the page must still read it.
{
  const lang = langs[0];
  const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
  const file = fs.existsSync(path.join(dataDir, `ancestry-${lang}.json`)) ? `ancestry-${lang}.json` : "ancestry-es.json";
  const old = read(file);
  old.references = old.references.filter((r) => r.tab !== "ho");
  old.bases_used = old.bases_used.filter((u) => u.id !== "aadr_ho");
  for (const r of old.references) {
    for (const c of r.components) delete c.country, delete c.kind, delete c.world_region;
    for (const p of r.populations) delete p.label, delete p.country;
  }
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
    list_bases: read("bases.json"),
    open_dna: { file_name: "sample-23andMe.txt", path: "C:\\sample-23andMe.txt", summary: read("summary.json") },
    analyse_ancestry: old,
    "plugin:dialog|open": "C:\\sample-23andMe.txt",
  };
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang });
  const page = await ctx.newPage();
  page.on("pageerror", (e) => problems.push(`old report: ${e.message}`));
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
  await page.locator("aside nav button", { hasText: loc.section.ancestry }).first().click();
  await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
  await page.waitForSelector('[data-globe-ready="1"]', { timeout: 30000 });
  await page.waitForTimeout(1500);
  await page.screenshot({ path: path.join(outDir, `${lang}-9-old-report.png`), fullPage: true });
  await page.locator('main [role="tablist"]').first().locator('[role="tab"]').first().click();
  await page.waitForTimeout(400);
  await page.screenshot({ path: path.join(outDir, `${lang}-9-old-report-ho.png`), fullPage: true });
  await ctx.close();
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
