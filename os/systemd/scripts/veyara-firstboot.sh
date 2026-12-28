#!/usr/bin/env bash
# Idempotent first-boot initialization for VEYARA OS (Phase 1).
# Runs once via veyara-firstboot.service; never modifies /usr.
set -euo pipefail

STATE_DIR="/var/lib/veyara"
STATE_FILE="${STATE_DIR}/firstboot-done"

mkdir -p "${STATE_DIR}"

# Configure Flathub remote safely for Flatpak graphical apps when flatpak is present.
# Does not fail first boot if the machine is offline.
if command -v flatpak >/dev/null 2>&1; then
  if ! flatpak remotes --system --columns=name 2>/dev/null | grep -qx "flathub"; then
    flatpak remote-add --system --if-not-exists flathub \
      https://dl.flathub.org/repo/flathub.flatpakrepo || \
      echo "veyara-firstboot: deferred Flathub remote setup (offline or unreachable)" >&2
  fi
fi

date -u +"%Y-%m-%dT%H:%M:%SZ" > "${STATE_FILE}"
echo "veyara-firstboot: completed"
