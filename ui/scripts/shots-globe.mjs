// Screenshots of the globe component alone (dev-globe.html, not part of the program), light and
// dark, turning, with a point selected and as printed. Needs `npx vite --port <PORT>` running.
//   node scripts/shots-globe.mjs <output dir>
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [outDir] = process.argv.slice(2);
fs.mkdirSync(outDir, { recursive: true });
const port = process.env.PORT ?? 1497;
const browser = await chromium.launch({ channel: "msedge", headless: true, args: ["--mute-audio", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
const problems = [];
for (const scheme of ["light", "dark"]) {
  for (const sel of ["", "IBS"]) {
    const ctx = await browser.newContext({ viewport: { width: 900, height: 520 }, colorScheme: scheme });
    const page = await ctx.newPage();
    page.on("pageerror", (e) => problems.push(e.message));
    page.on("console", (m) => m.type() === "error" && problems.push(m.text()));
    await page.goto(`http://127.0.0.1:${port}/dev-globe.html${sel ? `?sel=${sel}` : ""}`);
    await page.waitForSelector('[data-globe-ready="1"]', { timeout: 30000 });
    await page.waitForTimeout(sel ? 3500 : 2500);
    await page.screenshot({ path: path.join(outDir, `globe-${scheme}${sel ? "-sel" : ""}.png`) });
    if (!sel && scheme === "light") {
      await page.emulateMedia({ media: "print" });
      await page.evaluate(() => window.dispatchEvent(new Event("beforeprint")));
      await page.waitForTimeout(500);
      await page.screenshot({ path: path.join(outDir, "globe-print.png"), fullPage: true });
    }
    await ctx.close();
  }
}
await browser.close();
console.log(problems.length ? problems.join("\n") : "no errors");
