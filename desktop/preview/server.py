#!/usr/bin/env python3
"""Local interactive VEYARA OS Desktop UI Preview server.

Serves the complete VEYARA OS desktop experience on http://127.0.0.1:7788 and
proxies all `/api/v1/*` requests directly to the real compiled Rust
`veyara-store-api` server (auto-started on 127.0.0.1:7790 if not running).

Local development harness only — never exposes privileged operations.
"""

from __future__ import annotations

import atexit
import json
import mimetypes
import os
import platform
import shutil
import socket
import subprocess
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any, Dict, List, Optional
from urllib.error import HTTPError, URLError
from urllib.parse import parse_qs, urlparse
from urllib.request import Request, urlopen

REPO_ROOT = Path(__file__).resolve().parents[2]
PREVIEW_DIR = Path(__file__).resolve().parent
BRIDGE_BIN = REPO_ROOT / "target" / "debug" / "veyara-bridge"
STORE_BIN = REPO_ROOT / "target" / "debug" / "veyara-store-api"
STORE_HOST = os.environ.get("VEYARA_STORE_HOST", "127.0.0.1")
STORE_PORT = int(os.environ.get("VEYARA_STORE_PORT", "7790"))
STORE_BASE_URL = f"http://{STORE_HOST}:{STORE_PORT}"

_store_proc: Optional[subprocess.Popen[bytes]] = None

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


def _port_open(host: str, port: int) -> bool:
    try:
        with socket.create_connection((host, port), timeout=0.4):
            return True
    except OSError:
        return False


def ensure_store_api() -> bool:
    global _store_proc
    if _port_open(STORE_HOST, STORE_PORT):
        return True
    if not STORE_BIN.is_file() and shutil.which("cargo") is not None:
        subprocess.run(
            ["cargo", "build", "--bin", "veyara-bridge", "--bin", "veyara-store-api"],
            cwd=str(REPO_ROOT),
            check=False,
        )
    if not STORE_BIN.is_file():
        return False

    env = os.environ.copy()
    env["VEYARA_STORE_BIND"] = f"{STORE_HOST}:{STORE_PORT}"
    _store_proc = subprocess.Popen(
        [str(STORE_BIN)],
        cwd=str(REPO_ROOT),
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    atexit.register(_stop_store_api)
    for _ in range(25):
        if _port_open(STORE_HOST, STORE_PORT):
            return True
        time.sleep(0.1)
    return False


def _stop_store_api() -> None:
    global _store_proc
    if _store_proc is not None and _store_proc.poll() is None:
        _store_proc.terminate()
        try:
            _store_proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            _store_proc.kill()
    _store_proc = None


def proxy_store_api(method: str, path_and_query: str, body: Optional[bytes] = None) -> tuple[int, bytes]:
    if not ensure_store_api():
        err = json.dumps({"error": "veyara-store-api is not available"}).encode("utf-8")
        return 503, err
    url = f"{STORE_BASE_URL}{path_and_query}"
    headers = {"Accept": "application/json"}
    if body is not None:
        headers["Content-Type"] = "application/json"
    req = Request(url, data=body, headers=headers, method=method)
    try:
        with urlopen(req, timeout=15) as resp:
            return resp.status, resp.read()
    except HTTPError as exc:
        return exc.code, exc.read()
    except URLError as exc:
        return 502, json.dumps({"error": f"Store API proxy error: {exc.reason}"}).encode("utf-8")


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
            "store_api_built": STORE_BIN.is_file(),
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
        ("veyara-bridge (Compiled Binary)", str(BRIDGE_BIN), "macos" if platform.system() == "Darwin" else "linux"),
        ("veyara-store-api (Compiled Binary)", str(STORE_BIN), "macos" if platform.system() == "Darwin" else "linux"),
        ("os-release (Config File)", str(REPO_ROOT / "os/base-image/usr/lib/os-release"), "config"),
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
        return

    def _send_raw_json(self, body: bytes, status: int = 200) -> None:
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        self.wfile.write(body)

    def _send_json(self, payload: Any, status: int = 200) -> None:
        self._send_raw_json(json.dumps(payload).encode("utf-8"), status)

    def _send_file(self, path: Path, content_type: Optional[str] = None) -> None:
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

        if route.startswith("/api/v1/"):
            status, body = proxy_store_api("GET", self.path)
            self._send_raw_json(body, status)
        elif route in ("/", "/index.html"):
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
        elif route == "/api/files":
            rel = qs.get("dir", [""])[0]
            data = list_repo_dir(rel)
            self._send_json(data, status=200 if "error" not in data else 400)
        else:
            self.send_error(404, "Not Found")

    def do_POST(self) -> None:
        parsed = urlparse(self.path)
        if not parsed.path.startswith("/api/v1/"):
            self.send_error(404, "Not Found")
            return
        length = min(int(self.headers.get("Content-Length", "0") or "0"), 64 * 1024)
        body = self.rfile.read(length) if length > 0 else b"{}"
        status, resp_body = proxy_store_api("POST", self.path, body)
        self._send_raw_json(resp_body, status)


def main() -> int:
    port = int(os.environ.get("VEYARA_PREVIEW_PORT", "7788"))
    host = "127.0.0.1"
    ok = ensure_store_api()
    server = ThreadingHTTPServer((host, port), VeyaraPreviewHandler)
    print(f"VEYARA OS UI Preview running at http://{host}:{port}")
    print(f"Connected to Rust veyara-store-api ({STORE_BASE_URL}): ready={ok}")
    print("Press Ctrl+C to stop.")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.")
    finally:
        server.server_close()
        _stop_store_api()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
