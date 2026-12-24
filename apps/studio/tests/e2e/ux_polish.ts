// Rendered UX contracts. Run: bun tests/e2e/ux_polish.ts http://127.0.0.1:8084
import { e2eTmp as tmp, Cdp, clickText, setDisclosure, openInspector, sleep, serveStatic } from './lib';

const c = await Cdp.launch({ port: 9462, profile: `${tmp}/ux-polish-browser`, extra: ['--no-sandbox'] });
const server = process.argv[2] ? null : serveStatic('target/dx/knotwork-studio/debug/web/public', 8086);
const check = async (expr: string, label: string) => {
  if (!await c.ev(expr)) throw new Error(label);
  console.log(`PASS ${label}`);
};
const change = async (sel: string, value: string, event = 'change') => {
  await c.ev(`(()=>{const e=document.querySelector(${JSON.stringify(sel)});e.value=${JSON.stringify(value)};e.dispatchEvent(new Event('${event}',{bubbles:true}));})()`);
  await sleep(150);
};
const shot = async (name: string) => {
  const result = await c.p('Page.captureScreenshot', {format:'png'});
  await Bun.write(`${tmp}/ux-polish-${name}.png`, Buffer.from(result.data,'base64'));
};
try {
  await c.p('Runtime.enable');
  await c.p('Emulation.setDeviceMetricsOverride', {width:1280,height:800,deviceScaleFactor:1,mobile:false});
  await c.navigate(process.argv[2] ?? server!.url);
  await c.startDocument();
  await setDisclosure(c,'summary[aria-controls="studio-export-menu"]');
  await c.ev(clickText('a[href="/print"]','Print'));
  await c.waitFor(`document.querySelector('#paper-margin')`);
  await change('#paper-margin','invalid','input');
  await check(`document.querySelector('#paper-margin').value==='invalid' && document.querySelector('#paper-margin').getAttribute('aria-invalid')==='true'`, 'Print retains and identifies invalid input');
  await check(`document.querySelector('#print-download').disabled && document.querySelector('#print-do').disabled`, 'Invalid Print input blocks both outputs');
  await check(`(()=>{const b=[...document.querySelectorAll('.knot-output-footer > button')];return b.map(e=>e.textContent.trim()).join('|')==='Download PDF|Close|Print'})()`, 'Print footer uses utilities, Close, primary order');
  for (const width of [1280,390]) {
    await c.p('Emulation.setDeviceMetricsOverride',{width,height:800,deviceScaleFactor:1,mobile:false});await sleep(150);
    await check(`(()=>{const d=document.querySelector('[role=dialog]'),f=d.querySelector('.knot-output-footer'),h=d.querySelector('h2');const r=d.getBoundingClientRect();return r.width<=innerWidth&&r.bottom<=innerHeight&&f.getBoundingClientRect().bottom<=r.bottom&&h.getBoundingClientRect().top>=r.top&&(${width}<700||r.width>700)})()`, `Print header/footer remain in viewport at ${width}px`);
    await shot(`print-${width}`);
  }
  await change('#paper-margin','0','input');
  await c.waitFor(`!document.querySelector('#print-do').disabled`);
  await check(`document.querySelector('#paper-margin').getAttribute('aria-invalid')==='false' && ![...document.querySelectorAll('.knot-output-footer button')].find(e=>e.textContent.trim()==='Print').disabled`, 'Corrected zero margin enables Print');
  await c.key('Escape','Escape',27); await sleep(150);
  await c.p('Emulation.setDeviceMetricsOverride',{width:1280,height:800,deviceScaleFactor:1,mobile:false});
  await setDisclosure(c,'summary[aria-controls="studio-tools-menu"]');
  await check(`document.querySelector('#toolbar-sandbox').getAttribute('role')==='menuitemcheckbox' && document.querySelector('#toolbar-sandbox').getAttribute('aria-checked')==='false'`, 'Tools menu exposes checked semantics');
  await c.ev(clickText('#studio-tools-menu button','Playback'));await c.waitFor(`document.querySelector('#playback-play')`);
  await c.ev(`document.querySelector('#playback-play').focus()`);
  for (const label of ['Next step','Step','Speed']) {
    await c.key('Tab','Tab',9);
    await check(`document.activeElement.getAttribute('aria-label')===${JSON.stringify(label)}`, `Playback Tab reaches ${label}`);
  }
  await c.p('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await c.waitFor(`document.querySelector('#playback-play')?.disabled`);
  console.log('PASS live system reduced motion updates playback');
  await c.p('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  await c.waitFor(`!document.querySelector('#playback-play')?.disabled`);
  await setDisclosure(c,'summary[aria-controls="studio-tools-menu"]');await c.ev(clickText('#studio-tools-menu button','Playback'));await sleep(150);
  await openInspector(c,'Style');
  await check(`!!document.querySelector('#ux-style-whole-heading') && !!document.querySelector('#ux-style-background-section')`, 'Style exposes editing scope and Background');
  await check(`(()=>{return [...document.querySelectorAll('.studio-destination > span')].every(e=>{const r=document.createRange();r.selectNodeContents(e);return r.getClientRects().length===1})})()`, 'Inspector navigation labels stay on one line');
  await shot('style-light');
  await change('#style-palette','custom');
  await c.waitFor(`document.querySelector('#style-palette-hex-0')`);
  await c.ev(`document.querySelector('#style-palette-hex-0').scrollIntoView({block:'center'})`);
  await change('#style-palette-hex-0','#112233','input');
  await change('#style-palette-hex-0','#112233');
  await check(`document.querySelector('.style-palette-swatch').value==='#112233'`, 'Precise palette edits update the swatch');
  await c.ev(`window.paletteCount=document.querySelectorAll('.style-palette-row').length`);
  await c.ev(clickText('.style-palette-editor > button','Add colour'));await sleep(150);
  await check(`document.querySelectorAll('.style-palette-row').length===window.paletteCount+1`, 'Palette adds editable colours');
  await shot('palette');
  await setDisclosure(c,'summary[aria-controls="studio-application-menu"]');await c.ev(clickText('#studio-application-menu a','Settings'));await c.waitFor(`document.querySelector('#set-appearance')`);
  await change('#set-appearance','dark');await c.waitFor(`document.documentElement.dataset.theme==='knot-dark'`);
  await check(`getComputedStyle(document.documentElement).colorScheme==='dark'`, 'Dark appearance applies native control colour scheme');
  await c.p('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:true});
  await c.p('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:5});await sleep(150);
  await check(`matchMedia('(pointer:coarse)').matches && document.querySelector('[data-testid=close]').getBoundingClientRect().height>=44 && document.querySelector('label[for=set-hc]').getBoundingClientRect().height>=44`, 'Dialog close and associated switches have touch-sized targets');
  await check(`(()=>{const d=document.querySelector('[role=dialog]'),f=d.querySelector('.modal-footer');return f.getBoundingClientRect().bottom<=innerHeight&&d.querySelector('.modal-header').getBoundingClientRect().top>=0})()`, 'Settings keeps its header and footer visible on mobile');
  await shot('settings-dark-mobile');
  await c.key('Escape','Escape',27);await sleep(150);await shot('studio-dark-mobile');
  await c.p('Emulation.setDeviceMetricsOverride',{width:1280,height:800,deviceScaleFactor:1,mobile:false});await c.p('Emulation.setTouchEmulationEnabled',{enabled:false});await sleep(150);await shot('studio-dark');
  await setDisclosure(c,'summary[aria-controls="studio-application-menu"]');await c.ev(clickText('#studio-application-menu a','Help'));await c.waitFor(`document.querySelector('main')`);
  await check(`document.body.textContent.includes('first') && !document.body.textContent.includes('later milestone')`, 'Help contains real guidance');
  if (c.exceptions.length) throw new Error(c.exceptions.join('\n'));
  console.log('PASS no browser exceptions');
} catch (error) {
  console.error('Browser exceptions:',c.exceptions);
  console.error('Page:',await c.ev('document.body.innerText'));
  throw error;
} finally { c.close(); server?.stop(); }
