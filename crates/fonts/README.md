# knotwork-fonts

The typeface Knotwork embeds in the PDFs people read — worksheets, the stitch
chart's key pages, the box wrap (ADR 0010) — as one pinned file with its
licence notice and its character coverage (ADR 0011).

The font is **Atkinson Hyperlegible Next** (variable `wght` 200–800), vendored
from [google/fonts](https://github.com/google/fonts) at commit
`95f4904fc8bcf26d3420fe315560c96417c6dec7`, path
`ofl/atkinsonhyperlegiblenext/`. Its SHA-256 is pinned by a test: the embedded
subset is cut from these bytes, so a different build of the file would change
every PDF.

From a repository checkout, `just pdf-fonts` restores the variable TTF and
licence using the checksums in `google-fonts.json`.
Cargo builds use the bundled files directly.

Licence: the font is under the SIL Open Font License 1.1 — copyright
2020-2024 The Atkinson Hyperlegible Next Project Authors
(<https://github.com/googlefonts/atkinson-hyperlegible-next>), no Reserved
Font Name — see `fonts/OFL.txt`, also available as [`OFL`]. The code in this
crate is MIT OR Apache-2.0, as the rest of the workspace. Documents made with
the font are unrestricted (OFL §5).
