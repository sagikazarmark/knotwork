#!/bin/sh
# Ubuntu 24.04 / Debian development prerequisites for Dioxus's GTK3 WebKit
# renderer and rfd's Wayland/X11 portals. Same capabilities as devenv.nix.
set -eu
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev \
  libwayland-dev libxkbcommon-dev libx11-dev libxcb1-dev \
  xdg-desktop-portal xdg-desktop-portal-gtk patchelf
