//! Windows compatibility runtime adapter (Wine / Proton) for VEYARA Bridge.
//!
//! Responsibilities (Phase 4):
//! - Honest host probing for `wine`, `wine64`, `winetricks`, `vulkaninfo`, and Proton.
//! - Isolated per-application `WINEPREFIX` layout and metadata (`prefix.env`).
//! - Architecture selection (`win32` vs `win64`) driven by real PE/COFF inspection.
//! - Safe, unprivileged execution with zero shell interpolation.
//! - Never promises universal Windows compatibility (e.g., kernel anti-cheat).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use veyara_bridge_core::json::escape_str;
use veyara_bridge_core::{Architecture, BridgeError};

/// Host capability report for the Windows runtime stack.
#[derive(Debug, Clone)]
pub struct WindowsRuntimeStatus {
    pub wine_bin: Option<PathBuf>,
    pub wine64_bin: Option<PathBuf>,
    pub winetricks_bin: Option<PathBuf>,
    pub vulkan_available: bool,
    pub dxvk_hint: bool,
    pub notes: Vec<String>,
}

impl WindowsRuntimeStatus {
    pub fn is_runnable(&self) -> bool {
        self.wine64_bin.is_some() || self.wine_bin.is_some()
    }

    pub fn to_json(&self) -> String {
        let opt = |p: &Option<PathBuf>| match p {
            Some(path) => escape_str(&path.display().to_string()),
            None => "null".to_string(),
        };
        let notes: Vec<String> = self.notes.iter().map(|n| escape_str(n)).collect();
        format!(
            "{{\"runnable\":{},\"wine_bin\":{},\"wine64_bin\":{},\"winetricks_bin\":{},\"vulkan_available\":{},\"dxvk_hint\":{},\"notes\":[{}]}}",
            self.is_runnable(),
            opt(&self.wine_bin),
            opt(&self.wine64_bin),
            opt(&self.winetricks_bin),
            self.vulkan_available,
            self.dxvk_hint,
            notes.join(", ")
        )
    }
}

/// Configuration for one isolated per-application Wine prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinePrefixConfig {
    pub app_id: String,
    pub prefix_dir: PathBuf,
    pub wine_arch: &'static str, // "win64" or "win32"
    pub enable_dxvk: bool,
    pub enable_vkd3d: bool,
    pub windows_version: String,
}

impl WinePrefixConfig {
    pub fn new(app_id: &str, prefixes_root: &Path, detected_arch: Architecture, vulkan_ok: bool) -> Self {
        let wine_arch = match detected_arch {
            Architecture::X86 => "win32",
            _ => "win64",
        };
        Self {
            app_id: app_id.to_string(),
            prefix_dir: prefixes_root.join(app_id),
            wine_arch,
            enable_dxvk: vulkan_ok,
            enable_vkd3d: vulkan_ok && wine_arch == "win64",
            windows_version: "win10".to_string(),
        }
    }

    pub fn metadata_file(&self) -> PathBuf {
        self.prefix_dir.join("veyara-prefix.env")
    }

    pub fn write_metadata(&self) -> Result<(), BridgeError> {
        fs::create_dir_all(&self.prefix_dir).map_err(|source| BridgeError::Io {
            path: self.prefix_dir.clone(),
            source,
        })?;
        let content = format!(
            "VEYARA_APP_ID={}\nWINEARCH={}\nWINEPREFIX={}\nVEYARA_DXVK={}\nVEYARA_VKD3D={}\nVEYARA_WINDOWS_VERSION={}\n",
            self.app_id,
            self.wine_arch,
            self.prefix_dir.display(),
            self.enable_dxvk,
            self.enable_vkd3d,
            self.windows_version
        );
        let path = self.metadata_file();
        fs::write(&path, content).map_err(|source| BridgeError::Io { path, source })
    }
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn detect_dxvk_files() -> bool {
    let common_dirs = [
        "/usr/share/dxvk",
        "/usr/lib64/wine/dxvk",
        "/usr/lib/wine/dxvk",
        "/usr/share/steam/compatibilitytools.d",
    ];
    common_dirs.iter().any(|d| Path::new(d).exists())
}

/// Probe real Windows compatibility binaries and Vulkan/DXVK readiness on this host.
pub fn probe_windows_runtime() -> WindowsRuntimeStatus {
    let wine_bin = find_in_path("wine");
    let wine64_bin = find_in_path("wine64");
    let winetricks_bin = find_in_path("winetricks");
    let vulkan_available = find_in_path("vulkaninfo").is_some();
    let dxvk_hint = detect_dxvk_files();

    let mut notes = vec![
        "Universal Windows compatibility is never guaranteed (e.g., kernel-level anti-cheat or strict DRM).".into(),
    ];
    if wine_bin.is_none() && wine64_bin.is_none() {
        notes.push("Install Wine or Proton on VEYARA OS/Linux to execute .exe/.msi binaries.".into());
    }
    if !vulkan_available {
        notes.push("vulkaninfo not detected; DXVK/VKD3D-Proton require a working Vulkan driver.".into());
    } else if !dxvk_hint {
        notes.push("DXVK system libraries not found in default paths (can still be managed per-prefix).".into());
    }

    WindowsRuntimeStatus {
        wine_bin,
        wine64_bin,
        winetricks_bin,
        vulkan_available,
        dxvk_hint,
        notes,
    }
}

/// Choose the appropriate Wine executable for a prefix without shell interpolation.
pub fn select_wine_binary(status: &WindowsRuntimeStatus, config: &WinePrefixConfig) -> Option<PathBuf> {
    if config.wine_arch == "win64" {
        status.wine64_bin.clone().or_else(|| status.wine_bin.clone())
    } else {
        status.wine_bin.clone().or_else(|| status.wine64_bin.clone())
    }
}

/// Stage an isolated prefix and run a Windows `.exe` or `.msi` installer unprivileged.
pub fn run_windows_target(
    target: &Path,
    config: &WinePrefixConfig,
    is_msi: bool,
) -> Result<(), BridgeError> {
    let status = probe_windows_runtime();
    let wine = select_wine_binary(&status, config).ok_or_else(|| {
        BridgeError::InvalidFormat(
            "Wine/Proton is not installed on this host. Install Wine on VEYARA OS/Linux to run Windows installers."
                .into(),
        )
    })?;

    config.write_metadata()?;

    let mut cmd = Command::new(wine);
    cmd.env("WINEPREFIX", &config.prefix_dir)
        .env("WINEARCH", config.wine_arch)
        .env("WINEDEBUG", "-all");

    if is_msi {
        cmd.args(["msiexec", "/i"]).arg(target);
    } else {
        cmd.arg(target);
    }

    let exit = cmd.status().map_err(|source| BridgeError::Io {
        path: target.to_path_buf(),
        source,
    })?;
    if !exit.success() {
        return Err(BridgeError::InvalidFormat(format!(
            "Wine exited with status {} while running '{}'",
            exit,
            target.display()
        )));
    }
    Ok(())
}

/// Remove an isolated per-application Wine prefix directory safely.
pub fn remove_prefix(prefixes_root: &Path, app_id: &str) -> Result<(), BridgeError> {
    let dir = prefixes_root.join(app_id);
    if !dir.exists() {
        return Ok(());
    }
    fs::remove_dir_all(&dir).map_err(|source| BridgeError::Io { path: dir, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_removes_isolated_win64_prefix_metadata() {
        let root = env::temp_dir().join("veyara-wine-prefix-test");
        let _ = fs::remove_dir_all(&root);
        let cfg = WinePrefixConfig::new("demo-app", &root, Architecture::X86_64, true);
        assert_eq!(cfg.wine_arch, "win64");
        assert!(cfg.enable_dxvk);
        assert!(cfg.enable_vkd3d);

        cfg.write_metadata().expect("write prefix metadata");
        let text = fs::read_to_string(cfg.metadata_file()).expect("read metadata");
        assert!(text.contains("WINEARCH=win64"));
        assert!(text.contains("VEYARA_APP_ID=demo-app"));
        assert!(text.contains("VEYARA_DXVK=true"));

        remove_prefix(&root, "demo-app").expect("remove prefix");
        assert!(!cfg.prefix_dir.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn selects_win32_without_vkd3d_for_x86_binaries() {
        let root = Path::new("/tmp/veyara-test-prefixes");
        let cfg = WinePrefixConfig::new("legacy-tool", root, Architecture::X86, true);
        assert_eq!(cfg.wine_arch, "win32");
        assert!(cfg.enable_dxvk);
        assert!(!cfg.enable_vkd3d);
    }

    #[test]
    fn status_json_contains_required_fields() {
        let st = probe_windows_runtime();
        let json = st.to_json();
        assert!(json.contains("\"runnable\":"));
        assert!(json.contains("\"vulkan_available\":"));
        assert!(json.contains("\"notes\":["));
    }
}
