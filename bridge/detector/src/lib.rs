//! Non-executing format, architecture, and metadata inspector for VEYARA Bridge.
//!
//! Inspects real binary headers (ELF, AppImage, PE/EXE/DLL, MSI, RPM, DEB, APK,
//! Flatpakref, Mach-O, Universal Fat binaries, and macOS `.app` bundles) without
//! executing the target file.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use veyara_bridge_core::{
    AppFormat, AppMetadata, Architecture, BridgeError, Ecosystem, InspectionReport,
};

const MAX_HEADER_BYTES: usize = 4096;
const MAX_APK_SCAN_BYTES: usize = 256 * 1024;
const MAX_TEXT_INSPECT_BYTES: u64 = 128 * 1024;

/// Inspect a file or application bundle path without executing it.
pub fn inspect_path(path: &Path) -> Result<InspectionReport, BridgeError> {
    if !path.exists() {
        return Err(BridgeError::NotFound(path.to_path_buf()));
    }

    let meta = fs::metadata(path).map_err(|source| BridgeError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    if meta.is_dir() {
        return inspect_directory(path);
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let mut file = File::open(path).map_err(|source| BridgeError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut header = vec![0u8; MAX_HEADER_BYTES.min(meta.len() as usize)];
    file.read_exact(&mut header).map_err(|source| BridgeError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut notes = Vec::new();
    let mut metadata = AppMetadata::default();
    let mut architectures = Vec::new();

    let format = if header.starts_with(b"\x7fELF") {
        let is_appimage = header.len() >= 11
            && (&header[8..11] == b"AI\x02" || &header[8..11] == b"AI\x01");
        if let Some(arch) = parse_elf_arch(&header) {
            architectures.push(arch);
        } else {
            architectures.push(Architecture::Unknown);
        }
        if is_appimage {
            notes.push("AppImage ELF runtime signature detected (requires FUSE3/libfuse).".into());
            AppFormat::AppImage
        } else if ext == "appimage" {
            notes.push("File has .appimage extension with ELF header; verify AppImage type header.".into());
            AppFormat::AppImage
        } else {
            AppFormat::Elf
        }
    } else if header.len() >= 2 && &header[0..2] == b"MZ" {
        match parse_pe_header(&mut file, &header) {
            Ok(Some((arch, is_dll))) => {
                architectures.push(arch);
                if is_dll {
                    AppFormat::WindowsDll
                } else {
                    notes.push("Windows PE executable detected (requires Wine/Proton compatibility layer).".into());
                    AppFormat::WindowsExe
                }
            }
            Ok(None) => {
                architectures.push(Architecture::Unknown);
                notes.push("MZ header found without valid PE signature (possibly legacy DOS binary).".into());
                AppFormat::WindowsExe
            }
            Err(_) => {
                architectures.push(Architecture::Unknown);
                notes.push("Unable to seek to PE COFF header.".into());
                AppFormat::WindowsExe
            }
        }
    } else if header.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) && ext == "msi" {
        architectures.push(Architecture::Unknown);
        notes.push("OLE Compound File container with .msi extension (Windows Installer package).".into());
        AppFormat::WindowsMsi
    } else if header.starts_with(&[0xED, 0xAB, 0xEE, 0xDB]) {
        if let Some(arch) = parse_rpm_lead_arch(&header) {
            architectures.push(arch);
        } else {
            architectures.push(Architecture::Unknown);
        }
        AppFormat::Rpm
    } else if header.starts_with(b"!<arch>\n") && ext == "deb" {
        architectures.push(Architecture::Unknown);
        notes.push("Debian ar archive detected; VEYARA OS prefers sandboxed Flatpak over direct DEB layering.".into());
        AppFormat::Deb
    } else if header.starts_with(b"PK\x03\x04") && ext == "apk" {
        architectures.push(Architecture::Unknown);
        let has_manifest = zip_contains_token(&mut file, meta.len(), b"AndroidManifest.xml");
        if has_manifest {
            notes.push("AndroidManifest.xml entry verified inside APK archive.".into());
        } else {
            notes.push("ZIP archive with .apk extension; AndroidManifest.xml not found in scan window.".into());
        }
        AppFormat::AndroidApk
    } else if let Some(macho_archs) = parse_macho_or_fat(&header) {
        architectures.extend(macho_archs);
        notes.push("Mach-O binary detected (macOS/Darwin). Wine cannot execute macOS binaries.".into());
        AppFormat::MacOsMachO
    } else if ext == "flatpakref" || ext == "flatpakrepo" {
        architectures.push(Architecture::NoArch);
        if meta.len() <= MAX_TEXT_INSPECT_BYTES {
            if let Ok(text) = fs::read_to_string(path) {
                parse_flatpak_ref(&text, &mut metadata);
            }
        }
        notes.push("Flatpak reference file; preferred sandboxed Linux installation format.".into());
        AppFormat::FlatpakRef
    } else if ext == "flatpak" {
        architectures.push(Architecture::Unknown);
        AppFormat::Flatpak
    } else {
        architectures.push(Architecture::Unknown);
        notes.push("Unrecognized file magic and extension.".into());
        AppFormat::Unknown
    };

    Ok(InspectionReport {
        path: path.to_path_buf(),
        size_bytes: meta.len(),
        format,
        ecosystem: format.ecosystem(),
        architectures,
        metadata,
        notes,
    })
}

fn inspect_directory(path: &Path) -> Result<InspectionReport, BridgeError> {
    let is_app = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.eq_ignore_ascii_case("app"))
        .unwrap_or(false);

    if !is_app {
        return Err(BridgeError::InvalidFormat(format!(
            "Directory '{}' is not a recognized application bundle (.app)",
            path.display()
        )));
    }

    let mut metadata = AppMetadata::default();
    let mut architectures = Vec::new();
    let mut notes = vec![
        "macOS .app bundle inspected locally (read-only).".into(),
        "VEYARA MacBridge treats macOS execution on Linux as experimental/unsupported unless legally virtualized.".into(),
    ];

    let plist_path = path.join("Contents").join("Info.plist");
    if plist_path.is_file() {
        if let Ok(text) = fs::read_to_string(&plist_path) {
            metadata.display_name = extract_plist_string(&text, "CFBundleDisplayName")
                .or_else(|| extract_plist_string(&text, "CFBundleName"));
            metadata.bundle_id = extract_plist_string(&text, "CFBundleIdentifier");
            metadata.executable = extract_plist_string(&text, "CFBundleExecutable");
            metadata.min_os_version = extract_plist_string(&text, "LSMinimumSystemVersion");
        } else {
            notes.push("Info.plist exists but is not UTF-8 XML (likely binary plist).".into());
        }
    } else {
        notes.push("Contents/Info.plist not found inside .app bundle.".into());
    }

    let mut size_bytes = 0u64;
    if let Some(ref exe_name) = metadata.executable {
        let exe_path = path.join("Contents").join("MacOS").join(exe_name);
        if exe_path.is_file() {
            if let Ok(exe_meta) = fs::metadata(&exe_path) {
                size_bytes = exe_meta.len();
            }
            if let Ok(mut exe_file) = File::open(&exe_path) {
                let mut hdr = vec![0u8; MAX_HEADER_BYTES];
                let n = exe_file.read(&mut hdr).unwrap_or(0);
                hdr.truncate(n);
                if let Some(archs) = parse_macho_or_fat(&hdr) {
                    architectures.extend(archs);
                }
            }
        }
    }

    if architectures.is_empty() {
        architectures.push(Architecture::Unknown);
    }

    Ok(InspectionReport {
        path: path.to_path_buf(),
        size_bytes,
        format: AppFormat::MacOsAppBundle,
        ecosystem: Ecosystem::MacOs,
        architectures,
        metadata,
        notes,
    })
}

fn parse_elf_arch(header: &[u8]) -> Option<Architecture> {
    if header.len() < 20 {
        return None;
    }
    let data_enc = header[5];
    let e_machine = match data_enc {
        1 => u16::from_le_bytes([header[18], header[19]]),
        2 => u16::from_be_bytes([header[18], header[19]]),
        _ => return None,
    };
    Some(match e_machine {
        0x3E => Architecture::X86_64,
        0x03 => Architecture::X86,
        0xB7 => Architecture::Arm64,
        0x28 => Architecture::Arm32,
        0xF3 => Architecture::RiscV64,
        _ => Architecture::Unknown,
    })
}

fn parse_pe_header(file: &mut File, dos_header: &[u8]) -> Result<Option<(Architecture, bool)>, std::io::Error> {
    if dos_header.len() < 0x40 {
        return Ok(None);
    }
    let pe_offset = u32::from_le_bytes([
        dos_header[0x3C],
        dos_header[0x3D],
        dos_header[0x3E],
        dos_header[0x3F],
    ]) as u64;
    if file.seek(SeekFrom::Start(pe_offset)).is_err() {
        return Ok(None);
    }
    let mut pe_hdr = [0u8; 24];
    if file.read_exact(&mut pe_hdr).is_err() {
        return Ok(None);
    }
    if &pe_hdr[0..4] != b"PE\0\0" {
        return Ok(None);
    }
    let machine = u16::from_le_bytes([pe_hdr[4], pe_hdr[5]]);
    let characteristics = u16::from_le_bytes([pe_hdr[22], pe_hdr[23]]);
    let is_dll = (characteristics & 0x2000) != 0;
    let arch = match machine {
        0x8664 => Architecture::X86_64,
        0x014C => Architecture::X86,
        0xAA64 => Architecture::Arm64,
        _ => Architecture::Unknown,
    };
    Ok(Some((arch, is_dll)))
}

fn parse_rpm_lead_arch(header: &[u8]) -> Option<Architecture> {
    // RPM lead: archnum is big-endian u16 at bytes 6..8
    if header.len() < 8 {
        return None;
    }
    let archnum = u16::from_be_bytes([header[6], header[7]]);
    Some(match archnum {
        1 => Architecture::X86_64, // x86/x86_64 share lead archnum 1 in RPM v3 lead
        12 => Architecture::Arm32,
        19 => Architecture::Arm64,
        255 => Architecture::NoArch,
        _ => Architecture::Unknown,
    })
}

fn parse_macho_or_fat(header: &[u8]) -> Option<Vec<Architecture>> {
    if header.len() < 8 {
        return None;
    }
    let magic_be = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
    match magic_be {
        // 64-bit / 32-bit Mach-O (big or little endian)
        0xFEEDFACE | 0xFEEDFACF => {
            let cpu_type = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
            Some(vec![mach_cpu_to_arch(cpu_type)])
        }
        0xCEFAEDFE | 0xCFFAEDFE => {
            let cpu_type = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
            Some(vec![mach_cpu_to_arch(cpu_type)])
        }
        // Universal ("fat") Mach-O header (big-endian)
        0xCAFEBABE => {
            let nfat = u32::from_be_bytes([header[4], header[5], header[6], header[7]]) as usize;
            if nfat == 0 || nfat > 16 {
                return None;
            }
            let mut archs = Vec::new();
            for i in 0..nfat {
                let off = 8 + i * 20;
                if header.len() < off + 4 {
                    break;
                }
                let cpu_type = u32::from_be_bytes([
                    header[off],
                    header[off + 1],
                    header[off + 2],
                    header[off + 3],
                ]);
                let arch = mach_cpu_to_arch(cpu_type);
                if !archs.contains(&arch) {
                    archs.push(arch);
                }
            }
            if archs.contains(&Architecture::X86_64) && archs.contains(&Architecture::Arm64) {
                return Some(vec![Architecture::UniversalMacOs]);
            }
            if archs.is_empty() {
                None
            } else {
                Some(archs)
            }
        }
        _ => None,
    }
}

fn mach_cpu_to_arch(cpu_type: u32) -> Architecture {
    match cpu_type {
        0x0100_0007 => Architecture::X86_64,
        0x0000_0007 => Architecture::X86,
        0x0100_000C => Architecture::Arm64,
        0x0000_000C => Architecture::Arm32,
        _ => Architecture::Unknown,
    }
}

fn zip_contains_token(file: &mut File, file_len: u64, token: &[u8]) -> bool {
    let mut buf = Vec::new();
    let head_len = MAX_APK_SCAN_BYTES.min(file_len as usize);
    if file.seek(SeekFrom::Start(0)).is_ok() {
        buf.resize(head_len, 0);
        let n = file.read(&mut buf).unwrap_or(0);
        if contains_bytes(&buf[..n], token) {
            return true;
        }
    }
    if file_len > MAX_APK_SCAN_BYTES as u64 {
        let start = file_len.saturating_sub(MAX_APK_SCAN_BYTES as u64);
        if file.seek(SeekFrom::Start(start)).is_ok() {
            buf.resize(MAX_APK_SCAN_BYTES, 0);
            let n = file.read(&mut buf).unwrap_or(0);
            if contains_bytes(&buf[..n], token) {
                return true;
            }
        }
    }
    false
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn parse_flatpak_ref(content: &str, metadata: &mut AppMetadata) {
    for raw in content.lines() {
        let line = raw.trim();
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            match key {
                "Name" => metadata.bundle_id = Some(val.to_string()),
                "Title" => metadata.display_name = Some(val.to_string()),
                "Url" => metadata.repo_url = Some(val.to_string()),
                _ => {}
            }
        }
    }
}

fn extract_plist_string(xml: &str, key: &str) -> Option<String> {
    let key_tag = format!("<key>{}</key>", key);
    let idx = xml.find(&key_tag)?;
    let rest = &xml[idx + key_tag.len()..];
    let start_tag = "<string>";
    let end_tag = "</string>";
    let s = rest.find(start_tag)?;
    let after_open = &rest[s + start_tag.len()..];
    let e = after_open.find(end_tag)?;
    // Guard against accidentally jumping across a later key if value is not a string
    if rest[..s].contains("<key>") {
        return None;
    }
    Some(after_open[..e].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join("veyara-bridge-detector-tests");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join(name);
        let mut f = File::create(&path).expect("create temp file");
        f.write_all(bytes).expect("write temp file");
        path
    }

    #[test]
    fn detects_elf_x86_64_and_appimage() {
        let mut elf = vec![0u8; 64];
        elf[0..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2; // 64-bit
        elf[5] = 1; // little-endian
        elf[18..20].copy_from_slice(&0x3Eu16.to_le_bytes()); // x86_64
        let p = write_temp("sample-elf", &elf);
        let report = inspect_path(&p).expect("inspect elf");
        assert_eq!(report.format, AppFormat::Elf);
        assert_eq!(report.architectures, vec![Architecture::X86_64]);

        elf[8..11].copy_from_slice(b"AI\x02");
        let p2 = write_temp("sample.AppImage", &elf);
        let report2 = inspect_path(&p2).expect("inspect appimage");
        assert_eq!(report2.format, AppFormat::AppImage);
        assert_eq!(report2.ecosystem, Ecosystem::Linux);
    }

    #[test]
    fn detects_windows_pe_x86_64_exe() {
        let mut pe = vec![0u8; 128];
        pe[0..2].copy_from_slice(b"MZ");
        pe[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        pe[0x40..0x44].copy_from_slice(b"PE\0\0");
        pe[0x44..0x46].copy_from_slice(&0x8664u16.to_le_bytes()); // x86_64
        let p = write_temp("sample.exe", &pe);
        let report = inspect_path(&p).expect("inspect pe");
        assert_eq!(report.format, AppFormat::WindowsExe);
        assert_eq!(report.ecosystem, Ecosystem::Windows);
        assert_eq!(report.architectures, vec![Architecture::X86_64]);
    }

    #[test]
    fn detects_android_apk_with_manifest() {
        let mut apk = b"PK\x03\x04dummy-zip-payload-AndroidManifest.xml-end".to_vec();
        apk.resize(64, 0);
        let p = write_temp("sample.apk", &apk);
        let report = inspect_path(&p).expect("inspect apk");
        assert_eq!(report.format, AppFormat::AndroidApk);
        assert_eq!(report.ecosystem, Ecosystem::Android);
        assert!(report.notes.iter().any(|n| n.contains("verified")));
    }

    #[test]
    fn detects_flatpakref_metadata() {
        let content = b"[Flatpak Ref]\nName=org.example.App\nTitle=Example App\nUrl=https://dl.flathub.org/repo/\n";
        let p = write_temp("example.flatpakref", content);
        let report = inspect_path(&p).expect("inspect flatpakref");
        assert_eq!(report.format, AppFormat::FlatpakRef);
        assert_eq!(report.metadata.bundle_id.as_deref(), Some("org.example.App"));
        assert_eq!(report.metadata.display_name.as_deref(), Some("Example App"));
    }

    #[test]
    fn detects_universal_macho_header() {
        let mut fat = vec![0u8; 64];
        fat[0..4].copy_from_slice(&0xCAFEBABEu32.to_be_bytes());
        fat[4..8].copy_from_slice(&2u32.to_be_bytes());
        fat[8..12].copy_from_slice(&0x0100_0007u32.to_be_bytes()); // x86_64
        fat[28..32].copy_from_slice(&0x0100_000Cu32.to_be_bytes()); // arm64
        let p = write_temp("sample-universal", &fat);
        let report = inspect_path(&p).expect("inspect universal macho");
        assert_eq!(report.format, AppFormat::MacOsMachO);
        assert_eq!(report.architectures, vec![Architecture::UniversalMacOs]);
    }
}
