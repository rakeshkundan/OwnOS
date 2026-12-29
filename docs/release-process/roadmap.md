# VEYARA OS Phased Roadmap

| Phase | Milestone | Status / Exit Criteria |
| :--- | :--- | :--- |
| **Phase 1** | Base Image, Desktop Foundation, Branding, Reproducible Build & Multi-Arch ISOs | **ISOs Built & Published** (`v0.1.0-dev-arm64-8`, `v0.1.0-dev-amd64-14`); next: physical/QEMU boot & perf benchmarks |
| **Phase 2** | Custom VEYARA Desktop Experience (Qt/QML) | Local live preview (`desktop/preview/`) + Qt 6 QML modules (`Theme`, `VeyaraLauncher`, `VeyaraDock`, `VeyaraControlCenter` in `desktop/qml/`) created; `qml6` packaging & compositor test next |
| **Phase 3** | VEYARA Bridge Core (Rust) + Linux Runtime + VEYARA Store | **Bridge `core`, `detector`, `compatibility-db`, `runtime-manager`, `installer` + `store/backend` (`/api/v1/*` Rust API) done**; Store frontend wiring & Flatpak VM test next |
| **Phase 4** | Windows Compatibility Runtime (Wine / Proton) | **`bridge/windows` adapter done** (isolated per-app `WINEPREFIX`, `win32`/`win64`, Vulkan/DXVK probe, safe launcher); real Linux Wine test matrix next |
| **Phase 5** | Android Compatibility Runtime (Waydroid) | **`bridge/android` adapter done** (Wayland/binder probe, session start/stop, APK install/remove/launch, no GMS bundled); real Linux Waydroid test matrix next |
| **Phase 6** | Experimental `VEYARA MacBridge` | Read-only `.app` (`Info.plist`) & Mach-O / Universal Fat inspection active; honest unsupported diagnostics enforced |
| **Phase 7** | Hardening, Signed Updates & Optimization | `cosign`/`sigstoreSigned` enforcement, SPDX SBOM, automated rollback tests, boot < 20 s & idle RAM < 2 GB benchmarks |
| **Phase 8** | Hardware Qualification & Public Release | Real Intel/AMD laptop & desktop test matrix, beta cycle, signed public ISO release |
