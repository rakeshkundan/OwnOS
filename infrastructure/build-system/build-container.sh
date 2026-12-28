#!/usr/bin/env bash
# Build the VEYARA OS bootc OCI container image from os/base-image/Containerfile.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IMAGE_REGISTRY="${IMAGE_REGISTRY:-ghcr.io/rakeshkundan/ownos}"
IMAGE_TAG="${IMAGE_TAG:-0.1.0-dev}"
TARGET_PLATFORM="${TARGET_PLATFORM:-linux/amd64}"
BASE_IMAGE="${BASE_IMAGE:-quay.io/fedora-ostree-desktops/kinoite:45}"
FULL_IMAGE="${IMAGE_REGISTRY}:${IMAGE_TAG}"
BUILD_DATE="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
DRY_RUN="${DRY_RUN:-0}"

CMD=(
  podman build
  --platform "${TARGET_PLATFORM}"
  --pull=newer
  --build-arg "BASE_IMAGE=${BASE_IMAGE}"
  --build-arg "VEYARA_VERSION=${IMAGE_TAG}"
  --build-arg "BUILD_DATE=${BUILD_DATE}"
  -f "${REPO_ROOT}/os/base-image/Containerfile"
  -t "${FULL_IMAGE}"
  "${REPO_ROOT}"
)

if [[ "${DRY_RUN}" == "1" || "${1:-}" == "--dry-run" ]]; then
  echo "DRY RUN: ${CMD[*]}"
  exit 0
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "ERROR: Building the Fedora Atomic bootc image requires a Linux host (detected: $(uname -s))." >&2
  echo "Tip: Run with --dry-run to inspect the command, or trigger .github/workflows/ci-and-image.yml on GitHub Actions." >&2
  exit 1
fi

if ! command -v podman >/dev/null 2>&1; then
  echo "ERROR: podman is required to build ${FULL_IMAGE}." >&2
  exit 1
fi

echo "Building VEYARA OS container image: ${FULL_IMAGE}"
echo "Base image: ${BASE_IMAGE}"
exec "${CMD[@]}"
