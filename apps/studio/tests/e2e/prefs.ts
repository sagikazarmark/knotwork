// Start-up Prefs and `format!` in the route-split web release build:
//
// * the main module's start-up `format!` canary (`<meta name="knot-boot">`,
//   built in `ui::App` before any route module has loaded) reads
//   `knot.boot`, not `""`;
// * stale `knot.ui.lang = hu`, `knot.ui.scale = 150`, `knot.ui.high_contrast =
//   true` in localStorage → reload → the UI uses reviewed English, the
//   Document menu reads "Document", the root font size is 21 px, `<html data-theme>`
//   is `knot-hc` — WebPrefs builds `knot.<key>` with `format!` at start-up;
// * Settings offers only reviewed English, stored under `knot.ui.lang`
//   (never under `""`) and survives a reload; Settings ▸ UI scale → 125 %
//   likewise;
// * no uncaught exceptions.
//
// Before the fix (docs/web-release.md, "Route splitting"), dx's splitter had
// zeroed the `{}{}` template in the main module, so every such `format!`
// returned `""` until the Editor module loaded: all Prefs keys collapsed
// into `""` and saved settings were ignored after a reload.
//
// Usage: bun prefs.ts [<dx public dir>]   (README.md; exits 1 on any FAIL)
// Ports: E2E_PORT (default 9701), E2E_DEVTOOLS_PORT (default 9702).

import { e2eTmp as TMP, Cdp, Report, clickControl, clickText, defaultPublicDir, serveStatic, setDisclosure, sleep, visible } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const PORT = Number(process.env.E2E_PORT ?? 9701);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9702);

const srv = serveStatic(DIR, PORT);
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/prefs-profile` });
const report = new Report();
await c.p("Runtime.enable");
await c.p("Page.enable");

const EDITOR = `!!document.querySelector('[data-testid=canvas-wrap] svg .strands path')`;
const FILE_MENU = `(document.querySelector('[data-testid=file-menu] > summary')?.textContent.trim() || '')`;
const STATE = `({ lang: document.documentElement.lang, fontSize: document.documentElement.style.fontSize,
  theme: document.documentElement.dataset.theme, file: ${FILE_MENU},
  keys: Object.keys(localStorage).sort() })`;

/** Navigates to `path` and waits for the Editor and the prefs script (`<html lang>`). */
async function load(path = "/") {
  await c.navigate(srv.url + path);
  await c.startDocument();
  await sleep(300);
  await c.waitFor(EDITOR, 30000);
  await c.waitFor(`document.documentElement.lang !== ''`, 10000);
  await sleep(300);
}

await report.check("start-up format! canary in the main module", async () => {
  await load("/");
  const v = await c.ev(`document.querySelector('meta[name="knot-boot"]')?.content ?? null`);
  if (v !== "knot.boot") throw new Error(`<meta name="knot-boot"> content = ${JSON.stringify(v)}, want "knot.boot"`);
  return v;
});

await report.check("stored ui.lang / ui.scale / ui.high_contrast apply after reload", async () => {
  await c.ev(`localStorage.clear(); localStorage.setItem('knot.ui.lang', 'hu'); localStorage.setItem('knot.ui.scale', '150');
    localStorage.setItem('knot.ui.high_contrast', 'true'); true`);
  await load("/");
  const s = await c.ev(STATE);
  const ok = s.lang === "en" && s.fontSize === "21px" && s.theme === "knot-hc" && s.file.startsWith("Document");
  if (!ok) throw new Error(JSON.stringify(s));
  return `lang ${s.lang}, ${s.fontSize}, data-theme ${s.theme}, menu "${s.file}"`;
});

await report.check("only reviewed English is offered and survives a reload", async () => {
  await setDisclosure(c, 'summary[aria-controls="studio-application-menu"]');
  await clickControl(c, '#studio-application-menu a[href="/settings"]');
  await c.waitFor(visible('#set-lang'), 30000);
  const options = await c.ev(`Array.from(document.querySelector('#set-lang').options, o => o.value)`);
  if (JSON.stringify(options) !== '["en"]') throw new Error(`unreviewed locales offered: ${options}`);
  const picked = await c.ev(`(() => { const s = document.querySelector('#set-lang'); if (!s) return false;
    s.value = 'en'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`);
  if (!picked) throw new Error("no #set-lang");
  await c.waitFor(`document.documentElement.lang === 'en'`, 5000);
  const stored = await c.ev(`({ lang: localStorage.getItem('knot.ui.lang'), empty: localStorage.getItem('') })`);
  if (stored.lang !== "en" || stored.empty !== null) throw new Error(`stored ${JSON.stringify(stored)}`);
  await load("/");
  const s = await c.ev(STATE);
  if (s.lang !== "en" || !s.file.startsWith("Document") || s.fontSize !== "21px") throw new Error(JSON.stringify(s));
  return `lang ${s.lang}, menu "${s.file}", ${s.fontSize}`;
});

await report.check("Settings ▸ UI scale 125 % survives a reload", async () => {
  await setDisclosure(c, 'summary[aria-controls="studio-application-menu"]');
  await clickControl(c, '#studio-application-menu a[href="/settings"]');
  await c.waitFor(`!!document.querySelector('#set-scale')`, 30000);
  await c.ev(`(() => { const s = document.querySelector('#set-scale'); s.value = '125';
    s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`);
  await c.waitFor(`document.documentElement.style.fontSize === '17px'`, 5000);
  await load("/");
  const s = await c.ev(STATE);
  if (s.fontSize !== "17px" || s.lang !== "en") throw new Error(JSON.stringify(s));
  if (s.keys.includes("")) throw new Error(`localStorage has a "" key: ${JSON.stringify(s.keys)}`);
  return `${s.fontSize}, keys ${s.keys.join(" ")}`;
});

await report.check("Home and the status bar share the saved appearance with Settings", async () => {
  await c.navigate(srv.url + "/");
  await c.waitFor(visible(".home-header .theme-switcher summary"));
  await setDisclosure(c, ".home-header .theme-switcher summary");
  const selected = `document.querySelector('#theme-menu [role=menuitemradio][aria-checked=true]')?.textContent.trim()`;
  if (await c.ev(selected) !== "High-contrast theme") throw new Error("Missing high-contrast override");
  await c.ev(clickText("#theme-menu button", "Dark"));
  await c.waitFor(`document.documentElement.dataset.theme === "knot-dark"`);
  await load("/");
  await setDisclosure(c, ".studio-status .theme-switcher summary");
  if (await c.ev(selected) !== "Dark") throw new Error("Dark appearance not restored in editor");
  await c.ev(clickText("#theme-menu button", "Follow system"));
  await c.waitFor(`!localStorage.getItem('knot.ui.appearance')`);
  await setDisclosure(c, 'summary[aria-controls="studio-application-menu"]');
  await clickControl(c, '#studio-application-menu a[href="/settings"]');
  await c.waitFor(visible("#set-appearance"));
  return c.ev(`document.querySelector('#set-appearance').value === 'system' && !document.querySelector('#set-hc').checked`);
});

await report.check("no uncaught exceptions", async () => {
  if (c.exceptions.length) throw new Error(c.exceptions.join(" | "));
  return true;
});

const ok = report.print();
c.close();
srv.stop();
process.exit(ok ? 0 : 1);
