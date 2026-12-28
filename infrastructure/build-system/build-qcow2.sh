#!/usr/bin/env bash
# Generate a bootable VEYARA OS QCOW2 disk image using bootc-image-builder for fast QEMU testing.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IMAGE_REGISTRY="${IMAGE_REGISTRY:-ghcr.io/veyara-os/veyara-os}"
IMAGE_TAG="${IMAGE_TAG:-0.1.0-dev}"
BUILDER_IMAGE="${BUILDER_IMAGE:-quay.io/centos-bootc/bootc-image-builder:latest}"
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
  --type qcow2
  --rootfs btrfs
  "${FULL_IMAGE}"
)

if [[ "${DRY_RUN}" == "1" || "${1:-}" == "--dry-run" ]]; then
  echo "DRY RUN: ${CMD[*]}"
  exit 0
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "ERROR: bootc-image-builder QCOW2 generation requires a Linux host (detected: $(uname -s))." >&2
  exit 1
fi

if ! command -v podman >/dev/null 2>&1; then
  echo "ERROR: podman is required." >&2
  exit 1
fi

mkdir -p "${OUTPUT_DIR}"
echo "Building VEYARA OS QCOW2 image from ${FULL_IMAGE}"
"${CMD[@]}"
"${REPO_ROOT}/infrastructure/release/generate-checksums.sh"
