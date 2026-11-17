// Screenshots of the Haplogroups page without the desktop app, like `shots.mjs`: the Rust side
// is replaced by recorded answers. Needs `npx vite --port <PORT>` running. Usage:
//   node scripts/shots-haplogroups.mjs <dir with summary.json, bases.json> <dir with haplogroups-<lang>.json, bases-haplo.json> <output dir> [lang ...]
// The recorded reports come from `cargo run -p dna-haplo --example dump_haplo`, the bases from
// `--example dump_bases`. A woman's report is made from the man's one (no Y).
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, haploDir, outDir, ...only] = process.argv.slice(2);
const read = (d, f) => JSON.parse(fs.readFileSync(path.join(d, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : ["es", "en"];
const summary = read(dataDir, "summary.json");
const bases = [...read(dataDir, "bases.json"), ...read(haploDir, "bases-haplo.json")];
fs.mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const problems = [];
for (const lang of langs) {
  for (const who of ["man", "woman"]) {
    const report = read(haploDir, `haplogroups-${lang}.json`);
    if (who === "woman") {
      report.sex = "Female";
      report.y = { ...report.y, status: "female", haplogroup: "", path: [], next: [], alternatives: [], unexplained: [], missing: [] };
      report.y_markers = [];
    }
    const answers = {
      get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: false, version: "0.1.0" },
      list_bases: bases,
      open_dna: { file_name: "sample-23andMe.txt", summary: { ...summary, sex: who === "woman" ? "Female" : summary.sex } },
      analyse_haplogroups: report,
      "plugin:dialog|open": "C:\\sample-23andMe.txt",
    };
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: process.env.DARK ? "dark" : "light" });
    const page = await ctx.newPage();
    page.on("pageerror", (e) => problems.push(`${lang}/${who}: ${e.message}`));
    page.on("console", (m) => m.type() === "error" && problems.push(`${lang}/${who} console: ${m.text().slice(0, 200)}`));
    ctx.on("response", (r) => r.status() >= 400 && problems.push(`${lang}/${who} ${r.status()}: ${r.url()}`));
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
      await page.screenshot({ path: path.join(outDir, `${lang}-${who}-${name}.png`), fullPage: true });
    };
    await page.waitForSelector("main");
    await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
    await page.locator("main button").first().click();
    await page.waitForTimeout(400);
    const loc = JSON.parse(fs.readFileSync(path.join(localesDir, `${lang}.json`), "utf8"));
    await page.locator("aside nav button", { hasText: loc.section.haplogroups }).first().click();
    await shot("1-waiting");
    await page.getByRole("button", { name: loc.analysis.analyse, exact: true }).click();
    await page.waitForSelector('[role="tablist"]');
    const topTabs = page.locator('[role="tablist"]').first().locator('[role="tab"]');
    for (let i = 0; i < (await topTabs.count()); i++) {
      await topTabs.nth(i).click();
      const subTabs = page.locator('[role="tabpanel"][data-state="active"] [role="tablist"]').first().locator('[role="tab"]');
      if ((await subTabs.count()) === 0) await shot(`2-tab${i}`, 1500);
      for (let j = 0; j < (await subTabs.count()); j++) {
        await subTabs.nth(j).click();
        await shot(`2-tab${i}-${j}`, j === 0 ? 2500 : 300);
      }
    }
    if (who === "man") {
      // Press the first stop under the globe: its card opens on the globe.
      await topTabs.nth(1).click();
      await page.locator('[role="tabpanel"][data-state="active"] ol button').last().click();
      await shot("3-globe-selected", 2500);
      // Follow a branch across the tabs.
      await topTabs.nth(2).click();
      const follow = page.locator("main button:has(svg.lucide-crosshair)").first();
      if (await follow.count()) {
        await follow.click();
        await shot("4-follow");
      }
      await page.locator("aside nav button", { hasText: loc.nav.bases }).first().click();
      await page.locator("main button", { hasText: loc.section.haplogroups }).first().click();
      await shot("5-bases");
    }
    const over = await page.evaluate(() =>
      [...document.querySelectorAll("button, h1, h2, h3, span, dd, dt, p")]
        .filter((e) => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflow !== "visible")
        .map((e) => e.textContent?.slice(0, 60)),
    );
    if (over.length) problems.push(`${lang}/${who}: cut text: ${over.join(" | ")}`);
    await ctx.close();
  }
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
