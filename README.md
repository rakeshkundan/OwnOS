# VEYARA OS

> **One OS. Every App. One Experience.**

VEYARA OS is a modular, atomic, security-first Linux desktop operating system designed around a single goal: users should not need to switch operating systems just because an application was built for another platform.

Built on **Fedora Atomic Desktop (Kinoite / `bootc` / `rpm-ostree`)**, **KDE Plasma (Wayland)**, **PipeWire**, **SELinux**, and **Flatpak**, VEYARA OS keeps custom engineering focused on modular desktop integration, atomic system delivery, and the upcoming **VEYARA Bridge** universal compatibility engine.

---

## Project Status

**Current Milestone:** Phase 1 — Atomic Linux Base Image, Desktop Foundation, Branding, Reproducible Build System, and QEMU Harness.

| Phase | Scope | Status |
| :--- | :--- | :--- |
| **Phase 1** | Fedora Atomic base image, bootloader/installer config, KDE Plasma foundation, VEYARA branding & theme, reproducible ISO/QCOW2 scripts, QEMU harness, CI workflow | **In Progress (Foundation Implemented; ISO build requires Linux x86-64 runner)** |
| **Phase 2** | Custom VEYARA Shell, Launcher, Dock, Control Center, Settings (Qt/QML) | Planned |
| **Phase 3** | VEYARA Bridge core (Rust), Linux runtime (Flatpak/AppImage/RPM/DEB), VEYARA Store | Planned |
| **Phase 4** | Windows runtime adapter (Wine, Proton, DXVK, VKD3D-Proton) | Planned |
| **Phase 5** | Android runtime adapter (Waydroid container lifecycle & desktop integration) | Planned |
| **Phase 6** | Experimental `VEYARA MacBridge` (bundle inspection & legally permitted KVM/QEMU guidance) | Planned |
| **Phase 7** | Hardened signing, atomic rollback tests, security audits, performance tuning | Planned |
| **Phase 8** | Hardware qualification, beta testing, public release | Planned |

---

## Repository Structure

Only modules with real Phase 1 artifacts are populated today. Future subsystem directories (`bridge/`, `store/`, `services/`, `ai/`) will be added as their respective phases begin — no empty placeholder modules.

```text
.
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── SECURITY.md
├── Makefile
├── LICENSES/
│   └── LICENSE-NOTES.md
├── os/
│   ├── base-image/          # Fedora Atomic / bootc Containerfile, image manifest, os-release, skel/policy
│   ├── bootloader/          # Kernel arguments and Secure Boot / BLS configuration
│   ├── drivers/             # GPU/Mesa/Vulkan/hardware firmware notes & modprobe defaults
│   ├── installer/           # bootc-image-builder config.toml & Anaconda Kickstart
│   ├── packages/            # Layered RPM package manifests (base, graphics, compat-prep, exclusions)
│   ├── recovery/            # Atomic rollback and recovery documentation & helper unit
│   └── systemd/             # System presets, first-boot unit, and idempotent provisioning script
├── desktop/
│   ├── shell/               # Default KDE Plasma (Wayland) XDG configurations & panel layout
│   └── themes/              # VEYARA Dark & Light color schemes, Look-and-Feel, SVG marks & wallpapers
├── infrastructure/
│   ├── build-system/        # Reproducible container, ISO, QCOW2 build scripts & QEMU launcher
│   ├── ci-cd/               # GitHub Actions workflows (validation + Linux ISO build)
│   ├── release/             # Release checksum/SBOM generation script & notes
│   └── signing/             # Sigstore/cosign image signing policy & setup guide
├── tests/
│   ├── unit/                # Repository, manifest, config, XML/SVG, and script validation tests
│   └── integration/         # QEMU VM boot smoke-test harness
└── docs/
    ├── architecture/        # System, VEYARA Bridge, security & atomic update architecture
    ├── developer-guide/     # Build, QEMU, and local development guide
    └── release-process/     # Phased roadmap and release checklist
```

---

## Target Platform

- **Architecture:** `x86_64` (desktops and laptops)
- **CPUs:** Intel and AMD (`x86_64-v2+` baseline)
- **Graphics:** Integrated and dedicated GPUs via Mesa, Vulkan, and optional signed driver layers
- **Init / Updates:** `systemd` + `bootc` / `rpm-ostree` (signed, image-based atomic updates with rollback)
- **Display Server:** Wayland (KDE Plasma)
- **Audio:** PipeWire + WirePlumber
- **Security:** SELinux enforcing, Secure Boot compatible, LUKS2 installer support, Flatpak sandboxing

---

## Quick Start

### 1. Validate the repository (works on macOS, Linux, or CI)

```bash
make validate
```

This runs syntax checks on shell scripts, validates TOML/JSON/XML/SVG/desktop configurations, and executes the Python unit test suite.

### 2. Build the bootable container image (Linux x86-64 with `podman`)

```bash
make build-container
```

### 3. Build the bootable installer ISO (Linux x86-64 with privileged `podman` & ≥ 35 GB free disk)

```bash
make build-iso
```

### 4. Boot in QEMU (requires `qemu-system-x86_64` and `qemu-img`)

```bash
make run-qemu
```

See [docs/developer-guide/building.md](docs/developer-guide/building.md) for full host requirements, environment overrides, and troubleshooting.

---

## Design Principles

1. **Upstream-first:** Integrate mature projects (Linux, Fedora Atomic, KDE Plasma, Flatpak, Wine/Proton, Waydroid, KVM/QEMU) instead of rewriting kernels or forking ecosystems.
2. **Atomic reliability:** Application installs never mutate the immutable `/usr` base system; failed updates roll back cleanly via `bootc`/`rpm-ostree`.
3. **Least privilege:** Frontends and stores never receive unrestricted root privileges; privileged operations go through audited, typed system services.
4. **Honest compatibility:** Windows and macOS compatibility are never overstated. Every compatibility claim in the future database will be backed by automated test results.
5. **No fake stubs:** Every committed file performs a real build, config, branding, testing, or documentation function.

---

## License

VEYARA OS original code, scripts, configurations, and documentation are licensed under the **Apache License 2.0** (see [LICENSE](LICENSE)). Third-party upstream packages retain their original licenses; see [LICENSES/LICENSE-NOTES.md](LICENSES/LICENSE-NOTES.md).
