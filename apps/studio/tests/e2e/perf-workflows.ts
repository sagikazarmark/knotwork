// target5 workflows. No npm dependencies; serves an existing release, including
// a preserved main baseline. See docs/perf-workflows.md before running browsers.
import { readFileSync, writeFileSync } from 'fs';
import { e2eTmp, Cdp, clickText, defaultPublicDir, openInspector, serveStatic, setDisclosure, sleep } from './lib.ts';
import { budgetsFrom, deadline, DEFAULT_BUDGETS, frameStats, freeDocument, gridDocument, parseArgs, plateau, sampleErrors, type WorkflowSample } from './perf-workflows-model.ts';
import { PROBE } from './perf-workflows-probe.ts';

const options = parseArgs(process.argv.slice(2));
const budgets = options.budgets ? budgetsFrom(JSON.parse(readFileSync(options.budgets, 'utf8'))) : DEFAULT_BUDGETS;
const dir = options.dir || defaultPublicDir();
const base = JSON.parse(readFileSync(new URL('../../../../packs/knotwork-default/templates/plait-6x6.knot', import.meta.url), 'utf8'));
const samples: WorkflowSample[] = [];
const errors: string[] = [];
const gates: { name: string; pass: boolean; actual: number; limit: number; source: string }[] = [];
const result: any = { schema: 1, date: new Date().toISOString(), label: options.label, dir, options, budgets, samples, errors, gates, memory: [], gestures: [], adoptions: [], history: [] };
const server = serveStatic(dir, Number(process.env.E2E_PORT ?? 9781));
let c: Cdp | undefined;
const Q = JSON.stringify;
const CANVAS = '[data-testid=canvas-wrap]';
const SVG = `${CANVAS} svg.canvas`;
const IDLE = `!!document.querySelector('${SVG} .strands path') && !document.querySelector('${CANVAS}.updating')`;
const VB = `document.querySelector('${SVG}')?.getAttribute('viewBox')`;
const GEOMETRY = `JSON.stringify([...document.querySelectorAll('${SVG} .strands path')].map(e=>[e.getAttribute('d'),e.getAttribute('stroke-width')]))`;
const VERTEX = `document.querySelector('${SVG} [data-vertex="0"] circle')?.getAttribute('cx')`;
let expectedSamples = 0;

function gate(name: string, actual: number, limit: number, source = 'explicit acceptance default (docs/perf-workflows.md)', minimum = false) {
  gates.push({ name, actual, limit, source, pass: Number.isFinite(actual) && (minimum ? actual >= limit : actual <= limit) });
}
async function check(expression: string, label: string) {
  if (!await c!.ev(expression)) throw new Error(label);
}
async function click(selector: string, text: string) {
  await check(clickText(selector, text), `missing visible control: ${selector} ${text}`);
}
// Unlike Cdp.waitFor, errors from a predicate are never swallowed as a retry.
async function wait(expression: string, ms = 60000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    const value = await c!.ev(expression);
    if (value) return value;
    await sleep(50);
  }
  throw new Error(`timeout waiting for ${expression.slice(0, 180)}`);
}
async function healthy() {
  const pageErrors = await c!.ev(`__workflows.errors`);
  if (pageErrors.length || c!.exceptions.length) throw new Error(`runtime errors: ${[...pageErrors, ...c!.exceptions].join('; ')}`);
  await check(`!document.querySelector('${CANVAS} [role=alert], [data-testid=persistence-error]')`, 'canvas or persistence error');
}
async function arm(name: string, ready: string, done: string, root = CANVAS, events?: string[]) {
  expectedSamples++;
  // Pass function literals via CDP rather than requiring page-side dynamic eval.
  await c!.ev(`__workflows.arm({...${Q({ name, root, events })},ready:()=>(${ready}),done:()=>(${done})})`);
}
async function collect(changed: boolean, kind?: 'adoption' | 'vertex' | 'dialog') {
  const s: WorkflowSample = { ...await c!.ev('__workflows.result'), changed };
  samples.push(s);
  if (options.json) writeFileSync(options.json, JSON.stringify({ ...result, valid: false, accepted: false, inProgress: true }, null, 2));
  const invalid = sampleErrors([s], 1);
  if (invalid.length) throw new Error(invalid.join('; '));
  await healthy();
  if (kind) {
    gate(`${s.name}: first ready`, s.firstReadyMs, budgets[`${kind}ReadyMs`]);
    gate(`${s.name}: complete (including quiet)`, s.completionMs, budgets[`${kind}CompleteMs`]);
  }
  gate(`${s.name}: longest task`, s.longestTaskMs, budgets.editTaskMs, 'Applied to all workflow interaction windows');
  console.log(`SAMPLE ${s.name}: first-ready ${s.firstReadyMs.toFixed(1)} ms, final-paint ${s.finalPaintMs.toFixed(1)} ms, complete ${s.completionMs.toFixed(1)} ms, longest-task ${s.longestTaskMs.toFixed(1)} ms`);
  return s;
}

let adoption = 0;
async function adopt(kind: 'free' | 'grid', side: number, measured = true) {
  const title = `workflow-${++adoption}-${kind}-${side}`;
  const doc = kind === 'free' ? freeDocument(base, side, title) : gridDocument(base, side, title);
  // Fixture construction and transfer are setup, before Open starts its clock.
  await c!.ev(`__workflows.pick = ${Q({ name: title + '.knot', text: JSON.stringify(doc) })}; true`);
  await setDisclosure(c!, '[data-testid=file-menu] > summary');
  const adopted = `document.querySelector('[data-testid=doc-title]')?.textContent.includes(${Q(title)})`;
  const ready = `${adopted} && !!document.querySelector('${SVG} .strands path') && (__workflows.active?.geometryMutations ?? 1) > 0`;
  const done = `${ready} && ${IDLE} && !document.querySelector('[data-testid=doc-modal]')`;
  if (measured) await arm(`adopt-${title}`, ready, done, `${CANVAS}, [data-testid=doc-title]`);
  await click('[data-testid=file-menu] [role=menuitem]', 'Open');
  // Dirty Document confirmation is automatic but remains in the measured interval.
  await wait(`${adopted} || !!document.querySelector('[data-testid=doc-modal]')`);
  if (await c!.ev(`!!document.querySelector('[data-testid=doc-modal]')`)) {
    // The modal mounts before its transition makes controls visible/enabled.
    // Poll the visible-control action rather than confusing mount with readiness.
    await wait(clickText('[data-testid=doc-modal] button', 'Don’t save'), 5000);
  }
  await wait(done);
  if (measured) await collect(await c!.ev(adopted), 'adoption');
  await openInspector(c!, 'Design');
  if (kind === 'free') {
    const counts = `${side * side} vertices, ${2 * side * (side - 1)} edges`;
    await wait(String.raw`document.querySelector('#free-counts')?.textContent.replace(/(\d)[,\u00a0\u202f](?=\d)/g,'$1').includes(${Q(counts)})`);
  } else {
    await setDisclosure(c!, '#studio-source-section > summary');
    await check(`document.querySelector('#cols')?.value === '${side}' && document.querySelector('#rows')?.value === '${side}'`, 'Grid adoption dimensions mismatch');
  }
  result.adoptions.push({ title, kind, side, verified: true, measured });
}

async function focusVertex() {
  // Inspector disclosure restores focus after its render. Let that setup finish
  // before directing real keyboard input to the canvas (outside timing windows).
  await sleep(150);
  await c!.ev(`document.querySelector('${CANVAS}').focus()`);
  await check(`document.activeElement === document.querySelector('${CANVAS}')`, 'canvas did not take keyboard focus');
  await c!.key('o', 'KeyO', 79);
  await wait(`document.querySelector('[data-tool="move"]')?.getAttribute('aria-pressed') === 'true'`);
  await c!.key('Home', 'Home', 36);
  await wait(`!!document.querySelector('${SVG} [data-vertex="0"] .free-focus')`);
  await sleep(150);
}
async function moveVertex(name: string, right: boolean) {
  const before = await c!.ev(VERTEX), geometry = await c!.ev(GEOMETRY);
  if (before == null || !Number.isFinite(Number(before))) throw new Error('missing focused vertex');
  const changed = `${VERTEX} !== ${Q(before)} && __workflows.active.geometryMutations > 0`;
  await arm(name, changed, `${changed} && ${IDLE}`);
  await c!.key(right ? 'ArrowRight' : 'ArrowLeft', right ? 'ArrowRight' : 'ArrowLeft', right ? 39 : 37);
  // Read completion before inspecting geometry; input handler mutations alone do not prove a new Scene.
  const s = await c!.ev('__workflows.result');
  const after = await c!.ev(VERTEX), nextGeometry = await c!.ev(GEOMETRY);
  if (Math.abs(Number(after) - Number(before) - (right ? 1 : -1)) > .002) throw new Error(`vertex did not move 1 mm: ${before} → ${after}`);
  await collect(before !== after && geometry !== nextGeometry, 'vertex');
  return { before, after, beforeGeometry: geometry, afterGeometry: nextGeometry, sample: s.name };
}
async function history(name: string, redo: boolean, position: string, geometry: string) {
  const before = await c!.ev(GEOMETRY);
  const ready = `${VERTEX} === ${Q(position)} && __workflows.active.geometryMutations > 0`;
  await arm(name, ready, `${ready} && ${IDLE}`);
  await c!.key('z', 'KeyZ', 90, redo ? 10 : 2);
  await c!.ev('__workflows.result');
  const after = await c!.ev(GEOMETRY);
  await collect(before !== after && after === geometry, 'vertex');
  result.history.push({ name, redo, geometryEquality: true, position });
}

async function gesture(name: string, zoom: boolean, delta: number) {
  const before = await c!.ev(VB);
  const point = await c!.ev(`(() => {const r=document.querySelector('${CANVAS}').getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await c!.ev('__workflows.gestureDone = false');
  await arm(name, `${VB} !== ${Q(before)}`, `__workflows.gestureDone && ${IDLE}`, CANVAS, ['wheel']);
  // A fixed-duration, approximately 60 Hz producer. CDP back-pressure is reported,
  // never mistaken for a target-rate gesture. Initial input delay is separate.
  const start = performance.now();
  const zoomTotal = delta < 0 ? -2600 : 2800; // zoom-out crosses the exact 10% clamp
  let sent = 0, deliveredZoom = 0;
  while (performance.now() - start < options.gestureMs) {
    // Same total zoom trajectory even when a slow CDP/application lowers input rate.
    const zoomTarget = zoomTotal * Math.min(1, (performance.now() - start + 1000 / 60) / options.gestureMs);
    await c!.p('Input.dispatchMouseEvent', { type: 'mouseWheel', ...point, deltaX: zoom ? 0 : (sent % 80 < 40 ? delta : -delta), deltaY: zoom ? zoomTarget - deliveredZoom : 0, modifiers: zoom ? 2 : 0 });
    deliveredZoom = zoomTarget;
    sent++;
    await sleep(Math.max(0, start + sent * (1000 / 60) - performance.now()));
  }
  if (zoom && deliveredZoom !== zoomTotal) {
    await c!.p('Input.dispatchMouseEvent', { type: 'mouseWheel', ...point, deltaX: 0, deltaY: zoomTotal - deliveredZoom, modifiers: 2 });
    sent++;
  }
  const producerElapsedMs = performance.now() - start;
  await c!.ev('__workflows.active.gestureEnd = performance.now(); __workflows.gestureDone = true');
  const raw = await c!.ev('__workflows.result');
  const after = await c!.ev(VB);
  const sample = await collect(raw.viewBoxMutations >= 10);
  const frames = frameStats(raw.gestureFrames);
  if (raw.gestureFrames.reduce((a: number, b: number) => a + b, 0) < options.gestureMs * .8 || sent < 10) throw new Error('missing sustained gesture samples');
  result.gestures.push({ name, zoom, before, after, events: sent, producerElapsedMs, firstFrameDelayMs: raw.firstFrameDelayMs, ...frames, sample: sample.name });
  gate(`${name}: first input frame delay`, raw.firstFrameDelayMs, budgets.frameP95Ms);
  gate(`${name}: rAF cadence fps`, frames.fps, budgets.panFps, 'rAF cadence proxy, not compositor presentation', true);
  gate(`${name}: frame p95`, frames.p95Ms, budgets.frameP95Ms);
}

const PREVIEW_READY = `!![...document.querySelectorAll('[role=dialog] img')].find(e=>e.complete && e.naturalWidth > 0)`;
const DEFERRED = `document.querySelector('[role=dialog]')?.textContent.includes('Automatic preview is paused for this large Design.')`;
const DIALOG_SETTLED = `(${PREVIEW_READY} || ${DEFERRED}) && !document.querySelector('[role=dialog]')?.textContent.includes('Laying out…')`;
async function closeDialog() {
  await c!.key('Escape', 'Escape', 27);
  await wait(`!document.querySelector('[role=dialog]')`);
  await sleep(300);
}
async function outputDialog(route: 'export' | 'print', size: string, first: boolean) {
  await setDisclosure(c!, 'summary[aria-controls="studio-export-menu"]');
  const field = route === 'export' ? '#export-filename' : '#paper-margin';
  const ready = `!!document.querySelector('[role=dialog] ${field}')`;
  await arm(`${size}-${route}-${first ? 'first-route-use' : 'reopen'}`, ready, `${ready} && ${DIALOG_SETTLED}`, '[role=dialog]');
  await click(`a[href="/${route}"]`, route === 'export' ? 'Export' : 'Print');
  await c!.ev('__workflows.result');
  await collect(await c!.ev(ready), 'dialog');
  const deferred = await c!.ev(DEFERRED);
  if (route === 'print') {
    // Custom defaults equal A4: use Letter so each switch changes page geometry.
    const preview = await c!.ev(`document.querySelector('[role=dialog] img')?.getAttribute('src') ?? null`);
    await c!.ev(`(() => {const e=document.querySelector('[role=dialog] select[aria-label="Paper"]');e.value='letter';e.dispatchEvent(new Event('change',{bubbles:true}));})()`);
    await wait(`${DIALOG_SETTLED} && (${DEFERRED} || document.querySelector('[role=dialog] img')?.getAttribute('src') !== ${Q(preview)})`);
    await sleep(400);
  }
  for (let i = 0; i < options.runs; i++) {
    const selector = route === 'export' ? '[role=dialog] select[aria-label="Background"]' : '[role=dialog] select[aria-label="Paper"]';
    const before = await c!.ev(`document.querySelector(${Q(selector)})?.value`);
    // FromStyle and the initial Colour are both white in this fixture. Start
    // with Transparent, so requiring changed preview bytes is a real contract.
    const next = route === 'export' ? (before === 'transparent' ? 'colour' : 'transparent') : (before === 'custom' ? 'letter' : 'custom');
    const preview = await c!.ev(`document.querySelector('[role=dialog] img')?.getAttribute('src') ?? null`);
    // Framework-owned evidence: colour input or custom paper fields appear/disappear.
    // Reopening below proves committed settings (not just DOM .value).
    const changed = route === 'export'
      ? `${next === 'colour' ? '!!' : '!'}document.querySelector('[role=dialog] input[type=color]')`
      : `${next === 'custom' ? '!!' : '!'}document.querySelector('#paper-w')`;
    await arm(`${size}-${route}-setting-${i}`, changed, `${changed} && ${DIALOG_SETTLED} && (${DEFERRED} || document.querySelector('[role=dialog] img')?.getAttribute('src') !== ${Q(preview)})`, '[role=dialog]');
    await c!.ev(`(() => {const e=document.querySelector(${Q(selector)});if(!e || e.value===${Q(next)} || !e.getClientRects().length)throw new Error('missing/hidden/no-op setting');e.scrollIntoView({block:'nearest'});e.value=${Q(next)};e.dispatchEvent(new Event('change',{bubbles:true}));})()`);
    await c!.ev('__workflows.result');
    await collect(before !== next && await c!.ev(changed), 'dialog');
    await closeDialog();
    // Persisted settings on remount are stronger evidence than the assigned input value.
    await setDisclosure(c!, 'summary[aria-controls="studio-export-menu"]');
    await click(`a[href="/${route}"]`, route === 'export' ? 'Export' : 'Print');
    await wait(`${DIALOG_SETTLED} && document.querySelector(${Q(selector)})?.value === ${Q(next)}`);
    await healthy();
  }
  result[`${size}-${route}-preview`] = deferred ? 'explicitly deferred; no Artifact built' : 'decoded preview';
  await closeDialog();
}

async function memorySnapshot(cycle: number) {
  // Outside timing windows. CDP GC concerns the JS heap, not Rust's allocator.
  await c!.p('HeapProfiler.collectGarbage');
  const heap = await c!.p('Runtime.getHeapUsage');
  const wasm = await c!.ev('__workflows.memory()');
  const dom = await c!.p('Memory.getDOMCounters');
  if (!(Number.isFinite(heap.usedSize) && heap.usedSize > 0 && dom.nodes > 0)) throw new Error('missing JS heap/DOM sample');
  result.memory.push({ cycle, jsUsedBytes: heap.usedSize, jsTotalBytes: heap.totalSize, embedderHeapUsedBytes: heap.embedderHeapUsedSize ?? null,
    backingStorageBytes: heap.backingStorageSize ?? null, wasm, dom, rssBytes: null,
    rssUnavailable: 'CDP heap usage is not process RSS; renderer RSS is not portably exposed by this harness' });
}

try {
  c = await deadline(Cdp.launch({ port: Number(process.env.E2E_DEVTOOLS_PORT ?? 9782), profile: `${e2eTmp}/perf-workflows-profile`, width: 1366, height: 768 }), 30000, 'browser launch');
  const send = c.send.bind(c);
  c.send = (method: string, params: any = {}, session?: string) => deadline(send(method, params, session), 90000, `CDP ${method}`);
  await c.p('Runtime.enable'); await c.p('Page.enable'); await c.p('Network.enable');
  await c.p('Emulation.setDeviceMetricsOverride', { width: 1366, height: 768, deviceScaleFactor: 1, mobile: false });
  await c.p('Emulation.setCPUThrottlingRate', { rate: options.cpu });
  await c.p('Page.addScriptToEvaluateOnNewDocument', { source: PROBE });
  await c.p('Network.clearBrowserCache');
  await c.p('Storage.clearDataForOrigin', { origin: new URL(server.url).origin, storageTypes: 'all' });
  result.browser = await c.send('Browser.getVersion');
  result.network = 'localhost, unthrottled; not the school Wi-Fi cold-load acceptance test';
  await c.navigate(server.url + '/');
  await wait(`window.__workflows?.coldHomeReadyMs > 0`);
  result.startup = await c.ev(`({coldHomeReadyMs:__workflows.coldHomeReadyMs,timeOrigin:performance.timeOrigin,build:document.querySelector('meta[name=knot-build]')?.content})`);
  await check('__workflows.longtaskSupported', 'longtask observer unavailable');
  await c.startDocument();
  await wait(IDLE);
  result.startup.seedEditorReadyMs = await c.ev('performance.now()');
  // Seed creation is setup; it must not be reported as cold editor startup.
  for (let i = 0; i < options.runs; i++) {
    await adopt('free', options.side);
    await focusVertex();
    const move = await moveVertex(`large-free-vertex-${i}`, true);
    await history(`large-free-undo-${i}`, false, move.before, move.beforeGeometry);
    await history(`large-free-redo-${i}`, true, move.after, move.afterGeometry);
  }
  await adopt('grid', 200);
  // Force the known Skeleton threshold via a real wheel event before measurement.
  const point = await c.ev(`(() => {const r=document.querySelector('${CANVAS}').getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await c.p('Input.dispatchMouseEvent', { type: 'mouseWheel', ...point, deltaX: 0, deltaY: 4000, modifiers: 2 });
  await sleep(500);
  await check(`document.querySelectorAll('${SVG} .strands path[id^="crossing-"]').length === 0`, 'expected Skeleton at minimum zoom');
  await gesture('grid200-pan-skeleton', false, 3);
  await gesture('grid200-zoom-to-detail', true, -12);
  await wait(`document.querySelectorAll('${SVG} .strands path[id^="crossing-"]').length > 0`);
  result.detailTransition = { skeletonCrossingPaths: 0, detailedCrossingPaths: await c.ev(`document.querySelectorAll('${SVG} .strands path[id^="crossing-"]').length`) };
  await gesture('grid200-pan-detail', false, 3);
  await gesture('grid200-zoom-to-skeleton', true, 12);
  await wait(`document.querySelectorAll('${SVG} .strands path[id^="crossing-"]').length === 0`);
  for (const size of ['large', 'small']) {
    if (size === 'small') await adopt('grid', 20);
    for (const route of ['export', 'print'] as const) await outputDialog(route, size, size === 'large');
  }
  // Equal retained-state boundaries: adopt large → four real moves → Undo/Redo
  // → replace with the same small Grid. No reload or storage reset between cycles.
  for (let cycle = 0; cycle < options.cycles; cycle++) {
    await adopt('free', options.side);
    await focusVertex();
    for (let edit = 0; edit < 4; edit++) {
      const move = await moveVertex(`churn-${cycle}-edit-${edit}`, edit % 2 === 0);
      if (edit === 3) {
        await history(`churn-${cycle}-undo`, false, move.before, move.beforeGeometry);
        await history(`churn-${cycle}-redo`, true, move.after, move.afterGeometry);
      }
    }
    await adopt('grid', 20);
    await sleep(1000); // settle autosave and disposal identically, outside measured windows
    await memorySnapshot(cycle);
  }
  result.plateau = {
    js: plateau(result.memory.map((s: any) => s.jsUsedBytes), options.warmup, budgets.jsTailGrowthBytes, budgets.jsSlopeBytesPerCycle),
    wasmCapacity: plateau(result.memory.map((s: any) => s.wasm.capacityBytes), options.warmup, budgets.wasmTailGrowthBytes, budgets.wasmSlopeBytesPerCycle),
  };
  for (const [name, p] of Object.entries(result.plateau) as [string, any][]) {
    gate(`${name}: post-warmup range`, p.growth, p.growthLimit);
    gate(`${name}: post-warmup slope`, p.slopeBytesPerCycle, p.slopeLimit);
  }
  await healthy();
} catch (error) {
  errors.push(String(error));
  if (c) {
    try { result.failureState = await c.ev(`({url:location.href, dialogs:[...document.querySelectorAll('[role=dialog]')].map(e=>e.innerText.slice(0,4000)), title:document.querySelector('[data-testid=doc-title]')?.textContent, counts:document.querySelector('#free-counts')?.textContent, active:__workflows.active && {name:__workflows.active.name,mutations:__workflows.active.mutations,geometryMutations:__workflows.active.geometryMutations}})`); } catch {}
  }
} finally {
  if (c) {
    errors.push(...c.exceptions.map(e => `runtime: ${e}`));
    c.close();
  }
  server.stop();
}
errors.push(...sampleErrors(samples, expectedSamples));
const plannedSamples = options.runs * 8 + 10 + options.cycles * 8;
result.plannedSamples = plannedSamples;
if (expectedSamples !== plannedSamples) errors.push(`missing workflow windows: armed ${expectedSamples}/${plannedSamples}`);
if (result.memory.length !== options.cycles) errors.push(`missing memory cycles: ${result.memory.length}/${options.cycles}`);
if (result.gestures.length !== 4) errors.push('missing sustained gesture samples');
if (!result.detailTransition?.detailedCrossingPaths) errors.push('missing real detail transition');
result.valid = errors.length === 0;
result.accepted = result.valid && gates.every(g => g.pass);
for (const error of errors) console.error(`ERROR ${error}`);
for (const g of gates.filter(g => !g.pass)) console.log(`OVER BUDGET ${g.name}: ${g.actual} vs ${g.limit} (${g.source})`);
console.log(`perf-workflows: ${samples.length}/${expectedSamples} samples, ${errors.length} errors, ${gates.filter(g => !g.pass).length} budget overruns`);
if (options.json) writeFileSync(options.json, JSON.stringify(result, null, 2));
process.exit(result.valid && (!options.strict || result.accepted) ? 0 : 1);
