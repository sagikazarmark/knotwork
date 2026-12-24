// Production Home / New Document lifecycle: new_document.ts [<public dir>|<url>]
import { browserTarget, e2eTmp, Cdp, clickText, sleep } from './lib.ts';

const target = browserTarget(process.argv[2] ?? 'http://127.0.0.1:8083', 9374);
const c = await Cdp.launch({
  port: Number(process.env.E2E_DEVTOOLS_PORT ?? 9375),
  profile: `${e2eTmp}/new-document`,
});
const click = async (selector: string, text: string) => {
  await sleep(200);
  if (!await c.ev(clickText(selector, text))) throw Error(`Missing ${text}`);
  await sleep(200);
};
const check = async (expression: string, label: string) => {
  if (!await c.ev(expression)) throw Error(label);
  console.log(`PASS ${label}`);
};
try {
  await c.p('Runtime.enable');
  await c.navigate(target.url);
  await c.waitFor(`document.querySelector('[data-testid=document-home]')`, 60000);
  await check(`!document.querySelector('[data-testid=canvas-wrap]')`, 'Home has no editor');
  await c.waitFor(`document.querySelectorAll('.home-choice-work img').length===2`);
  await check(`document.querySelectorAll('.home-bottom > section').length===2`, 'Home retains illustrated starts and examples/Recent composition');
  await click('.home-choices a', 'Create a Document');
  await c.waitFor(`document.querySelector('#new-create')`);
  await check(`document.querySelectorAll('.creation-source small').length===6 && document.querySelectorAll('.creation-source-icon').length===6`, 'All Sources have diagrams and descriptions');
  await check(`(()=>{const fields=document.querySelectorAll('.creation-dimensions input');return Math.abs(fields[0].getBoundingClientRect().top-fields[1].getBoundingClientRect().top)<2})()`, 'Grid dimensions are side by side');
  await check(`!!document.querySelector('[data-testid=document-home]').closest('[inert]')`, 'Home is inert behind New');
  await c.ev(`(() => {
    const inputs=document.querySelectorAll('.creation-detail input');
    for (const [i,value] of ['12','6'].entries()) {
      inputs[i].value=value; inputs[i].dispatchEvent(new Event('input',{bubbles:true}));
    }
  })()`);
  await sleep(200);
  await click('.creation-footer button','Cancel');
  await click('.home-choices a','Create a Document');
  await check(`document.querySelector('.creation-detail input').value==='12'`, 'Cancelled draft retains dimensions');
  await c.ev(`document.querySelectorAll('.creation-detail input')[1].focus()`);
  await c.key('Enter','Enter',13);
  await c.waitFor(`document.querySelector('[data-testid=canvas-wrap]')`);
  await check(`document.querySelector('[data-testid=canvas-wrap]').textContent.includes('12 by 6')`, 'Enter creates exact Grid');
  await c.ev(`window.retainedCanvas=document.querySelector('[data-testid=canvas-wrap]'); retainedCanvas.focus()`);
  await c.key(' ','Space',32);
  await c.key('n','KeyN',78,2);
  await c.waitFor(`document.querySelector('#new-create') && !document.querySelector('.creation-host').closest('[inert]')`);
  await sleep(200);
  await click('.creation-sources button','Free graph');
  await c.ev(`document.querySelector('#new-create').focus()`);
  await click('#new-create','Create');
  await check(`document.querySelectorAll('[role=dialog]').length===2 && !!document.querySelector('.creation-host').closest('[inert]')`, 'Guard isolates creation dialog');
  await c.key('Escape','Escape',27); await sleep(200);
  await check(`document.activeElement.id==='new-create'`, 'Nested cancellation restores Create focus');
  await click('.creation-footer button','Cancel');
  await check(`window.retainedCanvas===document.querySelector('[data-testid=canvas-wrap]')`, 'Cancelled replacement preserves Canvas');
  await c.ev(`retainedCanvas.focus()`); await c.key('z','KeyZ',90,2);
  await c.key('n','KeyN',78,2); await c.waitFor(`document.querySelector('#new-create')`);
  await click('#new-create','Create');
  await check(`document.querySelectorAll('[role=dialog]').length===2`, 'Never-persisted creation stays protected after Undo');
  await click('[role=dialog] button', 'Don’t save');
  await c.waitFor(`document.querySelector('#free-counts')`);
  await check(`document.querySelector('#free-counts').textContent.includes('0 vertices, 0 edges')`, 'Free graph begins empty after retained Undo');
  await c.key('n','KeyN',78,2); await c.waitFor(`document.querySelector('#new-create')`);
  await click('.creation-tabs a','From Template');
  await click('.creation-templates button','Trefoil');
  await c.p('Emulation.setDeviceMetricsOverride',{width:390,height:844,deviceScaleFactor:1,mobile:false});
  await sleep(200);
  await check(`(()=>{const r=document.querySelector('.creation-dialog').getBoundingClientRect();return Math.abs(r.left)<1 && Math.abs(r.width-innerWidth)<1})()`, 'Mobile modal fills the viewport width');
  await check(`(()=>{const r=document.querySelector('#new-create').getBoundingClientRect(),m=document.querySelector('.modal-box').getBoundingClientRect();return r.bottom<=m.bottom&&r.bottom<=innerHeight&&document.documentElement.scrollWidth<=innerWidth})()`, 'Mobile action stays inside dialog');
  await click('#new-create','Create'); await c.waitFor(`!document.querySelector('[role=dialog]')`);
  await check(`document.querySelector('[data-testid=canvas-wrap]').textContent.includes('3 vertices, 3 edges')`, 'Template creates editable Free graph copy');
  if (c.exceptions.length) throw Error(c.exceptions.join('\n'));
  console.log('PASS no browser exceptions');
} finally { c.close(); target.stop(); }
