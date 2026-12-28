#!/usr/bin/env bash
# Generate SHA-256 checksums for built release artifacts under OUTPUT_DIR.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUTPUT_DIR="${OUTPUT_DIR:-${REPO_ROOT}/output}"
CHECKSUM_FILE="${OUTPUT_DIR}/SHA256SUMS"

if [[ ! -d "${OUTPUT_DIR}" ]]; then
  echo "ERROR: Output directory does not exist: ${OUTPUT_DIR}" >&2
  exit 1
fi

HASH_CMD=""
if command -v sha256sum >/dev/null 2>&1; then
  HASH_CMD="sha256sum"
elif command -v shasum >/dev/null 2>&1; then
  HASH_CMD="shasum -a 256"
else
  echo "ERROR: Neither sha256sum nor shasum is available." >&2
  exit 1
fi

ARTIFACTS=()
while IFS= read -r line; do
  ARTIFACTS+=("${line}")
done < <(find "${OUTPUT_DIR}" -maxdepth 3 \( -name '*.iso' -o -name '*.qcow2' -o -name '*.raw' \) | sort)

if (( ${#ARTIFACTS[@]} == 0 )); then
  echo "WARNING: No ISO/QCOW2/RAW artifacts found under ${OUTPUT_DIR}." >&2
  exit 0
fi

(
  cd "${OUTPUT_DIR}"
  : > "${CHECKSUM_FILE}"
  for file in "${ARTIFACTS[@]}"; do
    rel="${file#${OUTPUT_DIR}/}"
    ${HASH_CMD} "${rel}" >> "${CHECKSUM_FILE}"
  done
)

echo "Wrote checksums to ${CHECKSUM_FILE}:"
cat "${CHECKSUM_FILE}"
