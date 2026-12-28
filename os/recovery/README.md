# VEYARA OS Recovery & Atomic Rollback

VEYARA OS uses image-based atomic deployments (`bootc` / `rpm-ostree`).

## Built-in Recovery Guarantees

1. **Previous Deployment Rollback:** Every system update retains the previously booted OS image in the bootloader menu.
2. **Immutable Base (`/usr`):** Failed application installs (Flatpak, Wine, Waydroid, etc.) cannot corrupt `/usr`.
3. **Inspection Tool:** Run `veyara-recovery-info` to display the active deployment, pending/rollback status, SELinux state, and bootc health without modifying the system.

## Common Recovery Commands

```bash
# View deployed OS images and rollback slots
sudo bootc status
# or
rpm-ostree status

# Roll back to the previous working OS image
sudo bootc rollback
# then reboot

# Verify system files against the signed OSTree commit
sudo ostree fsck
```

If an update fails to boot, hold `Shift` (BIOS) or `Esc` (UEFI) at startup and select the previous `VEYARA OS` boot entry.
