# Acme corners (`acme.corners`) — an example community pack

A small Pattern pack in the shape a community member would share: plain
files, a licence, ids in the pack's own namespace (`acme.*`). CC0-1.0 — see
`LICENSE`. How to make and share one: `docs/reference/packs.md`.

| File | What it is |
|---|---|
| `templates/knotted-corner-frame.knot` | A 32 × 22-cell rectangular Border of Allen's knot No. 6 strip whose four Corner units are the Capsule `acme.corners.knotted` (a 2 × 2 cell with two Breaks); one Strand. |
| `templates/plaited-corner-frame.knot` | A 20 × 14-cell frame whose corners are the Capsule `acme.corners.plaited` (an unbroken 2 × 2 plait); four Strands. |
| `presets/leather.style.json` | `acme.corners.leather`: wide ribbons, round Cusps, dark brown on tan. |

The Corner Capsules live in each Template's `capsule_library`, so opening a
Template brings them into the Document, ready to reuse (Capsules panel).

Try it:

```sh
knotwork pack validate packs/examples/acme-corners
knotwork pack build packs/examples/acme-corners -o acme.corners-1.0.0.knotpack
knotwork --presets-dir ~/.knot pack install acme.corners-1.0.0.knotpack
knotwork --presets-dir ~/.knot render my.knot --style acme.corners.leather -o my.svg
```

The `.knotpack` is not committed: it is built from this folder (and the
tests build it the same way).
