//! VEYARA Store backend API (`/api/v1/*`).
//!
//! Design guarantees:
//! - Clean separation: the Store NEVER implements platform compatibility logic;
//!   it delegates inspection, planning, runtime probing, and install/uninstall
//!   directly to the `VEYARA Bridge` crates.
//! - Binds strictly to loopback (`127.0.0.1`) by default and runs unprivileged.
//! - Zero external crates for fast, auditable offline builds.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use veyara_bridge_android::probe_android_runtime;
use veyara_bridge_core::json::{escape_str, plan_to_json, report_to_json, runtime_to_json};
use veyara_bridge_detector::inspect_path;
use veyara_bridge_installer::{install_app, load_registry, uninstall_app, BridgePaths};
use veyara_bridge_runtime_manager::RuntimeRegistry;
use veyara_bridge_windows::probe_windows_runtime;
use veyara_compatibility_db::{default_records, filter_records, find_by_app_id};

const MAX_REQUEST_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub category: &'static str,
    pub publisher: &'static str,
    pub ecosystem: &'static str,
    pub format: &'static str,
    pub version: &'static str,
    pub security_status: &'static str,
    pub permissions: &'static [&'static str],
}

impl CatalogEntry {
    pub fn to_json(&self) -> String {
        let perms: Vec<String> = self.permissions.iter().map(|p| escape_str(p)).collect();
        format!(
            "{{\"id\":{},\"name\":{},\"summary\":{},\"category\":{},\"publisher\":{},\"ecosystem\":{},\"format\":{},\"version\":{},\"security_status\":{},\"permissions\":[{}]}}",
            escape_str(self.id),
            escape_str(self.name),
            escape_str(self.summary),
            escape_str(self.category),
            escape_str(self.publisher),
            escape_str(self.ecosystem),
            escape_str(self.format),
            escape_str(self.version),
            escape_str(self.security_status),
            perms.join(", "),
        )
    }
}

pub fn default_catalog() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            id: "org.mozilla.firefox",
            name: "Firefox",
            summary: "Privacy-focused web browser delivered via sandboxed Flatpak.",
            category: "Internet",
            publisher: "Mozilla",
            ecosystem: "linux",
            format: "flatpak",
            version: "upstream-latest",
            security_status: "flathub-signed",
            permissions: &["network", "wayland", "audio", "gpu"],
        },
        CatalogEntry {
            id: "com.visualstudio.code",
            name: "Visual Studio Code",
            summary: "Extensible developer editor for Linux desktops.",
            category: "Development",
            publisher: "Microsoft",
            ecosystem: "linux",
            format: "flatpak",
            version: "upstream-latest",
            security_status: "flathub-verified",
            permissions: &["network", "filesystem:home", "wayland"],
        },
        CatalogEntry {
            id: "io.veyara.bridge",
            name: "VEYARA Bridge",
            summary: "Universal compatibility inspector, planner, and app lifecycle engine.",
            category: "System",
            publisher: "VEYARA OS",
            ecosystem: "linux",
            format: "elf",
            version: env!("CARGO_PKG_VERSION"),
            security_status: "builtin-verified",
            permissions: &["user-xdg-data"],
        },
        CatalogEntry {
            id: "io.veyara.windows.pe-generic",
            name: "Windows App Installer (.exe / .msi)",
            summary: "Run compatible Windows software inside isolated per-app Wine/Proton prefixes.",
            category: "Compatibility",
            publisher: "VEYARA Bridge",
            ecosystem: "windows",
            format: "windows-exe",
            version: "phase-4-adapter",
            security_status: "prefix-isolated",
            permissions: &["wine-prefix", "vulkan-optional"],
        },
        CatalogEntry {
            id: "io.veyara.android.apk-generic",
            name: "Android App Package (.apk)",
            summary: "Manage Android APKs inside an isolated Waydroid container (no GMS bundled).",
            category: "Compatibility",
            publisher: "VEYARA Bridge",
            ecosystem: "android",
            format: "android-apk",
            version: "phase-5-adapter",
            security_status: "container-isolated",
            permissions: &["waydroid-container", "wayland"],
        },
        CatalogEntry {
            id: "com.apple.calculator",
            name: "Calculator.app (macOS Inspector Sample)",
            summary: "Read-only bundle inspection via experimental VEYARA MacBridge.",
            category: "Compatibility",
            publisher: "Apple Inc. (Local Sample)",
            ecosystem: "macos",
            format: "macos-app-bundle",
            version: "local-only",
            security_status: "inspection-only",
            permissions: &["read-only"],
        },
    ]
}

fn parse_query(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        }
    }
    map
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(val) = u8::from_str_radix(hex, 16) {
                out.push(val);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Minimal safe string field extractor for flat JSON request payloads like `{"path":"/foo"}`.
pub fn extract_json_string_field(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let key_pos = body.find(&needle)?;
    let after_key = body[key_pos + needle.len()..].trim_start();
    let after_colon = after_key.strip_prefix(':')?.trim_start();
    let mut chars = after_colon.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for ch in chars {
        if escaped {
            match ch {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

pub fn handle_request(method: &str, raw_target: &str, body: &str, paths: &BridgePaths) -> (u16, &'static str, String) {
    let (route, query_str) = raw_target
        .split_once('?')
        .unwrap_or((raw_target, ""));
    let query = parse_query(query_str);
    let catalog = default_catalog();
    let compat_db = default_records();
    let registry = RuntimeRegistry::default_veyara();

    match (method, route) {
        ("GET", "/api/v1/health") => {
            let runtimes = registry.probe_all();
            let avail = runtimes.iter().filter(|r| r.available).count();
            (
                200,
                "OK",
                format!(
                    "{{\"status\":\"ok\",\"service\":\"veyara-store-api\",\"version\":{},\"host_os\":{},\"host_arch\":{},\"runtimes_available\":{},\"runtimes_total\":{}}}",
                    escape_str(env!("CARGO_PKG_VERSION")),
                    escape_str(std::env::consts::OS),
                    escape_str(std::env::consts::ARCH),
                    avail,
                    runtimes.len()
                ),
            )
        }
        ("GET", "/api/v1/apps") => {
            let q = query.get("q").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let eco = query.get("ecosystem").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let cat = query.get("category").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let items: Vec<String> = catalog
                .iter()
                .filter(|app| {
                    let eco_ok = eco.is_empty() || eco == "all" || app.ecosystem == eco;
                    let cat_ok = cat.is_empty() || cat == "all" || app.category.to_ascii_lowercase() == cat;
                    let q_ok = q.is_empty()
                        || app.name.to_ascii_lowercase().contains(&q)
                        || app.id.to_ascii_lowercase().contains(&q)
                        || app.summary.to_ascii_lowercase().contains(&q);
                    eco_ok && cat_ok && q_ok
                })
                .map(|app| {
                    let compat_json = find_by_app_id(&compat_db, app.id)
                        .map(|r| r.to_json())
                        .unwrap_or_else(|| "null".to_string());
                    format!("{{\"app\":{},\"compatibility\":{}}}", app.to_json(), compat_json)
                })
                .collect();
            (200, "OK", format!("{{\"apps\":[{}]}}", items.join(", ")))
        }
        ("GET", r) if r.starts_with("/api/v1/apps/") => {
            let id = &r["/api/v1/apps/".len()..];
            match catalog.iter().find(|a| a.id == id) {
                Some(app) => {
                    let compat_json = find_by_app_id(&compat_db, app.id)
                        .map(|r| r.to_json())
                        .unwrap_or_else(|| "null".to_string());
                    (
                        200,
                        "OK",
                        format!("{{\"app\":{},\"compatibility\":{}}}", app.to_json(), compat_json),
                    )
                }
                None => (
                    404,
                    "Not Found",
                    format!("{{\"error\":{}}}", escape_str(&format!("App '{}' not found", id))),
                ),
            }
        }
        ("GET", "/api/v1/compatibility") => {
            let q = query.get("q").map(String::as_str);
            let eco = query.get("ecosystem").map(String::as_str);
            let records: Vec<String> = filter_records(&compat_db, q, eco)
                .into_iter()
                .map(|r| r.to_json())
                .collect();
            (200, "OK", format!("{{\"records\":[{}]}}", records.join(", ")))
        }
        ("GET", "/api/v1/runtimes") => {
            let items: Vec<String> = registry.probe_all().iter().map(runtime_to_json).collect();
            let win = probe_windows_runtime().to_json();
            let android = probe_android_runtime().to_json();
            (
                200,
                "OK",
                format!(
                    "{{\"runtimes\":[{}],\"windows\":{},\"android\":{}}}",
                    items.join(", "),
                    win,
                    android
                ),
            )
        }
        ("GET", "/api/v1/installed") => match load_registry(paths) {
            Ok(apps) => {
                let items: Vec<String> = apps.iter().map(|a| a.to_json()).collect();
                (200, "OK", format!("{{\"apps\":[{}]}}", items.join(", ")))
            }
            Err(err) => (
                500,
                "Internal Server Error",
                format!("{{\"error\":{}}}", escape_str(&err.to_string())),
            ),
        },
        ("POST", "/api/v1/bridge/inspect") => {
            let Some(target) = extract_json_string_field(body, "path") else {
                return (400, "Bad Request", "{\"error\":\"Missing JSON string field 'path'\"}".into());
            };
            match inspect_path(Path::new(&target)) {
                Ok(report) => (200, "OK", report_to_json(&report)),
                Err(err) => (400, "Bad Request", format!("{{\"error\":{}}}", escape_str(&err.to_string()))),
            }
        }
        ("POST", "/api/v1/bridge/plan") => {
            let Some(target) = extract_json_string_field(body, "path") else {
                return (400, "Bad Request", "{\"error\":\"Missing JSON string field 'path'\"}".into());
            };
            match inspect_path(Path::new(&target)) {
                Ok(report) => (200, "OK", plan_to_json(&registry.plan_for(&report))),
                Err(err) => (400, "Bad Request", format!("{{\"error\":{}}}", escape_str(&err.to_string()))),
            }
        }
        ("POST", "/api/v1/bridge/install") => {
            let Some(target) = extract_json_string_field(body, "path") else {
                return (400, "Bad Request", "{\"error\":\"Missing JSON string field 'path'\"}".into());
            };
            match install_app(Path::new(&target), paths) {
                Ok(app) => (200, "OK", app.to_json()),
                Err(err) => (400, "Bad Request", format!("{{\"error\":{}}}", escape_str(&err.to_string()))),
            }
        }
        ("POST", "/api/v1/bridge/uninstall") => {
            let Some(id) = extract_json_string_field(body, "id") else {
                return (400, "Bad Request", "{\"error\":\"Missing JSON string field 'id'\"}".into());
            };
            match uninstall_app(&id, paths) {
                Ok(app) => (200, "OK", app.to_json()),
                Err(err) => (400, "Bad Request", format!("{{\"error\":{}}}", escape_str(&err.to_string()))),
            }
        }
        _ => (404, "Not Found", "{\"error\":\"Route not found\"}".into()),
    }
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, String)> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;

    loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() > MAX_REQUEST_BYTES {
            return None;
        }
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let headers_str = String::from_utf8_lossy(&buf[..pos]);
                for line in headers_str.lines().skip(1) {
                    if let Some((k, v)) = line.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("content-length") {
                            content_len = v.trim().parse().unwrap_or(0);
                        }
                    }
                }
            }
        }
        if let Some(end) = header_end {
            if buf.len() >= end + content_len {
                break;
            }
        }
    }

    let end = header_end?;
    let head = String::from_utf8_lossy(&buf[..end]).to_string();
    let request_line = head.lines().next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let body_end = (end + content_len).min(buf.len());
    let body = String::from_utf8_lossy(&buf[end..body_end]).to_string();
    Some((method, target, body))
}

fn handle_connection(mut stream: TcpStream, paths: &BridgePaths) {
    if let Some((method, target, body)) = read_http_request(&mut stream) {
        let (status, reason, payload) = handle_request(&method, &target, &body, paths);
        let resp = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{}",
            status,
            reason,
            payload.len(),
            payload
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
    }
}

pub fn serve_on(listener: TcpListener, paths: &BridgePaths) -> std::io::Result<()> {
    for incoming in listener.incoming() {
        if let Ok(stream) = incoming {
            handle_connection(stream, paths);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::thread;

    fn test_paths() -> BridgePaths {
        BridgePaths::from_root(std::env::temp_dir().join("veyara-store-api-test"))
    }

    #[test]
    fn health_catalog_and_404_routes_work() {
        let paths = test_paths();
        let (code, _, body) = handle_request("GET", "/api/v1/health", "", &paths);
        assert_eq!(code, 200);
        assert!(body.contains("\"service\":\"veyara-store-api\""));

        let (code, _, body) = handle_request("GET", "/api/v1/apps?q=firefox&ecosystem=linux", "", &paths);
        assert_eq!(code, 200);
        assert!(body.contains("org.mozilla.firefox"));
        assert!(!body.contains("com.visualstudio.code"));

        let (code, _, _) = handle_request("GET", "/api/v1/apps/does.not.exist", "", &paths);
        assert_eq!(code, 404);
    }

    #[test]
    fn json_field_extractor_handles_escapes() {
        let body = r#"{"path":"/tmp/a\"b\\c.exe"}"#;
        assert_eq!(extract_json_string_field(body, "path").as_deref(), Some("/tmp/a\"b\\c.exe"));
        assert!(extract_json_string_field(body, "missing").is_none());
    }

    #[test]
    fn loopback_tcp_roundtrip_serves_health_and_compatibility() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        let paths = test_paths();
        let handle = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                handle_connection(stream, &paths);
            }
        });

        let mut client = TcpStream::connect(addr).expect("connect to test server");
        client
            .write_all(b"GET /api/v1/compatibility?ecosystem=macos HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("write request");
        let mut resp = String::new();
        client.read_to_string(&mut resp).expect("read response");
        handle.join().expect("join server thread");

        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.contains("com.apple.calculator"));
        assert!(resp.contains("inspected-only"));
    }

    #[test]
    fn bridge_plan_route_validates_missing_path() {
        let paths = BridgePaths::from_root(PathBuf::from("/tmp/veyara-store-api-test"));
        let (code, _, body) = handle_request("POST", "/api/v1/bridge/plan", "{}", &paths);
        assert_eq!(code, 400);
        assert!(body.contains("Missing JSON string field"));
    }
}
