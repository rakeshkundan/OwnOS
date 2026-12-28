# Third-Party Licenses & Redistribution Notes

VEYARA OS original scripts, build definitions, desktop defaults, branding assets, and documentation are licensed under the **Apache License 2.0**.

When building and distributing VEYARA OS images, you are distributing an aggregation of upstream open-source components. Every component keeps its own original license:

| Component | Upstream License | Redistribution Note |
| :--- | :--- | :--- |
| Linux kernel | GPL-2.0-only (with Linux-syscall-note) | Corresponding source offer required for binary redistribution |
| Fedora Atomic / Kinoite base | Various (Fedora-approved FOSS licenses) | Preserve RPM metadata and SRPM references |
| `bootc` / `rpm-ostree` / `ostree` | MIT / Apache-2.0 / LGPL-2.0+ | Preserve notices |
| KDE Plasma & Frameworks | GPL-2.0+ / LGPL-2.1+ | Preserve notices and source availability |
| PipeWire / Wayland / Mesa | MIT / LGPL-2.1+ | Preserve notices |
| Flatpak | LGPL-2.1+ | Preserve notices |
| Wine / Proton *(Phase 4)* | LGPL-2.1+ / BSD-3-Clause | Never bundle proprietary Windows DLLs |
| Waydroid *(Phase 5)* | GPL-3.0 | **Do not bundle Google Mobile Services (GMS) / proprietary APKs** without explicit licensing |
| Apple macOS / Darwin *(Phase 6)* | Proprietary (Apple EULA) | Never redistribute macOS binaries or bypass Apple hardware/license restrictions |

## Fonts & Visual Assets

- VEYARA SVG brand marks and wallpapers in `desktop/themes/` are original vector assets licensed under **CC-BY-SA-4.0 OR Apache-2.0**.
- System fonts (`google-noto-sans-fonts`, `jetbrains-mono-fonts`) are pulled from Fedora repositories under their upstream SIL OFL-1.1 licenses.

## Compliance Checklist Before Public Release

1. Generate and publish an SPDX/CycloneDX SBOM for every released image tag.
2. Archive or link exact source RPMs / commit hashes corresponding to GPL/LGPL components.
3. Verify no proprietary firmware, codecs, Google Apps, or Apple binaries were accidentally bundled without license authorization.
4. Keep SPDX license identifiers updated as new subsystems are introduced.
