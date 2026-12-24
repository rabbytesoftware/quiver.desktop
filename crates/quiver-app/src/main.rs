#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use quiver_app::services::{AppServices, Error};
use quiver_app::{app, demo, display, logging, window};

const DEMO: &str = "--demo";

fn demo_folder() -> PathBuf {
    std::env::temp_dir().join(format!("quiver-demo-{}", std::process::id()))
}

fn main() -> ExitCode {
    display::use_x11();
    window::prepare();
    logging::start();
    let code = run(std::env::args().any(|arg| arg == DEMO));
    log::logger().flush();
    code
}

fn run(demo_mode: bool) -> ExitCode {
    match services(demo_mode) {
        Ok(services) => {
            app::run(
                services,
                demo_mode,
                demo_mode.then_some(demo::seed as fn(&_)),
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            log::error!("quiver could not start: {err}");
            eprintln!("quiver could not start: {err}");
            ExitCode::FAILURE
        }
    }
}

fn services(demo_mode: bool) -> Result<Arc<AppServices>, Error> {
    if !demo_mode {
        return AppServices::start().map(Arc::new);
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|err| Error::Runtime(err.to_string()))?;
    demo::services(Box::leak(Box::new(runtime)), &demo_folder())
}
