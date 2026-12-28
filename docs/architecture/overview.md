# VEYARA OS — System Architecture Overview

## Mission

Provide a unified, secure, atomic Linux desktop operating system where applications from Linux, Windows, Android, and (experimentally, where legally permitted) macOS can be discovered, installed, launched, and updated through one cohesive experience.

## Layered Architecture

```text
┌─────────────────────────────────────────────────────────────────────────┐
│  Desktop & User Experience (Phase 1: KDE Plasma / Phase 2: Qt/QML)      │
│  Veyara Shell · Dock · Launcher · Control Center · Store · Settings     │
├─────────────────────────────────────────────────────────────────────────┤
│  Application Compatibility Layer — VEYARA BRIDGE (Phase 3–6, Rust)      │
│  Detector · Format/Arch Inspector · Registry · Dependency & Runtime Mgr │
│   ┌──────────────┬──────────────┬──────────────┬────────────────────┐   │
│   │ Linux        │ Windows      │ Android      │ macOS (Exp.)       │   │
│   │ Flatpak/RPM/ │ Wine/Proton/ │ Waydroid     │ VEYARA MacBridge   │   │
│   │ AppImage/DEB │ DXVK/VKD3D   │ Container    │ Inspect + KVM/QEMU │   │
│   └──────────────┴──────────────┴──────────────┴────────────────────┘   │
├─────────────────────────────────────────────────────────────────────────┤
│  System Services (Rust, D-Bus/IPC, least-privilege polkit boundaries)   │
│  Hardware · Graphics · Audio · Networking · Storage · Security · Update │
├─────────────────────────────────────────────────────────────────────────┤
│  Immutable Atomic OS Foundation (Phase 1 — Implemented)                 │
│  Fedora Atomic (Kinoite 45) · bootc / rpm-ostree · Linux kernel         │
│  systemd · Wayland · PipeWire · Mesa/Vulkan · SELinux · KVM/QEMU        │
└─────────────────────────────────────────────────────────────────────────┘
```

## Key Architectural Decisions

1. **Fedora Atomic (`bootc` / Kinoite 45) over custom LFS:** Reuses upstream kernel, driver, SELinux, and OSTree engineering while enabling signed, reproducible OCI image delivery and instant rollback.
2. **KDE Plasma (Wayland) as Phase 1 foundation:** Ships a proven Wayland compositor (`kwin_wayland`), portal integration, accessibility, and multi-monitor support immediately while custom VEYARA Qt/QML components roll out progressively in Phase 2.
3. **Single source of truth for OS customization:** Package manifests (`os/packages/*.txt`), design tokens (`desktop/themes/design-tokens.json`), kernel args (`os/bootloader/50-veyara.toml`), and image metadata (`os/base-image/image.toml`) feed both the Containerfile and automated tests.
4. **No empty placeholders:** Future subsystems (`bridge/`, `store/`, `services/`, `ai/`) are designed here and added with working code in their assigned phase.

## Related Documents

- [VEYARA Bridge Design](veyara-bridge.md)
- [Security & Atomic Updates](security-and-updates.md)
- [Building & QEMU Guide](../developer-guide/building.md)
- [Phased Roadmap](../release-process/roadmap.md)
