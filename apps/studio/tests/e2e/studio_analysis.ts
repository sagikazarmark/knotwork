// Retained inspector controls and on-demand construction playback.
// Performance budgets remain in perf.ts --strict; this checks the controls
// whose lifetime must survive gating expensive hidden consumers.
import { e2eTmp, Cdp, Report, clickControl, defaultPublicDir, openInspector, serveStatic, setDisclosure, setInput, sleep } from "./lib.ts";

const srv = serveStatic(process.argv[2] ?? defaultPublicDir(), Number(process.env.E2E_PORT ?? 19891));
const c = await Cdp.launch({ port: Number(process.env.E2E_DEVTOOLS_PORT ?? 19892), profile: `${e2eTmp}/studio-analysis-profile` });
const report = new Report();
const player = '[data-testid=playback]';
try {
  await c.p("Runtime.enable");
  await c.p("Page.enable");
  await c.navigate(srv.url);
  await c.startDocument();
  await c.waitFor(`document.querySelector('[data-testid=canvas-wrap] svg .strands path')`);

  await report.check("Style draft and control identity survive Analysis navigation", async () => {
    await openInspector(c, "Style");
    await c.ev(`window.__width = document.querySelector('#style-width'); __width.focus(); __width.select()`);
    await c.p("Input.insertText", { text: "invalid quantity" });
    await c.waitFor(`__width.getAttribute('aria-invalid') === 'true'`);
    await openInspector(c, "Analysis");
    await openInspector(c, "Style");
    return c.ev(`document.querySelector('#style-width') === __width && __width.value === 'invalid quantity' && __width.getAttribute('aria-invalid') === 'true'`);
  });

  await report.check("Explain maths survives inactive Analysis; facts refresh on return", async () => {
    await openInspector(c, "Analysis");
    if (!await c.ev(`document.querySelectorAll('#studio-analysis-panel [data-fact="fact-validity-alternating"]').length === 1 &&
      !document.querySelector('#studio-analysis-panel [data-fact="fact-strands-plait"]')`)) return false;
    await clickControl(c, '#studio-analysis-panel input[type=checkbox]');
    await c.waitFor(`document.querySelector('#studio-analysis-panel [data-fact="fact-strands-plait"]')`);
    if (!await c.ev(`document.querySelector('#studio-analysis-panel [data-fact="fact-strands-plait"]').textContent.includes('gcd(2, 3) = 1 strand')`)) return false;
    await openInspector(c, "Design");
    await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
    await c.key("Enter", "Enter", 13, 0, "\r");
    await openInspector(c, "Analysis");
    await c.waitFor(`document.querySelector('#studio-analysis-panel [data-fact]')`);
    await c.waitFor(`document.querySelector('#studio-analysis-panel [data-fact=fact-strands-observed]')?.textContent.includes('1 Break the plait')`);
    return c.ev(`document.querySelector('#studio-analysis-panel input[type=checkbox]').checked && !!document.querySelector('#studio-analysis-panel [data-validity]')`);
  });

  await report.check("Playback keeps its DOM across inspector navigation and controller across close/reopen", async () => {
    await clickControl(c, "#toolbar-playback");
    await c.waitFor(`document.querySelector('${player} [data-testid=playback-stage] path')`);
    await c.waitFor(`document.activeElement.matches('[data-testid=playback-stage]')`);
    await c.ev(`window.__player = document.querySelector('${player}')`);
    for (let i = 0; i < 3; i++) await c.key("ArrowRight", "ArrowRight", 39);
    await c.waitFor(`document.querySelector('${player}').dataset.step === '4'`);
    await clickControl(c, `${player} label:last-of-type input[type=checkbox]`);
    await c.ev(`document.querySelector('${player} select').focus()`);
    await c.key("End", "End", 35);
    await c.key("Enter", "Enter", 13, 0, "\r");
    const settings = await c.ev(`JSON.stringify([document.querySelector('${player} select').value, ...[...document.querySelectorAll('${player} input[type=checkbox]')].map(e=>e.checked)])`);
    await openInspector(c, "Style");
    if (!await c.ev(`document.querySelector('${player}') === __player && __player.dataset.step === '4'`)) return false;
    await openInspector(c, "Analysis");
    await clickControl(c, "#toolbar-playback");
    await c.waitFor(`!document.querySelector('${player}')`);
    await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
    await c.key("Enter", "Enter", 13, 0, "\r");
    await sleep(100);
    await clickControl(c, "#toolbar-playback");
    await c.waitFor(`document.querySelector('${player} [data-testid=playback-stage] path')`);
    // Open intentionally starts at step 1 (PlaybackAction::Open); preferences
    // survive. Category navigation above must preserve the current step/DOM.
    return c.ev(`document.querySelectorAll('${player}').length === 1 && document.querySelector('${player}').dataset.step === '1' && document.querySelector('${player}') !== __player && JSON.stringify([document.querySelector('${player} select').value, ...[...document.querySelectorAll('${player} input[type=checkbox]')].map(e=>e.checked)]) === ${JSON.stringify(settings)}`);
  });
  await report.check("Style geometry warnings refresh when the retained category is revealed", async () => {
    await c.key("Escape", "Escape", 27);
    await c.waitFor(`!document.querySelector('${player}') && document.activeElement.id === 'toolbar-playback'`);
    await openInspector(c, "Style");
    await c.ev(setInput("#style-gap", "5"));
    await setDisclosure(c, "#studio-stroke-section > summary");
    await c.waitFor(`document.querySelector('#style-panel [data-testid=hint-gap-overlap]')`);
    await openInspector(c, "Design");
    await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus()`);
    await c.key("Enter", "Enter", 13, 0, "\r");
    await openInspector(c, "Style");
    await c.waitFor(`document.querySelector('#style-panel [data-testid=hint-gap-overlap]')`);
    await c.ev(setInput("#style-gap", "0.1"));
    await c.waitFor(`!document.querySelector('#style-panel [data-testid=hint-gap-overlap]')`);
    return true;
  });
  await report.check("no browser exceptions", async () => c.exceptions.length === 0 || Promise.reject(c.exceptions.join("\n")));
} finally {
  c.close();
  srv.stop();
}
process.exit(report.print() ? 0 : 1);
