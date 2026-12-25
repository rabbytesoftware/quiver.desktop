use std::sync::Arc;
use std::time::Duration;

use super::{Sleeper, TokioSleeper};
use crate::core_api::Method;

const MAX_DOUBLINGS: u32 = 20;
const ATTEMPTS: u32 = 8;
const FIRST_WAIT: Duration = Duration::from_millis(100);
const LONGEST_WAIT: Duration = Duration::from_secs(1);

#[derive(Clone)]
pub struct RetryConfig {
    pub attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
    pub sleeper: Arc<dyn Sleeper>,
}

impl RetryConfig {
    pub(super) fn attempts_for(
        &self,
        method: Method,
    ) -> u32 {
        if method != Method::Get {
            return 1;
        }
        self.attempts.max(1)
    }

    pub(super) fn backoff(
        &self,
        attempt: u32,
    ) -> Duration {
        let doublings = (attempt - 1).min(MAX_DOUBLINGS);
        self.base_delay
            .saturating_mul(1 << doublings)
            .min(self.max_delay)
    }
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            attempts: ATTEMPTS,
            base_delay: FIRST_WAIT,
            max_delay: LONGEST_WAIT,
            sleeper: Arc::new(TokioSleeper),
        }
    }
}
