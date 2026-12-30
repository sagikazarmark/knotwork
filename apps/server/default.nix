{
  lib,
  rustPlatform,
  version,
}:

rustPlatform.buildRustPackage {
  inherit version;
  pname = "knotwork-server";
  src = import ../../nix/source.nix {
    inherit lib;
    files = [ ./src ];
  };
  cargoLock = import ../../nix/cargo-lock.nix;
  buildAndTestSubdir = "apps/server";
  env.CARGO_PROFILE_RELEASE_LTO = "thin";
  meta.mainProgram = "knotwork-server";
}
