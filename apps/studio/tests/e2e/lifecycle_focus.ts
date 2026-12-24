// Production lifecycle SSR fixtures arrive from the ignored Rust browser test:
// CHROME=... cargo test -p knotwork-studio --no-default-features --features tokio/rt \
//   --lib persistence_modal_browser_focus -- --ignored
import { readFileSync } from "fs";
import { e2eTmp, Cdp, sleep } from "./lib";

const fixtures = JSON.parse(await Bun.stdin.text());
const source = readFileSync(new URL("../../src/ui/a11y.rs", import.meta.url), "utf8");
const script = source.split('pub const A11Y_JS: &str = r#"')[1].split('"#;')[0];
const c = await Cdp.launch({ port: 9473, profile: `${e2eTmp}/lifecycle-focus`, extra: ["--no-sandbox"] });
function assert(ok: unknown, message: string) { if (!ok) throw new Error(message); }
try {
  await c.p("Runtime.enable");
  for (const fixture of fixtures) {
    await c.navigate("about:blank");
    await c.ev(`document.body.innerHTML = ${JSON.stringify(fixture.origin)}`);
    await c.ev(`(() => { ${script} })()`);
    await sleep(60);
    await c.ev(`window.origin = document.querySelector('[role=dialog]');
      window.draft = origin.querySelector('textarea, input:not([readonly])');
      if (draft) { draft.value = 'retained user draft'; draft.focus(); }
      window.opener = document.activeElement;
      const parsed = new DOMParser().parseFromString(${JSON.stringify(fixture.failed)}, 'text/html');
      window.error = parsed.querySelector('[data-testid=persistence-error]').closest('.modal');
      document.body.append(error);`);
    await sleep(60);
    assert(await c.ev(`error.contains(document.activeElement) && document.activeElement.textContent === 'Close'`),
      "safe Close focus must enter the error modal");
    assert(await c.ev(`!!origin.closest('[inert]') && !error.closest('[inert]')`),
      "error actions must be reachable while the retained origin is inert");
    await c.key("Tab", "Tab", 9);
    assert(await c.ev(`error.contains(document.activeElement) && document.activeElement.textContent === 'Retry'`),
      "Tab from Close must reach Retry");
    for (const label of ["Retry", "Save As…"]) {
      const exists = await c.ev(`[...error.querySelectorAll('button')].some(b => b.textContent === ${JSON.stringify(label)})`);
      if (!exists) continue;
      await c.ev(`window.clicked = false;
        window.action = [...error.querySelectorAll('button')].find(b => b.textContent === ${JSON.stringify(label)});
        action.addEventListener('click', () => window.clicked = true); action.focus();`);
      await c.key("Enter", "Enter", 13, 0, "\r");
      assert(await c.ev(`clicked && !action.closest('[inert]')`), `${label} must activate by keyboard`);
    }
    await c.ev(`error.querySelector('[autofocus]').focus();`);
    for (let i = 0; i < 8; i++) {
      await c.key("Tab", "Tab", 9, i < 4 ? 0 : 8);
      assert(await c.ev(`error.contains(document.activeElement)`), "Tab/Shift+Tab must stay inside the error");
    }
    await c.ev(`error.remove()`);
    await sleep(60);
    assert(await c.ev(`!origin.closest('[inert]') && origin.contains(document.activeElement)`),
      "removing error must restore origin focus");
    assert(await c.ev(`!draft || (draft.value === 'retained user draft' && document.activeElement === opener)`),
      "origin draft and its focus must survive error dismissal");
    const footer = await c.ev(`!!origin.querySelector('.modal-body') && !!origin.querySelector('.modal-footer')`);
    assert(footer, "origin dialog must use the header/body/footer contract");
    console.log("PASS lifecycle persistence error focus, inert isolation, keyboard actions and retained draft");
  }
  assert(c.exceptions.length === 0, c.exceptions.join("\n"));
} finally { c.close(); }
