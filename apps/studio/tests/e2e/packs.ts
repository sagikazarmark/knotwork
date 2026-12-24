// Pattern-pack exchange in the web release build, end to end:
//
// * `knotwork pack build packs/examples/acme-corners` makes the example
//   community pack's `.knotpack` (the CLI, through cargo);
// * /packs ▸ Import pack… (the File System Access picker is stubbed to hand
//   over that file) → the validation report is shown first (seal verified,
//   no problems) → Install → the pack is listed (Imported, CC0-1.0, sealed)
//   and stored in `localStorage` (`knot.packs.user`);
// * /templates shows its two Templates (large previews deferred); Create
//   loads one into the Editor (1 Strand); a reload keeps the pack;
// * the pack's switch hides its Templates and brings them back;
// * Export .knotpack… downloads exactly the bytes that were imported, and the
//   bundled pack exports as a sealed ZIP too;
// * an edited (damaged) pack is reported and cannot be installed;
// * every request stays on this origin; no uncaught exceptions.
//
// Usage: bun packs.ts [<dx public dir>]   (README.md; exits 1 on any FAIL)
// Ports: E2E_PORT (default 9611), E2E_DEVTOOLS_PORT (default 9612).

import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync } from "fs";
import { join } from "path";
import { e2eTmp as TMP, Cdp, Report, STRANDS, defaultPublicDir, serveStatic, sleep } from "./lib.ts";

const DIR = process.argv[2] ?? defaultPublicDir();
const PORT = Number(process.env.E2E_PORT ?? 9611);
const DEVTOOLS = Number(process.env.E2E_DEVTOOLS_PORT ?? 9612);
const DL = `${TMP}/packs-downloads`;
const ROOT = join(import.meta.dir, "../../../..");
const PACK = `${TMP}/acme.corners-1.0.0.knotpack`;
rmSync(DL, { recursive: true, force: true });
mkdirSync(DL, { recursive: true });

const report = new Report();

// The example pack, built by the CLI exactly as a pack author would.
await report.check("knotwork pack build packs/examples/acme-corners", async () => {
  const r = Bun.spawnSync(
    ["cargo", "run", "-q", "-p", "knotwork-cli", "--", "pack", "build", "packs/examples/acme-corners", "-o", PACK],
    { cwd: ROOT, stderr: "pipe", stdout: "pipe" },
  );
  if (r.exitCode !== 0 || !existsSync(PACK)) throw new Error(r.stderr.toString());
  return `${PACK} (${readFileSync(PACK).length} bytes)`;
});
const packBytes = readFileSync(PACK);

const srv = serveStatic(DIR, PORT);
const c = await Cdp.launch({ port: DEVTOOLS, profile: `${TMP}/packs-profile`, width: 1440, height: 960 });
const downloads: string[] = [];
c.on("Browser.downloadProgress", (p) => {
  if (p.state === "completed") downloads.push(p.guid);
});
await c.p("Runtime.enable");
await c.p("Page.enable");
await c.p("Network.enable");
const requests: string[] = [];
c.on("Network.requestWillBeSent", (p) => requests.push(p.request.url));
await c.send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: DL, eventsEnabled: true });
// Exports take the download path; the open picker hands over `window.__pick`
// (a base64 file set before each import).
await c.p("Page.addScriptToEvaluateOnNewDocument", {
  source: `delete window.showSaveFilePicker; delete window.showDirectoryPicker;
    window.showOpenFilePicker = async () => {
      const p = window.__pick; if (!p) throw new DOMException('cancelled', 'AbortError');
      const bytes = Uint8Array.from(atob(p.b64), ch => ch.charCodeAt(0));
      const file = new File([bytes], p.name, { type: 'application/zip' });
      return [{ kind: 'file', name: p.name, getFile: async () => file,
        queryPermission: async () => 'granted', requestPermission: async () => 'granted' }];
    };`,
});

const pick = (name: string, bytes: Buffer) =>
  c.ev(`(window.__pick = { name: ${JSON.stringify(name)}, b64: ${JSON.stringify(bytes.toString("base64"))} }, true)`);
const ROW = `document.querySelector('[data-pack="acme.corners"]')`;
const CARD = `[...document.querySelectorAll('.creation-templates button')].find(e=>e.textContent.includes('Knotted-corner frame'))`;

async function open(path: string, ready: string) {
  await c.navigate(srv.url + path);
  await sleep(300);
  await c.waitFor(ready, 30000);
}

async function download(click: string, suffix: string): Promise<string> {
  const before = new Set(readdirSync(DL));
  await c.ev(click);
  const t0 = Date.now();
  while (Date.now() - t0 < 20000) {
    const f = readdirSync(DL).find((x) => !before.has(x) && x.endsWith(suffix));
    if (f) {
      await sleep(200);
      return f;
    }
    await sleep(100);
  }
  throw new Error(`no ${suffix} download`);
}

await report.check("the Packs page says packs are files and there is no gallery", async () => {
  await open("/packs", `!!document.querySelector('#packs-import')`);
  const note = await c.ev(`document.querySelector('#packs-privacy')?.textContent || ''`);
  if (!note.includes("no online gallery")) throw new Error(note);
  return note.slice(0, 60) + "…";
});

await report.check("Import pack… shows the report first; Install lists the pack", async () => {
  await pick("acme.corners-1.0.0.knotpack", packBytes);
  await c.ev(`document.querySelector('#packs-import').click(), true`);
  await c.waitFor(`!!document.querySelector('#pack-preview')`, 10000);
  const pre = await c.ev(`(() => { const p = document.querySelector('#pack-preview');
    return { text: p.textContent, seal: p.querySelector('[data-integrity]')?.dataset.integrity,
      disabled: p.querySelector('#packs-install').disabled, listed: !!${ROW} }; })()`);
  if (pre.listed) throw new Error("installed before Install was pressed");
  if (!pre.text.includes("Acme corners") || pre.seal !== "verified" || !pre.text.includes("No problems found") || pre.disabled)
    throw new Error(JSON.stringify(pre));
  await c.ev(`document.querySelector('#packs-install').click(), true`);
  await c.waitFor(`!!${ROW} && !document.querySelector('#pack-preview')`, 10000);
  const row = await c.ev(`${ROW}.textContent`);
  if (!row.includes("Imported") || !row.includes("CC0-1.0") || !row.includes("Sealed") || !row.includes("2 Templates"))
    throw new Error(row);
  const stored = await c.ev(`localStorage.getItem('knot.packs.user') || ''`);
  if (!stored.includes('"acme.corners"')) throw new Error(`not stored: ${stored.slice(0, 80)}`);
  return row.replace(/\s+/g, " ").slice(0, 120);
});

await report.check("its Templates appear in the chooser and open", async () => {
  await open("/templates", `!!${CARD}`);
  const card = await c.ev(`(() => { const e = ${CARD}; return { text: e.textContent,
    plaited: [...document.querySelectorAll('.creation-templates button')].some(e=>e.textContent.includes('Plaited-corner frame')) }; })()`);
  if (!card.text.includes("Preview available in the editor") || !card.plaited) throw new Error(JSON.stringify(card));
  await c.ev(`${CARD}.click(), true`);
  await c.waitFor(`document.querySelector('#creation-preview-title')?.textContent === 'Knotted-corner frame' && document.querySelector('#new-create:enabled')`);
  await c.ev(`document.querySelector('#new-create').click()`);
  // Create opens an editable copy, including the deferred preview.
  await c.waitFor(`!document.querySelector('[role=dialog]') && !!document.querySelector('[data-testid=canvas-wrap] svg .strands path')`, 30000);
  const strands = await c.waitFor(`${STRANDS}.includes('1 Strand') && ${STRANDS}`, 20000);
  return `Knotted-corner frame → ${strands}`;
});

await report.check("the pack survives a reload", async () => {
  await open("/templates", `!!${CARD}`);
  return true;
});

await report.check("switching the pack off hides its Templates; on brings them back", async () => {
  await open("/packs", `!!${ROW}`);
  await c.ev(`document.querySelector('[data-enable="acme.corners"]').click(), true`);
  await c.waitFor(`${ROW}.classList.contains('disabled')`, 5000);
  await open("/templates", `!!document.querySelector('.creation-templates button')`);
  if (await c.ev(`!!${CARD}`)) throw new Error("a disabled pack's Template is shown");
  await open("/packs", `!!${ROW}`);
  await c.ev(`document.querySelector('[data-enable="acme.corners"]').click(), true`);
  await c.waitFor(`!${ROW}.classList.contains('disabled')`, 5000);
  await open("/templates", `!!${CARD}`);
  return true;
});

await report.check("Export .knotpack… gives back the imported bytes", async () => {
  await open("/packs", `!!${ROW}`);
  const f = await download(`document.querySelector('[data-export="acme.corners"]').click(), true`, ".knotpack");
  const back = readFileSync(`${DL}/${f}`);
  if (!back.equals(packBytes)) throw new Error(`${f}: ${back.length} bytes differ from ${packBytes.length}`);
  return `${f} (${back.length} bytes, identical)`;
});

await report.check("the bundled pack exports as a sealed .knotpack", async () => {
  const f = await download(`document.querySelector('[data-export="knot.default"]').click(), true`, ".knotpack");
  const b = readFileSync(`${DL}/${f}`);
  if (f !== "knot.default-1.0.0.knotpack" || b.subarray(0, 4).toString("latin1") !== "PK\x03\x04") throw new Error(f);
  const r = Bun.spawnSync(["cargo", "run", "-q", "-p", "knotwork-cli", "--", "--json", "pack", "info", `${DL}/${f}`], {
    cwd: ROOT,
    stdout: "pipe",
  });
  const info = JSON.parse(r.stdout.toString());
  if (info.body.integrity.status !== "verified" || info.body.counts.exercises !== 7) throw new Error(JSON.stringify(info.body));
  return `${f} (${b.length} bytes), knotwork pack info: verified`;
});

await report.check("a pack edited after its build is reported and not installable", async () => {
  // Keep the ZIP valid while changing one file without updating the manifest seal.
  const edited = Bun.spawnSync(["python3", "-c", `
import io, sys, zipfile
out = io.BytesIO()
with zipfile.ZipFile(sys.argv[1]) as src, zipfile.ZipFile(out, 'w') as dst:
    for name in src.namelist():
        dst.writestr(name, src.read(name) + (b'edited' if name == 'README.md' else b''))
sys.stdout.buffer.write(out.getvalue())
`, PACK], { stdout: "pipe", stderr: "pipe" });
  if (edited.exitCode !== 0) throw new Error(edited.stderr.toString());
  await pick("damaged.knotpack", edited.stdout);
  await c.ev(`document.querySelector('#packs-import').click(), true`);
  await c.waitFor(`!!document.querySelector('#pack-preview')`, 10000);
  const pre = await c.ev(`(() => { const p = document.querySelector('#pack-preview');
    return { seal: p.querySelector('[data-integrity]')?.dataset.integrity, disabled: p.querySelector('#packs-install').disabled }; })()`);
  if (pre.seal !== "mismatch" || !pre.disabled) throw new Error(JSON.stringify(pre));
  await c.ev(`[...document.querySelectorAll('#pack-preview button')].find(b => b.textContent.trim() === 'Cancel').click(), true`);
  await c.waitFor(`!document.querySelector('#pack-preview')`, 5000);
  return "mismatch, Install disabled";
});

await report.check("Remove takes the pack away only after confirmation", async () => {
  await c.ev(`document.querySelector('[data-remove="acme.corners"]').click(), true`);
  const confirm = `document.querySelector('[data-confirm-remove="acme.corners"]')`;
  await c.waitFor(`!!${ROW} && !!${confirm}`);
  await c.ev(`${confirm}.click(), true`);
  await c.waitFor(`!${ROW}`, 5000);
  const stored = await c.ev(`localStorage.getItem('knot.packs.user') || ''`);
  if (stored.includes("acme.corners")) throw new Error(stored.slice(0, 80));
  return true;
});

await report.check("every request stays on this origin", async () => {
  const foreign = requests.filter((u) => !u.startsWith(srv.url) && !/^(data|blob):/.test(u));
  if (foreign.length) throw new Error(JSON.stringify(foreign.slice(0, 5)));
  return `${requests.length} requests, all to ${srv.url}`;
});

await report.check("no uncaught exceptions", async () => {
  if (c.exceptions.length) throw new Error(c.exceptions.join(" | "));
  return true;
});

const ok = report.print();
c.close();
srv.stop();
process.exit(ok ? 0 : 1);
