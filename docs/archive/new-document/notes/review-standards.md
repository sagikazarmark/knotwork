# New Document prototype — standards / implementation quality

**Recommendation:** address the two interaction defects below before using A/B walkthroughs to choose a layout. Keep the implementation disposable.

## Scope and evidence

Base verified: `HEAD = 2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af`. Reviewed `git diff HEAD -- apps/knotwork-app/package.json apps/knotwork-app/src/ui/mod.rs` and explicitly read untracked `apps/knotwork-app/src/ui/new_document_prototype.rs`, its `.md`, and `apps/knotwork-app/assets/new-document-prototype.css`. No commits reviewed. Conventions: `CONTEXT.md`, ADR 0009, `ui/shell_prototype.rs`, `ui/a11y.rs`; accessibility guidance in `docs/spec/07-app.md` used only as standards.

Observed with headless Chromium against the existing server, CDP port 9341 and `/tmp/opencode/review-standards`. No app edits/restarts. Findings are **heuristic implementation-quality judgments**, not claimed hard documented-standard violations or mandatory architecture changes.

## Findings

### 1. P2 — Row spinners generate values the builder rejects

**Location:** `apps/knotwork-app/src/ui/new_document_prototype.rs:520–521`; rejection at `110–112`.

**Observed reproduction:** open B with `&new=1`, focus Grid Rows (default `8`), press ArrowUp. It becomes `8.5`, displays “Enter a whole number for the second dimension,” and disables Create. The initial `8` already has `validity.valid === false`.

**Static cause:** `min="0.5"` anchors the non-Polar `step="1"` to half-integers. The same field serves Wrapped rows, tilted Lattice rows and rectangular Border height. This disrupts dimension exploration in both variants. Align native constraints with the accepted dimension domain.

**Reference:** `CONTEXT.md:89–90` (Grid dimensions); ADR 0009:6 (Knotwork Studio owns control behaviour). This concerns builder/control agreement, not expanding prototype capabilities.

### 2. P2 — B replacement confirmation loses focus and immediate Escape

**Location:** `apps/knotwork-app/src/ui/new_document_prototype.rs:278–294,353,402–413,477–478`.

**Observed reproduction:** create a Grid in B; focus Canvas and press Space to edit a Break; New Document → Create Document. A physical CDP mouse click reproduced focus falling to `BODY` when the confirmation replaces the focused button. Press Escape: confirmation remains. Tab recovers focus at Cancel replacement.

**Static cause:** focus handling observes only `new`/`variant`, not `step`; Escape is attached to `.nd-page`, which no longer contains focus. This introduces an accidental disadvantage for B during replacement evaluation. Give step transitions an explicit focus destination.

**Reference:** `ui/a11y.rs:12–21,117–127` (entry/lost-focus handling); `docs/spec/07-app.md:17` (keyboard parity).

## What works

Debug-only entry precedes Platform/DocHost; real builders, Modal, Canvas and theme tokens are reused. CSS is layered. Observed real Break edits survive New → Cancel and remain undoable in A and B; Grid → Free graph adoption replaces the Canvas correctly. No browser exceptions occurred in these checks. Documented simulations/omissions are appropriate; no abstraction or test-suite mandate is warranted.
