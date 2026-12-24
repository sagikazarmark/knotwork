// Web bundle size report and budget gate (≤ 10 MB initial; wasm ≤ 10 MB
// compressed; main chunk ≲ 3 MB brotli).
//
// Usage: bun sizes.ts [<dx public dir>] [--json]
//
// "Initial" is what a cold start of the Editor fetches: index.html, the JS
// glue, the main wasm, the Editor route's split module and shared chunks
// (`--wasm-split` builds), CSS and the manifest. Other route modules load on
// first use (and are precached by the service worker in the background).

import { readdirSync, statSync, readFileSync } from "fs";
import { join, relative } from "path";
import { gzipSync, brotliCompressSync, constants } from "zlib";
import { defaultPublicDir } from "./lib.ts";

const args = process.argv.slice(2);
const dir = args.find((a) => !a.startsWith("--")) ?? defaultPublicDir();
const asJson = args.includes("--json");

function walk(d: string, out: string[] = []): string[] {
  for (const e of readdirSync(d)) {
    const p = join(d, e);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (!p.endsWith(".br") && !p.endsWith(".gz")) out.push(p);
  }
  return out;
}

const initial = (name: string) =>
  name === "index.html" ||
  name === "manifest.webmanifest" ||
  /^assets\/.*\.(js|css)$/.test(name) ||
  /^assets\/[^/]*_bg-.*\.wasm$/.test(name) ||
  /^assets\/module_\d+_routeEditor/.test(name) ||
  /^assets\/chunk_\d+_/.test(name);

type Row = { file: string; raw: number; gzip: number; brotli: number; initial: boolean };
const rows: Row[] = walk(dir)
  .map((p) => {
    const bytes = readFileSync(p);
    const file = relative(dir, p);
    return {
      file,
      raw: bytes.length,
      gzip: gzipSync(bytes, { level: 9 }).length,
      brotli: brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }).length,
      initial: initial(file),
    };
  })
  .sort((a, b) => b.raw - a.raw);

const sum = (rs: Row[], k: "raw" | "gzip" | "brotli") => rs.reduce((s, r) => s + r[k], 0);
const MB = (n: number) => (n / 1e6).toFixed(2) + " MB";
const init = rows.filter((r) => r.initial);
const wasm = rows.filter((r) => r.file.endsWith(".wasm"));
const main = rows.find((r) => /_bg-.*\.wasm$/.test(r.file));
const totals = {
  initial: { raw: sum(init, "raw"), gzip: sum(init, "gzip"), brotli: sum(init, "brotli") },
  all: { raw: sum(rows, "raw"), gzip: sum(rows, "gzip"), brotli: sum(rows, "brotli") },
  wasm: { raw: sum(wasm, "raw"), gzip: sum(wasm, "gzip"), brotli: sum(wasm, "brotli") },
  main: main ? { raw: main.raw, gzip: main.gzip, brotli: main.brotli } : null,
};
const gates: [string, boolean][] = [
  ["initial ≤ 10 MB raw", totals.initial.raw <= 10e6],
  ["all wasm ≤ 10 MB compressed (gzip)", totals.wasm.gzip <= 10e6],
  ["main wasm ≲ 3 MB brotli", (main?.brotli ?? 0) <= 3e6],
];

if (asJson) {
  console.log(JSON.stringify({ dir, rows, totals, gates }, null, 2));
} else {
  console.log(`${dir}\n`);
  console.log("file".padEnd(92), "raw".padStart(10), "gzip".padStart(10), "brotli".padStart(10), " initial");
  for (const r of rows)
    console.log(r.file.padEnd(92), String(r.raw).padStart(10), String(r.gzip).padStart(10), String(r.brotli).padStart(10), r.initial ? " *" : "");
  for (const [k, t] of Object.entries(totals))
    if (t) console.log(`${k.padEnd(8)} raw ${MB(t.raw)}  gzip ${MB(t.gzip)}  brotli ${MB(t.brotli)}`);
  for (const [name, ok] of gates) console.log(`${ok ? "PASS" : "FAIL"}  ${name}`);
}
process.exit(gates.every(([, ok]) => ok) ? 0 : 1);
