//! Evidence-backed compatibility database for VEYARA OS.
//!
//! Policy:
//! - Every `verified-working` or `inspected` claim must reflect an actual test run.
//! - Unverified applications stay explicitly labeled `untested` or `unsupported`.

use veyara_bridge_core::json::escape_str;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestStatus {
    VerifiedWorking,
    InspectedOnly,
    Experimental,
    Untested,
    Unsupported,
}

impl TestStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VerifiedWorking => "verified-working",
            Self::InspectedOnly => "inspected-only",
            Self::Experimental => "experimental",
            Self::Untested => "untested",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompatibilityRecord {
    pub app_id: &'static str,
    pub display_name: &'static str,
    pub ecosystem: &'static str,
    pub format: &'static str,
    pub architecture: &'static str,
    pub runtime: &'static str,
    pub status: TestStatus,
    pub tested_on: Option<&'static str>,
    pub notes: &'static str,
}

impl CompatibilityRecord {
    pub fn to_json(&self) -> String {
        let tested = match self.tested_on {
            Some(s) => escape_str(s),
            None => "null".to_string(),
        };
        format!(
            "{{\"app_id\":{},\"display_name\":{},\"ecosystem\":{},\"format\":{},\"architecture\":{},\"runtime\":{},\"status\":{},\"tested_on\":{},\"notes\":{}}}",
            escape_str(self.app_id),
            escape_str(self.display_name),
            escape_str(self.ecosystem),
            escape_str(self.format),
            escape_str(self.architecture),
            escape_str(self.runtime),
            escape_str(self.status.as_str()),
            tested,
            escape_str(self.notes),
        )
    }
}

/// Seed database containing only honest, evidence-aligned compatibility records.
pub fn default_records() -> Vec<CompatibilityRecord> {
    vec![
        CompatibilityRecord {
            app_id: "io.veyara.bridge",
            display_name: "VEYARA Bridge CLI",
            ecosystem: "linux",
            format: "elf",
            architecture: "arm64/x86_64",
            runtime: "linux-flatpak",
            status: TestStatus::VerifiedWorking,
            tested_on: Some("Fedora 45 (aarch64) & macOS (aarch64), 2026-12-28"),
            notes: "Compiled, unit-tested, and inspected live on both Fedora 45 Linux and macOS.",
        },
        CompatibilityRecord {
            app_id: "org.veyara.sample.appimage",
            display_name: "AppImage Lifecycle (Synthetic ELF Test)",
            ecosystem: "linux",
            format: "appimage",
            architecture: "x86_64",
            runtime: "linux-appimage",
            status: TestStatus::VerifiedWorking,
            tested_on: Some("Unit test harness (install -> registry -> .desktop -> uninstall)"),
            notes: "Staging, SHA-256 hashing, XDG .desktop export, and uninstall verified.",
        },
        CompatibilityRecord {
            app_id: "org.mozilla.firefox",
            display_name: "Firefox",
            ecosystem: "linux",
            format: "flatpak",
            architecture: "x86_64/arm64",
            runtime: "linux-flatpak",
            status: TestStatus::Untested,
            tested_on: None,
            notes: "Distributed via Flathub; end-to-end VEYARA Store install pending Phase 3 VM test.",
        },
        CompatibilityRecord {
            app_id: "com.visualstudio.code",
            display_name: "Visual Studio Code",
            ecosystem: "linux",
            format: "flatpak",
            architecture: "x86_64/arm64",
            runtime: "linux-flatpak",
            status: TestStatus::Untested,
            tested_on: None,
            notes: "Flatpak package available upstream; not yet benchmarked inside VEYARA OS ISO.",
        },
        CompatibilityRecord {
            app_id: "io.veyara.windows.pe-generic",
            display_name: "Windows PE Executable / MSI",
            ecosystem: "windows",
            format: "windows-exe",
            architecture: "x86_64/i386",
            runtime: "windows-wine",
            status: TestStatus::Experimental,
            tested_on: Some("Header inspection & Wine prefix config unit tests"),
            notes: "Real Wine/Proton execution requires Linux host with Wine; kernel anti-cheat unsupported.",
        },
        CompatibilityRecord {
            app_id: "io.veyara.android.apk-generic",
            display_name: "Android APK Package",
            ecosystem: "android",
            format: "android-apk",
            architecture: "unknown",
            runtime: "android-waydroid",
            status: TestStatus::Experimental,
            tested_on: Some("ZIP/AndroidManifest.xml inspection & Waydroid adapter unit tests"),
            notes: "Requires Linux kernel with binder + Wayland + Waydroid; GMS is never bundled.",
        },
        CompatibilityRecord {
            app_id: "com.apple.calculator",
            display_name: "Calculator.app (macOS Bundle)",
            ecosystem: "macos",
            format: "macos-app-bundle",
            architecture: "arm64",
            runtime: "macos-macbridge",
            status: TestStatus::InspectedOnly,
            tested_on: Some("macOS 27.4 (arm64), read-only Info.plist + Mach-O check"),
            notes: "Inspection only. macOS apps cannot run under Wine and require Apple licensing compliance.",
        },
    ]
}

pub fn find_by_app_id(records: &[CompatibilityRecord], app_id: &str) -> Option<CompatibilityRecord> {
    records.iter().find(|r| r.app_id == app_id).cloned()
}

pub fn filter_records(
    records: &[CompatibilityRecord],
    query: Option<&str>,
    ecosystem: Option<&str>,
) -> Vec<CompatibilityRecord> {
    let q = query.map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
    let eco = ecosystem.map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();

    records
        .iter()
        .filter(|r| {
            let eco_ok = eco.is_empty() || eco == "all" || r.ecosystem == eco;
            let q_ok = q.is_empty()
                || r.app_id.to_ascii_lowercase().contains(&q)
                || r.display_name.to_ascii_lowercase().contains(&q)
                || r.notes.to_ascii_lowercase().contains(&q);
            eco_ok && q_ok
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_db_has_no_fake_windows_verified_claims() {
        let records = default_records();
        assert!(!records.is_empty());
        for rec in &records {
            if rec.ecosystem == "windows" || rec.ecosystem == "android" {
                assert_ne!(rec.status, TestStatus::VerifiedWorking);
            }
            assert!(rec.to_json().contains("\"app_id\":"));
        }
    }

    #[test]
    fn filters_by_ecosystem_and_query() {
        let records = default_records();
        let linux_hits = filter_records(&records, Some("firefox"), Some("linux"));
        assert_eq!(linux_hits.len(), 1);
        assert_eq!(linux_hits[0].app_id, "org.mozilla.firefox");
        assert!(find_by_app_id(&records, "com.apple.calculator").is_some());
        assert!(find_by_app_id(&records, "nonexistent.app").is_none());
    }
}
