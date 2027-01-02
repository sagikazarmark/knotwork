// Check the public entry points against the actual split release, on separate
// origins. Use the same pinned Playwright installation as the release browser.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from './fixtures';

type GalleryWindow = Window & { galleryAnnouncements?: string[] };

const root = process.env.SITE_DIR ?? join(import.meta.dirname, '../../../site');
const site = `http://127.0.0.1:${process.env.SITE_PORT ?? '9381'}`;

test('gallery, guides, sharing and tutorial PDF', async ({ page, context, browserName, baseURL }) => {
  const worker = readFileSync(join(import.meta.dirname, '../dist/public/sw.js'), 'utf8');
  const build = worker.match(/const BUILD_ID = "([a-f0-9]{16})"/)?.[1];
  assert.ok(build, 'Missing release build ID');
  assert.ok(baseURL);
  await page.setViewportSize({ width: 1330, height: 840 });
  // Studio announces the copy before it finishes counting Strands. Capture
  // live-region changes from navigation, before a later status can replace it.
  await page.addInitScript(() => {
    if (!location.hash.startsWith('#example=')) return;
    const messages: string[] = [];
    (window as GalleryWindow).galleryAnnouncements = messages;
    const observer = new MutationObserver(() => {
      const text = document.getElementById('announcer-polite')?.textContent?.trim();
      if (text && text !== messages.at(-1)) messages.push(text);
      if (text?.startsWith('Opened a copy of ')) observer.disconnect();
    });
    observer.observe(document, { subtree: true, childList: true, characterData: true });
  });
  // Exercise the browser download path instead of opening a native save dialog.
  await page.addInitScript(() => { Reflect.deleteProperty(window, 'showSaveFilePicker'); });
  page.setDefaultTimeout(20000);
  const editor = 'https://studio.knotwork.cc/';
  await page.goto(site);
  assert.equal(await page.locator('link[rel=canonical]').getAttribute('href'), 'https://knotwork.cc/');
  await page.evaluate(async () => {
    await Promise.all([...document.images].map(img => {
      img.loading = 'eager';
      return img.decode();
    }));
    if (!(await document.fonts.load('18px Atkinson')).length) throw Error('Missing gallery typeface');
  });
  const links = await page.locator('a').evaluateAll(as => as.map(a => a.href));
  for (const link of links) {
    if (link.startsWith(editor)) continue;
    const url = new URL(link);
    assert.equal(url.origin, site);
    assert.ok((await page.request.get(link)).ok(), link);
    if (url.hash) assert.equal(await page.locator(url.hash).count(), 1);
  }
  const editTidepool = page.locator(`a[href="${editor}#example=tidepool"]`);
  for (const [width, height] of [[320, 568], [360, 640], [375, 812], [390, 844], [568, 320], [844, 390], [768, 840], [1280, 720], [1330, 840]]) {
    await page.setViewportSize({ width, height });
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `overflow at ${width}`);
    const toggle = await page.locator('.proof fieldset').boundingBox();
    assert.ok(toggle && toggle.y + toggle.height <= height, `Tidepool switch below the fold at ${width}`);
    const before = await editTidepool.boundingBox();
    assert.ok(before && before.y >= 0 && before.y + before.height <= height, `Edit Tidepool outside ${width}×${height}`);
    await page.getByText('Centrelines', { exact: true }).click();
    const caption = page.locator('.proof .caption');
    const bounds = await caption.boundingBox();
    assert.ok(bounds && bounds.y + bounds.height <= height, `Tidepool size below the fold at ${width}×${height}`);
    assert.match(await caption.innerText(), /artwork:\s*67\.48 × 67\.48 mm/i);
    await expect(page.locator('.plate img + img')).toBeVisible();
    await expect(page.locator('.plate img:first-child')).toBeHidden();
    assert.deepEqual(await editTidepool.boundingBox(), before, `Edit Tidepool moved at ${width}`);
    // Clicking a label does not focus its radio on macOS WebKit.
    await page.getByRole('radio', { name: 'Centrelines' }).press('ArrowLeft');
    await expect(page.locator('.plate img:first-child')).toBeVisible();
  }
  for (const link of await page.locator('a[download]').all()) {
    const file = (await link.getAttribute('href'))!;
    const download = page.waitForEvent('download');
    await link.click();
    assert.deepEqual(readFileSync((await (await download).path())!), readFileSync(join(root, file)), file);
  }
  console.log('PASS Landing page, responsive widths, centrelines and downloadable files');

  // A missing construction view must not take the working artwork with it.
  await page.route('**/patterns/skeleton.svg', route => route.abort(), { times: 1 });
  await page.goto(site);
  const lines = page.getByRole('radio', { name: 'Centrelines' });
  assert.ok(await lines.isDisabled());
  assert.ok(await page.getByRole('radio', { name: 'Finished' }).isChecked());
  assert.ok(await page.getByRole('img', { name: /Tidepool/ }).isVisible());
  const retry = page.getByRole('button', { name: 'Retry' });
  for (const [width, height] of [[320, 568], [568, 320], [844, 390]]) {
    await page.setViewportSize({ width, height });
    for (const action of [retry, editTidepool]) {
      const bounds = await action.boundingBox();
      assert.ok(bounds && bounds.y >= 0 && bounds.y + bounds.height <= height, `Preview failure hid ${await action.innerText()} at ${width}×${height}`);
    }
  }
  await page.setViewportSize({ width: 1330, height: 840 });
  await retry.click();
  await retry.waitFor({ state: 'hidden' });
  await page.getByText('Centrelines', { exact: true }).click();
  await page.getByRole('img', { name: /centre of each strand/ }).waitFor();
  await page.getByText(/In Studio, choose View → Skeleton/).waitFor();
  console.log('PASS Failed preview recovers in place');

  const examples = { tidepool: 6, seal: 2, frame: 4, tile: 9, vine: 6 };
  const checkBuild = () => expect(page.locator('meta[name=knot-build]')).toHaveAttribute('content', build);
  // WebKit 26 intermittently trapped on a subsequent split-module load.
  // Exercise the warm worker in the same tab. Every visit must succeed.
  const visits = browserName === 'webkit' ? 6 : 1;
  for (let visit = 1; visit <= visits; visit++) {
    for (const [id, count] of Object.entries(examples)) {
      const hash = `#example=${id}`;
      assert.ok(links.includes(editor + hash));
      // Click through from the public origin, substituting only the local host.
      await page.goto(site);
      const link = page.locator(`a[href$="${hash}"]`);
      const pattern = page.locator('.intro, article').filter({ has: link });
      const name = await pattern.locator('.caption b, h3').innerText();
      const size = await pattern.locator('.size').innerText();
      await link.evaluate((a: HTMLAnchorElement, origin) => { a.href = origin + '/' + a.hash; }, baseURL);
      await link.click();
      await page.getByTestId('strand-count').filter({ hasText: new RegExp(`^${count} Strands$`) }).waitFor();
      const expected = `Opened a copy of ${name}`;
      await page.waitForFunction(text => (window as GalleryWindow).galleryAnnouncements?.includes(text), expected)
        .catch(async error => {
          console.error(`Expected "${expected}", heard:`, await page.evaluate(() => (window as GalleryWindow).galleryAnnouncements));
          throw error;
        });
      assert.equal(await page.getByTestId('doc-title').innerText(), `${name} ●`);
      assert.equal(await page.locator('.studio-brand').innerText(), 'Knotwork Studio');
      assert.equal(new URL(page.url()).hash, '');
      if (visit === 1) {
        await page.click('summary[aria-controls="studio-export-menu"]');
        await page.click('a[href="/print"]');
        await page.getByText(`Design ${size}`, { exact: false }).first().waitFor();
      }
      await checkBuild();
      console.log(`PASS ${visit}/${visits} ${id}: ${count} Strands`);
    }
    for (const [path, selector] of [['help', '#help-glossary'], ['learn', '#lessons'], ['templates', '#new-create'], ['', '.home-choice']]) {
      assert.ok(links.includes(editor + path));
      await page.goto(`${baseURL}/${path}`);
      await page.locator(selector).first().waitFor({ state: 'attached' });
      await checkBuild();
    }
  }
  await page.locator('.home-choice').first().click();
  // Follow the tutorial's Grid choice after the dialog assigns initial focus.
  await page.locator('.creation-source[aria-pressed=true]:focus').click();
  await page.locator('#creation-cols:focus').waitFor();
  await page.fill('#creation-cols', '4');
  await page.fill('#creation-rows', '4');
  await page.getByText('Grid 4 × 4', { exact: true }).waitFor();
  await page.click('#new-create');
  await page.getByTestId('strand-count').filter({ hasText: /^4 Strands$/ }).waitFor();
  // The keyboard cursor can hide the example circle. Check the resting
  // marker and the keyboard route against the same Pivot, not just counts:
  // other edits also produce 3 Strands and 23 Crossings.
  await page.getByTestId('strand-count').focus();
  // The initial SVG precedes the coalesced ResizeObserver update. Only use
  // screen coordinates once the SVG viewport agrees with the canvas size.
  await page.waitForFunction(() => {
    const svg = document.querySelector<SVGSVGElement>('svg.canvas');
    if (!svg || !svg.querySelector('.example-pivot')) return false;
    const box = svg.viewBox.baseVal;
    const rect = svg.getBoundingClientRect();
    return rect.height > 0 && Math.abs(rect.width - rect.height * box.width / box.height) < 1;
  });
  // Compare SVG centres in drawing units, before any screen-pixel rounding.
  const target = page.locator('#pivot-5-4'); // row 4, column 3
  for (const axis of ['cx', 'cy']) {
    assert.equal(await page.locator('.example-pivot').getAttribute(axis), await target.getAttribute(axis));
  }
  await page.getByTestId('canvas-wrap').focus();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ControlOrMeta+Home');
  for (const key of ['ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowRight', 'Enter']) await page.keyboard.press(key);
  await page.locator('#pivot-cursor').filter({ hasText: 'row 4, column 3: Horizontal Break' }).waitFor({ state: 'attached' });
  await page.keyboard.press('ControlOrMeta+z');
  await page.getByTestId('statusbar').filter({ hasText: '4 Strands' }).filter({ hasText: '24 Crossings' }).waitFor();
  const dot = await target.boundingBox();
  assert.ok(dot);
  await page.mouse.click(dot.x + dot.width / 2, dot.y + dot.height / 2);
  await page.getByTestId('statusbar').filter({ hasText: '3 Strands' }).filter({ hasText: '23 Crossings' }).waitFor();
  console.log('PASS One click on the highlighted Pivot joins two of the four Strands');
  await page.locator('[data-testid=file-menu] > summary').click();
  await page.locator('#document-menu button').filter({ hasText: 'Share' }).click();
  const share = await page.getByTestId('doc-modal').locator('input[readonly]').inputValue();
  assert.ok(share.startsWith(`${baseURL}/#k=K1`), share);
  await page.getByTestId('share-qr').locator('svg').waitFor();
  await page.keyboard.press('Escape');
  const reopened = await context.newPage();
  await reopened.goto(share);
  await reopened.getByTestId('statusbar').filter({ hasText: '3 Strands' }).filter({ hasText: '23 Crossings' }).waitFor();
  assert.equal(new URL(reopened.url()).hash, '');
  // The browser-health fixture watches the main page, not this second tab.
  expect(await reopened.pageErrors()).toEqual([]);
  await reopened.close();
  console.log('PASS The editor shares the tutorial Grid on its own origin and the link reopens it');
  await page.click('summary[aria-controls="studio-export-menu"]');
  await page.click('a[href="/print"]');
  await page.waitForSelector('#print-download:not(:disabled)');
  await page.selectOption('select[aria-label="Size by"]', 'artwork');
  await page.fill('#job-length', '80');
  await page.getByText('Design 80 × 80 mm', { exact: false }).first().waitFor();
  const pdf = page.waitForEvent('download');
  await page.click('#print-download');
  assert.deepEqual(readFileSync((await (await pdf).path())!), readFileSync(join(root, 'first-knot.pdf')));
  console.log('PASS Guides and first-knot tutorial produce the published PDF');
});
