use tokio::time::Instant;

use super::phase::Phase;

#[derive(Clone, Copy)]
pub(super) struct Farewell {
    pub since: Instant,
    pub phase: Phase,
}

impl Farewell {
    pub fn in_phase(phase: Phase) -> Self {
        Self {
            since: Instant::now(),
            phase,
        }
    }
}
