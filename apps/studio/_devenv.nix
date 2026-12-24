{ config, lib, pkgs, ... }:

let
  cwd = "${config.git.root}/apps/studio";
  releaseTools = builtins.fromTOML (builtins.readFile ./scripts/release-tools.toml);

  # nixpkgs doesn't yet package Playwright 1.66.1. Use its WebKit packaging
  # (including the Linux library fixes) with that driver's browser revision.
  webkit =
    assert lib.assertMsg (releaseTools.playwright-webkit == "1.66.1")
      "Update the Playwright WebKit revision and hashes in apps/studio/_devenv.nix";
    pkgs.playwright-driver.components.webkit.overrideAttrs {
      src = pkgs.fetchzip {
        url = "https://cdn.playwright.dev/dbazure/download/playwright/builds/webkit/2413/webkit-ubuntu-24.04${lib.optionalString pkgs.stdenv.hostPlatform.isAarch64 "-arm64"}.zip";
        stripRoot = false;
        hash = {
          x86_64-linux = "sha256-F0Mpf+ns2DYWACTM/kXOI37lXkf5nrZRU30DstitJSA=";
          aarch64-linux = "sha256-0ZCIRHzu04FBRk9T8XL/7OZmziXaUM9o8x542tzGdnE=";
        }.${pkgs.stdenv.hostPlatform.system};
      };
      # Headless runners have no system EGL vendor for WebKit's GPU process.
      postFixup = ''
        wrapProgram "$out/pw_run.sh" \
          --set __EGL_VENDOR_LIBRARY_FILENAMES "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json" \
          --set LIBGL_ALWAYS_SOFTWARE 1
      '';
    };
in
{
  env = {
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  };

  packages = with pkgs; [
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

  dioxus = {
    enable = true;
    cargoLock = ../../Cargo.lock;
  };

  # Keep the performance baseline separate from the newer WebKit driver.
  profiles.browser.module = {
    browsers.playwright = {
      enable = true;
      version = releaseTools.playwright;
    };
    env.WEBKIT = lib.mkIf pkgs.stdenv.hostPlatform.isLinux "${webkit}/pw_run.sh";
  };

  languages.javascript = {
    enable = true;
    package = pkgs.nodejs_22;
    npm.enable = true;
  };

  tasks."studio:assets" = {
    inherit cwd;
    description = "Build the Studio stylesheet";
    exec = "just build-assets";
  };

  # dx detects tailwind.css and watches it itself.
  processes."studio:serve" = {
    inherit cwd;
    after = [ "studio:assets" ];
    ports.http.allocate = 8080;
    exec = "just serve --port ${toString config.processes."studio:serve".ports.http.value}";
  };
}
