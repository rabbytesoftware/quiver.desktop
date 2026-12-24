use std::time::Duration;

use tokio::time::Instant;

use super::hearing::Reply;
use super::phase::Phase;

const ENDS_WITHIN: Duration = Duration::from_secs(60);

pub(super) struct Farewell {
    begun: Instant,
    closing: Option<Instant>,
    is_request_left: bool,
}

impl Farewell {
    pub fn begun_now() -> Self {
        Self {
            begun: Instant::now(),
            closing: None,
            is_request_left: false,
        }
    }

    pub fn is_request_due(
        &self,
        phase: Phase,
    ) -> bool {
        match phase {
            Phase::Closing => false,
            Phase::Migrating => !self.is_request_left,
            Phase::Starting | Phase::Serving => true,
        }
    }

    pub fn asked(
        &mut self,
        reply: Reply,
    ) {
        self.is_request_left |= reply == Reply::Silent;
    }

    pub fn seen_in(
        &mut self,
        phase: Phase,
    ) {
        if phase == Phase::Closing {
            self.closing.get_or_insert_with(Instant::now);
        }
    }

    pub fn is_overdue(&self) -> bool {
        self.closing.unwrap_or(self.begun).elapsed() >= ENDS_WITHIN
    }
}
