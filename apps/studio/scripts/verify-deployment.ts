// Read-only check of the two published origins against the promoted release.json.
// Run with Bun. Optional origins let the same check run against a staging pair.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { extname } from 'node:path';
import { brotliDecompressSync } from 'node:zlib';

const args = process.argv.slice(2);
const cloudflare = args.includes('--cloudflare');
const [manifest, site = 'https://knotwork.cc', editor = 'https://studio.knotwork.cc'] = args.filter(arg => arg !== '--cloudflare');
assert.ok(manifest, 'verify-deployment.ts <release.json> [site-origin editor-origin] [--cloudflare]');
assert.notEqual(new URL(site).origin, new URL(editor).origin, 'The PWA needs its own origin');
const release = await Bun.file(manifest).json();
assert.ok(release.application === 'knotwork-studio' && release.dirty === false && release.build && release.sha);
assert.ok(release.files['sw.js'] && release.site_files['first-knot.pdf'], 'Incomplete release manifest');
const types: Record<string, string[]> = {
  '.html': ['text/html'], '.css': ['text/css'], '.js': ['text/javascript', 'application/javascript'],
  '.wasm': ['application/wasm'], '.webmanifest': ['application/manifest+json', 'application/json'],
  '.knot': ['application/vnd.knot+json'], '.svg': ['image/svg+xml'], '.pdf': ['application/pdf'],
  '.png': ['image/png'], '.ttf': ['font/ttf', 'application/x-font-ttf'],
};

async function check(origin: string, files: Record<string, string>, routes: string[]) {
  assert.ok(files['index.html'], `Missing manifest for ${origin}`);
  const targets = new Map(Object.entries(files));
  for (const route of routes) targets.set(route, files['index.html']);
  for (const [path, hash] of targets) {
    if (path.endsWith('.br') || path.endsWith('.gz')) continue; // negotiated, not navigable
    // The font filename contains literal brackets. Request the same encoded
    // path as studio.css rather than triggering a canonical URL redirect.
    const url = new URL('/' + path.split('/').map(encodeURIComponent).join('/'), origin);
    const response = await fetch(url, {
      headers: { 'Accept-Encoding': 'identity' }, redirect: 'error', signal: AbortSignal.timeout(30000),
    });
    assert.equal(response.status, 200, `${url}: HTTP ${response.status}`);
    const mime = response.headers.get('content-type')?.split(';')[0].trim();
    const allowed = types[extname(path) || '.html'];
    if (allowed) assert.ok(mime && allowed.includes(mime), `${url}: unexpected Content-Type ${mime}`);
    const cache = response.headers.get('cache-control') ?? '';
    if (path.startsWith('assets/')) {
      assert.match(cache, /\bimmutable\b/i, `${url}: hashed asset is not immutable`);
    } else if (origin === site || routes.includes(path) || ['sw.js', 'index.html', 'manifest.webmanifest'].includes(path)) {
      assert.match(cache, /\b(?:no-cache|no-store|max-age=0)\b/i, `${url}: stale updates possible`);
    }
    const bytes = await response.arrayBuffer();
    assert.equal(createHash('sha256').update(new Uint8Array(bytes)).digest('hex'), hash, `${url}: release bytes differ`);
    // A correct identity response can mask a stale precompressed module. Ask
    // for the same URL with Brotli and compare decoded content, allowing the
    // CDN to choose its own compression level.
    if (files[path + '.br']) {
      const encoded = await fetch(url, {
        headers: { 'Accept-Encoding': 'br' }, decompress: false, redirect: 'error', signal: AbortSignal.timeout(30000),
      });
      assert.equal(encoded.status, 200, `${url}: Brotli request failed`);
      // Workers Static Assets compresses at the edge and may choose identity
      // (e.g. small files). Check those bytes too. Other hosts must serve .br.
      const encoding = encoded.headers.get('content-encoding') ?? 'identity';
      if (!cloudflare || encoding !== 'identity') assert.equal(encoding, 'br', `${url}: Brotli not served`);
      assert.equal(encoded.headers.get('content-type'), response.headers.get('content-type'), `${url}: Brotli MIME differs`);
      const body = new Uint8Array(await encoded.arrayBuffer());
      const decoded = encoding === 'br' ? brotliDecompressSync(body) : body;
      assert.equal(createHash('sha256').update(decoded).digest('hex'), hash, `${url}: stale Brotli response`);
    }
  }
  const missing = await fetch(new URL('/assets/missing-knot-asset.wasm', origin), {
    redirect: 'error', signal: AbortSignal.timeout(15000),
  });
  assert.equal(missing.status, 404, `${origin}: missing assets must return 404`);
  assert.doesNotMatch(missing.headers.get('cache-control') ?? '', /\bimmutable\b/i, `${origin}: immutable 404`);
  console.log(`PASS ${origin}: release files, encodings, routes, MIME and cache headers`);
}

await check(site, release.site_files, ['']);
await check(editor, release.files, ['', 'help', 'learn', 'templates', 'new', 'packs', 'print', 'export', 'settings', 'worksheet']);
console.log(`Verified ${release.build} (${release.sha})`);
