#!/usr/bin/env bash
# Inspect host environment readiness for building and testing VEYARA OS (Phase 1).
set -euo pipefail

HOST_OS="$(uname -s)"
HOST_ARCH="$(uname -m)"

echo "=== VEYARA OS Environment Check ==="
echo "Host OS:   ${HOST_OS}"
echo "Host Arch: ${HOST_ARCH}"

if [[ "${HOST_OS}" == "Darwin" ]]; then
  AVAIL_KB="$(df -k . | awk 'NR==2 {print $4}')"
else
  AVAIL_KB="$(df -k . | awk 'NR==2 {print $4}')"
fi
AVAIL_GB="$((AVAIL_KB / 1024 / 1024))"
echo "Free Disk: ${AVAIL_GB} GiB (recommended >= 35 GiB for ISO builds)"

MISSING_BUILD=()
for cmd in podman bootc skopeo; do
  if command -v "${cmd}" >/dev/null 2>&1; then
    printf "  [OK]      %s -> %s\n" "${cmd}" "$(command -v "${cmd}")"
  else
    printf "  [MISSING] %s\n" "${cmd}"
    MISSING_BUILD+=("${cmd}")
  fi
done

echo "--- QEMU / Virtualization ---"
for cmd in qemu-system-x86_64 qemu-img; do
  if command -v "${cmd}" >/dev/null 2>&1; then
    printf "  [OK]      %s -> %s\n" "${cmd}" "$(command -v "${cmd}")"
  else
    printf "  [MISSING] %s\n" "${cmd}"
  fi
done

if [[ -e /dev/kvm && -r /dev/kvm && -w /dev/kvm ]]; then
  echo "  [OK]      /dev/kvm hardware acceleration available"
else
  echo "  [INFO]    /dev/kvm not available (Linux KVM recommended for fast x86_64 VM tests)"
fi

echo "--- Validation Tooling ---"
for cmd in python3 git jq; do
  if command -v "${cmd}" >/dev/null 2>&1; then
    printf "  [OK]      %s -> %s\n" "${cmd}" "$(command -v "${cmd}")"
  else
    printf "  [MISSING] %s\n" "${cmd}"
  fi
done

echo "--- Summary ---"
CAN_BUILD_ISO=1
if [[ "${HOST_OS}" != "Linux" ]]; then
  echo "  * ISO/bootc build requires a Linux host (current: ${HOST_OS})."
  CAN_BUILD_ISO=0
fi
if [[ "${HOST_ARCH}" != "x86_64" ]]; then
  echo "  * Native x86_64 image build recommended (current: ${HOST_ARCH})."
fi
if (( AVAIL_GB < 35 )); then
  echo "  * Insufficient free disk for ISO build (${AVAIL_GB} GiB < 35 GiB recommended)."
  CAN_BUILD_ISO=0
fi
if (( ${#MISSING_BUILD[@]} > 0 )); then
  echo "  * Missing container build tools: ${MISSING_BUILD[*]}"
  CAN_BUILD_ISO=0
fi

if (( CAN_BUILD_ISO == 1 )); then
  echo "  READY: Host meets baseline requirements for container & ISO builds."
else
  echo "  NOT READY for local ISO build. Use Linux x86_64 CI (.github/workflows/ci-and-image.yml) or a Fedora VM/server."
fi
