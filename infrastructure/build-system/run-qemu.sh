#!/usr/bin/env bash
# Boot a VEYARA OS ISO or QCOW2 artifact in QEMU (x86_64) for safe isolated testing.
# Never touches host disks or host bootloaders.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUTPUT_DIR="${OUTPUT_DIR:-${REPO_ROOT}/output}"
VM_RAM_MB="${VM_RAM_MB:-4096}"
VM_CPUS="${VM_CPUS:-4}"
VM_DISK_SIZE="${VM_DISK_SIZE:-40G}"
VM_DISK="${VM_DISK:-${OUTPUT_DIR}/veyara-test-disk.qcow2}"
HEADLESS="${HEADLESS:-0}"
DRY_RUN="${DRY_RUN:-0}"
IMAGE_PATH=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --image)
      IMAGE_PATH="$2"
      shift 2
      ;;
    --headless)
      HEADLESS=1
      shift
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    *)
      echo "Unknown option: $1" >&2
      echo "Usage: $0 [--image /path/to/file.iso|.qcow2] [--headless] [--dry-run]" >&2
      exit 2
      ;;
  esac
done

# Auto-discover built artifact under output/ if --image not provided
if [[ -z "${IMAGE_PATH}" ]]; then
  if [[ -f "${OUTPUT_DIR}/qcow2/disk.qcow2" ]]; then
    IMAGE_PATH="${OUTPUT_DIR}/qcow2/disk.qcow2"
  elif [[ -f "${OUTPUT_DIR}/bootiso/install.iso" ]]; then
    IMAGE_PATH="${OUTPUT_DIR}/bootiso/install.iso"
  else
    ISO_CANDIDATE="$(find "${OUTPUT_DIR}" -maxdepth 3 \( -name '*.iso' -o -name '*.qcow2' \) 2>/dev/null | head -n 1 || true)"
    IMAGE_PATH="${ISO_CANDIDATE}"
  fi
fi

# Detect hardware acceleration safely
ACCEL_ARGS=("-accel" "tcg")
CPU_MODEL="qemu64"
if [[ -e /dev/kvm && -r /dev/kvm && -w /dev/kvm ]]; then
  ACCEL_ARGS=("-accel" "kvm")
  CPU_MODEL="host"
fi

# Locate OVMF UEFI firmware on common Linux/Homebrew paths
OVMF_CODE=""
for p in \
  /usr/share/edk2/ovmf/OVMF_CODE.fd \
  /usr/share/OVMF/OVMF_CODE.fd \
  /usr/share/qemu/OVMF.fd \
  /opt/homebrew/share/qemu/edk2-x86_64-code.fd; do
  if [[ -f "${p}" ]]; then
    OVMF_CODE="${p}"
    break
  fi
done

QEMU_ARGS=(
  qemu-system-x86_64
  -machine q35
  "${ACCEL_ARGS[@]}"
  -cpu "${CPU_MODEL}"
  -smp "${VM_CPUS}"
  -m "${VM_RAM_MB}"
  -nic "user,model=virtio-net-pci,hostfwd=tcp::2222-:22"
  -device virtio-rng-pci
)

if [[ -n "${OVMF_CODE}" ]]; then
  QEMU_ARGS+=(-drive "if=pflash,format=raw,readonly=on,file=${OVMF_CODE}")
fi

if [[ "${HEADLESS}" == "1" ]]; then
  QEMU_ARGS+=(-display none -serial stdio)
else
  QEMU_ARGS+=(-vga virtio -display default,gl=on -device virtio-sound-pci)
fi

if [[ "${DRY_RUN}" == "1" ]]; then
  echo "DRY RUN: ${QEMU_ARGS[*]} (image: ${IMAGE_PATH:-<none found>})"
  exit 0
fi

if ! command -v qemu-system-x86_64 >/dev/null 2>&1; then
  echo "ERROR: qemu-system-x86_64 is not installed." >&2
  echo "Install on Fedora: sudo dnf install qemu-system-x86 edk2-ovmf" >&2
  echo "Install on macOS:  brew install qemu" >&2
  exit 1
fi

if [[ -z "${IMAGE_PATH}" || ! -f "${IMAGE_PATH}" ]]; then
  echo "ERROR: No bootable ISO or QCOW2 artifact found under ${OUTPUT_DIR}." >&2
  echo "Run 'make build-iso' or 'make build-qcow2' on a Linux x86_64 host, or pass --image <path>." >&2
  exit 1
fi

if [[ "${IMAGE_PATH}" == *.iso ]]; then
  if [[ ! -f "${VM_DISK}" ]]; then
    if ! command -v qemu-img >/dev/null 2>&1; then
      echo "ERROR: qemu-img is required to create the virtual target disk ${VM_DISK}." >&2
      exit 1
    fi
    mkdir -p "$(dirname "${VM_DISK}")"
    qemu-img create -f qcow2 "${VM_DISK}" "${VM_DISK_SIZE}"
  fi
  QEMU_ARGS+=(-boot d -cdrom "${IMAGE_PATH}" -drive "file=${VM_DISK},if=virtio,format=qcow2")
else
  QEMU_ARGS+=(-drive "file=${IMAGE_PATH},if=virtio,format=qcow2")
fi

echo "Launching QEMU with ${IMAGE_PATH} (${VM_CPUS} vCPUs, ${VM_RAM_MB} MiB RAM, accel=${ACCEL_ARGS[1]})"
exec "${QEMU_ARGS[@]}"
