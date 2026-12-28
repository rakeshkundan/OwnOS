# Local Development & Testing (No Linux ISO Required)

You can actively develop and test VEYARA OS locally on macOS (Apple Silicon) **without** building the 4 GiB Fedora ISO every time.

## 1. Instant Native Workflow (Works Right Now — `< 200 MiB` Disk)

The Rust **VEYARA Bridge** workspace (`bridge/`) compiles and runs natively on macOS and Linux using zero external crates:

```bash
# Run both Python repo validation and Rust Bridge unit tests
make test-all

# Inspect host runtime availability honestly
make bridge-status
make bridge-doctor

# Inspect any real app or binary on your Mac (non-executing, read-only)
make bridge-inspect TARGET=/System/Applications/Calculator.app
make bridge-plan    TARGET=/System/Applications/Calculator.app

# JSON output for future VEYARA Store / Qt/QML UI integration
cargo run -q -p veyara-bridge -- inspect /System/Applications/Calculator.app --json
```

## 2. Lightweight Local Linux VM Workflow (Optional — Needs `≥ 20 GiB` Free Disk)

When you want to test Linux-only runtime behavior (`flatpak`, `podman`, `veyara-firstboot.sh`, Linux ELF/AppImage execution, and container builds) locally on Apple Silicon:

1. Free at least **20 GiB** on your SSD (currently `11 GiB` free).
2. Install Lima and launch the Fedora dev VM:
   ```bash
   brew install lima
   limactl start --name=veyara-dev infrastructure/dev-local/lima-veyara.yaml
   limactl shell veyara-dev
   ```
3. Note: the final `x86_64` bootable ISO (`bootc-image-builder`) should still be built on a Linux `x86_64` server or GitHub Actions CI (`ci-and-image.yml`).
