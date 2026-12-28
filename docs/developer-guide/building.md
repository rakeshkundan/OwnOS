# Building & Testing VEYARA OS (Developer Guide)

## Host Requirements

| Workflow | OS / Arch | Tools | Free Disk |
| :--- | :--- | :--- | :--- |
| Repository validation (`make validate`) | macOS, Linux, CI | `python3` (3.9+), `bash` | < 100 MiB |
| Container image build (`make build-container`) | Linux `x86_64` | `podman`, `skopeo` | ≥ 20 GiB |
| Installer ISO / QCOW2 build (`make build-iso`) | Linux `x86_64` | `podman` (privileged), `bootc-image-builder` image | ≥ 35 GiB |
| VM testing (`make run-qemu`) | Linux (KVM) or macOS (TCG) | `qemu-system-x86_64`, `qemu-img`, OVMF UEFI firmware | ≥ 45 GiB (40 GiB virtual disk) |

Run `make check-env` to inspect your machine's readiness before building.

## Commands

### 1. Validate configs, manifests, SVGs, and scripts (safe on any host)

```bash
make validate
```

### 2. Preview exact build commands without executing

```bash
./infrastructure/build-system/build-container.sh --dry-run
./infrastructure/build-system/build-iso.sh --dry-run
./infrastructure/build-system/build-qcow2.sh --dry-run
./infrastructure/build-system/run-qemu.sh --dry-run
```

### 3. Build the atomic container image (Linux `x86_64`)

```bash
make build-container IMAGE_REGISTRY=localhost/veyara-os IMAGE_TAG=0.1.0-dev
```

### 4. Build the bootable installer ISO (Linux `x86_64`)

```bash
make build-iso IMAGE_REGISTRY=localhost/veyara-os IMAGE_TAG=0.1.0-dev
```

Artifacts are written to `output/bootiso/install.iso` with SHA-256 hashes in `output/SHA256SUMS`.

### 5. Boot safely in QEMU

```bash
# Interactive graphical VM (auto-detects KVM on Linux)
make run-qemu

# Headless smoke test (serial console verification)
python3 tests/integration/boot_smoke_test.py --image output/qcow2/disk.qcow2 --timeout 180
```

## Note on Building from macOS (Apple Silicon)

Building an `x86_64` Fedora Atomic installer ISO requires Linux kernel namespaces, loop devices, SELinux labeling, and ~35 GiB free disk space. On macOS, either:

1. Trigger `.github/workflows/ci-and-image.yml` via GitHub Actions `workflow_dispatch` with `build_iso: true`, **or**
2. Use a Fedora Linux `x86_64` build VM / remote server and run `make build-container && make build-iso`.
