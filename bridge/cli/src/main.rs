//! `veyara-bridge` command-line interface for local development and testing.

use std::env;
use std::path::Path;
use std::process::ExitCode;
use veyara_bridge_android::{probe_android_runtime, start_session, stop_session};
use veyara_bridge_core::json::{escape_str, plan_to_json, report_to_json, runtime_to_json};
use veyara_bridge_detector::inspect_path;
use veyara_bridge_installer::{install_app, launch_app, load_registry, uninstall_app, BridgePaths};
use veyara_bridge_runtime_manager::RuntimeRegistry;
use veyara_bridge_windows::probe_windows_runtime;

fn print_usage() {
    eprintln!(
        "VEYARA Bridge CLI v{}\n\
         Usage:\n\
         \tveyara-bridge status [--json]\n\
         \tveyara-bridge runtimes [--json]\n\
         \tveyara-bridge inspect <path> [--json]\n\
         \tveyara-bridge plan <path> [--json]\n\
         \tveyara-bridge install <path> [--json]\n\
         \tveyara-bridge uninstall <id> [--json]\n\
         \tveyara-bridge list [--json]\n\
         \tveyara-bridge launch <id>\n\
         \tveyara-bridge windows status [--json]\n\
         \tveyara-bridge android <status|start|stop> [--json]\n\
         \tveyara-bridge doctor",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return ExitCode::from(2);
    }

    let as_json = args.iter().any(|a| a == "--json");
    let positional: Vec<&str> = args
        .iter()
        .filter(|a| *a != "--json")
        .map(String::as_str)
        .collect();

    let registry = RuntimeRegistry::default_veyara();

    match positional.as_slice() {
        ["status"] | ["runtimes"] => {
            let runtimes = registry.probe_all();
            if as_json {
                let items: Vec<String> = runtimes.iter().map(runtime_to_json).collect();
                println!(
                    "{{\"host_os\":{},\"host_arch\":{},\"bridge_version\":{},\"runtimes\":[{}]}}",
                    escape_str(env::consts::OS),
                    escape_str(env::consts::ARCH),
                    escape_str(env!("CARGO_PKG_VERSION")),
                    items.join(", ")
                );
            } else {
                println!("=== VEYARA Bridge v{} ===", env!("CARGO_PKG_VERSION"));
                println!("Host: {} ({})", env::consts::OS, env::consts::ARCH);
                println!("Registered runtime adapters:");
                for rt in runtimes {
                    let badge = if rt.available { "[AVAILABLE]" } else { "[MISSING]  " };
                    let exp = if rt.experimental { " (experimental)" } else { "" };
                    println!("  {} {:<18} {}{}", badge, rt.id, rt.name, exp);
                    println!("             {}", rt.details);
                }
            }
            ExitCode::SUCCESS
        }
        ["inspect", target] => match inspect_path(Path::new(target)) {
            Ok(report) => {
                if as_json {
                    println!("{}", report_to_json(&report));
                } else {
                    let archs: Vec<String> = report.architectures.iter().map(|a| a.to_string()).collect();
                    println!("=== VEYARA Bridge Inspection ===");
                    println!("Path:         {}", report.path.display());
                    println!("Size:         {} bytes", report.size_bytes);
                    println!("Format:       {}", report.format);
                    println!("Ecosystem:    {}", report.ecosystem);
                    println!("Architecture: {}", archs.join(", "));
                    if let Some(ref name) = report.metadata.display_name {
                        println!("Name:         {}", name);
                    }
                    if let Some(ref id) = report.metadata.bundle_id {
                        println!("Bundle ID:    {}", id);
                    }
                    if let Some(ref exe) = report.metadata.executable {
                        println!("Executable:   {}", exe);
                    }
                    if let Some(ref ver) = report.metadata.min_os_version {
                        println!("Min OS Ver:   {}", ver);
                    }
                    if let Some(ref url) = report.metadata.repo_url {
                        println!("Repo URL:     {}", url);
                    }
                    for note in &report.notes {
                        println!("Note:         {}", note);
                    }
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {}", err);
                ExitCode::from(1)
            }
        },
        ["plan", target] => match inspect_path(Path::new(target)) {
            Ok(report) => {
                let plan = registry.plan_for(&report);
                if as_json {
                    println!("{}", plan_to_json(&plan));
                } else {
                    println!("=== VEYARA Bridge Install Plan ===");
                    println!("Target:   {}", plan.report.path.display());
                    println!("Format:   {} ({})", plan.report.format, plan.report.ecosystem);
                    println!("Status:   {}", plan.status);
                    println!(
                        "Runtime:  {}",
                        plan.selected_runtime.as_deref().unwrap_or("none")
                    );
                    println!("Steps:");
                    for (i, step) in plan.steps.iter().enumerate() {
                        println!("  {}. {}", i + 1, step);
                    }
                    if !plan.warnings.is_empty() {
                        println!("Warnings:");
                        for w in &plan.warnings {
                            println!("  ! {}", w);
                        }
                    }
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {}", err);
                ExitCode::from(1)
            }
        },
        ["install", target] => {
            let paths = BridgePaths::resolve();
            match install_app(Path::new(target), &paths) {
                Ok(app) => {
                    if as_json {
                        println!("{}", app.to_json());
                    } else {
                        println!("=== VEYARA Bridge Installed ===");
                        println!("ID:       {}", app.id);
                        println!("Name:     {}", app.display_name);
                        println!("Runtime:  {} ({})", app.runtime, app.ecosystem);
                        println!("Location: {}", app.installed_path);
                        if let Some(ref de) = app.desktop_entry {
                            println!("Launcher: {}", de);
                        }
                        if let Some(ref h) = app.sha256 {
                            println!("SHA-256:  {}", h);
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    if as_json {
                        println!("{{\"error\":{}}}", escape_str(&err.to_string()));
                    } else {
                        eprintln!("ERROR: {}", err);
                    }
                    ExitCode::from(1)
                }
            }
        }
        ["uninstall", id] => {
            let paths = BridgePaths::resolve();
            match uninstall_app(id, &paths) {
                Ok(app) => {
                    if as_json {
                        println!("{}", app.to_json());
                    } else {
                        println!("Uninstalled '{}' ({})", app.display_name, app.id);
                    }
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    if as_json {
                        println!("{{\"error\":{}}}", escape_str(&err.to_string()));
                    } else {
                        eprintln!("ERROR: {}", err);
                    }
                    ExitCode::from(1)
                }
            }
        }
        ["list"] => {
            let paths = BridgePaths::resolve();
            match load_registry(&paths) {
                Ok(apps) => {
                    if as_json {
                        let items: Vec<String> = apps.iter().map(|a| a.to_json()).collect();
                        println!("{{\"apps\":[{}]}}", items.join(", "));
                    } else if apps.is_empty() {
                        println!("No applications installed via VEYARA Bridge yet.");
                    } else {
                        println!("=== VEYARA Bridge Installed Apps ({}) ===", apps.len());
                        for app in apps {
                            println!("  - {:<24} {:<16} {}", app.id, app.runtime, app.display_name);
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("ERROR: {}", err);
                    ExitCode::from(1)
                }
            }
        }
        ["launch", id] => {
            let paths = BridgePaths::resolve();
            match launch_app(id, &paths) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("ERROR: {}", err);
                    ExitCode::from(1)
                }
            }
        }
        ["windows", "status"] => {
            let st = probe_windows_runtime();
            if as_json {
                println!("{}", st.to_json());
            } else {
                println!("=== VEYARA Windows Runtime (Wine / Proton) ===");
                println!("Runnable:   {}", st.is_runnable());
                println!("Vulkan:     {}", st.vulkan_available);
                println!("DXVK Hint:  {}", st.dxvk_hint);
                for note in &st.notes {
                    println!("Note:       {}", note);
                }
            }
            ExitCode::SUCCESS
        }
        ["android", "status"] => {
            let st = probe_android_runtime();
            if as_json {
                println!("{}", st.to_json());
            } else {
                println!("=== VEYARA Android Runtime (Waydroid) ===");
                println!("Linux Host: {}", st.is_linux);
                println!("Wayland:    {}", st.wayland_active);
                println!("Binder:     {}", st.binder_present);
                println!("Runnable:   {}", st.is_runnable());
                println!("GMS:        not bundled");
                for note in &st.notes {
                    println!("Note:       {}", note);
                }
            }
            ExitCode::SUCCESS
        }
        ["android", "start"] => match start_session() {
            Ok(()) => {
                println!("Waydroid session started.");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {}", err);
                ExitCode::from(1)
            }
        },
        ["android", "stop"] => match stop_session() {
            Ok(()) => {
                println!("Waydroid session stopped.");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("ERROR: {}", err);
                ExitCode::from(1)
            }
        },
        ["doctor"] => {
            println!("=== VEYARA Bridge Local Dev Doctor ===");
            println!("Host OS:   {}", env::consts::OS);
            println!("Host Arch: {}", env::consts::ARCH);
            if env::consts::OS == "macos" {
                println!("Mode:      Cross-platform local development (inspector + unit tests native)");
                println!("Note:      Linux ISO/bootc builds and Waydroid/Flatpak execution require a Linux VM or CI.");
            } else {
                println!("Mode:      Native Linux host");
            }
            let runtimes = registry.probe_all();
            let avail = runtimes.iter().filter(|r| r.available).count();
            println!("Runtimes available on this host: {}/{}", avail, runtimes.len());
            for rt in runtimes {
                println!(
                    "  - {}: {}",
                    rt.id,
                    if rt.available { "available" } else { "not installed" }
                );
            }
            ExitCode::SUCCESS
        }
        _ => {
            print_usage();
            ExitCode::from(2)
        }
    }
}
