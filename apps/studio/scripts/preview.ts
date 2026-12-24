// Preview the two release origins together before DNS or deployment.
import { join } from 'node:path';
import { defaultPublicDir, serveStatic } from '../tests/e2e/lib';

const publicDir = process.argv[2] ?? defaultPublicDir();
const siteDir = join(import.meta.dir, '../../../site');
if (!await Bun.file(join(publicDir, 'sw.js')).exists()) {
  throw new Error('Build the editor first: just build-web');
}
const editor = serveStatic(publicDir, 8818);
const site = serveStatic(siteDir, 8819);
// Only rewrite the in-memory preview. Keep the PWA on its own origin so
// installing or updating it cannot take over navigation on the landing page.
site.override.set('/index.html', async () => {
  const page = await Bun.file(join(siteDir, 'index.html')).text();
  return page.replaceAll('https://studio.knotwork.cc/', `${editor.url}/`);
});
console.log(`Knotwork Studio preview: ${site.url}/\nEditor: ${editor.url}/`);
