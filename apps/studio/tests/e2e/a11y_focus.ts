// Real Chromium contract for accessibility scheduling and modal/inspector focus.
// No build needed: bun apps/studio/tests/e2e/a11y_focus.ts
import { readFileSync } from 'fs';
import { e2eTmp, Cdp, Report, sleep } from './lib';

const source = readFileSync(new URL('../../src/ui/a11y.rs', import.meta.url), 'utf8');
const script = source.split('pub const A11Y_JS: &str = r#"')[1].split('"#;')[0];
const c = await Cdp.launch({port: 9475, profile: `${e2eTmp}/a11y-focus`});
const report = new Report();
const settle = () => sleep(80);
const active = (id: string) => c.ev(`document.activeElement.id === ${JSON.stringify(id)}`);
const key = async (name: string, modifiers = 0) => {
  await c.key(name, name, name === 'Tab' ? 9 : 27, modifiers); await settle();
};
async function fixture() {
  await c.navigate('about:blank');
  await c.ev(`document.head.innerHTML = '<style>.gone {display:none} @media(max-width:600px) {#studio-inspector,.wide {display:none}}</style>';
    document.body.innerHTML = '<main id="shell"><button id="opener" data-inspector-open="panel">Inspector</button><button id="outside">Outside</button><div tabindex="0" data-testid="canvas-wrap" id="canvas">Canvas</div><aside id="studio-inspector"><button data-inspector-close id="close">Close</button><section id="panel"><input id="draft"><div id="content"></div></section></aside><details class="studio-dropdown" data-studio-menu="true" id="menu"><summary id="trigger">Menu</summary><div role="menu"><button id="command">Command</button></div></details></main><div id="announcer-polite" role="status"></div><div id="pre-inert" inert><button>Unavailable</button></div>';
    document.getElementById('opener').onclick = () => document.getElementById('studio-inspector').hidden = false;
    document.getElementById('close').onclick = () => document.getElementById('studio-inspector').hidden = true;
    window.mount = (id, parent = document.body) => {
      const d = document.createElement('div'); d.id = id; d.className = 'modal';
      d.innerHTML = '<div role="dialog" aria-modal="true" aria-label="'+id+'"><div style="display:none"><button autofocus>Hidden route</button></div><details><summary id="'+id+'-summary">Options</summary><details open><summary>Nested</summary><button id="'+id+'-hidden">Closed ancestor</button></details></details><button id="'+id+'-first">First</button><button id="'+id+'-last" class="wide">Last</button></div>';
      d.onkeydown = e => {if(e.key === 'Escape') { e.stopPropagation(); d.remove(); }};
      parent.append(d); return d;
    };
    window.reads = [];
    const record = el => reads.push({id:el.id, isolated:document.getElementById('shell').inert,
      locked:document.documentElement.classList.contains('knot-modal-open')});
    const visibility = Element.prototype.checkVisibility;
    Element.prototype.checkVisibility = function(...args) { record(this); return visibility.apply(this,args); };
    const rects = Element.prototype.getClientRects;
    Element.prototype.getClientRects = function(...args) { record(this); return rects.apply(this,args); };
    new Function(${JSON.stringify(script)})();`);
  await settle();
}
try {
  await c.p('Runtime.enable');
  await fixture();
  await report.check('toolbar replacement batches visibility reads before tabindex writes across toolbars', async () => {
    // Capture this mutation batch before an independent window resize can
    // start a second, valid toolbar visibility pass.
    const events = await c.ev(`(async () => {const roveEvents=[];
      const visibility=Element.prototype.checkVisibility, set=Element.prototype.setAttribute;
      Element.prototype.checkVisibility=function(...args){roveEvents.push('read');return visibility.apply(this,args)};
      Element.prototype.setAttribute=function(name,value){if(name==='tabindex')roveEvents.push('write');return set.call(this,name,value)};
      document.getElementById('shell').insertAdjacentHTML('beforeend',
        '<div role="toolbar"><button id="first-a">A</button><button id="first-b">B</button></div><div role="toolbar"><button id="second-a">C</button><button id="second-b">D</button></div>');
      await Promise.resolve();
      Element.prototype.checkVisibility=visibility;
      Element.prototype.setAttribute=set;
      return roveEvents;})()`);
    if (!events.includes('write') || events.lastIndexOf('read') > events.indexOf('write')) throw new Error(JSON.stringify(events));
    return c.ev(`['first-a','second-a'].every(id=>document.getElementById(id).tabIndex===0) && ['first-b','second-b'].every(id=>document.getElementById(id).tabIndex===-1)`);
  });
  for (const attribute of ['hidden', 'inert']) {
    await fixture();
    await report.check(`${attribute}: hiding the toolbar Tab stop makes its visible sibling keyboard reachable`, async () => {
      await c.ev(`document.getElementById('shell').insertAdjacentHTML('beforeend',
        '<button id="before-rail">Before rail</button><div role="toolbar"><button id="tool-a" tabindex="0">A</button><button id="tool-b" tabindex="-1">B</button></div>')`);
      await settle();
      await c.ev(`document.getElementById('tool-a').focus(); document.getElementById('tool-a').${attribute} = true`);
      await settle();
      if (!await c.ev(`document.getElementById('tool-b').tabIndex === 0`)) {
        throw new Error('visible toolbar B retained tabindex=-1 after A became ' + attribute);
      }
      await c.ev(`document.getElementById('before-rail').focus()`);
      await key('Tab');
      return active('tool-b');
    });
    await fixture();
    await report.check(`${attribute}: hiding the focused modal control immediately repairs visible focus`, async () => {
      await c.ev(`document.getElementById('outside').focus(); mount('one')`); await settle();
      await c.ev(`document.getElementById('one-first').focus(); document.getElementById('one-first').${attribute} = true`);
      await settle();
      // Assert before any keyboard event can repair focus through the Tab trap.
      if (!await active('one-summary')) {
        throw new Error('modal focus was not repaired: ' + await c.ev('document.activeElement.outerHTML'));
      }
      if (!await c.ev(`document.activeElement.checkVisibility({visibilityProperty:true}) && !document.activeElement.closest('[hidden], [inert]')`)) return false;
      await key('Tab', 8); if (!await active('one-last')) return false;
      await key('Escape'); return active('outside');
    });
    await fixture();
    await report.check(`${attribute}: content and own-attribute churn under an excluded ancestor stays scan-free`, async () => {
      await c.ev(`document.getElementById('shell').insertAdjacentHTML('beforeend',
        '<div ${attribute}><div role="toolbar"><button id="excluded-control">Excluded</button><div id="excluded-content"></div></div></div>')`);
      await settle();
      await c.ev(`document.getElementById('outside').focus(); reads=[];
        document.getElementById('excluded-control').${attribute} = true;
        document.getElementById('excluded-control').disabled = true;
        document.getElementById('excluded-content').append(document.createElement('button'))`);
      await settle();
      const reads = await c.ev('window.reads');
      if (reads.length) throw new Error('excluded churn caused visibility reads: ' + JSON.stringify(reads));
      return active('outside');
    });
  }
  await fixture();
  await report.check('visible inspector content churn performs no visibility reads or focus movement', async () => {
    await c.ev(`document.getElementById('outside').focus(); reads=[];
      document.getElementById('content').innerHTML = '<button disabled>Busy</button><details><summary>Section</summary><input></details>';
      document.getElementById('draft').disabled = true;`);
    await settle();
    await c.ev(`document.getElementById('content').append(document.createElement('input'));
      document.getElementById('draft').disabled = false;
      document.getElementById('studio-inspector').hidden = false;`);
    await settle();
    const reads = await c.ev('window.reads');
    if (reads.length) throw new Error(JSON.stringify(reads));
    return active('outside');
  });
  await fixture();
  await report.check('modal isolation and scroll lock precede visibility reads; closed details and display:none controls are excluded', async () => {
    await c.ev(`document.getElementById('outside').focus(); reads=[]; mount('one')`);
    await settle();
    const reads = await c.ev('window.reads');
    if (!reads.length || reads.some((r: any) => !r.isolated || !r.locked)) throw new Error(JSON.stringify(reads));
    if (!await active('one-summary')) return false;
    await key('Tab', 8); if (!await active('one-last')) return false;
    await key('Tab'); if (!await active('one-summary')) return false;
    return c.ev(`!document.getElementById('announcer-polite').inert && document.getElementById('pre-inert').inert`);
  });
  await report.check('nested inline modal isolates its siblings, restores draft, then original opener', async () => {
    await c.ev(`document.getElementById('one-first').focus();
      const wrapper = mount('two', document.querySelector('#one [role=dialog]'));
      const inline = wrapper.firstElementChild; inline.id = 'two'; inline.onkeydown = wrapper.onkeydown;
      wrapper.replaceWith(inline);
      inline.onkeydown = e => { if (e.key === 'Escape') { e.stopPropagation(); inline.remove(); } };`);
    await settle();
    if (!await active('two-summary') || !await c.ev(`document.getElementById('one-first').inert`)) return false;
    await key('Escape'); if (!await active('one-first') || !await c.ev(`document.documentElement.classList.contains('knot-modal-open')`)) return false;
    await key('Escape');
    return await active('outside') && await c.ev(`!document.documentElement.classList.contains('knot-modal-open') && !document.getElementById('shell').inert && document.getElementById('pre-inert').inert`);
  });
  await fixture();
  await report.check('closing an entire nested stack returns to the shell opener', async () => {
    await c.ev(`document.getElementById('outside').focus(); mount('one')`); await settle();
    await c.ev(`document.getElementById('one-first').focus(); mount('two', document.querySelector('#one [role=dialog]'))`); await settle();
    await c.ev(`document.getElementById('one').remove()`); await settle();
    return active('outside');
  });
  await fixture();
  await report.check('CSS-hidden, native closed and hidden-ancestor modals never take focus or retain isolation', async () => {
    await c.ev(`document.getElementById('outside').focus(); mount('one');`); await settle();
    await c.ev(`const holder = document.createElement('div'); holder.hidden = true; document.body.append(holder); mount('hidden', holder);
      const css = mount('css'); css.classList.add('gone');
      document.body.insertAdjacentHTML('beforeend', '<dialog role="dialog" aria-modal="true" id="native"><button id="native-button">Native</button></dialog>');`);
    await settle();
    if (!await active('one-summary')) return false;
    await c.ev(`document.getElementById('css').classList.remove('gone')`); await settle();
    if (!await active('css-summary')) return false;
    await c.ev(`document.getElementById('css').style.display = 'none'`); await settle();
    if (!await active('one-summary')) return false;
    await c.ev(`document.getElementById('native').show()`); await settle();
    if (!await active('native-button')) return false;
    await c.ev(`document.getElementById('native').close()`); await settle();
    if (!await active('one-summary')) return false;
    await key('Escape');
    return await active('outside') && await c.ev(`!document.getElementById('shell').inert`);
  });
  await fixture();
  await report.check('a CSS-hidden modal alone preserves the exact menu item and isolates nothing', async () => {
    await c.ev(`document.getElementById('menu').open = true; document.getElementById('command').focus();
      mount('hidden-only').classList.add('gone')`); await settle();
    return await active('command') && await c.ev(`!document.getElementById('shell').inert && !document.documentElement.classList.contains('knot-modal-open')`);
  });
  await fixture();
  await report.check('background siblings mounted during a modal are isolated synchronously', async () => {
    await c.ev(`document.getElementById('outside').focus(); mount('one')`); await settle();
    await c.ev(`document.body.insertAdjacentHTML('beforeend', '<button id="late">Late shell control</button>')`);
    await settle();
    if (!await c.ev(`document.getElementById('late').inert`)) return false;
    await key('Escape');
    return await active('outside') && await c.ev(`!document.getElementById('late').inert`);
  });
  await fixture();
  await report.check('route replacement preserves opener and busy body focus stays trapped both directions', async () => {
    await c.ev(`document.getElementById('outside').focus(); mount('one')`); await settle();
    await c.ev(`document.getElementById('one').remove(); mount('replacement')`); await settle();
    if (!await active('replacement-summary')) return false;
    await c.ev(`document.getElementById('replacement-summary').focus(); document.getElementById('replacement-summary').remove()`); await settle();
    await key('Tab', 8); if (!await active('replacement-last')) return false;
    await key('Tab'); if (!await active('replacement-first')) return false;
    await key('Escape'); return active('outside');
  });
  await fixture();
  await report.check('disabled busy entry and empty modal recover body focus and keep Escape reachable', async () => {
    await c.ev(`document.getElementById('outside').focus(); mount('one')`); await settle();
    await c.ev(`document.getElementById('one-first').focus(); document.getElementById('one-first').disabled = true`); await settle();
    if (!await active('one-summary')) return false;
    await c.ev(`document.querySelector('#one [role=dialog]').replaceChildren()`); await settle();
    if (!await c.ev(`document.activeElement.matches('#one [role=dialog]')`)) return false;
    await key('Tab'); await key('Tab', 8);
    if (!await c.ev(`document.activeElement.matches('#one [role=dialog]')`)) return false;
    await key('Escape'); return active('outside');
  });
  await fixture();
  await report.check('visibility fallback skips nested closed details and display:none route controls', async () => {
    await c.ev(`Element.prototype.checkVisibility = undefined; document.getElementById('outside').focus(); mount('one')`); await settle();
    if (!await active('one-summary')) return false;
    await key('Tab'); if (!await active('one-first')) return false;
    await key('Escape'); return active('outside');
  });
  await fixture();
  await report.check('responsive inspector close restores lost/body focus but never steals menu focus', async () => {
    await c.ev(`document.getElementById('opener').click()`); await settle();
    if (!await active('draft')) return false;
    await c.p('Emulation.setDeviceMetricsOverride', {width:500,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    if (!await active('opener')) return false;
    await c.p('Emulation.setDeviceMetricsOverride', {width:1000,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    await c.ev(`document.getElementById('opener').click()`); await settle();
    await c.ev(`document.activeElement.blur()`);
    await c.p('Emulation.setDeviceMetricsOverride', {width:500,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    if (!await active('opener')) return false;
    await c.p('Emulation.setDeviceMetricsOverride', {width:1000,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    await c.ev(`document.getElementById('trigger').focus(); document.getElementById('menu').open = true;`); await settle();
    await c.p('Emulation.setDeviceMetricsOverride', {width:500,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    if (!await active('trigger')) return false;
    await c.p('Emulation.setDeviceMetricsOverride', {width:1000,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    return active('trigger');
  });
  await fixture();
  await report.check('responsive modal focus repairs hidden controls and retains Tab wrapping', async () => {
    await c.ev(`document.getElementById('outside').focus(); mount('one')`); await settle();
    await c.ev(`document.getElementById('one-last').focus()`);
    await c.p('Emulation.setDeviceMetricsOverride', {width:500,height:800,deviceScaleFactor:1,mobile:false}); await settle();
    if (!await c.ev(`document.querySelector('#one [role=dialog]').contains(document.activeElement) && document.activeElement.checkVisibility({visibilityProperty:true})`)) return false;
    await key('Tab', 8); if (!await active('one-first')) return false;
    await key('Tab'); if (!await active('one-summary')) return false;
    await key('Escape'); return active('outside');
  });
  await report.check('no runtime errors', async () => {if(c.exceptions.length) throw new Error(c.exceptions.join('\n')); return true;});
} finally { c.close(); }
if (!report.print()) process.exitCode = 1;
