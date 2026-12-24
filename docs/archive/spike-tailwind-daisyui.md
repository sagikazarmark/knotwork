# Spike: Tailwind CSS + daisyUI for knotwork-app

Branch `spike/tailwind-daisyui`, 2026-10-27. Phase 0 of the restyle plan: does
the toolchain fit, do the registry components work on both renderers, what
does coexistence with the current stylesheets cost. Nothing here is a
feature; the branch is evidence for the ADR that supersedes 07 §11.9 / §14 Q4.

## What was built

- `apps/knotwork-app/tailwind.css` (Tailwind 4 input, Preflight omitted,
  `@source "./src"`, `@plugin "daisyui"` from `package.json`/npm, one theme),
  bundled as `asset!("/assets/tailwind.css")` next to `main.css`.
- `dx components add dialog menubar toolbar --path <registry clone>` from
  [sagikazarmark/dioxus-daisyui-components] at `697c3da` → `src/components/`,
  `dioxus-primitives` git dep at `bf007c15`.
- `/spike` route (`src/ui/spike.rs`) exercising the three components with an
  event log; `KNOTWORK_SPIKE=1` starts the desktop app on it,
  `KNOTWORK_SPIKE_SELFTEST=1` runs a DOM self-test on the WebView and prints JSON.
- `tests/e2e/spike.ts`: the same checks on a dx web build in headless
  Chromium over CDP, plus CSP.
- `deny.toml`: `allow-git` for the primitives repo; `dioxus-primitives` and
  `dioxus-sdk-time` added as `dioxus` ban wrappers.

## Results

### Toolchain and gates

| Check | Result |
|---|---|
| `dx build --platform desktop` / `web` | both build; dx autodetects `tailwind.css`, writes `assets/tailwind.css` |
| `cargo clippy -D warnings` (desktop, and wasm32 `--features web` as CI) | clean |
| `cargo test -p knotwork-app` | 326 passed (SSR tests unaffected by the extra stylesheet) |
| `cargo fmt --check` | **failed on the copied components** until `cargo fmt` was run (registry uses rustfmt defaults; Knotwork Studio uses `max_width = 120`). Every `dx components update` will need a fmt pass |
| `cargo deny check` | **failed** on the git source (`unknown-git = "deny"`) and on `dioxus` reaching `dioxus-primitives` / `dioxus-sdk-time`; passes with the two `deny.toml` changes |
| Generated CSS, web build | **145 KB minified / 19 KB gzip** (existing three files: 30 KB / 8 KB). Trivial against the 10 MB budget |
| dx's Tailwind | dx logs "tailwindcss@v4.1.5" but runs `which tailwindcss` (devenv's **4.3.3**) because `prefer_no_downloads` is set; on a machine without that setting it downloads 4.1.5. **Version is environment-dependent**; dx also nulls Tailwind's stderr and ignores a compile failure, so a broken `tailwind.css` yields a stale or empty stylesheet with no error. CI needs its own `tailwindcss` run |
| `asset!("/assets/tailwind.css")` | the file must exist before plain `cargo` commands (generated, git-ignored): a clean checkout needs one Tailwind run first |

### Coexistence with the current CSS (web and desktop, identical)

1. **Class-name collision, measured.** Tailwind scans `src/` and finds Knotwork Studio's
   own semantic class names; daisyUI then emits components for them. Five
   Knotwork Studio classes are daisyUI component names: `modal`, `menu`, `tabs`,
   `badge`, `label` (24 rsx sites). Effect: the Export dialog's
   `.modal.output` computes `visibility: hidden` (daisyUI hides `.modal`
   until `.modal-open`). `tests/e2e/spike.ts` fails this check by design.
   Renaming those five before any migration work is a prerequisite.
2. **Cascade, measured.** Knotwork Studio's unlayered `button, select, input, textarea
   { … }` outranks daisyUI's `@layer`ed `.btn`: `btn btn-primary` renders
   white with Knotwork Studio's border and radius and daisyUI's 35 px height.
   `--btn-bg` resolves to the primary colour but never paints. Legacy CSS
   must move into a layer ordered below `components`/`utilities` (or the
   element rules must go) before daisyUI controls look like daisyUI.
3. **Token collision.** Knotwork Studio's `--border` (a colour) sits on `:root` and
   shadows daisyUI's `--border` (a width). Rename Knotwork Studio's tokens `--knot-*`.
4. No Preflight was loaded; with it the existing UI would be reset
   underneath. Whether to adopt Preflight is a separate decision.

### Components on the web (headless Chromium, CDP)

| Component | Works | Notes |
|---|---|---|
| dialog | yes | `role=dialog aria-modal`, named by title, `.modal-open` emitted, Tab trapped, Escape closes (state at ~110 ms, element unmounted at 315–415 ms after an exit animation), `inert` marked outside and unwound |
| menubar | yes | opens on pointer and ArrowDown, arrows move, Enter selects and closes. **Trigger listens to `pointerup`, not `click`**: a synthetic `click()` (what some assistive tech dispatches) does nothing. ARIA tree is `menubar > div[role=menu] > button[role=menuitem] + div[role=menu] > … div[role=menuitem]`: a `menu` wrapper directly under the `menubar`, trigger without `aria-haspopup`/`aria-expanded`. Not the APG menubar pattern; expect axe findings |
| toolbar | partly | click and arrows work. **Two tab stops** (`["-1","-1","0","-1","0"]`): the primitive renders static `tabindex="0"` on every button (no roving at this revision); Knotwork Studio's `a11y.rs` roving script then rewrites the enabled ones and leaves the disabled one at 0 |
| CSP | clean | zero violations across every interaction; the primitives' `focus-trap.js` is a separate self-origin script |
| exceptions | none | |

### Components on the desktop (WKWebView, macOS 15.7.3, WebKit 20621.3.11.11.3)

Same build, same checks via the in-page self-test:

| Check | Web | Desktop |
|---|---|---|
| stylesheets, `.btn` rules present, cascade result | same | same |
| menubar pointer open/close, keyboard open/select/close | pass | pass |
| toolbar click, toggle (`aria-pressed` + `btn-active`) | pass | pass |
| toolbar arrows (two presses) | Select → Break → Mask | **Select → Select** or **Break → Break** (varies run to run) |
| dialog open, named, `.modal-open`, Tab trap, Escape (state ~100 ms, gone ~400 ms) | pass | pass |
| **content behind the modal `inert`** | **yes** | **no** (0 elements marked; `inert` is supported; a manual walk from the dialog root would mark 11) |

The inert divergence is a Dioxus-desktop ordering race: the registry marks
siblings from a `use_effect` through `document::eval`, and on desktop that
script reaches `getElementById` before the mutation inserting the dialog has
been applied in the WebView. The eval channel itself works (two `send()`s
before the script's first `recv()` arrive). The toolbar divergence is the two
roving owners (`a11y.rs`, synchronous DOM listener; the primitive, through
desktop IPC) interleaving differently.

## Conclusions for the plan

*Decided in ADR 0009 (2026-10-27): Tailwind + daisyUI adopted; the registry's
primitives-backed components not adopted — daisyUI classes go on Knotwork Studio's own
markup and `a11y.rs` keeps the behaviour. The notes below are the spike's
recommendations as written before that decision.*

- **Toolchain: go.** Static CSS fits the CSP; size is negligible; dx wires
  Tailwind with no node step beyond `npm install daisyui`. Add a CI Tailwind
  run that fails loudly, and pin the Tailwind version the repo builds with.
- **Styling first, behaviour later** (as the plan said). Before any widget
  work: rename the five colliding classes, rename `--border`, move
  `main.css`/`doc.css`/`output.css` into a layer below daisyUI, decide
  Preflight.
- **Dialog**: adoptable, but on desktop the inert half must come from Knotwork Studio
  (`a11y.rs` already owns a modal trap) or the registry's walk must be
  re-triggered after mount. Record which owner wins before migrating.
- **Menubar**: behaviour works; the ARIA structure and `pointerup`-only
  trigger need an upstream fix or a local patch before it replaces the File
  menu. Do not use `dropdown_menu` (listbox semantics) for it.
- **Toolbar**: the primitive has no roving tabindex at this revision;
  Knotwork Studio's `a11y.rs` is the better owner today. Adopt daisyUI's `btn`
  styling on the existing toolbar and leave the primitive out.
- `dx components update` reformats under Knotwork Studio's rustfmt; budget a fmt pass
  per update and an ADR for the git-pinned `dioxus-primitives`.

## Reproducing

*The spike's code (`src/components/`, `/spike`, `tests/e2e/spike.ts`, the
`dioxus-primitives` dependency) was removed when ADR 0009 decided against the
registry; the commands below are the record of how the evidence was gathered.*

```sh
cd apps/knotwork-app && npm install
dx build --platform web && (cd tests/e2e && bun spike.ts)
dx build --platform desktop
KNOTWORK_SPIKE=1 KNOTWORK_SPIKE_SELFTEST=1 KNOTWORK_SPIKE_EXIT=1 \
  ../../target/dx/knotwork-app/debug/macos/KnotworkApp.app/Contents/MacOS/knotwork-app
KNOTWORK_SPIKE=1 cargo run -p knotwork-app      # look at it by hand
```

[sagikazarmark/dioxus-daisyui-components]: https://github.com/sagikazarmark/dioxus-daisyui-components
