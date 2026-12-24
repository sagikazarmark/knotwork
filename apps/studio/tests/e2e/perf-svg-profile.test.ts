import { expect, test } from 'bun:test';
import { e2eTmp, Cdp } from './lib.ts';
import { installSvgProfile } from './perf-svg-profile.ts';

test('SVG diagnostics cannot run as a strict timing gate', async () => {
  const proc = Bun.spawn(['bun', `${import.meta.dir}/perf-small.ts`, '--svg-profile', '--strict'], {stderr: 'pipe', stdout: 'pipe'});
  const error = await new Response(proc.stderr).text();
  expect(await proc.exited).toBe(1);
  expect(error).toContain('diagnostic probes cannot be combined with --strict');
});

test('real SVG calls: values, namespaces, connectivity, detached initialization and object identity', async () => {
  const c = await Cdp.launch({port: 9698, profile: `${e2eTmp}/svg-counter-test`});
  try {
    const result = await c.ev(`(() => {
      document.body.innerHTML = '<div data-testid="canvas-wrap"><svg class="canvas" xmlns="http://www.w3.org/2000/svg"><path id="same" d="M0 0"/><path id="removed"/></svg></div>';
      const svg = document.querySelector('svg'), retained = svg.firstChild, removed = svg.lastChild;
      const profile = (${installSvgProfile.toString()})();
      profile.begin();
      retained.setAttribute('d', 'M0 0');
      retained.setAttribute('d', 'M1 1');
      retained.removeAttribute('missing');
      retained.setAttributeNS('urn:test', 't:paint', 'red');
      retained.setAttributeNS('urn:test', 't:paint', 'red');
      retained.setAttributeNS('urn:test', 'u:paint', 'red'); // Chrome preserves the existing prefix
      retained.removeAttributeNS('urn:test', 'paint');
      retained.removeAttributeNS('urn:test', 'paint');
      const fresh = document.createElementNS(svg.namespaceURI, 'path');
      fresh.setAttribute('id', 'removed'); // same id is NOT retained identity
      fresh.setAttribute('d', 'M2 2');
      svg.replaceChild(fresh, removed);
      retained.remove(); retained.setAttribute('d', 'M1 1'); svg.append(retained);
      const transient = document.createElementNS(svg.namespaceURI, 'path');
      transient.setAttribute('d', 'M3 3'); svg.append(transient); transient.remove();
      const outside = document.createElementNS(svg.namespaceURI, 'path');
      outside.setAttribute('d', 'M4 4');
      const result = profile.end();
      profile.begin();
      fresh.setAttribute('d', 'M2 2');
      const second = profile.end(); profile.restore();
      return { result, second };
    })()`);
    expect(result.result.nodes).toEqual({before: 2, after: 2, retained: 1, new: 1, removed: 1, transient: 1});
    expect(result.result.canvasPaths).toMatchObject({calls: 12, changed: 6, unchanged: 6, connected: 8, detached: 4, detachedLaterInserted: 3});
    expect(result.result.allSvgPaths.calls).toBe(13);
    expect(result.result.canvasPaths.rows.filter((r: any) => r.method.endsWith('NS')).reduce((n: number, r: any) => n + r.calls, 0)).toBe(5);
    expect(result.second.nodes).toEqual({before: 2, after: 2, retained: 2, new: 0, removed: 0, transient: 0});
    expect(result.second.canvasPaths).toMatchObject({calls: 1, changed: 0, unchanged: 1, connected: 1, detached: 0});
  } finally { c.close(); }
}, 20000);

test('transient paths retain historical canvas membership after their emptied parent is removed synchronously', async () => {
  const c = await Cdp.launch({port: 9699, profile: `${e2eTmp}/svg-counter-transient-test`});
  try {
    const result = await c.ev(`(() => {
      document.body.innerHTML = '<div data-testid="canvas-wrap"><svg class="canvas" xmlns="http://www.w3.org/2000/svg"></svg></div>';
      const svg = document.querySelector('svg');
      const profile = (${installSvgProfile.toString()})();
      profile.begin();
      const group = document.createElementNS(svg.namespaceURI, 'g');
      svg.append(group);
      const path = document.createElementNS(svg.namespaceURI, 'path');
      path.setAttribute('d', 'M0 0');
      group.append(path);
      path.remove();
      group.remove();
      const result = profile.end(); profile.restore();
      return result;
    })()`);
    expect(result.nodes).toEqual({before: 0, after: 0, retained: 0, new: 0, removed: 0, transient: 1});
    expect(result.canvasPaths).toEqual({calls: 1, changed: 1, unchanged: 0, connected: 0, detached: 1,
      detachedLaterInserted: 1, rows: [{method: 'setAttribute', attribute: '[null,"d"]',
        connection: 'detached', change: 'changed', ownership: 'transient', calls: 1}]});
    expect(result.allSvgPaths).toEqual(result.canvasPaths);
  } finally { c.close(); }
}, 20000);
