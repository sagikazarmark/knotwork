{
  inputs,
  lib,
  pkgs,
  ...
}:

let
  inherit (inputs.knotwork.packages.${pkgs.stdenv.hostPlatform.system}) knotwork;
  # Releases use the project toolchain even when the MSRV shell is active.
  toolchain =
    (inputs.rust-overlay.lib.mkRustBin { } pkgs).fromRustupToolchainFile
      ./rust-toolchain.toml;
  portableRustPlatform = inputs.portable-rust.lib.makePortableRustPlatform {
    inherit pkgs;
    rustToolchain = toolchain.override { extensions = [ ]; };
  };
  releaseTargets = with inputs.portable-rust.lib.targets; [
    aarch64-darwin
    aarch64-linux-glibc
    x86_64-linux-glibc
    x86_64-linux-musl
  ];
in
{
  imports = [
    inputs.dioxus.devenvModules.default
    (inputs.extras + "/modules/integrations/browsers.nix")
    ./apps/studio/_devenv.nix
  ];

  cachix.pull = [ "sagikazarmark-ci" ];

  dotenv.enable = true;

  packages = with pkgs; [
    just
    jq
    curl
    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  languages.rust = {
    enable = true;
    lld.enable = true;
    toolchainFile = lib.mkDefault ./rust-toolchain.toml;
  };

  profiles.msrv.module.languages.rust = {
    toolchainFile = null;
    channel = "stable";
    version = lib.versions.pad 3 (lib.importTOML ./Cargo.toml).workspace.package.rust-version;
  };

  outputs.release = inputs.extras.lib.mkReleaseArtifacts pkgs {
    inherit (knotwork) version;
    name = knotwork.pname;
    binaries = lib.genAttrs' releaseTargets (target: {
      name = target.rustTarget;
      value = knotwork.override {
        rustPlatform = portableRustPlatform;
        inherit target;
      };
    });
    archive.extraFiles = {
      LICENSE-APACHE = ./LICENSE-APACHE;
      LICENSE-MIT = ./LICENSE-MIT;
      "README.md" = ./README.md;
    };
  };
}
