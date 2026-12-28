#!/usr/bin/env python3
"""Local interactive VEYARA OS Desktop UI Preview server.

Serves the complete VEYARA OS desktop experience (Shell, Dock, Launcher, Store,
VEYARA Bridge, Files, System Monitor, Settings) on http://127.0.0.1:7788 and
wires it directly to the real compiled Rust `veyara-bridge` CLI and real
repository metadata (design tokens, os-release, packages, policy, wallpaper SVGs).

Local development harness only — never exposes privileged operations.
"""

from __future__ import annotations

import json
import mimetypes
import os
import platform
import shutil
import subprocess
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, Dict, List
from urllib.parse import parse_qs, urlparse

REPO_ROOT = Path(__file__).resolve().parents[2]
PREVIEW_DIR = Path(__file__).resolve().parent
BRIDGE_BIN = REPO_ROOT / "target" / "debug" / "veyara-bridge"

STATIC_ASSETS = {
    "/assets/wallpaper-dark.svg": REPO_ROOT
    / "desktop/themes/veyara-dark/wallpapers/VeyaraHorizon/contents/images_dark/3840x2160.svg",
    "/assets/wallpaper-light.svg": REPO_ROOT
    / "desktop/themes/veyara-dark/wallpapers/VeyaraHorizon/contents/images/3840x2160.svg",
    "/assets/logo-icon.svg": REPO_ROOT
    / "desktop/themes/veyara-dark/icons/hicolor/scalable/apps/veyara-logo-icon.svg",
    "/assets/logo-wordmark.svg": REPO_ROOT
    / "desktop/themes/veyara-dark/pixmaps/veyara-logo-wordmark.svg",
}


def ensure_bridge_binary() -> None:
    if BRIDGE_BIN.is_file():
        return
    if shutil.which("cargo") is None:
        return
    subprocess.run(
        ["cargo", "build", "-p", "veyara-bridge"],
        cwd=str(REPO_ROOT),
        check=False,
    )


def run_bridge_json(args: List[str]) -> Dict[str, Any]:
    ensure_bridge_binary()
    if not BRIDGE_BIN.is_file():
        return {"error": "veyara-bridge binary not built. Run `make bridge-build` first."}
    proc = subprocess.run(
        [str(BRIDGE_BIN), *args, "--json"],
        capture_output=True,
        text=True,
        timeout=10,
        check=False,
    )
    if proc.returncode != 0:
        return {"error": (proc.stderr or proc.stdout).strip() or f"exit code {proc.returncode}"}
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        return {"error": f"Invalid JSON from veyara-bridge: {exc}"}


def parse_kv_file(path: Path) -> Dict[str, str]:
    data: Dict[str, str] = {}
    if not path.is_file():
        return data
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        data[k.strip()] = v.strip().strip('"').strip("'")
    return data


def read_package_manifests() -> Dict[str, List[str]]:
    manifests: Dict[str, List[str]] = {}
    pkg_dir = REPO_ROOT / "os" / "packages"
    if not pkg_dir.is_dir():
        return manifests
    for path in sorted(pkg_dir.glob("*.txt")):
        pkgs = [
            line.strip()
            for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.strip().startswith("#")
        ]
        manifests[path.stem] = pkgs
    return manifests


def read_kargs() -> List[str]:
    path = REPO_ROOT / "os" / "bootloader" / "50-veyara.toml"
    if not path.is_file():
        return []
    kargs: List[str] = []
    in_list = False
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if line.startswith("kargs"):
            in_list = True
            continue
        if in_list:
            if line.startswith("]"):
                break
            token = line.strip().rstrip(",").strip('"').strip("'")
            if token:
                kargs.append(token)
    return kargs


def get_system_snapshot() -> Dict[str, Any]:
    disk = shutil.disk_usage(REPO_ROOT)
    policy_path = REPO_ROOT / "os" / "base-image" / "etc" / "containers" / "policy.json"
    policy: Dict[str, Any] = {}
    if policy_path.is_file():
        policy = json.loads(policy_path.read_text(encoding="utf-8"))

    mem_bytes = None
    if platform.system() == "Darwin":
        try:
            out = subprocess.check_output(["sysctl", "-n", "hw.memsize"], text=True, timeout=2)
            mem_bytes = int(out.strip())
        except Exception:
            mem_bytes = None
    elif Path("/proc/meminfo").is_file():
        for line in Path("/proc/meminfo").read_text(encoding="utf-8").splitlines():
            if line.startswith("MemTotal:"):
                mem_bytes = int(line.split()[1]) * 1024
                break

    return {
        "mode": "local-dev-preview",
        "os_release": parse_kv_file(REPO_ROOT / "os" / "base-image" / "usr" / "lib" / "os-release"),
        "host": {
            "system": platform.system(),
            "release": platform.release(),
            "machine": platform.machine(),
            "hostname": platform.node(),
            "cpu_count": os.cpu_count() or 1,
            "memory_bytes": mem_bytes,
            "disk_total_bytes": disk.total,
            "disk_free_bytes": disk.free,
            "disk_used_bytes": disk.used,
            "repo_root": str(REPO_ROOT),
            "bridge_built": BRIDGE_BIN.is_file(),
        },
        "security": {
            "default_container_policy": policy.get("default", [{}])[0].get("type", "unknown"),
            "trusted_registries": list(policy.get("transports", {}).get("docker", {}).keys()),
            "kargs": read_kargs(),
        },
        "packages": read_package_manifests(),
        "targets": {
            "boot_time_seconds_max": 20,
            "idle_memory_mb_max": 2048,
            "launcher_response_ms_max": 300,
            "desktop_fps_target": 60,
        },
    }


def get_samples() -> List[Dict[str, str]]:
    candidates = [
        ("Calculator.app (macOS Bundle)", "/System/Applications/Calculator.app", "macos"),
        ("TextEdit.app (macOS Bundle)", "/System/Applications/TextEdit.app", "macos"),
        ("veyara-bridge (Compiled Mach-O/ELF)", str(BRIDGE_BIN), "macos" if platform.system() == "Darwin" else "linux"),
        ("os-release (Config File)", str(REPO_ROOT / "os/base-image/usr/lib/os-release"), "config"),
        ("Containerfile (Base Image)", str(REPO_ROOT / "os/base-image/Containerfile"), "config"),
    ]
    return [
        {"label": label, "path": path, "kind": kind}
        for label, path, kind in candidates
        if Path(path).exists()
    ]


def list_repo_dir(rel: str) -> Dict[str, Any]:
    clean_rel = rel.strip().lstrip("/")
    target = (REPO_ROOT / clean_rel).resolve()
    try:
        target.relative_to(REPO_ROOT.resolve())
    except ValueError:
        return {"error": "Access outside repository root is blocked in preview mode."}
    if not target.is_dir():
        return {"error": f"Directory not found: {clean_rel or '.'}"}

    entries: List[Dict[str, Any]] = []
    hidden_skip = {".git", "__pycache__", ".DS_Store"}
    for child in sorted(target.iterdir(), key=lambda p: (not p.is_dir(), p.name.lower())):
        if child.name in hidden_skip:
            continue
        try:
            st = child.stat()
            entries.append(
                {
                    "name": child.name,
                    "rel_path": str(child.relative_to(REPO_ROOT)),
                    "abs_path": str(child),
                    "is_dir": child.is_dir(),
                    "size_bytes": 0 if child.is_dir() else st.st_size,
                }
            )
        except OSError:
            continue
    return {
        "rel_path": "" if target == REPO_ROOT.resolve() else str(target.relative_to(REPO_ROOT)),
        "abs_path": str(target),
        "entries": entries,
    }


class VeyaraPreviewHandler(BaseHTTPRequestHandler):
    def log_message(self, format: str, *args: Any) -> None:
        # Keep stdout clean while showing request errors if needed
        return

    def _send_json(self, payload: Any, status: int = 200) -> None:
        body = json.dumps(payload).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        self.wfile.write(body)

    def _send_file(self, path: Path, content_type: str | None = None) -> None:
        if not path.is_file():
            self.send_error(404, "Not Found")
            return
        body = path.read_bytes()
        ctype = content_type or mimetypes.guess_type(str(path))[0] or "application/octet-stream"
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self) -> None:
        parsed = urlparse(self.path)
        route = parsed.path
        qs = parse_qs(parsed.query)

        if route in ("/", "/index.html"):
            self._send_file(PREVIEW_DIR / "index.html", "text/html; charset=utf-8")
        elif route == "/styles.css":
            self._send_file(PREVIEW_DIR / "styles.css", "text/css; charset=utf-8")
        elif route == "/app.js":
            self._send_file(PREVIEW_DIR / "app.js", "application/javascript; charset=utf-8")
        elif route in STATIC_ASSETS:
            self._send_file(STATIC_ASSETS[route], "image/svg+xml")
        elif route == "/api/tokens":
            self._send_file(REPO_ROOT / "desktop/themes/design-tokens.json", "application/json; charset=utf-8")
        elif route == "/api/system":
            self._send_json(get_system_snapshot())
        elif route == "/api/samples":
            self._send_json({"samples": get_samples()})
        elif route == "/api/bridge/status":
            self._send_json(run_bridge_json(["status"]))
        elif route == "/api/bridge/inspect":
            target = qs.get("path", [""])[0].strip()
            if not target:
                self._send_json({"error": "Missing 'path' query parameter."}, status=400)
                return
            data = run_bridge_json(["inspect", target])
            self._send_json(data, status=200 if "error" not in data else 400)
        elif route == "/api/bridge/plan":
            target = qs.get("path", [""])[0].strip()
            if not target:
                self._send_json({"error": "Missing 'path' query parameter."}, status=400)
                return
            data = run_bridge_json(["plan", target])
            self._send_json(data, status=200 if "error" not in data else 400)
        elif route == "/api/files":
            rel = qs.get("dir", [""])[0]
            data = list_repo_dir(rel)
            self._send_json(data, status=200 if "error" not in data else 400)
        else:
            self.send_error(404, "Not Found")


def main() -> int:
    port = int(os.environ.get("VEYARA_PREVIEW_PORT", "7788"))
    host = "127.0.0.1"
    ensure_bridge_binary()
    server = ThreadingHTTPServer((host, port), VeyaraPreviewHandler)
    print(f"VEYARA OS UI Preview running at http://{host}:{port}")
    print(f"Connected to real Bridge binary: {BRIDGE_BIN} (exists={BRIDGE_BIN.is_file()})")
    print("Press Ctrl+C to stop.")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.")
    finally:
        server.server_close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
