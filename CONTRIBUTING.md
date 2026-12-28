# Contributing to VEYARA OS

Thank you for helping build VEYARA OS.

## Engineering Rules

1. **Incremental changes:** Keep pull requests scoped to a single milestone or subsystem.
2. **Real implementations only:** Do not submit empty placeholder crates/modules, hardcoded success responses, or mock system integrations presented as working features.
3. **Upstream first:** Reuse mature upstream components (Fedora Atomic, KDE Plasma, Flatpak, Wine/Proton, Waydroid, KVM/QEMU) before writing replacements.
4. **Honest testing:** Document the exact environment where you tested (OS, arch, container tool, QEMU/hardware). Never claim an ISO booted or an app worked without running it.
5. **Security by default:** Never introduce world-writable paths, unrestricted `sudo`/`polkit` rules, disabled SELinux, or plaintext credentials into configs.
6. **License compliance:** Respect GPL/LGPL/Apache/MIT obligations and never commit proprietary binaries.

## Language Conventions

- **Rust:** System services, VEYARA Bridge compatibility engine, runtime orchestrators, store backend.
- **Qt/QML:** Custom native desktop components (Phase 2+).
- **Python:** Build automation, validators, integration/QEMU test orchestration.
- **POSIX/Bash (`set -euo pipefail`):** Container, ISO, and QEMU wrapper scripts.

## Local Workflow

1. Fork and create a descriptive branch (`feat/...`, `fix/...`, `docs/...`).
2. Make changes following `.editorconfig` formatting.
3. Run `make validate` and ensure every test passes.
4. If touching `os/` or `infrastructure/build-system/`, test container and ISO builds on a Linux `x86_64` host or via the GitHub Actions workflow before merging.
5. Submit a PR describing the objective, changed files, test results, and known limitations.
