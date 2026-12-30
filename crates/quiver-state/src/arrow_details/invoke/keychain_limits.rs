use std::time::Duration;

const LONGEST_TO_END: Duration = Duration::from_secs(3);
const LONGEST_TO_RUN: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeychainLimits {
    pub to_end: Duration,
    pub to_run: Duration,
}

impl Default for KeychainLimits {
    fn default() -> Self {
        Self {
            to_end: LONGEST_TO_END,
            to_run: LONGEST_TO_RUN,
        }
    }
}
