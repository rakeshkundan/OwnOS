# VEYARA OS Driver Strategy (Phase 1)

VEYARA OS relies on upstream Linux kernel drivers and Mesa/Vulkan userspace included in Fedora Atomic Desktop (Kinoite 45).

| Hardware | Driver Stack | Phase 1 Status |
| :--- | :--- | :--- |
| Intel CPUs & iGPUs | In-tree `i915` / `xe` + Mesa Iris/ANV + `libva-intel-media-driver` | Enabled |
| AMD CPUs & GPUs | In-tree `amdgpu` + Mesa RadeonSI/RADV + VA-API | Enabled |
| Wi-Fi / Bluetooth | In-tree kernel modules + `linux-firmware` | Enabled |
| Storage (NVMe / SATA) | In-tree `nvme` / `ahci` + LUKS2 (`dm-crypt`) | Enabled |
| NVIDIA dGPUs (open/nouveau) | In-tree `nouveau` / NVK (Mesa) | Basic fallback; signed proprietary layer planned for optional variant |

## Rules

- Do not bundle out-of-tree unsigned kernel modules in the core image.
- Hardware compatibility claims require documented test logs under `tests/hardware/` (Phase 8).
- Secure Boot compatibility must be preserved on every image variant.
