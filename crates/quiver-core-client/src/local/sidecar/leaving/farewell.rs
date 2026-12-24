use std::time::Duration;

use tokio::time::Instant;

use crate::local::sidecar::hearing::{Phase, Reply};

const ENDS_WITHIN: Duration = Duration::from_secs(60);

pub(super) struct Farewell {
    begun: Instant,
    closing: Option<Instant>,
    is_request_left: bool,
    is_request_taken: bool,
}

impl Farewell {
    pub fn begun_now() -> Self {
        Self {
            begun: Instant::now(),
            closing: None,
            is_request_left: false,
            is_request_taken: false,
        }
    }

    pub fn is_request_due(
        &self,
        phase: Phase,
    ) -> bool {
        if self.is_request_taken || phase.is_over() {
            return false;
        }
        phase != Phase::Migrating || !self.is_request_left
    }

    pub fn asked(
        &mut self,
        reply: Reply,
    ) {
        self.is_request_left |= reply == Reply::Silent;
        self.is_request_taken |= reply == Reply::Good;
    }

    pub fn seen_in(
        &mut self,
        phase: Phase,
    ) {
        if phase.is_getting_ready() {
            self.begun = Instant::now();
        }
        if phase.is_over() {
            self.closing.get_or_insert_with(Instant::now);
        }
    }

    pub fn is_overdue(&self) -> bool {
        self.closing.unwrap_or(self.begun).elapsed() >= ENDS_WITHIN
    }
}
