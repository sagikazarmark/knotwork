// Run from the workspace root: bun apps/studio/tests/e2e/output_proof.ts [public dir]
import { e2eTmp as tmp, Cdp, serveStatic, sleep } from './lib';

const c = await Cdp.launch({ port: 9467, profile: `${tmp}/knot-proof-browser`, extra: ['--no-sandbox'] });
const server = serveStatic(process.argv[2] ?? 'target/dx/knotwork-studio/debug/web/public', 9781);
const check = async (expr: string, label: string) => {
  if (!await c.ev(expr)) throw new Error(label);
  console.log('PASS', label);
};
const click = async (selector: string) => {
  await c.waitFor(`document.querySelector('${selector}')`);
  await c.ev(`document.querySelector('${selector}').click()`);
  await sleep(120);
};
const change = async (selector: string, value: string, event = 'change') => {
  await c.ev(`(()=>{const e=document.querySelector('${selector}');e.value='${value}';e.dispatchEvent(new Event('${event}',{bubbles:true}))})()`);
  await sleep(200);
};
const layout = async (width: number, scale: number) => {
  await c.p('Emulation.setDeviceMetricsOverride', {width,height:844,deviceScaleFactor:1,mobile:width<600});
  await c.ev(`document.documentElement.style.fontSize='${14*scale}px'`);
  await sleep(250);
};
const shot = async (name: string) => {
  if (!process.env.E2E_CAPTURE) return;
  const image = await c.p('Page.captureScreenshot',{format:'png'});
  await Bun.write(`${tmp}/knot-proof-${name}.png`,Buffer.from(image.data,'base64'));
};
const fits = `[...document.querySelectorAll('.knot-output-frame,.knot-output-scroll,.knot-output-body')].every(e=>e.scrollWidth<=e.clientWidth+1&&e.clientHeight>120)`;
try {
  await c.p('Runtime.enable');
  await c.p('Page.enable');
  await c.send('Browser.setDownloadBehavior', {behavior:'allow',downloadPath:`${tmp}/knot-proof-browser/downloads`});
  await c.p('Page.addScriptToEvaluateOnNewDocument', {source:'delete window.showSaveFilePicker;'});
  await c.p('Emulation.setTouchEmulationEnabled', {enabled:true});
  await layout(390,1);
  await c.navigate(server.url);
  await c.waitFor(`document.querySelectorAll('.home-choice img').length===2`,60000);
  await shot('home');
  await click('.home-choice');
  await c.waitFor(`document.activeElement.matches('.creation-source')`);
  await check(`document.querySelector('.creation-scroll').scrollTop===0`, 'New Document starts at the illustrated choices');
  await layout(390,2);
  await shot('creation');
  await check(`document.querySelector('.creation-scroll').clientHeight>250`, 'Enlarged creation fields have room');
  await click('#new-create');
  await c.waitFor(`document.querySelector('[data-testid=canvas-wrap]')`);
  await layout(390,1);
  await shot('studio');
  await check(`document.querySelector('.studio-tool-hint').textContent.includes('Tap')&&document.querySelector('.studio-rail').scrollWidth<=390`,'Phone shows all tools and touch guidance');
  const pivot = await c.ev(`['cx','cy'].map(k=>Number(document.querySelector('#pivot-8-7').getAttribute(k)))`);
  await click('.studio-destination[data-inspector-open="studio-analysis-panel"]');
  await c.waitFor(`document.activeElement.id==='validity-heading' && document.querySelector('#studio-analysis-panel').scrollTop===0`);
  await c.waitFor(`!document.querySelector('.pivot-dot') && document.querySelector('.studio-zoom-edit')`);
  const point = await c.ev(`new DOMPoint(${pivot.join(',')}).matrixTransform(document.querySelector('svg.canvas').getScreenCTM()).toJSON()`);
  await c.p('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:point.x,y:point.y,id:1}]});
  await c.p('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await sleep(250);
  await check(`document.querySelector('[data-testid=strand-count]').innerText.includes('8 Strands')`,'Tapping a hidden Pivot cannot change the weave');
  await click('.studio-zoom-edit');
  await c.waitFor(`document.querySelector('.pivot-dot') && !document.querySelector('.studio-zoom-edit')`);
  await click('.studio-zoom > button');
  await click('[data-inspector-open="design-panel"].studio-destination');
  await shot('inspector');
  await check(`document.querySelector('.dimensions .dim-w').getBoundingClientRect().top>=document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect().top`, 'Dimension survives inspector opening');
  await c.ev(`document.querySelector('#cols').focus()`);
  await change('#cols','0','input');
  await check(`(() => {
    const panel=document.querySelector('#design-panel').getBoundingClientRect();
    const field=document.querySelector('#cols').getBoundingClientRect();
    const error=document.querySelector('#resize-cols-error').getBoundingClientRect();
    return field.top>=panel.top && error.height>0 && error.top>=field.bottom && error.bottom<=panel.bottom;
  })()`, 'Phone shows invalid Columns and its correction together');
  await c.key('Escape','Escape',27);
  await c.waitFor(`document.querySelector('#cols').value==='8' && document.activeElement.id==='cols'`);
  await layout(390,2);
  for (const id of ['style-panel','design-panel']) {
    await click(`.studio-destination[data-inspector-open="${id}"]`);
    await check(`(()=>{
      const a=document.activeElement, r=a.getBoundingClientRect(), h=document.querySelector('.studio-inspector-heading').getBoundingClientRect();
      const work=document.querySelector('.studio-work').getBoundingClientRect();
      return a.closest('#${id}') && h.top>=work.top-1 && r.top>=h.bottom-1 && r.bottom<=work.bottom+1;
    })()`, `At 200% ${id} shows the heading and keyboard focus`);
  }
  await shot('studio2');
  await check(`(()=>{const items=[...document.querySelectorAll('.studio-header > details > summary')].map(e=>e.getBoundingClientRect());return items.every((r,i)=>!i||r.top>=items[i-1].bottom||r.left>=items[i-1].right)})()`, 'Enlarged menus stay separate');
  await layout(1440,2);
  await shot('large');
  await check(`[...document.querySelectorAll('#cols')].some(e=>e.getBoundingClientRect().width>100&&e.value==='8')`, 'Enlarged inspector reserves input width');
  await layout(390,1);
  await click('footer [data-testid=badge]');
  await c.waitFor(`document.activeElement.id === 'validity-heading'`);
  await check(`(()=>{
    const body=document.querySelector('#studio-analysis-panel').getBoundingClientRect();
    const reason=document.querySelector('#studio-analysis-panel [data-fact]').getBoundingClientRect();
    return reason.top>=body.top && reason.bottom<=body.bottom;
  })()`, 'Validity request exposes the reason rather than scrolling to Print');
  await click('[data-inspector-close]');
  await click('summary[aria-controls="studio-export-menu"]');
  await click('a[href="/export"]');
  await c.waitFor(`document.querySelector('#export-filename') && document.querySelector('.knot-size-proof dd')`);
  const designed = await c.ev(`document.querySelector('.knot-size-proof > div:last-child dd').textContent`);
  await change('select[aria-label="Size"]','longest');
  await c.waitFor(`document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('100')`);
  await check(`document.querySelector('#export-filename').value.includes('grid-100mm')`, 'Legacy Grid sizing is explicit');
  await change('select[aria-label="Size"]','artwork');
  await c.waitFor(`document.querySelector('.knot-size-proof [data-selected=true] dt')?.textContent.includes('artwork')&&document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('100')`);
  await check(`document.querySelector('#export-filename').value.includes('artwork-100mm')`, 'Artwork dimension and filename agree');
  await check(`document.querySelector('.proof-status button').innerText.includes('100')`, 'Screen footer confirms the current artwork size');
  await click('.proof-status button');
  await c.waitFor(`document.activeElement.id === 'screen-proof'`);
  await c.ev(`document.querySelectorAll('input[name=format]')[1].click()`);
  await change('#png-dpi','150','input');
  await change('#png-dpi','1500','input');
  await check(`document.querySelector('#png-dpi').value==='1500' &&
    document.querySelector('#png-dpi-error').textContent.includes('1200') &&
    !document.querySelector('#png-dpi').closest('fieldset').innerText.includes(' px') &&
    [...document.querySelectorAll('.knot-output-footer button')].filter(e=>e.innerText.includes('Copy')).every(e=>e.disabled) &&
    document.querySelector('.knot-output-footer .btn-primary').disabled && document.querySelector('#art-out-do').disabled`,
    'An invalid DPI draft cannot export at the previous resolution');
  await change('#png-dpi','300','input');
  await c.waitFor(`!document.querySelector('.knot-output-footer .btn-primary').disabled &&
    document.querySelector('#png-dpi').closest('fieldset').innerText.includes(' px')`);
  await click('#pdf-open');
  await c.waitFor(`document.querySelector('#pdf-use-print:not(:disabled)')`);
  await check(`document.querySelector('#pdf-sizes').textContent.includes('100') &&
    document.querySelector('#pdf-sizes').textContent.includes(${JSON.stringify(designed)}) && !document.querySelector('#print-download')`,
    'PDF offers both physical sizes before switching to Print');
  await c.key('Escape','Escape',27);
  await c.waitFor(`document.activeElement.id==='pdf-open' && document.querySelector('#export-purpose').value==='screen'`);
  await click('#pdf-open');
  await c.waitFor(`document.querySelector('#pdf-use-screen:not(:disabled)')`);
  await click('#pdf-use-screen');
  await c.waitFor(`document.querySelector('#print-download') && document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('100')`);
  await change('#export-purpose','screen');
  await c.waitFor(`document.querySelector('#pdf-open:not(:disabled)')`);
  await change('input[aria-label="Length"]','120 mm','input');
  await c.waitFor(`document.querySelector('.proof-status button')?.textContent.includes('120')`);
  await click('#pdf-open');
  await c.waitFor(`document.querySelector('#pdf-use-print:not(:disabled)')`);
  await click('#pdf-use-print');
  await c.waitFor(`document.querySelector('#print-download')&&!document.querySelector('#export-filename')`);
  await c.waitFor(`document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('100')`);
  await change('#export-purpose','cut_stencil');
  await c.waitFor(`document.querySelector('#st-margin')`);
  await change('select[aria-label="Size by"]','frame');
  await c.waitFor(`document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('100')`);
  await change('#st-margin','abc','input');
  await check(`document.querySelector('#fab-export').disabled&&!document.querySelector('[aria-labelledby=validation-title]').textContent.includes('No issues')`,'Invalid draft hides old verdict');
  await change('#st-margin','5','input');
  await c.waitFor(`document.querySelector('#force-export')`);
  await check(`document.querySelector('.fab-report #force-export') && document.querySelector('.knot-output-footer .proof-status').innerText.includes('Review')`,'Review precedes Force on a blocked job');
  await check(`document.querySelectorAll('[data-fix=set_frame_margin]').length===1 && document.querySelector('[aria-labelledby=validation-title]').clientHeight>55`,'One accessible margin fix');
  await click('#force-export');
  await shot('force');
  await check(`document.activeElement.matches('[role=alertdialog]')&&document.querySelector('#fab-export').disabled`,'Force focuses confirmation before approval');
  await c.key('Escape','Escape',27);
  await c.waitFor(`document.activeElement.id==='force-export'`);
  await click('#force-export');
  await click('#force-confirm');
  await check(`document.activeElement.id==='fab-export'&&!document.querySelector('#fab-export').disabled`, 'Approval returns to enabled Export');
  await click('[data-fix=set_frame_margin]');
  await c.waitFor(`document.activeElement.id==='fix-review' && document.querySelector('#apply-correction')`);
  await shot('margin-review');
  await check(`document.querySelector('#st-margin').value==='5' &&
    ['90 × 90','70 × 70','100 × 100'].every(s=>document.querySelector('#fix-review').innerText.includes(s))`,
    'Changing Frame margin previews the smaller artwork before applying');
  await c.ev(`document.querySelector('#fab-filename').focus()`);
  await c.key('Escape','Escape',27);
  await c.waitFor(`document.activeElement.dataset.fix==='set_frame_margin' && !document.querySelector('#fix-review')`);
  await click('[data-fix=set_frame_margin]');
  await click('#apply-correction');
  await c.waitFor(`document.querySelector('#st-margin').value==='15'`);
  await c.waitFor(`document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('100')`);
  await check(`document.querySelector('.knot-size-proof').textContent.includes('70 × 70')`, 'Correcting Frame preserves the chosen footprint');
  await click('#undo-output');
  await c.waitFor(`document.querySelector('#st-margin').value==='5' && document.querySelector('[data-fix=set_frame_margin]')`);
  await check(`document.querySelector('.knot-size-proof').textContent.includes('90 × 90')`, 'Undo restores the previous artwork and margin');
  await change('select[aria-label="Size by"]','as-designed');
  await click('[data-fix=set_frame_margin]');
  await c.waitFor(`document.querySelector('#apply-correction')`);
  await check(`(() => {
    const [before, after] = document.querySelectorAll('.fab-preview-change > div:last-child > :is(p:first-child,strong)');
    const [oldArt,oldFrame] = before.innerText.split(' · ');
    const [newArt,newFrame] = after.innerText.split(' · ');
    return oldArt === newArt && oldFrame.includes('89.76') && newFrame.includes('109.76');
  })()`, 'As designed, the Frame grows while artwork stays fixed');
  await click('#fix-review button');
  await c.waitFor(`document.activeElement.dataset.fix==='set_frame_margin' && document.querySelector('#st-margin').value==='5'`);
  await change('select[aria-label="Size by"]','frame');
  await click('[data-fix=set_frame_margin]');
  await click('#apply-correction');
  await c.waitFor(`document.querySelector('#st-margin').value==='15' && !document.querySelector('#fab-export').disabled`);
  for (const width of [390,800,1024]) {
    await layout(width,2);
    await shot(`fab-${width}`);
    await check(fits,`Stencil proof fits at ${width}px, 200%`);
    if (width === 390) {
      await check(`['#export-profile','#export-material'].every(sel=>{const e=document.querySelector(sel);return e.scrollWidth<=e.clientWidth+1||e.nextElementSibling?.clientHeight>0})`, 'Long profile and material names stay readable');
    }
  }
  await layout(390,2);
  await change('#export-purpose','print');
  await c.waitFor(`document.querySelector('.preview img')`);
  await shot('print2');
  await check(fits,'Print settings and proof fit at 200%');
  await layout(390,1);
  await c.ev(`[...document.querySelectorAll('label')].find(l=>l.textContent.includes('Scale bar')).click()`);
  await c.waitFor(`!document.querySelector('[role=note]').textContent.includes('100 mm')`);
  await change('#paper-margin','99','input');
  await c.waitFor(`document.querySelector('.proof-status button')`);
  await shot('blocked');
  await check(`document.querySelector('#print-do').disabled&&document.querySelector('#print-download').disabled`, 'Blocked Print links to the issue');
  await c.ev(`[...document.querySelectorAll('.knot-output-frame button')].find(e=>e.textContent.includes('Reset to defaults')).click()`);
  await c.waitFor(`!document.querySelector('#print-do').disabled && document.querySelector('#paper-margin').value!=='99'`);
  await change('select[aria-label="Size by"]','artwork');
  await change('#job-length','92','input');
  await c.waitFor(`document.querySelector('.knot-size-proof [data-selected=true] dd')?.textContent.includes('92')`);
  await change('#export-purpose','cut_stencil');
  await check(`document.querySelector('#job-length').value==='100'`, 'Purpose changes preserve independent dimensions');
  await change('select[aria-label="Size by"]','artwork');
  await change('#job-length','40','input');
  await c.waitFor(`document.querySelector('[data-code=C02]')`);
  await check(`document.querySelectorAll('[data-code=C02]').length===1 && document.querySelectorAll('[data-fix=scale_to_legal]').length===1 && document.querySelector('[data-code=C03]')!==null`, 'Repeated Bridge failures share one remedy without losing the window diagnosis');
  await click('.fab-finding [aria-expanded=false]');
  await check(`document.querySelectorAll('[data-code=C02]').length>100 && document.querySelectorAll('[data-fix=scale_to_legal]').length===1`, 'Locations expand without duplicating Scale');
  await click('.fab-finding [aria-expanded=true]');
  await click('[data-code=C02]');
  await c.waitFor(`document.activeElement.id==='fab-proof' && document.querySelector('.preview .flash')`);
  await check(`document.querySelector('#fab-proof [role=status]').innerText.includes('C02') && document.querySelector('#fab-proof .preview image[clip-path]')`, 'Locate isolates and labels the selected Bridge');
  await click('#fab-proof button');
  await c.waitFor(`document.activeElement.dataset.code==='C02'`);
  await click('[data-fix^=widen_gap]');
  await c.waitFor(`document.querySelector('#apply-correction')`);
  await check(`document.querySelector('#fix-review').textContent.includes('Document') && document.querySelector('#job-length').value==='40'`, 'Gap review names the Document and keeps the selected job size');
  await click('#apply-correction');
  await c.waitFor(`document.querySelector('.fab-report [data-code=C02]')`);
  await click('#undo-style');
  await c.waitFor(`document.querySelector('.fab-report').textContent.includes('225 errors')`);
  await click('[data-fix=scale_to_legal]');
  await c.waitFor(`document.querySelector('#apply-correction')`);
  await c.ev(`document.querySelector('.knot-output-footer .proof-status').focus()`);
  await c.key('Escape','Escape',27);
  await c.waitFor(`document.activeElement.dataset.fix==='scale_to_legal' && !document.querySelector('#fix-review')`);
  await click('[data-fix=scale_to_legal]');
  await c.waitFor(`document.querySelector('#apply-correction')`);
  await check(`document.querySelector('#job-length').value==='40' && document.querySelector('#fix-review').textContent.includes('No issues') && document.querySelector('#fab-export').disabled`, 'A clean proof is reviewed before resizing the job');
  await click('#apply-correction');
  await c.waitFor(`!document.querySelector('#fab-export').disabled && Number(document.querySelector('#job-length').value)>40`);
  await check(`document.querySelector('.dim-w').textContent.includes('80') && document.querySelector('.fab-footprint').textContent.includes(document.querySelector('#job-length').value)`, 'Scale updates the job and proof, preserving the 80 mm Grid');
  await click('#undo-output');
  await c.waitFor(`document.querySelector('#job-length').value==='40' && document.querySelector('[data-code=C02]')`);
  await c.key('Escape','Escape',27);
  await c.waitFor(`!document.querySelector('#fab-export')`);
  await click('.studio-destination[data-inspector-open="studio-analysis-panel"]');
  await c.waitFor(`document.querySelector('.studio-last-job')?.innerText.includes('225 errors')`);
  await check(`['Cut paths 40 × 40','Outside Frame 70 × 70'].every(s=>document.querySelector('.studio-last-job').innerText.includes(s))`, 'Analysis keeps the blocked job and both physical boundaries');
  await layout(1280,1);
  await click('.studio-destination[data-inspector-open="studio-analysis-panel"]');
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  await c.key('ArrowRight','ArrowRight',39);
  await c.waitFor(`document.querySelector('[data-testid=whatif]')?.innerText.includes('7 Strands')`);
  await c.key('Enter','Enter',13,0,'\r');
  await c.waitFor(`document.querySelector('.studio-last-job')?.innerText.includes('Recheck')`);
  await click('.studio-destination[data-inspector-open="studio-analysis-panel"]');
  await check(`document.querySelector('#studio-analysis-panel').innerText.includes('8 → 7 Strands') &&
    !document.querySelector('.studio-last-job').innerText.includes('225 errors')`, 'Break feedback survives focus loss and invalidates the previous verdict');
  await click('header button[aria-label="Undo"]');
  await click('.studio-last-job a');
  await c.waitFor(`document.querySelector('#job-length')?.value==='40' && document.querySelector('[data-code=C02]')`);
  await change('#export-purpose','print');
  await c.waitFor(`document.querySelector('#print-download:not(:disabled)')`);
  await click('#print-download');
  await c.waitFor(`document.querySelector('.knot-output-frame .alert-info')?.innerText.includes('.pdf')`);
  await check(`(() => {
    const messages = [...document.querySelectorAll('.alert-info')].filter(e => e.checkVisibility());
    const footer = document.querySelector('.knot-output-footer').getBoundingClientRect();
    return messages.length === 1 && messages[0].getBoundingClientRect().bottom <= footer.top;
  })()`, 'One download confirmation sits above the Print controls');
  await c.key('Escape','Escape',27);
  await c.waitFor(`document.querySelector('.studio-toast .alert-info')?.checkVisibility()`);
  await check(`document.querySelector('.studio-toast').getBoundingClientRect().bottom <=
    document.querySelector('.studio-status').getBoundingClientRect().top`, 'Download confirmation leaves Studio status visible');
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  await c.key('Enter','Enter',13,0,'\r');
  await click('.studio-destination[data-inspector-open="design-panel"]');
  await click('input[name=border]:not(:checked)');
  await click('#open-fit-field');
  for (const [field,value] of [['w','80'],['h','80'],['margin','1']]) await change(`#fit-${field}`,value,'input');
  await c.waitFor(`document.querySelector('.fit-measurements')?.innerText.includes('Ribbon edges: 78 × 78 mm')`);
  await click('.fit-dialog input[type=checkbox]');
  await c.waitFor(`document.querySelector('.fit-measurements')?.innerText.includes('Turn off')`);
  await check(`document.querySelector('#fit-apply').disabled`, 'A fixed Cell size cannot silently overrun the field');
  await click('.fit-dialog input[type=checkbox]');
  await click('input[name=fit-boundary]:not(:checked)');
  await c.waitFor(`document.querySelector('.fit-dialog .modal-footer')?.innerText.includes('16.575 × 16.575 mm')`);
  await check(`!document.querySelector('#fit-apply').disabled && document.querySelector('.fit-measurements').innerText.includes('94.575 × 94.575 mm')`, 'Grid only names the actual artwork and keeps overrun beside Apply');
  await click('input[name=fit-boundary]:not(:checked)');
  await c.waitFor(`document.querySelector('.fit-measurements')?.innerText.includes('Ribbon edges fit')`);
  await click('#fit-apply');
  await c.waitFor(`document.querySelector('#design-panel .studio-dimensions dd:last-child')?.innerText.replaceAll('\\u00a0',' ')==='78 mm × 78 mm'`);
  if (c.exceptions.length) throw Error(c.exceptions.join('\n'));
} finally {
  c.close();
  server.stop();
}
