{ config, lib, pkgs, ... }:

let
  cwd = "${config.git.root}/apps/studio";
  port = toString config.processes."studio:serve".ports.http.value;
in
{
  env = {
    PLAYWRIGHT_BASE_URL = "http://127.0.0.1:${port}";
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  } // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
    # Headless Linux runners have no system EGL vendor for WebKit.
    WEBKIT_EGL_VENDOR = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
  };

  packages = with pkgs; [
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

  dioxus = {
    enable = true;
    web.enable = true;
    lockFile = ../../Cargo.lock;
  };

  browsers.playwright = {
    enable = true;
    packageLock = ./package-lock.json;
    browsers = [
      "chromium"
      "chromium-headless-shell"
      "ffmpeg"
      "firefox"
      "webkit"
    ];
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
}
