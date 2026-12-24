// Surface effects in the editor: the Style panel's
// Effects section — Ribbon pattern, Background pattern, Bevel, 3D look —
// draws on the canvas, the canvas carries the `<pattern>` defs its paints
// refer to, undo restores the plain Style; screenshots.
//
// Usage: bun effects.ts [<dx public dir>]   (README.md)

import { mkdirSync, writeFileSync } from "fs";
import { e2eTmp as TMP, Cdp, Report, defaultPublicDir, openInspector, serveStatic, setDisclosure, sleep, visible } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const PORT = Number(process.env.E2E_PORT ?? 9671);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9672);
const OUT = `${TMP}/effects`;
mkdirSync(OUT, { recursive: true });

const srv = serveStatic(DIR, PORT);
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/effects-profile` });
const report = new Report();
await c.p("Runtime.enable");
await c.p("Page.enable");
await c.p("Emulation.setDeviceMetricsOverride", { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });

async function shot(name: string): Promise<string> {
  const r = await c.p("Page.captureScreenshot", { format: "png" });
  const path = `${OUT}/${name}.png`;
  writeFileSync(path, Buffer.from(r.data, "base64"));
  return path;
}

/** Picks `value` in the `<select id=…>` like a user. */
const choose = (id: string, value: string) =>
  `(() => { const s = document.querySelector('#${id}'); if (!s || !${visible('#' + id)}) return false;
    s.scrollIntoView({ block: 'nearest' }); s.value = ${JSON.stringify(value)};
    s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`;

await report.check("loads the Editor with the labelled Effects section and visible controls", async () => {
  await c.navigate(srv.url + "/");
  await c.startDocument();
  await c.waitFor(`!!document.querySelector('[data-testid=canvas-wrap] svg .strands path')`, 30000);
  console.log('build', await c.ev(`document.querySelector('meta[name=knot-build]').content`));
  await openInspector(c, 'Style');
  await setDisclosure(c, '#studio-effects-section > summary');
  await c.waitFor(visible('#style-effects'), 10000);
  await setDisclosure(c, 'summary[aria-controls="view-options"]');
  await c.waitFor(visible('#view-select'), 5000);
  if (!(await c.ev(choose('view-select', 'finished')))) return false;
  await c.waitFor(`document.querySelector('#view-select')?.value === 'finished'`, 5000);
  await setDisclosure(c, 'summary[aria-controls="view-options"]', false);
  return await c.ev(`(() => {
    const heading = document.querySelector('#studio-effects-section > summary > span');
    const group = document.querySelector('#style-effects');
    const controls = ['style-ribbon-pattern','style-region-pattern','style-bevel','style-depth'];
    return ${visible('#studio-effects-section > summary > span')} && heading.textContent.trim() === 'Effects'
      && ${visible('#style-effects')} && group.getAttribute('role') === 'group'
      && group.getAttribute('aria-label') === heading.textContent.trim()
      && controls.every(id => {
        const control = group.querySelector('select#' + id);
        return !!control && control.checkVisibility({checkVisibilityCSS:true, checkOpacity:true})
          && !control.disabled && control.options.length > 1;
      });
  })()`);
});

await report.check("Bevel Strong and 3D look draw toned bands", async () => {
  const before = await c.ev(`document.querySelectorAll('[data-testid=canvas-wrap] svg .strands path').length`);
  if (!(await c.ev(choose("style-bevel", "strong")))) return false;
  if (!(await c.ev(choose("style-depth", "soft")))) return false;
  await c.waitFor(`document.querySelectorAll('[data-testid=canvas-wrap] svg .strands path').length > ${before}`, 15000);
  const after = await c.ev(`document.querySelectorAll('[data-testid=canvas-wrap] svg .strands path').length`);
  return `${before} → ${after} paths; ${await shot("bevel-depth")}`;
});

await report.check("Ribbon hatch and Background dots: the canvas defines the patterns", async () => {
  await c.ev(choose("style-ribbon-pattern", "hatch"));
  await c.ev(choose("style-region-pattern", "dots"));
  await c.waitFor(`!!document.querySelector('[data-testid=canvas-wrap] svg pattern#pattern-ribbon') && !!document.querySelector('[data-testid=canvas-wrap] svg pattern#pattern-region')`, 15000);
  const uses = await c.ev(`[...document.querySelectorAll('[data-testid=canvas-wrap] svg path')].filter(p => (p.getAttribute('stroke') || p.getAttribute('fill') || '').startsWith('url(#pattern-')).length`);
  const regions = await c.ev(`[...document.querySelectorAll('[data-testid=canvas-wrap] svg path')].filter(p => p.getAttribute('fill') === 'url(#pattern-region)').length`);
  return uses > 0 && regions > 0 ? `${uses} patterned paths (${regions} Regions); ${await shot("patterns")}` : false;
});

await report.check("undo four times: plain again", async () => {
  await c.ev(`document.querySelector('[data-testid=canvas-wrap]').focus(), true`);
  for (let i = 0; i < 4; i++) {
    await c.key("z", "KeyZ", 90, 4 /* meta */ | 2 /* ctrl */);
    await sleep(400);
  }
  await c.waitFor(`!document.querySelector('[data-testid=canvas-wrap] svg pattern#pattern-ribbon')`, 10000);
  return await c.ev(`document.querySelector('#style-bevel').value`);
});

const ok = report.print();
if (c.exceptions.length) console.log("exceptions:", c.exceptions.slice(0, 5));
c.close();
srv.stop();
process.exit(ok && !c.exceptions.length ? 0 : 1);
