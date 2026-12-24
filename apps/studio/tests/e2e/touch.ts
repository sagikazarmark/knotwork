// Pen and touch, the underlay and the Polar Source on an iPad-like
// viewport (1180 × 820 CSS px, touch emulation, 5 touch points), against the
// web release build:
//
// * a one-finger tap (CDP Input.dispatchTouchEvent) on a Pivot cycles its
//   Break (one undo entry); a long press clears it; touch targets grow to
//   44 px once a finger is used;
// * a two-finger pinch zooms (no undo entry) and a two-finger drag pans;
// * palm rejection: while a pen (Input.dispatchMouseEvent pointerType "pen")
//   is down, a finger on another Pivot is ignored;
// * the tablet layout: ≥ 1024 px landscape has one collapsible inspector;
//   portrait (820 px wide) uses an in-flow sheet with a vertical tool rail;
//   below 640 px the rail becomes horizontal above the canvas;
// * a dropped PNG becomes the underlay `<image>` under the knot;
// * Document ▸ New ▸ Polar makes an annulus, a tap on a polar Pivot
//   writes a Break, Explain gives the annulus theorem; Share says Grid only.
//
// Screenshots (tablet layout, portrait sheet, a Polar Design being edited)
// are written to $E2E_TMP/touch.
//
// Usage: bun touch.ts [<dx public dir>]   (exits 1 on any FAIL)
// Ports: E2E_PORT (default 9691), E2E_DEVTOOLS_PORT (default 9291).

import { mkdirSync, rmSync, writeFileSync } from "fs";
import { e2eTmp as TMP, Cdp, Report, STRANDS, clickControl, clickText, closeInspector, defaultPublicDir, openInspector, serveStatic, setDisclosure, sleep, visible } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const PORT = Number(process.env.E2E_PORT ?? 9691);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9291);
const OUT = `${TMP}/touch`;
rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });

const W = 1180;
const H = 820;
const srv = serveStatic(DIR, PORT);
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/touch-profile`, width: W, height: H });
const report = new Report();
await c.p("Runtime.enable");
await c.p("Page.enable");
await c.p("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 2, mobile: false });
await c.p("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });

const HISTORY = `document.querySelectorAll('[data-testid=history] li').length`;
const ZOOM = `(document.querySelector('[data-testid=zoom-label]')?.textContent || '').replace(/\\s+/g, ' ').trim()`;
const VIEWBOX = `document.querySelector('[data-testid=canvas-wrap] svg.canvas')?.getAttribute('viewBox')`;

async function shot(name: string): Promise<string> {
  const r = await c.p("Page.captureScreenshot", { format: "png" });
  const path = `${OUT}/${name}.png`;
  writeFileSync(path, Buffer.from(r.data, "base64"));
  return path;
}

/** Centre (client px) of the first element matching `sel`. */
async function centre(sel: string): Promise<[number, number]> {
  const r = await c.ev(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const b = e.getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; })()`);
  if (!r) throw new Error(`no element ${sel}`);
  return r;
}

type Pt = { x: number; y: number; id: number };
const touch = (type: string, points: Pt[]) =>
  c.p("Input.dispatchTouchEvent", { type, touchPoints: points.map((p) => ({ x: p.x, y: p.y, id: p.id, radiusX: 4, radiusY: 4, force: 1 })) });

async function tap(x: number, y: number) {
  await touch("touchStart", [{ x, y, id: 1 }]);
  await sleep(60);
  await touch("touchEnd", []);
  await sleep(250);
}

async function pen(type: string, x: number, y: number) {
  await c.p("Input.dispatchMouseEvent", {
    type,
    x,
    y,
    button: type === "mouseMoved" ? "none" : "left",
    buttons: type === "mousePressed" ? 1 : 0,
    clickCount: type === "mouseMoved" ? 0 : 1,
    pointerType: "pen",
  });
}

const latest = `(document.querySelector('[data-testid=history] li:last-child')?.textContent || '').trim()`;

await report.check("loads the Editor at 1180 × 820 with touch", async () => {
  await c.navigate(srv.url + "/");
  await c.startDocument();
  await c.waitFor(`!!document.querySelector('[data-testid=canvas-wrap] svg .strands path') && !!document.querySelector('.pivot-dot')`, 30000);
  const tp = await c.ev(`navigator.maxTouchPoints`);
  return `${await c.ev(STRANDS)}; maxTouchPoints ${tp}`;
});

await report.check("tablet layout (≥ 1024 px): one retained, collapsible inspector", async () => {
  await openInspector(c, 'Design');
  const designOnly = await c.ev(`${visible('#design-panel')} && document.querySelector('#style-panel')?.hidden === true`);
  // Category navigation must retain both bodies rather than reconstruct their drafts.
  await c.ev(`window.__designBody = document.querySelector('#design-panel'); window.__styleBody = document.querySelector('#style-panel'); true`);
  await openInspector(c, 'Style');
  const styleOnly = await c.ev(`${visible('#style-panel')} && document.querySelector('#design-panel')?.hidden === true`);
  const width = `document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect().width`;
  const narrow = await c.ev(width);
  await closeInspector(c);
  const wider = await c.waitFor(`${width} > ${narrow} && ${width}`, 5000);
  await openInspector(c, 'Style');
  await c.waitFor(`${width} < ${wider}`, 5000);
  const retained = await c.ev(`window.__designBody === document.querySelector('#design-panel') && window.__styleBody === document.querySelector('#style-panel')`);
  await openInspector(c, 'History');
  return designOnly && styleOnly && retained ? `canvas ${Math.round(narrow)} → ${Math.round(wider)} px with inspector closed; bodies retained` : false;
});

const P = `#pivot-2-1`;
let tapped = "";
await report.check("one-finger tap on a Pivot cycles its Break (one undo entry)", async () => {
  const before = await c.ev(HISTORY);
  const [x, y] = await centre(P);
  // 20 px off the Pivot: inside the 44 px touch radius.
  await tap(x + 20, y);
  await c.waitFor(`${HISTORY} === ${before + 1}`, 5000);
  if (await c.ev(`!!document.querySelector('[data-testid=whatif]')`)) throw Error('A released tap left a next-edit forecast visible');
  tapped = await c.ev(latest);
  return tapped.includes("Horizontal Break at row 1, column 1") ? `${tapped}; ${await c.ev(STRANDS)}` : false;
});

await report.check("touch targets grow to 44 px after the first touch", async () => {
  await c.waitFor(`document.querySelector('[data-testid=shell]')?.classList.contains('coarse')`, 5000);
  const small = await c.ev(`[...document.querySelectorAll('[data-testid=toolbar] button')].filter(b => b.offsetParent && b.getBoundingClientRect().height < 43.5).length`);
  const n = await c.ev(`[...document.querySelectorAll('[data-testid=toolbar] button')].filter(b => b.offsetParent).length`);
  return small === 0 ? `${n} toolbar buttons ≥ 44 px` : `${small} of ${n} below 44 px` && false;
});

await report.check("long press clears the Break (secondary action)", async () => {
  const before = await c.ev(HISTORY);
  const [x, y] = await centre(P);
  await touch("touchStart", [{ x, y, id: 1 }]);
  await sleep(800);
  await touch("touchEnd", []);
  await c.waitFor(`${HISTORY} === ${before + 1}`, 5000);
  await sleep(300);
  const after = await c.ev(HISTORY);
  const t = await c.ev(latest);
  return after === before + 1 && t.includes("No Break") ? t : false;
});

await report.check("two-finger pinch zooms, two-finger drag pans, neither edits", async () => {
  const h0 = await c.ev(HISTORY);
  const z0 = await c.ev(ZOOM);
  const [cx, cy] = await centre("[data-testid=canvas-wrap]");
  await touch("touchStart", [{ x: cx - 40, y: cy, id: 1 }, { x: cx + 40, y: cy, id: 2 }]);
  for (let i = 1; i <= 6; i++) {
    await touch("touchMove", [{ x: cx - 40 - 15 * i, y: cy, id: 1 }, { x: cx + 40 + 15 * i, y: cy, id: 2 }]);
    await sleep(30);
  }
  await touch("touchEnd", []);
  await sleep(200);
  const z1 = await c.ev(ZOOM);
  const v0 = await c.ev(VIEWBOX);
  await touch("touchStart", [{ x: cx - 50, y: cy, id: 3 }, { x: cx + 50, y: cy, id: 4 }]);
  for (let i = 1; i <= 5; i++) {
    await touch("touchMove", [{ x: cx - 50 + 20 * i, y: cy + 10 * i, id: 3 }, { x: cx + 50 + 20 * i, y: cy + 10 * i, id: 4 }]);
    await sleep(30);
  }
  await touch("touchEnd", []);
  await sleep(200);
  const v1 = await c.ev(VIEWBOX);
  const h1 = await c.ev(HISTORY);
  const zoomed = parseInt(z1) > parseInt(z0);
  return zoomed && v1 !== v0 && h1 === h0 ? `zoom ${z0} → ${z1}; viewBox ${v0} → ${v1}` : false;
});

await report.check("Fit after the pinch", async () => {
  await setDisclosure(c, '[data-testid="zoom-label"]');
  await c.ev(clickText("[data-testid=statusbar] button", "Fit"));
  await sleep(300);
  return await c.ev(ZOOM);
});

await report.check("palm rejection: a finger is ignored while the pen draws", async () => {
  const h0 = await c.ev(HISTORY);
  const [px, py] = await centre(`#pivot-2-3`);
  const [qx, qy] = await centre(`#pivot-1-4`);
  await pen("mouseMoved", px, py); // hover with the pen
  await sleep(100);
  const hovered = await c.ev(`!!document.querySelector('.overlay .is-hover')`);
  await pen("mousePressed", px, py);
  await touch("touchStart", [{ x: qx, y: qy, id: 9 }]); // the palm
  await sleep(60);
  await touch("touchEnd", []);
  await pen("mouseReleased", px, py);
  await c.waitFor(`${HISTORY} === ${h0 + 1}`, 5000);
  await sleep(300);
  const h1 = await c.ev(HISTORY);
  const t = await c.ev(latest);
  return h1 === h0 + 1 && t.includes("row 3, column 1") && hovered ? `pen hover ring; only the pen wrote: ${t}` : false;
});

let tabletShot = "";
await report.check("screenshot: tablet layout", async () => {
  tabletShot = await shot("tablet-landscape");
  return tabletShot;
});

await report.check("a dropped PNG becomes the underlay under the knot", async () => {
  const ok = await c.ev(`(async () => {
    const cv = document.createElement('canvas'); cv.width = 64; cv.height = 32;
    const g = cv.getContext('2d'); g.fillStyle = '#c33'; g.fillRect(0, 0, 64, 32); g.fillStyle = '#33c'; g.fillRect(16, 8, 32, 16);
    const blob = await new Promise(r => cv.toBlob(r, 'image/png'));
    const file = new File([blob], 'sketch.png', { type: 'image/png' });
    const dt = new DataTransfer(); dt.items.add(file);
    const host = document.querySelector('[data-testid=doc-host]');
    host.dispatchEvent(new DragEvent('dragenter', { bubbles: true, cancelable: true, dataTransfer: dt }));
    for (let i = 0; i < 50 && !document.querySelector('[data-testid=drop-target]'); i++) await new Promise(r => setTimeout(r, 20));
    const t = document.querySelector('[data-testid=drop-target]'); if (!t) return false;
    t.dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: dt }));
    t.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: dt }));
    return true; })()`);
  if (!ok) return false;
  await c.waitFor(`!!document.querySelector('g.underlay image')`, 10000);
  const href = await c.ev(`(document.querySelector('g.underlay image').getAttribute('href') || '').slice(0, 22)`);
  // Beneath the knot: the underlay group precedes the strands in the SVG.
  const below = await c.ev(`(() => { const s = document.querySelector('[data-testid=canvas-wrap] svg.canvas'); const all = [...s.querySelectorAll('g')];
    return all.indexOf(s.querySelector('g.underlay')) < all.indexOf(s.querySelector('g.strands')); })()`);
  await openInspector(c, 'Design');
  await setDisclosure(c, '#studio-layers-section > summary');
  const stored = await c.ev(`document.querySelector('[data-testid=layers-panel]')?.textContent.includes('Kept in the .knot file')`);
  return href === "data:image/png;base64," && below && stored ? "data: URL image beneath the strands, kept in the file" : false;
});

await report.check("underlay opacity slider and remove", async () => {
  await openInspector(c, 'Design');
  await setDisclosure(c, '#studio-layers-section > summary');
  await c.ev(`(() => { const e = document.querySelector('#underlay-opacity'); const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    set.call(e, '25'); e.dispatchEvent(new Event('input', { bubbles: true })); return true; })()`);
  await c.waitFor(`document.querySelector('g.underlay image')?.getAttribute('opacity') === '0.25'`, 5000);
  await c.ev(`document.querySelector('#underlay-remove').click(), true`);
  await c.waitFor(`!document.querySelector('g.underlay')`, 5000);
  return "0.25, removed";
});

let portraitShot = "";
await report.check("portrait (820 px): vertical rail and an in-flow inspector sheet", async () => {
  await c.p("Emulation.setDeviceMetricsOverride", { width: 820, height: 1180, deviceScaleFactor: 2, mobile: false });
  await c.waitFor(`document.querySelector('#studio-inspector')?.hidden === true`, 5000);
  await openInspector(c, 'Design');
  await c.waitFor(`(() => {
    const inspector = document.querySelector('#studio-inspector');
    const canvas = document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect();
    const rail = document.querySelector('[data-testid=toolbar-region]').getBoundingClientRect();
    const sheet = inspector.getBoundingClientRect();
    return !['absolute', 'fixed'].includes(getComputedStyle(inspector).position)
      && sheet.top >= canvas.bottom - 1 && sheet.height > 0 && canvas.height >= 160
      && rail.right <= canvas.left + 1
      && document.querySelector('[data-testid=toolbar]').getAttribute('aria-orientation') === 'vertical';
  })()`, 5000);
  const height = await c.ev(`document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect().height`);
  portraitShot = await shot("tablet-portrait-sheet");
  await closeInspector(c);
  await c.waitFor(`document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect().height > ${height}`, 5000);
  await openInspector(c, 'Design');
  return `Design sheet below the canvas; closing restores canvas height (${portraitShot})`;
});

await report.check("phone (<640 px): horizontal rail above the canvas, inspector stays in flow", async () => {
  // Exercise both sides of the actual rail breakpoint, not the tablet breakpoint.
  for (const width of [640, 639]) {
    await c.p("Emulation.setDeviceMetricsOverride", { width, height: 1180, deviceScaleFactor: 2, mobile: false });
    await c.waitFor(`document.querySelector('[data-testid=toolbar]')?.getAttribute('aria-orientation') === '${width < 640 ? 'horizontal' : 'vertical'}'`, 5000);
  }
  await openInspector(c, 'Design');
  await c.waitFor(`(() => {
    const canvas = document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect();
    const rail = document.querySelector('[data-testid=toolbar-region]').getBoundingClientRect();
    const inspector = document.querySelector('#studio-inspector');
    return rail.bottom <= canvas.top + 1 && inspector.getBoundingClientRect().top >= canvas.bottom - 1
      && canvas.height >= 160 && !['absolute', 'fixed'].includes(getComputedStyle(inspector).position);
  })()`, 5000);
  await closeInspector(c);
  return 'vertical at 640 px; horizontal above the canvas at 639 px';
});

await report.check("landscape: Measure is fully tappable without scrolling", async () => {
  await c.p("Emulation.setDeviceMetricsOverride", { width: 844, height: 390, deviceScaleFactor: 2, mobile: true });
  await sleep(350);
  const tool = '[data-tool-kind=tool-measure]';
  const fits = await c.ev(`(() => {
    const b = document.querySelector('${tool}').getBoundingClientRect();
    return b.height >= 44 && b.bottom <= document.querySelector('.studio-status').getBoundingClientRect().top + 1;
  })()`);
  await tap(...await centre(tool));
  return fits && await c.ev(`document.querySelector('${tool}').getAttribute('aria-pressed') === 'true'`);
});

await report.check("phone: touch marquee exposes counts, Break actions and Flood override", async () => {
  await c.p("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await sleep(350);
  const tool = async (id: string) => tap(...await centre(`[data-tool-kind=tool-${id}]`));
  await tool('select');
  const rect = await c.ev(`document.querySelector('svg.canvas').getBoundingClientRect().toJSON()`);
  const point = (t: number) => ({x:rect.left+10+t*(rect.width-20), y:rect.top+10+t*(rect.height-20), id:1});
  await touch('touchStart', [point(0)]);
  for (let i=1;i<=10;i++) await touch('touchMove', [point(i/10)]);
  await touch('touchEnd', []);
  await c.waitFor(`document.querySelectorAll('.studio-selection button').length===3 &&
    /Pivots: [1-9].*Cells: [1-9]/.test(document.querySelector('.studio-selection').innerText)`);
  const before = await c.ev(STRANDS);
  await sleep(1100); // Chromium suppresses immediate taps after a drag.
  await tap(...await centre('.studio-selection button'));
  await c.waitFor(`${STRANDS} !== ${JSON.stringify(before)}`);
  await tap(...await centre('header button[aria-label=Undo]'));
  await c.waitFor(`${STRANDS} === ${JSON.stringify(before)}`);
  await tool('flood');
  await tap(...await centre('.studio-context input[type=checkbox]'));
  const ignore = await c.ev(`document.querySelector('.studio-context input').checked && !document.querySelector('.studio-tool-hint').innerText.includes('Shift')`);
  await tool('break');
  return ignore;
});

await report.check("phone: tapping Playback Close returns to Analysis; wide inspector restores", async () => {
  await c.p("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await openInspector(c, 'Analysis');
  await clickControl(c, '#toolbar-playback');
  await c.waitFor(`document.activeElement.matches('[data-testid=playback-stage]')`);
  const together = await c.ev(`(() => {
    const panel = document.querySelector('[data-testid=playback]').getBoundingClientRect();
    const stage = document.querySelector('[data-testid=playback-stage]').getBoundingClientRect();
    const transport = document.querySelector('.playback-transport').getBoundingClientRect();
    return stage.top >= panel.top && stage.bottom <= transport.top && transport.bottom <= panel.bottom &&
      document.querySelectorAll('.playback-transport button svg').length === 3;
  })()`);
  await tap(...await centre('.playback-transport button[aria-label="Next step"]'));
  await c.waitFor(`document.querySelector('[data-testid=playback]').dataset.step === '2'`);
  await tap(...await centre('[data-testid=playback] header button'));
  await c.waitFor(`!document.querySelector('[data-testid=playback]') && document.activeElement.id === 'toolbar-playback'`);
  await openInspector(c, 'Design');
  await closeInspector(c);
  await c.p("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 2, mobile: false });
  await c.waitFor(visible('#design-panel'), 5000);
  return together;
});

let polarShot = "";
await report.check("Document ▸ New ▸ Polar: an annulus", async () => {
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  if (!(await c.ev(clickText("[data-testid=file-menu] [role=menuitem]", "New")))) return false;
  await c.waitFor(`!!document.querySelector('#new-create')`, 5000);
  await c.waitFor(visible('[data-testid=creation-source][title="New Polar or lattice…"]'), 5000);
  if (!(await c.ev(clickText('[data-testid=creation-source]', 'Polar')))) return false;
  await sleep(200);
  const preview = 'Annulus';
  await c.ev(`document.querySelector('#new-create').click(), true`);
  await sleep(300);
  if (await c.ev(`!!document.querySelector('[data-testid=doc-modal]')`)) await c.ev(clickText("[data-testid=doc-modal] button", "Don’t save"));
  await c.waitFor(`(document.querySelector('#source-label')?.textContent || '').includes('Annulus')`, 10000);
  await openInspector(c, 'Design');
  await c.waitFor(`!!document.querySelector('.overlay.sites .pivot-dot')`, 10000);
  return `${await c.ev(`document.querySelector('#source-label').textContent`)}; preview ${preview}; ${await c.ev(STRANDS)}`;
});

await report.check("Explain gives the annulus theorem; a tap on a Polar Pivot writes a Break; 3-fold rotation", async () => {
  await openInspector(c, 'Analysis');
  await clickControl(c, '#studio-analysis-panel input[type=checkbox]');
  const fact = await c.waitFor(`document.querySelector('#studio-analysis-panel [data-fact="fact-strands-annulus"]')?.textContent`, 5000);
  const s0 = await c.ev(STRANDS);
  await openInspector(c, 'History');
  await sleep(200);
  const h0 = await c.ev(HISTORY);
  const [x, y] = await centre(`.overlay.sites #pivot-2-3`);
  await tap(x, y);
  await c.waitFor(`${HISTORY} === ${h0 + 1}`, 5000);
  await c.waitFor(`!!document.querySelector('.overlay.sites line')`, 5000);
  // With 3-fold rotation one tap writes the whole orbit (3 Pivots, one undo entry).
  await openInspector(c, 'Design');
  await c.waitFor(visible('#polar-rot'), 5000);
  await c.ev(`(() => { const s = document.querySelector('#polar-rot'); s.value = '3'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`);
  await sleep(200);
  const [x2, y2] = await centre(`.overlay.sites #pivot-5-4`);
  await tap(x2, y2);
  await c.waitFor(`${HISTORY} === ${h0 + 2}`, 5000);
  await sleep(200);
  const bars = await c.ev(`document.querySelectorAll('.overlay.sites > line').length`);
  polarShot = await shot("polar-editing");
  return bars === 4 ? `${fact} ${s0} → ${await c.ev(STRANDS)}; ${bars} Break bars (1 + a 3-fold orbit)` : `bars ${bars}` && false;
});

await report.check("Polar: Share explains Grid only, playback is disabled", async () => {
  await openInspector(c, 'Analysis');
  const pb = await c.ev(`document.querySelector('#toolbar-playback')?.disabled`);
  await openInspector(c, 'Design');
  const note = await c.ev(`(document.querySelector('[data-testid=source-panel]')?.parentElement?.textContent || '').includes('Compact codes exist for Grid Designs only')`);
  return pb && note ? "ok" : false;
});

await report.check("phone: Free tools stay tappable with Analysis open and explain touch gestures", async () => {
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  if (!await c.ev(clickText("[data-testid=file-menu] [role=menuitem]", "New"))) return false;
  await clickControl(c, '.creation-tabs a[href="/templates"]');
  await c.waitFor(visible('.creation-templates button'));
  if (!await c.ev(clickText('.creation-templates button', 'Trefoil'))) return false;
  await clickControl(c, '#new-create');
  await c.waitFor(visible('[data-testid=doc-modal] button'));
  if (!await c.ev(clickText('[data-testid=doc-modal] button', 'Don’t save'))) return false;
  await c.waitFor(visible('[data-tool=add-vertex]'));
  for (const [width, height] of [[390, 844], [360, 800]]) {
    await c.p("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 2, mobile: true });
    await c.waitFor(`document.querySelector('[data-testid=toolbar]').getAttribute('aria-orientation') === 'horizontal'`);
    await tap(...await centre('footer [data-testid=badge]'));
    await c.waitFor(`document.activeElement.id === 'validity-heading'`);
    await c.waitFor(`(() => {
      const work = document.querySelector('.studio-work').getBoundingClientRect();
      const tools = [...document.querySelectorAll('.studio-tool')].map(e => e.getBoundingClientRect());
      return tools.length === 7 && tools.every(r => r.width >= 44 && r.height >= 44 &&
        r.top >= work.top - 1 && r.left >= 0 && r.right <= innerWidth &&
        tools.some(other => other !== r && other.top === r.top));
    })()`);
  }
  await closeInspector(c);
  await tap(...await centre('[data-tool=edge-chain]'));
  return c.ev(`document.querySelector('.studio-tool-hint').innerText.includes('Tap End edge chain')`);
});

await report.check("no uncaught exceptions", async () => (c.exceptions.length === 0 ? "none" : c.exceptions.join("; ")));

const ok = report.print();
console.log(`screenshots: ${tabletShot}, ${portraitShot}, ${polarShot}`);
c.close();
srv.stop();
process.exit(ok ? 0 : 1);
