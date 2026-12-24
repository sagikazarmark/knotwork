// The Free-graph tracer and the editor surfaces in headless Chromium,
// against the web release build: Document ▸ New ▸ Free graph → Add vertex ×3 →
// Edge chain round them, Esc → the status bar reads 1 Strand, 3 Crossings,
// Alternating and Explain names the trefoil → Export SVG (a download that
// contains the Strand). Then the sandbox (Flip a Crossing → Non-alternating
// → Validity fix → Alternating), undo, and the construction playback on a
// Grid. Screenshots of the Free-graph editor and of the player are written
// next to the downloads.
//
// Usage: bun free_graph.ts [<dx public dir>]   (exits 1 on any FAIL)
// Ports: E2E_PORT (default 9671), E2E_DEVTOOLS_PORT (default 9372).

import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "fs";
import { e2eTmp as TMP, Cdp, Report, STRANDS, clickText, defaultPublicDir, openInspector, serveStatic, setDisclosure, sleep, visible } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const PORT = Number(process.env.E2E_PORT ?? 9671);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9372);
const DL = `${TMP}/free-graph-downloads`;
rmSync(DL, { recursive: true, force: true });
mkdirSync(DL, { recursive: true });

const srv = serveStatic(DIR, PORT);
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/free-graph-profile`, width: 1440, height: 960 });
const report = new Report();
const downloads: string[] = [];
c.on("Browser.downloadProgress", (p) => {
  if (p.state === "completed") downloads.push(p.guid);
});
await c.p("Runtime.enable");
await c.p("Page.enable");
await c.send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: DL, eventsEnabled: true });
// Exports take the download path (no save picker in headless Chromium).
await c.p("Page.addScriptToEvaluateOnNewDocument", {
  source: `delete window.showSaveFilePicker; delete window.showOpenFilePicker; delete window.showDirectoryPicker;`,
});

const STATUS = `(document.querySelector('[data-testid=statusbar]')?.textContent || '')`;
const canvasReady = `!!document.querySelector('[data-testid=canvas-wrap] svg.canvas')`;

/** Screen px of a list-mm point, from the canvas's viewBox and client rect. */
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
    buttons: type === "mousePressed" ? 1 : 0,
    clickCount: type === "mouseMoved" ? 0 : 1,
    pointerType: "mouse",
  });
}

/** A click at a list-mm point of the canvas. */
async function clickMm(x: number, y: number) {
  const [sx, sy] = await screen(x, y);
  await mouse("mouseMoved", sx, sy);
  await mouse("mousePressed", sx, sy);
  await mouse("mouseReleased", sx, sy);
  await sleep(120);
}

async function shot(name: string): Promise<string> {
  const r = await c.p("Page.captureScreenshot", { format: "png" });
  const path = `${DL}/${name}.png`;
  writeFileSync(path, Buffer.from(r.data, "base64"));
  return path;
}

async function tool(name: string) {
  await c.ev(`document.querySelector('[data-testid=toolbar] [data-tool="${name}"]').click(), true`);
  await c.waitFor(`document.querySelector('[data-testid=toolbar] [data-tool="${name}"]')?.getAttribute('aria-pressed') === 'true'`, 5000);
}

// The tracer's triangle (list mm = scene mm: it lies inside the 200 × 140 mm artboard).
const A: [number, number] = [100, 35];
const B: [number, number] = [145, 110];
const C: [number, number] = [55, 110];

await report.check("loads the Editor", async () => {
  await c.navigate(srv.url + "/");
  await c.startDocument();
  await c.waitFor(`${canvasReady} && document.querySelector('[data-testid=canvas-wrap] svg .strands path')`, 30000);
  return await c.ev(STRANDS);
});

await report.check("Document ▸ New ▸ Free graph opens an empty Free graph with Add vertex", async () => {
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  if (!(await c.ev(clickText("[data-testid=file-menu] [role=menuitem]", "New")))) return false;
  await c.waitFor(visible('.creation-sources button'));
  if (!await c.ev(clickText('.creation-sources button', 'Free graph'))) throw new Error('Free graph Source control is not interactive');
  await c.waitFor(`[...document.querySelectorAll('.creation-sources button')].some(e => e.textContent.trim().startsWith('Free graph') && e.getAttribute('aria-pressed') === 'true')`);
  await c.ev(`document.querySelector('#new-create').click()`);
  await c.waitFor(visible('[data-testid=doc-modal] button'));
  if (!await c.ev(clickText("[data-testid=doc-modal] button", "Don’t save"))) throw new Error('Document replacement confirmation is not interactive');
  await c.waitFor(`document.querySelector('[data-tool="add-vertex"]')?.getAttribute('aria-pressed') === 'true'`, 10000);
  await openInspector(c, 'Design');
  await c.waitFor(`document.querySelector('#free-counts')?.textContent.includes('0 vertices, 0 edges')`, 10000);
  return (await c.ev(`document.querySelector('[data-testid=canvas-empty]')?.textContent || ''`)) || "empty canvas";
});

await report.check("Add vertex ×3: three vertices, three Strands (one round each)", async () => {
  for (const [x, y] of [A, B, C]) await clickMm(x, y);
  await c.waitFor(`document.querySelector('#free-counts')?.textContent.includes('3 vertices, 0 edges')`, 10000);
  return await c.waitFor(`${STRANDS}.includes('3 Strands') && ${STRANDS}`, 10000);
});

await report.check("Edge chain A→B→C→A, Esc: 1 Strand, 3 Crossings, Alternating", async () => {
  await tool("edge-chain");
  for (const [x, y] of [A, B, C, A]) await clickMm(x, y);
  await c.key("Escape", "Escape", 27);
  await c.waitFor(`document.querySelector('#free-counts')?.textContent.includes('3 vertices, 3 edges')`, 10000);
  const s = await c.waitFor(
    `${STATUS}.includes('1 Strand') && ${STATUS}.includes('3 Crossings') && document.querySelector('[data-testid=statusbar] [data-testid=badge]')?.textContent.includes('Alternating') && ${STATUS}`,
    10000,
  );
  return s.replace(/\s+/g, " ").slice(0, 120);
});

await report.check("Explain names the trefoil", async () => {
  await openInspector(c, 'Analysis');
  return await c.waitFor(
    `[...document.querySelectorAll('#studio-analysis-panel [data-fact]')].map(l => l.textContent).find(t => t.includes('trefoil'))`,
    10000,
  );
});

await report.check("Free Analysis shows Ribbon bounds and output links without a Grid measurement", async () => {
  await c.waitFor(`document.querySelector('#studio-analysis-panel .studio-dimensions dd')`);
  return c.ev(`(() => {
    const sizes = document.querySelector('#studio-analysis-panel .studio-dimensions');
    return sizes.querySelectorAll('dd').length === 1 && sizes.innerText.includes('mm') &&
      !!sizes.querySelector('a[href="/print"]') && !!sizes.querySelector('a[href="/export"]');
  })()`);
});

let editorShot = "";
await report.check("screenshot: Free-graph editor", async () => {
  await tool("edge-state");
  const [mx, my] = await screen((A[0] + B[0]) / 2, (A[1] + B[1]) / 2);
  await mouse("mouseMoved", mx, my);
  await sleep(200);
  editorShot = await shot("free-graph-editor");
  return editorShot;
});

await report.check("Export SVG: a download with the Strand", async () => {
  const before = downloads.length;
  await setDisclosure(c, 'summary[aria-controls="studio-export-menu"]');
  await c.ev(clickText("a", "Export"));
  await c.waitFor(`!!document.querySelector('[role=dialog] input[name=format]')`, 15000);
  await c.ev(`[...document.querySelectorAll('[role=dialog] label')].find(l => l.textContent.trim() === 'SVG')?.querySelector('input')?.click(), true`);
  await sleep(300);
  await c.ev(clickText("[role=dialog] button", "Export"));
  const t0 = Date.now();
  while (downloads.length === before && Date.now() - t0 < 30000) await sleep(100);
  const svg = readdirSync(DL).find((f) => f.endsWith(".svg"));
  if (!svg) return false;
  const text = readFileSync(`${DL}/${svg}`, "utf8");
  await c.ev(clickText("[role=dialog] button", "Cancel")).catch(() => {});
  await c.ev(`location.pathname === '/export' && history.back(), true`).catch(() => {});
  // The shell stays mounted under the dialog, so wait for the dialog to go, not for the canvas to come.
  await c.waitFor(`!document.querySelector('[role=dialog]') && ${canvasReady}`, 10000);
  return text.includes("<svg") && text.includes("strand-0") ? `${svg} (${text.length} bytes)` : false;
});

await report.check("Wheel momentum from a closed dialog does not pan the canvas (then a fresh wheel does)", async () => {
  const VB = `document.querySelector('[data-testid=canvas-wrap] svg.canvas').getAttribute('viewBox')`;
  const { x, y } = await c.ev(
    `(() => { const r = document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`,
  );
  const wheel = (deltaY: number) => c.p("Input.dispatchMouseEvent", { type: "mouseWheel", x, y, deltaX: 0, deltaY });
  const v0 = await c.ev(VB);
  await setDisclosure(c, 'summary[aria-controls="studio-export-menu"]');
  await c.ev(clickText("a", "Export"));
  await c.waitFor(`!!document.querySelector('[role=dialog] input[name=format]')`, 15000);
  // A gesture that begins on the dialog, which closes (Esc) while it runs…
  await wheel(40);
  await wheel(40);
  await c.key("Escape", "Escape", 27);
  await c.waitFor(`!document.querySelector('[role=dialog]')`, 5000, 10);
  // …so its tail hits the canvas: held.
  await wheel(40);
  await wheel(40);
  await sleep(150);
  const v1 = await c.ev(VB);
  // After the train gap a wheel on the canvas is a new gesture: it pans.
  await sleep(300);
  await wheel(40);
  await c.waitFor(`${VB} !== ${JSON.stringify(v1)}`, 3000);
  const v2 = await c.ev(VB);
  if (v1 !== v0) throw new Error(`the tail panned the canvas: ${v0} → ${v1}`);
  return v2 !== v1 ? `held at ${v0}; a fresh wheel panned to ${v2}` : false;
});

await report.check("Edge state: a click makes the edge Wall-along (2 Crossings); undo", async () => {
  await tool("edge-state");
  await clickMm((A[0] + B[0]) / 2, (A[1] + B[1]) / 2);
  const after = await c.waitFor(`${STATUS}.includes('2 Crossings') && ${STRANDS}`, 10000);
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
  await c.key("z", "KeyZ", 90, 2);
  await c.waitFor(`${STATUS}.includes('3 Crossings')`, 10000);
  return `${after} → undo → 3 Crossings`;
});

await report.check("Sandbox: Flip a Crossing → Non-alternating; Validity fix → Alternating", async () => {
  await setDisclosure(c, 'summary[aria-controls="studio-tools-menu"]');
  await c.ev(`document.querySelector('#toolbar-sandbox').click(), true`);
  await setDisclosure(c, 'summary[aria-controls="studio-tools-menu"]', false);
  await tool("flip");
  // The Crossing on the edge B–C sits at its midpoint.
  await clickMm((B[0] + C[0]) / 2, (B[1] + C[1]) / 2);
  await c.waitFor(`document.querySelector('[data-testid=statusbar] [data-testid=badge]')?.textContent.includes('Non-alternating')`, 10000);
  await openInspector(c, 'Analysis');
  const chip = await c.waitFor(`document.querySelector('#studio-analysis-panel [data-testid=chip][data-crossing]')?.textContent`, 10000);
  await c.ev(`document.querySelector('#studio-analysis-panel [data-testid=chip][data-crossing]').click(), true`);
  await c.waitFor(`!!document.querySelector('.sandbox-overlay .located')`, 5000);
  const why = await c.ev(`document.querySelector('#studio-analysis-panel [data-testid=why-not] summary')?.textContent`);
  await setDisclosure(c, '#studio-analysis-panel [data-testid=why-not] summary');
  await sleep(150);
  await shot("validity-panel");
  await c.ev(clickText("#studio-analysis-panel [data-testid=fix]", "Remove Flip"));
  await c.waitFor(`document.querySelector('[data-testid=statusbar] [data-testid=badge]')?.textContent.includes('Alternating') && !document.querySelector('[data-testid=statusbar] [data-testid=badge]').textContent.includes('Non')`, 10000);
  return `${chip}; "${why}"; fixed`;
});

await report.check("Construction playback on a Grid: 8 steps with their layers", async () => {
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  await c.ev(clickText("[data-testid=file-menu] [role=menuitem]", "New"));
  await c.waitFor(visible('.creation-sources button'));
  if (!await c.ev(clickText('.creation-sources button', 'Grid'))) throw new Error('Grid Source control is not interactive');
  await c.waitFor(`[...document.querySelectorAll('.creation-sources button')].some(e => e.textContent.trim().startsWith('Grid') && e.getAttribute('aria-pressed') === 'true')`);
  await c.ev(`document.querySelector('#new-create').click()`);
  await c.waitFor(visible('[data-testid=doc-modal] button'));
  if (!await c.ev(clickText("[data-testid=doc-modal] button", "Don’t save"))) throw new Error('Document replacement confirmation is not interactive');
  await c.waitFor(`!document.querySelector('[role=dialog]')`);
  await c.waitFor(`!!document.querySelector('[data-tool="break"]') && !document.querySelector('#free-counts')`, 10000);
  await openInspector(c, 'Analysis');
  await c.ev(`document.querySelector('#toolbar-playback').click(), true`);
  await c.waitFor(`document.querySelector('[data-testid=playback]')?.dataset.step === '1'`, 15000);
  const layers: string[] = [];
  for (let n = 1; n <= 8; n++) {
    await c.waitFor(`document.querySelector('[data-testid=playback]')?.dataset.step === '${n}'`, 5000);
    layers.push(
      `${n}:` + (await c.ev(`[...document.querySelectorAll('[data-testid=playback] svg g[data-layer]')].map(g => g.dataset.layer.split('/')[1]).join('+')`)),
    );
    if (n === 4) await shot("playback-step-4");
    if (n < 8) await c.ev(`document.querySelector('[data-testid=playback] button[aria-label="Next step"]').click(), true`);
  }
  const ok = layers[0] === "1:dots" && layers[3].includes("arches") && layers[7] === "8:under-gaps+breaks";
  return ok ? layers.join(" ") : false;
});

await report.check("Playback keyboard: ← goes back, Esc closes", async () => {
  await c.ev(`document.querySelector('[data-testid=playback-stage]').focus(), true`);
  await c.key("ArrowLeft", "ArrowLeft", 37);
  await c.waitFor(`document.querySelector('[data-testid=playback]')?.dataset.step === '7'`, 5000);
  const live = await c.waitFor(`(document.querySelector('#announcer-polite')?.textContent || '').includes('Step 7 of 8') && document.querySelector('#announcer-polite').textContent`, 5000);
  await c.key("Escape", "Escape", 27);
  await c.waitFor(`!document.querySelector('[data-testid=playback]')`, 5000);
  return String(live).slice(0, 120);
});

await report.check("no uncaught exceptions", async () => (c.exceptions.length === 0 ? "none" : c.exceptions.join("; ")));

const ok = report.print();
console.log(`screenshots: ${editorShot}, ${DL}/playback-step-4.png`);
c.close();
srv.stop();
process.exit(ok ? 0 : 1);
