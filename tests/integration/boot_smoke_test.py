#!/usr/bin/env python3
"""Headless QEMU boot smoke-test harness for VEYARA OS (Phase 1).

Boots a built QCOW2 or ISO image in QEMU with serial output capture and verifies
that kernel, systemd, and graphical/login milestones appear within the timeout.
Exits non-zero if qemu-system-x86_64 or the requested image is missing.
"""

import argparse
import shutil
import subprocess
import sys
import time
from pathlib import Path


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="VEYARA OS QEMU boot smoke test")
    parser.add_argument("--image", required=True, type=Path, help="Path to .qcow2 or .iso image")
    parser.add_argument("--timeout", type=int, default=180, help="Boot timeout in seconds")
    parser.add_argument("--ram-mb", type=int, default=4096, help="Guest RAM in MiB")
    parser.add_argument("--cpus", type=int, default=2, help="Guest vCPU count")
    parser.add_argument("--log", type=Path, default=Path("output/qemu-smoke.log"), help="Serial log output path")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if shutil.which("qemu-system-x86_64") is None:
        print("ERROR: qemu-system-x86_64 is not installed on this host.", file=sys.stderr)
        return 2
    if not args.image.is_file():
        print(f"ERROR: Image not found: {args.image}", file=sys.stderr)
        return 2

    args.log.parent.mkdir(parents=True, exist_ok=True)
    accel = "kvm" if Path("/dev/kvm").exists() else "tcg"
    cpu = "host" if accel == "kvm" else "qemu64"

    cmd = [
        "qemu-system-x86_64",
        "-machine", "q35",
        "-accel", accel,
        "-cpu", cpu,
        "-smp", str(args.cpus),
        "-m", str(args.ram_mb),
        "-display", "none",
        "-serial", "stdio",
        "-no-reboot",
    ]
    if args.image.suffix == ".iso":
        cmd.extend(["-boot", "d", "-cdrom", str(args.image)])
    else:
        cmd.extend(["-drive", f"file={args.image},if=virtio,format=qcow2"])

    markers = ("Linux version", "VEYARA OS", "Reached target")
    seen = {m: False for m in markers}
    start = time.monotonic()

    print(f"Starting QEMU smoke test ({accel}, timeout={args.timeout}s): {args.image}")
    with args.log.open("w", encoding="utf-8", errors="replace") as log_fh:
        proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
        try:
            assert proc.stdout is not None
            for line in proc.stdout:
                log_fh.write(line)
                for marker in markers:
                    if not seen[marker] and marker in line:
                        seen[marker] = True
                        print(f"  [PASS] Saw boot marker: {marker!r} at {time.monotonic() - start:.1f}s")
                if all(seen.values()):
                    print("SUCCESS: All boot smoke-test markers observed.")
                    return 0
                if time.monotonic() - start > args.timeout:
                    print(f"FAIL: Timeout after {args.timeout}s. Seen: {seen}", file=sys.stderr)
                    return 1
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()

    print(f"FAIL: QEMU exited before all markers appeared. Seen: {seen}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
