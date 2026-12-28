# VEYARA Bridge Architecture (Planned — Phases 3–6)

`VEYARA Bridge` is the core proprietary Rust subsystem responsible for identifying application formats, determining runtime eligibility, managing isolated execution environments, and integrating installed apps into the desktop launcher.

The **VEYARA Store** never implements platform compatibility directly; it invokes VEYARA Bridge over a versioned local IPC API.

## Planned Rust Module Layout (`bridge/`)

- `application-detector` — magic-byte, extension, and bundle structure detection
- `format-inspector` — ELF, PE/EXE/MSI, Flatpak/Flatpakref, AppImage, RPM/DEB, APK, `.app` bundle inspection
- `architecture-detector` — `x86_64`, `i386`, `arm64`, universal binary detection
- `runtime-registry` — plugin trait interface for independently maintained runtime adapters
- `runtime-manager` — lifecycle management (create, start, stop, reset, remove)
- `dependency-manager` — Vulkan/DXVK/VKD3D, Wine runtimes, Waydroid image checks
- `compatibility-engine` — combines inspected requirements with the tested compatibility DB
- `installation-manager` — staged, checksum/signature-verified, non-root-by-default install transactions
- `application-launcher` & `process-manager` — `.desktop` export, launch sandboxing, crash telemetry
- `compatibility-database` — backed exclusively by real automated test results
- `diagnostics-engine` — actionable failure messages for unsupported apps

## Installation Pipeline

1. User selects an application or installer file.
2. Format & architecture inspection classifies the binary without executing it.
3. Compatibility engine matches requirements against installed runtimes and tested DB entries.
4. Security verification checks signatures, checksums, and declared permissions.
5. Runtime adapter installs into an isolated environment (Flatpak sandbox, per-app Wine prefix, or Waydroid container).
6. Registry records metadata and exports a desktop launcher entry.

## Runtime Adapters & Honest Boundaries

| Adapter | Phase | Technology | Explicit Constraints |
| :--- | :--- | :--- | :--- |
| Linux | Phase 3 | Flatpak (preferred), AppImage, RPM, controlled DEB | Prefer sandboxed Flatpak for GUI apps |
| Windows | Phase 4 | Wine, Proton, DXVK, VKD3D-Proton | Never promise universal Windows compatibility (e.g., kernel anti-cheat) |
| Android | Phase 5 | Waydroid | Do not bundle proprietary Google Mobile Services without authorization |
| macOS (Experimental) | Phase 6 | `VEYARA MacBridge` inspection + legally permitted KVM/QEMU | Never claim Wine runs macOS apps; respect Apple licensing & hardware rules |
