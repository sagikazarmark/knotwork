// Verify the real IndexedDB store, not just the lifecycle adapter. Only the
// OS pickers are simulated: a failed write, a retry, then a slow Open.
import { e2eTmp as tmp, Cdp, clickText, serveStatic, setDisclosure } from './lib';

const server = serveStatic(process.argv[2], 9792);
const c = await Cdp.launch({ port: 9478, profile: `${tmp}/knot-recovery` });
const status = `document.querySelector('[data-testid=statusbar]')?.textContent`;
const copies = `new Promise((resolve,reject)=>{
  const req=indexedDB.open('knot');
  req.onsuccess=()=>{
    const db=req.result;
    if(!db.objectStoreNames.contains('autosave')) { db.close(); resolve(0); return; }
    const n=db.transaction('autosave').objectStore('autosave').count();
    n.onsuccess=()=>resolve(n.result); n.onerror=()=>reject(n.error);
    db.close();
  };
  req.onerror=()=>reject(req.error);
})`;
try {
  await c.p('Runtime.enable');
  await c.p('Page.enable');
  const setup = { source: `
    localStorage.setItem('knot.autosave.interval_s','5');
    window.aborts=0;
    window.showOpenFilePicker=async()=>[{
      kind:'file',name:'other.knot',queryPermission:async()=>'granted',
      getFile:()=>new Promise(resolve=>{
        window.finishRead=()=>resolve(new File([JSON.stringify(window.savedCopy)],'other.knot',
          {type:'application/vnd.knot+json'}));
      })
    }];
    window.showSaveFilePicker=async()=>({
      name:'retry.knot',createWritable:async()=>({
        async write(bytes) {
          if(!window.aborts) throw new DOMException('Write interrupted','NotReadableError');
          window.pendingCopy=JSON.parse(new TextDecoder().decode(bytes));
        },
        async close(){window.savedCopy=window.pendingCopy},
        async abort(){window.aborts++}
      })
    });` };
  await c.p('Page.addScriptToEvaluateOnNewDocument', setup);
  await c.navigate(server.url);
  await c.startDocument();
  await c.waitFor(`${status}?.includes('7 Crossings')`);
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  await c.key('Enter', 'Enter', 13, 0, '\r');
  await c.waitFor(`${status}?.includes('6 Crossings') && document.title.includes('●')`);
  await c.waitFor(`(${copies}).then(n=>n===1)`, 20000, 500);
  // Leave without saving, then recover in a new page context.
  const first = (await c.p('Target.getTargetInfo')).targetInfo.targetId;
  const { targetId } = await c.send('Target.createTarget', { url: 'about:blank' });
  c.page = (await c.send('Target.attachToTarget', { targetId, flatten: true })).sessionId;
  await c.send('Target.closeTarget', { targetId: first });
  await c.p('Runtime.enable');
  await c.p('Page.enable');
  await c.p('Page.addScriptToEvaluateOnNewDocument', setup);
  await c.navigate(server.url);
  await c.waitFor(clickText('.home-continue button', 'Recover unsaved work'), 30000);
  await c.waitFor(clickText('[data-testid=doc-modal] button', 'Recover'));
  await c.waitFor(`${status}?.includes('6 Crossings')`);
  console.log('PASS Reopened the edited Grid from IndexedDB after losing the page');
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  await c.waitFor(clickText('#document-menu button','Save'));
  await c.waitFor(`window.aborts===1 && document.querySelector('[data-testid=persistence-error]')`);
  if (!await c.ev(`(${copies}).then(n=>n===1 && !window.savedCopy)`)) throw Error('Interrupted save lost recovery');
  await c.waitFor(clickText('[data-testid=doc-modal] button','Retry'));
  await c.waitFor(`window.savedCopy?.design.source.breaks.length===1 && !document.querySelector('[data-testid=persistence-error]')`);
  await c.waitFor(`(${copies}).then(n=>n===0)`);
  console.log('PASS Interrupted write aborted, recovery retained until retry saved the Break');
  // The saved state is clean when Open starts. An edit during an asynchronous
  // read must still get the replacement prompt before the new file is adopted.
  await setDisclosure(c, '[data-testid=file-menu] > summary');
  await c.waitFor(clickText('#document-menu button','Open'));
  await c.waitFor(`typeof window.finishRead === 'function'`);
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  // The recovered document starts with a Horizontal Break and no prior
  // history. Cycle it through Vertical to None, restoring the crossing.
  await c.key('Enter', 'Enter', 13, 0, '\r');
  await c.waitFor(`document.title.includes('●')`);
  await c.key('Enter', 'Enter', 13, 0, '\r');
  await c.waitFor(`${status}?.includes('7 Crossings') && document.title.includes('●')`);
  await c.ev('window.finishRead()');
  await c.waitFor(clickText('[data-testid=doc-modal] button','Cancel'));
  await c.waitFor(`!document.querySelector('[data-testid=doc-modal]') && ${status}?.includes('7 Crossings') && document.title.includes('●')`);
  console.log('PASS Cancelling Open preserved an edit made during the file read');
  if (c.exceptions.length) throw Error(c.exceptions.join('\n'));
} catch (error) {
  console.error(await c.ev(`document.body.innerText.slice(-650)`), c.exceptions);
  throw error;
} finally {
  c.close();
  server.stop();
}
