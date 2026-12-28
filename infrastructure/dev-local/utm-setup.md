# Running VEYARA OS (Fedora Kinoite 45 ARM64) in UTM on Apple Silicon

## 1. Free RAM Before Launching

Because this Mac has **8 GB RAM**, stop the CLI Lima VM before starting UTM:

```bash
limactl stop veyara-dev
```

*(You can always start it again later with `limactl start veyara-dev`.)*

## 2. Official Fedora Kinoite 45 ARM64 Installer ISO

Download the ISO and checksum file (do **not** commit ISOs into this repo):

- **ISO:** `https://dl.fedoraproject.org/pub/fedora/linux/releases/45/Kinoite/aarch64/iso/Fedora-Kinoite-Installer-45-1.4.aarch64.iso`
- **Checksum:** `https://dl.fedoraproject.org/pub/fedora/linux/releases/45/Kinoite/aarch64/iso/Fedora-Kinoite-45-1.4-aarch64-CHECKSUM`

Verify SHA-256 on macOS before installing:

```bash
shasum -a 256 Fedora-Kinoite-Installer-45-1.4.aarch64.iso
```

## 3. Create the VM in UTM

1. Open **UTM** → click **+** (**Create a New Virtual Machine**).
2. Choose **Virtualize** → **Linux**.
3. Check **Use Apple Virtualization** (fastest native M1 performance) or leave unchecked for QEMU mode if you want VirtIO-GPU resizing.
4. Select the downloaded `Fedora-Kinoite-Installer-45-1.4.aarch64.iso` as the **Boot ISO Image**.
5. Recommended settings for an **8 GB M1 Mac**:
   - **Memory:** `3072 MB` (3 GiB)
   - **CPU Cores:** `4`
   - **Storage:** `25 GB` (sparse — only consumes disk as used)
6. Name the VM **`VEYARA OS (Dev)`**, click **Save**, then click **Play**.
7. Complete the Fedora Kinoite graphical installer inside the VM window (create your user account; skip wiping any host disk — UTM only sees the isolated 25 GB virtual disk).
8. After installation finishes and prompts to reboot, eject the ISO in UTM's CD icon menu and reboot into the **KDE Plasma (Wayland)** desktop!

## 4. Apply VEYARA OS Theme & Run `veyara-bridge` Inside the VM

Share `/Users/rakeshkundan/Downloads/universal_os` via UTM Shared Directory (VirtFS/Rosetta) or copy it in, then inside the VM's terminal (Konsole):

```bash
# Apply VEYARA Dark color scheme, icon & 4K VeyaraHorizon wallpaper (no root needed)
./desktop/themes/apply-veyara-theme.sh

# Run repo validation tests
make validate

# Optionally verify Flatpak & recovery status
./os/recovery/veyara-recovery-info.sh
```
