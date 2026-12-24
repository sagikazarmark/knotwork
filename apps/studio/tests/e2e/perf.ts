// Performance measurement of the web release build.
// Headless Chromium on this machine; Emulation.setCPUThrottlingRate
// ×4 is the stand-in for the 4 GB reference Chromebook until it is measured
// on the real device (docs/device-matrix.md).
//
// Per CPU rate (×1, ×4), in a fresh profile:
//   * cold load → interactive: navigation start until the Editor has drawn
//     the Knot and the status bar (the next frame after the DOM commit); the
//     ×4 run also throttles the network to 10 Mbit/s, 40 ms RTT ("school
//     Wi-Fi"); then a warm reload (service worker cache);
//   * 20×20 Grid, toggle → paint: Enter on the canvas (the keyboard path of a
//     tap; same command) until the frame after the last DOM mutation of the
//     canvas and status bar (tooltips and diagnostics are not painted and do not
//     count: the timing attribute is updated when a
//     Skeleton-first derivation finishes its full-detail list in the
//     background); plus the Event Timing duration of the keydown;
//   * 200×200 Grid: resize and toggle — completion time and the longest
//     main-thread task (PerformanceObserver "longtask").
//
// Budgets: 20×20 toggle < 100 ms (reference Chromebook);
// 200×200 toggle < 500 ms; no task > 100 ms during edits; load < 5 s.
// Timing budgets fail the process with --strict (this machine is a proxy).
// Invalid/missing samples, timeouts and runtime errors always fail it.
//
// Usage: bun perf.ts [<dx public dir>] [--runs N] [--json out.json] [--strict] [--walk]
// --walk uses fresh Grids and distinct interior Pivots, then real Undo/Redo.
// It is a separate workload, never pooled with the repeated three-state cycle.
// Colour restoration is mandatory. --allow-legacy-colours requires --walk
// and --json <baseline report>, and marks that report diagnostic-only.

import { writeFileSync } from "fs";
import { e2eTmp as TMP, Cdp, defaultPublicDir, openInspector, resizeGrid, serveStatic, setDisclosure, sleep } from "./lib.ts";
import { deriveMs, historyColourErrors, historyColourPolicy, sampleErrors, stats, type Sample } from "./perf-gate.ts";
type Toggle = Sample & { firstPaint: number | null; deriveTimings: Record<string, unknown> | null };

const args = process.argv.slice(2);
const opt = (name: string) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : undefined;
};
const DIR = args.find((a, i) => !a.startsWith("--") && !["--runs", "--json"].includes(args[i - 1] ?? "")) ?? defaultPublicDir();
const RUNS = Number(opt("--runs") ?? 15);
const WALK = args.includes("--walk");
const COLOUR_POLICY = historyColourPolicy(args);
if (!Number.isInteger(RUNS) || RUNS < 1) throw new Error("--runs must be a positive integer");
if (WALK && RUNS > 17) throw new Error("--walk supports at most 17 distinct Pivots in the 20×20 row");
const PORT = Number(process.env.E2E_PORT ?? 9681);
// DevTools: E2E_DEVTOOLS_PORT + CPU rate (default 9683 and 9686).
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9682);

const INSTRUMENT = `
window.__perf = { longtasks: [], events: [], ready: 0, readyPaint: 0, longtaskSupported: PerformanceObserver.supportedEntryTypes.includes('longtask') };
new PerformanceObserver(l => { for (const e of l.getEntries()) __perf.longtasks.push({ start: e.startTime, dur: e.duration }); }).observe({ type: 'longtask', buffered: true });
try { new PerformanceObserver(l => { for (const e of l.getEntries()) __perf.events.push({ name: e.name, start: e.startTime, dur: e.duration }); }).observe({ type: 'event', durationThreshold: 16, buffered: true }); } catch (_) {}
document.addEventListener('DOMContentLoaded', () => {
  const mo = new MutationObserver(() => {
    if (__perf.ready || !document.querySelector('[data-testid=canvas-wrap] svg .strands path') || !document.querySelector('[data-testid=statusbar]')) return;
    __perf.ready = performance.now();
    mo.disconnect();
    requestAnimationFrame(() => setTimeout(() => { __perf.readyPaint = performance.now(); }, 0));
  });
  mo.observe(document.body, { childList: true, subtree: true });
});
// Arms a measurement of the next Enter keydown: resolves when the canvas and
// status bar have been quiet for 'quiet' ms after the frame following their
// last mutation.
window.__arm = (quiet) => new Promise((resolve) => {
  const roots = [document.querySelector('[data-testid=canvas-wrap]'), document.querySelector('[data-testid=statusbar]')].filter(Boolean);
  let t0 = null, firstMut = 0, lastMut = 0, lastPaint = 0, muts = 0, firstPaint = null;
  const ltFrom = __perf.longtasks.length, evFrom = __perf.events.length;
  const onKey = (e) => { if (t0 === null && e.key === 'Enter') t0 = e.timeStamp; };
  window.addEventListener('keydown', onKey, true);
  // The first frame after changed Strand geometry, not a progress/status or
  // cursor mutation. Diagnostic only: final-latency gates remain unchanged.
  const geometry = new MutationObserver(records => {
    if (t0 === null || firstPaint !== null) return;
    const changed = records.some(r => {
      const e = r.target instanceof Element ? r.target : r.target.parentElement;
      return e?.closest('.strands') || [...r.addedNodes].some(n => n instanceof Element && (n.matches('.strands') || n.querySelector('.strands')));
    });
    if (changed) {
      geometry.disconnect();
      requestAnimationFrame(() => setTimeout(() => { firstPaint = performance.now() - t0; }, 0));
    }
  });
  const svg = document.querySelector('[data-testid=canvas-wrap] svg.canvas');
  if (svg) geometry.observe(svg, {subtree:true,childList:true,attributes:true,attributeFilter:['d','fill','stroke','stroke-width','opacity','transform']});
  const mo = new MutationObserver((records) => {
    // Inspector/focus work can settle between arming and the actual input.
    // Only mutations in the input window may establish the commit/paint clocks.
    if (t0 === null) return;
    if (records.every((r) => r.type === 'attributes' && ['title','data-derive-timings'].includes(r.attributeName))) return;
    muts++;
    lastMut = performance.now();
    if (!firstMut) firstMut = lastMut;
    requestAnimationFrame(() => setTimeout(() => { lastPaint = performance.now(); }, 0));
  });
  for (const r of roots) mo.observe(r, { subtree: true, childList: true, attributes: true, characterData: true });
  const done = (timeout) => {
    clearInterval(iv); mo.disconnect(); geometry.disconnect();
    window.removeEventListener('keydown', onKey, true);
    const lts = __perf.longtasks.slice(ltFrom).filter(l => t0 !== null && l.start + l.dur >= t0);
    const evs = __perf.events.slice(evFrom).filter(e => e.name === 'keydown');
    const derive = ${deriveMs};
    resolve({ timeout, derive, firstPaint, latency: lastPaint - t0, commit: firstMut - t0, last: lastMut - t0, muts,
      completion: performance.now() - t0, fullStageIdle: !document.querySelector('[data-testid=canvas-wrap].updating'),
      longest: lts.reduce((m, l) => Math.max(m, l.dur), 0), longtasks: lts.length,
      eventTiming: evs.reduce((m, e) => Math.max(m, e.dur), 0) });
  };
  const started = performance.now();
  const iv = setInterval(() => {
    const now = performance.now();
    if (t0 !== null && lastPaint && lastPaint >= lastMut && now - lastMut > quiet && !document.querySelector('[data-testid=canvas-wrap].updating')) done(false);
    else if (now - started > 60000) done(true);
  }, 20);
});`;

const f = (n: number | null | undefined) => (n == null ? "–" : n.toFixed(1));

const srv = serveStatic(DIR, PORT);
const results: any = { dir: DIR, date: new Date().toISOString(), runs: RUNS, workload: WALK ? "distinct-interior-pivots" : "repeated-three-state-cycle", ...COLOUR_POLICY, configs: [] };
if (COLOUR_POLICY.baselineDiagnosticsOnly) console.warn("BASELINE DIAGNOSTICS ONLY: legacy Strand colour mismatches are recorded, not enforced. Timing and sample gates remain unchanged.");
const errors: string[] = [];
const validate = (label: string, ts: Toggle[], expected: number) => {
  errors.push(...sampleErrors(ts, expected).map(e => `${label}: ${e}`));
};

try {
for (const rate of [4, 1]) {
  const c = await Cdp.launch({ port: DEVTOOLS + rate, profile: `${TMP}/perf-profile-${rate}`, width: 1366, height: 768 });
  // A dead CDP response must fail the replay, rather than hang until its outer
  // process deadline and lose all measurement validity evidence.
  const pageCommand = c.p.bind(c);
  c.p = async (method: string, params: any = {}) => {
    let timer: ReturnType<typeof setTimeout>;
    try {
      return await Promise.race([pageCommand(method, params), new Promise((_, reject) => {
        timer = setTimeout(() => reject(new Error(`CDP timeout: ${method} ${String(params.expression ?? '').slice(0, 100)}`)), 90000);
      })]);
    } finally { clearTimeout(timer!); }
  };
  try {
  await c.p("Runtime.enable");
  await c.p("Page.enable");
  if (WALK) c.on("Page.javascriptDialogOpening", p => {
    // Each fresh-Grid reset deliberately discards the preceding edited Document.
    if (p.type === 'beforeunload') void c.p('Page.handleJavaScriptDialog', { accept: true });
  });
  await c.p("Network.enable");
  await c.p("Page.addScriptToEvaluateOnNewDocument", { source: INSTRUMENT });
  await c.p("Emulation.setCPUThrottlingRate", { rate });
  if (rate > 1)
    await c.p("Network.emulateNetworkConditions", { offline: false, latency: 40, downloadThroughput: 10e6 / 8, uploadThroughput: 5e6 / 8 });
  const cfg: any = { cpu: rate, network: rate > 1 ? "10 Mbit/s, 40 ms" : "localhost", browser: await c.send("Browser.getVersion"), historyChecks: [] };

  // Cold load (also cold on an attached device browser: E2E_CDP).
  console.log(`RUN CPU ×${rate}: cold load`);
  await c.p("Network.clearBrowserCache");
  await c.p("Storage.clearDataForOrigin", { origin: new URL(srv.url).origin, storageTypes: "all" });
  await c.navigate(srv.url + "/");
  await c.startDocument();
  await c.waitFor(`window.__perf && __perf.readyPaint`, 60000);
  if (!await c.ev(`__perf.longtaskSupported`)) errors.push(`CPU ×${rate}: long-task observer unavailable`);
  cfg.coldLoad = await c.ev(`({ interactive: __perf.readyPaint, domReady: __perf.ready, fcp: performance.getEntriesByName('first-contentful-paint')[0]?.startTime ?? null, transfer: performance.getEntriesByType('resource').reduce((s, r) => s + r.transferSize, 0) + performance.getEntriesByType('navigation')[0].transferSize, longest: __perf.longtasks.reduce((m, l) => Math.max(m, l.dur), 0) })`);
  results.build = await c.ev(`document.querySelector('meta[name="knot-build"]').content`);
  // Warm load (after the worker has precached).
  await c.waitFor(`!!navigator.serviceWorker.controller`, 120000, 250);
  console.log(`RUN CPU ×${rate}: warm reload`);
  const previousOrigin = await c.ev(`performance.timeOrigin`);
  await c.p("Page.reload");
  // Page.reload acknowledges the request before the old DOM is replaced.
  // Do not let startDocument inspect that DOM and race the next Home render.
  await c.waitFor(`performance.timeOrigin !== ${previousOrigin}`, 60000);
  await c.startDocument();
  await sleep(200);
  await c.waitFor(`window.__perf && __perf.readyPaint`, 60000);
  cfg.warmLoad = await c.ev(`({ interactive: __perf.readyPaint, domReady: __perf.ready, longest: __perf.longtasks.reduce((m, l) => Math.max(m, l.dur), 0) })`);
  await sleep(500);

  // Read only after __arm resolves: diagnostics must not extend or add work
  // inside the input-to-quiet timing window. Older releases have no attribute.
  const deriveTimings = () => c.ev(`(() => {
    const raw = document.querySelector('[data-testid=statusbar]')?.getAttribute('data-derive-timings');
    return raw ? JSON.parse(raw) : null;
  })()`);
  const resize = async (n: number, rows = n) => {
    if (WALK) {
      // Start each walk with a fresh Plait: no Breaks carried from another Grid.
      // Close the live Document's storage connections before clearing its origin.
      await c.navigate('about:blank');
      await c.waitFor(`location.href === 'about:blank'`);
      await Promise.race([
        c.p("Storage.clearDataForOrigin", { origin: new URL(srv.url).origin, storageTypes: "all" }),
        sleep(30000).then(() => { throw new Error('walk origin reset timed out'); }),
      ]);
      const previousOrigin = await c.ev(`performance.timeOrigin`);
      await c.navigate(srv.url + "/");
      await c.waitFor(`performance.timeOrigin !== ${previousOrigin}`, 60000);
      await c.startDocument();
      await c.waitFor(`!document.querySelector('[data-testid=canvas-wrap].updating')`);
    }
    // Reveal the retained fields before arming: navigation is not resize latency.
    await openInspector(c, 'Design');
    await setDisclosure(c, '#studio-source-section > summary');
    await resizeGrid(c, n, rows, () => c.ev(`window.__m = __arm(800), true`));
    const r: Toggle = await c.ev(`window.__m`);
    r.deriveTimings = await deriveTimings();
    validate(`CPU ×${rate} resize ${n}×${rows}`, [r], 1);
    // The form can show a pending draft even if Enter missed the field.
    const summary = await c.ev(`document.querySelector('#canvas-summary')?.textContent`);
    if (!summary?.startsWith(`${n} by ${rows} Grid;`))
      throw new Error(`expected a committed ${n}×${rows} Grid, got: ${summary}`);
    return r;
  };
  const toggles = async (n: number, quiet: number) => {
    const out: Toggle[] = [];
    const cursor = `document.querySelector('#pivot-cursor').textContent.replace(/[\u2066-\u2069]/g, '').trim()`;
    // Check geometry and paint separately so a baseline report identifies colour
    // regressions without confusing them with changed Strand geometry.
    const paint = `JSON.stringify([...document.querySelectorAll('[data-testid=canvas-wrap] svg.canvas .strands path')].map(e => ['d','stroke-width','opacity','transform'].map(a => e.getAttribute(a))))`;
    const colours = `JSON.stringify([...document.querySelectorAll('[data-testid=canvas-wrap] svg.canvas .strands path')].map(e => ['fill','stroke'].map(a => e.getAttribute(a))))`;
    const move = async (key: string, vk: number, modifiers = 0) => {
      const before = await c.ev(cursor);
      await c.key(key, key, vk, modifiers);
      if (key !== 'Home') await c.waitFor(`${cursor} !== ${JSON.stringify(before)}`);
      await sleep(100);
    };
    await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
    if (WALK) {
      await move('Home', 36, 2);
      await move('ArrowDown', 40); await move('ArrowDown', 40);
      await move('ArrowRight', 39); await move('ArrowRight', 39);
    }
    const visited = new Set<string>();
    let beforeLastPaint = '', beforeLastCursor = '', afterLastPaint = '', afterLastCursor = '';
    let beforeLastColours = '', afterLastColours = '';
    for (let i = 0; i < n; i++) {
      if (WALK && i) await move('ArrowRight', 39);
      const before = await c.ev(cursor);
      if (WALK) {
        const location = before.split(':')[0];
        if (visited.has(location) || !before.includes('no Break') || !location.match(new RegExp(`^row 3, column ${i + 3}$`)))
          throw new Error(`walk repeated, non-interior or already edited Pivot: ${before}`);
        visited.add(location);
        if (i === n - 1) { beforeLastPaint = await c.ev(paint); beforeLastCursor = before; beforeLastColours = await c.ev(colours); }
      }
      await c.ev(`window.__m = __arm(${quiet}), true`);
      await c.key("Enter", "Enter", 13, 0, "\r");
      const sample = await c.ev(`window.__m`);
      sample.deriveTimings = await deriveTimings();
      const after = await c.ev(cursor);
      const alerts = await c.ev(`Array.from(document.querySelectorAll('[data-testid=canvas-wrap] [role=alert]')).map(e => e.textContent)`);
      if (before.split(';')[0] === after.split(';')[0]) errors.push(`CPU ×${rate} sample ${i}: no-op Break edit`);
      if (!sample.fullStageIdle || !(sample.completion >= sample.latency)) errors.push(`CPU ×${rate} sample ${i}: incomplete full derivation`);
      if (alerts.length) errors.push(`CPU ×${rate} sample ${i}: ${alerts.join('; ')}`);
      out.push({ ...sample, pivotBefore: before, pivotAfter: after, ...(WALK ? { pivot: [6 + 2 * i, 3] } : {}) });
      await sleep(150);
    }
    if (WALK) {
      afterLastPaint = await c.ev(paint); afterLastCursor = await c.ev(cursor);
      afterLastColours = await c.ev(colours);
      if (beforeLastPaint === afterLastPaint) throw new Error('last walk edit did not change Strand geometry');
      // Real Document History commands, with full rendered-geometry equality.
      await c.key('z', 'KeyZ', 90, 2);
      await c.waitFor(`!document.querySelector('[data-testid=canvas-wrap].updating') && ${cursor} === ${JSON.stringify(beforeLastCursor)} && ${paint} === ${JSON.stringify(beforeLastPaint)}`, 60000);
      const undoColoursEqual = await c.ev(colours) === beforeLastColours;
      await c.key('z', 'KeyZ', 90, 10);
      await c.waitFor(`!document.querySelector('[data-testid=canvas-wrap].updating') && ${cursor} === ${JSON.stringify(afterLastCursor)} && ${paint} === ${JSON.stringify(afterLastPaint)}`, 60000);
      const check = { distinctPivots: visited.size, undo: true, redo: true, fullStageIdle: true, geometryEquality: true,
        undoColoursEqual, redoColoursEqual: await c.ev(colours) === afterLastColours };
      cfg.historyChecks.push(check);
      errors.push(...historyColourErrors(check, COLOUR_POLICY).map(error => `CPU ×${rate} walk ${cfg.historyChecks.length}: ${error}`));
    }
    validate(`CPU ×${rate} toggles`, out, n);
    return out;
  };
  const summary = (ts: Toggle[]) => ({
    samples: ts,
    firstPaint: ts.every(t => t.firstPaint !== null) ? stats(ts.map(t => t.firstPaint!)) : null,
    latency: stats(ts.map((t) => t.latency)),
    commit: stats(ts.map((t) => t.commit)),
    derive: stats(ts.map((t) => t.derive)),
    completion: stats(ts.map((t: any) => t.completion)),
    eventTiming: stats(ts.map((t) => t.eventTiming)),
    longestTask: Math.max(...ts.map((t) => t.longest)),
    timeouts: ts.filter((t) => t.timeout).length,
  });

  console.log(`RUN CPU ×${rate}: 20×20 resize/toggles`);
  cfg.resize20 = await resize(20);
  await sleep(500);
  cfg.toggle20 = summary(await toggles(RUNS, 300));
  console.log(`RUN CPU ×${rate}: 200×200 resize/toggles`);
  cfg.resize200 = await resize(200);
  await sleep(1000);
  cfg.toggle200 = summary(await toggles(RUNS, 800));
  console.log(`RUN CPU ×${rate}: 199×200 long Strand resize/toggles`);
  cfg.resizeLongStrand = await resize(199, 200);
  cfg.toggleLongStrand = summary(await toggles(RUNS, 800));
  // JS heap/DOM counters are useful trends, not total process or Wasm memory.
  cfg.memory = { jsHeap: await c.p("Runtime.getHeapUsage"), dom: await c.p("Memory.getDOMCounters") };
  const alerts = await c.ev(`Array.from(document.querySelectorAll('[data-testid=canvas-wrap] [role=alert]')).map(e => e.textContent)`);
  if (alerts.length) errors.push(`CPU ×${rate}: canvas errors: ${alerts.join('; ')}`);
  cfg.exceptions = c.exceptions.slice(0, 5);
  if (c.exceptions.length) errors.push(`CPU ×${rate}: ${c.exceptions.length} runtime exceptions`);
  results.configs.push(cfg);
  } finally {
  c.close();
  }
}
} catch (error) {
  errors.push(String(error));
} finally {
srv.stop();
}

console.log(`perf — ${DIR}\n`);
for (const cfg of results.configs) {
  console.log(`CPU ×${cfg.cpu}, network ${cfg.network}`);
  console.log(`  cold load → interactive  ${f(cfg.coldLoad.interactive)} ms (FCP ${f(cfg.coldLoad.fcp)} ms, ${(cfg.coldLoad.transfer / 1e6).toFixed(2)} MB transferred, longest task ${f(cfg.coldLoad.longest)} ms)`);
  console.log(`  warm load → interactive  ${f(cfg.warmLoad.interactive)} ms (service worker cache)`);
  console.log(`  20×20 resize             ${f(cfg.resize20.latency)} ms, longest task ${f(cfg.resize20.longest)} ms`);
  const t = cfg.toggle20;
  console.log(`  20×20 toggle → paint     median ${f(t.latency.median)}  p90 ${f(t.latency.p90)}  max ${f(t.latency.max)} ms  (derive median ${f(t.derive.median)} ms, DOM commit median ${f(t.commit.median)} ms; Event Timing median ${f(t.eventTiming.median)} ms; longest task ${f(t.longestTask)} ms; n=${t.latency.n})`);
  console.log(`  200×200 resize           ${f(cfg.resize200.latency)} ms, longest task ${f(cfg.resize200.longest)} ms`);
  const u = cfg.toggle200;
  console.log(`  200×200 toggle → paint   median ${f(u.latency.median)}  max ${f(u.latency.max)} ms  (derive median ${f(u.derive.median)} ms; longest task ${f(u.longestTask)} ms; n=${u.latency.n})`);
  console.log(`  199×200 long Strand      max ${f(cfg.toggleLongStrand.latency.max)} ms; longest task ${f(cfg.toggleLongStrand.longestTask)} ms`);
  for (const key of ['toggle20','toggle200','toggleLongStrand']) console.log(`  ${key} first geometry paint median ${f(cfg[key].firstPaint?.median)} p90 ${f(cfg[key].firstPaint?.p90)} max ${f(cfg[key].firstPaint?.max)} ms (diagnostic; gates use final latency)`);
  if (cfg.exceptions.length) console.log("  exceptions:", cfg.exceptions);
}
const x4 = results.configs.find((c: any) => c.cpu === 4);
if (results.configs.length !== 2) errors.push("missing CPU configurations");
const gates: [string, boolean][] = [
  ["complete, valid samples with no errors", errors.length === 0],
  ["20×20 toggle → paint p90 < 100 ms (CPU ×4 proxy)", x4?.toggle20.latency.p90 < 100],
  ["200×200 toggle < 500 ms (CPU ×4)", x4?.toggle200.latency.max < 500],
  ["199×200 long Strand toggle < 500 ms (CPU ×4)", x4?.toggleLongStrand.latency.max < 500],
  ["no task > 100 ms during 20×20 edits (CPU ×4)", x4?.toggle20.longestTask <= 100 && x4?.resize20.longest <= 100],
  ["no task > 100 ms during 200×200 edits (CPU ×4)", x4?.toggle200.longestTask <= 100 && x4?.resize200.longest <= 100],
  ["no task > 100 ms during 199×200 edits (CPU ×4)", x4?.toggleLongStrand.longestTask <= 100 && x4?.resizeLongStrand.longest <= 100],
  ["cold load → interactive < 5 s (CPU ×4, 10 Mbit/s)", x4?.coldLoad.interactive > 0 && x4?.coldLoad.interactive < 5000],
];
results.gates = gates;
results.errors = errors;
for (const error of errors) console.error(error);
console.log();
for (const [name, ok] of gates) console.log(`${ok ? "PASS" : "FAIL"}  ${name}`);
if (opt("--json")) writeFileSync(opt("--json")!, JSON.stringify(results, null, 2));
process.exit(errors.length || (args.includes("--strict") && !gates.every(([, ok]) => ok)) ? 1 : 0);
