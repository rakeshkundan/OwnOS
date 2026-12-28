#!/usr/bin/env bash
# Install and apply the VEYARA OS Dark theme & wallpapers for the current user
# inside a KDE Plasma desktop (e.g., Fedora Kinoite ARM64 running in UTM).
# Runs completely unprivileged (~/.local/share).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"

echo "Installing VEYARA OS theme assets into ${DATA_HOME} ..."
mkdir -p \
  "${DATA_HOME}/color-schemes" \
  "${DATA_HOME}/plasma/look-and-feel" \
  "${DATA_HOME}/wallpapers" \
  "${DATA_HOME}/icons/hicolor/scalable/apps"

cp -r "${REPO_ROOT}/desktop/themes/veyara-dark/color-schemes/"* "${DATA_HOME}/color-schemes/"
cp -r "${REPO_ROOT}/desktop/themes/veyara-light/color-schemes/"* "${DATA_HOME}/color-schemes/"
cp -r "${REPO_ROOT}/desktop/themes/veyara-dark/plasma/look-and-feel/"* "${DATA_HOME}/plasma/look-and-feel/"
cp -r "${REPO_ROOT}/desktop/themes/veyara-dark/wallpapers/"* "${DATA_HOME}/wallpapers/"
cp -r "${REPO_ROOT}/desktop/themes/veyara-dark/icons/hicolor/scalable/apps/"* "${DATA_HOME}/icons/hicolor/scalable/apps/"

if command -v plasma-apply-colorscheme >/dev/null 2>&1; then
  plasma-apply-colorscheme VeyaraDark || true
fi

if command -v plasma-apply-wallpaperimage >/dev/null 2>&1; then
  plasma-apply-wallpaperimage "${DATA_HOME}/wallpapers/VeyaraHorizon/contents/images_dark/3840x2160.svg" || true
fi

if command -v plasma-apply-lookandfeel >/dev/null 2>&1; then
  plasma-apply-lookandfeel -a org.veyara.dark.desktop || true
fi

echo "Done! Log out and back in if Plasma panel or icons need a full refresh."
