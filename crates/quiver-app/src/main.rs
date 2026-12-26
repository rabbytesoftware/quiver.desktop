#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use quiver_app::instance::{self, Claim, Instance, Start};
use quiver_app::services::{AppServices, Error};
use quiver_app::{app, demo, display, logging, window};
use quiver_state::first_launch::DataFolder;

const DEMO: &str = "--demo";

fn main() -> ExitCode {
    display::use_x11();
    window::prepare();
    let code = start();
    log::logger().flush();
    code
}

fn start() -> ExitCode {
    if std::env::args().any(|arg| arg == DEMO) {
        return show_demo();
    }
    let Claim { data_folder, start } = instance::claim();
    match start {
        Start::First(claimed) => run(claimed, data_folder),
        Start::Second => ExitCode::SUCCESS,
        Start::Stuck => {
            instance::say_stuck();
            ExitCode::FAILURE
        }
    }
}

fn run(
    claimed: io::Result<Instance>,
    data_folder: DataFolder,
) -> ExitCode {
    logging::start();
    let instance = claimed
        .inspect_err(|error| log::warn!("another Quiver wouldn't be noticed: {error}"))
        .ok();
    let services = match AppServices::start(data_folder) {
        Ok(services) => Arc::new(services),
        Err(error) => return could_not_start(&error),
    };
    let calls = instance
        .as_ref()
        .map(|instance| instance.calls(services.handle()));
    app::run(services, false, None, calls);
    ExitCode::SUCCESS
}

fn show_demo() -> ExitCode {
    logging::start();
    match demo_services() {
        Ok(services) => {
            app::run(services, true, Some(demo::seed), None);
            ExitCode::SUCCESS
        }
        Err(error) => could_not_start(&error),
    }
}

fn demo_services() -> Result<Arc<AppServices>, Error> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| Error::Runtime(error.to_string()))?;
    demo::services(Box::leak(Box::new(runtime)), &demo_folder())
}

fn demo_folder() -> PathBuf {
    std::env::temp_dir().join(format!("quiver-demo-{}", std::process::id()))
}

fn could_not_start(error: &Error) -> ExitCode {
    log::error!("quiver could not start: {error}");
    eprintln!("quiver could not start: {error}");
    ExitCode::FAILURE
}
