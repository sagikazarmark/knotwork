// Service worker protocol regressions complementary to the two-build browser gate.
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const template = readFileSync(new URL('../public/sw.js', import.meta.url), 'utf8');
const origin = 'https://knot.test/';
const a = 'aaaaaaaaaaaaaaaa', b = 'bbbbbbbbbbbbbbbb', c = 'cccccccccccccccc';
const cacheName = (id: string) => `knot-%2F-${id}`;

function harness() {
  const data = new Map<string, Map<string, Response>>();
  let network = true;
  let fail = '';
  let tick = 0;
  const clients = new Map<string, any>();
  const key = (r: any) => typeof r === 'string' ? r : r.url;
  const fetcher = async (r: any) => {
    if (!network || key(r).includes(fail || 'never-fail')) throw Error('offline/missing');
    return new Response(key(r));
  };
  const caches = {
    keys: async () => [...data.keys()],
    delete: async (name: string) => data.delete(name),
    open: async (name: string) => {
      if (!data.has(name)) data.set(name, new Map());
      const entries = data.get(name)!;
      return {
        put: async (r: any, v: Response) => { entries.set(key(r), v.clone()); },
        match: async (r: any) => entries.get(key(r))?.clone(),
        keys: async () => [...entries.keys()].map(url => new Request(url)),
        delete: async (r: any) => entries.delete(key(r)),
        addAll: async (rs: Request[]) => {
          const fetched = await Promise.all(rs.map(fetcher));
          rs.forEach((r, i) => entries.set(r.url, fetched[i]));
        },
      };
    },
    match: async (r: any, opts: any) => data.get(opts.cacheName)?.get(key(r))?.clone(),
  };
  function worker(id: string) {
    const handlers: Record<string, (event: any) => void> = {};
    runInNewContext(template.replace('"dev"; // @@BUILD_ID@@', `"${id}"; // @@BUILD_ID@@`)
      .replace('[]; // @@PRECACHE@@', JSON.stringify(['index.html', `assets/${id}.wasm`]) + '; // @@PRECACHE@@'), {
      URL, Request, Response, Set, Promise, JSON, Date: { now: () => ++tick }, caches, fetch: fetcher,
      self: { registration: { scope: origin }, clients: { matchAll: async () => [...clients.values()], claim: async () => {} },
        skipWaiting: async () => {}, addEventListener: (name: string, fn: any) => { handlers[name] = fn; } },
    });
    return async (event: string, props: any = {}) => {
      let pending: Promise<any> = Promise.resolve();
      handlers[event]({ ...props, waitUntil: (p: Promise<any>) => { pending = p; }, respondWith: (p: Promise<any>) => { pending = p; } });
      return await pending;
    };
  }
  const tab = (id: string) => { const t = { id, url: origin, postMessage() {} }; clients.set(id, t); return t; };
  const message = (source: any, type: string, build?: string) => ({ source, data: { type, build } });
  return { worker, data, clients, tab, message, offline: () => { network = false; }, fail: (path: string) => { fail = path; } };
}

test('old lazy bytes served after activation and worker restart; collected only after last old tab closes', async () => {
  const h = harness(), old = h.tab('old'), current = h.tab('current');
  const wa = h.worker(a);
  await wa('install'); await wa('activate');
  await wa('message', h.message(old, 'CLIENT_BUILD', a));
  await wa('message', h.message(current, 'CLIENT_BUILD', a));
  const wb = h.worker(b);
  await wb('install'); await wb('activate');
  await wb('message', h.message(current, 'CLIENT_BUILD', b));
  h.offline();
  const restarted = h.worker(b);
  await restarted('message', h.message(current, 'COLLECT'));
  const response = await restarted('fetch', { request: new Request(`${origin}assets/${a}.wasm?cache-bust=1`) });
  expect(await response.text()).toBe(`${origin}assets/${a}.wasm`);
  h.clients.delete('old');
  await restarted('message', h.message(current, 'COLLECT'));
  expect(h.data.has(cacheName(a))).toBe(false);
  expect(h.data.has(cacheName(b))).toBe(true);
});

test('unknown tabs retain old caches; installing generation survives active worker collection', async () => {
  const h = harness(), tab = h.tab('old');
  const wa = h.worker(a); await wa('install'); await wa('activate');
  const wb = h.worker(b); await wb('install'); await wb('activate');
  await wb('message', h.message(tab, 'COLLECT'));
  expect(h.data.has(cacheName(a))).toBe(true);
  await wb('message', h.message(tab, 'CLIENT_BUILD', b));
  const wc = h.worker(c); await wc('install');
  await wb('message', h.message(tab, 'COLLECT'));
  expect(h.data.has(cacheName(c))).toBe(true);
  await wc('activate');
  await wc('message', h.message(tab, 'CLIENT_BUILD', c));
  await wb('message', h.message(tab, 'COLLECT'));
  expect(h.data.has(cacheName(c))).toBe(true);
});

test('failed install removes partial generation without disturbing active cache', async () => {
  const h = harness();
  const wa = h.worker(a); await wa('install'); await wa('activate');
  h.fail(b);
  await expect(h.worker(b)('install')).rejects.toThrow();
  expect(h.data.has(cacheName(b))).toBe(false);
  expect(h.data.has(cacheName(a))).toBe(true);
});

test('active worker lease replies preserve a waiting update offer', async () => {
  const rust = readFileSync(new URL('../src/ui/pwa.rs', import.meta.url), 'utf8');
  const registration = rust.match(/pub const REGISTER_JS: &str = r#"([\s\S]*?)"#;/)![1];
  const handlers: Record<string, (event: any) => void> = {};
  const sent: string[] = [];
  const controller = { postMessage() {} };
  const reg: any = { waiting: {}, installing: null, addEventListener() {} };
  const sw = { controller, register: async () => reg, ready: Promise.resolve(reg),
    addEventListener: (name: string, fn: any) => { handlers[name] = fn; } };
  const page: any = { isSecureContext: true, addEventListener() {} };
  runInNewContext(`(async () => { ${registration} })()`, {
    window: page, navigator: { serviceWorker: sw }, document: { querySelector: () => ({ content: a }) },
    dioxus: { send: (s: string) => sent.push(s) }, setTimeout() {}, setInterval() {},
  });
  await Bun.sleep(0);
  handlers.message({ source: controller, data: { type: 'BUILD_STATUS', build: a, ready: true } });
  expect(sent.at(-1)).toBe('waiting');
  reg.waiting = null;
  handlers.message({ source: controller, data: { type: 'BUILD_STATUS', build: a, ready: true } });
  expect(sent.at(-1)).toBe('current');
  handlers.message({ source: controller, data: { type: 'BUILD_STATUS', build: b, ready: true } });
  expect(sent.at(-1)).toBe('waiting');
});
