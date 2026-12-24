---
status: accepted
---
# The app is styled with Tailwind CSS and daisyUI; the hand-written stylesheets become one cascade layer beneath them and are retired control by control

07 §11.9 chose hand-written CSS with variables and §14 Q4 said to revisit Tailwind once the component count passed ~60. It is ~150, with two modal implementations, three field helpers and no shared control, and the Dioxus Primitives of §11.8 were never adopted. The spike on `spike/tailwind-daisyui` (`docs/archive/spike-tailwind-daisyui.md`) showed the toolchain fits: `dx` runs Tailwind over `apps/studio/tailwind.css`, the generated stylesheet is one hashed `asset!()` so the CSP (`style-src-elem 'self'`) holds with zero violations on web, and it costs 19 KB gzipped. **Tailwind CSS 4 utilities and daisyUI 5 component classes are the styling system of `knotwork-studio`.** Knotwork Studio's markup, ARIA and behaviour stay Knotwork Studio's: `ui/a11y.rs` keeps the modal focus trap and `inert`, F6 and the toolbar's roving tabindex, and daisyUI supplies the look (`modal`, `btn`, `menu`, `tabs`, `badge`, `input`, `range`, `card`, `table`, `toast`, …) on elements Knotwork Studio renders. The primitives-backed registry (`dioxus-daisyui-components` over a git-pinned `dioxus-primitives`) is **not** adopted: on the desktop WebView its dialog's `inert` walk runs before the dialog exists in the DOM, its toolbar has no roving tabindex, its menubar's ARIA tree is not the APG pattern and its trigger ignores `click`, and taking it would put two owners on behaviour Knotwork Studio already owns. It stays a reference for how daisyUI's classes bridge to state; a widget family may adopt one of its components later, by its own ADR, once it passes on both renderers. Custom CSS remains for what daisyUI has no word for: the `.shell`/`.workspace` grid and its drawers and bottom sheet, the canvas, rulers and SVG overlays and their tool cursors, the 44 px coarse targets, the high-contrast, dyslexia and reduced-motion rules, and `:has()` state selectors.

**Update (2026-12-21).** [ADR 0012](0012-registry-buttons.md) adopts the
registry's Button and Toggle for editor actions. The original decision on
dialog, menu and toolbar behaviour still applies.

**Update (2026-12-20).** Keep state selectors local. Chromium invalidated
the whole document when an edit inserted SVG paths and the stylesheet had
either a theme-controller or a modal `:root:has(...)` selector. The
[stylesheet](../../apps/studio/tailwind.css) sets `themecontroller: false`
on each `daisyui/theme`, leaving the three `data-theme` choices and the
system fallback. Excluding `rootscrolllock` and `rootscrollgutter` from
the component plugin removes the global `:has()` selectors. Import their
CSS separately and set `--page-scroll-lock` via `knot-modal-open`, set by
the existing dialog focus manager. Apply the lock and background
isolation together, before checking visibility: applying the lock later
forces a second canvas-wide style calculation when focus moves. Undo both
when all candidate dialogs are CSS-hidden.
The [native toggle filter](../../apps/studio/scripts/input-toggle.mjs)
removes the unused wrapper's universal sibling selectors before generation.
Overriding them in CSS would still make Chromium restyle unrelated SVG paths.
The [CSS regression](../../apps/studio/tests/e2e/css-input-toggle.ts)
compares canvas pixels, paint, focus and native controls against the original
framework styles. Check nested dialogs separately with `a11y_focus.ts`.

**Update (2026-12-21).** Use utilities directly in RSX for simple layout and
typography. Keep canvas and root styles in `knot.css`. Studio (including
playback and the inspector), dialogs and document creation each own their
layout and reflow rules in `knot-studio.css`, `knot-dialogs.css` and
`knot-creation.css`. These files declare their layers explicitly: `knot` for
layout, `utilities` for adjustments that must beat daisyUI or the utilities
on the same controls. Reserve `knot-a11y.css` for accessibility. Avoid
`!important` on layout rules: it reverses layer precedence and can prevent
compact controls from fitting at enlarged UI scales.

**The legacy stylesheets** (`main.css`, `doc.css`, `output.css`, 602 lines) were not rewritten in one go; they were demoted and emptied (2026-10-27):

- `tailwind.css` declared `@layer theme, base, knot-legacy, knot, components, utilities, knot-a11y;` and `@import`ed the three files with `layer(knot-legacy)`, so one generated stylesheet carried everything and the order could not drift (layer order is fixed by first appearance, so a separately linked sheet would land beneath Preflight). Preflight was beneath the legacy rules; daisyUI components and Tailwind utilities above them (daisyUI 5 emits into `utilities` as the sublayer `daisyui.*`; `components` is Tailwind's own). `knot` (`assets/knot.css`) sits below the framework for the layout that utilities may override; `knot-a11y` (`assets/knot-a11y.css`) sits above it for the focus ring, high-contrast, dyslexia, reduced motion and the coarse targets, which must beat daisyUI's own focus and control styles. The spike measured the opposite: an unlayered `button { … }` turned `btn btn-primary` white. **Unlayered app CSS is not allowed from this point.** A short Preflight-compatibility block at the end of `main.css` (headings, block margins, links, bullets, fieldsets) restored what Preflight resets on surfaces not yet migrated and went with the last legacy rule.
- Before the layer landed, the five class names that are also daisyUI components — `modal`, `menu`, `tabs`, `badge`, `label` (24 sites) — were renamed; daisyUI's `.modal` already hid the Export dialog when both sheets loaded.
- Knotwork Studio's tokens are renamed `--knot-*` (`--border` is a colour here and a width in daisyUI) and mapped onto daisyUI theme variables: `--knot-panel` → `--color-base-100`, `--knot-bg` → `--color-base-200`, `--knot-fg` → `--color-base-content`, `--knot-accent` → `--color-primary`, `--knot-ok`/`--knot-warn`/`--knot-info` and the hard-coded `#9b1c1c` → `success`/`warning`/`info`/`error` with tested `*-content` pairs, `--knot-radius` → `--radius-*`. `--knot-focus`, `--knot-control-border`, `--knot-accent-bg`, `--knot-ruler` and `--knot-canvas-bg` stay: daisyUI has no slot for them.
- The themes are daisyUI themes `knot-light` and `knot-hc`, selected by `data-theme` from `UiPrefs::document_js()`; `dyslexia` and `motion-*` stay orthogonal classes on `<html>` (`theme-hc` was kept as a mirror until the e2e scripts read `data-theme`, then removed), and `knot-dark` (07 §14 Q5) is one more theme afterwards. The high-contrast and dyslexia rules daisyUI's tokens cannot express — the yellow pressed state, the 4 px focus outline with 6 px yellow ring, `font-style: normal` — stay as written CSS, in `knot-a11y`.
- Knotwork Studio's themes set daisyUI's `--depth` to 0, and daisyUI derives a plain `btn`'s border from its own fill and the field, checkbox, radio and toggle borders, the `label` text and the inactive `tab` text from translucent mixes of base-content that fall short of 07 §8 (text ≥ 4.5:1, control borders ≥ 3:1). A **contrast adapter** in `knot-a11y` sets the daisyUI component variable on the element (`--btn-border`, `--input-color`) or the colour (`label`, `tab`) to Knotwork Studio's `--knot-control-border` / `--knot-fg-muted` tokens; the coloured, outline and ghost variants and disabled controls keep daisyUI's values.
- Each control family migrated (buttons and fields; then panels; then dialogs, menus and toasts) deleted its rules from `knot-legacy`; what was custom by design (previous paragraphs) moved to `@layer knot`, what must beat the framework to `@layer knot-a11y`. `knot-legacy` was removed when it was empty.
- Logical properties remain the rule for app-authored CSS (07 §9); Tailwind's `w-*`/`h-*` are physical, so sizes are `[inline-size:…]`/`[block-size:…]` or live in the `knot` layer. The 44 px targets stay in px: `min-h-11` is 38.5 px at the 14 px root. UI scale keeps working through the root `font-size` because every Tailwind unit is `rem`.

**Toolchain and tests.** `apps/studio/package.json` and its lockfile pin Tailwind,
its CLI and daisyUI. `npm run css` generates the ignored `assets/tailwind.css`
before plain `cargo` resolves `asset!()`. CI and the devenv `studio:assets`
task use `just studio build-assets` for this. Release builds run
`npm run css:release` explicitly because `dx`
suppresses Tailwind errors, and validate the version in the served stylesheet.
Class names are complete literals in Rust (`format!("badge conf-{c}")` is invisible to the scanner): dynamic variants are written out in full or safelisted with `@source inline()`. Tests reach elements by `data-testid`, roles and ids, never by styling classes; the SVG hook classes (`strands`, `pivot-dot`, `is-hover`, `is-selected`, `overlay`, …) are not styling and keep their names.
