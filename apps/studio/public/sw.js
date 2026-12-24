// Release template filled by examples/pwa_precache.rs. All app bytes are
// precached; no cross-origin requests or runtime content caching.
const BUILD_ID = "dev"; // @@BUILD_ID@@
const PRECACHE = []; // @@PRECACHE@@

const scope = new URL(self.registration.scope);
const url = (p) => new URL(p, scope).href;
const PREFIX = `knot-${encodeURIComponent(scope.pathname)}-`;
const CACHE = `${PREFIX}${BUILD_ID}`;
const META = `${PREFIX}clients`;
const INDEX = url("index.html");
const PRECACHED = new Set(PRECACHE.map(url));
const NETWORK_FIRST = new Set([url(""), INDEX, url("manifest.webmanifest")]);
const record = (id) => url(`.sw-clients/${id}`);
// Serialize registration and collection: a GC snapshot must not erase a
// concurrently arriving tab's lease. Leases survive worker suspension.
let work = Promise.resolve();
const serial = (fn) => (work = work.catch(() => {}).then(fn));

async function collect() {
  const meta = await caches.open(META);
  const clients = (await self.clients.matchAll({ type: "window", includeUncontrolled: true }))
    .filter((c) => c.url.startsWith(scope.href));
  const live = new Set(clients.map((c) => c.id));
  const keep = new Set([CACHE]);
  let unknown = false;
  for (const client of clients) {
    const lease = await meta.match(record(client.id));
    if (lease) keep.add(PREFIX + await lease.text());
    else unknown = true; // Loading, frozen, or an older app: never guess its build.
    client.postMessage({ type: "BUILD_QUERY", build: BUILD_ID });
  }
  for (const request of await meta.keys()) {
    if (request.url.includes("/.sw-clients/") && !live.has(request.url.split("/").pop()))
      await meta.delete(request);
  }
  if (unknown) return;
  const own = await meta.match(url(`.sw-activated/${BUILD_ID}`));
  if (!own) return;
  const activated = (await own.json()).at;
  // Only activated generations are eligible. An installing/waiting worker's
  // complete precache must survive GC by the still-active older worker.
  for (const request of await meta.keys()) {
    if (!request.url.includes("/.sw-activated/")) continue;
    const { name, at } = await (await meta.match(request)).json();
    // A retiring worker can finish a pending collection after a new one
    // activates. Never let it collect a newer generation (or a timestamp tie).
    if (!keep.has(name) && at < activated) {
      await caches.delete(name);
      await meta.delete(request);
    }
  }
}

self.addEventListener("install", (event) => {
  event.waitUntil((async () => {
    const existed = (await caches.keys()).includes(CACHE);
    try {
      const cache = await caches.open(CACHE);
      await cache.addAll(PRECACHE.map((p) => new Request(url(p), { cache: "reload" })));
    } catch (error) {
      if (!existed) await caches.delete(CACHE);
      throw error;
    }
  })());
});

self.addEventListener("activate", (event) => {
  event.waitUntil(serial(async () => {
    const meta = await caches.open(META);
    await meta.put(url(`.sw-activated/${BUILD_ID}`), new Response(JSON.stringify({ name: CACHE, at: Date.now() })));
    await self.clients.claim();
    await collect();
  }));
});

self.addEventListener("message", (event) => {
  if (!event.source || !event.source.url.startsWith(scope.href)) return;
  if (event.data?.type === "SKIP_WAITING") event.waitUntil(self.skipWaiting());
  if (event.data?.type === "CLIENT_BUILD" && /^[a-f0-9]{16}$/.test(event.data.build)) {
    event.waitUntil(serial(async () => {
      const meta = await caches.open(META);
      await meta.put(record(event.source.id), new Response(event.data.build));
      // Do not query again here (query/reply would form a message loop).
      event.source.postMessage({ type: "BUILD_STATUS", build: BUILD_ID,
        ready: (await caches.keys()).includes(PREFIX + event.data.build) });
    }));
  }
  if (event.data?.type === "COLLECT") event.waitUntil(serial(collect));
});

async function networkFirst(request, fallback) {
  try {
    const response = await fetch(request);
    if (response.ok) return response;
    return (await caches.match(fallback, { cacheName: CACHE })) || response;
  } catch (error) {
    const cached = await caches.match(fallback, { cacheName: CACHE });
    if (cached) return cached;
    throw error;
  }
}

async function immutable(request, key) {
  const current = await caches.match(key, { cacheName: CACHE });
  if (current) return current;
  // An old tab can first load a lazy wasm module *after* another tab updates.
  // Match the exact immutable URL across generations, never the old index.
  for (const name of await caches.keys()) {
    // Legacy releases used knot-<id> without a scope prefix. Retain and
    // serve these too: their tabs cannot report a build lease yet.
    if (name === META || name === CACHE || !(name.startsWith(PREFIX) || /^knot-[a-f0-9]{16}$/.test(name))) continue;
    const cached = await caches.match(key, { cacheName: name });
    if (cached) return cached;
  }
  return fetch(request);
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || PRECACHE.length === 0) return;
  const target = new URL(request.url);
  if (target.origin !== scope.origin || !target.href.startsWith(scope.href)) return;
  target.hash = "";
  target.search = "";
  if (request.mode === "navigate") {
    event.respondWith(networkFirst(request, INDEX));
  } else if (NETWORK_FIRST.has(target.href)) {
    event.respondWith(networkFirst(request, target.href));
  } else if (target.href.startsWith(url("assets/"))) {
    event.respondWith(immutable(request, target.href));
  } else if (PRECACHED.has(target.href)) {
    event.respondWith(caches.match(target.href, { cacheName: CACHE }).then((r) => r || fetch(request)));
  }
});
