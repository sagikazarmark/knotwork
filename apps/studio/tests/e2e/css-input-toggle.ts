// Compare the release stylesheet with upstream CSS compiled in memory via CDP.
// No public-dir writes. Compile additional toggle sizes for the controls probe.
// CHROME=... bun css-input-toggle.ts <preserved-public> [--json <report>]
import { compile, optimize } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { readFileSync, writeFileSync } from "fs";
import { resolve } from "path";
import { e2eTmp, Cdp, openInspector, resizeGrid, serveStatic, setDisclosure, sleep } from "./lib.ts";

const base = resolve(import.meta.dir, "../..");
const input = readFileSync(base + "/tailwind.css", "utf8");
const original = input.replace(/exclude: fab, stack, toggle, rootscrolllock, rootscrollgutter;/, "")
  .replaceAll(/@import "daisyui\/base\/rootscroll\w+\.css";/g, "")
  .replace('@plugin "./scripts/input-toggle.mjs";', "")
  .replace(/:root\.knot-modal-open\s*\{[^}]*\}/, "")
  .replaceAll("themecontroller: false;", "");
async function css(source: string) {
  const c = await compile(source, { base, onDependency() {} });
  const candidates = new Scanner({ sources: c.sources }).scan();
  candidates.push(...["xs", "sm", "md", "lg", "xl"].map(size => "toggle-" + size));
  return optimize(c.build(candidates), { minify: true }).code;
}
const beforeCss = await css(original);
const afterCss = await css(input);
if (!beforeCss.includes(":root:has(") || beforeCss.includes(".knot-modal-open")) {
  throw Error("missing upstream daisyUI reference styles");
}
if (afterCss.includes(":root:has(") || !afterCss.includes(".knot-modal-open")) {
  throw Error("dialog scroll lock must not depend on root subtree changes");
}
if (afterCss.includes(".stack") || /\.fab[>:,{.]/.test(afterCss) || /\.toggle[^{}]*:nth-child/.test(afterCss)) {
  throw Error("unused universal sibling selectors survived CSS generation");
}
const args = process.argv.slice(2);
const srv = serveStatic(args[0], 9695);
// Repaint complete tiles for both screenshots. Partial raster can round
// antialiased corners differently depending on the previous damage rectangle.
const c = await Cdp.launch({ port: 9696, profile: `${e2eTmp}/ui-css-regression`, width: 1366, height: 768,
  extra: ["--disable-partial-raster", "--disable-gpu"] });
const checks: any[] = [];
try {
  await c.p("Runtime.enable"); await c.p("Page.enable"); await c.p("DOM.enable"); await c.p("CSS.enable");
  let sheet = "";
  c.on("CSS.styleSheetAdded", p => { if (p.header.sourceURL.includes("/assets/")) sheet = p.header.styleSheetId; });
  await c.navigate(srv.url);
  await c.startDocument();
  if (!sheet) throw Error("missing stylesheet");
  const releaseCss = (await c.p("CSS.getStyleSheetText", { styleSheetId: sheet })).text;
  if (releaseCss.includes(":root:has(") || !releaseCss.includes(".knot-modal-open")) {
    throw Error("served CSS does not use explicit dialog state");
  }
  await c.p("CSS.setStyleSheetText", { styleSheetId: sheet, text: beforeCss });
  await openInspector(c, "Design");
  await setDisclosure(c, "#studio-source-section > summary");
  await resizeGrid(c, 20);
  await c.waitFor(`document.querySelector('#cols').value==='20' && document.querySelector('#rows').value==='20' && !document.querySelector('.canvas-wrap.updating')`);
  await sleep(500);
  const snapshot = `(() => {
    const root=document.querySelector('[data-testid=canvas-wrap]');
    const {x,y,width,height}=root.getBoundingClientRect();
    return {html:root.outerHTML, focus:document.activeElement?.id, clip:{x,y,width,height,scale:1},
      paint:[...root.querySelectorAll('svg *')].map(e=>{const s=getComputedStyle(e);return ['fill','fill-opacity','fill-rule','stroke','stroke-width','stroke-dasharray','stroke-linecap','stroke-linejoin','opacity','pointer-events','display','visibility'].map(p=>s.getPropertyValue(p));})};
  })()`;
  async function compare(name: string) {
    await c.p("CSS.setStyleSheetText", { styleSheetId: sheet, text: beforeCss }); await sleep(250);
    const before = await c.ev(snapshot);
    // Keep the full-viewport comparison under the same compiler, then check
    // the shipped canvas after dx's additional CSS minification.
    const screenshot = async (clip?: typeof before.clip) => (await c.p("Page.captureScreenshot", { format: "png", clip })).data;
    const equal = (source: string, shot: string, candidate: string) => {
      if (shot === candidate) return;
      if (args.includes("--json")) {
        const path = args[args.indexOf("--json") + 1];
        writeFileSync(path + ".before.png", Buffer.from(shot, "base64"));
        writeFileSync(path + ".after.png", Buffer.from(candidate, "base64"));
      }
      throw Error(`${name} ${source}: raster changed`);
    };
    const check = async (text: string) => {
      await c.p("CSS.setStyleSheetText", { styleSheetId: sheet, text }); await sleep(250);
      if (JSON.stringify(before) !== JSON.stringify(await c.ev(snapshot))) throw Error(`${name}: DOM/IDs/paint/focus changed`);
    };
    const viewport = await screenshot();
    await check(afterCss);
    equal("compiled", viewport, await screenshot());
    const canvas = await screenshot(before.clip);
    await check(releaseCss);
    equal("served", canvas, await screenshot(before.clip));
    checks.push({name, nodes: before.paint.length, identicalDomPaintAndRaster: true, identicalServedCanvas: true});
  }
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  for (const state of ["None", "Horizontal", "Vertical", "None restored"]) {
    if (state !== "None") { await c.key("Enter", "Enter", 13, 0, "\r"); await sleep(500); }
    await compare("20×20 " + state);
  }
  // Hit-test a real Strand and dispatch a real pointer move: path IDs and the
  // existing run hover handler must still produce the same halo after the edit.
  const point = await c.ev(`(() => {
    for (const path of document.querySelectorAll('svg.canvas .strand path')) {
      const m=path.getScreenCTM();
      for (const fraction of [0.25,0.5,0.75]) {
        const p=path.getPointAtLength(path.getTotalLength()*fraction).matrixTransform(m);
        const hit=document.elementFromPoint(p.x,p.y);
        if(hit?.closest('.strand'))return {x:p.x,y:p.y,strand:hit.closest('.strand').dataset.strand};
      }
    }return null;
  })()`);
  if(!point)throw Error('no visible Strand hit');
  await c.p('Input.dispatchMouseEvent',{type:'mouseMoved',x:point.x,y:point.y});
  await c.waitFor(`!!document.querySelector('svg.canvas .halo path')`);
  await compare('Strand hover halo after topology edits');
  const active = await c.ev(`(() => {
    const root=document.querySelector('[data-testid=canvas-wrap]');
    const id=root.getAttribute('aria-activedescendant');
    const cell=document.getElementById(id);
    return {id,role:cell?.getAttribute('role'),text:cell?.textContent};
  })()`);
  if(active.role!=='gridcell'||!active.text)throw Error('missing accessible Pivot cursor');
  checks.push({name:'accessible active descendant',...active});
  for (const scheme of ["light", "dark"]) {
    await c.p("Emulation.setEmulatedMedia", { features: [{name:"prefers-color-scheme",value:scheme}] });
    const active = await c.ev(`(() => {
      const html = document.documentElement, theme = html.getAttribute('data-theme');
      html.removeAttribute('data-theme');
      const fallback = getComputedStyle(html).colorScheme;
      if (theme !== null) html.setAttribute('data-theme',theme);
      return fallback;
    })()`);
    if (active !== scheme) throw Error(`system ${scheme} resolved to ${active}`);
    checks.push({name:`system ${scheme}`, active});
  }
  await c.p("Emulation.setEmulatedMedia", { features: [] });
  const overflow = `getComputedStyle(document.documentElement).overflowY`;
  const initial = await c.ev(overflow);
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  await c.ev(`Array.from(document.querySelectorAll('#document-menu button')).find(b => b.textContent.trim().startsWith('Share')).click()`);
  await c.waitFor(`document.documentElement.classList.contains('knot-modal-open') && ${overflow} === 'hidden'`);
  await c.key("Escape", "Escape", 27);
  await c.waitFor(`!document.documentElement.classList.contains('knot-modal-open') && ${overflow} === ${JSON.stringify(initial)}`);
  checks.push({name:"Share locks and restores page scrolling"});
  // Real controls and all their upstream native-input states, including pseudo
  // elements. These cover styles not exercised by the canvas raster comparison.
  await c.ev(`(() => {const root=document.createElement('div');root.id='toggle-regression';
    for(const size of ['xs','sm','md','lg','xl'])for(const state of ['plain','checked','disabled','indeterminate']) {
      const e=document.createElement('input');e.type='checkbox';e.className='toggle toggle-'+size;e.dataset.state=state;
      e.checked=state==='checked';e.disabled=state==='disabled';e.indeterminate=state==='indeterminate';root.append(e);
    }document.body.append(root);})()`);
  const controls = `(() => [...document.querySelectorAll('#toggle-regression input')].map(e=>[null,'::before','::after'].map(p=>{
    const s=getComputedStyle(e,p);return [...s].sort().map(k=>[k,s.getPropertyValue(k)]);
  })))()`;
  for (const theme of ["knot-light", "knot-dark", "knot-hc"]) for (const forced of ["none", "active"]) {
    await c.p("Emulation.setEmulatedMedia", { features: [{name:"forced-colors",value:forced},{name:"prefers-reduced-motion",value:"reduce"}] });
    await c.ev(`document.documentElement.dataset.theme=${JSON.stringify(theme)};document.querySelector('#toggle-regression input').focus()`);
    await c.p("CSS.setStyleSheetText", { styleSheetId: sheet, text: beforeCss }); await sleep(350);
    const before = await c.ev(controls);
    await c.p("CSS.setStyleSheetText", { styleSheetId: sheet, text: afterCss }); await sleep(350);
    const after = await c.ev(controls);
    if (JSON.stringify(before) !== JSON.stringify(after)) {
      const differences=[];
      for(let i=0;i<before.length;i++)for(let p=0;p<3;p++)for(const [key,value] of before[i][p]) {
        const got=after[i][p].find(([k]:string[])=>k===key)?.[1];
        if(got!==value)differences.push({i,p,key,before:value,after:got});
      }
      throw Error(`toggle style changed: ${theme}/${forced}: ${JSON.stringify(differences.slice(0,30))}`);
    }
    checks.push({name:`native toggle states/sizes ${theme}/${forced}`, identicalComputedStyles:true});
  }
  if (c.exceptions.length) throw Error(JSON.stringify(c.exceptions));
  const result={build:await c.ev(`document.querySelector('meta[name=knot-build]').content`),cssBytes:{before:beforeCss.length,after:afterCss.length},checks,errors:c.exceptions};
  if(args.includes('--json'))writeFileSync(args[args.indexOf('--json')+1],JSON.stringify(result,null,2));
  console.log(JSON.stringify(result,null,2));
} finally { c.close(); srv.stop(); }
