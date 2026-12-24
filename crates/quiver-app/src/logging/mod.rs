use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;

use quiver_platform::AppPaths;

mod batch;
mod cleaning;
mod line;
mod log_file;
mod logger;
mod panics;
mod private_place;
mod threshold;
mod waiting;
mod waiting_lines;
mod writer;

pub use threshold::Threshold;

use log_file::LogFile;
use logger::Logger;
use waiting_lines::WaitingLines;

pub fn start() {
    if let Err(err) = start_in_its_folder() {
        drop(writeln!(io::stderr(), "quiver keeps no log: {err}"));
    }
}

fn start_in_its_folder() -> io::Result<()> {
    let paths = AppPaths::resolve().map_err(io::Error::other)?;
    install(paths.log_dir(), Threshold::from_environment())
}

pub fn install(
    folder: &Path,
    threshold: Threshold,
) -> io::Result<()> {
    let file = LogFile::in_folder(folder);
    let lines = Arc::new(WaitingLines::default());
    writer::start(lines.clone(), file.clone())?;
    let logger = Logger::new(threshold, lines);
    log::set_boxed_logger(Box::new(logger)).map_err(io::Error::other)?;
    log::set_max_level(threshold.most());
    let tried_out = file.try_out();
    panics::write_to(file);
    tried_out
}
