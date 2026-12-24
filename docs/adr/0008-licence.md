---
status: accepted
---
# Code is MIT OR Apache-2.0; bundled design assets are CC0; user outputs are unrestricted

A library that other developers will `cargo add` needs the Rust-ecosystem dual licence; makers selling tattoos, stencils and cast rings must never owe an attribution line for using a bundled template or zoomorph glyph. Historical reconstructions carry their own source notes. `cargo-deny` and `cargo-about` run in CI to keep dependency licences compatible.

Bundled educational content follows the same rule: exercises and lesson flows are written as our own work (CC0) with a courtesy citation of their inspiration (e.g. Mercat's tutorial); material that would carry a copyleft or non-commercial licence is not bundled but may ship as a separately licensed Pattern pack.

*Amended by ADR 0010/0011 (2026-10-28).* One bundled asset is not CC0: the typeface embedded in PDFs for reading, Atkinson Hyperlegible Next, is under the SIL Open Font License 1.1 (copyright 2020-2024 The Atkinson Hyperlegible Next Project Authors, <https://github.com/googlefonts/atkinson-hyperlegible-next>; no Reserved Font Name). The OFL asks only that its copyright line and licence text travel with every copy of the font bytes (§2) — `knotwork-fonts` carries both as constants, every binary that links it can print them (`knotwork licences`, Help ▸ About), and `OFL.txt` ships beside the file — and it leaves documents made with the font unrestricted (§5), so makers still owe no attribution line for a worksheet or chart. `OFL-1.1` is on the `deny.toml` allow list for that crate alone.
