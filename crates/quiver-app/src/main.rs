#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use quiver_app::services::AppServices;
use quiver_app::{app, demo};

fn demo_folder() -> PathBuf {
    std::env::temp_dir().join(format!("quiver-demo-{}", std::process::id()))
}

fn main() -> ExitCode {
    quiver_app::display::use_x11();
    quiver_app::window::prepare();
    let demo_mode = std::env::args().any(|arg| arg == "--demo");
    let started = if demo_mode {
        match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => demo::services(Box::leak(Box::new(runtime)), &demo_folder()),
            Err(err) => Err(quiver_app::services::Error::Runtime(err.to_string())),
        }
    } else {
        AppServices::start().map(Arc::new)
    };
    match started {
        Ok(services) => {
            app::run(
                services,
                demo_mode,
                demo_mode.then_some(demo::seed as fn(&_)),
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("quiver could not start: {err}");
            ExitCode::FAILURE
        }
    }
}
