{
  lib,
  files,
}:
lib.fileset.toSource {
  root = ../.;
  fileset = lib.fileset.unions (
    [
      ../Cargo.toml
      ../Cargo.lock
      ../apps/server/Cargo.toml
      ../apps/server/src/main.rs
      ../apps/studio/Cargo.toml
      ../apps/studio/src/main.rs
      ../crates/cli/Cargo.toml
      ../crates/core/benches
      ../crates/fab/examples
      ../crates/fonts/fonts
      ../crates/format/examples
      ../crates/format/presets
      ../crates/render/examples
    ]
    ++ lib.concatMap (crate: [
      (crate + "/Cargo.toml")
      (crate + "/README.md")
      (crate + "/src")
    ]) [
      ../crates/core
      ../crates/fab
      ../crates/fonts
      ../crates/format
      ../crates/geom
      ../crates/platform
      ../crates/presets
      ../crates/render
    ]
    ++ files
  );
}
