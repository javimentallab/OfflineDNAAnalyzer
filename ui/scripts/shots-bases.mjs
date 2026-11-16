// Screenshots of the Databases page with several folder selections, with recorded answers
// (JSON written by `cargo run -p dna-health --example dump_report`). Needs `npm run dev` running. Usage:
//   node scripts/shots-bases.mjs <dir with the JSON files> <output dir> [lang ...]
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, outDir, ...only] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const localesDir = path.join(import.meta.dirname, "..", "src", "i18n", "locales");
const langs = only.length ? only : fs.readdirSync(localesDir).map((f) => f.replace(".json", ""));
const bases = read("bases.json");
fs.mkdirSync(outDir, { recursive: true });

// Folder selections to capture, by position in the row: 0 = All, 1..10 = analyses, 11 = Imputation.
const selections = { health: [1], drugs: [2], "health-drugs": [1, 2], imputation: [11], all: [0] };

const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio"] });
const problems = [];
for (const lang of langs) {
  const answers = {
    get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, version: "0.1.0" },
    list_bases: bases,
  };
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang });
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
  await page.locator("aside nav button").nth(2).click();
  const folders = page.locator("main button[aria-pressed]");
  await folders.first().waitFor();
  for (const [name, picks] of Object.entries(selections)) {
    await folders.nth(0).click();
    for (const i of picks) if (i !== 0) await folders.nth(i).click();
    await page.waitForTimeout(250);
    await page.screenshot({ path: path.join(outDir, `${lang}-bases-${name}.png`), fullPage: true });
  }
  await ctx.close();
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no problems detected (look at the screenshots anyway)");
