# Web release, PWA and desktop bundle

See [release readiness](release-readiness.md) for the current go/no-go decision.
See the [device matrix](device-matrix.md) for verification limits and the
[release archive](archive/verification/web-release.md) for earlier checks.

## Publishing knotwork.cc

Studio and the landing page [deploy automatically](#cloudflare-workers). To
publish both from a single promoted archive instead:

1. Configure DNS and HTTPS for **both** `knotwork.cc` and
   `studio.knotwork.cc`. Publish the exact promoted `web/` tree at the root of
   the **app** host, following the cache and routing rules below. Its worker
   owns `/` on that host. Keep this origin stable across upgrades: moving it
   strands users' recovery data, preferences and offline caches.
2. Serve **`site/`** from the same promoted archive at the root of
   `https://knotwork.cc/`. It needs no bundler, server API, SPA fallback or
   service worker. Keep the font and OFL together. Serve `.knot` as
   `application/vnd.knot+json`, `.svg` as `image/svg+xml` and `.pdf` as
   `application/pdf`. Revalidate these unversioned assets on each visit.
3. Check both origins against `release.json` from the promoted archive:
   `bun apps/studio/scripts/verify-deployment.ts path/to/release.json`
   (add `--cloudflare` for Workers Static Assets).
   This checks identity and Brotli response hashes, content types, cache headers, editor
   deep links and 404s for missing assets. For a separate copy of the exact
   archive, append the site and editor origins in that order. PR previews
   and staging intentionally rewrite the landing page’s editor links, so
   their HTML hash differs from the production archive.
4. Before directing visitors there, open the home page and editor Help in a
   fresh browser. Follow every Edit link and compare it with the corresponding
   download. `#example=` selects a bundled document at startup; edit links
   do not upload files or pass remote URLs to the editor. Re-run the
   [first knot](first-knot.md) and offline upgrade check on the deployed
   origin. Test the previous cached app against the new site before promotion.
5. Confirm the public repository URL before adding source, issue or release
   links. Link binaries only once published and verified. Roll back the two
   trees together if the website and bundled gallery get out of step.

## Cloudflare Workers

The editor runs in the browser. Build it with Dioxus's `web` target and
serve the output with **Workers Static Assets**. Two assets-only Workers
keep the landing page and the editor's service worker on separate origins.
The optional `apps/server` is not part of this deployment.

[Deploy Studio and site](../.github/workflows/deploy.yaml) publishes both Workers
independently of archive promotion and the browser and performance checks:

- Each same-repository, non-bot pull request gets a Studio `pr-<number>` preview
  and a `site-pr-<number>` landing page. The preview page links to the matching
  Studio deployment. New commits update both previews and one PR comment.
- Pushes to `main` deploy `knotwork-studio-staging` at `studio-staging.knotwork.cc`
  and `knotwork-site-staging` at `staging.knotwork.cc`. The staging landing page
  links to the staging editor.
- Stable tags such as `v0.1.0` deploy `studio.knotwork.cc` first, then `knotwork.cc`.
  The tag must match the workspace and bundle versions. Prerelease tags and the
  `0.0.0` development placeholder cannot deploy to production. Studio displays
  its compiled crate version in the status bar and Help.

Configure the `preview`, `staging` and `production` GitHub environments and the
Cloudflare STS policy for `${{ github.repository }}:ci.deploy` for the Worker
names and domains above. Restrict production to release tags. The jobs use
short-lived credentials and deploy with `cf` using `--prebuilt`.

In `devenv shell`, use `just studio build` or `just build-site` to package
one Worker locally. Each project (`apps/studio/` and `deploy/site/`) has its
own locked `cf` and `wrangler` packages, `cloudflare.config.ts` and
`wrangler.config.ts`. The recipes use `cf-wrangler build` because `cf build`
can mistake the Dioxus `index.html` template for a static site root. They
compare each packaged asset tree with the staged files.

For staging, set `WORKER_MODE=staging` for both commands. For PR previews,
set `CLOUDFLARE_PREVIEW_BUILD=true` for both
commands and pass `STUDIO_PREVIEW_URL` to `just build-site`. Only the staged
`index.html` gets new editor links; the canonical URL stays `https://knotwork.cc/`.

For a local build and credential-free checks of both Workers:

```sh
just build-workers
just check-workers
```

`target/workers/site/` is the tracked landing page and `apps/studio/dist/public/`
is the validated web build. To preview, run these in separate terminals:

```sh
(cd deploy/site && ./node_modules/.bin/cf-wrangler dev --port 8819)
(cd apps/studio && ./node_modules/.bin/cf-wrangler dev --port 8818)
```

Wrangler serves the production links verbatim. Use the
[two-origin preview](../DEVELOPMENT.md#preview-the-website-and-editor) for
links that open the local editor. When adding a Studio route, update
`deploy/studio/_redirects` and `apps/studio/scripts/verify-deployment.ts`. Explicit
rewrites keep `/index.html` available to the PWA and missing assets at 404.
Workers negotiates compression, so staging omits the precompressed siblings.
`--cloudflare` accepts identity for a Brotli request and checks the decoded
response hash in either case.

To publish **both** origins manually, [promote the CI archive](#ci-two-build-verification-and-promotion),
check out the promoted commit for its routing rules and download its
`knotwork-studio-web-promoted-<SHA>` artifact into a fresh directory.
`just stage-workers <directory>` stages that archive for a local preview.
With `knotwork.cc` in your Cloudflare account and `cf` authenticated, run:

```sh
just deploy-workers path/to/downloaded-artifact
```

This checks `SHA256SUMS`, extracts the archive, adds the routing and header
rules, dry-runs both configurations and deploys `studio.knotwork.cc` before
`knotwork.cc`. It verifies both live origins against the archived `release.json`.
The two publishes are separate; redeploy the previous promoted pair to roll back.

## Crate releases

The [Release workflow](../.github/workflows/release.yaml) runs manually on
`main`. The shared version starts at `0.0.0`. The workflow publishes
`knotwork-cli` and its seven workspace dependencies: `knotwork-core`,
`knotwork-geom`, `knotwork-render`, `knotwork-format`, `knotwork-fab`,
`knotwork-fonts` and `knotwork-presets`. The apps and `knotwork-platform`
have `publish = false`.

1. For the first publication, add a temporary crates.io API token with permission
   to publish new crates to the `crates` environment as `CRATES_IO_TOKEN`.
   Select **bootstrap** for that run. Once the crates exist, configure
   [Trusted Publishing](https://crates.io/docs/trusted-publishing) for each one
   with this repository, workflow `release.yaml`, environment `crates`. Remove
   the bootstrap token. Subsequent runs use GitHub OIDC by default.
2. Select an exact version (e.g. `0.1.0`) or a patch, minor or major bump from
   the latest stable tag. The workflow updates Cargo and the custom macOS plist,
   verifies the packages with `cargo publish --dry-run`, and regenerates the
   gallery SVGs and tutorial PDF with the new generator metadata. To rehearse
   these changes in a disposable checkout, run `just release-version 0.1.0`,
   `cargo publish --dry-run --workspace --locked --allow-dirty` and
   `just release-assets`.
3. The workflow commits the bump, publishes that commit to crates.io and
   creates a GitHub release with generated notes. GitHub suppresses push events
   created by `GITHUB_TOKEN`, so Release explicitly dispatches `deploy.yaml`
   for the updated `main` branch and again for stable tags. Prereleases stop
   at staging. To retry a production deploy, run
   `gh workflow run deploy.yaml --ref v0.1.0` with the actual release tag.

## Building

Use `just` ≥ 1.59, Python ≥ 3.11 (stdlib `tomllib`), Node 22.19+/npm, and the exact Rust, dx, Bun
and cargo-about versions in `apps/studio/scripts/release-tools.toml`.
`release.py tool <name>` prints a pin; `release.py tools` checks installed tools.
Rust needs the `wasm32-unknown-unknown` target. Install the pinned Dioxus CLI
and cargo-about from upstream binaries or `cargo install --locked --version
<pin> dioxus-cli` / `cargo-about`. On Ubuntu 24.04, run
`sh apps/studio/scripts/linux-prerequisites.sh` for GTK3, WebKitGTK 4.1,
Wayland/X11 and portal prerequisites. The Nix shell provides the same capabilities;
its Rust version reads the pin file, and the release tool check detects other drift.

```sh
just build-web          # → <target>/dx/knotwork-studio/release/web/public
```

The [Studio recipe](../apps/studio/justfile) runs `npm ci --ignore-scripts` and
the following steps in `apps/studio/`:

0. Tool and application-version checks, then `release.py notices` (below),
   then `npm run css:release` — the stylesheet (ADR 0009). `tailwind.css`
   at the crate root `@import`s Tailwind, daisyUI (npm, `package.json`) and
   the hand-written `assets/*.css` into their cascade layers and compiles to
   the git-ignored `assets/tailwind.css`, the app's **one** stylesheet. The
   CLI and libraries are pinned in `package.json`. Run the CLI explicitly
   because `dx` regenerates the file but suppresses Tailwind errors.
1. `dx build --locked --platform web --release --debug-symbols false --wasm-split --features wasm-split`
   with the npm `node_modules/.bin` first on PATH so dx uses the same Tailwind:
   * profile `wasm-release` (root `Cargo.toml`): `opt-level = "s"`, `lto = true`,
     `codegen-units = 1`, `panic = "abort"`;
   * `apps/studio/build.rs` links the wasm32 `wasm-split` build with
     wasm-ld `-O0` (no string merging; "Route splitting" below);
   * **`--debug-symbols false` is required**: dx 0.7.10 defaults it to *true* for
     release web builds, keeps DWARF and the name section through wasm-bindgen
     and passes `--debuginfo` to wasm-opt (split main wasm 3.07 instead of
     2.30 MB; dx's default profile 7.7 instead of 5.4 MB; 82 MB if the profile
     had `debug = true`);
   * `--wasm-split` + feature `wasm-split` (= `dioxus/wasm-split`): every
     route becomes a lazily loaded wasm module (below);
   * `[web.wasm_opt] level = "z"` and `[web] pre_compress = true` (`*.br`
     siblings) in `Dioxus.toml`.
2. `cargo run --locked -p knotwork-studio --no-default-features --example split_check -- <target>/wasm32-unknown-unknown/wasm-release/knotwork-studio.wasm`
   — fails the build if two data symbols of the linked (pre-split) wasm
   share bytes ("Route splitting" below).
3. Copy the generated notices into the public directory, then
   `cargo run --locked -p knotwork-studio --no-default-features --example pwa_precache -- <public dir> --prune` —
   writes `sw.js` from `apps/studio/public/sw.js` with the build id and the
   precache list, and deletes hashed files earlier builds left in `assets/`
   (dx never clears it).
4. `python3 scripts/release.py validate <public dir>` — exactly one
   `assets/tailwind-*.css` with the pinned version in its header, split modules,
   matching index/worker build identity, complete precache and offline notices.
5. `bun tests/e2e/sizes.ts <public dir>` — mandatory size report and budget gate.

### Notices

`python3 apps/studio/scripts/release.py notices` generates
`apps/studio/bundle/generated/THIRD-PARTY-NOTICES.txt` and `OFL.txt`.
It uses cargo-about's complete distinct licence texts for the locked app dependency
graph, all features/platforms including build dependencies, with the accepted
licences from `deny.toml`. Missing or unresolved licences fail generation.
It appends the repository `LICENSE-MIT`, `LICENSE-APACHE`, the typeface's
`crates/fonts/fonts/OFL.txt`, and the installed licence/notice texts for
`tailwindcss`, `@tailwindcss/cli` and `daisyui`. Run `npm ci` first.
Web builds copy and precache both notices; `Dioxus.toml` includes the same
generated paths as desktop bundle resources. Generated notices are git-ignored.

### CI, two-build verification and promotion

`.github/workflows/ci.yaml` calls `app-web.yml`. It runs the same `just studio`
recipes as a local devenv shell. It installs the pinned Playwright browser
revisions, builds a genuinely different previous app in
a disposable source tree, copies its public tree aside, then builds the candidate.
The fixture changes both main-module registration code and the lazy Export route;
`offline.ts` requires different main and Export wasm bytes and Export URLs.
CI runs SW/bookkeeping/performance-harness regressions, lifecycle focus, production
creation, preferences, Studio, output proofs, IndexedDB recovery, two-build
offline and functional visual tests. It checks the public gallery, Compact
sharing and tutorial PDF on Chromium, Firefox and WebKit. WebKit uses its
own Playwright pin so updating it does not change the Chromium timing
baseline. WebKit repeats the gallery, guides and Home sequence six times
in one tab, checking the build ID on all 54 visits. CI also checks modal
focus and compares canvas pixels and control
styles with the upstream daisyUI rules.
It then runs repeated edits (`perf.json`) and a walk across distinct Pivots
(`perf-walk.json`). Pull requests run `just studio perf smoke`: three edits
per Grid and CPU setting, covering one full Break cycle, with advisory timings.
On `main` and by default locally, `just studio perf` runs 15 edits per Grid
and CPU setting and enforces the timing budgets with `--strict`. In both
modes, invalid or missing samples, runtime errors and changes to geometry or
colours on Undo/Redo fail the job and prevent packaging. Both reports are retained.
These runner CPU ×4 results are a proxy, not reference-device certification.
Performance JSON/logs, functional logs and Studio/visual screenshots are uploaded
even on failure.

From the repository root, enter `devenv -P browser shell` as in web CI.
On Linux this profile supplies Chromium and Firefox for the performance
baseline and a newer WebKit for the split-module checks. The two Playwright
drivers live under `<target>/playwright/` and `<target>/playwright-webkit/`.
Without the profile, Playwright downloads the browsers instead; on Ubuntu
add `--with-deps` to `just studio browsers` to install system libraries.
Use `just studio ci` to run the checks, or run the individual stages in order:

```sh
just studio browsers
just studio test
just studio previous
just studio build-web
just studio e2e
just studio perf
```

The previous build shares Cargo's cache and is copied to `<target>/previous-public`
before the candidate replaces it. Reports go to `<target>/release-evidence/`
and browser artifacts to `<target>/app-browser/` (`E2E_TMP` overrides the latter).
`<target>` defaults to `target/` and respects `CARGO_TARGET_DIR`.

After all checks pass, `just studio package` requires a clean worktree and
writes `<target>/app-release/` with a web archive, `release.json` (source SHA, version,
build ID, tool pins and each file's SHA-256), and `SHA256SUMS`. The archive
contains the tested editor (`web/`, hashes in `files`) and tracked landing page
(`site/`, hashes in `site_files`). Running `package` alone does not run browser tests.
CI also stages this archive and dry-runs both Workers before uploading it.

Promotion is an explicit GitHub Actions dispatch:

```sh
gh workflow run app-promote.yml --ref main -f sha="$TESTED_SHA" -f run_id="$CI_RUN_ID"
```

Set `TESTED_SHA` to the full commit SHA and `CI_RUN_ID` to its successful CI run.
It accepts only a successful `push` CI run from this repository's `main` at
exactly that SHA. It downloads `knotwork-studio-web-<SHA>`, checks the archive checksum,
embedded source identity and individual site and editor file hashes, then
uploads `knotwork-studio-web-promoted-<SHA>` without
rebuilding. Promotion does not publish a GitHub release or deploy. Signing,
real-device acceptance and paper/cutter checks require an operator.

Deploy the promoted archive's `web/` directory at the origin root as static files.
Subpath hosting is not supported by the app's registration/manifest. The host should serve `*.br`
with `Content-Encoding: br` when the client accepts it, `index.html`, `sw.js`
and `manifest.webmanifest` with `Cache-Control: no-cache`, and `assets/*`
as immutable (their names carry a content hash). Extension-less routes fall back to
`index.html`; missing assets must return 404. Publish atomically and retain old
hashed assets for online tabs still running an older build. `apps/studio/tests/e2e/lib.ts`
(`serveStatic`) is a reference implementation.

`dx serve --platform web` and `dx build --platform web` (debug) use the same
`index.html` and CSP but register no service worker (the registration in
`src/ui/pwa.rs` is compiled out with `debug_assertions`), so a stale cache
never shadows a rebuilt dev server. They also lose dx's "rebuilding" toast,
which lived in dx's default page (with an inline script and Google Fonts).

## Content Security Policy

`apps/studio/index.html` (dx's page template; it replaces dx's default dev
page, which loaded Inter from Google Fonts) carries:

```text
default-src 'self';
script-src 'self' 'wasm-unsafe-eval' 'unsafe-eval';
style-src 'self' 'unsafe-inline'; style-src-elem 'self'; style-src-attr 'unsafe-inline';
img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; worker-src 'self';
manifest-src 'self'; frame-src 'self' blob:; object-src 'self' blob:;
base-uri 'none'; form-action 'self'
```

No directive names a remote origin. Each relaxation was checked by removing
it and loading the release build in headless Chromium:

| Directive | Why | Without it |
|---|---|---|
| `'wasm-unsafe-eval'` | compile the app's WebAssembly | `CompileError: … Refused to compile or instantiate WebAssembly module`; blank page |
| `'unsafe-eval'` | Dioxus 0.7's `document::eval` builds a `Function` from the script text; the app uses it for `document.title`, the a11y focus script, prefs, the time zone, `#k=` links, `beforeunload` and the service-worker registration | `EvalError … 'unsafe-eval' is not an allowed source`, then a wasm panic at start-up; blank page |
| `style-src-attr 'unsafe-inline'` | Dioxus applies `style:` attributes with `setAttribute` (palette swatches, hidden print iframe) | 8 `style-src-attr` violations on the Editor; swatches unstyled |
| `style-src-elem 'self'` | no inline `<style>` element exists; the one stylesheet is the hashed `assets/tailwind-*.css` generated from `tailwind.css` (Tailwind + daisyUI + the hand-written `assets/*.css` in cascade layers, ADR 0009; `package.json` pins the Tailwind version and the release script asserts it in the served header) | — (kept strict) |
| `style-src 'self' 'unsafe-inline'` | fallback for engines without `style-src-attr` (older Safari) | — |
| `img-src blob: data:` | template thumbnails and export previews are `data:` SVG; downloads use `blob:` | thumbnails missing |
| `frame-src blob:`, `object-src blob:` | `Printer::print_pdf` loads the PDF from a `blob:` URL in a hidden iframe (06 §5.2) | Print dialog cannot open the PDF |
| `connect-src 'self'` | the service worker's precache fetches (and dx's dev-server websocket) | — |

07 §10.7 lists no `script-src`, which would fall back to `default-src 'self'`
and block the wasm; `'unsafe-eval'` can only be dropped once every
`document::eval` (ours and Dioxus's `set_title`) is replaced by
`wasm-bindgen` snippets, which are served from `'self'`.

**No third-party requests.** The web editor creates share links on its own
origin and path. The default for CLI and native links is
`https://studio.knotwork.cc/`. Existing `knotwork.cc` schema and XML namespace
identifiers, XMP namespaces, import signatures and PDF producer strings do
not trigger requests. `tests/e2e/offline.ts` records requests from the page
and service worker and fails on any other origin.

## Web app manifest

`public/manifest.webmanifest`: name "Knotwork Studio", short name
"Knotwork", `display: standalone`, `start_url`/`scope` `/`, theme `#0b5cad`
(`--accent`), background `#f6f6f4` (`--bg`), icons (SVG, 192 and 512 px PNG,
512 px maskable), `file_handlers` for `.knot` as `application/vnd.knot+json`
(action `/`, delivered through `launchQueue` to `OpenHint::Launch`, already
wired in `ui/lifecycle.rs`), `launch_handler.client_mode` focus-existing.

After editing [logo.svg](../logo.svg), run
`cargo run -p knotwork-studio --no-default-features --example gen_icons` to regenerate
`site/knot.svg`, Studio's `public/icons/*` and desktop `bundle/icons/*` (32–1024 px).
The headers, favicons and 32 px desktop icon use a heavier white curve and larger
handles. The maskable icon extends the navy background to the corners and keeps
the knot inside the central safe circle.

## Service worker (06 §6.9)

`public/sw.js` (template) → `sw.js` in the build:

* **install** — `cache.addAll` of the precache list into `knot-<encoded scope>-<build id>`,
  bypassing the HTTP cache. The list is the current build only: every
  `bundled_path` in dx's `.manifest.json` (main wasm, split modules and
  chunks, JS glue, CSS) plus the files copied from `public/` (`index.html`,
  `manifest.webmanifest`, `icons/*`) and generated notices; never `sw.js` or `*.br`.
  A failed install removes its new cache, preserving the active build. The build id
  is an FNV-1a hash of that list, the bytes of the unhashed files and the
  worker's own code.
* **fetch** — navigations and `index.html`/`manifest.webmanifest`:
  network-first, falling back to the precached copy (never written back, so
  an offline start always gets the index that matches the cached wasm);
  `assets/*`: cache-first, matching exact immutable URLs across retained generations
  for old tabs' first lazy-module load; other precached resources: current-cache-first;
  everything else: untouched (no runtime
  caching); other origins: untouched (there are none).
* **update** — a new worker installs and *waits*. The app
  (`src/ui/pwa.rs`) registers `/sw.js`, sees the waiting worker and shows the
  bar "A new version of Knotwork Studio is ready. Save your work, then reload to use it.
  [Update available — reload] [Not now]" (Fluent ids `ui-update-*`, English;
  also announced through the polite live region). Only the click posts
  `{type: "SKIP_WAITING"}`; the page reloads on the `controllerchange` that
  follows (the `beforeunload` prompt still guards unsaved work). The app also
  calls `registration.update()` hourly for long-lived tabs.
* **activate** — claims tabs and records the activated generation. Each tab
  reports the build marker from its own index; leases are stored in a separate
  Cache Storage entry so worker suspension cannot lose them. Only the tab that
  accepted the update reloads. Other tabs retain their build's lazy assets.
  Collection removes older activated generations only after their last tab closes;
  unknown/frozen/legacy tabs conservatively retain caches. Installing/waiting and
  newer generations are protected. Legacy unscoped caches remain readable.
* Settings ▸ Offline shows "Offline ready" / "Preparing offline use…" /
  "not available in this browser" (07 §10.2 `offline`); the desktop app is
  always ready.

Why a generator and not dx: dx minifies `public/*.js` (dropping marker
comments and constant-folding `` `knot-${BUILD_ID}` ``), so the example
rewrites `sw.js` from the template instead of editing dx's copy.

### Offline verification

`apps/studio/tests/e2e/offline.ts` now takes **two compiled public trees**.
It additionally checks a failed-install retry, consent in one of two tabs,
worker suspension, first offline load of the old Export module by exact URL and
SHA-256, collection after the old tab closes, and offline licence availability.

The test explicitly waits for a new page context after reload and brings each
tested tab to the foreground; otherwise CDP can inspect the retiring canvas or
stall a background tab's UI transitions. The other old-build tab stays open.

## Bundle size and route splitting

The comparisons below use the [October 2026 measurements](archive/verification/web-release.md#bundle-size-historical-measurements).
The [November performance review](archive/performance/perf-four-items-reviewed.md)
distinguishes first geometry from completed edits and includes Undo colour checks.

**`opt-level` "s" over "z".** "z" is 14 % smaller on the first load
(1.00 vs 1.14 MB gzip) but measurably slower where the budgets are tight:
with CPU ×4, 20×20 toggle → paint median 133 vs 120 ms and 200×200 toggle
3.3 vs 2.6 s (`tests/e2e/perf.ts`; `opt-level 3` was no faster than "s" and
20 % larger). The size budgets have ample room and the speed budgets do not
(docs/device-matrix.md), so the profile uses "s"; switching back is one line.
This deviates from 07 §11.2 (`opt-level = "z"`).

**Route splitting (`#[wasm_split]`, 07 §11.2).** Works in dx 0.7.10 as an
experimental flag: the `dioxus/wasm-split` feature makes the Router derive
wrap *every* route in a lazily loaded module (no per-route opt-in), and
`dx build --wasm-split` splits the wasm by call graph. It needs
`wasm-splitter`/`wasm-split-macro` 0.7.10 from crates.io (a stale local
index made Cargo report them missing at first). Findings:

* the main chunk drops from 4.77 to 2.30 MB raw; the Editor route costs one
  extra round trip (cold ×1 load 183 vs 146 ms on localhost) but the throttled
  cold load is 34 % faster (1.26 vs 1.90 s, [device results](archive/verification/device-matrix.md#4-historical-performance));
* code reachable from two routes is duplicated (all wasm 6.09 vs 4.77 MB:
  krilla and the fab pipeline appear in both Print and Export), so the
  precache download grows by ~0.5 MB gzip;
* dx warns that `--wasm-split` "requires `debug = true`"; it does not (the
  split uses relocations; all e2e checks pass without it), and a `debug = true`
  profile turns a build that forgets `--debug-symbols false` into an 80 MB wasm;
* the feature only applies to web release builds; desktop and `dx serve` are
  unchanged; generated loader names need `allow(non_snake_case)` in `ui/mod.rs`.
* a start-up panic that only the route-split release build showed
  (2026-10-26): adding the Border section to the Editor route as
  **one** large component (one `rsx!` template with ~70 dynamic attributes and
  nodes) made `dioxus-core`'s diff index past a mount's
  `mounted_dynamic_nodes` (`diff/mod.rs:44`) in the **main** module before the
  Editor module had even been fetched — although the component is never
  rendered for the start Document; debug and unsplit release builds were fine.
  Bisected to the size of that one template (removing any part of it, or
  splitting it into one component per fieldset, made the build start again).
  Most likely the data-symbol overlap below (Dioxus template paths are
  NUL-terminated byte constants too, and the upstream report of that bug
  hit the same trap in `get_mounted_dyn_attr`); not re-verified by
  restoring the one large template. Keeping Editor components small is
  still good practice, and every e2e script runs against the split build.
  A panic hook that writes to `console.error` (a `wasm_bindgen` `extern` in
  `main.rs`) turns the bare `RuntimeError: unreachable` into a message with
  a location.
* **main-module constants zeroed until a route module loads — root cause
  and fix** (2026-10-27). Symptoms: `format!` in the main module returned
  `""` at start-up (the tab title;
  `knotwork-platform`'s `WebPrefs` keys `knot.<key>`, so every stored `ui.*`
  pref was read from and written to the key `""` and the language and UI
  scale were lost on reload), and the same call was fine once the Editor
  module had loaded. Cause, in dx 0.7.10's splitter (`wasm-split-cli`,
  `Splitter::prune_main_symbols`; unchanged on dioxus `main`, open upstream
  as DioxusLabs/dioxus#5769):
  1. Since Rust 1.9x a `format!` template (`core::fmt::Arguments`) is a
     NUL-terminated byte code (`0xC0` = a placeholder, `0x00` = end), so
     LLVM emits templates as mergeable C strings, and wasm-ld (at `-O1`
     and above; rustc passes `-O2`) **tail-merges** them: a short template
     becomes the suffix of a longer one and the two data symbols overlap.
  2. The splitter zeroes, in the main module's data segment, the bytes of
     every data symbol only a route module uses (the route module writes
     them back when it loads), assuming data symbols never overlap.
  3. `WebPrefs::get` uses `format!("{PREF_PREFIX}{key}")`, template
     `{}{}` = `C0 C0 00`, which was the tail of the route-only template
     `\x11canvas-wrap tool-{}{}` = `11 … 2D C0 C0 00`. Zeroing that one
     zeroed `{}{}` too, so the template read as "end" and produced `""`.
  Evidence: the linked wasm had 33 data symbols sharing bytes with another
  (20 a zeroed one overlapping a live one; a copy of the splitter with a
  report added listed them, e.g. also the live `-{}` = `01 2D C0 00` at
  the end of the route-only `"Chart page {} of {}: columns {}-{}, rows
  {}-{}"`); reading wasm memory at the `canvas-wrap tool-{}{}` address
  gave 21 zero bytes on `/templates` (main + Templates module) and the
  template bytes on `/` once the Editor module had loaded; a `localStorage`
  entry under the key `""` set to `hu` turned the UI Hungarian. The
  hypothesis that the `fmt`
  *functions* had moved to a split module did not hold: a call into a
  not-yet-loaded module's table slot traps (`unreachable`), it does not
  return empty.
  **Fix**: `apps/studio/build.rs` passes `-O0` to wasm-ld (the last `-O`
  wins) for the wasm32 build with the `wasm-split` feature. For wasm-ld,
  `-O` only controls the merging of string sections (rustc's linker driver
  says as much), so no two data symbols share bytes and the splitter's
  zeroing touches only dead bytes; LTO has already merged identical
  constants, so it costs nothing measurable (same source, before → after:
  main wasm 4 322 061 → 4 321 062 bytes raw, 1 660 837 → 1 660 867 gzip;
  Editor module unchanged in size; all wasm 6.19 MB gzip either way).
  `examples/split_check.rs` (run by `just build-web` after `dx
  build`) reads the `linking` symbol table that `--emit-relocs` leaves in the
  pre-split wasm and fails the release if any two data symbols overlap
  (33 before the fix, 0 after), so the hazard cannot come back unnoticed
  (another source of overlaps, a dx upgrade that drops `--emit-relocs`, a
  build without `build.rs`). `tests/e2e/prefs.ts` checks the symptom: a
  `format!("{}{}", …)` canary built in `ui::App` before any route module
  loads (`<meta name="knot-boot" content="knot.boot">`; `""` before the
  fix), stored `ui.*` prefs applied after a reload, and picker/Settings
  changes surviving one. The Editor shell sets the tab title by
  eval (harmless; the empty title had the same cause). Once a dx release
  fixes #5769, `build.rs` can go, and `split_check` stays as the guard.


## Desktop bundle

Run `just build-desktop` on the destination OS after installing the release
tools. It installs npm dependencies, checks versions, generates
notices, compiles CSS and runs `dx bundle --locked --platform desktop --release`.
Additional arguments (for example `--package-types deb`) pass through to dx.
This creates a local unsigned bundle; web CI does not certify desktop installers.

Optional signing hooks are explicit operator steps:

* macOS: set `APPLE_SIGNING_IDENTITY` (Developer ID Application) and
  `APPLE_NOTARY_PROFILE` (an existing notarytool keychain profile), then run
  `sh apps/studio/scripts/sign-macos.sh "/path/to/Knotwork Studio.app"`. Sign any nested
  helpers/frameworks first. The hook signs, verifies, submits for notarisation,
  staples and checks Gatekeeper; Xcode command-line tools and Apple credentials
  must already be installed. Repackage the signed/stapled app for distribution.
* Windows: install the Windows SDK `signtool` and signing certificate, set
  `WINDOWS_CERT_SHA1` and `WINDOWS_TIMESTAMP_URL`, then run
  `powershell -File apps/studio/scripts/sign-windows.ps1 -Path C:\path\knotwork-studio.exe`.
  Sign the application and final installer as appropriate; the hook verifies each
  requested signature. No signing keys or deployment credentials are supplied.

See the [desktop bundle checks](archive/verification/web-release.md#desktop-bundle-verification)
for the macOS smoke test and platform-specific file association limits.

## Open items

* `'unsafe-eval'` stays until `document::eval` is replaced (above).
* Signing/notarisation (macOS), Windows and Linux bundles and their `.knot`
  associations.
* `dx` re-encodes public PNGs larger; `bundled_path` of `public/` files is
  `../<path>` in `.manifest.json` (the generator relies on that).
* Split module file names changed between two builds of the same source
  (the main wasm did not), so returning visitors re-download route modules
  after every deploy; worth a look upstream.
* The precache downloads every route module (use the candidate's size report) in the background
  on first visit; per-route precaching on first use would trade offline
  completeness for bandwidth and is not done.
