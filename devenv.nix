{
  config,
  inputs,
  lib,
  pkgs,
  ...
}:

let
  cwd = "${config.git.root}/apps/studio";
  port = toString config.processes."studio:serve".ports.http.value;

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
  cachix.pull = [ "sagikazarmark-ci" ];
  dotenv.enable = true;

  env = {
    PLAYWRIGHT_BASE_URL = "http://127.0.0.1:${port}";
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  } // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
    # Headless Linux runners have no system EGL vendor for WebKit.
    WEBKIT_EGL_VENDOR = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
  };

  packages = with pkgs; [
    just
    actionlint
    jq
    curl
    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch

    caddy
    cargo-about
    bun
    python3
    pkg-config
    openssl
  ] ++ lib.optionals stdenv.hostPlatform.isLinux [
    gtk3
    webkitgtk_4_1
    libayatana-appindicator
    librsvg
    xdotool
    wayland
    libxkbcommon
    libx11
    libxcb
    xdg-desktop-portal
    xdg-desktop-portal-gtk
    patchelf
  ];

  browsers = {
    lightpanda = {
      enable = true;
      serve.enable = true;
      serve.protocols = [ "cdp" ];
    };

    playwright = {
      enable = true;
      packageLock = ./apps/studio/package-lock.json;
      browsers = [
        "chromium"
        "chromium-headless-shell"
        "ffmpeg"
        "firefox"
        "webkit"
      ];
    };
  };

  languages.rust = {
    enable = true;
    lld.enable = true;
    toolchainFile = lib.mkDefault ./rust-toolchain.toml;
  };

  languages.javascript = {
    enable = true;
    package = pkgs.nodejs_22;
    npm.enable = true;
  };

  dioxus = {
    enable = true;
    cargoLock = ./Cargo.lock;
  };

  tasks."studio:assets" = {
    inherit cwd;
    description = "Build the Studio stylesheet";
    exec = "just build-assets";
  };

  processes."studio:assets" = {
    inherit cwd;
    after = [ "studio:assets" ];
    exec = "just watch-assets";
  };

  processes."studio:serve" = {
    inherit cwd;
    after = [ "devenv:processes:studio:assets@started" ];
    ports.http.allocate = 8080;
    exec = "just serve --port ${port}";
    ready = {
      exec = "${pkgs.curl}/bin/curl -fsS -H 'Accept: text/html' http://127.0.0.1:${port}/ | grep -Fq 'knotwork-studio.js'";
      period = 1;
    };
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
