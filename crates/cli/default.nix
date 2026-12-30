{
  lib,
  rustPlatform,
  stdenv,
  target ? null,
  version,
}:

rustPlatform.buildRustPackage (
  {
    inherit version;
    pname = "knotwork-cli";
    src = import ../../nix/source.nix {
      inherit lib;
      files = [ ./src ];
    };
    cargoLock = import ../../nix/cargo-lock.nix;
    buildAndTestSubdir = "crates/cli";
    env.CARGO_PROFILE_RELEASE_LTO = "thin";
    meta.mainProgram = "knotwork";
  }
  // lib.optionalAttrs (target != null) {
    inherit target;
    bin = "knotwork";
    # Cargo fingerprints the vendor path, which varies per build on Darwin.
    cacheDependencies = stdenv.buildPlatform.isLinux;
  }
)
