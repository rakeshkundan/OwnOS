//! `veyara-bridge` command-line interface for local development and testing.

use std::env;
use std::path::Path;
use std::process::ExitCode;
use veyara_bridge_core::json::{escape_str, plan_to_json, report_to_json, runtime_to_json};
use veyara_bridge_detector::inspect_path;
use veyara_bridge_runtime_manager::RuntimeRegistry;

fn print_usage() {
    eprintln!(
        "VEYARA Bridge CLI v{}\n\
         Usage:\n\
         \tveyara-bridge status [--json]\n\
         \tveyara-bridge runtimes [--json]\n\
         \tveyara-bridge inspect <path> [--json]\n\
         \tveyara-bridge plan <path> [--json]\n\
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
