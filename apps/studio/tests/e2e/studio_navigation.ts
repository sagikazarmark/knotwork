// Readable navigation and spatial persistence, on the real application.
import { e2eTmp, Cdp, Report, serveStatic, defaultPublicDir, sleep, openInspector, closeInspector, setDisclosure } from './lib.ts';
const server = process.argv[2] === '--url' ? undefined : serveStatic(process.argv[2] ?? defaultPublicDir(), 9451);
const c = await Cdp.launch({port:9452,profile:`${e2eTmp}/studio-navigation`});
const report = new Report();
const screenshot = async (name:string) => {const s=await c.p('Page.captureScreenshot',{format:'png'});await Bun.write(`${e2eTmp}/${name}.png`,Buffer.from(s.data,'base64'));};
try {
  await c.navigate(server?.url ?? process.argv[3]);await c.startDocument();await c.waitFor(`document.querySelector('.studio-destination')`);await sleep(300);
 await report.check('language only in Settings, Tools replaces catch-all, View leaves footer', async()=>c.ev(`!document.querySelector('header select')&&!document.querySelector('#studio-tool-options')&&!!document.querySelector('#studio-tools-menu')&&!document.querySelector('footer #view-select')`));
 for(const width of [1440,900,390]) {
  await c.p('Emulation.setDeviceMetricsOverride',{width,height:900,deviceScaleFactor:1,mobile:false});await sleep(250);
  await report.check(`${width}: right-edge or sheet navigation persists after close`,async()=>{
   await openInspector(c,'Style');const before=await c.ev(`document.querySelector('.studio-inspector-nav').getBoundingClientRect().toJSON()`);
   await closeInspector(c);
   const after=await c.ev(`document.querySelector('.studio-inspector-nav').getBoundingClientRect().toJSON()`);
   await openInspector(c,'Analysis');
   return c.ev(`document.querySelector('.studio-inspector-nav').checkVisibility() && !document.querySelector('footer .studio-inspector-nav') && document.querySelector('.shell').scrollWidth <= innerWidth+1 && ${width<640 || Math.abs(before.right-after.right)<1}`);
  });
  await report.check(`${width}: sidebar labels use one line`,async()=>c.ev(`[...document.querySelectorAll('.studio-destination > span')].every(e=>{const r=document.createRange();r.selectNodeContents(e);return r.getClientRects().length===1})`));
  await setDisclosure(c,'summary[aria-controls="studio-application-menu"]');
  await report.check(`${width}: Knotwork Studio menu is readable`,async()=>c.ev(`(()=>{const menu=document.querySelector('#studio-application-menu');return menu.getBoundingClientRect().width>=200&&[...menu.querySelectorAll('a')].every(e=>{const r=document.createRange();r.selectNodeContents(e);return r.getClientRects().length===1})})()`));
  await screenshot(`studio-navigation-menu-${width}`);await c.key('Escape','Escape',27);
  await setDisclosure(c,'summary[aria-controls="view-options"]');
  await report.check(`${width}: single View popover contains display choices and aids`,async()=>c.ev(`document.querySelector('#view-select').checkVisibility()&&document.querySelector('.studio-view-aids').checkVisibility()&&document.querySelector('#view-options').getBoundingClientRect().right<=innerWidth+1`));
  await screenshot(`studio-navigation-view-${width}`);await c.key('Escape','Escape',27);
  await screenshot(`studio-navigation-${width}`);
 }
 await c.p('Emulation.setDeviceMetricsOverride',{width:1440,height:900,deviceScaleFactor:1,mobile:false});await sleep(200);await openInspector(c,'Style');
 await report.check('keyboard resizing is retained through collapse',async()=>{
  await c.ev(`document.querySelector('#studio-resize').focus()`);
  const before=await c.ev(`document.querySelector('#studio-inspector').getBoundingClientRect().width`);
  await c.key('ArrowLeft','ArrowLeft',37);await sleep(200);
  const changed=await c.ev(`document.querySelector('#studio-inspector').getBoundingClientRect().width`);
  await closeInspector(c);await openInspector(c,'Style');
  return changed>before&&await c.ev(`Math.abs(document.querySelector('#studio-inspector').getBoundingClientRect().width-${changed})<1`);
 });
 await report.check('pointer resizing changes inspector width',async()=>{
  const rect=await c.ev(`document.querySelector('#studio-resize').getBoundingClientRect().toJSON()`);
  const x=rect.x+rect.width/2,y=rect.y+80;
  const before=await c.ev(`document.querySelector('#studio-inspector').getBoundingClientRect().width`);
  await c.p('Input.dispatchMouseEvent',{type:'mousePressed',x,y,button:'left',clickCount:1});
  await c.p('Input.dispatchMouseEvent',{type:'mouseMoved',x:x-50,y,button:'left',buttons:1});
  await c.p('Input.dispatchMouseEvent',{type:'mouseReleased',x:x-50,y,button:'left',clickCount:1});await sleep(200);
  return c.ev(`document.querySelector('#studio-inspector').getBoundingClientRect().width>${before}+30`);
 });
 await report.check('no runtime exceptions',async()=>c.exceptions.length===0);
} finally {c.close();server?.stop();}
if(!report.print())process.exitCode=1;
