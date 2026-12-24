// Focused DOM contract tests for the production script, independent of a web
// build. Run: bun apps/studio/tests/e2e/studio_a11y.ts
import { readFileSync } from "fs";
import { e2eTmp, Cdp, Report, sleep } from "./lib";

const source = readFileSync(new URL("../../src/ui/a11y.rs", import.meta.url), "utf8");
const script = source.split('pub const A11Y_JS: &str = r#"')[1].split('"#;')[0];
const canvasSource = readFileSync(new URL("../../src/ui/canvas.rs", import.meta.url), "utf8");
const wheelScript = canvasSource.split('pub const WHEEL_GUARD_JS: &str = r#"')[1].split('"#;')[0];
const a11yCss = readFileSync(new URL("../../assets/knot-a11y.css", import.meta.url), "utf8");
const playbackSource = readFileSync(new URL("../../src/ui/playback.rs", import.meta.url), "utf8");
const motionScript = playbackSource.split('pub const REDUCED_MOTION_JS: &str = r#"')[1].split('"#;')[0];
const c = await Cdp.launch({ port: 9457, profile: `${e2eTmp}/studio-a11y-profile` });
const report = new Report();
const focus = async (id: string) => c.ev(`document.getElementById('${id}').focus()`);
const active = async (id: string) => c.ev(`document.activeElement.id === '${id}'`);
const expectFocus = async (id: string) => {
  if (!await active(id)) throw new Error(`expected focus ${id}, got ${await c.ev('document.activeElement.outerHTML')}`);
};
const key = async (name: string, vk: number, modifiers = 0) => {
  await c.key(name, name === " " ? "Space" : name, vk, modifiers, name === " " ? " " : name === "Enter" ? "\r" : undefined);
  await sleep(40);
};
try {
  await c.p("Runtime.enable");
  await c.ev(`document.body.innerHTML = ${JSON.stringify(`
    <header data-f6="header">
      <button id="before">Before</button>
      <details class="studio-dropdown" data-studio-menu="true" id="menu">
        <summary id="trigger">Document</summary>
        <ul role="menu"><li><button id="first" role="menuitem">New</button></li>
          <li><button disabled role="menuitem">Disabled</button></li>
          <li><button hidden role="menuitem">Hidden</button></li>
          <li><a href="#settings" id="last">Settings</a></li></ul>
      </details>
      <button id="after">After</button>
      <details class="studio-dropdown" data-studio-menu="true" id="app">
        <summary id="app-trigger">Knotwork Studio</summary><ul role="menu"><li><a href="#destination" id="help">Help</a></li></ul>
      </details>
    </header>
    <div role="toolbar" aria-orientation="vertical" data-f6="tools" id="rail">
      <button id="tool-a">Break</button><button disabled>Disabled</button><button hidden>Hidden</button>
      <button id="tool-b">Pan</button><input id="tool-input"><div contenteditable="true" id="editable">Text</div>
    </div>
    <div data-f6="canvas" data-testid="canvas-wrap" tabindex="0" id="canvas">Canvas</div>
    <button id="opener" data-inspector-open="design">Design</button>
    <aside id="studio-inspector" data-f6="inspector" hidden>
      <button id="close" data-inspector-close>Close</button>
      <div id="design"><input id="draft"><select id="inspector-select"><option>mm</option><option>in</option></select><input id="inspector-quantity" value="12"></div>
      <div hidden id="inactive-category"><button id="hidden-inspector">Hidden category</button></div>
    </aside>
    <footer data-f6="status">
      <details class="studio-dropdown" data-testid="popover" id="options">
        <summary id="options-trigger">View options</summary>
        <input id="option" type="checkbox"><input id="quantity">
        <button data-studio-dismiss id="option-close">Close</button>
      </details>
    </footer>`)};
    window.shellUndo = 0; window.fieldEscape = 0;
    document.body.addEventListener('keydown', e => {
      if ((e.ctrlKey || e.metaKey) && ['z', 'y'].includes(e.key)) window.shellUndo++;
    });
    document.getElementById('quantity').addEventListener('keydown', e => {
      if (e.key === 'Escape') { window.fieldEscape++; e.stopPropagation(); }
    });
    document.getElementById('inspector-quantity').addEventListener('keydown', e => {
      if (e.key === 'Escape') { e.currentTarget.value = '12'; e.stopPropagation(); }
    });
    document.getElementById('opener').onclick = () => setTimeout(() => document.getElementById('studio-inspector').hidden = false, 10);
    document.getElementById('close').onclick = () => document.getElementById('studio-inspector').hidden = true;
    // Rust integration: aside has no Escape handler. A11Y_JS activates the
    // existing data-inspector-close button after field/overlay precedence.
    document.getElementById('first').onclick = () => {
      const dialog = document.createElement('div'); dialog.id = 'modal';
      dialog.setAttribute('role', 'dialog'); dialog.setAttribute('aria-modal', 'true');
      dialog.innerHTML = '<button id="modal-close">Close modal</button><button id="modal-last">Last</button>';
      dialog.onkeydown = e => { if (e.key === 'Escape') { e.stopPropagation(); dialog.remove(); } };
      dialog.onclick = e => { if (e.target.id === 'modal-close' || e.target === dialog) dialog.remove(); };
      document.body.append(dialog);
    };
    new Function(${JSON.stringify(script)})();
    new Function(${JSON.stringify(wheelScript)})();`);

  await report.check("native menu Enter, arrows, Home/End, skipped controls and Escape", async () => {
    await focus("trigger"); await key("Enter", 13);
    if (!await active("first")) return false;
    await key("ArrowDown", 40); if (!await active("last")) return false;
    await key("Home", 36); if (!await active("first")) return false;
    await key("End", 35); if (!await active("last")) return false;
    await key("Escape", 27);
    return await active("trigger") && await c.ev(`!document.getElementById('menu').open`);
  });
  await report.check("Space and Up open; Tab and Shift+Tab leave the command menu", async () => {
    await key(" ", 32); if (!await active("first")) return false;
    await key("Tab", 9); if (!await active("after")) return false;
    await focus("trigger"); await key("ArrowUp", 38); if (!await active("last")) return false;
    await key("Tab", 9, 8);
    return await active("before") && await c.ev(`!document.getElementById('menu').open`);
  });
  await report.check("outside pointer retains its destination and another menu closes the first", async () => {
    await focus("trigger"); await key("Enter", 13);
    await c.ev(`document.getElementById('app-trigger').click()`); await sleep(40);
    if (!await c.ev(`!document.getElementById('menu').open && document.getElementById('app').open`)) return false;
    await c.ev(`const outside = document.getElementById('after'); outside.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true})); outside.focus()`);
    return await active("after") && await c.ev(`!document.getElementById('app').open`);
  });
  await report.check("menu link selection dismisses; command modal traps and restores the visible summary", async () => {
    await focus("app-trigger"); await key("Enter", 13); await expectFocus("help"); await key("Enter", 13);
    if (!await c.ev(`!document.getElementById('app').open`)) throw new Error('App menu stayed open after link activation');
    await focus("trigger"); await key("Enter", 13); await key("Enter", 13);
    await expectFocus("modal-close");
    await key("Tab", 9, 8); await expectFocus("modal-last");
    await key("Tab", 9); await expectFocus("modal-close");
    await key("Escape", 27);
    await expectFocus("trigger");
    return true;
  });
  await report.check("modal backdrop closes and hidden opener falls back to canvas", async () => {
    await focus("trigger"); await key("Enter", 13); await key("Enter", 13);
    await c.ev(`document.getElementById('menu').hidden = true; document.getElementById('modal').click()`);
    await sleep(80);
    const ok = await active("canvas");
    await c.ev(`document.getElementById('menu').hidden = false`);
    return ok;
  });
  await report.check("option editing remains open; field Escape runs before disclosure Escape", async () => {
    await focus("options-trigger"); await key("Enter", 13); await key("Tab", 9);
    if (!await active("option")) return false;
    await key(" ", 32); await key("Tab", 9); await key("Escape", 27);
    if (!await c.ev(`document.getElementById('options').open && window.fieldEscape === 1 && document.getElementById('option').checked`)) return false;
    await focus("option-close"); await key("Escape", 27);
    return await active("options-trigger") && await c.ev(`!document.getElementById('options').open`);
  });
  await report.check("one orientation-aware toolbar and native field/composition guards", async () => {
    await focus("tool-a"); await key("ArrowDown", 40); if (!await active("tool-b")) return false;
    await key("ArrowRight", 39); if (!await active("tool-b")) return false;
    await c.ev(`document.getElementById('rail').setAttribute('aria-orientation', 'horizontal')`);
    await key("ArrowLeft", 37); if (!await active("tool-a")) return false;
    await focus("tool-input"); await key("Home", 36); await key("z", 90, 4);
    if (!await active("tool-input")) return false;
    await focus("editable"); await key("End", 35); await key("z", 90, 4);
    if (!await active("editable")) return false;
    await focus("tool-a");
    await c.ev(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowRight', bubbles:true, isComposing:true}))`);
    return await active("tool-a") && await c.ev(`window.shellUndo === 0`);
  });
  await report.check("native text undo is performed without shell undo", async () => {
    await focus("tool-input");
    await c.p("Input.insertText", { text: "draft" });
    await c.p("Input.dispatchKeyEvent", {
      type: "rawKeyDown", key: "z", code: "KeyZ", windowsVirtualKeyCode: 90,
      modifiers: process.platform === "darwin" ? 4 : 2, commands: ["undo"],
    });
    await c.p("Input.dispatchKeyEvent", { type: "keyUp", key: "z", code: "KeyZ", windowsVirtualKeyCode: 90 });
    return c.ev(`document.getElementById('tool-input').value === '' && window.shellUndo === 0`);
  });
  await report.check("native menu and option form wheel trains do not reach the canvas", async () => {
    return c.ev(`(() => {
      let received = 0;
      const canvas = document.getElementById('canvas');
      canvas.addEventListener('wheel', () => received++);
      document.getElementById('options-trigger').dispatchEvent(new WheelEvent('wheel', {bubbles:true}));
      canvas.dispatchEvent(new WheelEvent('wheel', {bubbles:true}));
      document.getElementById('first').dispatchEvent(new WheelEvent('wheel', {bubbles:true}));
      canvas.dispatchEvent(new WheelEvent('wheel', {bubbles:true}));
      return received === 0;
    })()`);
  });
  await report.check("inspector delayed focus entry, Escape restoration and F6 hidden exclusion", async () => {
    await c.ev(`document.getElementById('opener').click()`); await sleep(80);
    if (!await active("draft")) return false;
    await key("Escape", 27); if (!await active("opener")) return false;
    await focus("canvas"); await key("F6", 117);
    if (!await active("options-trigger")) return false;
    await key("F6", 117); if (!await active("before")) return false;
    await c.ev(`document.getElementById('opener').click()`); await sleep(80);
    await focus("close"); await key("Enter", 13);
    return active("opener");
  });
  await report.check("F6 dismisses options without taking focus back from the inspector", async () => {
    await c.ev(`document.getElementById('opener').click()`); await sleep(80);
    await focus("options-trigger"); await key("Enter", 13);
    if (!await c.ev(`document.getElementById('options').open`)) return false;
    await key("F6", 117, 8); await expectFocus("close");
    if (!await c.ev(`!document.getElementById('options').open`)) return false;
    await key("Tab", 9); await key("Tab", 9); await expectFocus("inspector-select");
    await key("Escape", 27);
    await expectFocus("opener");
    return c.ev(`document.getElementById('studio-inspector').hidden`);
  });
  await report.check("inspector QuantityField-style Escape reverts before inspector close; preventDefault also consumes", async () => {
    await c.ev(`document.getElementById('opener').click()`); await sleep(80);
    await focus("options-trigger"); await key("Enter", 13);
    await key("F6", 117, 8);
    await key("Tab", 9); await key("Tab", 9); await key("Tab", 9);
    await expectFocus("inspector-quantity");
    await c.p("Input.insertText", { text: "invalid draft" });
    await key("Escape", 27);
    if (!await c.ev(`document.getElementById('inspector-quantity').value === '12' && !document.getElementById('options').open && !document.getElementById('studio-inspector').hidden`)) return false;
    await expectFocus("inspector-quantity");
    await c.ev(`document.getElementById('draft').addEventListener('keydown', e => {
      if (e.key === 'Escape') e.preventDefault();
    }, {once: true})`);
    await focus("draft"); await key("Escape", 27);
    if (!await c.ev(`!document.getElementById('options').open && !document.getElementById('studio-inspector').hidden`)) return false;
    await focus("inspector-select"); await key("Escape", 27);
    return active("opener");
  });
  await report.check("modal dropdown Escape precedes modal, which precedes inspector", async () => {
    await c.ev(`document.getElementById('opener').click()`); await sleep(80);
    await focus("trigger"); await key("Enter", 13); await key("Enter", 13);
    await c.ev(`document.getElementById('modal').insertAdjacentHTML('beforeend',
      '<details class="studio-dropdown" id="modal-options"><summary id="modal-options-trigger">Options</summary><select id="modal-select"><option>mm</option></select></details>')`);
    await focus("modal-options-trigger"); await key("Enter", 13); await key("Tab", 9);
    await expectFocus("modal-select"); await key("Escape", 27);
    if (!await c.ev(`!!document.getElementById('modal') && !document.getElementById('modal-options').open && !document.getElementById('studio-inspector').hidden`)) return false;
    await expectFocus("modal-options-trigger"); await key("Escape", 27);
    if (!await c.ev(`!document.getElementById('modal') && !document.getElementById('studio-inspector').hidden`)) return false;
    await focus("close"); await key("Escape", 27);
    return active("opener");
  });
  await report.check("hidden category mutations skip global scans; revealing still restores focus", async () => {
    await c.ev(`window.a11yQueries = 0;
      window.originalQuery = document.querySelectorAll;
      document.querySelectorAll = function (...args) { if (args[0] === '[role=toolbar]') window.a11yQueries++; return window.originalQuery.apply(this, args); };
      document.getElementById('inactive-category').append(document.createElement('button'));
      document.getElementById('hidden-inspector').disabled = true;`);
    await sleep(80);
    const queries = await c.ev(`window.a11yQueries`);
    await c.ev(`document.querySelectorAll = window.originalQuery;
      document.getElementById('hidden-inspector').disabled = false;
      document.getElementById('opener').dataset.inspectorOpen = 'inactive-category';
      document.getElementById('opener').click();`);
    await sleep(80);
    await c.ev(`document.getElementById('inactive-category').hidden = false`); await sleep(80);
    await expectFocus("hidden-inspector");
    await key("Escape", 27);
    await c.ev(`document.getElementById('inactive-category').hidden = true; document.getElementById('opener').dataset.inspectorOpen = 'design'`);
    if (queries !== 0) throw new Error(`hidden updates caused ${queries} document queries`);
    return active("opener");
  });
  await report.check("Layers checkbox labels provide 44px clickable targets and keep accessible names", async () => {
    await c.ev(`const style = document.createElement('style'); style.textContent = ${JSON.stringify(a11yCss)}; document.head.append(style);
      const fixture = document.createElement('div'); fixture.id = 'layers-fixture'; fixture.className = 'shell studio';
      fixture.innerHTML = '<table data-testid="layers-panel"><tbody><tr><th>Construction</th><td><label class="layer-checkbox-target"><input type="checkbox" aria-label="Show Construction"></label></td><td><label class="layer-checkbox-target"><input type="checkbox" aria-label="Lock Construction"></label></td></tr></tbody></table>';
      document.body.append(fixture);`);
    for (const coarse of [false, true]) {
      await c.ev(`document.getElementById('layers-fixture').classList.toggle('coarse', ${coarse})`);
      const targets = await c.ev(`Array.from(document.querySelectorAll('[data-testid=layers-panel] input'), input => {
        const label = input.labels[0], box = label.getBoundingClientRect();
        return {name: input.getAttribute('aria-label'), width: box.width, height: box.height,
          x: box.x + 2, y: box.y + 2, checked: input.checked};
      })`);
      for (const target of targets) {
        if (target.width < 44 || target.height < 44) throw new Error(`${target.name}: ${target.width}×${target.height}`);
        // Hit label padding rather than the smaller checkbox glyph.
        await c.p("Input.dispatchMouseEvent", {type: "mousePressed", x: target.x, y: target.y, button: "left", clickCount: 1});
        await c.p("Input.dispatchMouseEvent", {type: "mouseReleased", x: target.x, y: target.y, button: "left", clickCount: 1});
        if (!await c.ev(`document.querySelector('input[aria-label="${target.name}"]').checked === ${!target.checked}`)) return false;
      }
    }
    await c.p("Accessibility.enable");
    const tree = await c.p("Accessibility.getFullAXTree");
    return ["Show Construction", "Lock Construction"].every(name => tree.nodes.some((node: any) => node.role?.value === "checkbox" && node.name?.value === name));
  });
  await report.check("checked menu roles survive normalization, activation and reopening", async () => {
    await c.ev(`document.body.insertAdjacentHTML('beforeend', '<details class="studio-dropdown" data-studio-menu="true" id="tools-menu"><summary id="tools-trigger">Tools</summary><ul role="menu"><li><button id="sandbox" role="menuitemcheckbox" aria-checked="false">Sandbox</button></li><li><button id="playback-toggle" role="menuitemcheckbox" aria-checked="true">Playback</button></li></ul></details>');
      document.getElementById('sandbox').onclick = e => e.currentTarget.setAttribute('aria-checked', String(e.currentTarget.getAttribute('aria-checked') !== 'true'));`);
    await focus("tools-trigger"); await key("Enter", 13); await expectFocus("sandbox");
    await key(" ", 32);
    if (!await c.ev(`!document.getElementById('tools-menu').open`)) return false;
    await focus("tools-trigger"); await key("Enter", 13); await key("ArrowDown", 40);
    await expectFocus("playback-toggle");
    const tree = await c.p("Accessibility.getFullAXTree");
    const ok = ["Sandbox", "Playback"].every(name => tree.nodes.some((node: any) =>
      node.name?.value === name && node.role?.value === "menuitemcheckbox" &&
      node.properties?.some((p: any) => p.name === "checked" && p.value?.value === "true")));
    await key("Escape", 27);
    return ok;
  });
  await report.check("mixed playback controls use normal Tab; native range keys and checkboxes work", async () => {
    const role = playbackSource.match(/gap-2 mt-2", role: "([^"]+)", aria_label: t\("playback-controls"\)/)?.[1];
    if (role !== "group") throw new Error(`playback role is ${role}`);
    await c.ev(`document.body.insertAdjacentHTML('beforeend', '<div role="${role}" id="playback-controls"><button id="pb-play">Play</button><button id="pb-next">Next</button><input id="pb-range" type="range" min="1" max="8" value="1"><select id="pb-speed"><option>1×</option><option>2×</option></select><label><input id="pb-loop" type="checkbox">Loop</label><label><input id="pb-maths" type="checkbox">Maths</label></div><button id="pb-after">After playback</button>')`);
    await focus("pb-play");
    for (const id of ["pb-next", "pb-range", "pb-speed", "pb-loop", "pb-maths", "pb-after"]) {
      await key("Tab", 9); await expectFocus(id);
      if (id === "pb-range") {
        await key("ArrowRight", 39);
        if (!await c.ev(`document.getElementById('pb-range').value === '2'`)) return false;
      }
      if (id === "pb-loop" || id === "pb-maths") await key(" ", 32);
    }
    for (const id of ["pb-maths", "pb-loop", "pb-speed", "pb-range", "pb-next", "pb-play"]) {
      await key("Tab", 9, 8); await expectFocus(id);
    }
    return c.ev(`document.getElementById('pb-loop').checked && document.getElementById('pb-maths').checked`);
  });
  await report.check("global accessibility script leaves browser zoom shortcuts unprevented", async () => {
    return c.ev(`(() => {
      for (const id of ['before', 'tool-input', 'editable', 'pb-range', 'pb-speed']) {
        for (const key of ['+', '=', '-', '0']) for (const mod of ['ctrlKey', 'metaKey']) {
          const event = new KeyboardEvent('keydown', {key, [mod]:true, bubbles:true, cancelable:true});
          if (!document.getElementById(id).dispatchEvent(event) || event.defaultPrevented) return false;
        }
      }
      return true;
    })()`);
  });
  await report.check("OS reduced motion updates live, replaces subscriptions, and disposes", async () => {
    await c.p("Emulation.setEmulatedMedia", {features: [{name: "prefers-reduced-motion", value: "no-preference"}]});
    await c.ev(`window.motionValues = []; window.dioxus = {send: value => window.motionValues.push(value)}; new Function(${JSON.stringify(motionScript)})();`);
    for (const value of ["reduce", "no-preference"]) {
      await c.p("Emulation.setEmulatedMedia", {features: [{name: "prefers-reduced-motion", value}]});
      await sleep(100);
    }
    if (!await c.ev(`JSON.stringify(window.motionValues) === '[false,true,false]'`)) return false;
    await c.ev(`new Function(${JSON.stringify(motionScript)})(); window.motionValues = [];`);
    await c.p("Emulation.setEmulatedMedia", {features: [{name: "prefers-reduced-motion", value: "reduce"}]});
    await sleep(100);
    if (!await c.ev(`JSON.stringify(window.motionValues) === '[true]'`)) return false;
    await c.ev(`window.__knotMotionDispose();`);
    await c.p("Emulation.setEmulatedMedia", {features: [{name: "prefers-reduced-motion", value: "no-preference"}]});
    await sleep(100);
    return c.ev(`JSON.stringify(window.motionValues) === '[true]'`);
  });
  await report.check("route-modal targets outside shell grow after pen input", async () => {
    await c.ev(`document.body.insertAdjacentHTML('beforeend', '<div role="dialog" aria-label="Route" id="touch-route"><button>Close</button><select><option>A</option></select><input type="text"><input type="range"><details><summary>Options</summary></details><label><input type="checkbox">Include</label></div>');
      document.getElementById('touch-route').dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, pointerType:'pen'}));`);
    return c.ev(`document.documentElement.classList.contains('knot-coarse') && Array.from(document.querySelectorAll('#touch-route button, #touch-route select, #touch-route input:not([type=checkbox]), #touch-route summary, #touch-route label')).every(el => {
      const box = el.getBoundingClientRect(); return box.width >= 44 && box.height >= 44;
    })`);
  });
  await report.check("standalone Settings sibling switch labels have clickable 44px targets", async () => {
    await c.ev(`document.body.insertAdjacentHTML('beforeend', '<section id="settings-targets"><div><input id="settings-hc" class="toggle toggle-sm" type="checkbox"><label for="settings-hc">High contrast</label></div><div><input id="settings-dyslexia" class="toggle toggle-sm" type="checkbox"><label for="settings-dyslexia">Dyslexia</label></div></section>');`);
    for (const id of ["settings-hc", "settings-dyslexia"]) {
      const target = await c.ev(`(() => {
        const label = document.querySelector('label[for="${id}"]');
        label.scrollIntoView({block:'center'});
        const box = label.getBoundingClientRect();
        return {width:box.width, height:box.height, x:box.x + 2, y:box.y + 2};
      })()`);
      if (target.width < 44 || target.height < 44) throw new Error(`${id}: ${target.width}×${target.height}`);
      await c.p("Input.dispatchMouseEvent", {type:"mousePressed", x:target.x, y:target.y, button:"left", clickCount:1});
      await c.p("Input.dispatchMouseEvent", {type:"mouseReleased", x:target.x, y:target.y, button:"left", clickCount:1});
      if (!await c.ev(`document.getElementById('${id}').checked`)) return false;
    }
    return true;
  });
  await report.check("no runtime errors", async () => {
    if (c.exceptions.length) throw new Error(c.exceptions.join("\n"));
    return true;
  });
} finally {
  c.close();
}
if (!report.print()) process.exitCode = 1;
