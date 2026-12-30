// Offline, privacy and update test of the web release build.
//
//   1. Online: load the app; the service worker installs and precaches the
//      build; Settings says "Offline ready".
//   2. Offline (DevTools network emulation on the page and the worker, and
//      the static server stopped): reload; open a Template; export a PNG;
//      download a Print PDF.
//   3. Deploy a second real build. One tab updates, another remains on the
//      old app and first opens Export offline. Collect only after it closes.
//
// Throughout: zero requests to any origin but the app's own (page and
// worker), zero CSP violations, zero uncaught exceptions.
//
// Usage: bun offline.ts <previous public dir> <candidate public dir>

import { mkdirSync, readdirSync, readFileSync, rmSync } from "fs";
import { createHash } from "crypto";
import { e2eTmp as TMP, Cdp, Report, STRANDS, clickControl, clickText, defaultPublicDir, serveStatic, setDisclosure, sleep, type StaticServer } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const NEXT = process.argv[3];
if (!NEXT) throw new Error("offline.ts requires two separately compiled builds; see scripts/release.py fixture");
const worker = (dir: string) => readFileSync(`${dir}/sw.js`, "utf8");
const buildId = (dir: string) => worker(dir).match(/const BUILD_ID = "([a-f0-9]{16})"/)![1];
const wasm = (dir: string, pattern: RegExp) => readdirSync(`${dir}/assets`).filter(f => pattern.test(f));
const digest = (dir: string, file: string) => createHash('sha256').update(readFileSync(`${dir}/assets/${file}`)).digest('hex');
const oldMain = wasm(DIR, /_bg-.*\.wasm$/);
const newMain = wasm(NEXT, /_bg-.*\.wasm$/);
const oldExport = wasm(DIR, /module_\d+_routeExport.*\.wasm$/);
const newExport = wasm(NEXT, /module_\d+_routeExport.*\.wasm$/);
if (buildId(DIR) === buildId(NEXT) || oldMain.length !== 1 || newMain.length !== 1 ||
    digest(DIR, oldMain[0]) === digest(NEXT, newMain[0]) || oldExport.length !== 1 || newExport.length !== 1 ||
    digest(DIR, oldExport[0]) === digest(NEXT, newExport[0]) || oldExport[0] === newExport[0])
  throw new Error("test requires different main AND Export wasm bytes/URLs, not merely different worker IDs");
const PORT = Number(process.env.E2E_PORT ?? 9661);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9662);
const DL = `${TMP}/offline-downloads`;
rmSync(DL, { recursive: true, force: true });
mkdirSync(DL, { recursive: true });

let srv: StaticServer = serveStatic(DIR, PORT);
const ORIGIN = srv.url;
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/offline-profile` });
const report = new Report();
const primary = c.page;
let oldTab = "";
let oldTarget = "";
const buildCaches = `caches.keys().then(k => k.filter(n => /^knot-.*-[a-f0-9]{16}$/.test(n)))`;

// Every request any target makes (page, service worker), by session.
const requests: { url: string; session: string; fromSw: boolean }[] = [];
const sessions = new Set<string>([c.page]);
c.on("Network.requestWillBeSent", (p, s) => requests.push({ url: p.request.url, session: s ?? "", fromSw: false }));
c.on("Network.responseReceived", (p, s) => {
  if (p.response.fromServiceWorker) requests.push({ url: p.response.url, session: s ?? "", fromSw: true });
});
c.on("Target.attachedToTarget", async (p) => {
  sessions.add(p.sessionId);
  await c.send("Network.enable", {}, p.sessionId).catch(() => {});
  await c.send("Runtime.runIfWaitingForDebugger", {}, p.sessionId).catch(() => {});
});
c.on("Target.detachedFromTarget", ({ sessionId }) => sessions.delete(sessionId));
c.on("Page.javascriptDialogOpening", () => c.p("Page.handleJavaScriptDialog", { accept: true }).catch(() => {}));
const downloads: string[] = [];
c.on("Browser.downloadProgress", (p) => {
  if (p.state === "completed") downloads.push(p.guid);
});

await c.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
await c.p("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
await c.p("Runtime.enable");
await c.p("Page.enable");
await c.p("Network.enable");
await c.send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: DL, eventsEnabled: true });
// CSP violations are recorded in the page; FS Access is removed so exports
// take the download path (what Firefox and Safari do; headless Chromium
// cannot answer a save picker).
await c.p("Page.addScriptToEvaluateOnNewDocument", {
  source: `window.__csp = []; document.addEventListener('securitypolicyviolation', e => window.__csp.push(e.violatedDirective + ' ' + e.blockedURI));
           delete window.showSaveFilePicker; delete window.showOpenFilePicker; delete window.showDirectoryPicker;`,
});

const canvas = `!!document.querySelector('[data-testid=canvas-wrap] svg .strands path')`;
const cspViolations: string[] = [];
const collectCsp = async () => cspViolations.push(...((await c.ev(`window.__csp || []`).catch(() => [])) as string[]));

async function reloadDocument() {
  // Page.reload acknowledges the request before destroying the old context.
  // Otherwise startDocument can see the retiring canvas, then click an empty DOM.
  await c.ev(`window.__offlineReloadPending = true`);
  await c.p('Page.reload', { ignoreCache: false });
  await c.waitFor(`!window.__offlineReloadPending && !!document.querySelector('.home-choices a[href="/new"], [data-testid=canvas-wrap]')`, 60000);
  await c.startDocument();
}

async function setOffline(offline: boolean) {
  for (const s of sessions)
    await c
      .send("Network.emulateNetworkConditions", { offline, latency: 0, downloadThroughput: -1, uploadThroughput: -1 }, s)
      .catch(() => {});
}

// ── 1. Online ─────────────────────────────────────────────────────────────
await report.check("loads online, worker installs and precaches the build", async () => {
  await c.navigate(ORIGIN + "/");
  await c.startDocument();
  await c.waitFor(canvas, 30000);
  const cache = await c.waitFor(
    `navigator.serviceWorker.ready.then(async r => { if (!navigator.serviceWorker.controller) return ''; const k = await ${buildCaches}; if (k.length !== 1) return ''; const n = (await (await caches.open(k[0])).keys()).length; return n > 5 ? k[0] + ' (' + n + ' entries)' : ''; })`,
    60000,
    250,
  );
  return cache;
});
await report.check("second old-build tab stays open without loading Export", async () => {
  oldTarget = (await c.send('Target.createTarget', { url: 'about:blank' })).targetId;
  oldTab = (await c.send('Target.attachToTarget', { targetId: oldTarget, flatten: true })).sessionId;
  sessions.add(oldTab);
  c.page = oldTab;
  try {
    await c.p('Runtime.enable'); await c.p('Page.enable'); await c.p('Network.enable');
    await c.p('Network.setCacheDisabled', { cacheDisabled: true });
    await c.p('Page.addScriptToEvaluateOnNewDocument', { source: `delete window.showSaveFilePicker; window.__csp=[]; document.addEventListener('securitypolicyviolation', e=>window.__csp.push(e.violatedDirective));` });
    await c.navigate(ORIGIN + '/'); await c.startDocument(); await c.waitFor(canvas);
    await c.waitFor(`window.__knotSw?.build === '${buildId(DIR)}' && navigator.serviceWorker.controller`);
    await c.ev(`window.__oldTabMarker = true`);
    return !await c.ev(`performance.getEntriesByType('resource').some(r=>r.name.includes('routeExport'))`);
  } finally { c.page = primary; await c.p('Page.bringToFront'); }
});
await report.check("Settings: Offline ready", async () => {
  await setDisclosure(c, 'summary[aria-controls="studio-application-menu"]');
  await c.ev(clickText("#studio-application-menu a", "Settings"));
  const s = await c.waitFor(`document.querySelector('[data-testid=offline-status][data-offline=settings-offline-ready]')?.textContent`, 10000);
  // Settings is a dialog over the Editor: × closes it.
  await c.ev(`document.querySelector('[data-testid=doc-modal] [data-testid=close]').click(), true`);
  await c.waitFor(`!document.querySelector('[role=dialog]') && ${canvas}`);
  return s;
});

// ── 2. Offline ────────────────────────────────────────────────────────────
const servedOnline = srv.log.length;
srv.stop();
await setOffline(true);
const offlineFrom = requests.length;

await report.check("offline reload starts the Editor", async () => {
  await collectCsp();
  await reloadDocument();
  await sleep(300);
  await c.waitFor(canvas, 30000);
  return `${await c.ev(STRANDS)}, ${await c.ev("navigator.onLine ? 'navigator.onLine' : 'navigator offline'")}`;
});
await report.check("offline: open a Template (Solomon's knot)", async () => {
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  await c.waitFor(clickText('[data-testid=file-menu] [role=menuitem]', 'New'), 5000);
  await c.waitFor(`document.querySelector('#new-create')`);
  await clickControl(c, '.creation-tabs a[href="/templates"]');
  await c.waitFor(`document.querySelector('.creation-templates button')`);
  await c.waitFor(clickText('.creation-templates button', "Solomon's knot"), 5000); await sleep(200);
  await c.ev(`document.querySelector('#new-create').click()`);
  await sleep(300);
  if (await c.ev(`!!document.querySelector('[data-testid=doc-modal]')`)) await c.ev(clickText("[data-testid=doc-modal] button", "Don’t save"));
  return await c.waitFor(`${STRANDS}.includes('2 Strands') && document.title`, 15000);
});
await report.check("offline: edit (toggle the Pivot under the cursor) and undo", async () => {
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
  await c.key("Enter", "Enter", 13, 0, "\r");
  const edited = await c.waitFor(`document.title.includes('●') && ${STRANDS}`, 10000);
  await c.key("z", "KeyZ", 90, 2);
  const undone = await c.waitFor(`${STRANDS}.includes('2 Strands') && ${STRANDS}`, 10000);
  return `${edited} → undo → ${undone}`;
});
await report.check("offline: Share shows the code and QR (no network)", async () => {
  await c.ev(clickText("button", "Share…"));
  const code = await c.waitFor(`document.querySelector('[data-testid=share-qr] svg') && document.querySelector('[data-testid=share-code]')?.textContent`, 10000);
  await clickControl(c, '[data-testid=doc-modal] [data-testid=close]');
  await c.waitFor(`!document.querySelector('[role=dialog]')`);
  return code;
});
await report.check("offline: Export a PNG (raster in the Export chunk)", async () => {
  const before = downloads.length;
  await setDisclosure(c, 'summary[aria-controls="studio-export-menu"]');
  await c.ev(clickText("a", "Export"));
  await c.waitFor(`!!document.querySelector('[role=dialog] input[name=format]')`, 15000);
  await c.ev(`[...document.querySelectorAll('[role=dialog] label')].find(l => l.textContent.trim() === 'PNG').querySelector('input').click(), true`);
  await sleep(300);
  await c.ev(clickText("[role=dialog] button", "Export"));
  const t0 = Date.now();
  while (downloads.length === before && Date.now() - t0 < 30000) await sleep(100);
  const png = readdirSync(DL).find((f) => f.endsWith(".png"));
  if (!png) return false;
  const b = readFileSync(`${DL}/${png}`);
  return b.subarray(1, 4).toString() === "PNG" ? `${png} (${b.length} bytes)` : false;
});
await report.check("offline: More outputs — a layered PSD and a GIF", async () => {
  // A finished export closes the dialog: open it again.
  await setDisclosure(c, 'summary[aria-controls="studio-export-menu"]');
  await c.ev(clickText("a", "Export"));
  await c.waitFor(`!!document.querySelector("#art-outputs > summary")`, 15000);
  await setDisclosure(c, '#art-outputs > summary');
  const got = async (key: string, ext: string, magic: string) => {
    const before = downloads.length;
    await c.ev(
      `(() => { const s = document.querySelector("#art-out-kind"); s.value = ${JSON.stringify(key)}; s.dispatchEvent(new Event("change", { bubbles: true })); return true; })()`,
    );
    await sleep(300);
    await c.ev(`(document.querySelector("#art-out-do").click(), true)`);
    const t0 = Date.now();
    while (downloads.length === before && Date.now() - t0 < 60000) await sleep(100);
    const f = readdirSync(DL).find((x) => x.endsWith("." + ext));
    if (!f) return false;
    const b = readFileSync(`${DL}/${f}`);
    return b.subarray(0, magic.length).toString() === magic ? `${f} (${b.length} bytes)` : false;
  };
  const psd = await got("psd", "psd", "8BPS");
  const gif = psd && (await got("gif", "gif", "GIF89a"));
  return psd && gif ? `${psd}, ${gif}` : false;
});
await report.check("offline: download a Print PDF", async () => {
  await clickControl(c, '.knot-output-frame [data-testid=close]');
  await c.waitFor(`!document.querySelector('.knot-output-frame')`);
  await setDisclosure(c, 'summary[aria-controls="studio-export-menu"]');
  await clickControl(c, 'header a[href="/print"]');
  await c.waitFor(`[...document.querySelectorAll('[role=dialog] button')].some(b => b.textContent.trim() === 'Download PDF' && !b.disabled)`, 30000);
  const before = downloads.length;
  await c.waitFor(clickText("[role=dialog] button", "Download PDF"), 5000);
  const t0 = Date.now();
  while (downloads.length === before && Date.now() - t0 < 60000) await sleep(100);
  const pdf = readdirSync(DL).find((f) => f.endsWith(".pdf"));
  if (!pdf) return false;
  const b = readFileSync(`${DL}/${pdf}`);
  return b.subarray(0, 5).toString() === "%PDF-" ? `${pdf} (${b.length} bytes)` : false;
});
await collectCsp();
const offlineRequests = requests.slice(offlineFrom);
await report.check("offline: every request was answered by the service worker", async () => {
  const sent = offlineRequests.filter((r) => !r.fromSw && !r.url.startsWith("data:") && !r.url.startsWith("blob:"));
  const answered = new Set(offlineRequests.filter((r) => r.fromSw).map((r) => r.url));
  const missed = sent.filter((r) => !answered.has(r.url));
  return missed.length === 0 ? `${answered.size} URLs from the worker's cache` : (console.log(missed), false);
});

// ── 3. Update ─────────────────────────────────────────────────────────────
await report.check("failed install keeps the active build and can be retried", async () => {
  srv = serveStatic(NEXT, PORT);
  srv.override.set('/sw.js', worker(NEXT).replace('const PRECACHE = [', 'const PRECACHE = ["missing-install-asset.wasm", '));
  await setOffline(false);
  await c.waitFor(`window.__knotSw.reg.update().then(() => true, () => false)`, 20000, 500);
  await c.waitFor(`!window.__knotSw.reg.installing && !window.__knotSw.reg.waiting`, 60000);
  return srv.log.some(r => r.path === '/missing-install-asset.wasm' && r.status === 404) &&
    await c.ev(`${buildCaches}.then(k => k.length === 1 && k[0].endsWith('${buildId(DIR)}'))`);
});
await report.check("a new build's worker waits; the app offers 'Update available — reload'", async () => {
  // Print stays open after downloading. The update bar is correctly inert
  // until the modal releases the shell.
  await clickControl(c, '.knot-output-frame [data-testid=close]');
  await c.waitFor(`!document.querySelector('[role=dialog]')`);
  srv.override.delete('/sw.js');
  await setOffline(false);
  const oldCache = (await c.ev(buildCaches))[0];
  // What the browser does on a navigation or the app's hourly check; retried
  // because Chromium may still be settling the offline → online switch.
  await c.waitFor(`window.__knotSw.reg.update().then(() => true, () => false)`, 20000, 500);
  const bar = await c.waitFor(`document.querySelector('[data-testid=update-bar]')?.textContent`, 60000, 200);
  // Periodic lease replies from the active worker must not dismiss this offer.
  await c.ev(`navigator.serviceWorker.controller.postMessage({type:'CLIENT_BUILD',build:window.__knotSw.build})`);
  await sleep(250);
  if (!await c.ev(`!!document.querySelector('[data-testid=update-bar]')`)) return false;
  const stillOld = await c.ev(`caches.keys().then(k => k.join(','))`);
  return bar && stillOld.includes(oldCache) ? `${bar.trim()} (still on ${oldCache})` : false;
});
await report.check("only accepting tab reloads; active old tab's cache survives", async () => {
  await c.ev(`window.__marker = 1, true`);
  await c.waitFor(clickText("[data-testid=update-bar] button", "Update available"), 5000);
  await c.waitFor(`!window.__marker`, 30000);
  await c.startDocument();
  await c.waitFor(canvas, 30000);
  await c.waitFor(`window.__knotSw?.build === '${buildId(NEXT)}'`, 30000);
  const keys = await c.waitFor(`${buildCaches}.then(k => k.length === 2 ? k.join(',') : '')`, 30000);
  const bar = await c.ev(`!!document.querySelector('[data-testid=update-bar]')`);
  return !bar ? `caches: ${keys}` : false;
});
await report.check("suspended worker restarts; old tab first loads its distinct Export wasm offline", async () => {
  // A stopped Chromium worker can defer CDP commands until its next fetch.
  // Take the live sessions offline before suspending it.
  srv.stop();
  await setOffline(true);
  // Force worker globals to disappear; durable client leases must still work.
  await c.send('ServiceWorker.enable', {}, primary);
  await c.send('ServiceWorker.stopAllWorkers', {}, primary);
  c.page = oldTab;
  try {
    await c.p('Page.bringToFront');
    if (!await c.ev(`window.__oldTabMarker && window.__knotSw.build === '${buildId(DIR)}'`)) return false;
    await c.ev(`navigator.serviceWorker.controller.postMessage({type:'COLLECT'})`);
    await setDisclosure(c, 'summary[aria-controls="studio-export-menu"]');
    await clickControl(c, 'header a[href="/export"]');
    await c.waitFor(`!!document.querySelector('[role=dialog] input[name=format]')`, 30000);
    // Exact old URL, not a current-build substitute; HTTP cache is disabled.
    const served = requests.some(r => r.session === oldTab && r.fromSw && r.url.endsWith('/' + oldExport[0]));
    const bytes = await c.ev(`fetch('/assets/${oldExport[0]}').then(r=>r.arrayBuffer()).then(async b=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',b))).map(n=>n.toString(16).padStart(2,'0')).join(''))`);
    await collectCsp();
    return served && bytes === digest(DIR, oldExport[0]) && await c.ev(`window.__oldTabMarker === true`);
  } finally { c.page = primary; await c.p('Page.bringToFront'); }
});
await report.check("closing last old tab allows GC; candidate still starts offline with notices", async () => {
  await c.send('Target.closeTarget', { targetId: oldTarget });
  await c.waitFor(`navigator.serviceWorker.controller.postMessage({type:'COLLECT'}), ${buildCaches}.then(k=>k.length===1 && k[0].endsWith('${buildId(NEXT)}'))`, 30000, 250);
  await reloadDocument(); await c.waitFor(canvas, 30000);
  return await c.ev(`fetch('/THIRD-PARTY-NOTICES.txt').then(r=>r.text()).then(t=>t.includes('SIL OPEN FONT LICENSE') && t.includes('Rust dependency licence notices'))`);
});
await collectCsp();

// ── Privacy ───────────────────────────────────────────────────────────────
await report.check("zero requests to other origins (page and worker)", async () => {
  const foreign = requests.filter((r) => /^(https?|wss?):/.test(r.url) && !r.url.startsWith(ORIGIN));
  return foreign.length === 0
    ? `${requests.length} requests, all to ${ORIGIN} (${servedOnline} served online before going offline)`
    : (console.log(foreign.map((f) => f.url)), false);
});
await report.check("zero CSP violations", async () => (cspViolations.length === 0 ? true : (console.log(cspViolations), false)));
await report.check("zero uncaught exceptions", async () => (c.exceptions.length === 0 ? true : (console.log(c.exceptions), false)));

const ok = report.print();
c.close();
srv.stop();
process.exit(ok ? 0 : 1);
