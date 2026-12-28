#!/usr/bin/env bash
set -euo pipefail

echo "=== VEYARA OS Recovery & Deployment Status ==="
if [[ -r /usr/lib/os-release ]]; then
  # shellcheck disable=SC1091
  source /usr/lib/os-release
  echo "OS: ${PRETTY_NAME:-unknown}"
fi

if command -v getenforce >/dev/null 2>&1; then
  echo "SELinux: $(getenforce)"
fi

if command -v bootc >/dev/null 2>&1 && [[ "${EUID}" -eq 0 ]]; then
  echo "--- bootc status ---"
  bootc status || true
elif command -v rpm-ostree >/dev/null 2>&1; then
  echo "--- rpm-ostree status ---"
  rpm-ostree status || true
elif command -v bootc >/dev/null 2>&1; then
  echo "INFO: Run with sudo to inspect full bootc deployment status (sudo veyara-recovery-info)."
else
  echo "WARNING: Neither bootc nor rpm-ostree is available."
fi
