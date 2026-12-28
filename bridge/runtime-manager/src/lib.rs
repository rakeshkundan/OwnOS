//! Runtime registry and platform adapters for VEYARA Bridge.
//!
//! Each adapter performs real host binary discovery (via `PATH`) and never
//! fabricates availability or promises unsupported compatibility.

use std::env;
use std::path::PathBuf;
use veyara_bridge_core::{
    AppFormat, CompatibilityStatus, Ecosystem, InspectionReport, InstallPlan, RuntimeAdapter,
    RuntimeInfo,
};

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

pub struct LinuxFlatpakAdapter;

impl RuntimeAdapter for LinuxFlatpakAdapter {
    fn id(&self) -> &'static str {
        "linux-flatpak"
    }
    fn name(&self) -> &'static str {
        "Linux Flatpak & Native Runtime"
    }
    fn ecosystem(&self) -> Ecosystem {
        Ecosystem::Linux
    }
    fn supported_formats(&self) -> &'static [AppFormat] {
        &[
            AppFormat::Flatpak,
            AppFormat::FlatpakRef,
            AppFormat::AppImage,
            AppFormat::Elf,
            AppFormat::Rpm,
            AppFormat::Deb,
        ]
    }
    fn probe(&self) -> RuntimeInfo {
        let bin = find_in_path("flatpak");
        let available = bin.is_some();
        RuntimeInfo {
            id: self.id(),
            name: self.name(),
            ecosystem: self.ecosystem(),
            supported_formats: self.supported_formats(),
            available,
            detected_binary: bin,
            experimental: false,
            details: if available {
                "Flatpak sandboxed runtime detected on host.".into()
            } else {
                "Flatpak not installed on this host (available on VEYARA OS / Fedora Atomic).".into()
            },
        }
    }
    fn build_plan(&self, report: &InspectionReport, runtime: &RuntimeInfo) -> InstallPlan {
        let mut warnings = Vec::new();
        let (status, steps) = match report.format {
            AppFormat::Flatpak | AppFormat::FlatpakRef => {
                if runtime.available {
                    (
                        CompatibilityStatus::Supported,
                        vec![
                            "Verify remote GPG signature and app permissions.".into(),
                            "Install sandboxed via `flatpak install` (user or system scope).".into(),
                            "Record installation metadata in VEYARA Bridge registry.".into(),
                        ],
                    )
                } else {
                    warnings.push("Flatpak is not installed on this host.".into());
                    (
                        CompatibilityStatus::RequiresRuntimeInstall,
                        vec!["Install or boot VEYARA OS / Linux host with Flatpak enabled.".into()],
                    )
                }
            }
            AppFormat::AppImage => {
                if cfg!(target_os = "linux") {
                    (
                        CompatibilityStatus::Supported,
                        vec![
                            "Verify SHA-256 checksum if provided by publisher.".into(),
                            "Store inside isolated user app directory with FUSE3 runtime.".into(),
                            "Generate desktop launcher entry.".into(),
                        ],
                    )
                } else {
                    warnings.push("Linux AppImage requires a Linux kernel and FUSE3.".into());
                    (
                        CompatibilityStatus::RequiresRuntimeInstall,
                        vec!["Run inside VEYARA OS or a Linux VM to execute this AppImage.".into()],
                    )
                }
            }
            AppFormat::Deb => {
                warnings.push("Direct DEB layering onto an atomic base OS is discouraged; prefer Flatpak or distrobox/toolbox.".into());
                (
                    CompatibilityStatus::Experimental,
                    vec![
                        "Search Flathub/VEYARA Store for an equivalent Flatpak package first.".into(),
                        "If unavailable, stage inside an isolated container environment.".into(),
                    ],
                )
            }
            _ => (
                if cfg!(target_os = "linux") {
                    CompatibilityStatus::Supported
                } else {
                    warnings.push(format!(
                        "Linux {:?} binary cannot execute natively on {}.",
                        report.format,
                        env::consts::OS
                    ));
                    CompatibilityStatus::RequiresRuntimeInstall
                },
                vec![
                    "Verify package integrity and architecture compatibility.".into(),
                    "Stage install without mutating immutable /usr.".into(),
                ],
            ),
        };
        InstallPlan {
            report: report.clone(),
            selected_runtime: Some(self.id().to_string()),
            status,
            steps,
            warnings,
        }
    }
}

pub struct WindowsWineAdapter;

impl RuntimeAdapter for WindowsWineAdapter {
    fn id(&self) -> &'static str {
        "windows-wine"
    }
    fn name(&self) -> &'static str {
        "Windows Runtime (Wine / Proton)"
    }
    fn ecosystem(&self) -> Ecosystem {
        Ecosystem::Windows
    }
    fn supported_formats(&self) -> &'static [AppFormat] {
        &[AppFormat::WindowsExe, AppFormat::WindowsDll, AppFormat::WindowsMsi]
    }
    fn probe(&self) -> RuntimeInfo {
        let bin = find_in_path("wine").or_else(|| find_in_path("wine64"));
        let available = bin.is_some();
        RuntimeInfo {
            id: self.id(),
            name: self.name(),
            ecosystem: self.ecosystem(),
            supported_formats: self.supported_formats(),
            available,
            detected_binary: bin,
            experimental: false,
            details: if available {
                "Wine binary detected on host (DXVK/VKD3D availability checked per-prefix on Linux).".into()
            } else {
                "Wine/Proton not installed on this host (scheduled for VEYARA OS Phase 4).".into()
            },
        }
    }
    fn build_plan(&self, report: &InspectionReport, runtime: &RuntimeInfo) -> InstallPlan {
        let mut warnings = vec![
            "Universal Windows compatibility is not guaranteed (e.g., kernel-level anti-cheat or DRM may fail).".into(),
        ];
        if !runtime.available {
            warnings.push("Wine/Proton runtime is not installed on this host.".into());
        }
        InstallPlan {
            report: report.clone(),
            selected_runtime: Some(self.id().to_string()),
            status: if runtime.available {
                CompatibilityStatus::Experimental
            } else {
                CompatibilityStatus::RequiresRuntimeInstall
            },
            steps: vec![
                "Create isolated per-application Wine prefix.".into(),
                "Check architecture (32-bit/64-bit) and configure DXVK/VKD3D-Proton when Vulkan is available.".into(),
                "Run installer unprivileged inside the isolated prefix.".into(),
                "Register desktop launcher shortcut pointing to the prefix.".into(),
            ],
            warnings,
        }
    }
}

pub struct AndroidWaydroidAdapter;

impl RuntimeAdapter for AndroidWaydroidAdapter {
    fn id(&self) -> &'static str {
        "android-waydroid"
    }
    fn name(&self) -> &'static str {
        "Android Runtime (Waydroid)"
    }
    fn ecosystem(&self) -> Ecosystem {
        Ecosystem::Android
    }
    fn supported_formats(&self) -> &'static [AppFormat] {
        &[AppFormat::AndroidApk]
    }
    fn probe(&self) -> RuntimeInfo {
        let bin = find_in_path("waydroid");
        let available = bin.is_some();
        RuntimeInfo {
            id: self.id(),
            name: self.name(),
            ecosystem: self.ecosystem(),
            supported_formats: self.supported_formats(),
            available,
            detected_binary: bin,
            experimental: false,
            details: if available {
                "Waydroid CLI detected on host.".into()
            } else {
                "Waydroid not installed on this host (Linux-only; scheduled for VEYARA OS Phase 5).".into()
            },
        }
    }
    fn build_plan(&self, report: &InspectionReport, runtime: &RuntimeInfo) -> InstallPlan {
        let mut warnings = vec![
            "Google Mobile Services (GMS) are not bundled without appropriate authorization.".into(),
        ];
        if !runtime.available {
            warnings.push("Waydroid container runtime is not installed on this host.".into());
        }
        InstallPlan {
            report: report.clone(),
            selected_runtime: Some(self.id().to_string()),
            status: if runtime.available {
                CompatibilityStatus::Supported
            } else {
                CompatibilityStatus::RequiresRuntimeInstall
            },
            steps: vec![
                "Verify APK archive integrity and inspect permissions.".into(),
                "Start isolated Waydroid container session (Linux Wayland required).".into(),
                "Install APK via `waydroid app install` and export launcher entry.".into(),
            ],
            warnings,
        }
    }
}

pub struct MacBridgeAdapter;

impl RuntimeAdapter for MacBridgeAdapter {
    fn id(&self) -> &'static str {
        "macos-macbridge"
    }
    fn name(&self) -> &'static str {
        "VEYARA MacBridge (Experimental Inspector)"
    }
    fn ecosystem(&self) -> Ecosystem {
        Ecosystem::MacOs
    }
    fn supported_formats(&self) -> &'static [AppFormat] {
        &[AppFormat::MacOsAppBundle, AppFormat::MacOsMachO]
    }
    fn is_experimental(&self) -> bool {
        true
    }
    fn probe(&self) -> RuntimeInfo {
        let is_macos = cfg!(target_os = "macos");
        let qemu = find_in_path("qemu-system-x86_64");
        RuntimeInfo {
            id: self.id(),
            name: self.name(),
            ecosystem: self.ecosystem(),
            supported_formats: self.supported_formats(),
            available: is_macos,
            detected_binary: if is_macos { None } else { qemu },
            experimental: true,
            details: if is_macos {
                "Running on macOS host: native bundle inspection active (Linux execution remains unsupported/experimental).".into()
            } else {
                "Inspection active. Direct macOS execution on Linux is unsupported; respect Apple licensing and hardware limits.".into()
            },
        }
    }
    fn build_plan(&self, report: &InspectionReport, _runtime: &RuntimeInfo) -> InstallPlan {
        InstallPlan {
            report: report.clone(),
            selected_runtime: Some(self.id().to_string()),
            status: if cfg!(target_os = "macos") {
                CompatibilityStatus::Experimental
            } else {
                CompatibilityStatus::Unsupported
            },
            steps: vec![
                "Inspect Info.plist metadata and Mach-O architecture slices (completed read-only).".into(),
                "Do NOT attempt to execute macOS binaries under Wine.".into(),
                "Surface a clear unsupported-application message or legally permitted virtualization guidance on Apple hardware.".into(),
            ],
            warnings: vec![
                "macOS applications are restricted by Apple licensing and platform frameworks.".into(),
                "VEYARA MacBridge provides inspection and honest diagnostics only in this release.".into(),
            ],
        }
    }
}

/// Central registry owning all configured runtime adapters.
pub struct RuntimeRegistry {
    adapters: Vec<Box<dyn RuntimeAdapter>>,
}

impl RuntimeRegistry {
    pub fn default_veyara() -> Self {
        Self {
            adapters: vec![
                Box::new(LinuxFlatpakAdapter),
                Box::new(WindowsWineAdapter),
                Box::new(AndroidWaydroidAdapter),
                Box::new(MacBridgeAdapter),
            ],
        }
    }

    pub fn probe_all(&self) -> Vec<RuntimeInfo> {
        self.adapters.iter().map(|a| a.probe()).collect()
    }

    pub fn plan_for(&self, report: &InspectionReport) -> InstallPlan {
        for adapter in &self.adapters {
            if adapter.supported_formats().contains(&report.format) {
                let info = adapter.probe();
                return adapter.build_plan(report, &info);
            }
        }

        InstallPlan {
            report: report.clone(),
            selected_runtime: None,
            status: CompatibilityStatus::Unsupported,
            steps: vec!["No compatible runtime adapter registered for this format.".into()],
            warnings: vec![format!("Unrecognized application format: {}", report.format)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyara_bridge_core::{AppMetadata, Architecture};

    #[test]
    fn selects_macbridge_for_macos_bundle() {
        let registry = RuntimeRegistry::default_veyara();
        let report = InspectionReport {
            path: PathBuf::from("/Applications/Example.app"),
            size_bytes: 0,
            format: AppFormat::MacOsAppBundle,
            ecosystem: Ecosystem::MacOs,
            architectures: vec![Architecture::UniversalMacOs],
            metadata: AppMetadata::default(),
            notes: vec![],
        };
        let plan = registry.plan_for(&report);
        assert_eq!(plan.selected_runtime.as_deref(), Some("macos-macbridge"));
        assert!(!plan.warnings.is_empty());
    }

    #[test]
    fn returns_unsupported_for_unknown_format() {
        let registry = RuntimeRegistry::default_veyara();
        let report = InspectionReport {
            path: PathBuf::from("mystery.bin"),
            size_bytes: 12,
            format: AppFormat::Unknown,
            ecosystem: Ecosystem::Unknown,
            architectures: vec![Architecture::Unknown],
            metadata: AppMetadata::default(),
            notes: vec![],
        };
        let plan = registry.plan_for(&report);
        assert_eq!(plan.status, CompatibilityStatus::Unsupported);
        assert!(plan.selected_runtime.is_none());
    }
}
