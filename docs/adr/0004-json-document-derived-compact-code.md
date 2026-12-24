---
status: accepted
---
# One canonical JSON Document; the Compact code and all other formats are derived and lossy

The stack research recommended RON for its Rust-native enums, and an existing tool's "letters" URL format looked attractive for sharing. We chose a single canonical JSON `.knot` Document with a published JSON Schema and a `format_version`, because JSON can be embedded in SVG metadata and PNG text chunks, parsed in a browser or Python without our crates, validated with existing tooling, and migrated with a written policy. The Compact code (base-3 Break states over a URL-safe alphabet) is kept for share links and QR codes, but it is generated from the Document, carries only Grid size, Breaks and border (optionally Masks and Global flip, never Style), and is never read as the source of truth when a Document is available.

## Consequences

- Any file ever written by a released version must open in all later versions; migrations are code we keep.
- Styles, View state, Purpose/Profile/Material choices and fabrication presets are stored in the Document so a re-render years later matches.
- Importers for other tools' formats (celtic-knot-maker URLs, TikZ `celtic`, ASCII specs) produce a Document; they are one-way.
