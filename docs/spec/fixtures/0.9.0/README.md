# Synthetic format 0.9.0 fixtures

Format 0.9 was never released. These files exercise the migration machinery of
`knotwork-format` (05 §6.2): the registered step `0.9.0 → 1.0.0`

- renames `design.source.size: [cols, rows]` to `cols` and `rows`;
- renames `design.flip_all` to `design.global_flip`;
- cannot map `style.legacy_glow` and moves it, verbatim, to `_migration_notes`.

`plait-2x3` migrates to `../1.0.0/plait-2x3` plus one migration note
(`crates/format/tests/fixtures.rs`). Keep these files verbatim.
