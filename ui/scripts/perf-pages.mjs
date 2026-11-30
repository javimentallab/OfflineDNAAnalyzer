// How long a page takes to open with a real saved analysis, without the desktop app: from the
// click in the menu until the main thread has been quiet (no task over 50 ms) for 1.5 s. Edge
// without a window; the Rust side is replaced by recorded answers.
// Needs `npx vite --port N` running (PORT, default 1420). Usage:
//   node scripts/perf-pages.mjs <saved-analysis.json> <bases.json> <output dir> <runs> <section key ...>
// `saved-analysis.json`: the file the program keeps next to its settings when the analysis is
// kept without a password. Section keys as in `section.*` (history, polygenic, traits...).
// The last run of each page (the first with PROFILE_FIRST=1, when its modules are loaded) is profiled (`<key>.cpuprofile`, opens in the browser DevTools) and
// summed up by file and function. CHANNEL=chrome uses Chrome instead of Edge. THROTTLE=4 slows the processor down 4 times; MOVE=1 also
// times every top tab and a scroll down after the last run.
import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright-core";

const [savedFile, basesFile, outDir, runsArg, ...pages] = process.argv.slice(2);
const runs = Number(runsArg || 3);
const throttle = Number(process.env.THROTTLE || 1);
const saved = JSON.parse(fs.readFileSync(savedFile, "utf8"));
const bases = JSON.parse(fs.readFileSync(basesFile, "utf8"));
const lang = saved.lang ?? "es";
const loc = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, "..", "src", "i18n", "locales", `${lang}.json`), "utf8"));
fs.mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ channel: process.env.CHANNEL ?? "msedge", headless: true, args: ["--mute-audio", "--enable-gpu", "--use-angle=d3d11", "--ignore-gpu-blocklist"] });
const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: lang, colorScheme: "light" });
const page = await ctx.newPage();
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
const answers = {
  get_settings: { language: lang, data_dir: "C:\\data", default_data_dir: "C:\\data", notice_accepted: true, check_updates_on_start: false, keep_analysis: true, keep_unencrypted: true, version: "0.1.0" },
  list_bases: bases,
  load_analysis: saved,
  open_dna: saved.opened,
};
await page.addInitScript((answers) => {
  let next = 1;
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
    transformCallback: () => next++,
    unregisterCallback: () => {},
    convertFileSrc: (p) => p,
    invoke: async (cmd) => (cmd in answers ? structuredClone(answers[cmd]) : cmd.startsWith("plugin:event") ? next++ : null),
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
  window.__long = [];
  new PerformanceObserver((l) => {
    for (const e of l.getEntries()) window.__long.push([e.startTime, e.duration]);
  }).observe({ type: "longtask", buffered: true });
}, answers);
const cdp = await ctx.newCDPSession(page);
if (throttle > 1) await cdp.send("Emulation.setCPUThrottlingRate", { rate: throttle });
await page.goto(`http://127.0.0.1:${process.env.PORT ?? 1420}/`);
await page.waitForSelector("aside nav button");
console.log(
  "webgl:",
  await page.evaluate(() => {
    const g = document.createElement("canvas").getContext("webgl2");
    const d = g?.getExtension("WEBGL_debug_renderer_info");
    return d ? g.getParameter(d.UNMASKED_RENDERER_WEBGL) : String(!!g);
  }),
);

/// Wait until the main thread has had no long task for `quiet` ms.
async function settle(t0, quiet = 1500, max = 60000) {
  const start = Date.now();
  for (;;) {
    await page.waitForTimeout(200);
    const r = await page.evaluate((t0) => {
      const after = window.__long.filter(([s]) => s >= t0 - 5);
      const last = after.reduce((m, [s, d]) => Math.max(m, s + d), t0);
      return { now: performance.now(), last, tasks: after };
    }, t0);
    if (r.now - r.last >= quiet || Date.now() - start > max) {
      return { settle: r.last - t0, busy: r.tasks.reduce((s, [, d]) => s + d, 0), n: r.tasks.length, tasks: r.tasks.map(([s, d]) => [Math.round(s - t0), Math.round(d)]) };
    }
  }
}

function profileSummary(profile, file) {
  fs.writeFileSync(file, JSON.stringify(profile));
  const byId = new Map(profile.nodes.map((n) => [n.id, n]));
  const self = new Map();
  for (let i = 0; i < profile.samples.length; i++) self.set(profile.samples[i], (self.get(profile.samples[i]) ?? 0) + (profile.timeDeltas[i] ?? 0) / 1000);
  const byFile = new Map();
  const byFn = new Map();
  for (const [id, ms] of self) {
    const n = byId.get(id);
    const url = (n.callFrame.url || `(${n.callFrame.functionName})`).replace(/^https?:\/\/[^/]+/, "").replace(/\?.*$/, "");
    const fn = `${n.callFrame.functionName || "(anon)"} ${url}:${n.callFrame.lineNumber + 1}`;
    byFile.set(url, (byFile.get(url) ?? 0) + ms);
    byFn.set(fn, (byFn.get(fn) ?? 0) + ms);
  }
  const top = (m, k) => [...m].sort((a, b) => b[1] - a[1]).slice(0, k).map(([x, ms]) => `${ms.toFixed(0).padStart(6)} ms  ${x}`);
  return { files: top(byFile, 18), fns: top(byFn, 25) };
}

const nav = (name) => page.locator("aside nav button", { hasText: name }).first().click();
await page.waitForTimeout(1500);
await settle(await page.evaluate(() => performance.now()), 1500);
const med = (xs) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)];
for (const key of pages) {
  const results = [];
  for (let run = 0; run < runs; run++) {
    await nav(loc.nav.home);
    await page.waitForTimeout(800);
    await settle(await page.evaluate(() => performance.now()), 1000);
    const prof = run === (process.env.PROFILE_FIRST ? 0 : runs - 1);
    if (prof) {
      await cdp.send("Profiler.enable");
      await cdp.send("Profiler.setSamplingInterval", { interval: 200 });
      await cdp.send("Profiler.start");
    }
    const t0 = await page.evaluate(() => performance.now());
    await page.locator("aside nav button", { hasText: loc.section[key] }).first().click();
    const r = await settle(t0);
    results.push(r);
    console.log(`${key} run ${run}: settle ${r.settle.toFixed(0)} ms, long tasks ${r.n} (busy ${r.busy.toFixed(0)} ms) ${JSON.stringify(r.tasks)}`);
    if (prof) {
      const { profile } = await cdp.send("Profiler.stop");
      const s = profileSummary(profile, path.join(outDir, `${key}.cpuprofile`));
      console.log(`  by file:\n    ${s.files.join("\n    ")}\n  by function:\n    ${s.fns.join("\n    ")}`);
      await page.screenshot({ path: path.join(outDir, `${key}.png`) });
    }
    if (process.env.MOVE && prof) {
      const tabs = page.locator("main [role=tablist]").first().locator("[role=tab]");
      for (let i = 0; i < (await tabs.count()); i++) {
        const t1 = await page.evaluate(() => performance.now());
        await tabs.nth(i).click();
        const m = await settle(t1, 800);
        console.log(`  tab ${i}: settle ${m.settle.toFixed(0)} ms, busy ${m.busy.toFixed(0)} ms`);
      }
      if (await tabs.count()) await tabs.first().click();
      await page.waitForTimeout(500);
      const t2 = await page.evaluate(() => performance.now());
      for (let i = 0; i < 20; i++) {
        await page.mouse.move(700, 500);
        await page.mouse.wheel(0, 400);
        await page.waitForTimeout(60);
      }
      const m = await settle(t2, 800);
      console.log(`  scroll: settle ${m.settle.toFixed(0)} ms, busy ${m.busy.toFixed(0)} ms, ${m.n} long tasks`);
    }
  }
  console.log(`== ${key}: median settle ${med(results.map((r) => r.settle)).toFixed(0)} ms, median busy ${med(results.map((r) => r.busy)).toFixed(0)} ms`);
}
console.log(errors.length ? errors.join("\n") : "no page errors");
await browser.close();
