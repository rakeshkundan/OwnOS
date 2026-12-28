# VEYARA OS Phased Roadmap

| Phase | Milestone | Exit Criteria |
| :--- | :--- | :--- |
| **Phase 1** | Base Image, Desktop Foundation, Branding, Reproducible Build & QEMU Harness | Repo structured, configs validated, Fedora Atomic `Containerfile` & `bootc-image-builder` ISO pipeline ready, first ISO booted & verified in QEMU on Linux `x86_64` |
| **Phase 2** | Custom VEYARA Desktop Experience (Qt/QML) | VEYARA Shell, Dock, Launcher, Control Center, Settings using `design-tokens.json`; launcher < 300 ms target measured |
| **Phase 3** | VEYARA Bridge Core (Rust) + Linux Runtime + VEYARA Store | Format/arch detector, Flatpak/AppImage/RPM/DEB adapter, unprivileged Store UI communicating with Bridge over versioned IPC |
| **Phase 4** | Windows Compatibility Runtime | Wine/Proton adapter, isolated per-app prefixes, DXVK/VKD3D-Proton, real tested compatibility matrix |
| **Phase 5** | Android Compatibility Runtime | Waydroid container lifecycle, APK install flow, clipboard/file/audio/window integration (no bundled GMS) |
| **Phase 6** | Experimental `VEYARA MacBridge` | `.app` bundle/framework inspector, architecture check, honest unsupported messages, legally permitted KVM/QEMU research |
| **Phase 7** | Hardening, Signed Updates & Optimization | `cosign`/`sigstoreSigned` enforcement, SPDX SBOM, automated rollback tests, boot < 20 s & idle RAM < 2 GB benchmarks |
| **Phase 8** | Hardware Qualification & Public Release | Real Intel/AMD laptop & desktop test matrix, beta cycle, signed public ISO release |
