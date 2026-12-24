#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use quiver_app::model::AppModel;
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
    let is_demo = std::env::args().any(|arg| arg == DEMO);
    let code = match is_demo {
        true => run(demo_services(), Some(demo::seed)),
        false => run(AppServices::start().map(Arc::new), None),
    };
    log::logger().flush();
    code
}

fn run(
    services: Result<Arc<AppServices>, Error>,
    seed: Option<fn(&AppModel)>,
) -> ExitCode {
    match services {
        Ok(services) => {
            app::run(services, seed.is_some(), seed);
            ExitCode::SUCCESS
        }
        Err(err) => {
            log::error!("quiver could not start: {err}");
            eprintln!("quiver could not start: {err}");
            ExitCode::FAILURE
        }
    }
}

fn demo_services() -> Result<Arc<AppServices>, Error> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|err| Error::Runtime(err.to_string()))?;
    demo::services(Box::leak(Box::new(runtime)), &demo_folder())
}
