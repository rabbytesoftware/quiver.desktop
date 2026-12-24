use std::sync::Arc;
use std::time::{Duration, SystemTime};

use log::{Log, Metadata, Record};

use super::line;
use super::threshold::Threshold;
use super::waiting_lines::WaitingLines;
use crate::e2e_bridge;

const LONGEST_WAIT: Duration = Duration::from_secs(1);

pub(super) struct Logger {
    threshold: Threshold,
    lines: Arc<WaitingLines>,
}

impl Logger {
    pub fn new(
        threshold: Threshold,
        lines: Arc<WaitingLines>,
    ) -> Self {
        Self { threshold, lines }
    }
}

impl Log for Logger {
    fn enabled(
        &self,
        metadata: &Metadata,
    ) -> bool {
        self.threshold.keeps(metadata)
    }

    fn log(
        &self,
        record: &Record,
    ) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = line::of(
            SystemTime::now(),
            record.level(),
            record.target(),
            &record.args().to_string(),
        );
        e2e_bridge::logged(&line);
        self.lines.add(line);
    }

    fn flush(&self) {
        self.lines.settle(LONGEST_WAIT);
    }
}
