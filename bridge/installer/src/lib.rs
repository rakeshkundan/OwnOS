//! Unprivileged application registry, installation manager, and XDG desktop
//! launcher exporter for VEYARA Bridge (Phase 3 foundation).
//!
//! Safety guarantees:
//! - Never executes untrusted installers with root privileges.
//! - Stores managed AppImages and registry state inside user-owned XDG paths
//!   (`~/.local/share/veyara-bridge/`), or `VEYARA_BRIDGE_STATE_DIR` for tests.
//! - Returns explicit errors when a required runtime (`flatpak`, Linux host)
//!   is unavailable instead of faking installation success.

use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use veyara_bridge_android::{install_apk, launch_apk, uninstall_apk};
use veyara_bridge_core::json::escape_str;
use veyara_bridge_core::{AppFormat, Architecture, BridgeError, Ecosystem};
use veyara_bridge_detector::inspect_path;
use veyara_bridge_windows::{probe_windows_runtime, remove_prefix, run_windows_target, WinePrefixConfig};

/// One installed application entry recorded in the VEYARA Bridge registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledApp {
    pub id: String,
    pub display_name: String,
    pub format: String,
    pub ecosystem: String,
    pub runtime: String,
    pub installed_path: String,
    pub desktop_entry: Option<String>,
    pub sha256: Option<String>,
    pub installed_at_unix: u64,
}

impl InstalledApp {
    pub fn to_json(&self) -> String {
        let de = match &self.desktop_entry {
            Some(s) => escape_str(s),
            None => "null".to_string(),
        };
        let hash = match &self.sha256 {
            Some(s) => escape_str(s),
            None => "null".to_string(),
        };
        format!(
            "{{\"id\":{},\"display_name\":{},\"format\":{},\"ecosystem\":{},\"runtime\":{},\"installed_path\":{},\"desktop_entry\":{},\"sha256\":{},\"installed_at_unix\":{}}}",
            escape_str(&self.id),
            escape_str(&self.display_name),
            escape_str(&self.format),
            escape_str(&self.ecosystem),
            escape_str(&self.runtime),
            escape_str(&self.installed_path),
            de,
            hash,
            self.installed_at_unix
        )
    }

    fn to_tsv_line(&self) -> String {
        let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            clean(&self.id),
            clean(&self.display_name),
            clean(&self.format),
            clean(&self.ecosystem),
            clean(&self.runtime),
            clean(&self.installed_path),
            clean(self.desktop_entry.as_deref().unwrap_or("")),
            clean(self.sha256.as_deref().unwrap_or("")),
            self.installed_at_unix
        )
    }

    fn from_tsv_line(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() != 9 {
            return None;
        }
        Some(Self {
            id: parts[0].to_string(),
            display_name: parts[1].to_string(),
            format: parts[2].to_string(),
            ecosystem: parts[3].to_string(),
            runtime: parts[4].to_string(),
            installed_path: parts[5].to_string(),
            desktop_entry: if parts[6].is_empty() { None } else { Some(parts[6].to_string()) },
            sha256: if parts[7].is_empty() { None } else { Some(parts[7].to_string()) },
            installed_at_unix: parts[8].parse().unwrap_or(0),
        })
    }
}

/// Resolves user-owned storage directories for VEYARA Bridge state and launchers.
pub struct BridgePaths {
    pub state_dir: PathBuf,
    pub apps_dir: PathBuf,
    pub applications_dir: PathBuf,
    pub registry_file: PathBuf,
}

impl BridgePaths {
    pub fn resolve() -> Self {
        let state_dir = if let Some(custom) = env::var_os("VEYARA_BRIDGE_STATE_DIR") {
            PathBuf::from(custom)
        } else if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
            PathBuf::from(xdg).join("veyara-bridge")
        } else if let Some(home) = env::var_os("HOME") {
            PathBuf::from(home).join(".local/share/veyara-bridge")
        } else {
            env::temp_dir().join("veyara-bridge")
        };

        let applications_dir = if env::var_os("VEYARA_BRIDGE_STATE_DIR").is_some() {
            state_dir.join("applications")
        } else if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
            PathBuf::from(xdg).join("applications")
        } else if let Some(home) = env::var_os("HOME") {
            PathBuf::from(home).join(".local/share/applications")
        } else {
            state_dir.join("applications")
        };

        Self {
            apps_dir: state_dir.join("apps"),
            registry_file: state_dir.join("registry.tsv"),
            state_dir,
            applications_dir,
        }
    }

    pub fn from_root(root: PathBuf) -> Self {
        Self {
            apps_dir: root.join("apps"),
            applications_dir: root.join("applications"),
            registry_file: root.join("registry.tsv"),
            state_dir: root,
        }
    }
}

pub fn load_registry(paths: &BridgePaths) -> Result<Vec<InstalledApp>, BridgeError> {
    if !paths.registry_file.is_file() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&paths.registry_file).map_err(|source| BridgeError::Io {
        path: paths.registry_file.clone(),
        source,
    })?;
    let mut apps = Vec::new();
    for raw in content.lines() {
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(app) = InstalledApp::from_tsv_line(line) {
            apps.push(app);
        }
    }
    Ok(apps)
}

pub fn save_registry(paths: &BridgePaths, apps: &[InstalledApp]) -> Result<(), BridgeError> {
    fs::create_dir_all(&paths.state_dir).map_err(|source| BridgeError::Io {
        path: paths.state_dir.clone(),
        source,
    })?;
    let mut out = String::from("# VEYARA Bridge app registry (v1 TSV)\n");
    for app in apps {
        out.push_str(&app.to_tsv_line());
        out.push('\n');
    }
    fs::write(&paths.registry_file, out).map_err(|source| BridgeError::Io {
        path: paths.registry_file.clone(),
        source,
    })
}

fn sanitize_id(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
            out.push(ch.to_ascii_lowercase());
        } else if ch.is_whitespace() {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches(|c| c == '-' || c == '.');
    if trimmed.is_empty() {
        "veyara-app".to_string()
    } else {
        trimmed.to_string()
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn compute_sha256(path: &Path) -> Option<String> {
    let candidates: [(&str, &[&str]); 2] = [
        ("sha256sum", &[]),
        ("shasum", &["-a", "256"]),
    ];
    for (bin, args) in candidates {
        if let Ok(output) = Command::new(bin).args(args).arg(path).output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                if let Some(hash) = text.split_whitespace().next() {
                    if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                        return Some(hash.to_ascii_lowercase());
                    }
                }
            }
        }
    }
    None
}

fn write_desktop_entry(
    paths: &BridgePaths,
    id: &str,
    display_name: &str,
    exec_path: &Path,
) -> Result<PathBuf, BridgeError> {
    fs::create_dir_all(&paths.applications_dir).map_err(|source| BridgeError::Io {
        path: paths.applications_dir.clone(),
        source,
    })?;
    let entry_path = paths.applications_dir.join(format!("veyara-{}.desktop", id));
    let safe_exec = exec_path.display().to_string().replace('"', "\\\"");
    let contents = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec=\"{}\"\nIcon=veyara-logo-icon\nTerminal=false\nCategories=Utility;\nX-Veyara-Managed=true\nX-Veyara-App-Id={}\n",
        display_name.replace(['\n', '\r'], " "),
        safe_exec,
        id
    );
    fs::write(&entry_path, contents).map_err(|source| BridgeError::Io {
        path: entry_path.clone(),
        source,
    })?;
    Ok(entry_path)
}

fn find_flatpak() -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join("flatpak");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Install an inspected application into user space via VEYARA Bridge.
pub fn install_app(target: &Path, paths: &BridgePaths) -> Result<InstalledApp, BridgeError> {
    let report = inspect_path(target)?;
    let stem = target
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("veyara-app");
    let display_name = report
        .metadata
        .display_name
        .clone()
        .unwrap_or_else(|| stem.to_string());
    let id = sanitize_id(report.metadata.bundle_id.as_deref().unwrap_or(stem));

    let app = match report.format {
        AppFormat::AppImage => {
            let app_dir = paths.apps_dir.join(&id);
            fs::create_dir_all(&app_dir).map_err(|source| BridgeError::Io {
                path: app_dir.clone(),
                source,
            })?;
            let file_name = target
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("app.AppImage");
            let dest = app_dir.join(file_name);
            fs::copy(target, &dest).map_err(|source| BridgeError::Io {
                path: dest.clone(),
                source,
            })?;
            #[cfg(unix)]
            {
                let mut perms = fs::metadata(&dest)
                    .map_err(|source| BridgeError::Io {
                        path: dest.clone(),
                        source,
                    })?
                    .permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&dest, perms).map_err(|source| BridgeError::Io {
                    path: dest.clone(),
                    source,
                })?;
            }
            let sha256 = compute_sha256(&dest);
            let desktop_entry = write_desktop_entry(paths, &id, &display_name, &dest)?;
            InstalledApp {
                id,
                display_name,
                format: AppFormat::AppImage.as_str().to_string(),
                ecosystem: Ecosystem::Linux.as_str().to_string(),
                runtime: "linux-appimage".to_string(),
                installed_path: dest.display().to_string(),
                desktop_entry: Some(desktop_entry.display().to_string()),
                sha256,
                installed_at_unix: now_unix(),
            }
        }
        AppFormat::Flatpak | AppFormat::FlatpakRef => {
            let flatpak = find_flatpak().ok_or_else(|| {
                BridgeError::InvalidFormat(
                    "Flatpak is not installed on this host. Run on VEYARA OS or a Linux VM with Flatpak."
                        .into(),
                )
            })?;
            let status = Command::new(flatpak)
                .args(["install", "--user", "-y", "--noninteractive"])
                .arg(target)
                .status()
                .map_err(|source| BridgeError::Io {
                    path: target.to_path_buf(),
                    source,
                })?;
            if !status.success() {
                return Err(BridgeError::InvalidFormat(format!(
                    "flatpak install exited with status {}",
                    status
                )));
            }
            let ref_id = report
                .metadata
                .bundle_id
                .clone()
                .unwrap_or_else(|| id.clone());
            InstalledApp {
                id,
                display_name,
                format: report.format.as_str().to_string(),
                ecosystem: Ecosystem::Linux.as_str().to_string(),
                runtime: "linux-flatpak".to_string(),
                installed_path: ref_id,
                desktop_entry: None,
                sha256: compute_sha256(target),
                installed_at_unix: now_unix(),
            }
        }
        AppFormat::WindowsExe | AppFormat::WindowsMsi => {
            let detected_arch = report
                .architectures
                .first()
                .copied()
                .unwrap_or(Architecture::X86_64);
            let win_status = probe_windows_runtime();
            let prefixes_root = paths.state_dir.join("wine-prefixes");
            let prefix_cfg = WinePrefixConfig::new(&id, &prefixes_root, detected_arch, win_status.vulkan_available);
            let is_msi = report.format == AppFormat::WindowsMsi;
            run_windows_target(target, &prefix_cfg, is_msi)?;
            let desktop_entry = write_desktop_entry(paths, &id, &display_name, target)?;
            InstalledApp {
                id,
                display_name,
                format: report.format.as_str().to_string(),
                ecosystem: Ecosystem::Windows.as_str().to_string(),
                runtime: "windows-wine".to_string(),
                installed_path: prefix_cfg.prefix_dir.display().to_string(),
                desktop_entry: Some(desktop_entry.display().to_string()),
                sha256: compute_sha256(target),
                installed_at_unix: now_unix(),
            }
        }
        AppFormat::AndroidApk => {
            install_apk(target)?;
            InstalledApp {
                id: id.clone(),
                display_name,
                format: AppFormat::AndroidApk.as_str().to_string(),
                ecosystem: Ecosystem::Android.as_str().to_string(),
                runtime: "android-waydroid".to_string(),
                installed_path: id,
                desktop_entry: None,
                sha256: compute_sha256(target),
                installed_at_unix: now_unix(),
            }
        }
        AppFormat::MacOsAppBundle | AppFormat::MacOsMachO => {
            return Err(BridgeError::InvalidFormat(
                "macOS bundle installation on Linux is unsupported (VEYARA MacBridge is inspection-only)."
                    .into(),
            ));
        }
        other => {
            return Err(BridgeError::InvalidFormat(format!(
                "Direct unprivileged install is not implemented for format '{}'.",
                other
            )));
        }
    };

    let mut apps = load_registry(paths)?;
    apps.retain(|a| a.id != app.id);
    apps.push(app.clone());
    save_registry(paths, &apps)?;
    Ok(app)
}

/// Remove a managed application from the registry and clean up its staged files.
pub fn uninstall_app(id: &str, paths: &BridgePaths) -> Result<InstalledApp, BridgeError> {
    let mut apps = load_registry(paths)?;
    let pos = apps
        .iter()
        .position(|a| a.id == id)
        .ok_or_else(|| BridgeError::InvalidFormat(format!("App '{}' is not installed in VEYARA Bridge registry.", id)))?;
    let removed = apps.remove(pos);

    if removed.runtime == "linux-appimage" {
        let app_dir = paths.apps_dir.join(&removed.id);
        if app_dir.is_dir() {
            let _ = fs::remove_dir_all(&app_dir);
        }
        if let Some(ref entry) = removed.desktop_entry {
            let entry_path = Path::new(entry);
            if entry_path.is_file() {
                let _ = fs::remove_file(entry_path);
            }
        }
    } else if removed.runtime == "linux-flatpak" {
        if let Some(flatpak) = find_flatpak() {
            let _ = Command::new(flatpak)
                .args(["uninstall", "--user", "-y", &removed.installed_path])
                .status();
        }
    } else if removed.runtime == "windows-wine" {
        let prefixes_root = paths.state_dir.join("wine-prefixes");
        let _ = remove_prefix(&prefixes_root, &removed.id);
        if let Some(ref entry) = removed.desktop_entry {
            let entry_path = Path::new(entry);
            if entry_path.is_file() {
                let _ = fs::remove_file(entry_path);
            }
        }
    } else if removed.runtime == "android-waydroid" {
        let _ = uninstall_apk(&removed.installed_path);
    }

    save_registry(paths, &apps)?;
    Ok(removed)
}

/// Launch a managed application registered in VEYARA Bridge without shell interpolation.
pub fn launch_app(id: &str, paths: &BridgePaths) -> Result<(), BridgeError> {
    let apps = load_registry(paths)?;
    let app = apps
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(|| BridgeError::InvalidFormat(format!("App '{}' is not installed in VEYARA Bridge registry.", id)))?;

    match app.runtime.as_str() {
        "linux-appimage" => {
            if !cfg!(target_os = "linux") {
                return Err(BridgeError::InvalidFormat(
                    "Linux AppImage binaries can only execute on Linux (e.g., VEYARA OS or Fedora VM)."
                        .into(),
                ));
            }
            let status = Command::new(&app.installed_path)
                .status()
                .map_err(|source| BridgeError::Io {
                    path: PathBuf::from(&app.installed_path),
                    source,
                })?;
            if !status.success() {
                return Err(BridgeError::InvalidFormat(format!(
                    "AppImage exited with status {}",
                    status
                )));
            }
            Ok(())
        }
        "linux-flatpak" => {
            let flatpak = find_flatpak().ok_or_else(|| {
                BridgeError::InvalidFormat("Flatpak is not installed on this host.".into())
            })?;
            let status = Command::new(flatpak)
                .args(["run", &app.installed_path])
                .status()
                .map_err(|source| BridgeError::Io {
                    path: PathBuf::from(&app.installed_path),
                    source,
                })?;
            if !status.success() {
                return Err(BridgeError::InvalidFormat(format!(
                    "flatpak run exited with status {}",
                    status
                )));
            }
            Ok(())
        }
        "android-waydroid" => launch_apk(&app.installed_path),
        other => Err(BridgeError::InvalidFormat(format!(
            "Launch not supported for runtime '{}'.",
            other
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("veyara-installer-test-{}-{}", tag, now_unix()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn installs_lists_and_uninstalls_appimage_with_desktop_entry() {
        let root = temp_root("appimage");
        let paths = BridgePaths::from_root(root.join("state"));

        // Construct a minimal valid x86_64 AppImage ELF header
        let mut elf = vec![0u8; 64];
        elf[0..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2;
        elf[5] = 1;
        elf[8..11].copy_from_slice(b"AI\x02");
        elf[18..20].copy_from_slice(&0x3Eu16.to_le_bytes());

        let src = root.join("SampleTool.AppImage");
        let mut f = fs::File::create(&src).expect("create appimage");
        f.write_all(&elf).expect("write appimage");

        let installed = install_app(&src, &paths).expect("install appimage");
        assert_eq!(installed.id, "sampletool");
        assert_eq!(installed.runtime, "linux-appimage");
        assert!(Path::new(&installed.installed_path).is_file());
        let entry = PathBuf::from(installed.desktop_entry.as_ref().expect("desktop entry"));
        assert!(entry.is_file());
        let entry_text = fs::read_to_string(&entry).expect("read desktop entry");
        assert!(entry_text.contains("X-Veyara-Managed=true"));
        assert!(installed.sha256.is_some());

        let listed = load_registry(&paths).expect("load registry");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "sampletool");

        let removed = uninstall_app("sampletool", &paths).expect("uninstall");
        assert_eq!(removed.id, "sampletool");
        assert!(!Path::new(&installed.installed_path).exists());
        assert!(!entry.exists());
        assert!(load_registry(&paths).expect("load empty").is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_windows_exe_honestly_when_wine_missing() {
        let root = temp_root("pe");
        let paths = BridgePaths::from_root(root.join("state"));

        let mut pe = vec![0u8; 128];
        pe[0..2].copy_from_slice(b"MZ");
        pe[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        pe[0x40..0x44].copy_from_slice(b"PE\0\0");
        pe[0x44..0x46].copy_from_slice(&0x8664u16.to_le_bytes());

        let src = root.join("setup.exe");
        fs::write(&src, pe).expect("write exe");

        if probe_windows_runtime().is_runnable() {
            return;
        }
        let err = install_app(&src, &paths).expect_err("exe should return explicit missing-Wine error");
        assert!(err.to_string().contains("Wine"));
        let _ = fs::remove_dir_all(&root);
    }
}
