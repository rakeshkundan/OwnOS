//! `veyara-store-api` HTTP server binary.

use std::env;
use std::net::TcpListener;
use std::process::ExitCode;
use veyara_bridge_installer::BridgePaths;
use veyara_store_api::serve_on;

fn main() -> ExitCode {
    let bind = env::var("VEYARA_STORE_BIND").unwrap_or_else(|_| "127.0.0.1:7790".to_string());
    let paths = BridgePaths::resolve();

    let listener = match TcpListener::bind(&bind) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("ERROR: Failed to bind VEYARA Store API on {}: {}", bind, err);
            return ExitCode::from(1);
        }
    };

    println!("VEYARA Store API v{} listening on http://{}", env!("CARGO_PKG_VERSION"), bind);
    println!("State dir: {}", paths.state_dir.display());
    println!("Press Ctrl+C to stop.");

    if let Err(err) = serve_on(listener, &paths) {
        eprintln!("ERROR: Server error: {}", err);
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
