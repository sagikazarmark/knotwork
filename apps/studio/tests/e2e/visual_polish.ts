// Scoped pre-release layout contracts. Run after the main release build:
// bun apps/studio/tests/e2e/visual_polish.ts [<public dir>|<url>]
import { browserTarget, e2eTmp as tmp, Cdp, clickControl, clickText, closeInspector, defaultPublicDir, openInspector, setInput, sleep, visible } from './lib';

const target = browserTarget(process.argv[2] ?? defaultPublicDir(), 9698);
const c = await Cdp.launch({port: 9468, profile: `${tmp}/visual-polish-browser`, extra: ['--no-sandbox']});
const checks: {label: string, pass: boolean}[] = [];
const shot = async (name: string) => {
  const result = await c.p('Page.captureScreenshot', {format:'png'});
  await Bun.write(`${tmp}/visual-polish-${name}.png`, Buffer.from(result.data,'base64'));
};
const check = async (expression: string, label: string) => {
  const pass = !!await c.ev(expression);
  checks.push({label, pass});
  if (!pass) throw new Error(label);
  console.log(`PASS ${label}`);
};
const size = async (width: number, height: number) => {
  await c.p('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
  await sleep(250);
};
const click = async (selector: string, text: string) => {
  if (!await c.ev(clickText(selector, text))) throw new Error(`Missing ${text}`);
  await sleep(200);
};
// Fit's opener and drafts use native input so the modal's focus-return contract
// is exercised with an actual invoking element, rather than a DOM-only click.
const pointer = async (selector: string) => {
  await c.waitFor(visible(selector));
  // Wait for the responsive inspector's focus transfer before scrolling
  // to a control below the fold. A pending transfer can undo the scroll.
  await c.waitFor(`(() => {
    const e=document.querySelector(${JSON.stringify(selector)});
    e.scrollIntoView({block:'center',behavior:'instant'});
    const r=e.getBoundingClientRect();
    return e.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2));
  })()`);
  const point = await c.ev(`(() => {
    const e=document.querySelector(${JSON.stringify(selector)}), r=e.getBoundingClientRect();
    const x=(Math.max(0,r.left)+Math.min(innerWidth,r.right))/2, y=(Math.max(0,r.top)+Math.min(innerHeight,r.bottom))/2;
    if (!e.contains(document.elementFromPoint(x,y))) throw Error('Fit control is occluded');
    return {x,y};
  })()`);
  await c.p('Input.dispatchMouseEvent',{type:'mousePressed',...point,button:'left',clickCount:1});
  await c.p('Input.dispatchMouseEvent',{type:'mouseReleased',...point,button:'left',clickCount:1});
};
const type = async (selector: string, text: string) => {
  await pointer(selector);
  // Headless Chromium on macOS does not map a raw CDP Command+A to Select All.
  await c.ev('document.activeElement.select()');
  await c.p('Input.insertText',{text});
  await sleep(150);
};
async function fitAcrossBreakpoint(opener: string, field: string, name: string) {
  // Establish distinct wide/compact preferences through real inspector actions.
  await size(390,844);
  await openInspector(c,'Design'); await closeInspector(c);
  await size(1280,800); await openInspector(c,'Design');
  const paint = await c.ev(`JSON.stringify([...document.querySelectorAll('svg.canvas .strands path')].map(e=>e.getAttribute('d')))`);
  await pointer(opener);
  await c.waitFor(visible(field));
  await type(field,'unfinished');
  await c.waitFor(`document.querySelector('#fit-apply').disabled`);
  await c.key('Home','Home',36,8);
  await c.ev(`window.fitRetained={dialog:document.querySelector('#fit-apply').closest('[role=dialog]'),field:document.querySelector(${JSON.stringify(field)}),start:document.activeElement.selectionStart,end:document.activeElement.selectionEnd}`);
  for (const [width,height] of [[390,844],[844,390],[1280,800],[390,844]]) {
    await size(width,height);
    await check(`(() => {
      const d=fitRetained.dialog,e=fitRetained.field,r=d.getBoundingClientRect();
      return d===document.querySelector('#fit-apply').closest('[role=dialog]') && e===document.querySelector(${JSON.stringify(field)}) &&
        !d.closest('#studio-inspector,[hidden],[inert]') && d.getAttribute('aria-modal')==='true' &&
        r.width>0 && r.left>=0 && r.right<=innerWidth+1 && r.top>=0 && r.bottom<=innerHeight+1 &&
        e.value==='unfinished' && document.querySelector('#fit-apply').disabled &&
        d.querySelector('[role=alert]').textContent.trim().length>0 && document.activeElement===e &&
        e.selectionStart===fitRetained.start && e.selectionEnd===fitRetained.end &&
        !!document.querySelector('[data-testid=canvas-wrap]').closest('[inert]');
    })()`, `${name} ${width}×${height}: same modal/draft/selection/focus, invalid Apply and inert canvas`);
    if (width===390) await check(`document.querySelector('#studio-inspector').hidden`, `${name}: compact inspector stays closed behind Fit`);
  }
  await shot(`${name}-across-breakpoint`);
  await c.key('Tab','Tab',9);
  await check(`fitRetained.dialog.contains(document.activeElement)`, `${name}: Tab stays in Fit after resize`);
  await c.key('Tab','Tab',9,8);
  await check(`document.activeElement===fitRetained.field`, `${name}: Shift+Tab returns to the retained draft`);
  await c.key('Escape','Escape',27);
  await c.waitFor(`!document.querySelector('#fit-apply') && document.activeElement.matches('[data-testid=canvas-wrap]')`);
  await check(`!document.querySelector('[data-testid=canvas-wrap]').closest('[inert]') && JSON.stringify([...document.querySelectorAll('svg.canvas .strands path')].map(e=>e.getAttribute('d')))===${JSON.stringify(paint)}`, `${name}: dismissal restores canvas focus without committing the draft`);
  await size(1280,800);
  await pointer(opener); await c.waitFor(visible(field));
  await check(`document.querySelector(${JSON.stringify(field)}).value!=='unfinished'`, `${name}: dismissed draft does not leak into a new Fit`);
  await c.key('Escape','Escape',27);
  await c.waitFor(`!document.querySelector('#fit-apply') && document.activeElement.matches(${JSON.stringify(opener)})`);
  await check(`document.activeElement.matches(${JSON.stringify(opener)})`, `${name}: dismissal restores a visible opener`);
}
try {
  await c.p('Runtime.enable');
  await size(1280, 800);
  await c.navigate(target.url);
  await c.startDocument();
  for (const [width, height] of [[1280,800], [390,844], [844,390]]) {
    await size(width, height);
    await openInspector(c, 'Design');
    await click('#open-fit-field', 'Fit to field');
    await c.waitFor(`document.querySelector('#fit-apply')`);
    await shot(`fit-${width}-${height}`);
    await check(`(() => {
      const d=document.querySelector('#fit-apply').closest('[role=dialog]'), r=d.getBoundingClientRect();
      const h=d.querySelector('.modal-header').getBoundingClientRect(), f=d.querySelector('.modal-footer').getBoundingClientRect();
      return d.getAttribute('aria-modal')==='true' && r.width>0 && r.left>=0 && r.right<=innerWidth+1 && r.top>=0 && r.bottom<=innerHeight+1 && h.top>=r.top && f.bottom<=r.bottom && d.scrollWidth<=d.clientWidth+1;
    })()`, `Fit header and actions remain in viewport at ${width}×${height}`);
    if (width !== 844) {
      await c.key('Escape','Escape',27);
      await c.waitFor(`!document.querySelector('#fit-apply')`);
    }
  }
  await c.ev(setInput('#fit-w', 'invalid'));
  await c.waitFor(`document.querySelector('#fit-apply')?.disabled`);
  await check(`document.querySelector('#fit-apply').closest('[role=dialog]').querySelector('[role=alert]')?.textContent.trim().length>0`, 'Invalid Fit dimensions explain why Apply is disabled');
  await c.ev(setInput('#fit-w', '300'));
  await c.waitFor(`document.querySelector('#fit-apply')?.disabled===false`);
  await c.ev(`document.querySelector('#fit-apply').focus()`);
  await c.key('Tab','Tab',9);
  await check(`document.querySelector('#fit-apply').closest('[role=dialog]').contains(document.activeElement)`, 'Fit traps forward Tab at its actions');
  await c.key('Tab','Tab',9,8);
  await check(`document.activeElement.id==='fit-apply'`, 'Fit traps backward Tab at its first control');
  await c.ev(`document.querySelector('#fit-w').focus()`);
  await c.key('Escape','Escape',27); await sleep(150);
  await check(`!document.querySelector('#fit-apply')`, 'Escape from a Fit input dismisses the dialog');

  // Every corner, then a touch-sized menu taller than the canvas. Wheel must
  // scroll the menu without panning the underlying Design.
  await size(1280, 800);
  let scrolledMenus = 0;
  for (const touch of [false, true]) {
    await c.p('Emulation.setTouchEmulationEnabled', {enabled:touch, maxTouchPoints:5});
    if (touch) {
      // Selection adds Copy/Cut. A short visual viewport then forces a real
      // overflow case rather than letting the wheel assertion pass vacuously.
      await size(844,300);
      await closeInspector(c);
      await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
      await c.key('a','KeyA',65,2);
    }
    for (const [right,bottom] of [[false,false],[true,false],[false,true],[true,true]]) {
      await c.ev(`document.querySelector('[data-testid=canvas-wrap]').scrollIntoView({block:'nearest'})`);
      await sleep(150);
      const [x,y] = await c.ev(`(() => { const e=document.querySelector('[data-testid=canvas-wrap]'); const r=e.getBoundingClientRect(), work=document.querySelector('.studio-work').getBoundingClientRect(); return [${right} ? Math.min(innerWidth,r.right,work.right)-12 : Math.max(0,r.left,work.left)+12, ${bottom} ? Math.min(innerHeight,r.bottom,work.bottom)-12 : Math.max(0,r.top,work.top)+12]; })()`);
      if (!await c.ev(`document.elementFromPoint(${x},${y})?.closest('[data-testid=canvas-wrap]') != null`)) {
        console.error('Pointer diagnostics:', await c.ev(`({x:${x},y:${y},hit:document.elementFromPoint(${x},${y})?.outerHTML,canvas:document.querySelector('[data-testid=canvas-wrap]').getBoundingClientRect().toJSON()})`));
      }
      await check(`document.elementFromPoint(${x},${y})?.closest('[data-testid=canvas-wrap]') != null`, `Context-menu pointer reaches canvas (${right},${bottom}, touch=${touch})`);
      await c.p('Input.dispatchMouseEvent',{type:'mousePressed',x,y,button:'right',buttons:2,clickCount:1});
      await c.p('Input.dispatchMouseEvent',{type:'mouseReleased',x,y,button:'right',buttons:0,clickCount:1});
      await c.waitFor(`document.querySelector('[data-testid=context-menu]')`); await sleep(150);
      await shot(`menu-${right}-${bottom}-touch-${touch}`);
      await check(`document.activeElement===document.querySelector('[data-testid=context-menu] [role=menuitem]')`, 'Menu focuses its first action');
      await check(`(() => {
        const m=document.querySelector('[data-testid=context-menu]'), r=m.getBoundingClientRect(), p=m.offsetParent.getBoundingClientRect();
        return r.width>0 && r.height>0 && r.left>=Math.max(0,p.left) && r.right<=Math.min(innerWidth,p.right)+1 && r.top>=Math.max(0,p.top) && r.bottom<=Math.min(innerHeight,p.bottom)+1 && m.scrollWidth<=m.clientWidth+1;
      })()`, `Menu stays inside canvas (${right},${bottom}, touch=${touch})`);
      await c.key('End','End',35);
      await sleep(100);
      await check(`(() => { const m=document.querySelector('[data-testid=context-menu]'), a=document.activeElement.getBoundingClientRect(), r=m.getBoundingClientRect(); return m.contains(document.activeElement) && a.top>=r.top && a.bottom<=r.bottom; })()`, 'End reveals the last menu action');
      const viewBox = await c.ev(`document.querySelector('svg.canvas').getAttribute('viewBox')`);
      const scrollTop = await c.ev(`document.querySelector('[data-testid=context-menu]').scrollTop`);
      const [mx,my] = await c.ev(`(() => {const r=document.querySelector('[data-testid=context-menu]').getBoundingClientRect(); return [r.left+r.width/2,r.top+r.height/2];})()`);
      await c.p('Input.dispatchMouseEvent',{type:'mouseWheel',x:mx,y:my,deltaX:0,deltaY:-120});
      await sleep(100);
      await check(`document.querySelector('svg.canvas').getAttribute('viewBox')===${JSON.stringify(viewBox)}`, 'Menu wheel leaves canvas position unchanged');
      if (scrollTop > 0) {
        await check(`document.querySelector('[data-testid=context-menu]').scrollTop<${scrollTop}`, 'Wheel scrolls an overflowing menu');
        scrolledMenus++;
      }
      await c.key('Escape','Escape',27); await sleep(100);
      await check(`!document.querySelector('[data-testid=context-menu]') && document.activeElement.matches('[data-testid=canvas-wrap]')`, 'Menu Escape restores canvas focus');
    }
  }
  if (!scrolledMenus) throw new Error('No overflowing context menu exercised');
  await c.key('F10','F10',121,8);
  await c.waitFor(`document.querySelector('[data-testid=context-menu]')`);
  await c.key('Tab','Tab',9); await sleep(100);
  await check(`!document.querySelector('[data-testid=context-menu]') && document.activeElement.matches('[data-testid=canvas-wrap]')`, 'Tab dismisses the keyboard menu to its invoking context');

  await c.p('Emulation.setTouchEmulationEnabled',{enabled:false});
  await size(1280,800);
  await openInspector(c,'Style');
  await c.ev(`(() => { const e=document.querySelector('#style-palette'); e.value='custom'; e.dispatchEvent(new Event('change',{bubbles:true})); })()`);
  await c.waitFor(`document.querySelector('#style-palette-hex-0')`);
  for (const touch of [false,true]) {
    await c.p('Emulation.setTouchEmulationEnabled',{enabled:touch,maxTouchPoints:5});
    await c.ev(`document.querySelector('.style-palette-editor').style.width='220px'`); await sleep(150);
    await check(`(() => {
      const row=document.querySelector('.style-palette-row'), inputs=row.querySelector('.style-palette-inputs').getBoundingClientRect(), a=row.querySelector('.style-palette-actions').getBoundingClientRect();
      return a.top>=inputs.bottom && row.scrollWidth<=row.clientWidth+1 && row.querySelector('.style-palette-hex').getBoundingClientRect().width>=100;
    })()`, `Narrow palette retains a readable hex field (touch=${touch})`);
  }
  await c.ev(`document.querySelector('.style-palette-editor').style.removeProperty('width')`);
  await size(390,844);
  await check(`(() => { const h=document.querySelector('.studio-tool-hint'); return h.checkVisibility() && h.scrollHeight<=h.clientHeight+1; })()`, 'Mobile retains readable tool guidance');
  await shot('mobile-guidance');
  await c.key('n','KeyN',78,2); await c.waitFor(visible('[data-testid=creation-source]'));
  await click('[data-testid=creation-source]','Polar');
  await check(`(() => { const h=document.querySelector('#creation-source-guidance'); return h.checkVisibility() && h.textContent.trim()===document.querySelector('[data-testid=creation-source][aria-pressed=true] small').textContent.trim(); })()`, 'Mobile retains selected Source guidance');
  await clickControl(c,'[data-testid=doc-modal] [data-testid=close]');
  await fitAcrossBreakpoint('#open-fit-field','#fit-w','fit-field');
  // Both callers formerly mounted Fit inside the responsive inspector.
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
  await c.key('n','KeyN',78,process.platform==='darwin'?4:2);
  await c.waitFor(visible('[data-testid=creation-source]'));
  await click('[data-testid=creation-source]','Border');
  await pointer('#new-create');
  await c.waitFor(`!document.querySelector('#new-create') || [...document.querySelectorAll('[role=dialog] button')].some(e=>e.textContent.trim()==='Don’t save' && !e.closest('[hidden],[inert]') && e.checkVisibility({checkVisibilityCSS:true,checkOpacity:true}))`);
  if (await c.ev(`!!document.querySelector('#new-create')`)) await click('[role=dialog] button','Don’t save');
  await c.waitFor(`!document.querySelector('#new-create') && document.querySelector('#open-fit-length')`);
  await fitAcrossBreakpoint('#open-fit-length','#fit-target','fit-length');
  if (c.exceptions.length) throw new Error(c.exceptions.join('\n'));
  console.log('PASS no browser exceptions');
} catch (error) {
  await shot('failure');
  console.error('Layout:', await c.ev(`(() => {
    const box=e=>({tag:e.tagName,id:e.id,classes:e.className,rect:e.getBoundingClientRect().toJSON(),clientWidth:e.clientWidth,scrollWidth:e.scrollWidth});
    return [...document.querySelectorAll('[role=dialog], .modal-header, .modal-body, .modal-footer')].map(box);
  })()`));
  throw error;
} finally {
  await Bun.write(`${tmp}/visual-polish-report.json`, JSON.stringify({checks,exceptions:c.exceptions},null,2));
  c.close(); target.stop();
}
