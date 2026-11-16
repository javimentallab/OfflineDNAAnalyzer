// Print the Health page to PDF with recorded answers, to check the printed report.
// Needs a Vite server. Usage: PORT=1421 node scripts/pdf-health.mjs <json dir> <out.pdf> [lang]
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [dataDir, out, lang = "es"] = process.argv.slice(2);
const read = (f) => JSON.parse(fs.readFileSync(path.join(dataDir, f), "utf8"));
const loc = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, "..", "src", "i18n", "locales", `${lang}.json`), "utf8"));
const answers = {
  get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, version: "0.1.0" },
  list_bases: read("bases.json"),
  open_dna: { file_name: "sample-23andMe.txt", summary: read("summary.json") },
  analyse_health: read(fs.existsSync(path.join(dataDir, `health-${lang}.json`)) ? `health-${lang}.json` : "health-en.json"),
  "plugin:dialog|open": "C:\\sample-23andMe.txt",
};
const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio"] });
const page = await (await browser.newContext({ locale: lang })).newPage();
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
await page.locator("main button").first().click();
await page.waitForTimeout(400);
await page.locator("aside nav button").nth(1).click();
await page.getByRole("button", { name: loc.health.analyse, exact: true }).click();
await page.waitForSelector('[role="tablist"]');
await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
await page.emulateMedia({ media: "print" });
await page.setViewportSize({ width: 900, height: 1200 });
await page.addStyleTag({ content: "html,body,#root{height:auto!important} main{overflow:visible!important}" });
await page.screenshot({ path: out.replace(/\.pdf$/, ".png"), fullPage: true });
await page.pdf({ path: out, format: "A4", printBackground: true, margin: { top: "12mm", bottom: "12mm", left: "10mm", right: "10mm" } });
await browser.close();
console.log("pdf written");
