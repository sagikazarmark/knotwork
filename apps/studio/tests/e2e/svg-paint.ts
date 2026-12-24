// Browser paint regression for sorted SVG spreads, including pattern defs.
// bun svg-paint.ts [<release public dir>]
import { e2eTmp, Cdp, defaultPublicDir, openInspector, serveStatic, setDisclosure, sleep } from './lib.ts';

const server = serveStatic(process.argv[2] ?? defaultPublicDir(), 9697);
const c = await Cdp.launch({port: 9698, profile: `${e2eTmp}/svg-paint-chrome`});
const root = '[data-testid=canvas-wrap] svg.canvas';
const snapshot = `JSON.stringify([...document.querySelectorAll('${root} path')].map(p =>
  ['d','fill','fill-opacity','fill-rule','stroke','stroke-opacity','stroke-width','stroke-linecap','stroke-linejoin','stroke-miterlimit','stroke-dasharray','opacity']
  .map(a => p.getAttribute(a))))`;
async function check(expression: string, label: string) {
  if (!await c.ev(expression)) throw Error(label);
  console.log('PASS ' + label);
}
async function choose(id: string, value: string) {
  await c.ev(`(() => { const e=document.getElementById(${JSON.stringify(id)});
    if (!e.checkVisibility()) throw Error('hidden control');
    e.value=${JSON.stringify(value)}; e.dispatchEvent(new Event('change',{bubbles:true})); })()`);
  await sleep(350);
  await c.waitFor(`!document.querySelector('[data-testid=canvas-wrap].updating')`);
}
try {
  await c.p('Runtime.enable'); await c.p('Page.enable');
  await c.navigate(server.url); await c.startDocument();
  await c.waitFor(`document.querySelector('${root} .strands path')`);
  console.log('build', await c.ev(`document.querySelector('meta[name=knot-build]').content`));
  await openInspector(c, 'Style');
  await setDisclosure(c, '#studio-effects-section > summary');
  await check(`document.querySelector('#style-effects').getAttribute('role') === 'group' && !!document.querySelector('#style-effects').getAttribute('aria-label')`, 'Effects has a labelled group');
  const plain = await c.ev(snapshot);
  const validPaint = `(() => {
    const paths=[...document.querySelectorAll('${root} .strands path, ${root} pattern path')];
    return paths.length > 0 && paths.every(p => {
      const stroke=p.getAttribute('stroke'), fill=p.getAttribute('fill');
      return fill !== null && (fill !== 'none' || !!stroke) &&
        (!stroke || (Number(p.getAttribute('stroke-width')) > 0 &&
          ['butt','round'].includes(p.getAttribute('stroke-linecap')) &&
          ['round','miter'].includes(p.getAttribute('stroke-linejoin')))) &&
        (!fill || !fill.startsWith('url(') || !!document.querySelector('${root} ' + fill.slice(4,-1))) &&
        (!stroke || !stroke.startsWith('url(') || !!document.querySelector('${root} ' + stroke.slice(4,-1)));
    });
  })()`;
  await check(validPaint, 'plain paths carry complete paint attributes');
  await choose('style-bevel', 'strong'); await choose('style-depth', 'soft');
  await check(validPaint, 'Bevel and 3D paths carry complete paint attributes');
  await check(`${snapshot} !== ${JSON.stringify(plain)}`, 'Bevel and 3D change rendered geometry/paint');
  await choose('style-ribbon-pattern', 'hatch'); await choose('style-region-pattern', 'dots');
  await check(`!!document.querySelector('${root} pattern#pattern-ribbon path') && !!document.querySelector('${root} pattern#pattern-region path')`, 'both pattern definitions contain paths');
  await check(validPaint, 'pattern references resolve and definition paths carry complete paint');
  for (const [id, value] of [['style-ribbon-pattern','off'], ['style-region-pattern','off'], ['style-bevel','off'], ['style-depth','off']]) await choose(id, value);
  await check(`${snapshot} === ${JSON.stringify(plain)}`, 'removing effects restores every original path geometry and paint attribute');
  await check(`!document.querySelector('${root} pattern#pattern-ribbon, ${root} pattern#pattern-region')`, 'removing effects removes their pattern definitions');
  if (c.exceptions.length) throw Error(c.exceptions.join('\n'));
  console.log('PASS no browser exceptions');
} finally { c.close(); server.stop(); }
