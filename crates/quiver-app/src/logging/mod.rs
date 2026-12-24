use std::path::Path;
use std::sync::Arc;

use quiver_platform::AppPaths;

mod cleaning;
mod line;
mod log_file;
mod logger;
mod panics;
mod private_place;
mod threshold;
mod waiting_lines;
mod writer;

pub use threshold::Threshold;

use log_file::LogFile;
use logger::Logger;
use waiting_lines::WaitingLines;

pub fn start() {
    let Ok(paths) = AppPaths::resolve() else {
        return;
    };
    install(paths.log_dir(), Threshold::from_environment());
}

pub fn install(
    folder: &Path,
    threshold: Threshold,
) {
    let file = LogFile::in_folder(folder);
    let lines = Arc::new(WaitingLines::default());
    if writer::start(lines.clone(), file.clone()).is_err() {
        return;
    }
    let logger = Logger::new(threshold, lines);
    if log::set_boxed_logger(Box::new(logger)).is_err() {
        return;
    }
    log::set_max_level(threshold.most());
    panics::write_to(file);
}
