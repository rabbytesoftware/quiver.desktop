mod exec;
mod frame_sink;
mod runs;
mod splitter;

use std::time::Duration;

use crate::{Error, Result};

pub use exec::run_exec;
pub use frame_sink::FrameSink;
pub use runs::ConsoleExecManager;
pub use splitter::NdjsonSplitter;

pub const MAX_LINE_BYTES: usize = 4096;

pub const EXEC_DEADLINE: Duration = Duration::from_secs(630);

pub fn check_line(line: &str) -> Result<()> {
    if line.len() > MAX_LINE_BYTES {
        return Err(Error::LineTooLong(MAX_LINE_BYTES));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
