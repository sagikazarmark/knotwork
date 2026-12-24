{ pkgs, ... }:

let
  releaseTools = builtins.fromTOML (builtins.readFile ./apps/studio/scripts/release-tools.toml);
  workspace = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace;
in
{
  imports = [ ./apps/studio/_devenv.nix ];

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
    channel = "stable";
    version = releaseTools.rust;
    targets = [ "wasm32-unknown-unknown" ];
    lld.enable = true;
  };

  profiles.msrv.module.languages.rust.version = "${workspace.package.rust-version}.0";
}
