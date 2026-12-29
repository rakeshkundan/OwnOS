"""Repository integrity, configuration syntax, and security baseline checks for VEYARA OS (Phase 1)."""

import configparser
import json
import os
import re
import subprocess
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]


class TestVeyaraPhase1Integrity(unittest.TestCase):
    def test_required_top_level_files_exist(self):
        required = [
            "README.md",
            "LICENSE",
            "CONTRIBUTING.md",
            "SECURITY.md",
            "Makefile",
            "LICENSES/LICENSE-NOTES.md",
            "os/base-image/Containerfile",
            "os/base-image/image.toml",
            "os/base-image/usr/lib/os-release",
            "os/bootloader/50-veyara.toml",
            "os/installer/config.toml",
            "os/installer/kickstart-qemu-test.ks",
            "desktop/themes/design-tokens.json",
            "infrastructure/build-system/build-container.sh",
            "infrastructure/build-system/build-iso.sh",
            "infrastructure/build-system/build-qcow2.sh",
            "infrastructure/build-system/run-qemu.sh",
            "infrastructure/build-system/check-env.sh",
            "infrastructure/release/generate-checksums.sh",
            ".github/workflows/ci-and-image.yml",
        ]
        for rel in required:
            path = REPO_ROOT / rel
            self.assertTrue(path.is_file(), f"Missing required file: {rel}")
            self.assertGreater(path.stat().st_size, 0, f"Empty file not allowed: {rel}")

    def test_no_empty_placeholder_directories(self):
        ignored = {".git", "__pycache__", "output", "build", "target"}
        for root, dirs, files in os.walk(REPO_ROOT):
            dirs[:] = [d for d in dirs if d not in ignored]
            if not dirs and not files:
                rel = Path(root).relative_to(REPO_ROOT)
                self.fail(f"Empty placeholder directory detected: {rel}")

    def test_json_files_are_valid(self):
        json_files = list(REPO_ROOT.rglob("*.json"))
        self.assertGreaterEqual(len(json_files), 4)
        for path in json_files:
            with path.open("r", encoding="utf-8") as fh:
                data = json.load(fh)
            self.assertIsInstance(data, dict, f"Expected JSON object in {path}")

    def test_svg_assets_are_well_formed_xml(self):
        svg_files = list((REPO_ROOT / "desktop" / "themes").rglob("*.svg"))
        self.assertGreaterEqual(len(svg_files), 4)
        for path in svg_files:
            tree = ET.parse(path)
            root = tree.getroot()
            self.assertTrue(root.tag.endswith("svg"), f"Invalid SVG root element in {path}")

    def test_kde_color_schemes_and_xdg_ini_parse(self):
        ini_paths = [
            REPO_ROOT / "desktop/themes/veyara-dark/color-schemes/VeyaraDark.colors",
            REPO_ROOT / "desktop/themes/veyara-light/color-schemes/VeyaraLight.colors",
            REPO_ROOT / "desktop/shell/etc/xdg/kdeglobals",
            REPO_ROOT / "desktop/shell/etc/xdg/kwinrc",
            REPO_ROOT / "desktop/shell/etc/xdg/plasmashellrc",
            REPO_ROOT / "desktop/shell/etc/xdg/dolphinrc",
            REPO_ROOT / "desktop/shell/etc/xdg/kscreenlockerrc",
            REPO_ROOT / "desktop/shell/etc/sddm.conf.d/50-veyara.conf",
            REPO_ROOT / "os/systemd/units/veyara-firstboot.service",
        ]
        for path in ini_paths:
            parser = configparser.ConfigParser(interpolation=None)
            parser.optionxform = str
            # KDE KConfig files use nested bracket headers like [Colors:Header][Inactive]
            parser.SECTCRE = re.compile(r"\[(?P<header>[^\r\n]+)\]")
            with path.open("r", encoding="utf-8") as fh:
                parser.read_file(fh)
            self.assertGreater(len(parser.sections()), 0, f"No INI sections parsed in {path}")

    def test_containerfile_copy_sources_exist(self):
        containerfile = REPO_ROOT / "os/base-image/Containerfile"
        content = containerfile.read_text(encoding="utf-8")
        self.assertIn("containers.bootc=\"1\"", content)
        self.assertIn("ostree.bootable=\"1\"", content)
        self.assertIn("bootc container lint", content)

        for line in content.splitlines():
            stripped = line.strip()
            if stripped.startswith("COPY ") and not stripped.startswith("COPY --from="):
                parts = stripped.split()
                self.assertGreaterEqual(len(parts), 3, f"Malformed COPY instruction: {stripped}")
                src = parts[1].rstrip("/")
                self.assertTrue((REPO_ROOT / src).exists(), f"COPY source missing in repo: {src}")

    def test_package_manifests_have_valid_entries(self):
        manifests = list((REPO_ROOT / "os/packages").glob("*.txt"))
        self.assertGreaterEqual(len(manifests), 3)
        pkg_re = re.compile(r"^[a-zA-Z0-9][a-zA-Z0-9._+-]*$")
        for path in manifests:
            packages = []
            for raw in path.read_text(encoding="utf-8").splitlines():
                line = raw.strip()
                if not line or line.startswith("#"):
                    continue
                self.assertRegex(line, pkg_re, f"Invalid RPM package token '{line}' in {path}")
                packages.append(line)
            self.assertGreater(len(packages), 0, f"Empty package manifest: {path}")
            self.assertEqual(len(packages), len(set(packages)), f"Duplicate entries in {path}")

    def test_os_release_contains_required_keys(self):
        content = (REPO_ROOT / "os/base-image/usr/lib/os-release").read_text(encoding="utf-8")
        # Keep ID=fedora and VERSION_ID=45 so bootc-image-builder resolves upstream repos.
        for key in ("NAME=\"VEYARA OS\"", "ID=fedora", "VERSION_ID=45", "VARIANT_ID=veyara", "PRETTY_NAME=", "LOGO=veyara-logo-icon"):
            self.assertIn(key, content)

    def test_security_baseline_no_plaintext_passwords_or_disabled_selinux(self):
        config_toml = (REPO_ROOT / "os/installer/config.toml").read_text(encoding="utf-8")
        self.assertIn("selinux --enforcing", config_toml)
        self.assertNotIn("selinux --disabled", config_toml)
        self.assertNotIn("selinux=0", config_toml)

        kargs_toml = (REPO_ROOT / "os/bootloader/50-veyara.toml").read_text(encoding="utf-8")
        self.assertIn("selinux=1", kargs_toml)
        self.assertIn("enforcing=1", kargs_toml)

        ks_test = (REPO_ROOT / "os/installer/kickstart-qemu-test.ks").read_text(encoding="utf-8")
        self.assertIn("rootpw --lock", ks_test)
        self.assertIn("__TEST_USER_HASH__", ks_test)

        policy = json.loads((REPO_ROOT / "os/base-image/etc/containers/policy.json").read_text(encoding="utf-8"))
        self.assertEqual(policy["default"][0]["type"], "reject")

    def test_toml_syntax_when_supported(self):
        toml_files = [
            REPO_ROOT / "os/base-image/image.toml",
            REPO_ROOT / "os/bootloader/50-veyara.toml",
            REPO_ROOT / "os/installer/config.toml",
        ]
        try:
            import tomllib  # Python 3.11+
        except ImportError:
            self.skipTest("tomllib requires Python 3.11+ (current Python runtime is older)")
        for path in toml_files:
            with path.open("rb") as fh:
                parsed = tomllib.load(fh)
            self.assertIsInstance(parsed, dict)

    def test_shell_scripts_pass_syntax_check(self):
        scripts = list(REPO_ROOT.rglob("*.sh"))
        self.assertGreaterEqual(len(scripts), 6)
        for script in scripts:
            result = subprocess.run(
                ["bash", "-n", str(script)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, f"bash -n failed for {script}: {result.stderr}")
            content = script.read_text(encoding="utf-8")
            self.assertIn("set -euo pipefail", content, f"Missing strict mode in {script}")

    def test_design_tokens_match_dark_and_light_schemes(self):
        tokens = json.loads((REPO_ROOT / "desktop/themes/design-tokens.json").read_text(encoding="utf-8"))
        self.assertIn("dark", tokens["themes"])
        self.assertIn("light", tokens["themes"])
        for mode in ("dark", "light"):
            for key, val in tokens["themes"][mode].items():
                self.assertRegex(val, r"^#[0-9A-Fa-f]{6}$", f"Invalid hex color {mode}.{key}={val}")

    def test_qml_components_match_tokens_and_balanced_braces(self):
        tokens = json.loads((REPO_ROOT / "desktop/themes/design-tokens.json").read_text(encoding="utf-8"))
        theme_qml = (REPO_ROOT / "desktop/qml/Theme.qml").read_text(encoding="utf-8")
        for key in ("canvas", "surface", "border", "textPrimary", "accent", "warning", "danger", "success"):
            self.assertIn(tokens["themes"]["dark"][key], theme_qml, f"Missing dark token {key} in Theme.qml")
            self.assertIn(tokens["themes"]["light"][key], theme_qml, f"Missing light token {key} in Theme.qml")

        qml_files = list((REPO_ROOT / "desktop/qml").glob("*.qml"))
        self.assertGreaterEqual(len(qml_files), 4)
        for qml in qml_files:
            text = qml.read_text(encoding="utf-8")
            self.assertEqual(text.count("{"), text.count("}"), f"Unbalanced braces in {qml}")


if __name__ == "__main__":
    unittest.main()
