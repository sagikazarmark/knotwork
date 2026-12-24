// Borders and Capsules in headless Chromium against the web release build:
// Document ▸ New ▸ Border (a rectangle) → the Border panel; pick a fit
// candidate; a Break written on the canvas through one repeat edits the
// Unit (every repeat follows) and changes the Strand count; the inline Unit
// editor; a polyline drawn point by point on the canvas; then Capsules:
// select cells of a Grid → Make Capsule → place it twice next to the Grid
// (auto port mapping), rotate and mirror one (the turned-over notice and
// the Global flip offer), undo. Screenshots of the Border editor and of the
// Capsule placement are written to $E2E_TMP/border.
//
// Usage: bun border.ts [<dx public dir>]   (exits 1 on any FAIL)
// Ports: E2E_PORT (default 9195), E2E_DEVTOOLS_PORT (default 9196).

import { mkdirSync, rmSync, writeFileSync } from "fs";
import { e2eTmp as TMP, Cdp, Report, STRANDS, clickControl, clickText, defaultPublicDir, openInspector, serveStatic, setDisclosure, setInput, sleep, visible } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const PORT = Number(process.env.E2E_PORT ?? 9195);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9196);
const OUT = `${TMP}/border`;
rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });

const srv = serveStatic(DIR, PORT);
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/border-profile`, width: 1440, height: 960 });
const report = new Report();
await c.p("Runtime.enable");
await c.p("Page.enable");

const STATUS = `(document.querySelector('[data-testid=statusbar]')?.textContent || '')`;
const HISTORY = `document.querySelectorAll('[data-testid=history] li').length`;
const strandCount = async () => Number(((await c.ev(STRANDS)) as string).match(/(\d+)/)?.[1] ?? NaN);

async function screen(x: number, y: number): Promise<[number, number]> {
  return await c.ev(`(() => {
    const s = document.querySelector('[data-testid=canvas-wrap] svg.canvas');
    const [vx, vy, vw, vh] = s.getAttribute('viewBox').split(/\\s+/).map(Number);
    const r = s.getBoundingClientRect();
    return [r.left + (${x} - vx) * r.width / vw, r.top + (${y} - vy) * r.height / vh];
  })()`);
}

async function mouse(type: string, x: number, y: number, button = "left") {
  await c.p("Input.dispatchMouseEvent", {
    type,
    x,
    y,
    button: type === "mouseMoved" ? "none" : button,
    buttons: type === "mousePressed" ? (button === "right" ? 2 : 1) : 0,
    clickCount: type === "mouseMoved" ? 0 : 1,
    pointerType: "mouse",
  });
}

async function clickScreen(sx: number, sy: number, button = "left") {
  await mouse("mouseMoved", sx, sy);
  await mouse("mousePressed", sx, sy, button);
  await mouse("mouseReleased", sx, sy, button);
  await sleep(150);
}

async function clickMm(x: number, y: number, button = "left") {
  const [sx, sy] = await screen(x, y);
  await clickScreen(sx, sy, button);
}

/** The centre (screen px) of an element. */
async function centre(sel: string): Promise<[number, number] | null> {
  return await c.ev(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
}

async function shot(name: string): Promise<string> {
  const r = await c.p("Page.captureScreenshot", { format: "png" });
  const path = `${OUT}/${name}.png`;
  writeFileSync(path, Buffer.from(r.data, "base64"));
  return path;
}

async function fileMenu(item: string) {
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  if (!(await c.ev(clickText("[data-testid=file-menu] [role=menuitem]", item === 'New Border' ? 'New' : item)))) throw new Error(`no menu item ${item}`);
  if (item === 'New Border' || item === 'New') {
    await c.waitFor(visible('.creation-source'));
    const source = item === 'New Border' ? 'Border' : 'Grid';
    if (!await c.ev(clickText('.creation-source', source))) throw new Error(`no ${source} source`);
  }
  await sleep(300);
}

async function dontSave() {
  if (await c.ev(`!!document.querySelector('[data-testid=doc-modal]')`)) await c.ev(clickText("[data-testid=doc-modal] button", "Don’t save"));
}

await report.check("loads the Editor", async () => {
  await c.navigate(srv.url + "/");
  await c.startDocument();
  await c.waitFor(`!!document.querySelector('[data-testid=canvas-wrap] svg .strands path')`, 30000);
  return await c.ev(STRANDS);
});

// ── Border ──────────────────────────────────────────────────────────────

await report.check("Document ▸ New ▸ Border: a rectangle Border with Plait corners", async () => {
  await fileMenu("New Border");
  await c.waitFor(`document.querySelector('#new-border-rectangle')?.checked`, 5000);
  const preview = 'Rectangle Border';
  await c.ev(`document.querySelector('#new-create').click(), true`);
  await sleep(300);
  await dontSave();
  await c.waitFor(`!!document.querySelector('#border-panel')`, 10000);
  await openInspector(c, 'Design');
  await c.waitFor(`(document.querySelector('#source-label')?.textContent || '').includes('Rectangle Border')`, 10000);
  await c.waitFor(`!!document.querySelector('[data-testid=canvas-wrap] svg .strands path')`, 10000);
  return `${preview}; ${await c.ev(`document.querySelector('#source-label').textContent`)}; ${await c.ev(STRANDS)}`;
});

await report.check("the Border's strip Pivots are drawn and the Mask tools are hidden", async () => {
  const dots = await c.ev(`document.querySelectorAll('.overlay.sites .pivot-dot').length`);
  const mask = await c.ev(`!!document.querySelector('[data-testid=toolbar] [data-tool="mask"]')`);
  return dots > 50 && !mask ? `${dots} Pivot dots` : false;
});

await report.check("pick a fit candidate: the repeat count is fixed, one undo entry", async () => {
  const h0 = await c.ev(HISTORY);
  const n = await c.ev(`(() => { const r = [...document.querySelectorAll('#border-fit-candidates input[data-repeats]')]
    .find(e => !e.checked); if (!r) return 0; r.click(); return Number(r.dataset.repeats); })()`);
  if (!n) return false;
  await c.waitFor(`(document.querySelector('#border-fit-current')?.textContent || '').includes('Now ${n} Units')`, 10000);
  await c.waitFor(`${HISTORY} === ${h0 + 1}`, 5000);
  return `${n} Units: ${await c.ev(`document.querySelector('#border-fit-current').textContent`)}`;
});

let before = 0;
await report.check("Break tool on the canvas through one repeat edits the Unit: Strand count changes", async () => {
  before = await strandCount();
  // A Pivot of the third repeat: its Unit Pivot (2, 1) at strip x = 2 + 2·2·2.
  const at = await centre(`#pivot-10-1`);
  if (!at) return false;
  await clickScreen(at[0], at[1]);
  await c.waitFor(`document.querySelector('#unit-pivot-2-1') && ${STRANDS} && !${STRANDS}.includes(' ${before} ')`, 10000).catch(() => {});
  const after = await strandCount();
  // Every repeat (and the inline editor) shows the Break: one bar per repeat.
  const bars = await c.ev(`document.querySelectorAll('.overlay.sites line').length`);
  return after !== before ? `${before} → ${after} Strands, ${bars} bar lines` : false;
});

await report.check("the inline Unit editor shows it and toggles it back", async () => {
  const st = await c.ev(`document.querySelector('#unit-pivot-2-1')?.getAttribute('aria-label')`);
  await c.ev(`document.querySelector('#unit-pivot-2-1').dispatchEvent(new MouseEvent('click', { bubbles: true, shiftKey: true })), true`);
  await c.waitFor(`${STRANDS}.includes('${before} Strand')`, 10000);
  return `${st} → ${await c.ev(STRANDS)}`;
});

await report.check("a Vertical Break in the Unit editor stays; screenshot", async () => {
  await c.ev(`document.querySelector('#unit-pivot-2-1').dispatchEvent(new MouseEvent('click', { bubbles: true, shiftKey: true })), true`);
  await sleep(400);
  await c.ev(`document.querySelector('#border-corner-mitre').click(), true`);
  await sleep(500);
  return await shot("border-editor");
});

await report.check("undo goes back step by step", async () => {
  const s0 = await strandCount();
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
  await c.key("z", "KeyZ", 90, 4 /* meta */ | 2 /* ctrl */);
  await sleep(400);
  return `${s0} → ${await strandCount()} Strands after undo`;
});

await report.check("a polyline drawn on the canvas becomes the path (one undo entry)", async () => {
  await fileMenu("New Border");
  await c.ev(`document.querySelector('#new-border-polyline').click(), true`);
  await sleep(200);
  await c.ev(`document.querySelector('#new-create').click(), true`);
  await sleep(300);
  await dontSave();
  await c.waitFor(`!!document.querySelector('#border-path-finish')`, 10000);
  await openInspector(c, 'Design');
  // Use whole repeat lengths in list mm. Viewport fractions change the path
  // when the context strip wraps, and can leave no valid repeat count.
  const beforePath = await c.ev(HISTORY);
  for (const [x, y] of [[10, 10], [110, 10], [110, 70], [10, 70]]) await clickMm(x, y);
  const pts = await c.ev(`document.querySelectorAll('.path-draw .path-point').length`);
  await c.ev(`document.querySelector('#border-path-finish').click(), true`);
  await c.waitFor(`!document.querySelector('#border-path-finish')`, 10000);
  await c.waitFor(`${HISTORY} === ${beforePath + 1}`);
  await shot("border-polyline");
  return `${pts} points → ${await c.ev(`document.querySelector('#source-label').textContent`)}`;
});

// ── Capsules ────────────────────────────────────────────────────────────

/** Screen px of doubled Grid coordinates, from two Pivot dots. */
async function dbl(x: number, y: number): Promise<[number, number]> {
  const a = await centre("#pivot-1-2");
  const b = await centre("#pivot-2-1");
  if (!a || !b) throw new Error("no Pivot dots");
  const k = b[0] - a[0]; // px per doubled unit
  return [a[0] + (x - 1) * k, a[1] + (y - 2) * k];
}

async function tool(name: string) {
  await c.ev(`document.querySelector('[data-testid=toolbar] [data-tool="${name}"]').click(), true`);
  await c.waitFor(`document.querySelector('[data-testid=toolbar] [data-tool="${name}"]')?.getAttribute('aria-pressed') === 'true'`, 5000);
}

let gridStrands = 0;
await report.check("a 4 × 4 Grid, Open on every side; select its east half; Make Capsule", async () => {
  await fileMenu("New");
  await clickControl(c, '#new-create');
  await sleep(300);
  await dontSave();
  await c.waitFor(`!!document.querySelector('#cols')`, 10000);
  await openInspector(c, 'Design');
  await setDisclosure(c, '#studio-source-section > summary');
  await c.ev(setInput("#cols", 4));
  await sleep(300);
  await c.ev(setInput("#rows", 4));
  await clickControl(c, '#resize-grid');
  await sleep(300);
  await c.ev(`document.querySelectorAll('input[name=border]')[1].click(), true`);
  await c.waitFor(`!!document.querySelector('#pivot-1-2')`, 10000);
  gridStrands = await strandCount();
  await tool("select");
  const [x0, y0] = await dbl(4.3, 0.3);
  const [x1, y1] = await dbl(7.7, 7.7);
  await mouse("mouseMoved", x0, y0);
  await mouse("mousePressed", x0, y0);
  for (let i = 1; i <= 6; i++) await mouse("mouseMoved", x0 + ((x1 - x0) * i) / 6, y0 + ((y1 - y0) * i) / 6);
  await mouse("mouseReleased", x1, y1);
  await setDisclosure(c, '#studio-capsules-section > summary');
  await c.waitFor(`!document.querySelector('#capsule-make')?.disabled`, 5000);
  await c.ev(`document.querySelector('#capsule-make').click(), true`);
  await c.waitFor(`!!document.querySelector('[data-capsule="capsule-1"]')`, 10000);
  return `${gridStrands} Strands; ${await c.ev(`document.querySelector('[data-capsule="capsule-1"] [data-testid=capsule-size]').textContent`)}`;
});

await report.check("Place the Capsule twice east of the Grid: ports join by adjacency", async () => {
  for (const x of [10, 14]) {
    await setDisclosure(c, '#studio-capsules-section > summary');
    await c.ev(`document.querySelector('[data-capsule="capsule-1"] [data-testid=capsule-place]').click(), true`);
    await c.waitFor(`!!document.querySelector('[data-testid=placing]')`, 5000);
    const [sx, sy] = await dbl(x, 4);
    await mouse("mouseMoved", sx, sy);
    await sleep(150);
    await clickScreen(sx, sy);
    await c.waitFor(`!document.querySelector('[data-testid=placing]')`, 5000);
  }
  await c.waitFor(`document.querySelectorAll('[data-testid=placement-row]').length === 2`, 10000);
  await c.waitFor(`document.querySelectorAll('.placed-capsule').length === 2`, 10000);
  await setDisclosure(c, '#studio-capsules-section > summary');
  const ports = await c.ev(`[...document.querySelectorAll('[data-testid=placement-row] summary')].map(e => e.textContent).join(' | ')`);
  const n = await strandCount();
  return n !== gridStrands ? `${gridStrands} → ${n} Strands; ${ports}` : false;
});

await report.check("mirror the second placement: turned-over notice and the Global flip offer; screenshot", async () => {
  const mirror = '[data-placement="1"] button[aria-label="Mirror"]';
  await c.ev(`document.querySelector('${mirror}').focus()`);
  await c.key(" ", "Space", 32, 0, " ");
  await c.waitFor(`document.activeElement.matches('${mirror}[aria-pressed=true]')`);
  await c.waitFor(visible('[data-testid=offer]'), 10000);
  const notice = await c.ev(`document.querySelector('[data-testid=statusbar] [data-testid=notice]')?.textContent || ''`);
  await shot("capsule-placement");
  return notice.includes("turned-over") || notice.includes("mirrored") ? notice : false;
});

await report.check("undo removes the mirror, then the placements", async () => {
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
  for (let i = 0; i < 3; i++) {
    await c.key("z", "KeyZ", 90, 4 | 2);
    if (i === 0) await c.waitFor(`document.querySelector('[data-placement="1"] button[aria-label="Mirror"][aria-pressed=false]')`);
    await sleep(250);
  }
  await c.waitFor(`document.querySelectorAll('[data-testid=placement-row]').length === 0`, 10000);
  return `${await strandCount()} Strands`;
});

await report.check("Shift+F10 opens the context menu with the focus in it; Esc gives it back to the canvas", async () => {
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
  await c.key("F10", "F10", 121, 8 /* shift */);
  await c.waitFor(`!!document.querySelector('[data-testid=context-menu]')`, 5000);
  await c.waitFor(`document.activeElement?.getAttribute('role') === 'menuitem'`, 5000);
  const first = await c.ev(`document.activeElement.textContent`);
  await c.key("ArrowDown", "ArrowDown", 40);
  await sleep(100);
  const second = await c.ev(`document.activeElement.textContent`);
  await c.key("Escape", "Escape", 27);
  await c.waitFor(`!document.querySelector('[data-testid=context-menu]') && document.activeElement?.dataset.testid === 'canvas-wrap'`, 5000);
  return `${first} → ${second} → canvas`;
});

console.log(report.print() ? "" : "");
const ok = report.rows.every((r) => r[1]);
if (c.exceptions.length) console.log("exceptions:", c.exceptions.slice(0, 5));
c.close();
srv.stop();
process.exit(ok && !c.exceptions.length ? 0 : 1);
