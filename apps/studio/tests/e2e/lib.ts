// Shared plumbing of the headless-Chromium end-to-end scripts (README.md):
// a static server for the `dx build --release` output, a Chromium launched
// with a DevTools port, a minimal CDP client (flattened sessions so service
// workers can be watched too) and a PASS/FAIL report.
//
// No npm dependencies: Bun's built-ins (`Bun.serve`, `WebSocket`, `spawn`).

import { spawn, type Subprocess } from "bun";
import { existsSync, mkdirSync, rmSync } from "fs";
import { join, extname } from "path";
import { tmpdir } from "os";

export const e2eTmp = process.env.E2E_TMP ?? join(tmpdir(), "knotwork-e2e");

export const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

// ── Static server ───────────────────────────────────────────────────────

const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".pdf": "application/pdf",
  ".ttf": "font/ttf",
  ".woff2": "font/woff2",
  ".json": "application/json",
  ".webmanifest": "application/manifest+json",
  ".knot": "application/vnd.knot+json",
};

export interface ServedRequest {
  path: string;
  status: number;
  encoding: string;
  bytes: number;
}

export interface StaticServer {
  url: string;
  log: ServedRequest[];
  /** Replace a response with fixed text or compute it on each request. */
  override: Map<string, string | (() => Promise<string>)>;
  stop(): void;
}

/**
 * Serves `dir` like a production static host: `.br` siblings (dx
 * `pre_compress`) when the client accepts brotli, SPA fallback to
 * `index.html` for extension-less paths, `no-cache` on `index.html`,
 * `sw.js` and the manifest, `immutable` on hashed `/assets/*`.
 */
export function serveStatic(dir: string, port: number): StaticServer {
  const log: ServedRequest[] = [];
  const override: StaticServer["override"] = new Map();
  const server = Bun.serve({
    port,
    hostname: process.env.E2E_HOST ?? "127.0.0.1",
    async fetch(req) {
      const url = new URL(req.url);
      let path: string;
      try {
        path = decodeURIComponent(url.pathname).replace(/\/\.\//g, "/");
      } catch {
        return new Response("invalid path", { status: 400 });
      }
      if (path.includes("\\") || path.includes("\0") || path.split("/").includes(".."))
        return new Response("invalid path", { status: 400 });
      if (path.endsWith("/")) path += "index.html";
      const headers: Record<string, string> = {};
      const replacement = override.get(path);
      if (replacement !== undefined) {
        const text = typeof replacement === "string" ? replacement : await replacement();
        const type = TYPES[extname(path)] ?? "application/octet-stream";
        log.push({ path, status: 200, encoding: "identity", bytes: Buffer.byteLength(text) });
        return new Response(text, { headers: { "content-type": type, "cache-control": "no-cache" } });
      }
      let file = join(dir, path);
      if (!existsSync(file)) {
        if (extname(path) === "") file = join(dir, "index.html");
        else {
          log.push({ path, status: 404, encoding: "identity", bytes: 0 });
          return new Response("not found", { status: 404 });
        }
      }
      const type = TYPES[extname(file)] ?? "application/octet-stream";
      headers["content-type"] = type;
      headers["cache-control"] = path.startsWith("/assets/") ? "public, max-age=31536000, immutable" : "no-cache";
      const accepts = req.headers.get("accept-encoding") ?? "";
      let encoding = "identity";
      if (accepts.includes("br") && existsSync(file + ".br")) {
        file += ".br";
        encoding = "br";
        headers["content-encoding"] = "br";
      }
      const body = Bun.file(file);
      log.push({ path, status: 200, encoding, bytes: body.size });
      return new Response(body, { headers });
    },
  });
  // E2E_URL: how the browser reaches this server (e.g. another device on the LAN).
  const url = process.env.E2E_URL ?? `http://127.0.0.1:${port}`;
  return { url, log, override, stop: () => server.stop(true) };
}

/** Run against a supplied dev URL or serve a local release tree. */
export function browserTarget(target: string, port: number) {
  if (/^https?:\/\//i.test(target)) return { url: target, stop() {} };
  return serveStatic(target, Number(process.env.E2E_PORT ?? port));
}

// ── Chromium + CDP ──────────────────────────────────────────────────────

export const CHROME =
  process.env.CHROME ??
  ["/opt/homebrew/bin/chromium", "/usr/bin/chromium", "/usr/bin/chromium-browser", "/usr/bin/google-chrome"].find((p) =>
    existsSync(p),
  ) ??
  "chromium";

type Handler = (params: any, sessionId?: string) => void;

export class Cdp {
  private ws!: WebSocket;
  private id = 0;
  private pending = new Map<number, { resolve: (v: any) => void; reject: (e: any) => void }>();
  private handlers = new Map<string, Handler[]>();
  /** Session of the page target (flattened). */
  page = "";
  proc?: Subprocess;
  exceptions: string[] = [];

  /**
   * Launches a headless Chromium with a fresh profile, or — when the
   * environment names `E2E_CDP` (e.g. `http://chromebook.local:9222`, a
   * browser started with `--remote-debugging-port`) — attaches to that
   * browser in a new tab, so the same scripts run on the reference device.
   */
  static async launch(opts: { port: number; profile: string; width?: number; height?: number; extra?: string[] }) {
    const c = new Cdp();
    if (process.env.E2E_CDP) return c.connect(process.env.E2E_CDP, true);
    rmSync(opts.profile, { recursive: true, force: true });
    mkdirSync(opts.profile, { recursive: true });
    c.proc = spawn(
      [
        CHROME,
        "--headless=new",
        `--remote-debugging-port=${opts.port}`,
        `--user-data-dir=${opts.profile}`,
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-sync",
        "--metrics-recording-only",
        "--disable-features=Translate,OptimizationHints,MediaRouter",
        `--window-size=${opts.width ?? 1400},${opts.height ?? 900}`,
        "--lang=en-GB",
        ...(process.env.E2E_NO_SANDBOX === "1" ? ["--no-sandbox"] : []),
        ...(opts.extra ?? []),
        "about:blank",
      ],
      { stderr: "ignore", stdout: "ignore" },
    );
    return c.connect(`http://127.0.0.1:${opts.port}`, false);
  }

  private async connect(http: string, newTab: boolean) {
    let wsUrl = "";
    for (let i = 0; i < 100 && !wsUrl; i++) {
      try {
        wsUrl = (await (await fetch(`${http}/json/version`)).json()).webSocketDebuggerUrl ?? "";
      } catch {
        await sleep(100);
      }
    }
    if (!wsUrl) throw new Error(`no DevTools endpoint at ${http} (browser: ${this.proc ? CHROME : "E2E_CDP"})`);
    this.ws = new WebSocket(wsUrl);
    await new Promise((r) => (this.ws.onopen = r));
    this.ws.onmessage = (m) => this.dispatch(JSON.parse(m.data as string));
    const targetId: string = newTab
      ? (await this.send("Target.createTarget", { url: "about:blank" })).targetId
      : (await this.send("Target.getTargets")).targetInfos.find((t: any) => t.type === "page").targetId;
    this.page = (await this.send("Target.attachToTarget", { targetId, flatten: true })).sessionId;
    this.on("Runtime.exceptionThrown", (p) =>
      this.exceptions.push(p.exceptionDetails.exception?.description ?? p.exceptionDetails.text),
    );
    return this;
  }

  private dispatch(msg: any) {
    if (msg.id && this.pending.has(msg.id)) {
      const p = this.pending.get(msg.id)!;
      this.pending.delete(msg.id);
      if (msg.error) p.reject(new Error(`${msg.error.message} ${msg.error.data ?? ""}`));
      else p.resolve(msg.result);
      return;
    }
    for (const h of this.handlers.get(msg.method) ?? []) h(msg.params, msg.sessionId);
  }

  on(method: string, h: Handler) {
    this.handlers.set(method, [...(this.handlers.get(method) ?? []), h]);
  }

  /** A browser-level command (no session) … */
  send(method: string, params: any = {}, sessionId?: string): Promise<any> {
    const id = ++this.id;
    this.ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
    return new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
  }

  /** … and one on the page. */
  p(method: string, params: any = {}) {
    return this.send(method, params, this.page);
  }

  async ev(expr: string): Promise<any> {
    const r = await this.p("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(`${expr.slice(0, 100)} → ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`);
    return r.result?.value;
  }

  async waitFor(expr: string, ms = 20000, every = 100): Promise<any> {
    const t0 = Date.now();
    let last: unknown;
    while (Date.now() - t0 < ms) {
      try {
        const v = await this.ev(expr);
        if (v) return v;
      } catch (e) {
        last = e;
      }
      await sleep(every);
    }
    throw new Error(`timeout (${ms} ms): ${expr.slice(0, 160)}${last ? ` (last error: ${last})` : ""}`);
  }

  async navigate(url: string) {
    await this.p("Page.navigate", { url });
  }

  /** Editor tests explicitly create their former 2×3 startup fixture. Home
   * and launch/recovery tests intentionally do not call this helper. */
  async startDocument() {
    await this.waitFor(`document.querySelector('[data-testid=document-home], [data-testid=canvas-wrap]')`, 60000);
    if (await this.ev(`!!document.querySelector('[data-testid=canvas-wrap]')`)) return;
    await this.ev(`document.querySelector('.home-choices a[href="/new"]').click()`);
    await this.waitFor(`document.querySelector('#new-create')`);
    await this.ev(`(() => {
      const inputs = document.querySelectorAll('.creation-dimensions input');
      for (const [i,value] of ['2','3'].entries()) {
        inputs[i].value=value; inputs[i].dispatchEvent(new Event('input',{bubbles:true}));
      }
    })()`);
    await sleep(100);
    await this.ev(`document.querySelector('#new-create').click()`);
    await this.waitFor(`document.querySelector('[data-testid=canvas-wrap]')`);
  }

  async key(key: string, code: string, vk: number, modifiers = 0, text?: string) {
    await this.p("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key, code, windowsVirtualKeyCode: vk, modifiers, text });
    await this.p("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode: vk, modifiers });
  }

  close() {
    try {
      this.ws.close();
    } catch {}
    this.proc?.kill();
  }
}

/** Rendered controls only: retained inspector bodies and closed details are not interactive. */
const isVisible = `(e) => !!e && !e.closest('[hidden], [inert]') && e.getClientRects().length > 0
  && e.checkVisibility({ checkVisibilityCSS: true, checkOpacity: true })`;

export const visible = (sel: string) =>
  `[...document.querySelectorAll(${JSON.stringify(sel)})].some(${isVisible})`;

/** Clicks the first visible match; never falls back to a hidden menu/inspector control. */
export const clickText = (sel: string, text: string) =>
  `(() => { const b = [...document.querySelectorAll(${JSON.stringify(sel)})].filter(${isVisible}).find(e => !e.disabled && e.textContent.trim().startsWith(${JSON.stringify(text)})); if (!b) return false; b.scrollIntoView({ block: 'nearest' }); b.click(); return true; })()`;

/** Activate a visible control, failing rather than silently clicking a retained hidden body. */
export async function clickControl(c: Cdp, sel: string) {
  await c.waitFor(visible(sel), 5000);
  const clicked = await c.ev(`(() => {
    const e = [...document.querySelectorAll(${JSON.stringify(sel)})].find(${isVisible});
    if (!e || e.disabled) return false;
    e.scrollIntoView({ block: 'nearest' }); e.click(); return true;
  })()`);
  if (!clicked) throw new Error(`no visible enabled control: ${sel}`);
}

/** Use the native summary (not details.open assignment) to reveal or dismiss a disclosure. */
export async function setDisclosure(c: Cdp, summary: string, open = true) {
  await c.waitFor(visible(summary), 5000);
  const state = `document.querySelector(${JSON.stringify(summary)})?.closest('details')?.open`;
  if ((await c.ev(state)) !== open) await clickControl(c, summary);
  await c.waitFor(`${state} === ${open}`, 5000);
}

const inspectorPanels = {
  Design: "design-panel",
  Style: "style-panel",
  Analysis: "studio-analysis-panel",
  History: "studio-history-panel",
  Learn: "studio-learn-panel",
} as const;
export type InspectorCategory = keyof typeof inspectorPanels;

/** Category buttons occur in both inspector and status navigation; pick the visible one. */
export async function openInspector(c: Cdp, category: InspectorCategory) {
  const id = inspectorPanels[category];
  const opener = `button[data-inspector-open="${id}"][aria-pressed]`;
  await clickControl(c, opener);
  await c.waitFor(`${visible("#" + id)} && ${visible(opener + '[aria-pressed="true"]')}`, 5000);
}

export async function closeInspector(c: Cdp) {
  await clickControl(c, "[data-inspector-close]");
  await c.waitFor(`document.querySelector('#studio-inspector')?.hidden === true && !${visible("#studio-inspector")}`, 5000);
}

/** The status bar's Strand count text (`● 4 Strands`). */
export const STRANDS = `(document.querySelector('[data-testid=strand-count]')?.textContent || '')`;

/** Sets a numeric field and dispatches input and change. */
export const setInput = (sel: string, value: string | number) => `(() => {
  const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return false;
  const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
  set.call(e, String(${JSON.stringify(String(value))}));
  e.dispatchEvent(new Event('input', { bubbles: true }));
  e.dispatchEvent(new Event('change', { bubbles: true }));
  return true; })()`;

/** Enter commits both dimensions in current and preserved benchmark builds.
 * Stage only input events so older builds cannot commit on change first. */
export async function resizeGrid(c: Cdp, cols: number, rows = cols, beforeCommit?: () => Promise<void>) {
  // The inspector focuses its first control on the next frame. Let that
  // finish so Enter commits the dimensions instead of toggling the summary.
  await c.waitFor(`new Promise(resolve => requestAnimationFrame(() => {
    const field = document.getElementById('rows');
    field?.focus();
    resolve(field && document.activeElement === field);
  }))`, 5000);
  await c.ev(`(() => {
    for (const [id, value] of [['cols', ${cols}], ['rows', ${rows}]]) {
      const field = document.getElementById(id);
      field.value = String(value);
      field.dispatchEvent(new Event('input', { bubbles: true }));
    }
  })()`);
  await beforeCommit?.();
  await c.key("Enter", "Enter", 13, 0, "\r");
}

// ── Report ──────────────────────────────────────────────────────────────

export class Report {
  rows: [string, boolean, string][] = [];
  async check(name: string, f: () => Promise<string | boolean>) {
    try {
      const v = await f();
      this.rows.push([name, v !== false, typeof v === "string" ? v : ""]);
    } catch (e) {
      this.rows.push([name, false, String(e).slice(0, 600)]);
    }
  }
  print() {
    for (const [n, ok, info] of this.rows) console.log(`${ok ? "PASS" : "FAIL"}  ${n}${info ? `  — ${info}` : ""}`);
    return this.rows.every((r) => r[1]);
  }
}

/** Default output directory of `dx build --platform web --release`. */
export function defaultPublicDir(): string {
  const target = process.env.CARGO_TARGET_DIR ?? join(import.meta.dir, "../../../../target");
  return join(target, "dx/knotwork-studio/release/web/public");
}
