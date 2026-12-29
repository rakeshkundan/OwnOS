//! Android compatibility runtime adapter (Waydroid) for VEYARA Bridge.
//!
//! Responsibilities (Phase 5):
//! - Honest host probing for `waydroid`, Linux kernel, and Wayland session.
//! - Container session lifecycle controls (`start`, `stop`, `status`).
//! - Unprivileged APK installation, removal, and launching via `waydroid app`.
//! - Never bundles proprietary Google Mobile Services (GMS) without authorization.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use veyara_bridge_core::json::escape_str;
use veyara_bridge_core::BridgeError;

/// Host capability report for the Waydroid Android runtime.
#[derive(Debug, Clone)]
pub struct AndroidRuntimeStatus {
    pub is_linux: bool,
    pub wayland_active: bool,
    pub waydroid_bin: Option<PathBuf>,
    pub binder_present: bool,
    pub notes: Vec<String>,
}

impl AndroidRuntimeStatus {
    pub fn is_runnable(&self) -> bool {
        self.is_linux && self.waydroid_bin.is_some()
    }

    pub fn to_json(&self) -> String {
        let bin = match &self.waydroid_bin {
            Some(p) => escape_str(&p.display().to_string()),
            None => "null".to_string(),
        };
        let notes: Vec<String> = self.notes.iter().map(|n| escape_str(n)).collect();
        format!(
            "{{\"is_linux\":{},\"wayland_active\":{},\"runnable\":{},\"waydroid_bin\":{},\"binder_present\":{},\"gms_bundled\":false,\"notes\":[{}]}}",
            self.is_linux,
            self.wayland_active,
            self.is_runnable(),
            bin,
            self.binder_present,
            notes.join(", ")
        )
    }
}

fn find_waydroid() -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join("waydroid");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Probe real Waydroid, Wayland, and binder kernel readiness on this host.
pub fn probe_android_runtime() -> AndroidRuntimeStatus {
    let is_linux = cfg!(target_os = "linux");
    let wayland_active = env::var_os("WAYLAND_DISPLAY").is_some();
    let waydroid_bin = find_waydroid();
    let binder_present = Path::new("/dev/binder").exists()
        || Path::new("/dev/binderfs/binder").exists();

    let mut notes = vec![
        "VEYARA OS does not bundle proprietary Google Mobile Services (GMS) without authorization.".into(),
    ];
    if !is_linux {
        notes.push("Waydroid requires a Linux kernel with binder/ashmem support.".into());
    } else if waydroid_bin.is_none() {
        notes.push("Waydroid is not installed on this Linux host.".into());
    } else {
        if !wayland_active {
            notes.push("No active WAYLAND_DISPLAY session detected; graphical Android apps require Wayland.".into());
        }
        if !binder_present {
            notes.push("Android binder device not detected (/dev/binder or /dev/binderfs/binder).".into());
        }
    }

    AndroidRuntimeStatus {
        is_linux,
        wayland_active,
        waydroid_bin,
        binder_present,
        notes,
    }
}

fn require_waydroid() -> Result<PathBuf, BridgeError> {
    let status = probe_android_runtime();
    if !status.is_linux {
        return Err(BridgeError::InvalidFormat(
            "Waydroid is Linux-only. Run on VEYARA OS or a Linux VM with Wayland.".into(),
        ));
    }
    status.waydroid_bin.ok_or_else(|| {
        BridgeError::InvalidFormat(
            "Waydroid is not installed on this host. Install Waydroid to manage Android APKs.".into(),
        )
    })
}

/// Start the user's isolated Waydroid session.
pub fn start_session() -> Result<(), BridgeError> {
    let bin = require_waydroid()?;
    let exit = Command::new(bin)
        .args(["session", "start"])
        .status()
        .map_err(|source| BridgeError::Io {
            path: PathBuf::from("waydroid"),
            source,
        })?;
    if !exit.success() {
        return Err(BridgeError::InvalidFormat(format!(
            "waydroid session start exited with status {}",
            exit
        )));
    }
    Ok(())
}

/// Stop the user's isolated Waydroid session.
pub fn stop_session() -> Result<(), BridgeError> {
    let bin = require_waydroid()?;
    let exit = Command::new(bin)
        .args(["session", "stop"])
        .status()
        .map_err(|source| BridgeError::Io {
            path: PathBuf::from("waydroid"),
            source,
        })?;
    if !exit.success() {
        return Err(BridgeError::InvalidFormat(format!(
            "waydroid session stop exited with status {}",
            exit
        )));
    }
    Ok(())
}

/// Install an APK into the Waydroid container without unrestricted root privileges.
pub fn install_apk(apk_path: &Path) -> Result<(), BridgeError> {
    let bin = require_waydroid()?;
    let exit = Command::new(bin)
        .args(["app", "install"])
        .arg(apk_path)
        .status()
        .map_err(|source| BridgeError::Io {
            path: apk_path.to_path_buf(),
            source,
        })?;
    if !exit.success() {
        return Err(BridgeError::InvalidFormat(format!(
            "waydroid app install exited with status {}",
            exit
        )));
    }
    Ok(())
}

/// Uninstall an Android app package from the Waydroid container.
pub fn uninstall_apk(package_id: &str) -> Result<(), BridgeError> {
    let bin = require_waydroid()?;
    let exit = Command::new(bin)
        .args(["app", "remove", package_id])
        .status()
        .map_err(|source| BridgeError::Io {
            path: PathBuf::from(package_id),
            source,
        })?;
    if !exit.success() {
        return Err(BridgeError::InvalidFormat(format!(
            "waydroid app remove exited with status {}",
            exit
        )));
    }
    Ok(())
}

/// Launch an installed Android app inside Waydroid.
pub fn launch_apk(package_id: &str) -> Result<(), BridgeError> {
    let bin = require_waydroid()?;
    let exit = Command::new(bin)
        .args(["app", "launch", package_id])
        .status()
        .map_err(|source| BridgeError::Io {
            path: PathBuf::from(package_id),
            source,
        })?;
    if !exit.success() {
        return Err(BridgeError::InvalidFormat(format!(
            "waydroid app launch exited with status {}",
            exit
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_json_explicitly_states_gms_not_bundled() {
        let st = probe_android_runtime();
        let json = st.to_json();
        assert!(json.contains("\"gms_bundled\":false"));
        assert!(json.contains("\"runnable\":"));
    }

    #[test]
    fn non_linux_or_missing_waydroid_returns_honest_error() {
        if cfg!(target_os = "linux") && find_waydroid().is_some() {
            return;
        }
        let err = install_apk(Path::new("/tmp/sample.apk")).expect_err("should fail honestly");
        assert!(err.to_string().contains("Waydroid"));
    }
}
