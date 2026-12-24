# Knotwork — Rust / Dioxus technical landscape (research, 2026-10-24)

Status: RESEARCH INPUT for the technical-requirements brief. All versions below were read from the crates.io API (`/api/v1/crates/<name>` and `/versions`) on 2026-10-24; "last update" is the `updated_at` or latest-version `created_at` date. Documentation claims cite the page fetched. Items I could not confirm from a primary source are marked **(unverified)**.

Scope reminder (from `overview.md` / `features.md`): library crates (`knotwork-core`, `knotwork-geom`, `knotwork-render`, `knotwork-fab`, `knotwork-format`), one Dioxus GUI for browser (WASM) + desktop (mobile later), a CLI, an optional web service (persist, share links, render API). Hard constraints: Rust throughout; every algorithm reusable outside the GUI; SVG/PNG export at minimum; print/stencil fidelity in mm.

---

## 1. Dioxus

### Version and cadence

| crate | stable | pre-release | last update | licence |
|---|---|---|---|---|
| `dioxus` | **0.7.10** (2026-07-30) | 0.8.0-alpha.3 (2026-10-16) | 2026-10-16 | MIT OR Apache-2.0 |
| `dioxus-web`, `dioxus-desktop`, `dioxus-fullstack`, `dioxus-router`, `dioxus-signals`, `dioxus-liveview`, `dioxus-ssr`, `manganis`, `subsecond`, `dioxus-asset-resolver`, `dioxus-logger` | 0.7.10 | 0.8.0-alpha.3 | 2026-10-16 | MIT OR Apache-2.0 |
| `dioxus-cli` (`dx`) | 0.7.10 | 0.8.0-alpha.3 | 2026-10-16 | MIT OR Apache-2.0 |
| `dioxus-native` (Blitz/Vello renderer) | 0.7.10 | 0.8.0-alpha.3 | 2026-10-16 | MIT OR Apache-2.0 |
| `dioxus-mobile` | 0.6.2 | 0.7.0-alpha.2 | 2025-07-02 | — (crate appears superseded; mobile is driven by `dx` + the `mobile` feature in 0.7) **(unverified)** |
| `dioxus-sdk` | 0.7.0 | 0.8.0-alpha.3 | 2026-10-16 | MIT OR Apache-2.0 |
| `wry` (webview) | 0.57.1 | — | 2026-10-23 | Apache-2.0 OR MIT |
| `tao` (windowing) | 0.37.2 | — | 2026-10-23 | Apache-2.0 |

Minor releases from the crates.io version history: 0.4 → 2023-08-01, 0.5 → 2024-03-28, 0.6 → 2024-12-07, 0.7 → 2025-10-31 (the 0.7 announcement blog is dated 2025-09-08). That is an **8–11 month minor cadence**, each minor has historically carried breaking API changes, and 0.8 alphas have been shipping since 2026-05-19. Patch releases within 0.7 were frequent (0.7.3 Jan → 0.7.10 Jul 2026). The project is VC + sponsorship funded with a commercial "Dioxus Deploy" planned; the docs state the licence will not change. Source: https://dioxuslabs.com/learn/0.7/ and https://crates.io/api/v1/crates/dioxus/versions.

**Implication:** pin `dioxus = "0.7"` for v1; budget a migration sprint for 0.8 (which will add native platform APIs: file system, camera, etc. per the 0.7 blog roadmap). Keep all Dioxus-specific code inside the GUI crate so churn does not touch the libraries.

### Renderers / platforms (0.7 docs)

- **Web** (`dioxus-web`, wasm32): "best-supported target"; a Dioxus build "will be roughly equivalent to the size of a React build (70kb vs 65kb)" for the framework itself; browser APIs via `wasm-bindgen`/`web-sys`/`gloo`. Custom `index.html` is supported (needs `<div id="main">`); a PWA example exists at `examples/10-integrations/pwa`. https://dioxuslabs.com/learn/0.7/guides/platforms/web
- **Desktop** (`dioxus-desktop`): system WebView via `wry`; "typically under 5MB"; **Rust runs natively, so browser APIs (`web-sys`, Canvas, WebGL) are *not* callable from Rust** — you use `document::eval` (JS) or native crates. The docs say a Blitz/WGPU renderer is planned to replace the webview. https://dioxuslabs.com/learn/0.7/guides/platforms/desktop
- **Mobile**: webview (or experimental WGPU); `dx serve --platform ios|android`, simulators opened automatically, `Dioxus.toml` controls `Info.plist`/`AndroidManifest.xml`. https://dioxuslabs.com/learn/0.7/guides/platforms/mobile
- **Fullstack / server functions / SSR / SSG**: built on Axum (see below).
- **Liveview**: server-rendered over websocket; not relevant to us.
- **Dioxus Native** (Blitz + Vello + Taffy + Stylo): "nascent", no JS, can paint wgpu textures into elements. https://dioxuslabs.com/learn/0.7/essentials/ui/escape

### Fullstack and server functions

Server functions are Axum endpoints declared with `#[get("/api/…")]`, `#[post]`, …, or anonymously with `#[server]`. Rules: async, return `Result<T, E>`, args are `Serialize + Deserialize` **or** a single `FromRequest + IntoRequest` type; return `Serialize + Deserialize` **or** `IntoResponse + FromResponse`. Path/query extractors are declared in the route string (`"/api/products/{product}?color&quantity"`); server-only extractors (sessions, headers) are hoisted into the macro (`#[post("/api/login", auth: Session)]`). Built-in payloads: `FileStream` (uploads/downloads), `Streaming<T>`, `Websocket`/`WebsocketOptions`, `Form<T>`, `MultipartFormData`, SSE. `Result<T>` in the prelude is `anyhow::Result`; `ServerFnError` carries HTTP status + optional JSON details; `OrHttpError` gives `.or_unauthorized()` etc. Because every server function is a real HTTP endpoint, **the same endpoints can serve the CLI, third-party clients and a render API**. Fullstack can target wasm32 (Cloudflare Workers mentioned in the 0.7 blog). https://dioxuslabs.com/learn/0.7/essentials/fullstack/server_functions

### Routing

`dioxus-router`: `#[derive(Routable)] enum Route` with `#[route("/…")]`, layouts, typed navigation; **`#[wasm_split("/path")]` splits that route into a lazily-fetched `.wasm` chunk** (0.7 blog). Good fit: ship the editor as the main chunk and lazy-load gallery/help/analysis/3D-preview routes.

### Assets (`asset!`)

`asset!("/assets/x.png")` is `const`, works in **library crates**, adds a content hash (`-dxh…`) for infinite caching, minifies CSS/SCSS, can resize/convert images at compile time (`ImageAssetOptions::with_format(ImageFormat::Avif)`), and bundles arbitrary files. It is *linker-based*: metadata goes into a `dx-assets` link section and `dx` collects it, so unused assets are pruned (use `#[used]` to force). `read_asset_bytes` reads an asset at runtime on web (fetch) and native (bundle). A `/public` folder is merged verbatim (for `manifest.webmanifest`, `robots.txt`, service worker). https://dioxuslabs.com/learn/0.7/essentials/ui/assets

### Hot reload

Three layers: RSX hot-reload (markup, string attributes, literal props — works across a workspace), asset hot-reload (CSS/SCSS/images, Tailwind watcher auto-started), and **Subsecond Rust hot-patching** (`dx serve --hotpatch`, experimental). Caveat relevant to us: "Rust hot-patching currently only tracks the 'tip' crate … If you edit code in any of your dependencies — which might be *your* crate in a workspace — DX does *not* register that change." So edits to `knotwork-geom` will need a rebuild. https://dioxuslabs.com/learn/0.7/essentials/ui/hotreload

### State management

`Signal<T>` (`use_signal`, `.read()/.write()/.set()`), `Memo`, `Resource` (`use_resource`), `use_effect`, context (`use_context_provider`). **New in 0.7: `Store`** — `#[derive(Store)]` generates zero-cost *lenses* (`store.title()`), `Store<HashMap<K,V>>`/`BTreeMap`/`Vec` do per-entry reactivity ("only a single `ListItem` will re-render"), and `#[store] impl` adds methods. Stores are explicitly aimed at "foreign data types and optimizing huge collections", i.e. exactly a `knotwork-core` document held in the GUI. Limit: a Store cannot lens *through* a type that does not implement `Store`, so either derive `Store` behind a feature flag in `knotwork-core` (adds a Dioxus dep — undesirable) or keep an app-side mirror/selection state and treat the document as an opaque signal that re-renders coarse regions. https://dioxuslabs.com/learn/0.7/essentials/basics/collections

### SSR / hydration

Progressive: CSR by default, opt into SSR per component with `use_server_future`, `use_server_cached`, or the new `use_loader`. Hydration requires identical render on server and client; non-deterministic data (random seeds!) must be in `use_server_cached`; browser-only state (localStorage) must be read in `use_effect`. For Knotwork the editor is CSR; only the gallery/share pages benefit from SSR. https://dioxuslabs.com/learn/0.7/essentials/fullstack/ssr

### WASM bundle size and startup

Docs measurements (TodoMVC): 2.36 MB release default → **310 KB** with `opt-level="z"`, `lto=true`, `codegen-units=1`, `panic="abort"` → 234 KB with nightly `build-std` + `panic_immediate_abort`; debug is 32 MB. `dx` runs `wasm-opt` in release (`[web.wasm_opt] level = "z"|"s"|1..4`, default 4 = speed) and brotli pre-compresses (`[web] pre_compress = true`, default). Streaming compilation means startup scales well with size. Our own geometry (kurbo + i_overlay + resvg) will dominate the binary; expect 1.5–3 MB brotli-compressed with resvg/fontdb included, so **keep raster/PDF export in a `#[wasm_split]` route or server-side**, and build the editor without fonts. https://dioxuslabs.com/learn/0.7/guides/tips/optimizing , https://dioxuslabs.com/learn/0.7/guides/tools/configure

### Desktop vs web differences that matter to us

1. On desktop, Rust cannot touch the DOM directly; `document::eval` (JS string with `dioxus.send/recv` channels) is the only in-process bridge and it works identically on web and desktop. Anything that needs synchronous DOM reads (bounding boxes, canvas pixels) is async and JSON-serialised on desktop.
2. `web-sys` compiles only for wasm32 — all browser-API code must be `#[cfg(target_arch = "wasm32")]`, and desktop needs native equivalents (`rfd`, `arboard`, `std::fs`).
3. WebView engines differ: WebView2 (Chromium) on Windows, WKWebView on macOS/iOS, WebKitGTK on Linux. SVG rendering, `print()` behaviour, and CSS `@page` support are **not** uniform; Linux WebKitGTK is historically the weakest for printing and GPU canvas.
4. Window/menu/tray/file-drop via `use_window` (wry/tao). Native file dialogs via `rfd`.

### How to draw the knot

| Approach | Web | Desktop | Pros | Cons for 10k-element documents |
|---|---|---|---|---|
| **SVG in the DOM via `rsx!`** | yes | yes (same code) | declarative, hit-testing/hover/ARIA for free, selectable, CSS styling, print = browser print of vector | DOM diffing cost per update; browsers degrade around ~5–20k live nodes with per-frame attribute churn; `d` strings re-serialised on every change |
| `<canvas>` 2D via `web-sys` | yes | **no** (needs `eval` → JS) | fast raster, no DOM growth | two code paths (Rust on web, JS on desktop), no accessibility, must build own hit-testing, print needs rasterisation |
| WebGL/WebGPU via `wgpu` | yes (WebGL2/WebGPU) | via wgpu child-window overlay (advanced example) | unlimited scale | heavy, fragmented, no a11y, very different on desktop |
| `vello_cpu` → PNG → `<img>` | yes | yes | one Rust path; pixel-identical to export | re-render whole viewport per interaction; latency |

**Recommendation:** SVG-in-DOM for the interactive editor, with these mitigations:
- Render **per-strand (or per-tile) `<path>` elements**, not per-segment: a 200×200 grid yields ~40k crossings but only tens to hundreds of strands; path `d` strings of a few hundred KB are fine for the browser.
- Keep the document in a Store/signal and derive the `d` strings in a `use_memo` keyed on a document revision counter so unchanged strands are not re-serialised.
- Use **viewport culling** (only emit paths intersecting the visible rect, from a precomputed bbox index) and **level-of-detail** (skeleton/centreline view while zoomed out or dragging; full ribbon on idle). This is the virtualisation strategy that applies to SVG; list virtualisation libraries do not apply.
- Put the static layers (grid dots, breaklines, construction sheet) in separate `<g>`/`<svg>` layers that only re-render on their own revision.
- Expose a `<canvas>` fallback behind a feature for the web build only if profiling shows SVG insufficient; do not plan on it for desktop.
- Escape hatch available for both: `dangerous_inner_html` can inject a pre-serialised SVG string from `knotwork-render` (one DOM subtree swap), which is often faster than diffing thousands of RSX nodes. https://dioxuslabs.com/learn/0.7/essentials/ui/escape

### JS interop: File System Access, clipboard, print

- `document::eval` works on both platforms and is the uniform channel for `window.print()`, `navigator.clipboard.writeText/write` (ClipboardItem with `image/svg+xml` is Chromium-only **(unverified)**), `showSaveFilePicker`, `URL.createObjectURL`.
- On web only, prefer typed `web-sys` calls (`web_sys::FileSystemFileHandle::create_writable`, `Blob`, `Url`), compiled under `cfg(target_arch = "wasm32")`.

### PWA / offline

Custom `index.html` + `/public/manifest.webmanifest` + a service worker (JS) that pre-caches the hashed assets; the asset hashing makes cache-forever correct. Dioxus ships a PWA example. Offline persistence via IndexedDB (see §2). No first-party service-worker generator — this is plain web work.

### Testing

- Component tests: `dioxus-ssr::render_element` + `pretty_assertions` to compare RSX trees.
- Hook tests: drive a `VirtualDom` manually (`rebuild_in_place`, `render_immediate(&mut NoOpMutations)`); no first-party hook-test library.
- End-to-end: Playwright against `dx serve` (official examples for web/liveview/fullstack).
- `wasm-bindgen-test` 0.3.79 for in-browser unit tests of the web shims.
https://dioxuslabs.com/learn/0.7/guides/testing/web

---

## 2. File I/O across platforms

| crate | version | last update | licence | role | notes / risks |
|---|---|---|---|---|---|
| `rfd` | 0.17.2 | 2026-10-22 (crate), 0.17.2 published 2026-01-12 | MIT | native open/save dialogs (Win/macOS/Linux GTK3 or XDG portal) **and** wasm32 async open | wasm32 matrix: pick single/multiple files ✔, **SaveFile ✖, PickFolder ✖, StartingPath ✖**. Linux needs portal backend or GTK3 dev headers. macOS async needs an `NSApplication` (fine under Dioxus desktop). https://docs.rs/rfd/latest/rfd/ |
| `web-sys` | 0.3.106 | 2026-09-25 | MIT OR Apache-2.0 | all browser APIs | `FileSystemFileHandle::{get_file, create_writable}` are **stable** features; `query_permission`/`request_permission`/`create_sync_access_handle` need `--cfg=web_sys_unstable_apis`. Feature-gate every interface in `Cargo.toml`. |
| `wasm-bindgen` / `js-sys` / `wasm-bindgen-futures` | 0.2.129 / 0.3.106 / 0.4.79 | 2026-09-25 | MIT OR Apache-2.0 | FFI, Promise→Future | pinned together (`=0.2.129`). |
| `gloo-file` | 0.4.0 | 2026-03-25 | MIT OR Apache-2.0 | `Blob`, `File`, `ObjectUrl`, `FileReader` futures | download = `Blob` → `ObjectUrl` → `<a download>` click. |
| `gloo-storage` | 0.4.0 | 2026-03-25 | MIT OR Apache-2.0 | `LocalStorage`/`SessionStorage` with serde | 5–10 MB quota; fine for prefs/recent files, not documents. |
| `gloo-utils`, `gloo-timers` | 0.3.0 / 0.4.0 | 2026-03-25 | MIT OR Apache-2.0 | window/document helpers, timers | |
| `idb` | 0.6.5 | 2025-12-29 | MIT/Apache-2.0 | futures-based IndexedDB | more recently maintained than `rexie`. |
| `rexie` | 0.6.2 | 2024-08-12 | MIT/Apache-2.0 | IndexedDB wrapper | stale; prefer `idb`. |
| `arboard` | 3.7.0 | 2026-10-15 | MIT OR Apache-2.0 | desktop clipboard (text + image) | **no wasm32**; web uses Clipboard API via `web-sys`/`eval`. |
| `dioxus-sdk` (`dioxus-sdk-storage`, `-window`, `-time`) | 0.7.0 | 2026-10-16 | MIT OR Apache-2.0 | cross-platform storage/theme/window-size hooks | README: "still under development. Expect breaking changes!" No clipboard or file module today. |

**File System Access API** (`showSaveFilePicker`, `showOpenFilePicker`): MDN marks it "Limited availability — not Baseline", secure context + transient user activation required; it is Chromium-only in practice (Firefox and Safari do not implement the pickers) **(browser list unverified beyond MDN's Baseline statement)**. **OPFS** (`navigator.storage.getDirectory()`) is broadly available and is the right place for autosave/large documents on web; IndexedDB via `idb` is the portable fallback. Strategy: capability-detect at runtime — FS Access → "Save/Save As" with a real handle; otherwise → `<a download>` blob (Firefox/Safari) + OPFS/IDB autosave. https://developer.mozilla.org/en-US/docs/Web/API/Window/showSaveFilePicker

**Print:** `window.print()` through `document::eval` on both platforms; use a dedicated print route/stylesheet with `@page { size: A4; margin: 0 }` and an SVG sized in `mm` so true-scale printing works without rasterisation. Fidelity varies per webview (see §11); the PDF export path (§4) is the reliable alternative for poster tiling.

---

## 3. Geometry crates

Pipeline: centreline (Bézier/arc) → ribbon offset (±w/2) → true under-gap geometry (cut ribbon at crossings, trim by gap) → boolean union for stencils / bridges → polygonal (and arc-polyline) output for DXF/laser/CNC.

| crate | version | last update | licence | role in pipeline | notes / risks |
|---|---|---|---|---|---|
| **`kurbo`** | 0.13.1 | 2026-05-13 | Apache-2.0 OR MIT | vocabulary types (`Point`, `Vec2`, `Affine`, `BezPath`, `PathSeg`, `Arc`, `CubicBez`), arc-length, nearest point, curvature, extrema, `flatten`, `dash`, `fit_to_bezpath`, `simplify`; **`offset::offset_cubic`** (single-cubic offset, "new technique designed for robustness and speed"), **`stroke`/`stroke_with`** (stroke → fill outline with caps/joins; "based on computing parallel curves and adding joins and caps, rather than the rigorously correct parallel sweep"), `expand_path` | MSRV 1.85; `std` default, **`libm` feature for `no_std`** (needs `alloc`); `serde` feature; `schemars` feature targets **schemars ^0.8**, not 1.x; `mint`/`euclid` conversions. Linebender-maintained, 57 M downloads. |
| `lyon` (umbrella) / `lyon_path` / `lyon_tessellation` / `lyon_algorithms` / `lyon_geom` | 1.0.19 / 1.0.19 / 1.0.23 / 1.0.22 / 1.0.20 | 2026-10-20 | MIT OR Apache-2.0 | fill/stroke **tessellation to triangle meshes** for GPU; hatching, path walking, measuring | built on `euclid` 0.22; stroke tessellator outputs triangles, not outlines → not for export geometry. Use only if we add a wgpu/WebGL view. |
| **`flo_curves`** | 0.8.1 | 2026-08-25 | **Apache-2.0 only** | cubic Bézier **offsetting** (`offset`, `offset_lms_sampling`, `offset_scaling`, `offset_lms_subdivisions`), curve–curve intersection (Bézier clipping), `stroke_path`, **path arithmetic on curves** (`path_add`, `path_sub`, `path_intersect`, `path_cut`, `path_remove_interior_points`), `vectorize`/`rasterize`, flood fill | paths must be non-self-intersecting (effectively even-odd); single maintainer; 92 % documented; tolerance-driven. Apache-2.0-only is compatible with our dual licence but is not itself dual. |
| **`i_overlay`** (+ `i_shape` 5.0.0 MIT, `i_float` 5.0.0) | 9.1.0 | 2026-10-14 | MIT OR Apache-2.0 | **polygon booleans** (union/intersect/difference/xor) on polygons with holes and self-intersections, fill rules, `simplify_shape` for n-ary union, **buffering** (`StrokeOffset`, `OutlineOffset` with butt/square/round/custom caps, bevel/miter/round joins, variable-width stroke), polyline clip/slice, spatial predicates, **`EdgeOverlay` edge-provenance** (keep layer/material ids through booleans), OGC-valid output option, int (i16/i32/i64) and float (f32/f64) APIs, optional rayon (`allow_multithreading`) | MSRV 1.88; integer core → deterministic cross-platform results (`MathMode::Integer` default for stroke); tagged `no-std` and `wasm` on GitHub; **the boolean engine used by `geo`**. Docs coverage 58 %. Coordinates must fit ±2^(N−2) after scaling — choose a fixed scale (e.g. 1 unit = 1 µm) explicitly. Sister crates: `i_curve` 0.2.0 (Bézier booleans, very new, 329 downloads), `x_overlay` 0.1.2 (orthogonal). |
| **`cavalier_contours`** | 0.9.0 | 2026-08-20 | MIT OR Apache-2.0 | **arc-aware polylines (bulge)**: parallel offset of open/closed/self-intersecting polylines, multi-polyline offset with islands, two-polyline booleans, area/length/winding, AABB index; C FFI; WASM demo | MSRV 1.88; limitations: **round joins only** for offsets; bulge ≤ half-circle per segment; booleans only between two closed non-self-intersecting polylines; multi-offset expects non-intersecting closed sets. Ideal for **DXF `LWPOLYLINE` with arcs** and CNC/plotter output where true arcs beat flattened Béziers. |
| `geo` / `geo-types` | 0.33.1 / 0.7.20 | 2026-04-20 / 2026-08-02 | MIT OR Apache-2.0 | GIS-style algorithms (area, centroid, simplification, booleans via i_overlay) | MSRV 1.88; heavier dependency tree; not needed if we use i_overlay directly. |
| `geo-booleanop` | 0.3.2 | **2020-06-27** | MIT | Martinez–Rueda booleans | **unmaintained; do not use.** |
| `parry2d` | 0.31.1 | 2026-09-18 | Apache-2.0 | collision detection | not needed. |
| `nalgebra` | 0.35.0 | 2026-05-24 | Apache-2.0 | general linear algebra | MSRV 1.89; overkill for 2D; useful if we do force relaxation with sparse solves (feature A4). |
| `glam` | 0.34.1 | 2026-10-06 | MIT OR Apache-2.0 | fast f32/f64 vectors/matrices | good for the 3D extrusion/ring-wrap path (E6); kurbo for 2D. |
| `euclid` | 0.22.14 | 2026-03-18 | MIT OR Apache-2.0 | typed-unit geometry | only as lyon's dependency. |
| `bezier-rs` (Graphite) | 0.5.0 | 2025-08-15 | MIT OR Apache-2.0 | Bézier ops incl. offset/outline, booleans on subpaths | alternative to flo_curves; slower release cadence. |

**Recommended geometry split**
- `kurbo` is the vocabulary everywhere (public API of `knotwork-geom`), with `libm` feature available for `no_std`.
- Curve stage: build centrelines as `kurbo::BezPath` (arc+line, Bézier families, Hobby → Bézier). Ribbon outlines via `kurbo::stroke` for display quality (fast, good joins) — this is "stroke → fill" and is exactly what ribbon rendering needs.
- Fabrication stage: flatten with `kurbo::flatten` at an explicit tolerance in mm (e.g. 0.02–0.05 mm) **or** convert to arc-polylines (biarc fit — hand-rolled, or sample + `cavalier_contours` arc fitting **(no verified biarc fitter in these crates)**), then do under-gap trimming, pencil/kerf offset and union with `i_overlay` (float API over a fixed scale, `simplify_shape` for the n-ary union of ribbon pieces, `OutlineOffset` for kerf/pencil offset, `EdgeOverlay` to carry cut/score/engrave layer ids through booleans).
- Use `cavalier_contours` when the target wants arcs (DXF for CNC/laser, plotters): offset the arc-polyline centreline directly; bulge representation maps 1:1 onto DXF `LWPOLYLINE`.
- `flo_curves` is the fallback for true curved booleans (keeping Béziers through union) if a vector-editor-quality SVG export of stencils is wanted; otherwise polygon output at fine tolerance is simpler and more robust (i_overlay is integer-exact).

---

## 4. Rendering and export crates

| crate | version | last update | licence | role | notes / risks |
|---|---|---|---|---|---|
| `svg` | 0.18.0 | **2024-09-27** | Apache-2.0 OR MIT | SVG composer/parser | stable but slow-moving; emitting SVG by hand with `std::fmt::Write` (or `quick-xml`) gives full control over `mm` viewBox, grouping and embedded source; parser side useful for importing SVG paths (F2). |
| `usvg` / `resvg` | 0.49.0 | 2026-10-24 | Apache-2.0 OR MIT | SVG → tree → PNG in pure Rust | MSRV 1.85; README: "guaranteed to work everywhere where you can compile the Rust itself, including WASM"; **reproducible pixel-identical output across platforms** (perfect for golden tests); no native text — text requires `fontdb` 0.24.0 + an embedded font; no animation. ~5 MB CLI; expect ~1–2 MB WASM contribution. |
| `tiny-skia` | 0.12.0 | 2026-02-02 | **BSD-3-Clause** | CPU rasteriser under resvg | permissive, but a third licence to list. |
| `vello_cpu` | 0.3.0 | 2026-10-02 | Apache-2.0 OR MIT | CPU renderer (SIMD + threads), "most mature" Vello | MSRV 1.89; alternative rasteriser for PNG/GIF frames; shares the `peniko`/`kurbo` types we already use. |
| `vello_gpu` | 0.3.0 | 2026-10-02 | Apache-2.0 OR MIT | GPU renderer with **WebGL2 backend** and wgpu, no compute shaders | young (16 k downloads); viable future path for a canvas view in the browser without WebGPU. |
| `vello` (compute) | 0.11.0 | 2026-10-02 | Apache-2.0 OR MIT | compute-shader renderer, now under `research/` | experimental; **do not depend on it for v1.** |
| `peniko` | 0.6.1 | 2026-05-15 | Apache-2.0 OR MIT | brush/colour/style types | pairs with kurbo; use for style model if we adopt vello later. |
| `pdf-writer` (typst) | 0.15.0 | 2026-05-27 | MIT OR Apache-2.0 | low-level PDF writer | full control, small; need to write page/graphics ops ourselves. |
| **`krilla`** / `krilla-svg` | 0.8.2 / 0.8.1 | 2026-06-04 | MIT OR Apache-2.0 | high-level PDF: paths, fills/strokes, transforms, clips, masks, gradients, images, text, outlines, **PDF/A-1…4, PDF/UA tagged PDF**, versions 1.4–2.0; SVG → PDF via `krilla-svg` (uses usvg) | **MSRV 1.92** (highest in this list); zero unsafe; tested against 6 viewers; optional rayon. Exactly what multipage true-scale/poster-tiled PDF (E2) needs. |
| `printpdf` | 0.12.8 | 2026-09-05 | MIT | PDF read/write on `lopdf`, print-oriented | MSRV 1.88; alternative if krilla's MSRV is a problem. |
| `dxf` (IxMilia) | 0.6.2 | 2026-10-03 | MIT | read/write DXF (and DXB), entities incl. `LwPolyline` with `LwPolylineVertex` (bulge), layers, blocks | references R10–R2014 specs; **13.7 % documented**; depends on `image`, `chrono`, `uuid` (weight). Supported `AcadVersion` list not verified — write R12/R2000 for laser tools **(unverified)**. |
| `stl_io` | 0.11.0 | 2026-03-15 | MIT | STL read/write | MSRV 1.85; fine. `nom_stl` 0.2.2 (2021) is dead. |
| `threemf` (hannobraun) | 0.8.1 | 2026-10-20 | **0BSD** | 3MF write (basic mesh) and a `read` entry point | docs say "limited to writing … only the most basic features"; 21.9 % documented; depends on `zip` 9 + `quick-xml`. Enough for mesh export. |
| `tobj` | 4.0.5 | 2026-08-02 | MIT | OBJ loader | OBJ *writing* is trivial by hand; `obj` 0.10.2 (2020) is stale. |
| `image` | 0.25.10 | 2026-03-10 | MIT OR Apache-2.0 | PNG/JPEG/GIF/WebP encode/decode, resize | MSRV 1.88; disable default features to shrink WASM. |
| `png` | 0.18.1 | 2026-02-14 | MIT OR Apache-2.0 | PNG codec; text chunks for embedding the source model (`tEXt`/`iTXt`) | API for text chunks exists via `Info`/encoder **(exact method names unverified)**. |
| `gif` | 0.14.2 | 2026-04-09 | MIT OR Apache-2.0 | GIF encoder (animation C7) | |
| `apng` | 0.3.4 | 2024-02-14 | — | APNG encoder, "tiny yet" | low activity; consider writing APNG frames with `png` ourselves. |
| `qrcode` | 0.14.1 | 2024-07-05 | MIT OR Apache-2.0 | QR for share codes (G2) | stable, renders to SVG/image. |

---

## 5. Model and serialisation

| crate | version | last update | licence | role | notes |
|---|---|---|---|---|---|
| `serde` | 1.0.229 | 2026-07-18 | MIT OR Apache-2.0 | derive everywhere; `default-features = false, features = ["alloc","derive"]` in core | |
| `ron` | 0.12.2 | 2026-06-22 | MIT OR Apache-2.0 | human-readable document format candidate | enums/tuples read well; less tooling than JSON. |
| `toml` | 1.1.8+spec-1.1.0 | 2026-10-09 | MIT OR Apache-2.0 | style packs / presets / config | poor for deep nested arrays-of-structs (the graph). |
| `serde_json` | 1.0.154 | 2026-10-11 | MIT OR Apache-2.0 | server API, embedding in SVG `<metadata>`/PNG text, JS interop | |
| `schemars` | 1.2.3 | 2026-10-12 | MIT | JSON Schema from the document types (publishable spec, validation in other languages) | **kurbo's `schemars` feature is for 0.8.x** → define our own serialisable geometry DTOs instead of serialising kurbo types directly. |
| `semver` | 1.0.28 | 2026-04-04 | MIT OR Apache-2.0 | `format_version` field + migration chain | |
| `uuid` | 1.29.0 | 2026-10-23 | MIT OR Apache-2.0 | document/share ids | v4 on wasm32 needs `getrandom` with `wasm_js` (enable in the *app*, not the library) or feed `uuid::Builder` from our own RNG. |
| `slotmap` | 1.1.1 | 2025-12-06 | **Zlib** | generational keys for vertices/edges/half-edges with O(1) removal and stable IDs | `no_std` capable; `serde` feature. |
| `generational-arena` | 0.2.9 | 2023-05-22 | — | same idea | stale; prefer slotmap. |
| `indexmap` | 2.14.2 | 2026-09-05 | Apache-2.0 OR MIT | deterministic iteration order for maps (reproducible rendering/tests) | `no_std` with `alloc`. |
| `petgraph` | 0.8.3 | 2025-09-30 | MIT OR Apache-2.0 | generic graph algorithms, `unionfind::UnionFind` | no rotation system / half-edge; useful for connectivity, planarity checks, exporting to Graphviz. |

**Half-edge vs petgraph:** the knot model needs a *rotation system* (cyclic order of darts around each vertex) and face traversal — hand-roll a half-edge/dart structure on `slotmap` keys (`DartKey`, `VertexKey`, `FaceKey`) with `next`, `twin`, `vertex`, `edge_state`. Use petgraph only for analysis (components, cycles) by building a view, or write the small algorithms directly (strand tracing is a dart permutation walk anyway).

---

## 6. Algorithms and support

| crate | version | last update | licence | role | notes |
|---|---|---|---|---|---|
| `rand` / `rand_chacha` | 0.10.3 / 0.10.0 | 2026-09-20 / 2026-02-02 | MIT OR Apache-2.0 | seeded generation (A10); `ChaCha8Rng::seed_from_u64` for reproducible seeds across platforms | `rand_core` 0.10. Core crate should use `rand_core` + `rand_chacha` only (no OS entropy). |
| `getrandom` | 0.4.3 | 2026-09-09 | MIT OR Apache-2.0 | OS entropy | on `wasm32-unknown-unknown` requires `wasm_js` feature; docs: "strongly recommend against enabling this feature in libraries" → enable only in the web app crate. |
| `num-integer` | 0.1.47 | 2026-08-12 | MIT OR Apache-2.0 | `gcd`, `lcm` for grid strand-count theorems | `no_std`. |
| `ena` | 0.14.4 | 2026-02-10 | MIT OR Apache-2.0 | union-find (rustc's) | or `petgraph::unionfind`; `union-find` 0.4.4 (2026-04-07) also live; `disjoint-sets` 0.4.2 (2018) stale. A 30-line hand-rolled DSU is also fine for `no_std`. |
| `rayon` | 1.12.0 | 2026-04-14 | MIT OR Apache-2.0 | parallel batch render/analysis on native/CLI/server | **not available on wasm32 by default**. |
| `wasm-bindgen-rayon` | 1.3.0 | 2024-12-21 | Apache-2.0 | Rayon on the web via Workers + SharedArrayBuffer | needs **nightly** (`build-std` with atomics), COOP/COEP headers, `--target web`; README tested with `nightly-2025-11-15`. Treat as out of scope for v1; design the core so heavy ops are chunkable/async instead. |
| `proptest` / `quickcheck` | 1.12.0 / 1.1.0 | 2026-10-10 / 2026-02-10 | MIT OR Apache-2.0 | property tests from theorems (I1) | proptest has better shrinking & strategies for graphs. |
| `insta` | 1.49.0 | 2026-10-03 | Apache-2.0 | snapshot tests (SVG text, RON documents, PNG via resvg's deterministic output) | `cargo-insta` for review. |
| `criterion` / `divan` | 0.8.2 / 0.1.21 | 2026-02-04 / 2025-04-10 | Apache-2.0 OR MIT / — | benchmarks (200×200 grid budget, I2) | divan is simpler; criterion is standard. |
| `cargo-nextest` | 0.9.149 | 2026-10-20 | — | faster test runner for CI | |
| `cargo-llvm-cov` | 0.9.1 | 2026-09-06 | — | coverage | |

---

## 7. i18n and accessibility

| crate | version | last update | licence | notes |
|---|---|---|---|---|
| `fluent` | 0.17.0 | 2025-05-23 | Apache-2.0 OR MIT | Mozilla Fluent (plurals, gender, number formats); the right choice for hu/de/fr/it/es. |
| `fluent-templates` | 0.15.1 | 2026-08-05 | MIT/Apache-2.0 | loader/`static_loader!` with embedded `.ftl`. |
| `dioxus-i18n` | 0.6.0 stable; **0.7.0-alpha.1** (2026-10-15) | 2026-10-15 | MIT | Fluent-based hooks for Dioxus; linked from the official 0.7 docs. Which stable version supports Dioxus 0.7 **(unverified)** — the alpha suggests 0.7 support is still settling. Fallback: use `fluent` directly with a `Signal<Locale>` in context. |
| `rust-i18n` | 4.2.4 | 2026-09-29 | MIT | YAML/TOML compile-time strings; simpler but no Fluent grammar. |
| `accesskit` | 0.25.1 | 2026-09-25 | MIT OR Apache-2.0 | platform a11y tree; **only relevant for Dioxus Native/Blitz**. Webview and web get accessibility from the browser engine for free (ARIA attributes in `rsx!`, including on `<svg>` children: `role`, `aria-label`, `<title>`/`<desc>`). Dioxus Primitives (0.7) ship ARIA-equipped components. |

Keyboard-only editing and screen-reader labels (B11) are therefore ordinary web a11y work; the SVG canvas needs a parallel semantic layer (e.g. an off-screen list of strands/crossings with `aria-live` status) because SVG paths alone are not navigable.

---

## 8. Undo/redo and CRDT

| crate | version | last update | licence | WASM | notes |
|---|---|---|---|---|---|
| `undo` | 0.52.0 | 2025-03-08 | MIT OR Apache-2.0 | yes (`no_std`+`alloc` feature) | command pattern: `Edit` trait with `merge`, `Record` (linear) and `History` (tree), checkpoints, saved-marker, `serde`. Good fit for B5 history panel. Alternative: store an immutable document per step (documents are small; `im`-style structural sharing not needed at 200×200). |
| `loro` | 1.17.1 | 2026-10-22 | MIT | official JS/WASM bindings (`loro-crdt` on npm), Swift | movable tree, movable list, LWW map, rich text, time travel, shallow snapshots. Most active; best match for a graph document (tree + maps). |
| `yrs` | 0.28.0 | 2026-09-17 | MIT | `ywasm` **(unverified this pass)** | Yjs port; huge ecosystem of providers. |
| `automerge` | 0.12.0 | 2026-09-16 | MIT | JS via `@automerge/automerge` **(unverified)** | 1.0 alphas/betas were **yanked** (2025); 0.12 is the line to use. |

Design implication now, even though G5 is far-future: make every edit a serialisable *operation* (the `undo::Edit` object) that targets stable `slotmap` ids rather than indices; that same op log is what a CRDT layer would replay later.

---

## 9. Server side

| crate | version | last update | licence | MSRV | notes |
|---|---|---|---|---|---|
| `axum` | 0.8.9 | 2026-04-14 | MIT | 1.80 | Dioxus fullstack *is* axum; server functions can be mounted into our own router. |
| `tokio` | 1.54.1 | 2026-10-21 | MIT | — | |
| `sqlx` | 0.9.0 | 2026-05-21 | MIT OR Apache-2.0 | **1.94** | compile-time checked SQL, SQLite + Postgres from one codebase. |
| `sea-orm` | 2.0.4 | 2026-09-27 | MIT OR Apache-2.0 | **1.94** | ORM on sqlx. |
| `diesel` | 2.3.14 | 2026-10-07 | MIT OR Apache-2.0 | 1.86 | sync; mature. |
| `rusqlite` | 0.41.0 | 2026-10-24 | MIT | — | bundled SQLite; simplest for a single-node service. |
| `tokio-postgres` | 0.7.18 | 2026-06-12 | MIT/Apache-2.0 | — | |
| `axum-login` | 0.18.0 | 2025-07-20 | MIT | — | sessions + auth; check axum 0.8 compatibility of the release you pin **(unverified)**. |
| `oauth2` | 5.0.0 | 2025-01-21 | MIT/Apache-2.0 | — | GitHub/Google login. |
| `tower_governor` | 0.8.0 | 2025-08-14 | MIT OR Apache-2.0 | — | rate limiting for the render API. |
| `object_store` | 0.14.2 | 2026-09-15 | MIT/Apache-2.0 | 1.85 | S3/GCS/Azure/local abstraction for rendered assets. `aws-sdk-s3` 1.155.0 if S3-only. |
| `shuttle-runtime` | 0.57.0 | 2025-09-11 | — | — | Shuttle PaaS; release cadence slowed. |
| `worker` (Cloudflare) | 0.8.7 | 2026-09-25 | Apache-2.0 | — | Rust Workers; Dioxus 0.7 fullstack supports wasm32 server builds. Rendering with resvg in a Worker is feasible but CPU/memory-limited; DB would be D1/KV. |

**Dioxus fullstack vs separate axum:** use Dioxus fullstack for the *app* server (SSR of gallery/share pages, server functions for save/load/share) and mount extra plain-axum routes for the render API (`GET /api/render/{id}.svg|png|pdf`) in the same binary via `dioxus::serve`/custom router (docs: "Router and State", "Middleware"). SQLite (rusqlite or sqlx-sqlite) for v1 single-node; Postgres only if multi-node. Deployment: a Docker image (web assets + server binary + fonts) on Fly.io or any VPS; `dx build --platform web --release` + `cargo build --release --features server`. The render service reuses `knotwork-render` and `resvg`/`krilla` directly — no browser needed.

---

## 10. Workspace and packaging

| tool/crate | version | last update | licence | notes |
|---|---|---|---|---|
| `wasm-pack` | 0.15.0 | 2026-05-15 | MIT OR Apache-2.0 | npm packaging of `knotwork-wasm` bindings (H3). |
| `wasm-bindgen-cli` | 0.2.129 | 2026-09-25 | MIT OR Apache-2.0 | must match the `wasm-bindgen` crate version exactly; `dx` manages its own copy. |
| `trunk` | 0.22.0 | 2026-10-20 | — | alternative WASM bundler; not needed with `dx`. |
| `maturin` / `pyo3` | 1.15.0 / 0.30.1 | 2026-08-27 / 2026-10-14 | MIT OR Apache-2.0 | Python bindings later; pyo3 MSRV 1.85. |
| `cargo-dist` ("dist") | 0.32.0 | 2026-05-22 | MIT OR Apache-2.0 | tag-driven GitHub Releases with installers for the CLI; generates its own CI. |
| `cross` | 0.2.5 | **2023-02-04** | — | last *release* is stale though the repo is active; GitHub Actions native runners (ubuntu/macos/windows) are preferable for desktop bundles anyway. |
| `cargo-deny` | 0.20.2 | 2026-07-09 | MIT OR Apache-2.0 | licence allow-list, advisories, duplicate versions. |
| `cargo-about` | 0.9.2 | 2026-08-18 | MIT OR Apache-2.0 | generate the third-party licence page for the app. |
| `twiggy` | 0.8.0 | 2025-06-15 | Apache-2.0/MIT | WASM size profiler. |
| `wasm-opt` (crate) | 0.116.1 | 2024-03-31 | MIT/Apache-2.0 | stale binding; use the binaryen binary — `dx` already invokes wasm-opt in release. |
| `rhai` / `mlua` | 1.27.0 / 0.12.2 | 2026-10-21 / 2026-10-03 | MIT OR Apache-2.0 / MIT | scripting (H4, far future); rhai is pure Rust and WASM-friendly. |

**Workspace layout (convention + `dx` multi-package serve):**

```
knotwork/
  Cargo.toml              # [workspace], resolver = "3", shared [workspace.dependencies], rust-version
  crates/
    knotwork-core/            # model, topology, theorems — no_std + alloc, no I/O
    knotwork-geom/            # curves, ribbons, offsets, booleans (kurbo, i_overlay, cavalier_contours)
    knotwork-render/          # style model → SVG string / vello scene; feature "raster" (resvg)
    knotwork-fab/             # units, stencil checks, layers, DXF/STL/3MF/PDF emitters (feature-gated)
    knotwork-format/          # document (RON/JSON), compact code, importers; schemars behind a feature
    knotwork-platform/        # trait FileStore/Clipboard/Print + cfg(wasm32)/native impls
  apps/
    knotwork-app/             # Dioxus GUI; features: web, desktop, mobile, server
    knotwork-cli/             # clap 4.6.7
    knotwork-server/          # optional: axum + fullstack server, render API (or feature of knotwork-app)
  bindings/
    knotwork-wasm/            # wasm-bindgen API for npm
    knotwork-py/              # pyo3/maturin (later)
```

Feature-flag conventions: `std` (default) / `alloc`-only in `knotwork-core`/`knotwork-geom` (kurbo `libm`); `serde` optional; `raster` (resvg), `pdf` (krilla), `dxf`, `mesh` (stl_io/threemf) optional in `knotwork-fab`/`knotwork-render` so the WASM build can exclude them; `parallel` (rayon) off on wasm32. Set `[workspace.package] rust-version` to the max MSRV of enabled deps — **1.94 if sqlx/sea-orm are used, 1.92 for krilla**, otherwise 1.89 (vello/nalgebra).

CI (GitHub Actions): matrix jobs — `cargo test --workspace` (ubuntu), `cargo clippy -D warnings`, `cargo deny check`, `cargo test -p knotwork-core --no-default-features --features alloc`, `wasm-bindgen-test` for `knotwork-platform` web shims (headless Chrome), `dx build --platform web --release` + size budget check (fail if `.wasm` > budget), `dx bundle --platform desktop` on ubuntu/macos/windows, Playwright E2E on web, `dist` release on tags for the CLI.

Licensing: **MIT OR Apache-2.0** for all our crates (matches kurbo, dioxus, i_overlay, serde). Dependency licences seen: Apache-2.0-only (flo_curves, nalgebra, tao, insta, wasm-bindgen-rayon), BSD-3-Clause (tiny-skia), Zlib (slotmap), 0BSD (threemf), MIT (rfd, dxf, axum, schemars, loro). All permissive; `cargo-deny` allow-list = `MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, Zlib, 0BSD, ISC, Unicode-3.0, MPL-2.0 (check)`.

---

## 11. Risks

1. **Webview differences across OSes.** Three engines (WebView2/WKWebView/WebKitGTK). Expect differences in SVG filter/`mix-blend-mode` support, `@page` handling, print scaling, and GPU canvas. Mitigation: no filters in the editor view; PDF export via krilla is the canonical print path; CI screenshot tests per OS via Playwright (web) and manual desktop matrix.
2. **WASM threading.** Not available without nightly + COOP/COEP (`wasm-bindgen-rayon`). Mitigation: make long operations incremental (grid relax, random search) and run them in chunks via `use_future`/`spawn` with yielding; offer the server render API for heavy exports.
3. **SVG DOM performance at 10k nodes.** Mitigation (see §1): per-strand paths, memoised `d` strings, viewport culling, LOD during drag, `dangerous_inner_html` swap, optional canvas on web only. Set a measurable budget: 200×200 grid interactive at ≥30 fps on a 2020 laptop.
4. **Font rendering in resvg.** No system fonts on WASM; embed one small open font (e.g. a subset) for labels/registration text, or render text as paths from the app. Text needs are small (counts, labels, registration marks).
5. **Printing fidelity from webview.** `window.print()` may add headers/footers, scale-to-fit, or ignore `@page size`. Mitigation: "Print" produces a PDF (krilla) and opens it; browser print is a convenience only; true-scale verification mark (a 100 mm ruler) on every print sheet.
6. **Web save-as.** Only Chromium has `showSaveFilePicker`; Firefox/Safari get download-to-Downloads plus OPFS autosave. UX must explain "where did my file go".
7. **Dioxus API churn.** 0.x minors break; 0.8 alphas already out; Subsecond only hot-patches the tip crate; `dioxus-sdk` and `dioxus-i18n` lag the core. Mitigation: isolate Dioxus to `apps/knotwork-app` and thin hooks; pin minor; one owner tracks releases.
8. **MSRV spread.** krilla 1.92, sqlx/sea-orm 1.94 vs kurbo/resvg 1.85. Keep high-MSRV crates out of the core libraries so `knotwork-core` stays usable by conservative downstreams.
9. **Single-maintainer geometry crates.** flo_curves, cavalier_contours, i_overlay, dxf each have one primary owner. Mitigation: wrap each behind our own `knotwork-geom` traits so one can be swapped; vendor/fork on abandonment (all permissive).
10. **Integer-scaling pitfalls in i_overlay.** Must choose a fixed scale that keeps coordinates within ±2^(N−2); large posters in µm exceed i32 → use the i64 engine or mm×1000 with bounds checks.
11. **Floating-point determinism across WASM/native.** Golden-image tests must rasterise with resvg (reproducible) rather than compare browser screenshots; geometry comparisons need tolerances or integer-domain checks.

---

## Recommended stack (v1)

- **GUI:** `dioxus = "0.7"` (web + desktop; `mobile` feature later), `dioxus-router` with `#[wasm_split]` for non-editor routes, Stores/signals for state, SVG-in-DOM editor with per-strand paths + culling/LOD, `document::eval` for print/clipboard/FS-Access; `dx` for build/bundle; Tailwind optional.
- **Platform shims (`knotwork-platform`):** `rfd` 0.17 (desktop dialogs, web open), `web-sys` 0.3.106 + `gloo-file` 0.4 (download, FS Access `create_writable`, OPFS), `idb` 0.6 (IndexedDB autosave), `gloo-storage` 0.4 (prefs), `arboard` 3.7 (desktop clipboard) / Clipboard API (web).
- **Geometry:** `kurbo` 0.13 (types, flatten, stroke/offset), `i_overlay` 9.1 (booleans, buffering, edge provenance), `cavalier_contours` 0.9 (arc polylines/offsets for DXF/CNC); `glam` 0.34 only in the 3D extrusion module.
- **Rendering/export:** hand-written SVG emitter (optionally `svg` 0.18 for parsing imports), `resvg`/`usvg` 0.49 (PNG, golden tests), `krilla` 0.8 (PDF, tiled posters, PDF/A), `dxf` 0.6, `stl_io` 0.11, `threemf` 0.8, `image` 0.25 + `gif` 0.14, `qrcode` 0.14.
- **Model:** `serde` 1 + `ron` 0.12 (document) + `serde_json` 1 (API/embedding), `schemars` 1.2 (schema, via own DTOs), `semver` 1, `slotmap` 1.1 (ids), `indexmap` 2, hand-rolled half-edge; `undo` 0.52 for history.
- **Algorithms:** `rand_core`/`rand_chacha` 0.10 (seeded), `num-integer` 0.1, own DSU or `ena` 0.14, `rayon` 1.12 native-only; tests with `proptest` 1.12, `insta` 1.49, `criterion` 0.8, `wasm-bindgen-test` 0.3; `cargo-nextest`.
- **i18n/a11y:** `fluent` 0.17 + `fluent-templates` 0.15 (via `dioxus-i18n` if its 0.7 release is stable at build time, else direct), ARIA in RSX, Dioxus Primitives for widgets.
- **Server (optional):** Dioxus fullstack on `axum` 0.8 + extra axum routes for the render API, `rusqlite` 0.41 (or `sqlx` 0.9 if MSRV 1.94 is acceptable), `axum-login` 0.18 + `oauth2` 5, `tower_governor` 0.8, `object_store` 0.14; Docker on Fly.io/VPS.
- **Tooling:** Cargo workspace (layout above), `cargo-deny` 0.20, `cargo-about` 0.9, `twiggy` 0.8, `dist` 0.32 for CLI releases, GitHub Actions matrix; MIT OR Apache-2.0.

## Alternatives considered

- **Canvas/WebGL editor (lyon or vello_gpu)** — rejected for v1: two code paths (desktop cannot call web-sys), loses free hit-testing/a11y/print; revisit if SVG profiling fails or when Dioxus Native matures.
- **Dioxus Native / Blitz** — too young ("nascent", 0.3.0-beta DOM); watch for 0.8.
- **Tauri + Dioxus-web** — would give web-sys on desktop at the cost of IPC and a second framework; only if the single-codebase SVG approach hits a desktop-only wall.
- **flo_curves for curved booleans** — kept as fallback; integer-exact polygon booleans (i_overlay) are more robust for fabrication; `i_curve` is too new.
- **geo** — unnecessary indirection over i_overlay; heavier deps.
- **printpdf** instead of krilla — fallback if MSRV 1.92 is a problem.
- **sea-orm/diesel** vs raw `rusqlite`/`sqlx` — v1 schema is tiny (users, documents, shares); an ORM is not justified.
- **loro/yrs/automerge now** — defer; only design the op log to be CRDT-ready.
- **wasm-bindgen-rayon** — nightly + COOP/COEP; defer.
- **rust-i18n** — simpler than Fluent but lacks plural/gender grammar needed for hu/de/fr.
- **generational-arena, geo-booleanop, nom_stl, obj, rexie, cross (release)** — stale; replaced by slotmap, i_overlay, stl_io, hand-written OBJ, idb, native runners.

## Architecture implications

**What must be in the core crates to stay WASM/`no_std`-friendly**
- `knotwork-core`: `#![no_std]` + `extern crate alloc`; only `slotmap`, `indexmap` (alloc), `num-integer`, `rand_core`/`rand_chacha`, optional `serde`. No time, threads, filesystem, OS RNG, or `f64` libm calls beyond `kurbo` with `libm`. All randomness is injected (`&mut impl RngCore`); all ids are generational keys; all theorem checks are pure functions returning structured results (for the "Explain" panel and property tests).
- `knotwork-geom`: `kurbo` (`libm` feature for `no_std`), `i_overlay` (declared `no-std`), `cavalier_contours` (std — gate behind `std` feature or confirm `no_std` **(unverified)**). Deterministic by construction: fixed integer scale for booleans, explicit tolerances in mm, no parallel iteration order dependence. Expose traits (`Offsetter`, `Booleans`) so backends can be swapped.
- `knotwork-render`: pure "scene → SVG string" and "scene → vello/peniko display list"; rasterisation (`resvg`) behind `raster` feature; fonts embedded, never system fonts.
- `knotwork-fab`/`knotwork-format`: emitters write to `impl core::fmt::Write`/`&mut Vec<u8>`, never to paths; `std::fs` only in the CLI/platform layer. Heavy formats (`krilla`, `dxf`, `threemf`) behind features so the WASM editor build excludes them or loads them via `#[wasm_split]` routes.
- Everything long-running exposes an *incremental* API (`step()`/iterator) so the GUI can yield between frames without threads.

**Where platform shims live**
- `knotwork-platform` defines traits (`DocumentStore`: open/save/save-as/autosave/list-recent; `Clipboard`; `Printer`; `Share`) with two implementations selected by `cfg(target_arch = "wasm32")`: web (`web-sys`/`gloo`/`idb`, capability-detected FS Access → download fallback, OPFS autosave) and native (`rfd`, `std::fs`, `arboard`, OS print via PDF-and-open). The Dioxus app only talks to the traits, provided through context, so the editor UI is identical on both platforms and the shims are unit-testable (`wasm-bindgen-test` in Chrome; plain `cargo test` natively).
- Dioxus-specific glue (hooks, components, eval scripts) stays in `apps/knotwork-app`; nothing in `crates/` depends on `dioxus`, so 0.7→0.8 migration touches one crate.
- The server crate reuses `knotwork-render`/`knotwork-fab` with the `raster`/`pdf` features on — the render API is the same code the CLI runs.

---

### Sources fetched

crates.io API (`/api/v1/crates/<name>` and `/versions`) for every crate in the tables, 2026-10-24.
Dioxus: https://dioxuslabs.com/learn/0.7/ · /guides/platforms/web · /guides/platforms/desktop · /guides/platforms/mobile · /essentials/fullstack/server_functions · /essentials/fullstack/ssr · /essentials/ui/assets · /essentials/ui/hotreload · /essentials/ui/escape · /essentials/basics/collections · /guides/tips/optimizing · /guides/tools/configure · /guides/testing/web · /guides/utilities/internationalization · https://dioxuslabs.com/blog/release-070/ · https://raw.githubusercontent.com/DioxusLabs/sdk/main/README.md
Geometry: https://docs.rs/kurbo/latest/kurbo/ · /kurbo/offset/ · /kurbo/fn.stroke.html · https://docs.rs/flo_curves/latest/flo_curves/ · /bezier/ · /bezier/path/ · https://docs.rs/i_overlay/latest/i_overlay/ · /mesh/ · https://github.com/iShape-Rust/iOverlay · https://docs.rs/cavalier_contours/latest/cavalier_contours/ · https://raw.githubusercontent.com/jbuckmccready/cavalier_contours/master/README.md
Rendering/export: https://raw.githubusercontent.com/linebender/resvg/main/README.md · https://raw.githubusercontent.com/linebender/vello/main/README.md · https://raw.githubusercontent.com/LaurenzV/krilla/main/README.md · https://docs.rs/dxf/latest/dxf/ · https://raw.githubusercontent.com/IxMilia/dxf-rs/main/README.md · https://docs.rs/threemf/latest/threemf/
Platform: https://docs.rs/rfd/latest/rfd/ · https://docs.rs/web-sys/latest/web_sys/struct.FileSystemFileHandle.html · https://developer.mozilla.org/en-US/docs/Web/API/Window/showSaveFilePicker · https://docs.rs/getrandom/latest/getrandom/ · https://raw.githubusercontent.com/RReverser/wasm-bindgen-rayon/main/README.md
Other: https://docs.rs/undo/latest/undo/ · https://raw.githubusercontent.com/loro-dev/loro/main/README.md · https://raw.githubusercontent.com/axodotdev/cargo-dist/main/README.md
