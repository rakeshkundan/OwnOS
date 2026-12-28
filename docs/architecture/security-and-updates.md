# Security & Atomic Update Architecture

## Security Model

| Control | Phase 1 Status | Mechanism |
| :--- | :--- | :--- |
| Mandatory Access Control | Configured | `selinux=1 enforcing=1` in kernel args & Anaconda Kickstart |
| Read-only OS Root | Configured | Immutable `/usr` via Fedora Atomic (`bootc` / OSTree) |
| Disk Encryption | Configured | Interactive LUKS2 option in Anaconda; Btrfs layout for CI QEMU tests |
| Secure Boot | Compatible | Preserves Fedora signed shim/kernel/bootloader chain |
| Container Policy | Configured | Default `reject` policy (`os/base-image/etc/containers/policy.json`) |
| Signed OS Images | Prepared | `registries.d/veyara.yaml` ready for `sigstoreSigned` enforcement in Phase 7 |
| Privilege Separation | Enforced by Design | Store & UI never receive unrestricted root access |
| App Sandboxing | Ready | Flatpak + `bubblewrap` pre-installed; per-app Wine & Waydroid isolation in Phases 4–5 |

## Atomic Update Lifecycle

1. Updates are delivered as OCI container images (`ghcr.io/veyara-os/veyara-os:<tag>`).
2. `bootc upgrade` pulls the image, verifies digest/signature (enforced via `policy.json`), and stages a new deployment beside the active OS.
3. User data (`/var`, `/home`) and applications (Flatpaks) remain cleanly decoupled from the OS image.
4. On reboot, the bootloader boots the new deployment while retaining the previous working deployment for instant rollback via `bootc rollback`.
