// Production Studio regression; no fixtures, application-state injection or DOM clicks.
// bun studio.ts [<release public dir>] | bun studio.ts --url http://127.0.0.1:8082
import { mkdirSync, writeFileSync } from "fs";
import { e2eTmp as tmp, Cdp, Report, defaultPublicDir, serveStatic, sleep, visible } from "./lib.ts";

const args = process.argv.slice(2);
const urlIndex = args.indexOf("--url");
if (args.some(a => a.startsWith("--") && a !== "--url") ||
    (urlIndex >= 0 ? args.length !== 2 || urlIndex !== 0 || !args[1] : args.length > 1)) {
  throw new Error("Usage: bun studio.ts [<release public dir>] | --url <http(s) URL>");
}
const srv = urlIndex < 0 ? serveStatic(args[0] ?? defaultPublicDir(), Number(process.env.E2E_PORT ?? 9471)) : undefined;
const url = new URL(urlIndex >= 0 ? args[1] : srv!.url);
if (!["http:", "https:"].includes(url.protocol)) throw new Error("--url must be HTTP(S)");
const out = `${tmp}/studio`;
mkdirSync(out, { recursive: true });
const report = new Report();
const c = await Cdp.launch({ port: Number(process.env.E2E_DEVTOOLS_PORT ?? 9472), profile: `${tmp}/studio-profile` });
// CDP can withhold an input response if the renderer stalls. Report the exact
// command instead of hanging the entire regression indefinitely.
const send = c.send.bind(c);
c.send = async (method, params = {}, sessionId) => {
  let timer: ReturnType<typeof setTimeout>;
  try {
    return await Promise.race([send(method, params, sessionId), new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`CDP stalled: ${method} ${JSON.stringify(params).slice(0,200)}`)), 15000);
    })]);
  } finally { clearTimeout(timer!); }
};
const mod = process.platform === "darwin" ? 4 : 2;
const canvas = '[data-testid="canvas-wrap"]';
const geometry = `${canvas} svg.canvas .strands`;
const file = '[data-testid="file-menu"] > summary';
const app = 'summary[aria-controls="studio-application-menu"]';
const panels = { Design: "design-panel", Style: "style-panel", Analysis: "studio-analysis-panel", History: "studio-history-panel" };
// checkVisibility excludes closed disclosures; hit-testing below also excludes
// occluded/off-screen controls. Retained hidden inspector controls are never used.
const rendered = `(e) => !!e && !e.closest('[hidden], [inert]') && e.getClientRects().length > 0 && e.checkVisibility({checkVisibilityCSS:true, checkOpacity:true})`;
const pick = (sel: string, text?: string) => `[...document.querySelectorAll(${JSON.stringify(sel)})].filter(${rendered}).find(e => !e.disabled${text === undefined ? "" : ` && e.textContent.trim().startsWith(${JSON.stringify(text)})`})`;
async function assert(expr: string, message: string) {
  if (!await c.ev(expr)) throw new Error(message);
}
async function key(name: string, vk: number, modifiers = 0, code = name) {
  await c.key(name, code, vk, modifiers, name === "Enter" ? "\r" : name === " " ? " " : undefined);
  await sleep(70);
}
async function click(sel: string, text?: string) {
  await c.waitFor(`!!(${pick(sel, text)})`, 5000);
  await c.ev(`(${pick(sel, text)}).scrollIntoView({block:'nearest', inline:'nearest'})`);
  await sleep(60);
  const point = await c.ev(`(() => {
    const e = ${pick(sel, text)}; if (!e) throw Error('control disappeared');
    const r = e.getBoundingClientRect();
    const x = (Math.max(0,r.left)+Math.min(innerWidth,r.right))/2;
    const y = (Math.max(0,r.top)+Math.min(innerHeight,r.bottom))/2;
    const hit = document.elementFromPoint(x,y);
    if (r.width <= 0 || r.height <= 0 || !(hit === e || e.contains(hit)))
      throw Error('control is clipped/occluded: ' + e.outerHTML.slice(0,200) + '; hit ' + hit?.outerHTML.slice(0,200));
    return {x,y};
  })()`);
  await c.p("Input.dispatchMouseEvent", { type: "mouseMoved", ...point });
  await c.p("Input.dispatchMouseEvent", { type: "mousePressed", ...point, button: "left", clickCount: 1 });
  await c.p("Input.dispatchMouseEvent", { type: "mouseReleased", ...point, button: "left", clickCount: 1 });
  await sleep(100);
}
async function disclosure(sel: string, open = true) {
  const state = `document.querySelector(${JSON.stringify(sel)})?.closest('details')?.open`;
  if (await c.ev(state) !== open) await click(sel);
  await assert(`${state} === ${open}`, `disclosure did not ${open ? "open" : "close"}: ${sel}`);
}
async function inspector(category: keyof typeof panels) {
  const id = panels[category];
  await click(`button[data-inspector-open="${id}"][aria-pressed]`);
  await c.waitFor(visible(`#${id}`), 5000);
}
async function type(sel: string, text: string) {
  await click(sel);
  await assert(`document.activeElement.matches(${JSON.stringify(sel)})`, `field did not receive focus: ${sel}`);
  await c.p("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "a", code: "KeyA", windowsVirtualKeyCode: 65, modifiers: mod, commands: ["selectAll"] });
  await c.p("Input.dispatchKeyEvent", { type: "keyUp", key: "a", code: "KeyA", windowsVirtualKeyCode: 65 });
  await c.p("Input.insertText", { text });
  await sleep(150);
}
async function choose(sel: string, value: string) {
  const options = await c.ev(`Array.from((${pick(sel)}).options, o => o.value)`);
  const index = options.indexOf(value);
  if (index < 0) throw new Error(`missing option ${value} in ${sel}: ${options}`);
  await click(sel);
  await key("Home", 36);
  for (let i = 0; i < index; i++) await key("ArrowDown", 40);
  await key("Enter", 13);
  await c.waitFor(`document.querySelector(${JSON.stringify(sel)}).value === ${JSON.stringify(value)}`, 5000);
}
async function focusIs(sel: string) {
  await c.waitFor(`document.activeElement.matches(${JSON.stringify(sel)})`, 1500).catch(() => {});
  await assert(`document.activeElement.matches(${JSON.stringify(sel)})`, `expected focus ${sel}; got ${await c.ev("document.activeElement.outerHTML.slice(0,250)")}`);
}
async function undo() { await click('header button[aria-label="Undo"]'); await sleep(250); }
// Compare rendered geometry/paint, excluding Dioxus event IDs and bookkeeping
// comments, which legitimately change when a display list is rebuilt on Undo.
const paintExpr = `JSON.stringify([...document.querySelectorAll('${geometry} path')].map(e => ['d','fill','stroke','stroke-width','opacity','transform'].map(a=>e.getAttribute(a))))`;
const paint = () => c.ev(paintExpr);
const history = () => c.ev(`document.querySelector('[data-testid=history]').innerText`);
async function screenshot(name: string) {
  const shot = await c.p("Page.captureScreenshot", { format: "png" });
  writeFileSync(`${out}/${name}.png`, Buffer.from(shot.data, "base64"));
}
async function check(name: string, run: () => Promise<string | boolean>) {
  console.log(`RUN   ${name}`);
  await report.check(name, run);
  const row = report.rows.at(-1)!;
  console.log(`${row[1] ? "PASS" : "FAIL"}  ${name}${row[2] ? ` — ${row[2]}` : ""}`);
  if (!row[1]) await screenshot(`failure-${report.rows.length}`).catch(() => {});
}
async function viewport(width: number, height: number) {
  await c.p("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(350);
}
async function shellContract() {
  const counts = await c.ev(`Object.fromEntries(['[data-testid=shell]', '${canvas}', '#studio-inspector', '#design-panel', '#style-panel', '[data-testid=toolbar]', '[data-testid=history]'].map(s=>[s,document.querySelectorAll(s).length]))`);
  if (Object.values(counts).some(n => n !== 1)) throw new Error(`expected one shell and retained body each: ${JSON.stringify(counts)}`);
  const duplicates = await c.ev(`(() => {const ids=[...document.querySelectorAll('[id]')].map(e=>e.id);return [...new Set(ids.filter((id,i)=>ids.indexOf(id)!==i))]})()`);
  if (duplicates.length) throw new Error(`duplicate IDs: ${duplicates.join(", ")}`);
  await assert(`document.querySelectorAll('${geometry} path').length > 0`, "canvas has no rendered Knot paths");
}
// Record both outer shell overflow and the actual controls that escape it.
// Intentional inner inspector/rail scrolling and clipped title ellipses are not
// confused with a second horizontal scrollbar on the shell itself.
async function measurements() {
  return c.ev(`(() => {
    const box=e=>{const r=e.getBoundingClientRect(),s=getComputedStyle(e); return {tag:e.tagName,id:e.id,testid:e.dataset.testid,classes:typeof e.className==='string'?e.className:'',x:r.x,y:r.y,width:r.width,height:r.height,right:r.right,bottom:r.bottom,clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,clientHeight:e.clientHeight,scrollHeight:e.scrollHeight,overflowX:s.overflowX,flexShrink:s.flexShrink,minWidth:s.minWidth}};
    const shell=document.querySelector('[data-testid=shell]');
    return {viewport:[innerWidth,innerHeight],rootFont:getComputedStyle(document.documentElement).fontSize,documentWidth:document.documentElement.scrollWidth,shell:box(shell),
      canvas:box(document.querySelector('${canvas}')),inspector:box(document.querySelector('#studio-inspector')),
      status:box(document.querySelector('[data-testid=statusbar]')),
      view:[document.querySelector('#view-select').parentElement,document.querySelector('summary[aria-controls="view-options"]').parentElement,document.querySelector('summary[aria-controls="view-options"]')].map(box),
      escaping:[...shell.querySelectorAll('button,summary,input,select')].filter(${rendered}).filter(e=>{const r=e.getBoundingClientRect();return r.right>shell.getBoundingClientRect().right+1||r.left<shell.getBoundingClientRect().left-1}).map(box)};
  })()`);
}

try {
  console.log(`Studio ${srv ? "release static server" : "URL override"}: ${url}; evidence: ${out}`);
  await c.p("Runtime.enable"); await c.p("Page.enable");
  await viewport(1440, 900);
  await c.navigate(url.href);
  await c.waitFor(visible('[data-testid=document-home]'), 60000);
  await click('.home-choices a[href="/new"]');
  await c.waitFor(visible('#new-create'), 15000);
  await type('#creation-cols', '2');
  await type('#creation-rows', '3');
  await click('#new-create');
  await c.waitFor(`document.querySelector('${geometry} path')`, 60000);

  await check("one rendered shell, unique IDs and real Knot geometry", async () => { await shellContract(); return true; });

  await check("Hover prediction keeps the Pivot stationary through pointer release", async () => {
    await viewport(1200, 760);
    await inspector("Design");
    await disclosure('#studio-source-section > summary');
    await type('#cols', '5'); await key("Tab", 9);
    await type('#rows', '12'); await key("Enter", 13);
    await c.waitFor(`document.querySelector('.dim-h')?.textContent.includes('120')`);
    const before = await paint();
    const bounds = `JSON.stringify(document.querySelector('svg.canvas').getBoundingClientRect())`;
    const initial = await c.ev(bounds);
    const point = await c.ev(`(() => {
      const r=document.querySelector('#pivot-3-2').getBoundingClientRect();
      return {x:r.x+r.width/2,y:r.y+r.height/2};
    })()`);
    await c.p("Input.dispatchMouseEvent", { type:"mouseMoved", ...point });
    await c.waitFor(`document.querySelector('[data-testid=whatif]')?.innerText.includes('2 Strands')`);
    await assert(`${bounds}===${JSON.stringify(initial)}`, "Prediction displaced the drawing");
    await c.p("Input.dispatchMouseEvent", { type:"mousePressed", ...point, button:"left", clickCount:1 });
    await c.p("Input.dispatchMouseEvent", { type:"mouseReleased", ...point, button:"left", clickCount:1 });
    await c.waitFor(`document.querySelector('[data-testid=strand-count]').innerText.includes('2 Strands')`);
    await undo();
    if (await paint() !== before) throw Error("Undo did not restore the 5 × 12 Grid");
    await undo();
    await viewport(1440,900);
    return true;
  });

  await check("native menus: Escape, outside pointer, selection and modal focus restoration", async () => {
    await disclosure(file);
    await assert(`!document.querySelector('#document-menu').innerText.includes('Clear recent')`, "empty Recent offered a destructive command");
    const commandSize = await c.ev(`getComputedStyle(document.querySelector('#document-menu button')).fontSize`);
    await key("Escape", 27); await focusIs(file);
    await assert(`!document.querySelector('[data-testid=file-menu]').open`, "Escape left Document menu open");
    for (const id of ['studio-application-menu', 'studio-tools-menu', 'studio-export-menu']) {
      await disclosure(`summary[aria-controls="${id}"]`);
      await assert(`getComputedStyle(document.querySelector('#${id} :is(a,button)')).fontSize === '${commandSize}'`, `${id} and Document use different type sizes`);
      await key("Escape", 27);
    }
    await disclosure(file);
    await key("ArrowDown", 40);
    await key("F6", 117);
    await assert(`!document.querySelector('[data-testid=file-menu]').open`, "F6 left Document covering the next region");
    await key("F6", 117);
    await focusIs(canvas);
    await assert(`!!document.querySelector('#pivot-cursor-ring')`, "keyboard entry did not reveal the Pivot cursor");
    await disclosure(file);
    await click('[data-tool="pan"]');
    await assert(`!document.querySelector('[data-testid=file-menu]').open`, "outside pointer left Document menu open");
    await focusIs('[data-tool="pan"]');
    await disclosure(app);
    await click('#studio-application-menu a', "Settings");
    await c.waitFor(visible('#set-scale'), 15000);
    await assert(`!document.querySelector('summary[aria-controls="studio-application-menu"]').parentElement.open`, "route selection left application menu open");
    await assert(`!!document.activeElement.closest('[role=dialog]')`, "modal did not take focus");
    await key("Escape", 27); await c.waitFor(`!${visible('#set-scale')}`, 5000); await focusIs(app);
    await disclosure(file);
    await click('#document-menu button', "Share");
    await c.waitFor(visible('[data-testid=doc-modal]'), 10000);
    await assert(`!document.querySelector('[data-testid=file-menu]').open && !!document.activeElement.closest('[role=dialog]')`, "command menu failed to dismiss/focus modal");
    await key("Escape", 27); await c.waitFor(`!${visible('[data-testid=doc-modal]')}`, 5000); await focusIs(file);
    return true;
  });

  await check("vertical rail: arrows, Home/End, roving Tab and activation", async () => {
    await assert(`document.querySelector('[data-testid=toolbar]').getAttribute('aria-orientation') === 'vertical'`, "rail is not vertical");
    await click('[data-tool="break"]');
    await key("ArrowDown", 40); await focusIs('[data-tool="mask"]');
    await key("ArrowRight", 39); await focusIs('[data-tool="mask"]');
    await key("End", 35); await focusIs('[data-tool="measure"]');
    await key("Home", 36); await focusIs('[data-tool="break"]');
    await key("ArrowDown", 40); await key("Enter", 13);
    await assert(`document.querySelector('[data-tool="mask"]').getAttribute('aria-pressed') === 'true'`, "Enter did not activate focused tool");
    await assert(`document.querySelectorAll('[data-testid=toolbar] button[tabindex="0"]').length === 1`, "rail does not have one Tab stop");
    await click('[data-tool="break"]'); return true;
  });

  await check("Width changes rendered Ribbon geometry; Undo restores it", async () => {
    await inspector("Style");
    const before = await paint();
    const value = await c.ev(`document.querySelector('#style-width').value`);
    await type('#style-width', '0.2'); await key("Tab", 9);
    await c.waitFor(`${paintExpr} !== ${JSON.stringify(before)}`, 10000);
    await undo();
    await c.waitFor(`document.querySelector('#style-width').value === ${JSON.stringify(value)} && ${paintExpr} === ${JSON.stringify(before)}`, 10000);
    return true;
  });

  await check("colour edit changes painted Strands; Undo restores colour", async () => {
    await inspector("Style");
    // The custom palette text field is keyboard-operable on all Chromium hosts;
    // an OS-native colour-picker dialog cannot be driven portably over CDP.
    await choose('#style-palette', 'custom');
    await disclosure('details:has(> #style-custom-palette) > summary');
    await sleep(1100); // palette selection and colour edit must be separate undo entries
    const old = await c.ev(`document.querySelector('#style-custom-palette').value`);
    const before = await paint();
    await type('#style-custom-palette', '#ff00ff #00ffff'); await key("Tab", 9);
    await c.waitFor(`${paintExpr} !== ${JSON.stringify(before)} && /#ff00ff|rgb\\(255, ?0, ?255\\)/i.test(${paintExpr})`, 10000);
    await undo();
    await c.waitFor(`document.querySelector('#style-custom-palette').value === ${JSON.stringify(old)} && ${paintExpr} === ${JSON.stringify(before)}`, 10000);
    await undo(); // restore the built-in palette before the remaining scenarios
    return true;
  });

  await check("Grid drafts survive Help and must be resolved before Print or Export", async () => {
    await inspector("Design");
    const original = await paint();
    await type('#cols', '0');
    await key('p', 80, mod, 'KeyP');
    await c.waitFor(`document.querySelector('[role=dialog] button.btn-primary:disabled')`);
    await assert(`!document.querySelector('#print-download')`, 'Invalid Grid bypassed the draft decision');
    await key('Escape', 27);
    await type('#cols', '4'); await key("Tab", 9);
    await inspector("Analysis");
    await assert(`document.querySelector('#studio-analysis-panel .resize-pending')?.innerText.includes('Pending: 4 × 3')`, 'Analysis omitted the Grid draft');
    await inspector("Design");
    await click('.studio-break-help');
    await assert(`document.querySelector('.studio-break-guide').innerText.includes('Horizontal')`, 'Missing in-place Break cycle');
    await click('.studio-break-guide a');
    await click('main a[href="/"]');
    await c.waitFor(`document.querySelector('#cols')?.value === '4' && document.querySelector('.resize-pending')`);
    await click('summary[aria-controls="studio-export-menu"]');
    await click('#studio-export-menu a[href="/print"]');
    await c.waitFor(`document.querySelector('[role=dialog]')?.innerText.includes('Pending: 4 × 3')`);
    await assert(`!document.querySelector('#print-do')`, 'Print bypassed the draft decision');
    await key('Escape', 27);
    await c.waitFor(`!document.querySelector('[role=dialog]')`);
    await click('#cols');
    await key('e', 69, mod, 'KeyE');
    await click('[role=dialog] button', 'Discard resize');
    await c.waitFor(`document.querySelector('.knot-output-footer')`);
    await key('Escape', 27);
    await c.waitFor(`document.querySelector('#cols').value === '2' && !document.querySelector('.resize-pending')`);
    if (await paint() !== original) throw Error('Discard changed the weave');
    await type('#cols', '4');
    await key('p', 80, mod, 'KeyP');
    await click('[role=dialog] button', 'Resize Design');
    await c.waitFor(`document.querySelector('.knot-size-proof')?.innerText.includes('40 × 30 mm')`);
    await key('Escape', 27);
    await undo();
    await assert(`document.querySelector('#cols').value === '2' && !document.querySelector('.resize-pending')`, 'Undo left a stale draft');
    return true;
  });

  const viewBox = `document.querySelector('svg.canvas').getAttribute('viewBox')`;
  await check("A partial Cell size cannot change Print scale or survive Escape", async () => {
    await inspector("Style");
    const original = await c.ev(viewBox);
    const previous = await c.ev(`document.querySelector('#style-cell').value`);
    await type('#style-cell', '1'); // pause beyond the live preview debounce
    await c.p("Input.insertText", {text: 'x'});
    await c.waitFor(`document.querySelector('#style-cell-err')`);
    await key('p', 80, mod, 'KeyP');
    await c.waitFor(`document.querySelector('.knot-size-proof')?.innerText.includes('20 × 30 mm')`);
    await key('Escape', 27);
    await click('#style-cell');
    await key('Escape', 27);
    await assert(`document.querySelector('#style-cell').value === ${JSON.stringify(previous)} && ${viewBox} === ${JSON.stringify(original)}`, 'A partial Cell size changed the drawing');
    return true;
  });
  await check("Cell size tracks automatic framing and respects manual zoom until Fit", async () => {
    await inspector("Style");
    const initial = await c.ev(viewBox);
    await type('#style-cell', '20'); await key("Tab", 9);
    await c.waitFor(`${viewBox} !== ${JSON.stringify(initial)}`);
    const enlarged = await c.ev(viewBox);
    await undo();
    await c.waitFor(`${viewBox} === ${JSON.stringify(initial)}`);
    await click('.studio-zoom [aria-label="Zoom in"]');
    const manual = await c.ev(viewBox);
    await type('#style-cell', '20'); await key("Tab", 9);
    await assert(`${viewBox} === ${JSON.stringify(manual)}`, 'Manual zoom unexpectedly reset');
    await click('.studio-zoom > button', 'Fit');
    await c.waitFor(`${viewBox} === ${JSON.stringify(enlarged)}`);
    await undo();
    await c.waitFor(`${viewBox} === ${JSON.stringify(initial)}`);
    return true;
  });

  await check("Fit preview validates the exact width and leaves the Design untouched until Resize", async () => {
    await inspector("Design");
    const original = await paint();
    const frame = await c.ev(viewBox);
    await click('#open-fit-field');
    await type('#fit-margin', '0');
    await c.waitFor(`document.querySelector('.fit-measurements')?.innerText.includes('Ribbon edges fit')`);
    await assert(`!document.querySelector('#fit-margin-error')`, 'Zero margin must be valid');
    await type('#fit-w', '0');
    await assert(`document.querySelector('#fit-apply').disabled &&
      document.querySelector('#fit-w-error').innerText.includes('Field width must be greater than 0 mm')`, 'Missing width correction');
    await type('#fit-w', '300');
    await c.waitFor(`document.querySelectorAll('.fit-comparison img').length === 2 &&
      [...document.querySelectorAll('.fit-comparison img')].every(i => i.naturalWidth > 0)`);
    await click('.fit-dialog input[name=fit]:not(:checked)');
    await c.waitFor(`!document.querySelector('#fit-apply').disabled`);
    const proposal = await c.ev(`document.querySelector('.fit-comparison figure:last-child figcaption').innerText`);
    if (await paint() !== original) throw Error('Fit preview edited the Document');
    await click('#fit-apply');
    await c.waitFor(`!document.querySelector('#fit-apply')`);
    await assert(`${JSON.stringify(proposal)}.endsWith(document.querySelector('#cols').value + ' × ' + document.querySelector('#rows').value)`, 'Committed Grid differs from preview');
    await undo();
    if (await paint() !== original) throw Error('Fit did not undo as one step');
    await assert(`${viewBox} === ${JSON.stringify(frame)}`, 'Undo did not restore framing');
    return true;
  });

  await check("Resize places an asymmetric Break identically regardless of Anchor entry order", async () => {
    await inspector("Design");
    await disclosure('#studio-source-section > summary');
    await c.ev(`document.querySelector('${canvas}').focus()`);
    await key("Home", 36, mod); await key("Enter", 13);
    const original = await paint();
    await type('#cols', '4'); await key("Tab", 9);
    await choose('#anchor', 'bottom-right');
    if (await paint() !== original) throw Error('Leaving Columns committed the draft');
    await click('#open-fit-field');
    await c.waitFor(`document.querySelector('[role=dialog]')?.innerText.includes('Pending: 4 × 3')`);
    await key('Escape', 27);
    await click('#resize-grid');
    const after = await paint();
    if (after === original) throw Error('Resize did not change the drawing');
    await undo();
    if (await paint() !== original) throw Error('Undo did not restore the original placement');
    await click('#open-fit-field');
    await c.waitFor(`document.querySelectorAll('.fit-comparison img').length === 2`);
    await click('.fit-dialog input[name=fit]:not(:checked)');
    await c.waitFor(`document.querySelector('.fit-comparison figure:last-child figcaption').innerText.includes('6 × 4') &&
      document.querySelectorAll('.fit-comparison summary').length === 2 && document.querySelector('.fit-measurements')`);
    await click('.fit-comparison figure:first-child summary');
    await click('.fit-comparison figure:last-child summary');
    await assert(`document.querySelectorAll('.fit-comparison details p').length === 2 &&
      document.querySelector('.fit-comparison figure:first-child details p').innerText !== document.querySelector('.fit-comparison figure:last-child details p').innerText`,
      'Fit did not show how Bottom right moves the Break');
    await key('Escape', 27);
    if (await paint() !== original) throw Error('Cancelling Fit moved the Break');
    await type('#cols', '4'); await key("Enter", 13);
    await c.waitFor(`${paintExpr} === ${JSON.stringify(after)}`, 5000);
    await undo();
    await choose('#anchor', 'top-left');
    await type('#cols', '4'); await key("Enter", 13);
    await c.waitFor(`${paintExpr} !== ${JSON.stringify(original)}`);
    if (await paint() === after) throw Error('Changing the Anchor did not move the Break');
    await undo(); await undo();
    return true;
  });

  await check("counts and History: resize, current entry, Undo/Redo and jump", async () => {
    await inspector("Design");
    await disclosure('#studio-source-section > summary');
    await type('#cols', '4'); await key("Tab", 9);
    await type('#rows', '4'); await key("Tab", 9);
    await assert(`document.querySelector('[data-testid=strand-count]').textContent.trim() === '1 Strand'`, "Resize committed before Anchor was chosen");
    await click('#resize-grid');
    await c.waitFor(`document.querySelector('[data-testid=strand-count]').textContent.trim() === '4 Strands'`, 10000);
    await click('[data-testid=strand-count]');
    await c.waitFor(visible('#studio-analysis-panel'), 5000);
    await assert(`document.querySelector('#studio-analysis-panel').innerText.includes('Alternating') && document.querySelector('[data-testid=statusbar]').innerText.includes('24 Crossings')`, "4×4 counts/Analysis disagree");
    await inspector("History");
    const current = await c.ev(`document.querySelector('[data-testid=history] [aria-current=step]').textContent`);
    if (!current.includes('4')) throw new Error(`resize missing from current History entry: ${current}`);
    await undo(); await c.waitFor(`document.querySelector('#rows').value === '3'`, 5000);
    await click('header button[aria-label="Redo"]');
    await c.waitFor(`document.querySelector('[data-testid=strand-count]').textContent.trim() === '4 Strands'`, 10000);
    await click('[data-testid=history] li:first-child button');
    await c.waitFor(`document.querySelector('#cols').value === '2' && document.querySelector('#rows').value === '3' && document.querySelector('[data-testid=strand-count]').textContent.trim() === '1 Strand'`, 10000);
    return current;
  });

  await check("native text Undo changes only the field, not Document history", async () => {
    await inspector("Style");
    const before = await paint();
    const entries = await history();
    const value = await c.ev(`document.querySelector('#style-width').value`);
    await type('#style-width', 'unfinished');
    await c.waitFor(`document.querySelector('#style-width').getAttribute('aria-invalid') === 'true'`, 5000);
    await c.p("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "z", code: "KeyZ", windowsVirtualKeyCode: 90, modifiers: mod, commands: ["undo"] });
    await c.p("Input.dispatchKeyEvent", { type: "keyUp", key: "z", code: "KeyZ", windowsVirtualKeyCode: 90 });
    await c.waitFor(`document.querySelector('#style-width').value === ${JSON.stringify(value)}`, 5000);
    if (await paint() !== before || await history() !== entries) throw new Error("native Undo changed Knot geometry or History");
    await key("Escape", 27); return true;
  });

  await check("Analysis/History retain Design/Style DOM, disclosure, scroll and invalid Quantity draft", async () => {
    await inspector("Design"); await disclosure('#studio-layers-section > summary');
    await key("PageDown", 34);
    await sleep(300);
    const designScroll = await c.ev(`document.querySelector('#design-panel').scrollTop`);
    if (designScroll < 100) throw new Error(`Design did not scroll: ${designScroll}`);
    await inspector("Style"); await disclosure('#studio-effects-section > summary');
    await type('#style-width', '-'); // unfinished and invalid, never a model edit
    await c.waitFor(`document.querySelector('#style-width').getAttribute('aria-invalid') === 'true'`, 5000);
    await c.ev(`window.studioRetained = {design:document.querySelector('#design-panel'),style:document.querySelector('#style-panel'),width:document.querySelector('#style-width'),canvas:document.querySelector('${canvas}'),svg:document.querySelector('${canvas} svg.canvas')}`);
    // Native PageDown from a disclosure establishes scroll without assigning
    // scrollTop, or relying on headless Chromium's wheel-ack timing.
    await click('#studio-curves-section > summary');
    await key("PageDown", 34);
    await sleep(300);
    const scroll = await c.ev(`document.querySelector('#style-panel').scrollTop`);
    if (scroll < 100) throw new Error(`Style did not scroll: ${scroll}`);
    for (const category of ["Analysis", "History", "Design"] as const) await inspector(category);
    const designRestored = await c.ev(`document.querySelector('#design-panel').scrollTop`);
    if (Math.abs(designRestored - designScroll) > 1) throw new Error(`Design scroll lost: ${designScroll} → ${designRestored}`);
    await inspector("Style");
    await assert(`studioRetained.design === document.querySelector('#design-panel') && studioRetained.style === document.querySelector('#style-panel') && studioRetained.width === document.querySelector('#style-width')`, "category switch remounted retained bodies");
    await assert(`document.querySelector('#style-width').value === '-' && document.querySelector('#style-width').getAttribute('aria-invalid') === 'true' && document.querySelector('#studio-effects-section').open && document.querySelector('#studio-layers-section').open`, "draft/error/disclosures lost on category switch");
    const restored = await c.ev(`document.querySelector('#style-panel').scrollTop`);
    if (Math.abs(restored - scroll) > 1) throw new Error(`Style scroll lost: ${scroll} → ${restored}`);
    return `Design scroll ${designScroll} px; Style scroll ${scroll} px retained`;
  });

  await check("Export route retains exact canvas/SVG DOM and inspector draft", async () => {
    await disclosure('summary[aria-controls="studio-export-menu"]');
    await c.ev(`window.studioCanvas = [document.querySelector('${canvas}'),document.querySelector('${canvas} svg.canvas')]`);
    try {
      await click('header a[href="/export"]');
      await c.waitFor(`location.pathname === '/export' && ${visible('[role=dialog]')}`, 15000);
      await shellContract();
      await assert(`studioCanvas[0] === document.querySelector('${canvas}') && studioCanvas[1] === document.querySelector('${canvas} svg.canvas')`, "Export replaced canvas DOM");
    } finally {
      // A failed identity assertion must not leave the modal occluding every
      // subsequent scenario. Close through the same user interaction as usual.
      if (await c.ev(`location.pathname === '/export'`)) {
        await key("Escape", 27); await c.waitFor(`location.pathname === '/'`, 5000);
      }
    }
    await focusIs('summary[aria-controls="studio-export-menu"]');
    await assert(`studioCanvas[0] === document.querySelector('${canvas}') && studioCanvas[1] === document.querySelector('${canvas} svg.canvas') && document.querySelector('#style-width').value === '-'`, "return from Export replaced canvas or lost draft");
    return true;
  });

  await check("guarded adoption: Cancel retains drafts; Don't save replaces them", async () => {
    // A committed edit makes the replacement genuinely guarded. Then type a
    // fresh invalid draft, since an external revision legitimately clears it.
    await inspector("Design"); await type('#cols', '5'); await key("Enter", 13);
    await inspector("Style"); await type('#style-width', 'not-a-quantity');
    await c.ev(`window.adoptionWidth = document.querySelector('#style-width'); window.adoptionDesign = document.querySelector('#design-panel')`);
    await disclosure(file); await click('#document-menu button', 'New');
    await c.waitFor(visible('#new-create'), 10000);
    await type('#creation-cols', '2'); await type('#creation-rows', '3');
    await click('#new-create');
    await c.waitFor(visible('[data-testid=doc-modal]'), 5000);
    await click('[data-testid=doc-modal] button', 'Cancel');
    await c.waitFor(visible('#new-create'), 5000);
    await assert(`adoptionWidth === document.querySelector('#style-width') && document.querySelector('#style-width').value === 'not-a-quantity' && document.querySelector('#cols').value === '5'`, "Cancel lost Document/draft");
    await click('#new-create');
    await c.waitFor(visible('[data-testid=doc-modal]'), 5000);
    await click('[data-testid=doc-modal] button', 'Don’t save');
    // Adopt the explicitly selected dimensions, independent of prior defaults.
    await c.waitFor(`!${visible('[data-testid=doc-modal]')} && document.querySelector('#cols').value === '2' && document.querySelector('#rows').value === '3'`, 10000);
    await inspector("Style");
    await assert(`adoptionWidth !== document.querySelector('#style-width') && adoptionDesign !== document.querySelector('#design-panel') && document.querySelector('#style-width').value === '0.3' && document.querySelector('#style-width').getAttribute('aria-invalid') === 'false' && !document.querySelector('#studio-effects-section').open`, "adoption retained stale inspector state");
    return true;
  });

  await check("Fully masked Grid: no false validity or forced empty stencil; Analysis restores artwork", async () => {
    const before = await paint();
    await click('[data-tool-kind=tool-flood]');
    await click('svg.canvas');
    await c.waitFor(visible('.canvas-empty'));
    await assert(`document.querySelector('footer [data-testid=badge]').innerText === 'No visible weave' &&
      document.querySelector('footer').innerText.includes('1 Region') && !document.querySelector('footer').innerText.includes('1 Regions')`,
      "empty Grid has a misleading verdict or Region count");
    await disclosure('summary[aria-controls="studio-export-menu"]');
    await click('header a[href="/export"]');
    try {
      await c.waitFor(visible('#export-purpose'));
      for (const purpose of ['screen','print']) {
        await choose('#export-purpose', purpose);
        await c.waitFor(`document.querySelector('.preview')?.innerText.includes('Clear Masks')`);
        await assert(`document.querySelector('.preview button').innerText.includes('Analysis') &&
          document.querySelector('.knot-output-footer .btn-primary').disabled`, `${purpose} lacks empty weave recovery`);
      }
      await choose('#export-purpose', 'cut_stencil');
      await c.waitFor(`document.querySelector('.preview')?.innerText.includes('No artwork to cut')`);
      await assert(`document.querySelector('#fab-export').disabled && !document.querySelector('#force-export')`,
        "empty stencil can be exported");
      await choose('#export-purpose', 'screen');
      await click('.preview button', 'Open Analysis');
      await c.waitFor(`location.pathname === '/' && ${visible('#studio-analysis-panel')}`);
    } finally {
      if (await c.ev(`location.pathname === '/export'`)) await key("Escape", 27);
    }
    await assert(`document.querySelector('#studio-analysis-panel').innerText.includes('Undo')`, 'missing Undo');
    await click('#studio-analysis-panel button', 'Clear Masks');
    await c.waitFor(`${paintExpr} === ${JSON.stringify(before)}`);
    await click('[data-tool=break]');
    return true;
  });

  for (const [width, height] of [[390,844], [900,600], [900,820], [1280,800], [1440,900]]) {
    await viewport(width, height);
    await check(`${width}×${height}: shell geometry, unique IDs and no horizontal shell overflow`, async () => {
      await shellContract();
      const m = await measurements();
      writeFileSync(`${out}/geometry-${width}-${height}.json`, JSON.stringify(m, null, 2));
      await screenshot(`${width}-${height}`);
      if (m.documentWidth > width || m.shell.scrollWidth > m.shell.clientWidth + 1)
        throw new Error(`document=${m.documentWidth}; shell=${m.shell.scrollWidth}/${m.shell.clientWidth}; View summary right=${m.view[2].right}; see geometry-${width}-${height}.json`);
      if (m.canvas.width < 160 || m.canvas.height < 160) throw new Error(`canvas too small: ${m.canvas.width}×${m.canvas.height}`);
      return true;
    });
    await check(`${width}×${height}: inspector placement, scrollable body and rail orientation`, async () => {
      if (await c.ev(visible('#studio-inspector'))) await click('[data-inspector-close]');
      await inspector("Design");
      const m = await measurements();
      writeFileSync(`${out}/geometry-${width}-${height}-inspector.json`, JSON.stringify(m, null, 2));
      await screenshot(`${width}-${height}-inspector`);
      const beside = width >= 1024 || (width >= 800 && height <= 600);
      if (beside ? m.inspector.x < m.canvas.right - 1 : m.inspector.y < m.canvas.bottom - 1)
        throw new Error(`inspector overlaps canvas: ${JSON.stringify({canvas:m.canvas,inspector:m.inspector})}`);
      if (m.canvas.width < 160 || m.canvas.height < 160) throw new Error(`open inspector squeezed canvas to ${m.canvas.width}×${m.canvas.height}`);
      await assert(`(() => {const e=document.querySelector('#design-panel');return e.clientHeight > 0 && e.scrollHeight > e.clientHeight && e.scrollWidth <= e.clientWidth + 1})()`, "Design must have a usable vertically scrolling body without horizontal overflow");
      await assert(`document.querySelector('[data-testid=toolbar]').getAttribute('aria-orientation') === '${width < 640 ? "horizontal" : "vertical"}'`, "wrong rail orientation");
      return true;
    });
    await check(`${width}×${height}: pointer dismissal restores inspector opener focus`, async () => {
      if (await c.ev(visible('#studio-inspector'))) await click('[data-inspector-close]');
      await inspector("Design");
      await click('[data-inspector-close]');
      await assert(`document.querySelector('#studio-inspector').hidden`, "close did not hide inspector");
      await focusIs('button[data-inspector-open="design-panel"][aria-pressed]');
      return true;
    });
    await check(`${width}×${height}: Escape dismissal restores inspector opener focus`, async () => {
      await inspector("Design");
      // Entry is the native Source summary; Escape is not consumed by a field.
      await focusIs('#studio-source-section > summary');
      await key("Escape", 27);
      await assert(`document.querySelector('#studio-inspector').hidden`, "Escape did not dismiss inspector");
      await focusIs('button[data-inspector-open="design-panel"][aria-pressed]');
      return true;
    });
  }

  await check("200% UI scale via Settings: reachable commands and no shell overflow", async () => {
    await viewport(900, 820);
    const baseFont = await c.ev(`parseFloat(getComputedStyle(document.documentElement).fontSize)`);
    await disclosure(app); await click('#studio-application-menu a', 'Settings');
    await c.waitFor(visible('#set-scale'), 10000); await choose('#set-scale', '200');
    await key("Escape", 27); await c.waitFor(`!${visible('#set-scale')}`, 5000);
    const m = await measurements();
    writeFileSync(`${out}/geometry-900-820-scale200.json`, JSON.stringify(m, null, 2));
    await screenshot('900-820-scale200');
    if (parseFloat(m.rootFont) !== baseFont * 2) throw new Error(`scale was not applied: ${baseFont} → ${m.rootFont}`);
    await disclosure(file); await key("Escape", 27); await focusIs(file);
    await inspector("Design"); await click('[data-inspector-close]');
    await assert(`document.querySelector('#studio-inspector').hidden`, "200% inspector cannot be dismissed");
    if (m.shell.scrollWidth > m.shell.clientWidth + 1 || m.documentWidth > 900) throw new Error(`200% overflow: shell ${m.shell.scrollWidth}/${m.shell.clientWidth}, document ${m.documentWidth}`);
    return `${m.rootFont} root font`;
  });
  await check("200% UI scale: inspector dismissal restores focus", async () => {
    await assert(`getComputedStyle(document.documentElement).fontSize === '28px'`, "200% scale not active");
    await inspector("Design"); await click('[data-inspector-close]');
    await focusIs('button[data-inspector-open="design-panel"][aria-pressed]'); return true;
  });
  await check("200% UI scale: compact rails leave room for icons and 44px targets", async () => {
    for (const [width, height] of [[390,844], [844,390]]) {
      await viewport(width, height);
      await assert(`['[role=toolbar] button', 'nav button[data-inspector-open]'].every(selector => {
        const buttons = [...document.querySelectorAll(selector)];
        return buttons.length > 0 && buttons.every(button => {
          const target = button.getBoundingClientRect(), icon = button.querySelector('svg')?.getBoundingClientRect();
          return target.width >= 44 && target.height >= 44 && icon?.width > 0 && icon.height > 0 &&
            icon.left >= target.left && icon.right <= target.right && icon.top >= target.top && icon.bottom <= target.bottom;
        });
      })`, `Compact icons clipped or targets undersized at ${width}×${height}`);
    }
    return true;
  });
  await check("Enlarged short windows keep a hit-testable drawing above the footer", async () => {
    for (const [width, height] of [[900,600], [844,390]]) {
      await viewport(width, height);
      await inspector("Design");
      await assert(`(() => {
        const r = document.querySelector('.canvas-wrap').getBoundingClientRect();
        const bottom = Math.min(innerHeight, r.bottom, document.querySelector('.studio-status').getBoundingClientRect().top);
        return bottom - r.top >= 159 && !!document.elementFromPoint(r.left + r.width/2, bottom - 5)?.closest('.canvas-wrap');
      })()`, `Drawing not visible at ${width}×${height}`);
      await click('[data-inspector-close]');
    }
    return true;
  });
  await check("200% UI scale: open command menus and View stay within the viewport", async () => {
    for (const [width, height] of [[800,800], [390,844]]) {
      await viewport(width, height);
      for (const id of ['document-menu', 'studio-tools-menu', 'view-options']) {
        await disclosure(`summary[aria-controls="${id}"]`);
        await assert(`(() => {
          const panel = document.getElementById('${id}'), r = panel.getBoundingClientRect();
          return r.left >= 0 && r.right <= innerWidth && r.top >= 0 && r.bottom <= innerHeight &&
            r.height > 100 && panel.scrollWidth <= panel.clientWidth + 1;
        })()`, `${id} clipped or horizontally scrollable at ${width}px`);
        if (id === 'view-options') {
          await choose('#view-select', 'construction');
          await assert(`document.querySelector('.studio-work').scrollWidth <= innerWidth &&
            document.querySelector('#view-options').scrollWidth <= document.querySelector('#view-options').clientWidth + 1`,
            `Construction sheet overflows at ${width}px`);
          await choose('#view-select', 'finished');
        }
        await key('Escape', 27);
      }
      await inspector('Design');
      await assert(`(() => {
        const work = document.querySelector('.studio-work').getBoundingClientRect();
        const canvas = document.querySelector('.canvas-wrap').getBoundingClientRect();
        const sheet = document.querySelector('#studio-inspector').getBoundingClientRect();
        return canvas.bottom <= sheet.top + 1 && canvas.bottom - Math.max(canvas.top, work.top) >= 159;
      })()`, `inspector obscures the drawing at ${width}px`);
      await click('[data-inspector-close]');
      await inspector("Style");
      await assert(`(() => {
        const work = document.querySelector('.studio-work').getBoundingClientRect();
        const tool = document.querySelector('.studio-tool[aria-pressed=true]').getBoundingClientRect();
        const close = document.querySelector('[data-inspector-close]').getBoundingClientRect();
        return tool.top >= work.top - 1 && tool.bottom <= work.bottom + 1 && close.bottom <= work.bottom + 1;
      })()`, `Style hid the active tool or close button at ${width}px`);
      await click('.studio-expand');
      await assert(`document.querySelector('#style-panel').clientHeight > 350`, 'Expanded inspector is too small');
      await click('.studio-expand');
      await assert(`${visible('svg.canvas')}`, 'Restore did not return to the canvas');
      const savedWidth = await c.ev(`document.querySelector('#style-width').value`);
      await type('#style-width', '-1');
      await assert(`(() => {
        const panel = document.querySelector('#style-panel').getBoundingClientRect();
        const input = document.querySelector('#style-width').getBoundingClientRect();
        const error = document.querySelector('#style-width-err').getBoundingClientRect();
        return input.top >= panel.top - 1 && error.bottom <= panel.bottom + 1;
      })()`, `Width correction not visible with the field at ${width}px`);
      await key('Escape', 27);
      await assert(`document.activeElement.matches('#style-width') && document.activeElement.value === ${JSON.stringify(savedWidth)}
        && !document.querySelector('#style-width-err')`, 'Escape should revert Width and keep focus in Style');
      await click('[data-inspector-close]');
    }
    return true;
  });
  await check("no browser runtime exceptions", async () => {
    if (c.exceptions.length) throw new Error(c.exceptions.join("\n"));
    return true;
  });
} catch (e) {
  await report.check("browser setup/run completed", async () => { throw e; });
} finally {
  writeFileSync(`${out}/report.json`, JSON.stringify({ url: url.href, mode: srv ? "release" : "url", rows: report.rows, exceptions: c.exceptions }, null, 2));
  c.close(); srv?.stop();
}
const ok = report.print();
console.log(`Evidence: ${out}`);
if (!ok) process.exitCode = 1;
