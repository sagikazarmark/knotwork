{
  lib,
  projectArgs,
  callPackage,
  buildDioxusBundle,
  cargo-about,
  just,
  python3,
}:

let
  assets = callPackage ./assets.nix { };
in
buildDioxusBundle (projectArgs {
  root = ./.;
  workspace = ../..;
  src = import ../../nix/source.nix {
    inherit lib;
    files = [
      ../../LICENSE-APACHE
      ../../LICENSE-MIT
      ../../deny.toml
      ../../docs/spec/fixtures/1.0.0/free-triangle-trefoil/fixture.knot
      ../../docs/spec/fixtures/1.0.0/plait-2x3/fixture.knot
      ../../packs/knotwork-default
      ../../site/patterns
      ../../crates/cli/src
      ./src
      ./build.rs
      ./bundle
      ./Dioxus.toml
      ./examples/pwa_precache.rs
      ./examples/split_check.rs
      ./index.html
      ./justfile
      ./locales
      ./package.json
      ./public
      ./scripts/release.py
      ./templates
    ];
  };
  cargoLock = import ../../nix/cargo-lock.nix;
  cargoRoot = ".";
  buildAndTestSubdir = "apps/studio";
  fullstack = false;
  buildFeatures = [ "wasm-split" ];
  dxFlags = [ "--wasm-split" ];
  nativeBuildInputs = [
    cargo-about
    just
    python3
  ];
  preBuild = ''
    export CARGO_TARGET_DIR="$PWD/target"
    cp -R ${assets} apps/studio/assets
    ln -s ${assets.modules}/node_modules apps/studio/node_modules
    python3 apps/studio/scripts/release.py notices
  '';
  postBuild = ''
    (cd apps/studio && just finalize "$dxStage/public")
  '';
})
