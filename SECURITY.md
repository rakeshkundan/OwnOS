# Security Policy

Security is a core architectural requirement of VEYARA OS, not an afterthought.

## Reporting a Vulnerability

Please **do not** open public GitHub issues for suspected security vulnerabilities.

Instead, report privately via the repository's GitHub Security Advisory channel (or contact the maintainers through a private channel once published). Include:

- Affected component and commit/image tag
- Impact assessment (privilege escalation, container escape, signature bypass, etc.)
- Minimal reproduction steps or proof of concept
- Suggested mitigation, if known

## Security Baseline

VEYARA OS targets the following mandatory baseline:

- **Mandatory Access Control:** SELinux in `enforcing` mode across base image and runtime layers.
- **Immutable Base:** `/usr` is read-only and updated atomically via signed OCI/`bootc` images.
- **Secure Boot:** Compatible with Fedora signed shim/kernel/bootloader chain (custom signing keys planned in Phase 7).
- **Disk Encryption:** LUKS2 full-disk encryption offered by default in the installer configuration.
- **Privilege Separation:** Desktop UI and future VEYARA Store run unprivileged; privileged operations are mediated through narrowly scoped system services.
- **Sandboxing:** Graphical Linux apps default to Flatpak; Windows apps use isolated per-app Wine prefixes; Android apps run inside Waydroid container isolation.
- **Supply Chain Integrity:** Container image signatures verified via `sigstore`/`cosign` policy (`os/base-image/etc/containers/policy.json`).

## Prohibited Practices

- Never commit plaintext passwords, private signing keys, or API secrets.
- Never disable SELinux globally as a compatibility workaround.
- Never execute untrusted installers with unrestricted root privileges.
- Never instruct users to flash disks or modify host bootloaders without explicit confirmation.
