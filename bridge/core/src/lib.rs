//! Core data structures, traits, and error types for VEYARA Bridge.
//!
//! Intentionally zero-dependency so the compatibility engine core stays fast,
//! auditable, and easy to compile across Linux and macOS development hosts.

pub mod json;

use std::fmt;
use std::path::PathBuf;

/// Application ecosystems targeted by VEYARA OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecosystem {
    Linux,
    Windows,
    Android,
    MacOs,
    Unknown,
}

impl Ecosystem {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Android => "android",
            Self::MacOs => "macos",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for Ecosystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Recognized application package or binary formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppFormat {
    Elf,
    AppImage,
    Flatpak,
    FlatpakRef,
    Rpm,
    Deb,
    WindowsExe,
    WindowsDll,
    WindowsMsi,
    AndroidApk,
    MacOsAppBundle,
    MacOsMachO,
    Unknown,
}

impl AppFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Elf => "elf",
            Self::AppImage => "appimage",
            Self::Flatpak => "flatpak",
            Self::FlatpakRef => "flatpakref",
            Self::Rpm => "rpm",
            Self::Deb => "deb",
            Self::WindowsExe => "windows-exe",
            Self::WindowsDll => "windows-dll",
            Self::WindowsMsi => "windows-msi",
            Self::AndroidApk => "android-apk",
            Self::MacOsAppBundle => "macos-app-bundle",
            Self::MacOsMachO => "macos-mach-o",
            Self::Unknown => "unknown",
        }
    }

    pub fn ecosystem(self) -> Ecosystem {
        match self {
            Self::Elf | Self::AppImage | Self::Flatpak | Self::FlatpakRef | Self::Rpm | Self::Deb => {
                Ecosystem::Linux
            }
            Self::WindowsExe | Self::WindowsDll | Self::WindowsMsi => Ecosystem::Windows,
            Self::AndroidApk => Ecosystem::Android,
            Self::MacOsAppBundle | Self::MacOsMachO => Ecosystem::MacOs,
            Self::Unknown => Ecosystem::Unknown,
        }
    }
}

impl fmt::Display for AppFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Detected CPU architectures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Architecture {
    X86_64,
    X86,
    Arm64,
    Arm32,
    RiscV64,
    UniversalMacOs,
    NoArch,
    Unknown,
}

impl Architecture {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::X86 => "i386",
            Self::Arm64 => "arm64",
            Self::Arm32 => "arm32",
            Self::RiscV64 => "riscv64",
            Self::UniversalMacOs => "universal (x86_64+arm64)",
            Self::NoArch => "noarch",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Honest compatibility assessment returned by VEYARA Bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityStatus {
    Supported,
    RequiresRuntimeInstall,
    Experimental,
    Unsupported,
}

impl CompatibilityStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Supported => "supported",
            Self::RequiresRuntimeInstall => "requires-runtime-install",
            Self::Experimental => "experimental",
            Self::Unsupported => "unsupported",
        }
    }
}

impl fmt::Display for CompatibilityStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Extracted metadata from a file or application bundle.
#[derive(Debug, Clone, Default)]
pub struct AppMetadata {
    pub display_name: Option<String>,
    pub bundle_id: Option<String>,
    pub executable: Option<String>,
    pub min_os_version: Option<String>,
    pub repo_url: Option<String>,
}

/// Full non-executing inspection report produced by `veyara-bridge-detector`.
#[derive(Debug, Clone)]
pub struct InspectionReport {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub format: AppFormat,
    pub ecosystem: Ecosystem,
    pub architectures: Vec<Architecture>,
    pub metadata: AppMetadata,
    pub notes: Vec<String>,
}

/// Runtime adapter availability discovered on the current host.
#[derive(Debug, Clone)]
pub struct RuntimeInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub ecosystem: Ecosystem,
    pub supported_formats: &'static [AppFormat],
    pub available: bool,
    pub detected_binary: Option<PathBuf>,
    pub experimental: bool,
    pub details: String,
}

/// Planned execution/installation strategy (never mutates the host directly during `plan`).
#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub report: InspectionReport,
    pub selected_runtime: Option<String>,
    pub status: CompatibilityStatus,
    pub steps: Vec<String>,
    pub warnings: Vec<String>,
}

/// Structured Bridge error type.
#[derive(Debug)]
pub enum BridgeError {
    Io { path: PathBuf, source: std::io::Error },
    NotFound(PathBuf),
    InvalidFormat(String),
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "I/O error for '{}': {}", path.display(), source),
            Self::NotFound(path) => write!(f, "Path not found: '{}'", path.display()),
            Self::InvalidFormat(msg) => write!(f, "Invalid format: {}", msg),
        }
    }
}

impl std::error::Error for BridgeError {}

/// Plugin interface implemented by every platform runtime adapter.
pub trait RuntimeAdapter {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn ecosystem(&self) -> Ecosystem;
    fn supported_formats(&self) -> &'static [AppFormat];
    fn is_experimental(&self) -> bool {
        false
    }
    fn probe(&self) -> RuntimeInfo;
    fn build_plan(&self, report: &InspectionReport, runtime: &RuntimeInfo) -> InstallPlan;
}
