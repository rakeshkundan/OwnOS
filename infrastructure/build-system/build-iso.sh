#!/usr/bin/env bash
# Generate a bootable VEYARA OS installer ISO using bootc-image-builder.
# Requires: Linux x86_64 host, privileged podman, >= 35 GiB free disk, built container image.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IMAGE_REGISTRY="${IMAGE_REGISTRY:-ghcr.io/rakeshkundan/ownos}"
IMAGE_TAG="${IMAGE_TAG:-0.1.0-dev}"
BUILDER_IMAGE="${BUILDER_IMAGE:-quay.io/centos-bootc/bootc-image-builder:latest}"
ISO_TYPE="${ISO_TYPE:-anaconda-iso}"
OUTPUT_DIR="${OUTPUT_DIR:-${REPO_ROOT}/output}"
CONFIG_FILE="${CONFIG_FILE:-${REPO_ROOT}/os/installer/config.toml}"
CONTAINER_STORAGE="${CONTAINER_STORAGE:-/var/lib/containers/storage}"
FULL_IMAGE="${IMAGE_REGISTRY}:${IMAGE_TAG}"
DRY_RUN="${DRY_RUN:-0}"

CMD=(
  sudo podman run
  --rm
  --privileged
  --pull=newer
  --security-opt label=type:unconfined_t
  --security-opt apparmor=unconfined
  -v "${CONFIG_FILE}:/config.toml:ro"
  -v "${OUTPUT_DIR}:/output"
  -v "${CONTAINER_STORAGE}:/var/lib/containers/storage"
  "${BUILDER_IMAGE}"
  --type "${ISO_TYPE}"
  --use-librepo=True
  --rootfs btrfs
  "${FULL_IMAGE}"
)

if [[ "${DRY_RUN}" == "1" || "${1:-}" == "--dry-run" ]]; then
  echo "DRY RUN: ${CMD[*]}"
  exit 0
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "ERROR: bootc-image-builder ISO generation requires a Linux host (detected: $(uname -s))." >&2
  echo "Tip: Run with --dry-run to inspect the command, or run on a Linux x86_64 builder / GitHub Actions runner." >&2
  exit 1
fi

if ! command -v podman >/dev/null 2>&1; then
  echo "ERROR: podman is required to run bootc-image-builder." >&2
  exit 1
fi

if [[ ! -f "${CONFIG_FILE}" ]]; then
  echo "ERROR: Installer config not found: ${CONFIG_FILE}" >&2
  exit 1
fi

AVAIL_GB="$(( $(df -k "${REPO_ROOT}" | awk 'NR==2 {print $4}') / 1024 / 1024 ))"
if (( AVAIL_GB < 35 )); then
  echo "ERROR: At least 35 GiB free disk is recommended for ISO generation (available: ${AVAIL_GB} GiB)." >&2
  exit 1
fi

mkdir -p "${OUTPUT_DIR}"
echo "Building VEYARA OS ISO (${ISO_TYPE}) from ${FULL_IMAGE}"
echo "Output directory: ${OUTPUT_DIR}"
"${CMD[@]}"

"${REPO_ROOT}/infrastructure/release/generate-checksums.sh"
